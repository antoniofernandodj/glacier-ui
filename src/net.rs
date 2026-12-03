//! Camada HTTP mínima sobre [`hyper`], usada pelo `fetch` da camada Lua
//! (ver [`crate::luau`]). Faz uma requisição assíncrona (GET/POST/…) e devolve
//! um [`FetchResult`] — sem bloquear a thread de UI: o future roda no executor
//! do `iced` e seu resultado volta como [`crate::EngineMessage::LuauResume`].

use std::sync::OnceLock;

use futures::{SinkExt, Stream, StreamExt};
use http_body_util::{BodyExt, Full};
use hyper::Method;
use hyper::body::Bytes;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client as HyperClient;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;

use crate::component::{FetchResult, PendingFetch, StreamKind};

/// O corpo de um pedido: uma caixa, para o mesmo cliente enviar um texto, um
/// `multipart/form-data` montado ou um fluxo.
type Corpo = http_body_util::combinators::BoxBody<Bytes, Box<dyn std::error::Error + Send + Sync>>;
type HttpsClient = HyperClient<HttpsConnector<HttpConnector>, Corpo>;

fn corpo_cheio(b: Bytes) -> Corpo {
    use http_body_util::BodyExt as _;
    Full::new(b).map_err(|e| match e {}).boxed()
}

/// Limita as chamadas do callback a ~20/s; a última de cada fase passa sempre.
struct Relato {
    f: Option<crate::component::ProgressFn>,
    fase: crate::component::ProgressPhase,
    total: Option<u64>,
    ultimo: Option<std::time::Instant>,
}

impl Relato {
    fn novo(
        f: Option<crate::component::ProgressFn>,
        fase: crate::component::ProgressPhase,
        total: Option<u64>,
    ) -> Self {
        Self {
            f,
            fase,
            total,
            ultimo: None,
        }
    }

    fn feito(&mut self, done: u64) {
        let Some(f) = &self.f else { return };
        let fim = self.total == Some(done);
        let agora = std::time::Instant::now();
        if !fim
            && self
                .ultimo
                .is_some_and(|t| agora.duration_since(t).as_millis() < 50)
        {
            return;
        }
        self.ultimo = Some(agora);
        (f.0)(crate::component::Progress {
            phase: self.fase,
            done,
            total: self.total,
        });
    }
}

/// Um corpo de pedido que entrega os bytes em pedaços de 64 KiB e relata cada um. Tem
/// tamanho exato, então o hyper manda `Content-Length` (e não `chunked`).
struct CorpoComProgresso {
    dados: Bytes,
    pos: usize,
    relato: Relato,
}

impl hyper::body::Body for CorpoComProgresso {
    type Data = Bytes;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn poll_frame(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Result<hyper::body::Frame<Bytes>, Self::Error>>> {
        let this = &mut *self;
        if this.pos >= this.dados.len() {
            return std::task::Poll::Ready(None);
        }
        let fim = (this.pos + 64 * 1024).min(this.dados.len());
        let pedaco = this.dados.slice(this.pos..fim);
        this.pos = fim;
        this.relato.feito(fim as u64);
        std::task::Poll::Ready(Some(Ok(hyper::body::Frame::data(pedaco))))
    }

    fn is_end_stream(&self) -> bool {
        self.pos >= self.dados.len()
    }

    fn size_hint(&self) -> hyper::body::SizeHint {
        hyper::body::SizeHint::with_exact((self.dados.len() - self.pos) as u64)
    }
}

/// User-Agent padrão dos `fetch`, usado quando o chamador não define um (nem por
/// header nem pelo opt `user_agent`). Ver [`send`].
const DEFAULT_USER_AGENT: &str = concat!("glacier-ui/", env!("CARGO_PKG_VERSION"));

/// Instala o provider de criptografia default (ring) do rustls no processo, uma
/// única vez. Necessário porque o rustls 0.23 não embute um provider default:
/// tanto o cliente hyper quanto o handshake TLS do WebSocket
/// ([`tokio_tungstenite`]) leem esse default global. Idempotente — chamadas
/// seguintes são no-op.
pub(crate) fn install_default_crypto() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Cliente compartilhado (pool de conexões + config TLS), construído uma vez.
///
/// Não usa `HttpsConnectorBuilder::build()` (o caminho de sempre) porque ele
/// não dá jeito de configurar um `connect_timeout` no `HttpConnector` de
/// dentro — o builder só devolve o `HttpsConnector` já pronto, sem acesso ao
/// conector interno. Por isso montamos os dois pedaços (TLS + `HttpConnector`)
/// à mão e juntamos com `HttpsConnector::new`, que é público exatamente para
/// isto.
///
/// **Por que o `connect_timeout` importa de verdade:** o `HttpConnector` já
/// ativa "happy eyeballs" por padrão (corrida IPv4/IPv6 com 300ms de
/// atraso — ver `hyper_util::client::legacy::connect::http::Config`), mas
/// isso só ajuda quando o lado perdedor falha ou demora; numa rede onde um
/// dos dois é um **buraco negro** (SYN sem RST e sem ICMP, comum atrás de
/// certos NATs/VPNs com IPv6 mal configurado), a tentativa perdedora nunca
/// recebe um erro para desistir, e essa tentativa pendurada já bastou, em
/// teste real, para o `fetch` inteiro nunca resolver — nem para sucesso, nem
/// para o próprio timeout do pedido. Um teto aqui, DENTRO do conector, é a
/// certeza de que nenhuma tentativa de conexão individual (vencedora ou não)
/// fica pendurada além disso, não importa o que mais aconteça pilha acima.
fn client() -> &'static HttpsClient {
    static CLIENT: OnceLock<HttpsClient> = OnceLock::new();
    CLIENT.get_or_init(|| {
        install_default_crypto();

        let mut http = HttpConnector::new();
        http.enforce_http(false); // o HttpsConnector por fora que decide o esquema
        http.set_connect_timeout(Some(std::time::Duration::from_secs(8)));

        use hyper_rustls::ConfigBuilderExt as _;
        let tls_config = rustls::ClientConfig::builder()
            .with_webpki_roots()
            .with_no_client_auth();

        let https = HttpsConnector::new(
            http,
            tls_config,
            false,
            std::sync::Arc::new(hyper_rustls::DefaultServerNameResolver::default()),
        );
        HyperClient::builder(TokioExecutor::new()).build(https)
    })
}

