//! Componentes que encapsulam UI (template XML) + comportamento + estado próprio.
//!
//! Em vez de o app registrar a UI (`register_component`) e tratar o comportamento
//! à parte no seu `update()`, um [`Component`] junta os dois num único tipo que o
//! motor registra de uma vez via [`crate::GlacierUI::register`].

use crate::ContextMap;
use std::future::Future;
use std::pin::Pin;

/// Um efeito assíncrono que um componente solicita durante o `update`.
///
/// O motor o transforma num [`iced::Task`]; quando o future completa, o
/// [`EffectOutcome`] resultante é aplicado (via
/// [`crate::EngineMessage::EffectOutcome`]): seus pares `(chave, valor)` são
/// mesclados no contexto, o toast (se houver) é exibido, e a UI é reavaliada. É
/// a peça que deixa um componente disparar I/O (rede, disco, timers) e refletir
/// o resultado no estado — e pedir um toast do resultado — sem bloquear a thread
/// de UI.
pub enum Effect {
    /// Executa um future e aplica o [`EffectOutcome`] resultante.
    Perform(Pin<Box<dyn Future<Output = EffectOutcome> + Send>>),
    /// Ver [`Context::run_action`].
    Action { action: String, value: String },
}

/// O que um efeito assíncrono pede ao motor ao terminar, além de dados — o
/// mesmo vocabulário que o [`Context`] já expõe para o código síncrono de
/// `update()`, só que aplicado depois que o `future` resolve (quando não há mais
/// um `Context` vivo para chamar `ctx.show_toast`).
///
/// Todo `ctx.perform` devolve um `EffectOutcome`. Use os construtores
/// [`EffectOutcome::data`] / [`EffectOutcome::toast`] e o builder
/// [`EffectOutcome::with_toast`] para montá-lo:
///
/// ```ignore
/// // só dados
/// EffectOutcome::data(vec![("status".into(), "ok".into())])
/// // dados + toast do resultado
/// EffectOutcome::data(vec![("saved".into(), "true".into())])
///     .with_toast(ToastSpec::success(msg))
/// // só toast
/// EffectOutcome::toast(ToastSpec::error(msg))
/// ```
#[derive(Debug, Clone, Default)]
pub struct EffectOutcome {
    /// Pares `(chave, valor)` mesclados no contexto (como um `ContextPatch`).
    pub patch: Vec<(String, String)>,
    /// Toast a exibir ao terminar, se houver. Diálogo/navegação ficam de fora
    /// desta fase — dá pra acrescentar depois com o mesmo mecanismo.
    pub toast: Option<crate::toasts::ToastSpec>,
}

impl EffectOutcome {
    /// Só dados: mescla estes pares `(chave, valor)` no contexto, sem toast.
    pub fn data(patch: Vec<(String, String)>) -> Self {
        Self { patch, toast: None }
    }

    /// Só um toast, sem dados — para um efeito cujo resultado é apenas a
    /// notificação.
    pub fn toast(spec: crate::toasts::ToastSpec) -> Self {
        Self {
            patch: Vec::new(),
            toast: Some(spec),
        }
    }

    /// Anexa (ou substitui) o toast deste outcome — encadeável sobre
    /// [`EffectOutcome::data`].
    pub fn with_toast(mut self, spec: crate::toasts::ToastSpec) -> Self {
        self.toast = Some(spec);
        self
    }
}

/// Uma requisição de rede pedida pela camada Lua via `fetch(url, opts)`
/// (ver [`crate::luau`]). É acumulada no [`Context`] durante o `update` e
/// convertida pelo motor num efeito assíncrono (HTTP via [`crate::net`]); ao
/// completar, a corrotina Lua suspensa `id` é retomada com o [`FetchResult`].
#[derive(Debug, Clone)]
pub struct PendingFetch {
    /// Identifica a corrotina suspensa que espera esta resposta.
    pub(crate) id: u64,
    pub(crate) url: String,
    pub(crate) method: String,
    pub(crate) body: Option<String>,
    /// Corpo binário (de `body_base64` no `fetch`). Quando presente, vence o
    /// `body` textual — usado para enviar bytes arbitrários (ex.: um .zip) que
    /// não sobreviveriam à fronteira Lua↔Rust como String UTF-8.
    pub(crate) body_bytes: Option<Vec<u8>>,
    /// `fetch(url, { body_file = "/caminho" })`: o corpo é o conteúdo CRU deste arquivo, lido
    /// pelo motor na hora de enviar — sem passar por base64 nem pela memória do Lua. Vence
    /// `body` e `body_base64`.
    pub(crate) body_file: Option<String>,
    pub(crate) headers: Vec<(String, String)>,
    /// `fetch("file://…", { response = "base64" })`: lê o arquivo como bytes crus
    /// e devolve o conteúdo base64-encodado no `body` (em vez de UTF-8).
    pub(crate) response_base64: bool,
    /// `fetch(url, { timeout = 5000 })` — teto em milissegundos para a
    /// requisição inteira (conexão + resposta). Estourado, o resultado é um
    /// `FetchResult` com `ok = false` e `status = 0`. `None` = sem teto.
    pub(crate) timeout_ms: Option<u64>,
    /// `download_file(url, caminho, opts?)`: quando presente, o corpo da
    /// resposta é escrito CRU (sem passar por `String`/UTF-8) direto neste
    /// caminho — o `body` do `FetchResult` volta vazio. É o caminho para
    /// baixar um binário (uma thumbnail JPEG, por exemplo) sem corrompê-lo:
    /// `fetch` decodifica a resposta como texto (`String::from_utf8_lossy`),
    /// o que destrói bytes que não são UTF-8 válido.
    pub(crate) download_to: Option<String>,
    /// `fetch(url, { cookies = false })` desliga o jar: nada é enviado nem guardado.
    /// Ligado por padrão (ver `crate::net`, "Cookies").
    pub(crate) cookies: bool,
    /// `fetch(url, { signal = ctrl })`: o pedido termina com `ok = false` e
    /// `error = "cancelado"` quando alguém chama `ctrl:abort()`.
    pub(crate) abort: Option<AbortHandle>,
    /// `fetch(url, { on_progress = fn })`: o motor liga um canal e entrega cada [`Progress`]
    /// ao handler Lua (ver `EngineMessage::FetchProgress`). Quem usa a API Rust põe o
    /// callback direto em `progress`.
    pub(crate) progress: Option<ProgressFn>,
    /// `true` quando há um handler Lua `on_progress` esperando os eventos.
    pub(crate) wants_progress: bool,
    /// `fetch(url, { multipart = { fields = …, files = … } })`: o corpo é montado em
    /// `multipart/form-data` na hora de enviar, lendo os arquivos do disco.
    pub(crate) multipart: Option<Multipart>,
    /// `fetch(url, { max_redirects = 5 })`: segue até N redirecionamentos (301/302/303/307/308).
    /// `0` (padrão) devolve o 3xx como veio. Nunca desce de https para http, e um salto para
    /// OUTRO host esquece `Authorization` e `Cookie`.
    pub(crate) max_redirects: u32,
    /// `fetch(url, { max_bytes = N })`: teto para o corpo da RESPOSTA; passou, o pedido falha
    /// (`ok = false`) sem encher a memória nem o disco. `None` = sem teto.
    pub(crate) max_bytes: Option<u64>,
}

/// O que uma janela pede para si mesma ([`Context::minimize_window`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MinimizeRequest {
    Minimize,
    /// Desfaz o minimizar e traz a janela para a frente.
    Restore,
    /// Restaura se estiver minimizada; senão, minimiza.
    Toggle,
}

/// O pedido de tela cheia de uma janela para si mesma ([`Context::fullscreen_window`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FullscreenRequest {
    Enter,
    Exit,
    Toggle,
}

/// Qual lado da transferência um [`Progress`] mede.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressPhase {
    /// O corpo do pedido sendo enviado.
    Upload,
    /// O corpo da resposta sendo recebido.
    Download,
}

/// Quanto de um envio ou recebimento já passou: o que `on_progress` recebe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub phase: ProgressPhase,
    /// Bytes já transferidos.
    pub done: u64,
    /// Total de bytes, quando se sabe (o tamanho do corpo enviado; o `Content-Length`
    /// da resposta). `None` numa resposta sem `Content-Length`.
    pub total: Option<u64>,
}

/// O callback de progresso de um pedido. Roda na tarefa de rede (não na thread de UI),
/// no máximo ~20 vezes por segundo, mais uma última vez ao terminar cada fase.
#[derive(Clone)]
pub struct ProgressFn(pub(crate) std::sync::Arc<dyn Fn(Progress) + Send + Sync>);

impl ProgressFn {
    pub fn new(f: impl Fn(Progress) + Send + Sync + 'static) -> Self {
        Self(std::sync::Arc::new(f))
    }
}

impl std::fmt::Debug for ProgressFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProgressFn")
    }
}

/// O que um `multipart = { … }` do `fetch` descreve.
#[derive(Debug, Clone, Default)]
pub struct Multipart {
    /// Campos de texto, na ordem.
    pub fields: Vec<(String, String)>,
    /// Arquivos do disco, na ordem.
    pub files: Vec<MultipartFile>,
}

/// Um arquivo de um [`Multipart`].
#[derive(Debug, Clone)]
pub struct MultipartFile {
    /// O nome do campo do formulário.
    pub name: String,
    pub path: String,
    /// O nome que o servidor recebe; padrão: o último componente de `path`.
    pub filename: Option<String>,
    /// Padrão: `application/octet-stream`.
    pub content_type: Option<String>,
}

/// O lado que **cancela** de um `fetch` — o `abort_controller()` do Luau — e o futuro que
/// o lado que espera aguarda. Feito à mão (flag + wakers), sem `tokio::sync`, para
/// valer igual no alvo web.
#[derive(Debug, Clone, Default)]
pub struct AbortHandle(std::sync::Arc<AbortInner>);

#[derive(Debug, Default)]
struct AbortInner {
    abortado: std::sync::atomic::AtomicBool,
    wakers: std::sync::Mutex<Vec<std::task::Waker>>,
}

impl AbortHandle {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cancela: todo `fetch` que usa este controle termina como cancelado.
    pub fn abort(&self) {
        self.0
            .abortado
            .store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut w) = self.0.wakers.lock() {
            for waker in w.drain(..) {
                waker.wake();
            }
        }
    }

    pub fn is_aborted(&self) -> bool {
        self.0.abortado.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Um futuro que fica pronto quando alguém chama [`AbortHandle::abort`].
    pub fn wait(&self) -> impl std::future::Future<Output = ()> + Send + 'static {
        let h = self.clone();
        std::future::poll_fn(move |cx| {
            if h.is_aborted() {
                return std::task::Poll::Ready(());
            }
            if let Ok(mut w) = h.0.wakers.lock() {
                w.push(cx.waker().clone());
            }
            // Pode ter sido cancelado entre o teste e o registro.
            if h.is_aborted() {
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        })
    }
}

impl PendingFetch {
    pub(crate) fn new(
        id: u64,
        url: String,
        method: String,
        body: Option<String>,
        headers: Vec<(String, String)>,
    ) -> Self {
        Self {
            id,
            url,
            method,
            body,
            body_bytes: None,
            body_file: None,
            headers,
            response_base64: false,
            timeout_ms: None,
            download_to: None,
            cookies: true,
            abort: None,
            progress: None,
            wants_progress: false,
            multipart: None,
            max_redirects: 0,
            max_bytes: None,
        }
    }
}

/// Resultado de um `fetch`, entregue de volta à corrotina Lua como uma tabela
/// `{ ok, status, body, error }`.
#[derive(Debug, Clone)]
pub struct FetchResult {
    /// `true` se o status HTTP está em 2xx.
    pub ok: bool,
    /// Código de status HTTP (0 quando a requisição nem chegou a responder).
    pub status: u16,
    /// Corpo da resposta como texto.
    pub body: String,
    /// Mensagem de erro (vazia em caso de sucesso).
    pub error: String,
}

impl FetchResult {
    /// O pedido foi cancelado por `ctrl:abort()`: `ok = false`, `status = 0` e
    /// `error = "cancelado"`.
    pub fn cancelado() -> Self {
        Self::error("cancelado")
    }

    /// Um resultado de falha (sem resposta): `ok = false`, `status = 0`.
    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            status: 0,
            body: String::new(),
            error: msg.into(),
        }
    }
}

/// Um pedido de diálogo de arquivo/pasta **nativo do SO** feito pela camada
/// Lua via `open_file`/`open_files`/`save_file`/`pick_folder` (ver
/// [`crate::file_dialog`]). Acumulado no [`Context`] durante o `update` e
/// convertido pelo motor num efeito assíncrono; ao o usuário escolher (ou
/// cancelar), a corrotina Lua suspensa `id` é retomada com o
/// [`crate::file_dialog::FileDialogResult`] — mesmo papel de [`PendingFetch`]
/// para `fetch()`.
#[derive(Debug, Clone)]
pub struct PendingFileDialog {
    /// Identifica a corrotina suspensa que espera esta escolha.
    pub(crate) id: u64,
    pub(crate) spec: crate::file_dialog::FileDialogSpec,
}

/// Tipo de stream de vida longa aberto pela camada Lua: `sse` (só leitura,
/// Server-Sent Events sobre HTTP) ou `websocket` (bidirecional). Faz parte da
/// identidade da subscription do motor (ver [`crate::net::StreamKey`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StreamKind {
    /// Server-Sent Events: o motor lê o corpo HTTP evento a evento.
    Sse,
    /// WebSocket: leitura *e* envio (`conn:send`) sobre a mesma conexão.
    Ws,
}

/// Um stream de vida longa que a camada Lua pediu para abrir via `sse(url, ..)`
/// / `websocket(url, ..)`. Acumulado no [`Context`] durante o `update` e
/// convertido pelo motor numa `iced::Subscription` (ver [`crate::net`]); cada
/// evento recebido chama de volta o handler Lua registrado (`on_message`, …)
/// via [`Component::on_stream_event`]. Ao contrário de [`PendingFetch`], não é
/// one-shot: fica vivo emitindo eventos até fechar.
#[derive(Debug, Clone)]
pub struct StreamRequest {
    /// Identifica este stream dentro do componente dono (roteamento dos eventos
    /// e dos comandos de saída).
    pub(crate) id: u64,
    pub(crate) kind: StreamKind,
    pub(crate) url: String,
    pub(crate) headers: Vec<(String, String)>,
    /// `scope = "screen"`: o motor fecha este stream (entregando `on_close`)
    /// quando a navegação **sai** da tela dona. Sem isso o stream vive até a
    /// janela fechar.
    pub(crate) scope_screen: bool,
}

impl StreamRequest {
    pub(crate) fn new(
        id: u64,
        kind: StreamKind,
        url: String,
        headers: Vec<(String, String)>,
        scope_screen: bool,
    ) -> Self {
        Self {
            id,
            kind,
            url,
            headers,
            scope_screen,
        }
    }
}

/// Um temporizador de disparo único pedido pela camada Lua via
/// `after(ms, fn)` (ver [`crate::luau`]). Acumulado no [`Context`] durante o
/// `update` e convertido pelo motor num efeito assíncrono
/// (`tokio::time::sleep`); ao vencer, o handler Lua registrado sob `id` é
/// chamado via [`Component::resume_timer`] — mesmo espírito de
/// [`PendingFetch`], mas sem suspender a corrotina que o agendou (o script
/// que chama `after` continua no mesmo turno, como `sse`/`websocket`).
#[derive(Debug, Clone)]
pub struct PendingTimer {
    /// Identifica o handler Lua registrado que este temporizador dispara.
    pub(crate) id: u64,
    pub(crate) delay_ms: u64,
}

impl PendingTimer {
    pub(crate) fn new(id: u64, delay_ms: u64) -> Self {
        Self { id, delay_ms }
    }
}

/// Comando de saída para um stream já aberto, pedido pela camada Lua via
/// `conn:send(texto)` / `conn:close()`. Acumulado no [`Context`] e entregue
/// pelo motor à conexão viva (canal `mpsc` guardado quando o stream ficou
/// pronto).
#[derive(Debug, Clone)]
pub struct StreamCommand {
    pub(crate) id: u64,
    pub(crate) kind: StreamCommandKind,
    pub(crate) text: String,
}

impl StreamCommand {
    pub(crate) fn new(id: u64, kind: StreamCommandKind, text: String) -> Self {
        Self { id, kind, text }
    }
}

/// A ação de um [`StreamCommand`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamCommandKind {
    /// Envia `text` pela conexão (WebSocket). Sem efeito em SSE (só leitura).
    Send,
    /// Fecha a conexão.
    Close,
}

/// O que aconteceu num stream aberto pela camada Lua, entregue a
/// [`Component::on_stream_event`] para chamar o handler Lua correspondente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamEventKind {
    /// Conexão estabelecida (`on_open`).
    Open,
    /// Uma mensagem/evento chegou (`on_message`) — o texto vem em `data`.
    Message,
    /// Erro na conexão (`on_error`) — a mensagem vem em `data`.
    Error,
    /// Conexão encerrada (`on_close`).
    Closed,
}

/// De onde vem o XML de um componente.
pub enum Template {
    /// Caminho em disco — mantém o hot-reload do motor.
    File(String),
    /// Texto `.gv` embutido no binário (os builtins da lib, por exemplo).
    Inline(String),
}

/// Pedido de navegação feito por um componente, aplicado pelo motor depois.
pub enum Nav {
    To(String),
    Back,
}