/// Executa a requisição descrita por `req` e devolve o resultado. Nunca entra
/// em pânico: qualquer erro (URL inválida, DNS, TLS, timeout de conexão…) vira
/// um [`FetchResult`] com `ok = false` e a mensagem em `error`.
pub(crate) async fn perform(req: PendingFetch) -> FetchResult {
    // `fetch("file://…")`: leitura de arquivo local em vez de requisição HTTP. O
    // Luau recebe o MESMO formato `{ ok, status, body, error }` de sempre, então
    // um `script` lê um arquivo com a mesma chamada com que faria um GET. Ao
    // contrário do browser (que bloqueia `file://` de propósito, por ser código
    // remoto não confiável), aqui o Luau é código do próprio app — acesso ao FS
    // local é esperado.
    if let Some(path) = req.url.strip_prefix("file://") {
        return read_file(path, req.response_base64).await;
    }
    let enviar = send(&req);
    // `signal = ctrl`: `ctrl:abort()` interrompe o pedido onde ele estiver (conexão,
    // envio ou leitura) e o resultado é um erro `cancelado`, não uma resposta.
    let enviar = async {
        match &req.abort {
            None => enviar.await,
            Some(h) if h.is_aborted() => Ok(FetchResult::cancelado()),
            Some(h) => {
                let h = h.clone();
                let espera = Box::pin(h.wait());
                let envio = Box::pin(enviar);
                match futures::future::select(envio, espera).await {
                    futures::future::Either::Left((r, _)) => r,
                    futures::future::Either::Right(_) => Ok(FetchResult::cancelado()),
                }
            }
        }
    };
    let resultado = match req.timeout_ms {
        Some(ms) => {
            match tokio::time::timeout(std::time::Duration::from_millis(ms), enviar).await {
                Ok(r) => r,
                // Estouro: a mesma forma de um erro de rede — `ok=false`,
                // `status=0` —, com a mensagem dizendo que foi tempo.
                Err(_) => return FetchResult::error(format!("timeout após {ms}ms")),
            }
        }
        None => enviar.await,
    };
    match resultado {
        Ok(result) => result,
        Err(e) => FetchResult::error(e.to_string()),
    }
}

/// Lê um arquivo local para um [`FetchResult`], imitando a forma de uma resposta
/// HTTP: `200`/`ok` com o conteúdo no `body`, `404`/`error` quando o arquivo não
/// existe ou não pode ser lido. `tokio::fs` roda no executor async, sem bloquear
/// a thread de UI (igual ao caminho hyper).
async fn read_file(path: &str, as_base64: bool) -> FetchResult {
    // `as_base64`: lê os bytes crus e devolve o conteúdo base64-encodado — para
    // arquivos binários (ex.: um .zip) que não são UTF-8 válido e por isso não
    // sobreviveriam como texto no `body: String` do FetchResult.
    if as_base64 {
        use base64::Engine as _;
        return match tokio::fs::read(path).await {
            Ok(bytes) => FetchResult {
                ok: true,
                status: 200,
                body: base64::prelude::BASE64_STANDARD.encode(&bytes),
                error: String::new(),
            },
            Err(e) => FetchResult {
                ok: false,
                status: 404,
                body: String::new(),
                error: e.to_string(),
            },
        };
    }
    match tokio::fs::read_to_string(path).await {
        Ok(body) => FetchResult {
            ok: true,
            status: 200,
            body,
            error: String::new(),
        },
        Err(e) => FetchResult {
            ok: false,
            status: 404,
            body: String::new(),
            error: e.to_string(),
        },
    }
}

/// Resultado de UM salto: a resposta final ou um redirecionamento a seguir.
enum Salto {
    Fim(FetchResult),
    Redireciona { status: u16, location: String },
}

/// Resolve o `Location` de um redirecionamento contra a URL atual (absoluta, `/caminho` ou relativa).
fn resolve_location(atual: &str, location: &str) -> Option<String> {
    if location.starts_with("http://") || location.starts_with("https://") {
        return Some(location.to_string());
    }
    let uri: hyper::Uri = atual.parse().ok()?;
    let base = format!("{}://{}", uri.scheme_str()?, uri.authority()?);
    if let Some(resto) = location.strip_prefix('/') {
        return Some(format!("{base}/{resto}"));
    }
    let caminho = uri.path();
    let pasta = &caminho[..caminho.rfind('/').map_or(0, |i| i + 1)];
    Some(format!("{base}{pasta}{location}"))
}

fn host_de(url: &str) -> Option<String> {
    let uri: hyper::Uri = url.parse().ok()?;
    uri.authority().map(|a| a.as_str().to_ascii_lowercase())
}

async fn send(req: &PendingFetch) -> Result<FetchResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut atual = req.clone();
    let mut saltos = 0u32;
    loop {
        match send_salto(&atual).await? {
            Salto::Fim(r) => return Ok(r),
            Salto::Redireciona { status, location } => {
                saltos += 1;
                if saltos > req.max_redirects {
                    return Err(
                        format!("redirecionamentos demais (máximo {})", req.max_redirects).into(),
                    );
                }
                let destino = resolve_location(&atual.url, &location)
                    .ok_or_else(|| format!("Location inválido: {location}"))?;
                if atual.url.starts_with("https://") && !destino.starts_with("https://") {
                    return Err(format!(
                        "recusei o redirecionamento de https para http: {destino}"
                    )
                    .into());
                }
                // Outro host: as credenciais não vão junto.
                if host_de(&atual.url) != host_de(&destino) {
                    atual.headers.retain(|(k, _)| {
                        !k.eq_ignore_ascii_case("authorization")
                            && !k.eq_ignore_ascii_case("cookie")
                    });
                }
                // 301/302/303 viram GET sem corpo; 307/308 repetem o método e o corpo.
                if matches!(status, 301..=303) && !atual.method.eq_ignore_ascii_case("HEAD") {
                    atual.method = "GET".into();
                    atual.body = None;
                    atual.body_bytes = None;
                    atual.body_file = None;
                    atual.multipart = None;
                    atual.headers.retain(|(k, _)| {
                        !k.eq_ignore_ascii_case("content-type")
                            && !k.eq_ignore_ascii_case("content-length")
                    });
                }
                atual.url = destino;
            }
        }
    }
}