/// O que um diálogo suspensivo devolve à corrotina que ficou esperando por ele.
///
/// # Por que existe (habilitador B da Onda 8)
///
/// Até a 0.93 esta resposta era um `bool`, porque o único diálogo suspensivo
/// era o `confirm()`. Um `prompt()` não cabe num booleano — e a forma geral já
/// existia **ao lado**, no `resume_file_dialog`, que retoma com uma string ou
/// `nil` desde que o `open_file()` nasceu. Este enum é as duas juntas.
///
/// A convenção do cancelamento é a que a camada Lua já tinha escrita: quem
/// desiste recebe `nil`, o mesmo silêncio que um `open_file()` cancelado dá.
/// [`DialogOutcome::Cancelled`] é esse `nil`, e [`DialogOutcome::Confirmed`]
/// com `false` é o `false` do `confirm()` — parecem a mesma coisa e não são,
/// porque em Luau `false` e `nil` são ambos falsos mas só um deles é "não
/// respondeu".
#[derive(Debug, Clone, PartialEq)]
pub enum DialogOutcome {
    /// `confirm{}`: o usuário escolheu, e a escolha é o booleano.
    Confirmed(bool),
    /// `prompt{}`: o usuário aceitou, e este é o valor que estava na chave.
    Value(String),
    /// Cancelou ou dispensou clicando fora — vira `nil` no lado Luau.
    Cancelled,
}

/// Pedido de diálogo feito por um componente (via [`Context::show_dialog`] /
/// [`Context::close_dialog`]), aplicado pelo motor depois — mesmo padrão de
/// [`Nav`].
pub enum DialogAction {
    Show(crate::dialogs::DialogSpec),
    /// Um diálogo **suspensivo** (camada Lua): carrega o `id` da corrotina que
    /// ficou suspensa à espera da resposta, e a **chave de retorno** que diz o
    /// que devolver a ela — `None` para o booleano do `confirm{}`, `Some(chave)`
    /// para o valor que o `prompt{}` lê do contexto no aceite (ver
    /// [`Context::show_dialog_resumable`] e [`DialogOutcome`]).
    ///
    /// Ao clicar num botão, o motor retoma essa corrotina em vez de despachar a
    /// `action` do botão como uma ação normal (o que [`DialogAction::Show`] faz).
    ShowResumable(crate::dialogs::DialogSpec, u64, Option<String>),
    /// Abre um `dialog(name = "…")` **declarado no markup**, pelo nome — o que
    /// `on_click = "dialog:nome"` faz, mas pedido de dentro de um handler
    /// ([`Context::open_dialog`]). Não suspende; o resultado é a ação do botão.
    OpenNamed(String),
    /// Como [`DialogAction::OpenNamed`], mas **suspensivo** (`open_dialog` do
    /// Luau): carrega o `id` da corrotina que espera. O clique num `choice(…,
    /// value = v)` retoma-a com `v`; qualquer outro botão, ou dispensar o
    /// diálogo, com `nil`.
    OpenNamedResumable(String, u64),
    Close,
}

/// De onde vem a UI de uma janela nova pedida por [`Context::open_window`].
///
/// O motor de origem (que atendeu o `update`) usa isto para materializar um
/// **novo** [`crate::GlacierUI`] independente para a janela — cada janela tem
/// seu próprio motor, sem estado compartilhado com a de origem.
pub enum WindowSource {
    /// Uma instância Rust de [`Component`] já pronta, registrada como tela
    /// inicial da nova janela. Caminho da API Rust
    /// ([`Context::open_window_component`]).
    Component(Box<dyn Component>),
    /// Um arquivo de template (`.gv`/`.xml`) carregado como tela inicial
    /// da nova janela. Caminho principal da API Lua (`open_window{ file = ... }`).
    File(String),
    /// O **nome** de um componente já registrado no motor de origem. Resolvido
    /// para o caminho do arquivo (via `registered_components`) na hora da
    /// drenagem, de modo que a nova janela o carregue do zero, isolada.
    Named(String),
    /// O **nome de uma tela** do app (`app(...)` raiz). A nova janela carrega o
    /// manifesto inteiro — telas, componentes e estilos globais — e abre na tela
    /// pedida; é o que um `Named` vira quando o motor de origem é um app.
    AppScreen(String),
}

/// Pedido de abrir uma nova janela, acumulado em [`Context`] durante o `update`
/// e aplicado pelo motor/daemon depois — mesmo padrão de [`Nav`]/[`DialogAction`].
///
/// Não deriva `Clone`/`Debug` porque [`WindowSource::Component`] carrega um
/// `Box<dyn Component>`; por isso o pedido nunca vira uma mensagem do iced —
/// vive no motor (`pending_windows`) até o daemon consumi-lo.
pub struct WindowSpec {
    /// A fonte da UI da nova janela.
    pub source: WindowSource,
    /// Título da janela (barra de título). `None` cai num default do daemon.
    pub title: Option<String>,
    /// Tamanho inicial `(largura, altura)` em px lógicos. `None` usa o default.
    pub size: Option<(f32, f32)>,
    /// Se a janela é redimensionável. Default `true`.
    pub resizable: bool,
    /// `Some(false)` abre a janela **sem a moldura do sistema** (borderless, para
    /// uma titlebar própria com `window:drag`/`window:close`); `None` deixa o
    /// padrão — e, havendo, o `decorations` que o app declarou.
    pub decorations: Option<bool>,
    /// Valores `(chave, valor)` semeados no contexto do motor da nova janela
    /// **antes** de seu componente inicializar — como passar parâmetros para a
    /// janela (`open_window({ file = ..., data = { url = ..., token = ... } })`
    /// na camada Lua). Vazio por padrão.
    pub data: Vec<(String, String)>,
    /// Os pares de [`Self::data`] que têm tipo ([`WindowSpec::with_value`]).
    pub(crate) tipados: Vec<(String, crate::Value)>,
}

impl WindowSpec {
    /// Nova janela mostrando uma instância Rust de [`Component`].
    pub fn component(comp: Box<dyn Component>) -> Self {
        Self::from_source(WindowSource::Component(comp))
    }

    /// Nova janela carregando um arquivo de template.
    pub fn file(path: impl Into<String>) -> Self {
        Self::from_source(WindowSource::File(path.into()))
    }

    /// Nova janela carregando um componente já registrado, pelo nome.
    pub fn named(name: impl Into<String>) -> Self {
        Self::from_source(WindowSource::Named(name.into()))
    }

    fn from_source(source: WindowSource) -> Self {
        Self {
            source,
            title: None,
            size: None,
            resizable: true,
            decorations: None,
            data: Vec::new(),
            tipados: Vec::new(),
        }
    }

    /// Semeia um par `(chave, valor)` no contexto da nova janela (encadeável).
    pub fn with_data(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let key = key.into();
        self.tipados.retain(|(k, _)| *k != key);
        self.data.push((key, value.into()));
        self
    }

    /// Como [`WindowSpec::with_data`], levando o **tipo** do valor: a verdade de
    /// um `if` na janela nova vem dele (o texto `"false"` é verdadeiro; o bool
    /// `false`, não).
    pub fn with_value(mut self, key: impl Into<String>, value: impl Into<crate::Value>) -> Self {
        let key = key.into();
        let value = value.into();
        self = self.with_data(key.clone(), value.to_text());
        self.tipados.push((key, value));
        self
    }

    /// Define o título da janela (encadeável).
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Define o tamanho inicial `(largura, altura)` (encadeável).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some((width, height));
        self
    }

    /// Liga ou desliga a moldura do sistema da janela (encadeável).
    pub fn decorations(mut self, decorations: bool) -> Self {
        self.decorations = Some(decorations);
        self
    }

    /// Define se a janela é redimensionável (encadeável).
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
}

/// Uma variável de contexto nomeada: agrupa a chave e o valor num único valor,
/// aplicado de uma vez com [`Context::set_var`]. Útil para declarar defaults de
/// forma legível em vez de repetir a chave string solta.
pub struct ContextVar {
    key: String,
    value: String,
}

impl ContextVar {
    /// Cria uma variável com sua chave e valor.
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }

    /// A chave (nome) da variável.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// O valor da variável.
    pub fn value(&self) -> &str {
        &self.value
    }
}

/// A ação na forma de chamada do `.gv` (`alternar(["3"])`, `salvar()`) no
/// protocolo de um componente Rust: `alternar:3`, `salvar`. Um texto vai como
/// está; outro valor, como o JSON dele (`true`, `3`). Qualquer outra ação passa
/// intacta. Ver [`Component::entende_chamada`].
pub fn acao_para_rust(action: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow;
    let Some(abre) = action.find('(') else {
        return Cow::Borrowed(action);
    };
    let nome = &action[..abre];
    if !action.ends_with(')')
        || nome.is_empty()
        || !nome.chars().all(|c| c.is_alphanumeric() || c == '_')
    {
        return Cow::Borrowed(action);
    }
    if abre + 2 == action.len() {
        return Cow::Owned(nome.to_string());
    }
    let Ok(serde_json::Value::Array(args)) =
        serde_json::from_str::<serde_json::Value>(&action[abre + 1..action.len() - 1])
    else {
        return Cow::Borrowed(action);
    };
    let mut out = nome.to_string();
    for a in args {
        out.push(':');
        match a {
            serde_json::Value::String(s) => out.push_str(&s),
            outro => out.push_str(&outro.to_string()),
        }
    }
    Cow::Owned(out)
}

/// [`acao_para_rust`] só quando `comp` não entende a forma de chamada.
pub(crate) fn acao_para<'a>(comp: &dyn Component, action: &'a str) -> std::borrow::Cow<'a, str> {
    if comp.entende_chamada() {
        std::borrow::Cow::Borrowed(action)
    } else {
        acao_para_rust(action)
    }
}

/// Um `import_component`/`unload_component` pedido pela camada Luau.
#[derive(Debug, Clone)]
pub(crate) enum PendingImport {
    /// Carrega o componente e retoma a corrotina `id` com o resultado.
    Load {
        id: u64,
        /// O alias de um `lazy_import` ou, com `alias`, o caminho do `.gv`.
        target: String,
        alias: Option<String>,
    },
    Unload(String),
}

/// Acesso restrito ao estado do motor entregue ao componente durante
/// `init`/`update`. Expõe só o necessário (ler/escrever dados e pedir
/// navegação), evitando o conflito de borrow que existiria ao passar o
/// `GlacierUI` inteiro.
pub struct Context<'a> {
    /// O contexto do motor — cada chave com o seu tipo ([`crate::ctx_types`]).
    pub(crate) data: &'a mut ContextMap,
    /// O tipo do valor que o widget que disparou esta entrada escreve (`None` =
    /// texto). Lido por [`Context::set_input`]; ver [`crate::widget::InputKind`].
    pub(crate) input_hint: Option<crate::ctx_types::Tag>,
    /// O texto do valor desse evento: copiá-lo para o contexto com
    /// [`Context::set`] mantém o tipo.
    pub(crate) input_value: Option<String>,
    pub(crate) nav: Option<Nav>,
    pub(crate) effects: Vec<Effect>,
    pub(crate) dialog: Option<DialogAction>,
    pub(crate) toasts: Vec<crate::toasts::ToastSpec>,
    /// `import_component`/`unload_component` da camada Luau, na ordem pedida.
    pub(crate) imports: Vec<PendingImport>,
    /// Requisições de rede pedidas via `fetch` na camada Lua, transformadas em
    /// efeitos assíncronos pelo motor após o `update`.
    pub(crate) fetches: Vec<PendingFetch>,
    /// Diálogos de arquivo/pasta nativos pedidos via
    /// [`Context::show_file_dialog_resumable`]; o motor os converte em
    /// efeitos assíncronos (via [`crate::file_dialog::run`]) após o
    /// `update`.
    pub(crate) file_dialogs: Vec<PendingFileDialog>,
    /// Streams de vida longa (`sse`/`websocket`) que a camada Lua pediu para
    /// abrir; o motor os converte em subscriptions após o `update`.
    pub(crate) streams: Vec<StreamRequest>,
    /// Comandos de saída (`conn:send`/`conn:close`) para streams já abertos.
    pub(crate) stream_cmds: Vec<StreamCommand>,
    /// Temporizadores (`after`) pedidos pela camada Lua; o motor os agenda
    /// como efeitos assíncronos após o `update`.
    pub(crate) timers: Vec<PendingTimer>,
    /// Novas janelas pedidas via [`Context::open_window`]; o motor as drena para
    /// `pending_windows` e o daemon as abre após o `update`.
    pub(crate) windows: Vec<WindowSpec>,
    /// Mensagens para OUTRAS janelas pedidas via [`Context::broadcast`]; o motor
    /// as drena para `pending_broadcasts` e o daemon/runtime as entrega ao
    /// [`Component::on_broadcast`] das demais janelas após o `update`.
    pub(crate) broadcasts: Vec<BroadcastMessage>,
    /// Eventos do próprio app (`app.emit("...")`): chegam de volta a
    /// `on_app_event`/`on_broadcast` nesta janela antes da reavaliação.
    pub(crate) app_events: Vec<BroadcastMessage>,
    /// Notificações **nativas do SO** pedidas via [`Context::notify`]; o motor as
    /// drena após o `update` e as entrega ao SO (via `notify-rust`, fora da
    /// thread de UI). Ver [`NotificationSpec`].
    pub(crate) notifications: Vec<NotificationSpec>,
    pub(crate) clipboard_writes: Vec<String>,
    /// Pedido de fechar a **própria** janela ([`Context::close_window`]); o motor
    /// o expõe via `take_close_requested` e o daemon/runtime fecha a janela dona
    /// deste motor após o `update` (o motor isolado não conhece o próprio `Id`).
    pub(crate) close_self: bool,
    /// Pedido de minimizar ou restaurar a **própria** janela; o último vence.
    pub(crate) minimize_self: Option<MinimizeRequest>,
    /// Pedido de tela cheia para a **própria** janela; o último vence.
    pub(crate) fullscreen_self: Option<FullscreenRequest>,
    pub(crate) fullscreen_target: String,
    /// O gancho `on_back` não tinha nada para fechar ([`Context::back_unhandled`]).
    pub(crate) sem_volta: bool,
    /// Appends incrementais a `textarea`s pedidos via [`Context::append_textarea`]
    /// (`(binding, text)`); o motor os aplica ao `text_editor::Content` após o
    /// `update`, sem recriar o buffer. Ver `append_textarea` no prelúdio Lua.
    pub(crate) editor_appends: Vec<(String, String)>,
    /// Estilo visual pedido via [`Context::set_style`] (`set_style(nome)` na
    /// camada Luau); o motor o aplica após o `update` (ou após o `init`).
    pub(crate) style: Option<String>,
    /// Viewport atual `(largura, altura)` em px lógicos, lido por
    /// `Context::viewport` (a camada Lua expõe isto via `viewport()`). Só o
    /// motor escreve aqui (ver [`Context::set_viewport`]); um componente lê.
    pub(crate) viewport: (f32, f32),
    /// A instância do componente que disparou esta ação (Frente 2 do
    /// `TODO.md`): o motor a tira do dono `Comp@@<inst>::acao`, e o runtime Luau
    /// liga o `ctx.<chave de state>` dela à chave `__estado.<inst>.<chave>`.
    pub(crate) instancia: Option<String>,
    /// A chamada de um **comando de ViewModel**: o componente dono, a instância, a
    /// declaração (o módulo e os nomes) e as props resolvidas daquela instância.
    ///
    /// `Some` só quando o prefixo da ação (`Comp@@<inst>::adicionar`) é um
    /// componente com `viewmodel` e o nome é um comando dele — o caso em que o dono
    /// continua sendo a TELA (é na VM dela que o módulo é carregado, para os
    /// `require` do ViewModel serem os mesmos dos handlers antigos), mas o que roda
    /// não é um handler global: é o comando, com um `vm` montado para esta instância.
    /// Ver `docs/PLANO_VIEWMODEL.md`.
    pub(crate) vm: Option<VmChamada>,
}

/// Uma ação que é comando do ViewModel de um componente. Ver [`Context::vm`].
#[derive(Debug, Clone)]
#[doc(hidden)]
pub struct VmChamada {
    pub(crate) componente: String,
    pub(crate) instancia: String,
    pub(crate) declaracao: std::sync::Arc<crate::viewmodel::Declaracao>,
    /// As props da instância, como a última avaliação as resolveu (`nome`, `valor`,
    /// `tipo`) — `vm.props.x` lê daqui, e só leitura.
    pub(crate) props: PropsMontadas,
    /// A primeira montagem desta instância, ou uma prop de `reset_on` que mudou desde a
    /// passada anterior: manda apagar o estado e rodar o `init` de novo. Só a passada de
    /// montagem usa — o despacho de um comando nunca reinicia nada.
    pub(crate) reinicia: bool,
}

/// Uma prop de instância como a última avaliação a resolveu: nome, texto canônico no
/// contexto e tipo. É o que `vm.props.x` lê e o que `reset_on` compara.
pub(crate) type PropMontada = (String, String, Option<crate::ctx_types::Tag>);

/// As props de uma instância montada, na ordem do contrato.
pub(crate) type PropsMontadas = Vec<PropMontada>;

/// O que uma passada de montagem de ViewModels devolve ao motor.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct ResultadoDaPassada {
    /// Algum valor de estado ou de derivado mudou: o motor reavalia a árvore quando há.
    pub(crate) mudou: bool,
    /// De que cada instância calculada nesta passada dependeu. O motor guarda e, na
    /// próxima, pula a instância cujas dependências não mudaram.
    pub(crate) deps: Vec<DepsDaInstancia>,
}