async fn send_salto(req: &PendingFetch) -> Result<Salto, Box<dyn std::error::Error + Send + Sync>> {
    let method = Method::from_bytes(req.method.to_uppercase().as_bytes())?;
    // `multipart = { … }`: o corpo é montado aqui, lendo os arquivos do disco, e o
    // `Content-Type` (com o boundary) é o dele — vence o que o chamador pôs.
    let (raw_body, tipo_multipart) = match &req.multipart {
        Some(mp) => {
            let (bytes, boundary) = montar_multipart(mp).await?;
            (
                bytes,
                Some(format!("multipart/form-data; boundary={boundary}")),
            )
        }
        // Corpo binário (`body_base64`) vence o textual (`body`); quando nenhum foi
        // definido, corpo vazio.
        None => (
            match (&req.body_file, &req.body_bytes) {
                // `body_file`: bytes crus do disco, sem base64 pelo caminho.
                (Some(path), _) => tokio::fs::read(path)
                    .await
                    .map_err(|e| format!("body_file `{path}`: {e}"))?,
                (None, Some(bytes)) => bytes.clone(),
                (None, None) => req.body.clone().unwrap_or_default().into_bytes(),
            },
            None,
        ),
    };
    let body = if req.progress.is_some() && !raw_body.is_empty() {
        let total = raw_body.len() as u64;
        CorpoComProgresso {
            dados: Bytes::from(raw_body),
            pos: 0,
            relato: Relato::novo(
                req.progress.clone(),
                crate::component::ProgressPhase::Upload,
                Some(total),
            ),
        }
        .boxed()
    } else {
        corpo_cheio(Bytes::from(raw_body))
    };

    let mut builder = hyper::Request::builder().method(method).uri(&req.url);
    for (k, v) in &req.headers {
        if tipo_multipart.is_some() && k.eq_ignore_ascii_case("content-type") {
            continue;
        }
        builder = builder.header(k.as_str(), v.as_str());
    }
    if let Some(t) = &tipo_multipart {
        builder = builder.header(hyper::header::CONTENT_TYPE, t.as_str());
    }
    // Cookies: os que o jar guarda para este host, a menos que o chamador mande o
    // próprio `Cookie` ou desligue (`cookies = false`).
    if req.cookies
        && !req
            .headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case("cookie"))
        && let Some(c) = cookie_header(&req.url)
    {
        builder = builder.header(hyper::header::COOKIE, c);
    }
    // User-Agent padrão quando o chamador não definiu um (via header ou o opt
    // `user_agent` de `fetch`): alguns servidores rejeitam/roteiam diferente sem
    // UA. Um UA explícito nos headers sempre vence (não sobrescrevemos).
    if !req
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
    {
        builder = builder.header(hyper::header::USER_AGENT, DEFAULT_USER_AGENT);
    }
    // Aceita gzip por padrão (a menos que o chamador já tenha definido um
    // Accept-Encoding): um servidor que comprima manda o corpo com
    // `Content-Encoding: gzip` e nós descomprimimos de forma transparente abaixo
    // — o Lua recebe o mesmo texto de sempre. Um servidor que não comprima
    // ignora o header. Só vale a pena numa conexão remota; em localhost o
    // servidor tipicamente nem comprime. Um header explícito vence.
    if !req
        .headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("accept-encoding"))
    {
        builder = builder.header(hyper::header::ACCEPT_ENCODING, "gzip");
    }
    let request = builder.body(body)?;

    let response = client().request(request).await?;
    let status = response.status().as_u16();
    if req.cookies {
        guarda_cookies(&req.url, response.headers());
    }
    if req.max_redirects > 0
        && matches!(status, 301 | 302 | 303 | 307 | 308)
        && let Some(location) = response
            .headers()
            .get(hyper::header::LOCATION)
            .and_then(|v| v.to_str().ok())
    {
        return Ok(Salto::Redireciona {
            status,
            location: location.to_string(),
        });
    }
    // Lê o Content-Encoding ANTES de consumir o corpo.
    let gzipped = response
        .headers()
        .get(hyper::header::CONTENT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.to_ascii_lowercase().contains("gzip"));
    let total = response
        .headers()
        .get(hyper::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    if let (Some(max), Some(total)) = (req.max_bytes, total)
        && total > max
    {
        return Err(format!("a resposta tem {total} bytes, acima do teto de {max}").into());
    }
    let raw = if req.progress.is_some() || req.max_bytes.is_some() {
        // Recebe quadro a quadro para relatar; o total é o `Content-Length`.
        let mut relato = Relato::novo(
            req.progress.clone(),
            crate::component::ProgressPhase::Download,
            total,
        );
        let mut corpo = response.into_body();
        let mut acc: Vec<u8> = Vec::new();
        while let Some(quadro) = corpo.frame().await {
            if let Ok(dados) = quadro?.into_data() {
                acc.extend_from_slice(&dados);
                if let Some(max) = req.max_bytes
                    && acc.len() as u64 > max
                {
                    return Err(format!("a resposta passou do teto de {max} bytes").into());
                }
                relato.feito(acc.len() as u64);
            }
        }
        // Garante o relato final (o throttle pode ter engolido o último).
        relato.total = Some(acc.len() as u64);
        relato.feito(acc.len() as u64);
        Bytes::from(acc)
    } else {
        response.into_body().collect().await?.to_bytes()
    };
    let bytes = if gzipped { gunzip(&raw)? } else { raw.to_vec() };
    let ok = (200..300).contains(&status);

    // `download_file`: grava os bytes crus no disco em vez de decodificá-los
    // como texto — um `String::from_utf8_lossy` aqui destruiria um binário
    // (JPEG, .zip) que não seja UTF-8 válido. Só grava em sucesso; uma
    // resposta de erro (4xx/5xx) não é gravada, evitando um "cache" com uma
    // página de erro no lugar da imagem.
    if let Some(path) = &req.download_to {
        if ok {
            if let Some(parent) = std::path::Path::new(path).parent()
                && !parent.as_os_str().is_empty()
                && let Err(e) = tokio::fs::create_dir_all(parent).await
            {
                return Ok(Salto::Fim(FetchResult {
                    ok: false,
                    status,
                    body: String::new(),
                    error: e.to_string(),
                }));
            }
            if let Err(e) = tokio::fs::write(path, &bytes).await {
                return Ok(Salto::Fim(FetchResult {
                    ok: false,
                    status,
                    body: String::new(),
                    error: e.to_string(),
                }));
            }
        }
        return Ok(Salto::Fim(FetchResult {
            ok,
            status,
            body: String::new(),
            error: String::new(),
        }));
    }

    let text = String::from_utf8_lossy(&bytes).into_owned();

    Ok(Salto::Fim(FetchResult {
        ok,
        status,
        body: text,
        error: String::new(),
    }))
}

/// Descomprime um corpo `Content-Encoding: gzip`. Um erro de descompressão sobe
/// como erro do `fetch` (vira `ok=false`/`error`) em vez de entregar lixo ao Lua.
fn gunzip(data: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>> {
    use std::io::Read;
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(data).read_to_end(&mut out)?;
    Ok(out)
}

// ---------------------------------------------------------------------------
// Streams de vida longa: SSE (Server-Sent Events) e WebSocket
// ---------------------------------------------------------------------------

/// Canal de saída para um WebSocket vivo: o motor guarda o `Sender` (emitido no
/// [`StreamEvent::Ready`]) e envia [`WsCommand`]s quando a camada Lua chama
/// `conn:send` / `conn:close`.
pub type WsSender = futures::channel::mpsc::Sender<WsCommand>;

/// Comando enviado à tarefa que mantém o WebSocket vivo.
#[derive(Debug, Clone)]
pub enum WsCommand {
    /// Envia um frame de texto.
    Send(String),
    /// Fecha a conexão (frame de close + encerra o loop).
    Close,
}

/// Um evento de um stream de vida longa, emitido pela tarefa de rede e
/// convertido pelo motor em [`crate::EngineMessage::LuauStream`]. Precisa ser
/// `Clone`/`Debug` porque viaja dentro do `EngineMessage`.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// WebSocket pronto: leva o canal para o motor enviar comandos de saída.
    /// Só ocorre em WebSocket (SSE é somente leitura); precede o `Open`.
    Ready(WsSender),
    /// Conexão estabelecida.
    Open,
    /// Uma mensagem/evento chegou (texto).
    Message(String),
    /// Erro na conexão (mensagem).
    Error(String),
    /// Conexão encerrada.
    Closed,
}

/// Identidade + parâmetros de um stream, usados por `Subscription::run_with`.
/// Deriva `Hash` porque o iced identifica (e deduplica/mantém viva) cada
/// subscription pela sua chave. Ver [`crate::GlacierUI::subscription`].
#[derive(Debug, Clone, Hash)]
pub struct StreamKey {
    /// Identidade do motor dono do stream. Duas janelas rodando o mesmo
    /// componente têm motores distintos (`engine_id` distintos), então incluí-lo
    /// na chave impede que o iced funda os dois streams num só recipe.
    pub engine_id: u64,
    pub owner: String,
    pub id: u64,
    pub kind: StreamKind,
    pub url: String,
    pub headers: Vec<(String, String)>,
}

/// Abre um stream **SSE** (Server-Sent Events) sobre HTTP e devolve um
/// [`Stream`] dos [`StreamEvent`]. Reaproveita o cliente hyper+rustls do
/// `fetch`, mas em vez de coletar o corpo inteiro lê frame a frame, acumulando
/// bytes e emitindo um `Message` por evento (`\n\n`), pegando as linhas
/// `data:`. É somente leitura — não há canal de saída (nenhum `Ready`).
pub(crate) fn sse(url: String, headers: Vec<(String, String)>) -> impl Stream<Item = StreamEvent> {
    iced::stream::channel(
        64,
        move |mut output: futures::channel::mpsc::Sender<StreamEvent>| async move {
            install_default_crypto();

            let mut builder = hyper::Request::builder()
                .method(Method::GET)
                .uri(&url)
                .header("accept", "text/event-stream");
            for (k, v) in &headers {
                builder = builder.header(k.as_str(), v.as_str());
            }
            let request = match builder.body(corpo_cheio(Bytes::new())) {
                Ok(r) => r,
                Err(e) => {
                    let _ = output.send(StreamEvent::Error(e.to_string())).await;
                    let _ = output.send(StreamEvent::Closed).await;
                    return;
                }
            };

            let response = match client().request(request).await {
                Ok(r) => r,
                Err(e) => {
                    let _ = output.send(StreamEvent::Error(e.to_string())).await;
                    let _ = output.send(StreamEvent::Closed).await;
                    return;
                }
            };
            let _ = output.send(StreamEvent::Open).await;

            let mut body = response.into_body();
            let mut buf = String::new();
            loop {
                match body.frame().await {
                    Some(Ok(frame)) => {
                        let Some(chunk) = frame.data_ref() else {
                            continue;
                        };
                        // Normaliza CRLF: o parser abaixo trabalha só com '\n'.
                        buf.push_str(&String::from_utf8_lossy(chunk).replace('\r', ""));
                        // Um evento SSE termina numa linha em branco (`\n\n`).
                        while let Some(pos) = buf.find("\n\n") {
                            let raw: String = buf.drain(..pos + 2).collect();
                            if let Some(data) = parse_sse_event(&raw) {
                                let _ = output.send(StreamEvent::Message(data)).await;
                            }
                        }
                    }
                    Some(Err(e)) => {
                        let _ = output.send(StreamEvent::Error(e.to_string())).await;
                        break;
                    }
                    None => break,
                }
            }
            let _ = output.send(StreamEvent::Closed).await;
        },
    )
}