/// O que o cálculo de uma instância de ViewModel leu: as chaves do `ctx` (com o valor
/// que tinham ao fim da passada) e se leu as props. É a base de "recalcular só o que
/// mudou".
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct DepsDaInstancia {
    pub(crate) instancia: String,
    pub(crate) le_props: bool,
    pub(crate) chaves: Vec<(String, Option<String>)>,
}

/// Uma notificação **nativa do sistema operacional**, pedida via
/// [`Context::notify`] (`notify(opts)` na camada Lua). Diferente de um toast
/// (efêmero, desenhado dentro da própria janela pelo iced), esta é entregue ao
/// SO — central de notificações do freedesktop/D-Bus no Linux, WinRT no Windows,
/// `NSUserNotification` no macOS — pelo backend `notify-rust`, e sobrevive à
/// janela estar minimizada ou em outro workspace. Use para eventos que o
/// usuário quer saber mesmo sem olhar para o app (ex.: um deploy terminou).
#[derive(Debug, Clone, Default)]
pub struct NotificationSpec {
    /// Título em negrito da notificação (a primeira linha). Vazio é aceito.
    pub title: String,
    /// Corpo/descrição (as linhas seguintes). Vazio é aceito.
    pub body: String,
    /// Nome do app exibido/associado à notificação. `None` deixa o padrão do
    /// backend (`notify-rust` usa o nome do executável). Vale setar quando o
    /// nome do binário não é o nome de exibição desejado — ou quando o ambiente
    /// de desktop **filtra** notificações pela identidade do app (alguns
    /// GNOME/extensões descartam notificações cujo `app_name` casa com um
    /// `.desktop` instalado); um nome de exibição que não casa evita o descarte.
    pub app_name: Option<String>,
    /// Ícone da notificação: um nome de ícone do tema (ex.: `"rustploy-gui"`) ou
    /// um caminho de arquivo. `None` deixa o padrão do backend.
    pub icon: Option<String>,
}

/// Uma mensagem de uma janela para as demais, pedida via [`Context::broadcast`]
/// (`broadcast(event, payload)` na camada Lua). `payload` é uma string livre —
/// na prática JSON, para carregar dados estruturados; a janela receptora a
/// recebe em [`Component::on_broadcast`] (o [`crate::luau::LuauComponent`]
/// decodifica o JSON numa tabela Lua antes de chamar `on_broadcast`).
#[derive(Debug, Clone)]
pub struct BroadcastMessage {
    /// Nome do evento (ex.: `"project_created"`), roteado pela janela receptora.
    pub event: String,
    /// Carga do evento — string livre; convenção: JSON.
    pub payload: String,
}

impl<'a> Context<'a> {
    /// Cria um contexto novo espelhando `data`, com todos os acumuladores
    /// (efeitos, fetches, streams, …) vazios. Ponto único de construção para
    /// que adicionar um acumulador não force editar cada call-site.
    /// O tipo de cada chave mora no próprio `data`: um `true` gravado num turno
    /// volta como `true` no seguinte.
    pub(crate) fn new(data: &'a mut ContextMap) -> Self {
        Self {
            data,
            input_hint: None,
            input_value: None,
            nav: None,
            effects: Vec::new(),
            dialog: None,
            toasts: Vec::new(),
            imports: Vec::new(),
            fetches: Vec::new(),
            file_dialogs: Vec::new(),
            streams: Vec::new(),
            stream_cmds: Vec::new(),
            timers: Vec::new(),
            windows: Vec::new(),
            broadcasts: Vec::new(),
            app_events: Vec::new(),
            notifications: Vec::new(),
            clipboard_writes: Vec::new(),
            close_self: false,
            minimize_self: None,
            fullscreen_self: None,
            fullscreen_target: String::new(),
            sem_volta: false,
            editor_appends: Vec::new(),
            style: None,
            viewport: (0.0, 0.0),
            instancia: None,
            vm: None,
        }
    }

    /// Define o viewport atual `(largura, altura)`, lido por scripts Luau via
    /// `viewport()`. Chamado pelo motor antes de rodar o componente — não é
    /// para uso de código de `update()`.
    pub(crate) fn set_viewport(&mut self, vp: (f32, f32)) {
        self.viewport = vp;
    }

    /// Lê um valor do contexto de estado.
    pub fn get(&self, key: &str) -> Option<&String> {
        self.data.get(key)
    }