/// Extrai o payload de um bloco de evento SSE: junta com `\n` os valores das
/// linhas `data:` (ignorando `event:`, `id:`, `retry:` e comentários `:`).
/// Devolve `None` se o bloco não tem nenhuma linha `data:`.
fn parse_sse_event(raw: &str) -> Option<String> {
    let mut data: Vec<&str> = Vec::new();
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("data:") {
            // Uma única espaço opcional após os dois-pontos faz parte do formato.
            data.push(rest.strip_prefix(' ').unwrap_or(rest));
        }
    }
    if data.is_empty() {
        None
    } else {
        Some(data.join("\n"))
    }
}

/// Abre um **WebSocket** e devolve um [`Stream`] dos [`StreamEvent`]. Cria um
/// canal interno de comandos e o entrega ao motor no [`StreamEvent::Ready`]
/// (para `conn:send`/`conn:close`); depois faz `select` entre ler frames do
/// socket (viram `Message`) e comandos de saída, até fechar.
pub(crate) fn websocket(
    url: String,
    headers: Vec<(String, String)>,
) -> impl Stream<Item = StreamEvent> {
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::Message;
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    use tokio_tungstenite::tungstenite::http::{HeaderName, HeaderValue};

    iced::stream::channel(
        64,
        move |mut output: futures::channel::mpsc::Sender<StreamEvent>| async move {
            install_default_crypto();

            let mut request = match url.as_str().into_client_request() {
                Ok(r) => r,
                Err(e) => {
                    let _ = output.send(StreamEvent::Error(e.to_string())).await;
                    let _ = output.send(StreamEvent::Closed).await;
                    return;
                }
            };
            for (k, v) in &headers {
                if let (Ok(name), Ok(val)) = (
                    HeaderName::from_bytes(k.as_bytes()),
                    HeaderValue::from_str(v),
                ) {
                    request.headers_mut().insert(name, val);
                }
            }

            let ws = match connect_async(request).await {
                Ok((ws, _resp)) => ws,
                Err(e) => {
                    let _ = output.send(StreamEvent::Error(e.to_string())).await;
                    let _ = output.send(StreamEvent::Closed).await;
                    return;
                }
            };

            let (mut write, read) = ws.split();
            // Canal de comandos de saída; o motor guarda a ponta `Sender`.
            let (cmd_tx, mut cmd_rx) = futures::channel::mpsc::channel::<WsCommand>(64);
            let _ = output.send(StreamEvent::Ready(cmd_tx)).await;
            let _ = output.send(StreamEvent::Open).await;

            let mut read = read.fuse();
            loop {
                futures::select! {
                    incoming = read.next() => match incoming {
                        Some(Ok(Message::Text(t))) => {
                            let _ = output.send(StreamEvent::Message(t.to_string())).await;
                        }
                        Some(Ok(Message::Binary(b))) => {
                            let text = String::from_utf8_lossy(&b).into_owned();
                            let _ = output.send(StreamEvent::Message(text)).await;
                        }
                        Some(Ok(Message::Close(_))) | None => break,
                        // Ping/Pong/Frame: o tungstenite responde ao ping sozinho.
                        Some(Ok(_)) => {}
                        Some(Err(e)) => {
                            let _ = output.send(StreamEvent::Error(e.to_string())).await;
                            break;
                        }
                    },
                    cmd = cmd_rx.next() => match cmd {
                        Some(WsCommand::Send(t)) => {
                            if write.send(Message::Text(t.into())).await.is_err() {
                                break;
                            }
                        }
                        Some(WsCommand::Close) | None => {
                            let _ = write.close().await;
                            break;
                        }
                    },
                }
            }
            let _ = output.send(StreamEvent::Closed).await;
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `gunzip` desfaz um gzip round-trip; um corpo não-gzip vira erro (o
    /// chamador só o invoca quando o `Content-Encoding` disse gzip).
    #[test]
    fn gunzip_round_trip() {
        use std::io::Write;
        let original = br#"{"templates":["ackee","adminer"]}"#;
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(original).unwrap();
        let gz = enc.finish().unwrap();
        assert!(gz.len() < original.len() || original.len() < 64); // comprimiu (ou é pequeno demais)
        assert_eq!(gunzip(&gz).unwrap(), original);
        assert!(gunzip(b"nao eh gzip").is_err());
    }

    #[test]
    fn parse_sse_junta_linhas_data_e_ignora_o_resto() {
        // Múltiplas linhas `data:` viram um payload multi-linha; `event:`/`id:`
        // e comentários são ignorados.
        let raw = "event: msg\ndata: linha 1\ndata:linha 2\nid: 7\n: comentario\n";
        assert_eq!(parse_sse_event(raw).as_deref(), Some("linha 1\nlinha 2"));
        // Bloco sem `data:` não produz mensagem.
        assert_eq!(parse_sse_event("event: ping\n"), None);
    }

    /// `fetch("file://…")` lê um arquivo local e devolve `ok/200` com o conteúdo
    /// no `body`; um caminho inexistente vira `!ok/404` com a mensagem no `error`.
    #[test]
    fn fetch_file_scheme_le_arquivo_local() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()
            .unwrap();
        let dir = std::env::temp_dir().join(format!("glacier-net-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("conteudo.txt");
        std::fs::write(&file, "olá do disco").unwrap();

        let ok = rt.block_on(perform(PendingFetch::new(
            1,
            format!("file://{}", file.display()),
            "GET".into(),
            None,
            Vec::new(),
        )));
        assert!(ok.ok, "deveria ler: erro={}", ok.error);
        assert_eq!(ok.status, 200);
        assert_eq!(ok.body, "olá do disco");

        let missing = rt.block_on(perform(PendingFetch::new(
            2,
            format!("file://{}", dir.join("nao-existe.txt").display()),
            "GET".into(),
            None,
            Vec::new(),
        )));
        assert!(!missing.ok);
        assert_eq!(missing.status, 404);
        assert!(!missing.error.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `fetch("file://…", { response = "base64" })` lê bytes crus (inclusive não
    /// UTF-8, como um .zip) e devolve o conteúdo base64-encodado no `body`.
    #[test]
    fn fetch_file_scheme_base64_le_bytes_crus() {
        use base64::Engine as _;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()
            .unwrap();
        let dir = std::env::temp_dir().join(format!("glacier-net-b64-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("bin.dat");
        // Bytes não-UTF-8 de propósito: read_to_string falharia aqui.
        let raw: &[u8] = &[0x50, 0x4b, 0x03, 0x04, 0xff, 0x00, 0xfe];
        std::fs::write(&file, raw).unwrap();

        let mut req = PendingFetch::new(
            1,
            format!("file://{}", file.display()),
            "GET".into(),
            None,
            Vec::new(),
        );
        req.response_base64 = true;
        let res = rt.block_on(perform(req));
        assert!(res.ok, "deveria ler: erro={}", res.error);
        assert_eq!(res.status, 200);
        assert_eq!(
            base64::prelude::BASE64_STANDARD.decode(&res.body).unwrap(),
            raw
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `download_file` ponta-a-ponta contra um servidor HTTP local: o corpo
    /// (bytes não-UTF-8 de propósito, o que faria `String::from_utf8_lossy`
    /// destruir o conteúdo) precisa chegar intacto no arquivo, e o `body` do
    /// `FetchResult` precisa voltar vazio — o conteúdo foi para o disco, não
    /// para a resposta. Mesmo padrão de servidor hermético do teste de SSE
    /// acima.
    #[test]
    fn download_file_grava_bytes_crus_no_disco() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let dir = std::env::temp_dir().join(format!("glacier-net-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // O destino mora num subdiretório que ainda não existe, para conferir
        // que `download_to` cria os pais que faltarem (mesma conveniência do
        // `write_file`).
        let dest = dir.join("cache/thumb.jpg");
        let raw: &[u8] = &[0xff, 0xd8, 0xff, 0x00, 0xfe, 0x00, 0x01, 0x02];

        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let body = raw.to_vec();

            let server = tokio::spawn(async move {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = [0u8; 1024];
                let _ = sock.read(&mut buf).await; // consome o request
                let mut resp = format!(
                    "HTTP/1.1 200 OK\r\n\
                     Content-Type: application/octet-stream\r\n\
                     Content-Length: {}\r\n\
                     Connection: close\r\n\r\n",
                    body.len()
                )
                .into_bytes();
                resp.extend_from_slice(&body);
                sock.write_all(&resp).await.unwrap();
                sock.flush().await.unwrap();
            });

            let mut req = PendingFetch::new(
                1,
                format!("http://{addr}/thumb.jpg"),
                "GET".into(),
                None,
                Vec::new(),
            );
            req.download_to = Some(dest.to_string_lossy().into_owned());
            let res = perform(req).await;
            let _ = server.await;

            assert!(res.ok, "deveria baixar: erro={}", res.error);
            assert_eq!(res.status, 200);
            assert_eq!(
                res.body, "",
                "o corpo foi para o arquivo, não para a resposta"
            );
            assert_eq!(std::fs::read(&dest).unwrap(), raw);
        });

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Smoke test real de rede (HTTPS via hyper + rustls). Ignorado por padrão
    /// para não depender de rede na CI; rode com:
    /// `cargo test --lib net::tests::https_smoke -- --ignored`.
    #[test]
    #[ignore]
    fn https_smoke() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        let req = PendingFetch::new(
            1,
            "https://example.com".into(),
            "GET".into(),
            None,
            Vec::new(),
        );
        let res = rt.block_on(perform(req));
        assert!(res.ok, "falhou: status={} erro={}", res.status, res.error);
        assert!(res.body.contains("Example Domain"), "corpo inesperado");
    }

    /// Smoke test real do WebSocket ponta-a-ponta (conecta a um echo público,
    /// envia, recebe de volta, fecha). Ignorado por padrão (depende de rede +
    /// serviço externo); rode com:
    /// `cargo test --lib net::tests::ws_echo_smoke -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn ws_echo_smoke() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .enable_time()
            .build()
            .unwrap();
        rt.block_on(async {
            let mut stream = Box::pin(websocket("wss://echo.websocket.org".into(), Vec::new()));
            let mut sender: Option<WsSender> = None;
            let mut got_echo = false;
            while let Some(ev) = stream.next().await {
                match ev {
                    StreamEvent::Ready(s) => sender = Some(s),
                    StreamEvent::Open => {
                        sender
                            .as_mut()
                            .unwrap()
                            .try_send(WsCommand::Send("glacier-ping".into()))
                            .unwrap();
                    }
                    StreamEvent::Message(m) => {
                        // O echo.websocket.org manda uma saudação antes; só o
                        // nosso ping ecoado conta.
                        if m.contains("glacier-ping") {
                            got_echo = true;
                            let _ = sender.as_mut().unwrap().try_send(WsCommand::Close);
                        }
                    }
                    StreamEvent::Error(e) => panic!("ws erro: {e}"),
                    StreamEvent::Closed => break,
                }
            }
            assert!(got_echo, "não recebeu o echo do ping");
        });
    }

    /// SSE ponta-a-ponta contra um servidor HTTP local e hermético (sem rede
    /// externa): sobe um listener que responde `text/event-stream` com dois
    /// eventos e fecha; confere que a leitura frame-a-frame + o parser produzem
    /// exatamente `["hello", "world"]` e depois `Closed`. Exercita o mesmo
    /// caminho de rede do `fetch` (cliente hyper), só que lendo em stream.
    #[test]
    fn body_file_envia_os_bytes_crus_do_arquivo() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let dir = std::env::temp_dir().join(format!("glacier-body-file-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arquivo = dir.join("pacote.zip");
        // Bytes que não são UTF-8 válido: um `String` os destruiria.
        let cru: Vec<u8> = vec![0x50, 0x4b, 0x03, 0x04, 0xff, 0xfe, 0x00, 0x80, 0x01];
        std::fs::write(&arquivo, &cru).unwrap();

        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let esperado = cru.clone();
            let server = tokio::spawn(async move {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut recebido = Vec::new();
                let mut buf = [0u8; 1024];
                // Lê até ter os cabeçalhos e o corpo inteiro (Content-Length).
                loop {
                    let n = sock.read(&mut buf).await.unwrap();
                    recebido.extend_from_slice(&buf[..n]);
                    if let Some(fim) = recebido.windows(4).position(|w| w == b"\r\n\r\n") {
                        if recebido.len() >= fim + 4 + esperado.len() || n == 0 {
                            break;
                        }
                    } else if n == 0 {
                        break;
                    }
                }
                let fim = recebido.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
                let cabecalho = String::from_utf8_lossy(&recebido[..fim]).to_lowercase();
                assert!(cabecalho.contains(&format!("content-length: {}", esperado.len())));
                assert_eq!(&recebido[fim..], &esperado[..]);
                sock.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok",
                )
                .await
                .unwrap();
                sock.flush().await.unwrap();
            });

            let mut req = PendingFetch::new(
                1,
                format!("http://{addr}/archive"),
                "POST".into(),
                Some("isto é ignorado".into()),
                Vec::new(),
            );
            req.body_file = Some(arquivo.to_string_lossy().into_owned());
            let res = perform(req).await;
            server.await.unwrap();
            assert!(res.ok, "{res:?}");
            assert_eq!(res.body, "ok");

            // Arquivo que não existe: falha local, sem rede.
            let mut ruim = PendingFetch::new(
                2,
                format!("http://{addr}/x"),
                "POST".into(),
                None,
                Vec::new(),
            );
            ruim.body_file = Some(dir.join("nao-existe").to_string_lossy().into_owned());
            let res = perform(ruim).await;
            assert!(!res.ok);
            assert!(res.error.contains("body_file"), "{}", res.error);
        });
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_location_cobre_absoluta_raiz_e_relativa() {
        assert_eq!(
            resolve_location("https://a.com/x/y", "https://b.com/z").unwrap(),
            "https://b.com/z"
        );
        assert_eq!(
            resolve_location("https://a.com/x/y", "/z").unwrap(),
            "https://a.com/z"
        );
        assert_eq!(
            resolve_location("https://a.com/x/y", "z").unwrap(),
            "https://a.com/x/z"
        );
    }

    #[test]
    fn segue_redirecionamento_e_respeita_teto_de_bytes() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            // 3 conexões: /a (302 → /b), /b (200, 10 bytes), /b de novo (200, 10 bytes).
            let server = tokio::spawn(async move {
                for _ in 0..4 {
                    let (mut sock, _) = listener.accept().await.unwrap();
                    let mut buf = [0u8; 2048];
                    let n = sock.read(&mut buf).await.unwrap();
                    let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
                    let resp = if pedido.starts_with("GET /a ") {
                        "HTTP/1.1 302 Found\r\nLocation: /b\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                    } else {
                        "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123456789".to_string()
                    };
                    sock.write_all(resp.as_bytes()).await.unwrap();
                    sock.flush().await.unwrap();
                }
            });
            // sem `max_redirects`, o 302 volta como veio
            let r = perform(PendingFetch::new(1, format!("http://{addr}/a"), "GET".into(), None, Vec::new())).await;
            assert_eq!(r.status, 302);
            // com, segue até o corpo
            let mut seg = PendingFetch::new(2, format!("http://{addr}/a"), "GET".into(), None, Vec::new());
            seg.max_redirects = 3;
            let r = perform(seg).await;
            assert!(r.ok, "{r:?}");
            assert_eq!(r.body, "0123456789");
            // o teto de bytes recusa pelo Content-Length
            let mut teto = PendingFetch::new(3, format!("http://{addr}/b"), "GET".into(), None, Vec::new());
            teto.max_bytes = Some(5);
            let r = perform(teto).await;
            assert!(!r.ok);
            assert!(r.error.contains("teto"), "{}", r.error);
            server.abort();
        });
    }

    #[test]
    fn sse_le_e_parseia_eventos_de_um_servidor_local() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();

            // Servidor: aceita 1 conexão, manda 2 eventos SSE e fecha (o EOF do
            // `Connection: close` sinaliza o fim do stream).
            let server = tokio::spawn(async move {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = [0u8; 1024];
                let _ = sock.read(&mut buf).await; // consome o request
                let resp = "HTTP/1.1 200 OK\r\n\
                            Content-Type: text/event-stream\r\n\
                            Connection: close\r\n\r\n\
                            data: hello\n\n\
                            data: world\n\n";
                sock.write_all(resp.as_bytes()).await.unwrap();
                sock.flush().await.unwrap();
            });

            let mut stream = Box::pin(sse(format!("http://{addr}/events"), Vec::new()));
            let mut msgs = Vec::new();
            while let Some(ev) = stream.next().await {
                match ev {
                    StreamEvent::Message(m) => msgs.push(m),
                    StreamEvent::Error(e) => panic!("sse erro: {e}"),
                    StreamEvent::Closed => break,
                    _ => {}
                }
            }
            let _ = server.await;
            assert_eq!(msgs, vec!["hello".to_string(), "world".to_string()]);
        });
    }
}

// ───────────────────────────────── Cookies ─────────────────────────────────

/// Um cookie guardado. **Só do host que o definiu** (o atributo `Domain` é ignorado):
/// um cookie nunca vai para um host que não o escreveu — a escolha segura, e a que cobre
/// o uso de um app falando com a própria API.
#[derive(Debug, Clone)]
struct Cookie {
    nome: String,
    valor: String,
    caminho: String,
    seguro: bool,
    expira: Option<std::time::Instant>,
}

/// O jar do processo, por host (com a porta). Em memória: não sobrevive ao app.
fn jar() -> &'static std::sync::Mutex<std::collections::HashMap<String, Vec<Cookie>>> {
    static JAR: OnceLock<std::sync::Mutex<std::collections::HashMap<String, Vec<Cookie>>>> =
        OnceLock::new();
    JAR.get_or_init(Default::default)
}

fn host_chave(uri: &hyper::Uri) -> Option<String> {
    let h = uri.host()?.to_ascii_lowercase();
    Some(match uri.port_u16() {
        Some(p) => format!("{h}:{p}"),
        None => h,
    })
}

/// O valor do header `Cookie` para `url`, se o jar guarda algum que valha.
fn cookie_header(url: &str) -> Option<String> {
    let uri: hyper::Uri = url.parse().ok()?;
    let chave = host_chave(&uri)?;
    let https = uri.scheme_str() == Some("https");
    let caminho = uri.path();
    let agora = std::time::Instant::now();
    let mut jar = jar().lock().ok()?;
    let lista = jar.get_mut(&chave)?;
    lista.retain(|c| c.expira.is_none_or(|e| e > agora));
    let pares: Vec<String> = lista
        .iter()
        .filter(|c| (!c.seguro || https) && caminho.starts_with(&c.caminho))
        .map(|c| format!("{}={}", c.nome, c.valor))
        .collect();
    (!pares.is_empty()).then(|| pares.join("; "))
}

/// Guarda os `Set-Cookie` de uma resposta. `Max-Age <= 0` apaga o cookie.
fn guarda_cookies(url: &str, headers: &hyper::HeaderMap) {
    let Ok(uri) = url.parse::<hyper::Uri>() else {
        return;
    };
    let Some(chave) = host_chave(&uri) else {
        return;
    };
    let mut novos = Vec::new();
    for v in headers.get_all(hyper::header::SET_COOKIE) {
        let Ok(texto) = v.to_str() else { continue };
        let mut partes = texto.split(';');
        let Some((nome, valor)) = partes.next().and_then(|p| p.split_once('=')) else {
            continue;
        };
        let mut c = Cookie {
            nome: nome.trim().to_string(),
            valor: valor.trim().to_string(),
            caminho: "/".to_string(),
            seguro: false,
            expira: None,
        };
        let mut apagar = false;
        for atr in partes {
            let atr = atr.trim();
            let (k, val) = atr.split_once('=').map_or((atr, ""), |(k, v)| (k, v));
            match k.to_ascii_lowercase().as_str() {
                "path" if val.starts_with('/') => c.caminho = val.to_string(),
                "secure" => c.seguro = true,
                "max-age" => match val.trim().parse::<i64>() {
                    Ok(n) if n <= 0 => apagar = true,
                    Ok(n) => {
                        c.expira = Some(
                            std::time::Instant::now() + std::time::Duration::from_secs(n as u64),
                        )
                    }
                    Err(_) => {}
                },
                _ => {}
            }
        }
        if !c.nome.is_empty() {
            novos.push((c, apagar));
        }
    }
    if novos.is_empty() {
        return;
    }
    if let Ok(mut jar) = jar().lock() {
        let lista = jar.entry(chave).or_default();
        for (c, apagar) in novos {
            lista.retain(|x| !(x.nome == c.nome && x.caminho == c.caminho));
            if !apagar {
                lista.push(c);
            }
        }
    }
}

/// Esvazia o jar (de um host, ou de todos com `None`).
pub(crate) fn limpa_cookies(host: Option<&str>) {
    if let Ok(mut jar) = jar().lock() {
        match host {
            Some(h) => {
                jar.remove(&h.to_ascii_lowercase());
            }
            None => jar.clear(),
        }
    }
}

// ─────────────────────────────── Multipart ────────────────────────────────

/// Monta um `multipart/form-data`: devolve o corpo e o boundary. Lê cada arquivo inteiro
/// em memória (`tokio::fs`, sem bloquear a UI).
async fn montar_multipart(
    mp: &crate::component::Multipart,
) -> Result<(Vec<u8>, String), Box<dyn std::error::Error + Send + Sync>> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let boundary = format!(
        "----glacier{nanos:x}{:x}",
        N.fetch_add(1, Ordering::Relaxed)
    );
    let mut corpo: Vec<u8> = Vec::new();
    // Aspas e quebras de linha no nome quebrariam o cabeçalho (e seriam injeção nele).
    let limpa = |s: &str| s.replace(['"', '\r', '\n'], "_");
    for (nome, valor) in &mp.fields {
        corpo.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"\r\n\r\n",
                limpa(nome)
            )
            .as_bytes(),
        );
        corpo.extend_from_slice(valor.as_bytes());
        corpo.extend_from_slice(b"\r\n");
    }
    for f in &mp.files {
        let bytes = tokio::fs::read(&f.path)
            .await
            .map_err(|e| format!("multipart: não consegui ler '{}': {e}", f.path))?;
        let arquivo = f.filename.clone().unwrap_or_else(|| {
            std::path::Path::new(&f.path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("arquivo")
                .to_string()
        });
        let tipo = f
            .content_type
            .as_deref()
            .unwrap_or("application/octet-stream");
        corpo.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{}\"; filename=\"{}\"\r\nContent-Type: {}\r\n\r\n",
                limpa(&f.name),
                limpa(&arquivo),
                limpa(tipo)
            )
            .as_bytes(),
        );
        corpo.extend_from_slice(&bytes);
        corpo.extend_from_slice(b"\r\n");
    }
    corpo.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    Ok((corpo, boundary))
}

// ──── Rust API ────

pub use crate::component::{
    AbortHandle, Multipart, MultipartFile, Progress, ProgressFn, ProgressPhase,
};
pub use crate::http_client::{Client, ErrorInfo, Request, RequestBuilder, RequestParts, Response};

/// Forget the stored cookies for `host` (or all of them with `None`).
pub fn clear_cookies(host: Option<&str>) {
    limpa_cookies(host)
}