    /// Define/atualiza um valor do contexto de estado (visível aos templates).
    /// É uma escrita **de texto**: apaga o tipo que a chave tinha, e o script a
    /// lê de volta como string. Para gravar com tipo, [`Context::set_bool`] e
    /// [`Context::set_number`].
    ///
    /// Uma exceção, para o repasse de sempre (`ctx.set(acao, valor)`): dentro do
    /// evento de um widget com tipo (`checkbox`, `toggle`, `slider`…), gravar o
    /// próprio valor do evento leva o tipo dele — senão desmarcar uma caixa
    /// gravaria o texto "false", que é um texto não vazio, portanto verdadeiro.
    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        let tag = self
            .input_hint
            .filter(|_| self.input_value.as_deref() == Some(value.as_str()));
        self.data.insert_tagged(key.to_string(), value, tag);
    }

    /// Grava um [`crate::Value`] com o tipo dele (`false` para um número sem
    /// texto, que não é gravado).
    pub fn set_value(&mut self, key: &str, value: impl Into<crate::Value>) -> bool {
        self.data.insert_value(key.to_string(), value)
    }

    /// O valor de `key` com o tipo com que foi gravado.
    pub fn get_value(&self, key: &str) -> Option<crate::Value> {
        self.data.value(key)
    }

    /// A escrita do **valor de um widget** quando o app não tem handler próprio
    /// (`ctx[ação] = valor`): grava com o tipo que o widget declarou (`true` de um
    /// checkbox, `3` de um slider), ou como texto se o widget não tem tipo.
    pub fn set_input(&mut self, key: &str, value: &str) {
        let tag = self.input_hint;
        // Dentro de um `each`, o vínculo é o campo do item (`lista.3.nome`).
        if self.data.insert_no_caminho(key, value, tag) {
            return;
        }
        self.set_tagged(key, value.to_string(), tag);
    }

    /// Grava um booleano: o markup vê `"true"`/`"false"` e o script Luau lê de
    /// volta `true`/`false`.
    pub fn set_bool(&mut self, key: &str, value: bool) {
        self.set_tagged(key, value.to_string(), Some(crate::ctx_types::Tag::Bool));
    }

    /// Grava um número: o markup vê o texto canônico (`3`, `3.5`) e o script Luau
    /// lê de volta um `number`. `NaN` e `±inf` não têm representação e não são
    /// gravados (devolve `false`).
    pub fn set_number(&mut self, key: &str, value: f64) -> bool {
        match crate::ctx_types::numero_para_texto(value) {
            Some(texto) => {
                self.set_tagged(key, texto, Some(crate::ctx_types::Tag::Number));
                true
            }
            None => false,
        }
    }

    /// Grava um dado estruturado como JSON: o markup vê o texto JSON (é o formato
    /// que `items=`/`:options` esperam) e o script Luau lê de volta uma **tabela**.
    /// Só vale para listas e objetos; um escalar (`3`, `"x"`) não é tabela e
    /// devolve `Err`.
    pub fn set_json<T: serde::Serialize>(
        &mut self,
        key: &str,
        value: &T,
    ) -> std::result::Result<(), serde_json::Error> {
        let json = serde_json::to_value(value)?;
        if !json.is_array() && !json.is_object() {
            return Err(serde::ser::Error::custom(
                "set_json: só uma lista ou um objeto cabe numa chave JSON",
            ));
        }
        self.data.insert_json(key.to_string(), json);
        Ok(())
    }

    /// Lê `key` como JSON e a converte em `T`, se ela guardar um JSON desse tipo.
    pub fn get_json<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_str(self.data.get(key)?).ok()
    }

    /// O booleano de `key`, se ela guarda `"true"`/`"false"`.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        match self.data.get(key)?.as_str() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    }

    /// O número de `key`, se ela guarda um número finito.
    pub fn get_number(&self, key: &str) -> Option<f64> {
        crate::ctx_types::texto_para_numero(self.data.get(key)?)
    }

    /// Grava `texto` com a tag `tag` (`None` = string). Ponto único da escrita
    /// tipada pelo texto canônico (ver `ctx_types`).
    pub(crate) fn set_tagged(
        &mut self,
        key: &str,
        texto: String,
        tag: Option<crate::ctx_types::Tag>,
    ) {
        self.data.insert_tagged(key.to_string(), texto, tag);
    }

    /// O tipo com que `key` foi gravada (`None` = texto ou ausente).
    pub(crate) fn tag_of(&self, key: &str) -> Option<crate::ctx_types::Tag> {
        self.data.tag(key)
    }

    /// Aplica uma [`ContextVar`] (chave + valor) ao contexto.
    pub fn set_var(&mut self, var: &ContextVar) {
        self.data
            .insert_tagged(var.key.clone(), var.value.clone(), None);
    }

    /// Pede ao motor para navegar para outra tela após o `update`.
    pub fn navigate_to(&mut self, screen: &str) {
        self.nav = Some(Nav::To(screen.to_string()));
    }

    /// Pede ao motor para voltar à tela anterior após o `update`.
    pub fn navigate_back(&mut self) {
        self.nav = Some(Nav::Back);
    }

    /// Pede ao motor para trocar o estilo visual (ver [`crate::style`]) após o
    /// `update`: um declarado pelo app com `link(rel = style, as = nome)` ou um
    /// builtin (`fusion-dark`). Chamado no `init`, vale já no primeiro quadro —
    /// é como um app aplica o modo claro/escuro que o usuário salvou. Nome
    /// desconhecido é logado e ignorado, como a ação `style:<nome>`.
    pub fn set_style(&mut self, name: &str) {
        self.style = Some(name.to_string());
    }

    /// Pede ao motor para exibir um diálogo modal (ver [`crate::dialogs`])
    /// sobreposto à tela atual após o `update`. Substitui qualquer diálogo já
    /// em exibição.
    pub fn show_dialog(&mut self, spec: crate::dialogs::DialogSpec) {
        self.dialog = Some(DialogAction::Show(spec));
    }

    /// Como [`Context::show_dialog`], mas para um diálogo **suspensivo** da
    /// camada Lua: além de exibir o diálogo, associa-o à corrotina suspensa
    /// `id`, que o motor retoma quando o usuário escolher um botão.
    ///
    /// `resume_key` diz **o que** devolver a essa corrotina:
    ///
    /// - `None` — o `confirm{}`: um booleano, confirmar → `true`,
    ///   cancelar/dispensar → `false`.
    /// - `Some(chave)` — o `prompt{}`: o valor que estiver nessa chave de
    ///   contexto no instante do aceite, e `nil` se o usuário desistir.
    ///
    /// A chave é o mecanismo inteiro do diálogo com campo (Onda 8), e é por
    /// isso que ele **não** exige estado por instância: o que o usuário digita
    /// mora no contexto como o de qualquer `textinput`, e o aceite só lê de
    /// lá. Uso interno da [`crate::luau::LuauComponent`]; um `Component` Rust
    /// usa [`Context::show_dialog`] com botões que roteiam ações.
    pub(crate) fn show_dialog_resumable(
        &mut self,
        spec: crate::dialogs::DialogSpec,
        id: u64,
        resume_key: Option<String>,
    ) {
        self.dialog = Some(DialogAction::ShowResumable(spec, id, resume_key));
    }

    /// Pede ao motor para fechar o diálogo em exibição (se houver) após o
    /// `update`, sem despachar nenhuma ação de botão.
    /// Abre o `dialog(name = "…")` declarado no markup, como `dialog:nome` faz de
    /// um `on_click`. As chaves `__dialog.*` escritas antes da chamada chegam ao
    /// corpo (é como o handler o semeia). Um nome que não existe é ignorado em
    /// silêncio, como na ação `dialog:`.
    pub fn open_dialog(&mut self, name: impl Into<String>) {
        self.dialog = Some(DialogAction::OpenNamed(name.into()));
    }

    /// Como [`Context::open_dialog`], mas associa o diálogo à corrotina Lua
    /// suspensa `id` (o `open_dialog` do Luau): ela é retomada com o `value` do
    /// `choice` clicado, ou com `nil` (outro botão, fundo, nome inexistente).
    pub fn open_dialog_resumable(&mut self, name: impl Into<String>, id: u64) {
        self.dialog = Some(DialogAction::OpenNamedResumable(name.into(), id));
    }

    pub fn close_dialog(&mut self) {
        self.dialog = Some(DialogAction::Close);
    }

    /// Pede ao motor para mostrar um diálogo de arquivo/pasta **nativo do
    /// SO** (ver [`crate::file_dialog`]) e associa-o à corrotina Lua
    /// suspensa `id` — mesmo papel de [`Context::show_dialog_resumable`],
    /// para `open_file`/`open_files`/`save_file`/`pick_folder`. Uso interno
    /// da [`crate::luau::LuauComponent`].
    pub(crate) fn show_file_dialog_resumable(
        &mut self,
        spec: crate::file_dialog::FileDialogSpec,
        id: u64,
    ) {
        self.file_dialogs.push(PendingFileDialog { id, spec });
    }

    /// Pede ao motor/daemon para abrir uma **nova janela** após o `update`,
    /// descrita por [`WindowSpec`]. A janela é atendida por um [`crate::GlacierUI`]
    /// novo e independente (contexto/estado isolados da janela de origem).
    ///
    /// ```ignore
    /// // arquivo de template numa janela de 400x300 intitulada "Detalhe"
    /// ctx.open_window(WindowSpec::file("telas/detalhe.gv").title("Detalhe").size(400.0, 300.0));
    /// ```
    pub fn open_window(&mut self, spec: WindowSpec) {
        self.windows.push(spec);
    }

    /// Atalho de [`Context::open_window`] para abrir uma janela mostrando uma
    /// instância Rust de [`Component`] — o caminho da API Rust.
    pub fn open_window_component(&mut self, comp: Box<dyn Component>) {
        self.windows.push(WindowSpec::component(comp));
    }

    /// Envia uma mensagem `(event, payload)` para as **outras** janelas abertas
    /// (não para a própria). O daemon/runtime a entrega ao
    /// [`Component::on_broadcast`] de cada uma após o `update`. `payload` é uma
    /// string livre (convenção: JSON); na camada Lua, `broadcast(event, tabela)`
    /// serializa a tabela em JSON automaticamente.
    ///
    /// ```ignore
    /// ctx.broadcast("project_created", r#"{"id":"42","name":"api"}"#);
    /// ```
    pub fn broadcast(&mut self, event: impl Into<String>, payload: impl Into<String>) {
        self.broadcasts.push(BroadcastMessage {
            event: event.into(),
            payload: payload.into(),
        });
    }

    /// Emite um evento para o componente da própria janela. O corpo de um
    /// componente pode declarar `on_app_event = acao()`; um handler global pode
    /// usar `app.emit("fechar")` para fechá-lo sem escrever no estado interno.
    pub fn emit_app_event(&mut self, event: impl Into<String>, payload: impl Into<String>) {
        self.app_events.push(BroadcastMessage {
            event: event.into(),
            payload: payload.into(),
        });
    }

    /// Pede ao motor para emitir uma **notificação nativa do sistema operacional**
    /// (ver [`NotificationSpec`]) após o `update`. Ao contrário de
    /// [`Context::show_toast`] — desenhado dentro da própria janela pelo iced —,
    /// esta vai para a central de notificações do SO e aparece mesmo com o app
    /// minimizado ou em outro workspace. O motor a entrega fora da thread de UI
    /// (o backend `notify-rust` é síncrono/bloqueante); é acumulativa, como o
    /// toast, e não realimenta nada de volta ao componente.
    ///
    /// ```ignore
    /// ctx.notify(NotificationSpec { title: "Deploy".into(), body: "api está no ar".into() });
    /// ```
    pub fn notify(&mut self, spec: NotificationSpec) {
        self.notifications.push(spec);
    }

    /// Copia `text` para a área de transferência do sistema após o `update`
    /// (`copy(texto)` no Luau). É o par programático do `clipboard:<chave>`
    /// embutido: aceita um valor qualquer — inclusive o de um item de
    /// `ForEach`, que não está no contexto global. Não há retorno de sucesso
    /// (o iced não o informa); combine com [`Context::show_toast`] para avisar.
    pub fn copy_to_clipboard(&mut self, text: impl Into<String>) {
        self.clipboard_writes.push(text.into());
    }

    /// Pede para fechar a **própria** janela após o `update` (equivalente ao
    /// `window:close`, mas disparável de dentro do componente/Lua). O motor
    /// isolado não conhece o próprio `window::Id`; quem fecha é o daemon/runtime,
    /// ao consumir `take_close_requested`. Útil logo após um [`Context::broadcast`]
    /// para dispensar uma janela auxiliar (ex.: um formulário) ao concluir.
    pub fn close_window(&mut self) {
        self.close_self = true;
    }

    /// Pede para minimizar, restaurar ou alternar a **própria** janela após o
    /// `update`. Quem o faz é o daemon, como em [`Context::close_window`].
    pub fn minimize_window(&mut self, request: MinimizeRequest) {
        self.minimize_self = Some(request);
    }

    /// Pede para a **própria** janela entrar na tela cheia, sair dela ou alternar, após o
    /// `update`. O estado fica em [`crate::daemon::WINDOW_FULLSCREEN_KEY`].
    pub fn fullscreen_window(&mut self, request: FullscreenRequest) {
        self.fullscreen_self = Some(request);
    }

    /// Como [`Context::fullscreen_window`], mas só o nó de `id` ocupa a janela enquanto a tela
    /// cheia dura: o `requestFullscreen` de um elemento, no HTML.
    pub fn fullscreen_node(&mut self, request: FullscreenRequest, id: &str) {
        self.fullscreen_window(request);
        self.fullscreen_target = id.to_string();
    }

    /// Dentro de [`Component::on_back`]: a tela não tinha nada para fechar. Com o botão Voltar
    /// do Android, o app vai então para o segundo plano; no desktop, nada acontece. Em Luau, é
    /// o `on_back()` devolver `false`. Fora do `on_back`, não tem efeito.
    pub fn back_unhandled(&mut self) {
        self.sem_volta = true;
    }

    /// Anexa `text` ao fim do buffer do `textarea` ligado a `binding` (ver
    /// `append_textarea` no prelúdio Lua). O motor faz o insert incremental no
    /// [`iced::widget::text_editor::Content`] após o `update` e sincroniza
    /// `data[binding]` — não recria o buffer (preserva scroll; O(text)).
    pub fn append_textarea(&mut self, binding: impl Into<String>, text: impl Into<String>) {
        self.editor_appends.push((binding.into(), text.into()));
    }

    /// Pede ao motor para mostrar um toast (ver [`crate::toasts`]) após o
    /// `update`. Ao contrário de [`Context::show_dialog`], é cumulativo — não
    /// substitui nenhum toast já em exibição, e pode ser chamado mais de uma
    /// vez no mesmo `update` para empilhar vários.
    pub fn show_toast(&mut self, spec: crate::toasts::ToastSpec) {
        self.toasts.push(spec);
    }

    /// Agenda um efeito assíncrono: o `future` roda no executor do `iced` e, ao
    /// completar, seu [`EffectOutcome`] é aplicado (dados mesclados no contexto,
    /// toast exibido se houver) e a UI é reavaliada. Use para rede, disco e
    /// qualquer I/O sem bloquear a UI.
    ///
    /// O `future` devolve um [`EffectOutcome`] — dados a mesclar e, opcionalmente,
    /// um toast do resultado. Monte-o com [`EffectOutcome::data`] /
    /// [`EffectOutcome::toast`] / [`EffectOutcome::with_toast`].
    ///
    /// ```ignore
    /// fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
    ///     if action == "load" {
    ///         // só dados
    ///         ctx.perform(async {
    ///             let body = fetch().await;
    ///             EffectOutcome::data(vec![
    ///                 ("status".into(), "ok".into()),
    ///                 ("body".into(), body),
    ///             ])
    ///         });
    ///     }
    ///     if action == "save" {
    ///         // dados + toast do resultado
    ///         ctx.perform(async {
    ///             let msg = save().await;
    ///             EffectOutcome::data(vec![("saved".into(), "true".into())])
    ///                 .with_toast(ToastSpec::success(msg))
    ///         });
    ///     }
    /// }
    /// ```
    pub fn perform<F>(&mut self, future: F)
    where
        F: Future<Output = EffectOutcome> + Send + 'static,
    {
        self.effects.push(Effect::Perform(Box::pin(future)));
    }

    /// Dispara uma ação do markup depois do `update`, como se um widget a disparasse com este
    /// valor. É como um componente em Rust avisa quem o usa: a ação chega numa prop
    /// (`on_change = salvar()`) e volta por aqui.
    pub fn run_action(&mut self, action: impl Into<String>, value: impl Into<String>) {
        let (action, value) = (action.into(), value.into());
        if !action.is_empty() {
            self.effects.push(Effect::Action { action, value });
        }
    }

    /// Agenda um efeito que produz um único par `(chave, valor)`.
    pub fn perform_one<F>(&mut self, future: F)
    where
        F: Future<Output = (String, String)> + Send + 'static,
    {
        self.effects.push(Effect::Perform(Box::pin(async move {
            EffectOutcome::data(vec![future.await])
        })));
    }
}

/// Encapsula a UI, o comportamento e o estado próprio de um componente.
///
/// Se o `template()` (`Template::File`) carrega um `script` Luau,
/// `GlacierUI::register` liga esse script como uma camada sobre os hooks
/// deste `Component`: por ação, a função Lua de mesmo nome vence se
/// existir; senão o hook Rust correspondente (`update`, `init`,
/// `on_form_submit`, `on_broadcast`) roda no lugar (ver
/// [`crate::luau::LuauComponent::wrap`]). Um `Component` sem `script`
/// funciona exatamente como antes.
pub trait Component {
    /// Nome único, usado para registrar o template e rotear as ações.
    fn name(&self) -> &str;

    /// A UI deste componente.
    fn template(&self) -> Template;

    /// Semeia o contexto com o estado inicial (opcional).
    fn init(&mut self, _ctx: &mut Context) {}

    /// Sub-componentes que este componente possui. Ao registrar o pai, o motor
    /// registra cada filho em cascata (template + `init`), e as ações vindas da
    /// UI de um filho (referenciado por `Component(name = "...")`) são roteadas
    /// para o `update` do próprio filho.
    ///
    /// Padrão: sem filhos.
    fn children(&self) -> Vec<Box<dyn Component>> {
        Vec::new()
    }

    /// Reage a uma ação vinda da sua própria UI.
    ///
    /// `value` vem preenchido em inputs (`UiInputChanged`); é `None` em
    /// cliques (`UiClick`).
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context);

    /// `true` se o `update` deste componente entende a ação **na forma de
    /// chamada** do `.gv` com os argumentos em JSON (`salvar(["3",true])`) — o
    /// componente Luau. Padrão `false`: o motor entrega a um componente Rust a
    /// forma de sempre, `salvar:3:true` (ver [`acao_para_rust`]), e
    /// `salvar()` chega como `salvar`.
    fn entende_chamada(&self) -> bool {
        false
    }

    /// Reage ao `onSubmit` de um `Form` (veja [`crate::forms::Form`]). Ao
    /// contrário de `update` — que recebe todo o resto (cliques, `onChange`,
    /// drag-and-drop, ...) — Enter num `formControl` ou um botão de submit
    /// dentro de um `Form` chegam aqui, não em `update`: a atualização de
    /// cada campo e a submissão do formulário nunca competem pelo mesmo
    /// `match`. `action` é a string do `onSubmit` (já sem o namespace do
    /// componente). Padrão: no-op — componentes sem formulário não precisam
    /// implementar. Um jeito comum de implementar é só delegar pra closure
    /// registrada via `FormBuilder::on_submit`:
    /// ```ignore
    /// fn on_form_submit(&mut self, _action: &str, ctx: &mut Context) {
    ///     self.form.submit(ctx);
    /// }
    /// ```
    fn on_form_submit(&mut self, _action: &str, _ctx: &mut Context) {}

    /// Reage a um envio de `Form` que **falhou** as `rules` declaradas nos
    /// seus controles. O motor já publicou `{error_prefix}{campo}` para cada
    /// campo (o que acende `{erro_campo}` no markup e o `:invalid` no `.gss`);
    /// isto é o gancho para o *extra* — um `toast`, focar o primeiro campo
    /// ruim, telemetria. `errors_json` é um array JSON
    /// `[{"campo":"nome","msg":"..."}]` na ordem do documento. Padrão: no-op.
    /// Só dispara no caminho validado (algum controle tem `rules`); um `Form`
    /// sem `rules` mantém o contrato antigo e cai sempre em `on_form_submit`.
    fn on_form_validation_error(&mut self, _action: &str, _errors_json: &str, _ctx: &mut Context) {}

    /// Roda uma regra `fn:NOME` de um `rules="..."`: recebe o valor atual do
    /// campo, devolve `Some(mensagem)` quando inválido ou `None` quando ok. O
    /// motor chama isto durante a validação de um `Form`, depois das regras
    /// embutidas. Padrão: `None` (nenhuma regra script). A
    /// [`crate::luau::LuauComponent`] despacha para a função global de mesmo
    /// nome.
    fn validate_field(&mut self, _rule: &str, _value: &str, _ctx: &mut Context) -> Option<String> {
        None
    }

    /// Retoma um `fetch` assíncrono que completou: o motor entrega o `id` da
    /// requisição (ver [`PendingFetch`]) e o [`FetchResult`]. Componentes que
    /// não fazem rede não precisam implementar. A [`crate::luau::LuauComponent`]
    /// usa isto para retomar a corrotina Lua suspensa no ponto do `fetch`,
    /// passando o resultado — o que dá a aparência de `async/await`.
    fn resume_fetch(&mut self, _id: u64, _result: &FetchResult, _ctx: &mut Context) {}

    /// O `fetch` `id` (com `on_progress`) avançou: bytes enviados ou recebidos até agora.
    /// A [`crate::luau::LuauComponent`] chama o `on_progress` do script.
    fn on_fetch_progress(&mut self, _id: u64, _progress: Progress, _ctx: &mut Context) {}

    /// Retoma a corrotina suspensa num `confirm{}`/`prompt{}` (ver
    /// [`Context::show_dialog_resumable`]) com a resposta do usuário — ver
    /// [`DialogOutcome`] para as três formas que ela pode ter. Só a
    /// [`crate::luau::LuauComponent`] implementa — é o que faz esses diálogos
    /// parecerem síncronos (`local ok = confirm{...}`, `local nome =
    /// prompt{...}`), suspendendo no clique e retomando com a resposta.
    /// Componentes Rust usam diálogos por-ação.
    fn resume_dialog(&mut self, _id: u64, _outcome: DialogOutcome, _ctx: &mut Context) {}

    /// Retoma a corrotina suspensa num `open_file`/`open_files`/`save_file`/
    /// `pick_folder` (ver [`Context::show_file_dialog_resumable`]) com o
    /// resultado do diálogo de arquivo/pasta nativo — caminho(s) escolhido(s),
    /// ou nada se o usuário cancelou. Só a [`crate::luau::LuauComponent`]
    /// implementa; componentes Rust não têm hoje um jeito resumível de pedir
    /// este diálogo (mesma limitação que `confirm()` tem pro lado Rust).
    fn resume_file_dialog(
        &mut self,
        _id: u64,
        _result: &crate::file_dialog::FileDialogResult,
        _ctx: &mut Context,
    ) {
    }

    /// Entrega um evento de um stream de vida longa (`sse`/`websocket`) aberto
    /// pelo componente: o `id` da requisição (ver [`StreamRequest`]), o que
    /// aconteceu ([`StreamEventKind`]) e, para `Message`/`Error`, o texto em
    /// `data` (vazio para `Open`/`Closed`). Componentes sem streams não
    /// precisam implementar. A [`crate::luau::LuauComponent`] usa isto para chamar
    /// o handler Lua registrado (`on_message`, `on_open`, `on_error`,
    /// `on_close`), que pode escrever em `ctx` como qualquer ação.
    fn on_stream_event(
        &mut self,
        _id: u64,
        _kind: StreamEventKind,
        _data: &str,
        _ctx: &mut Context,
    ) {
    }

    /// Dispara o handler de um temporizador (`after(ms, fn)`, ver
    /// [`PendingTimer`]) cujo prazo venceu: o motor entrega o `id` do
    /// temporizador. Componentes sem timers não precisam implementar. A
    /// [`crate::luau::LuauComponent`] usa isto para chamar o handler Lua
    /// registrado, exatamente como um evento de stream.
    fn resume_timer(&mut self, _id: u64, _ctx: &mut Context) {}

    /// Descarta o módulo de ViewModel carregado de `arquivo`. Chamado pelo hot reload
    /// quando um `.vm.luau` muda: a VM da tela memoiza os módulos por arquivo, e sem
    /// isto a tela continuaria rodando o comando do módulo antigo para sempre. Só a
    /// [`crate::luau::LuauComponent`] tem o que fazer; os demais são no-op.
    fn esquece_viewmodel(&mut self, _arquivo: &str) {}

    /// Cancela as consultas em voo de uma instância de ViewModel que saiu da tela. Uma
    /// resposta que ainda chegue é descartada.
    #[doc(hidden)]
    fn cancela_consultas(&mut self, _instancia: &str) {}

    /// A passada de MONTAGEM dos ViewModels desta tela: para cada instância montada pela
    /// última avaliação, apaga o estado e roda o `init` se a instância é nova ou uma prop
    /// de `reset_on` mudou, e recalcula os derivados. Devolve o que o motor precisa saber
    /// (mudou alguma coisa → reavaliar) — o laço que estabiliza é do motor, não daqui.
    ///
    /// Existe como hook do trait porque é a VM da TELA que carrega o módulo (para os
    /// `require` do ViewModel serem os mesmos objetos que os handlers da tela já usam), e
    /// só [`crate::luau::LuauComponent`] tem uma. Componente sem script não roda nada: o
    /// motor avisa uma vez por tela.
    fn roda_viewmodels(
        &mut self,
        _chamadas: &[VmChamada],
        _ctx: &mut Context,
    ) -> ResultadoDaPassada {
        ResultadoDaPassada::default()
    }

    /// Recebe uma mensagem enviada por **outra** janela via [`Context::broadcast`]
    /// (`broadcast(event, payload)` na camada Lua). `event` roteia o tratamento;
    /// `payload` é a carga (convenção: JSON). Componentes que não escutam
    /// broadcasts não precisam implementar. A [`crate::luau::LuauComponent`] usa
    /// isto para chamar a função Lua global `on_broadcast(event, payload)` — com
    /// `payload` já decodificado de JSON para uma tabela Lua —, que pode escrever
    /// em `ctx` como qualquer ação (montar um card, exibir um toast, etc.).
    fn on_broadcast(&mut self, _event: &str, _payload: &str, _ctx: &mut Context) {}

    /// Evento emitido pelo próprio app (`app.emit("...")` na camada Lua).
    /// Ação declarada em markup (`on_app_event = acao()`) é processada na
    /// avaliação; um componente Rust também pode reagir aqui.
    fn on_app_event(&mut self, _event: &str, _payload: &str, _ctx: &mut Context) {}

    /// Chamado uma única vez quando a janela dona deste componente está sendo
    /// **descartada** (fechada de verdade — não ao recolher para a bandeja, em
    /// que o motor segue vivo). É o momento de liberar o que o script abriu:
    /// fechar `sse`/`websocket` (`conn:close()`), limpar estado. A
    /// [`crate::luau::LuauComponent`] chama a função Lua global `on_destroy()`.
    /// A janela já está saindo: mudanças em `ctx` não são mais desenhadas, e só
    /// efeitos de rede (`fetch`, `conn:send`) ainda valem — ex.: avisar o servidor.
    fn on_destroy(&mut self, _ctx: &mut Context) {}

    /// Chamado quando a navegação (script ou `navigate_to=` do markup) **chega** a
    /// esta tela, depois da troca. Não roda para a tela inicial — ali vale o
    /// `init()`. A [`crate::luau::LuauComponent`] chama a função Lua global
    /// `on_enter()`: o lugar natural para abrir streams com `scope = "screen"`.
    fn on_enter(&mut self, _ctx: &mut Context) {}

    /// Chamado quando a navegação **sai** desta tela, antes da troca (a tela
    /// ainda é a atual). A [`crate::luau::LuauComponent`] chama a função Lua
    /// global `on_leave()`. Logo depois o motor fecha os streams da tela com
    /// `scope = "screen"`, entregando o `on_close` de cada um. Cobre a navegação
    /// do script e a do markup (`navigate_to=`); `GlacierUI::navigate_to`
    /// chamado direto pelo app Rust não passa por aqui.
    fn on_leave(&mut self, _ctx: &mut Context) {}

    /// Chamado quando o usuário pede para **voltar** (Backspace, `Alt+←`, o botão "voltar" do
    /// mouse ou o do Android) e a pilha de navegação do motor está **vazia**.
    /// É o gancho dos apps de tela única, que guardam o próprio caminho (a
    /// visão, o item selecionado, a aba) em chaves do contexto: o motor não sabe
    /// para onde voltar, a tela sabe. A [`crate::luau::LuauComponent`] chama a
    /// função Lua global `on_back()`. Com histórico, o motor volta a tela por
    /// conta própria (rodando `on_leave`/`on_enter`) e este gancho **não** roda.
    ///
    /// Se não havia nada para fechar, chame [`Context::back_unhandled`] (em Luau, devolva
    /// `false`): é o que deixa o Voltar do Android sair do app. O padrão já o faz.
    fn on_back(&mut self, ctx: &mut Context) {
        ctx.back_unhandled();
    }

    /// Fontes contínuas de eventos externos (sockets, timers, watchers) que
    /// alimentam o contexto. Mapeie cada stream para
    /// [`crate::EngineMessage::ContextPatch`] e o motor mesclará os pares no
    /// contexto e reavaliará a UI a cada item. O motor agrega as subscriptions
    /// de todos os componentes registrados em [`crate::GlacierUI::subscription`].
    ///
    /// Padrão: nenhuma subscription.
    fn subscription(&self) -> iced::Subscription<crate::EngineMessage> {
        iced::Subscription::none()
    }
}

#[cfg(test)]
mod testes_acao_para_rust {
    use super::acao_para_rust;

    #[test]
    fn chamada_vira_o_protocolo_do_rust() {
        assert_eq!(acao_para_rust(r#"alternar(["3"])"#), "alternar:3");
        assert_eq!(acao_para_rust(r#"mover(["a", 2, true])"#), "mover:a:2:true");
        assert_eq!(acao_para_rust("salvar()"), "salvar");
        // O que não é forma de chamada passa intacto.
        assert_eq!(acao_para_rust("ir:painel"), "ir:painel");
        assert_eq!(acao_para_rust("window:resize:nw"), "window:resize:nw");
        assert_eq!(acao_para_rust("salvar"), "salvar");
    }
}
