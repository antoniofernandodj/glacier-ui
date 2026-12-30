//! Com a libmpv e o `ffmpeg` da máquina. Sem um deles, os testes avisam e passam; com
//! `GLACIER_MEDIA_EXIGIR=1`, como na CI, falham.

use std::io::{self, Read, Seek, SeekFrom};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use glacier_media::mpv::{Opcoes, Pintura, disponivel, motor_com};
use glacier_media::{
    Aviso, Cancelador, Comando, Encaixe, Estado, EstiloDaLegenda, Faixa, Fonte, LegendaInicial,
    Midia, Sessao, Status, Tamanho, TipoDeErro, TipoDeFaixa,
};

const PRAZO: Duration = Duration::from_secs(30);

/// `false` pula o teste.
fn pronto() -> bool {
    let ffmpeg = Command::new("ffmpeg")
        .arg("-version")
        .output()
        .map(drop)
        .map_err(|e| format!("ffmpeg: {e}"));
    let Err(falta) = disponivel().map_err(|e| e.to_string()).and(ffmpeg) else {
        return true;
    };
    assert!(
        std::env::var_os("GLACIER_MEDIA_EXIGIR").is_none(),
        "{falta}"
    );
    eprintln!("PULADO: {falta}");
    false
}

struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Self {
        let p = std::env::temp_dir().join(format!("glacier-media-{nome}-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        Self(p)
    }

    fn escrever(&self, nome: &str, dados: impl AsRef<[u8]>) -> PathBuf {
        let p = self.0.join(nome);
        std::fs::write(&p, dados).unwrap();
        p
    }

    /// Dois segundos de vídeo e som. `Err` se este `ffmpeg` não tem o codificador.
    fn gerar(&self, nome: &str, args: &[&str]) -> Result<PathBuf, String> {
        let p = self.0.join(nome);
        let entrada = [
            "-f",
            "lavfi",
            "-i",
            "testsrc2=s=352x288:r=25:d=2",
            "-f",
            "lavfi",
            "-i",
            "sine=440:d=2",
        ];
        let saida = Command::new("ffmpeg")
            .args(["-y", "-nostdin", "-loglevel", "error"])
            .args(entrada)
            .args(args)
            .arg(&p)
            .output()
            .unwrap();
        if saida.status.success() {
            Ok(p)
        } else {
            Err(String::from_utf8_lossy(&saida.stderr).into_owned())
        }
    }

    fn mp4(&self) -> PathBuf {
        self.gerar("base.mp4", &["-c:v", "mpeg4", "-g", "5", "-c:a", "aac"])
            .unwrap()
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sessao(midia: Midia) -> (Sessao, Receiver<Aviso>) {
    let (envia, avisos) = channel();
    let s = Sessao::nova(
        motor_com(Opcoes {
            som: false,
            placa: false,
            ..Opcoes::default()
        }),
        move |a| drop(envia.send(a)),
    );
    s.tamanho(Some(Tamanho::new(176, 144)));
    s.abrir(midia);
    (s, avisos)
}

fn esperar(s: &Sessao, o_que: &str, mut basta: impl FnMut(&Estado) -> bool) -> Estado {
    let e = s.esperar(PRAZO, |e| e.status == Status::Falhou || basta(e));
    let e = e.unwrap_or_else(|| panic!("{o_que}: parou em {:?}", s.estado()));
    assert_eq!(e.erro, None, "{o_que}");
    e
}

fn ate(o_que: &str, mut basta: impl FnMut() -> bool) {
    let prazo = Instant::now() + PRAZO;
    while !basta() {
        assert!(Instant::now() < prazo, "{o_que}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Há cor no meio do quadro: um quadro preto também tem número.
fn tem_imagem(s: &Sessao) -> bool {
    let q = s.tela().atual();
    q.numero > 0
        && q.pixels[q.passo * (q.tamanho.altura as usize / 2)..][..q.passo]
            .iter()
            .any(|b| *b > 40)
}

#[test]
fn a_matriz_de_formatos() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("formatos");
    // Nome, argumentos, codec de vídeo e de áudio.
    let formatos: &[(&str, &str, &str, &str)] = &[
        (
            "h264.mp4",
            "-c:v libx264 -pix_fmt yuv420p -c:a aac",
            "h264",
            "aac",
        ),
        (
            "h265.mkv",
            "-c:v libx265 -pix_fmt yuv420p10le -c:a ac3",
            "hevc",
            "ac3",
        ),
        (
            "av1.mkv",
            "-c:v libaom-av1 -cpu-used 8 -c:a libopus",
            "av1",
            "opus",
        ),
        ("vp8.webm", "-c:v libvpx -c:a libvorbis", "vp8", "vorbis"),
        (
            "vp9.webm",
            "-c:v libvpx-vp9 -deadline realtime -c:a libopus",
            "vp9",
            "opus",
        ),
        (
            "xvid.avi",
            "-c:v mpeg4 -vtag XVID -c:a libmp3lame",
            "mpeg4",
            "mp3",
        ),
        ("h263.3gp", "-c:v h263 -c:a aac -ar 8000", "h263", "aac"),
        (
            "mov.mov",
            "-c:v mjpeg -pix_fmt yuvj420p -c:a pcm_s16le",
            "mjpeg",
            "pcm_s16le",
        ),
        ("wmv.wmv", "-c:v wmv2 -c:a wmav2", "wmv2", "wmav2"),
        (
            "flv.flv",
            "-c:v flv -c:a libmp3lame -ar 44100",
            "flv1",
            "mp3",
        ),
        ("mpeg2.mpg", "-c:v mpeg2video -c:a mp2", "mpeg2video", "mp2"),
        (
            "mpeg2.ts",
            "-c:v mpeg2video -c:a eac3",
            "mpeg2video",
            "eac3",
        ),
        (
            "theora.ogv",
            "-c:v libtheora -c:a libvorbis",
            "theora",
            "vorbis",
        ),
        ("so_audio.mp3", "-vn -c:a libmp3lame", "", "mp3"),
        ("so_audio.flac", "-vn -c:a flac", "", "flac"),
    ];
    std::thread::scope(|escopo| {
        for lote in formatos.chunks(formatos.len().div_ceil(4)) {
            let pasta = &pasta;
            escopo.spawn(move || {
                for (nome, args, video, audio) in lote {
                    let args: Vec<_> = args.split(' ').collect();
                    match pasta.gerar(nome, &args) {
                        Ok(p) => conferir_formato(&p, nome, video, audio),
                        Err(e) => {
                            assert!(
                                std::env::var_os("GLACIER_MEDIA_EXIGIR").is_none(),
                                "{nome}: {e}"
                            );
                            eprintln!("PULADO {nome}: {e}");
                        }
                    }
                }
            });
        }
    });
}

fn conferir_formato(arquivo: &Path, nome: &str, video: &str, audio: &str) {
    let (s, _) = sessao(Midia::arquivo(arquivo));
    let e = esperar(&s, nome, |e| e.status == Status::Tocando && e.posicao > 0.1);
    let faixas = s.faixas();
    let codec = |t| {
        faixas
            .selecionada(t)
            .and_then(|f| f.codec.clone())
            .unwrap_or_default()
    };
    assert_eq!(
        (
            codec(TipoDeFaixa::Video).as_str(),
            codec(TipoDeFaixa::Audio).as_str()
        ),
        (video, audio),
        "{nome}"
    );
    let duracao = e.duracao.unwrap_or_else(|| panic!("{nome}: sem duração"));
    assert!((1.5..3.0).contains(&duracao), "{nome}: {duracao} s");
    if !video.is_empty() {
        ate(&format!("{nome}: sem imagem"), || tem_imagem(&s));
    }
    s.comando(Comando::IrPara(0.0));
    esperar(&s, nome, |e| e.posicao < 0.5);
    esperar(&s, nome, |e| e.status == Status::Terminada);
    s.fechar();
}

#[test]
fn controles_faixas_e_legenda() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("controles");
    let srt = pasta.escrever(
        "l.srt",
        "1\n00:00:00,000 --> 00:00:09,000\nAÇÃO AÇÃO AÇÃO\n",
    );
    let duas = "-map 0:v -map 1:a -map 1:a -c:v mpeg4 -g 5 -c:a ac3 -metadata:s:a:0 language=eng -metadata:s:a:1 language=por";
    let filme = pasta
        .gerar("duas faixas é.mkv", &duas.split(' ').collect::<Vec<_>>())
        .unwrap();
    let mut midia = Midia::arquivo(&filme).inicio(1.0).pausada(true);
    midia.idiomas_de_audio = vec!["por".into()];
    let (s, avisos) = sessao(midia);
    esperar(&s, "abrir pausada", |e| {
        e.status == Status::Pausada && e.posicao >= 0.9
    });
    assert_eq!(s.faixas().selecionada(TipoDeFaixa::Audio).unwrap().id, 2);
    let video = s.faixas().selecionada(TipoDeFaixa::Video).unwrap().clone();
    assert_eq!(
        (video.tamanho, video.quadros_por_segundo),
        (Some((352, 288)), Some(25.0))
    );
    ate("sem imagem", || tem_imagem(&s));

    // Tudo com o vídeo parado: o quadro muda, e a sessão avisa.
    let antes = s.tela().atual();
    s.comando(Comando::AdicionarLegenda {
        arquivo: srt,
        titulo: Some("Minha".into()),
        idioma: Some("pt".into()),
        codificacao: None,
        selecionar: true,
    });
    ate("a legenda não entrou", || {
        s.faixas().selecionada(TipoDeFaixa::Legenda).is_some()
    });
    let legenda = s
        .faixas()
        .selecionada(TipoDeFaixa::Legenda)
        .unwrap()
        .clone();
    assert_eq!(
        (legenda.titulo.as_deref(), legenda.idioma.as_deref()),
        (Some("Minha"), Some("pt"))
    );
    assert!(legenda.externa);
    ate("a legenda não apareceu no quadro", || {
        s.tela().atual().pixels != antes.pixels
    });
    avisos.try_iter().for_each(drop);
    s.tamanho(Some(Tamanho::new(320, 100)));
    ate("não pintou no tamanho novo", || {
        s.tela().atual().tamanho == Tamanho::new(320, 100)
    });
    ate("não avisou do quadro", || {
        avisos.try_iter().any(|a| a == Aviso::Quadro)
    });

    // 352×288 em 320×100: sobra dos lados, até o filme cobrir ou esticar. Repinta parado.
    let na_borda = || s.tela().atual().pixels[(50 * 320 + 4) * 4..][..3] != [0, 0, 0];
    assert!(!na_borda());
    for (encaixe, cheio) in [
        (Encaixe::Cobrir, true),
        (Encaixe::Caber, false),
        (Encaixe::Esticar, true),
        (Encaixe::Caber, false),
        (Encaixe::Original, true),
    ] {
        s.comando(Comando::Encaixar(encaixe));
        ate("não mudou o encaixe", || na_borda() == cheio);
    }

    s.comando(Comando::Selecionar(TipoDeFaixa::Legenda, None));
    ate("a legenda não saiu", || {
        s.faixas().selecionada(TipoDeFaixa::Legenda).is_none()
    });
    s.comando(Comando::Selecionar(TipoDeFaixa::Audio, Some(1)));
    ate("o áudio não trocou", || {
        s.faixas()
            .selecionada(TipoDeFaixa::Audio)
            .is_some_and(|f| f.id == 1)
    });
    s.comando(Comando::Selecionar(TipoDeFaixa::Audio, Some(77)));
    ate("aceitou uma faixa que não existe", || {
        avisos
            .try_iter()
            .any(|a| matches!(a, Aviso::ComandoRecusado(_)))
    });

    // A repetição volta ao começo, e não ao ponto em que abriu.
    s.comando(Comando::Repetir(true));
    s.comando(Comando::Tocar);
    esperar(&s, "tocar", |e| e.posicao > 1.5);
    esperar(&s, "repetir do começo", |e| e.posicao < 0.8);
    s.comando(Comando::Repetir(false));
    s.comando(Comando::Velocidade(4.0));
    esperar(&s, "terminar", |e| e.status == Status::Terminada);
    s.comando(Comando::Avancar(-1.0));
    esperar(&s, "recuar do fim", |e| e.status == Status::Tocando);
    esperar(&s, "terminar de novo", |e| e.status == Status::Terminada);
    s.comando(Comando::Tocar);
    esperar(&s, "recomeçar", |e| {
        e.status == Status::Tocando && e.posicao < 1.0
    });

    // Outra mídia na mesma sessão, sem nada da anterior.
    s.abrir(Midia::arquivo(pasta.mp4()));
    esperar(&s, "trocar", |e| {
        e.status == Status::Tocando && e.velocidade == 1.0
    });
    assert_eq!(s.faixas().de(TipoDeFaixa::Audio).count(), 1);
    s.comando(Comando::Parar);
    esperar(&s, "parar", |e| e.status == Status::Ociosa);
    s.fechar();
}

/// Um arquivo que para no meio, à espera de dados, como um torrent.
struct Travada {
    arquivo: std::fs::File,
    lidos: Arc<AtomicUsize>,
    solta: Arc<(Mutex<bool>, Condvar)>,
    trava: Arc<AtomicBool>,
}

impl Fonte for Travada {
    fn tamanho(&self) -> Option<u64> {
        self.arquivo.metadata().ok().map(|d| d.len())
    }
    fn ler(&mut self, destino: &mut [u8]) -> io::Result<usize> {
        if self.trava.load(SeqCst) {
            let (solta, mudou) = &*self.solta;
            let _solta = mudou.wait_while(solta.lock().unwrap(), |s| !*s).unwrap();
            return Err(io::Error::other("cancelada"));
        }
        let n = self.arquivo.read(destino)?;
        self.lidos.fetch_add(n, SeqCst);
        Ok(n)
    }
    fn ir_para(&mut self, posicao: u64) -> io::Result<()> {
        self.arquivo.seek(SeekFrom::Start(posicao)).map(drop)
    }
    fn cancelador(&self) -> Option<Cancelador> {
        let solta = self.solta.clone();
        Some(Box::new(move || {
            *solta.0.lock().unwrap() = true;
            solta.1.notify_all();
        }))
    }
}

#[test]
fn fonte_do_app() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("fonte");
    let arquivo = pasta.mp4();
    let (lidos, trava) = (
        Arc::new(AtomicUsize::new(0)),
        Arc::new(AtomicBool::new(false)),
    );
    let (l, t) = (lidos.clone(), trava.clone());
    let midia = Midia::fonte(move || {
        Ok(Travada {
            arquivo: std::fs::File::open(&arquivo)?,
            lidos: l.clone(),
            solta: Arc::default(),
            trava: t.clone(),
        })
    });
    let (s, _) = sessao(midia.clone());
    let e = esperar(&s, "tocar da fonte", |e| {
        e.status == Status::Tocando && e.posicao > 0.1
    });
    assert!(e.pode_avancar && lidos.load(SeqCst) > 0);
    s.comando(Comando::IrPara(1.5));
    esperar(&s, "avançar na fonte", |e| e.posicao >= 1.0);
    s.fechar();

    // Presa numa leitura que nunca chega: fechar não pode esperar por ela.
    trava.store(true, SeqCst);
    let (s, _) = sessao(midia);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(s.estado().status, Status::Abrindo);
    let (envia, fechou) = channel();
    std::thread::spawn(move || {
        s.fechar();
        envia.send(()).unwrap();
    });
    fechou
        .recv_timeout(Duration::from_secs(5))
        .expect("fechar ficou preso na leitura");

    let quebrada = Midia::fonte(|| -> io::Result<Travada> { panic!("um erro do app") });
    let (s, _) = sessao(quebrada);
    let e = s
        .esperar(PRAZO, |e| e.status == Status::Falhou)
        .expect("o pânico não virou falha");
    assert_eq!(e.erro.unwrap().tipo, TipoDeErro::Leitura);
}

/// Nada que um arquivo diga pode levar a outro arquivo ou a um endereço.
#[test]
fn arquivo_que_aponta_para_outro_nao_abre() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("apontam");
    let isca = pasta.mp4();
    let isca = isca.display();
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    ouvinte.set_nonblocking(true).unwrap();
    let url = format!("http://{}/x.mp4", ouvinte.local_addr().unwrap());
    let hls = |alvo: &str| {
        format!(
            "#EXTM3U\n#EXT-X-TARGETDURATION:2\n#EXT-X-MEDIA-SEQUENCE:0\n#EXTINF:2,\n{alvo}\n#EXT-X-ENDLIST\n"
        )
    };
    let casos = [
        ("m3u local", format!("#EXTM3U\n{isca}\n")),
        ("m3u de rede", format!("#EXTM3U\n{url}\n")),
        (
            "pls",
            format!("[playlist]\nFile1={url}\nNumberOfEntries=1\n"),
        ),
        ("hls local", hls("base.mp4")),
        ("hls de rede", hls(&url)),
        ("edl local", format!("# mpv EDL v0\n{isca}\n")),
        ("edl de rede", format!("# mpv EDL v0\n{url}\n")),
        (
            "cue",
            "FILE \"base.mp4\" MP3\nTRACK 01 AUDIO\nINDEX 01 00:00:00\n".into(),
        ),
        ("ffconcat", "ffconcat version 1.0\nfile base.mp4\n".into()),
        (
            "ffconcat de rede",
            format!("ffconcat version 1.0\nfile {url}\n"),
        ),
        (
            "dash",
            format!(
                "<?xml version=\"1.0\"?><MPD xmlns=\"urn:mpeg:dash:schema:mpd:2011\" type=\"static\" mediaPresentationDuration=\"PT2S\"><Period><AdaptationSet mimeType=\"video/mp4\"><Representation id=\"1\" bandwidth=\"1\"><BaseURL>{url}</BaseURL></Representation></AdaptationSet></Period></MPD>"
            ),
        ),
    ];
    // O nome engana, como num torrent: tudo é `.mkv`. E com a extensão certa também não abre.
    for (i, (nome, conteudo)) in casos.iter().enumerate() {
        let extensao = nome
            .split(' ')
            .next()
            .unwrap()
            .replace("hls", "m3u8")
            .replace("dash", "mpd");
        for extensao in ["mkv", &extensao] {
            let arquivo = pasta.escrever(&format!("{i}.{extensao}"), conteudo);
            let (s, _) = sessao(Midia::arquivo(&arquivo));
            let e = s.esperar(PRAZO, |e| !matches!(e.status, Status::Abrindo));
            let e = e.unwrap_or_else(|| panic!("{nome} .{extensao}: ficou abrindo"));
            assert_eq!(
                e.status,
                Status::Falhou,
                "{nome} .{extensao}: {e:?}, {:?}",
                s.faixas()
            );
            s.fechar();
            assert!(ouvinte.accept().is_err(), "{nome} .{extensao}: foi à rede");
        }
    }
    // A pasta de um vídeo não carrega nada junto.
    pasta.escrever("base.srt", "1\n00:00:00,000 --> 00:00:09,000\noi\n");
    let (s, _) = sessao(Midia::arquivo(pasta.0.join("base.mp4")));
    esperar(&s, "abrir ao lado de uma legenda", |e| {
        e.status == Status::Tocando
    });
    assert_eq!(s.faixas().de(TipoDeFaixa::Legenda).count(), 0);
}

#[test]
fn erros_que_a_pessoa_entende() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("erros");
    for (arquivo, tipo) in [
        (pasta.escrever("lixo.mkv", [7u8; 9000]), TipoDeErro::Formato),
        (pasta.escrever("vazio.mp4", ""), TipoDeErro::Formato),
        (pasta.0.join("nao_existe.mkv"), TipoDeErro::Leitura),
    ] {
        let (s, _) = sessao(Midia::arquivo(&arquivo));
        let e = s
            .esperar(PRAZO, |e| e.status == Status::Falhou)
            .unwrap_or_else(|| panic!("{arquivo:?}"));
        assert_eq!(e.erro.unwrap().tipo, tipo, "{arquivo:?}");
        // E a sessão segue servindo.
        s.abrir(Midia::arquivo(pasta.mp4()));
        esperar(&s, "abrir depois da falha", |e| e.status == Status::Tocando);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn servidor_local() {
    use std::io::Write;
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("http");
    let dados = std::fs::read(pasta.mp4()).unwrap();
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/filme?x=1", ouvinte.local_addr().unwrap());
    std::thread::spawn(move || {
        for fluxo in ouvinte.incoming() {
            let (mut fluxo, dados) = (fluxo.unwrap(), dados.clone());
            std::thread::spawn(move || {
                let mut pedido = [0; 4096];
                let n = fluxo.read(&mut pedido).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&pedido[..n]).to_ascii_lowercase();
                let de = pedido
                    .split("bytes=")
                    .nth(1)
                    .and_then(|r| r.split('-').next()?.parse().ok())
                    .unwrap_or(0);
                let _ = write!(
                    fluxo,
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {de}-{}/{}\r\n\r\n",
                    dados.len() - de,
                    dados.len() - 1,
                    dados.len()
                );
                let _ = fluxo.write_all(&dados[de..]);
            });
        }
    });
    let (s, _) = sessao(Midia::endereco(url));
    let e = esperar(&s, "tocar do servidor", |e| {
        e.status == Status::Tocando && e.posicao > 0.1
    });
    assert!(e.pode_avancar);
    ate("sem imagem", || tem_imagem(&s));
}

/// Um servidor de torrent: do meio em diante até os três quartos, as peças nunca chegam. Devolve o endereço e
/// quantos pedidos já vieram.
#[cfg(target_os = "linux")]
fn servidor_que_trava(dados: Vec<u8>) -> (String, Arc<AtomicUsize>) {
    use std::io::Write;
    let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/filme", ouvinte.local_addr().unwrap());
    let pedidos = Arc::new(AtomicUsize::new(0));
    let conta = pedidos.clone();
    std::thread::spawn(move || {
        for fluxo in ouvinte.incoming() {
            conta.fetch_add(1, SeqCst);
            let (mut fluxo, dados) = (fluxo.unwrap(), dados.clone());
            std::thread::spawn(move || {
                let mut pedido = [0; 4096];
                let n = fluxo.read(&mut pedido).unwrap_or(0);
                let pedido = String::from_utf8_lossy(&pedido[..n]).to_ascii_lowercase();
                let total = dados.len();
                let mut de = pedido
                    .split("bytes=")
                    .nth(1)
                    .and_then(|r| r.split('-').next()?.parse().ok())
                    .unwrap_or(0);
                let _ = write!(
                    fluxo,
                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {de}-{}/{total}\r\n\r\n",
                    total - de,
                    total - 1,
                );
                while de < total {
                    let ate = (de + 16384).min(total);
                    if ate > total / 2 && de < total / 4 * 3 {
                        std::thread::sleep(PRAZO * 4);
                    }
                    if fluxo.write_all(&dados[de..ate]).is_err() {
                        return;
                    }
                    de = ate;
                }
            });
        }
    });
    (url, pedidos)
}

/// Quem pulou para onde o torrent não chegou, e mudou de ideia, não espera as peças do primeiro pulo. O
/// app não percebe a reabertura: nem o estado de quem abre, nem as faixas e legendas perdidas.
#[cfg(target_os = "linux")]
#[test]
fn um_pulo_larga_a_leitura_presa() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("preso");
    let longo = [
        "-filter_complex",
        "[0:v]loop=-1:50,setpts=N/25/TB,trim=duration=40[v];\
         [1:a]aloop=-1:88200,atrim=duration=40,asplit[a][b]",
        "-map",
        "[v]",
        "-map",
        "[a]",
        "-map",
        "[b]",
        "-c:v",
        "mjpeg",
        "-c:a",
        "pcm_s16le",
    ];
    let filme = pasta.gerar("longo.mkv", &longo).unwrap();
    let (url, pedidos) = servidor_que_trava(std::fs::read(filme).unwrap());
    let legenda = pasta.escrever("a.pt.srt", srt("olá"));
    let (s, _) = sessao(Midia::endereco(url).legenda(&legenda));
    esperar(&s, "abrir", |e| {
        e.status == Status::Tocando && e.posicao > 0.1
    });
    s.comando(Comando::Velocidade(1.5));

    // A leitura adiantada já parou no buraco. O que está na memória continua a um pulo, sem reabrir.
    std::thread::sleep(Duration::from_millis(1500));
    let antes = pedidos.load(SeqCst);
    s.comando(Comando::IrPara(8.0));
    esperar(&s, "pular no que já veio", |e| {
        e.status == Status::Tocando && e.posicao > 8.1
    });
    assert_eq!(pedidos.load(SeqCst), antes);

    let audio = s.faixas().de(TipoDeFaixa::Audio).nth(1).unwrap().id;
    s.comando(Comando::Selecionar(TipoDeFaixa::Audio, Some(audio)));
    esperar(&s, "trocar o áudio", |e| {
        assert_ne!(e.status, Status::Abrindo);
        e.status == Status::Tocando && e.posicao > 8.8
    });
    std::thread::sleep(Duration::from_millis(1500));
    s.comando(Comando::IrPara(31.0));
    esperar(&s, "o primeiro pulo", |e| {
        e.status == Status::Tocando && e.posicao > 31.1
    });

    s.comando(Comando::IrPara(24.0));
    esperar(&s, "dizer que espera", |e| e.status == Status::Esperando);
    std::thread::sleep(Duration::from_millis(1200));
    s.comando(Comando::IrPara(34.0));
    let e = esperar(&s, "o segundo pulo", |e| {
        assert_ne!(e.status, Status::Abrindo);
        e.status == Status::Tocando && e.posicao > 34.1
    });
    assert!(e.pode_avancar);
    assert_eq!((e.velocidade, e.duracao.map(f64::round)), (1.5, Some(40.0)));
    let faixas = s.faixas();
    assert_eq!(
        faixas.selecionada(TipoDeFaixa::Audio).map(|f| f.id),
        Some(audio)
    );
    assert_eq!(ligada(&s).and_then(|f| f.arquivo), Some(legenda));
}

// ── Legendas ─────────────────────────────────────────────────────────────────

impl Pasta {
    /// Um filme todo preto: o que não é preto no quadro é a legenda.
    fn preto(&self, nome: &str, mais: &[&str]) -> PathBuf {
        let p = self.0.join(nome);
        let mut args = vec!["-y", "-nostdin", "-loglevel", "error"];
        args.extend("-f lavfi -i color=black:s=640x360:r=25:d=9".split(' '));
        args.extend(mais);
        let saida = Command::new("ffmpeg").args(args).arg(&p).output().unwrap();
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        p
    }

    fn preto_simples(&self) -> PathBuf {
        self.preto("filme.mkv", &["-c:v", "mpeg4", "-g", "1"])
    }
}

fn srt(fala: &str) -> String {
    format!("1\n00:00:00,000 --> 00:00:09,000\n{fala}\n")
}

/// As linhas do quadro que têm legenda: a primeira e a última.
fn linhas(s: &Sessao) -> Option<(usize, usize)> {
    let q = s.tela().atual();
    let passo = q.tamanho.largura as usize * 4;
    let com = |l: &[u8]| l.chunks(4).any(|p| p[..3].iter().any(|c| *c > 40));
    let mut acesas = q
        .pixels
        .chunks(passo.max(1))
        .enumerate()
        .filter(|(_, l)| com(l))
        .map(|(i, _)| i);
    let primeira = acesas.next()?;
    Some((primeira, acesas.next_back().unwrap_or(primeira)))
}

/// Quantos pontos do quadro têm esta cor, com folga.
fn da_cor(s: &Sessao, cor: [u8; 3]) -> usize {
    let q = s.tela().atual();
    let perto = |p: &&[u8]| p.iter().zip(cor).all(|(a, b)| a.abs_diff(b) < 40);
    q.pixels.chunks(4).filter(perto).count()
}

fn aberta_e_parada(midia: Midia) -> (Sessao, Receiver<Aviso>) {
    let (s, avisos) = sessao(midia.inicio(1.0).pausada(true));
    s.tamanho(Some(Tamanho::new(640, 360)));
    esperar(&s, "abrir parada", |e| {
        e.status == Status::Pausada && e.posicao >= 0.9
    });
    (s, avisos)
}

fn ligada(s: &Sessao) -> Option<Faixa> {
    s.faixas().selecionada(TipoDeFaixa::Legenda).cloned()
}

fn somar(s: &Sessao, arquivo: PathBuf) {
    s.comando(Comando::AdicionarLegenda {
        arquivo,
        titulo: None,
        idioma: None,
        codificacao: None,
        selecionar: true,
    });
}

/// O quadro com a legenda, depois de parar de mudar.
fn foto(s: &Sessao) -> Vec<u8> {
    ate("sem legenda no quadro", || linhas(s).is_some());
    let mut antes = s.tela().atual().pixels.clone();
    loop {
        std::thread::sleep(Duration::from_millis(150));
        let agora = s.tela().atual().pixels.clone();
        if agora == antes {
            return agora.to_vec();
        }
        antes = agora;
    }
}

#[test]
fn a_mesma_fala_em_qualquer_codificacao_da_a_mesma_imagem() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("codificacao");
    let filme = pasta.preto_simples();
    let utf16 = |t: &str| -> Vec<u8> {
        [0xfeffu16]
            .into_iter()
            .chain(t.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect()
    };
    let (pt, ru) = (srt("Não há solução, irmão"), srt("Привет, как дела у тебя"));
    // Um byte por letra: Latin-1 é o começo do Unicode, e no CP1251 o alfabeto russo é contíguo.
    let latin1: Vec<u8> = pt.chars().map(|c| c as u8).collect();
    let cp1251: Vec<u8> = ru
        .chars()
        .map(|c| match c as u32 {
            u @ 0x410..=0x44f => (u - 0x410 + 0xc0) as u8,
            u => u as u8,
        })
        .collect();
    let (s, _avisos) = aberta_e_parada(Midia::arquivo(&filme));
    for (texto, casos) in [
        (
            &pt,
            vec![("windows-1252", latin1), ("UTF-16LE", utf16(&pt))],
        ),
        (&ru, vec![("windows-1251", cp1251.clone())]),
    ] {
        somar(&s, pasta.escrever("certa.srt", texto));
        ate("a certa", || {
            ligada(&s).is_some_and(|f| f.codificacao.as_deref() == Some("UTF-8"))
        });
        let certa = foto(&s);
        for (nome, dados) in casos {
            somar(&s, pasta.escrever(&format!("{nome}.srt"), dados));
            ate(nome, || {
                ligada(&s).is_some_and(|f| f.codificacao.as_deref() == Some(nome))
            });
            assert!(foto(&s) == certa, "{nome}");
        }
    }
    // Lida errado de propósito, e depois certa: a faixa é trocada, e não somada.
    let quantas = s.faixas().de(TipoDeFaixa::Legenda).count();
    let certa = foto(&s);
    s.comando(Comando::CodificacaoDaLegenda(Some("latin1".into())));
    ate("a errada", || {
        ligada(&s).is_some_and(|f| f.codificacao.as_deref() == Some("windows-1252"))
    });
    assert!(foto(&s) != certa);
    s.comando(Comando::CodificacaoDaLegenda(None));
    ate("a certa de novo", || {
        ligada(&s).is_some_and(|f| f.codificacao.as_deref() == Some("windows-1251"))
    });
    assert!(foto(&s) == certa);
    assert_eq!(s.faixas().de(TipoDeFaixa::Legenda).count(), quantas);
    s.fechar();
}

#[test]
fn os_formatos_de_texto_abrem() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("formatos-leg");
    let (s, avisos) = aberta_e_parada(Midia::arquivo(pasta.preto_simples()));
    for (nome, dados) in [
        ("a.srt", srt("oi")),
        (
            "b.vtt",
            "WEBVTT\n\n00:00:00.000 --> 00:00:09.000\noi\n".into(),
        ),
        ("c.sub", "{0}{225}oi\n{226}{230}tchau\n{231}{240}fim\n".into()),
        (
            "d.smi",
            "<SAMI><BODY><SYNC Start=0><P Class=ENCC>oi<SYNC Start=9000><P Class=ENCC>&nbsp;</BODY></SAMI>".into(),
        ),
        ("e.ass", ass("Fade")),
        ("f.ssa", ass("Fade")),
    ] {
        somar(&s, pasta.escrever(nome, dados));
        ate(nome, || {
            ligada(&s).is_some_and(|f| f.titulo.as_deref() == nome.split('.').next())
        });
        foto(&s);
        s.comando(Comando::Selecionar(TipoDeFaixa::Legenda, None));
        ate("não limpou", || linhas(&s).is_none());
    }
    // O que não é legenda é recusado, e o filme segue.
    somar(&s, pasta.escrever("g.srt", b"\0\x01\x02\0lixo\0\0\0"));
    ate("aceitou lixo", || {
        avisos
            .try_iter()
            .any(|a| matches!(a, Aviso::ComandoRecusado(_)))
    });
    assert_eq!(s.estado().status, Status::Pausada);
    s.fechar();
}

/// Verde, no alto da tela: o que o autor quis.
fn ass(estilo: &str) -> String {
    format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: 640\nPlayResY: 360\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: {estilo},Sans,40,&H0000FF00,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,0,0,8,10,10,10,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:00.00,0:00:09.00,{estilo},,0,0,0,,MMMM\n"
    )
}

#[test]
fn o_estilo_e_da_pessoa_no_srt_e_do_autor_no_ass() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("estilo");
    let (s, _avisos) = aberta_e_parada(Midia::arquivo(pasta.preto_simples()));
    let vestir = |e: EstiloDaLegenda| s.comando(Comando::EstiloDaLegenda(Box::new(e)));
    let amarelo = EstiloDaLegenda {
        cor: [255, 255, 0, 255],
        ..EstiloDaLegenda::default()
    };
    somar(&s, pasta.escrever("l.srt", srt("MMMM")));
    foto(&s);
    let (_, pe) = linhas(&s).unwrap();
    assert!(da_cor(&s, [255; 3]) > 100 && pe > 300, "{pe}");

    // Cor, tamanho, fundo e posição, com o filme parado.
    vestir(amarelo.clone());
    ate("não ficou amarela", || da_cor(&s, [255, 255, 0]) > 100);
    let pequena = da_cor(&s, [255, 255, 0]);
    vestir(EstiloDaLegenda {
        tamanho: 2.0,
        ..amarelo.clone()
    });
    ate("não cresceu", || da_cor(&s, [255, 255, 0]) > pequena * 2);
    vestir(EstiloDaLegenda {
        fundo: [0, 0, 255, 255],
        ..amarelo.clone()
    });
    ate("sem a caixa", || da_cor(&s, [0, 0, 255]) > 500);
    vestir(EstiloDaLegenda {
        posicao: 50.0,
        ..amarelo.clone()
    });
    ate("não subiu", || linhas(&s).is_some_and(|(_, pe)| pe < 260));

    // O pé coberto pelos controles: sobe, e volta.
    vestir(amarelo.clone());
    ate("não voltou", || linhas(&s).is_some_and(|(_, pe)| pe > 300));
    s.comando(Comando::RecuoDaLegenda(0.25));
    ate("ficou atrás dos controles", || {
        linhas(&s).is_some_and(|(_, pe)| pe < 270)
    });
    s.comando(Comando::RecuoDaLegenda(0.0));
    ate("não desceu", || linhas(&s).is_some_and(|(_, pe)| pe > 300));

    // O do autor não obedece, a menos que se peça.
    somar(&s, pasta.escrever("l.ass", ass("Fala")));
    ate("o verde do autor", || {
        da_cor(&s, [0, 255, 0]) > 100 && linhas(&s).is_some_and(|(alto, _)| alto < 60)
    });
    vestir(EstiloDaLegenda {
        sobre_o_autor: true,
        ..amarelo
    });
    ate("o meu por cima", || da_cor(&s, [255, 255, 0]) > 100);
    s.fechar();
}

/// Um PGS com um retângulo branco, de 0 a 9 s: o `ffmpeg` lê este formato e não o escreve.
fn pgs() -> Vec<u8> {
    let (w, h, x, y) = (200u16, 40u16, 220u16, 300u16);
    let mut saida = vec![];
    let mut segmento = |segundos: u32, tipo: u8, dados: &[u8]| {
        saida.extend(b"PG");
        saida.extend((segundos * 90_000).to_be_bytes());
        saida.extend([0; 4]);
        saida.push(tipo);
        saida.extend((dados.len() as u16).to_be_bytes());
        saida.extend(dados);
    };
    let de16 = |v: &[u16]| v.iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
    let compor = |numero: u16, objeto: bool| {
        let mut d = de16(&[640, 360]);
        d.push(0x10);
        d.extend(numero.to_be_bytes());
        d.extend([0x80, 0, 0, objeto.into()]);
        if objeto {
            d.extend([0, 0, 0, 0]);
            d.extend(de16(&[x, y]));
        }
        d
    };
    let mut janela = vec![1, 0];
    janela.extend(de16(&[x, y, w, h]));
    segmento(0, 0x16, &compor(0, true));
    segmento(0, 0x17, &janela);
    segmento(0, 0x14, &[0, 0, 1, 235, 128, 128, 255]);
    let mut linha = vec![0, 0xc0 | (w >> 8) as u8, w as u8, 1];
    linha.extend([0, 0]);
    let rle = linha.repeat(h.into());
    let tamanho = (rle.len() as u32 + 4).to_be_bytes();
    let mut objeto = vec![0, 0, 0, 0xc0, tamanho[1], tamanho[2], tamanho[3]];
    objeto.extend(de16(&[w, h]));
    objeto.extend(rle);
    segmento(0, 0x15, &objeto);
    segmento(0, 0x80, &[]);
    segmento(9, 0x16, &compor(1, false));
    segmento(9, 0x17, &janela);
    segmento(9, 0x80, &[]);
    saida
}

#[test]
fn legendas_em_imagem() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("imagem");
    let sup = pasta.escrever("l.sup", pgs());
    let sup_texto = sup.to_string_lossy().into_owned();
    let v = "-map 0:v -map 1:s -c:v mpeg4 -g 1 -c:s";
    let com = |nome: &str, codec: &str| {
        let mut args = vec!["-i", &sup_texto];
        args.extend(v.split(' '));
        args.push(codec);
        pasta.preto(nome, &args)
    };
    for (nome, codec) in [("pgs.mkv", "copy"), ("dvd.mkv", "dvdsub")] {
        let filme = com(nome, codec);
        let mut m = Midia::arquivo(&filme);
        m.idiomas_de_legenda = vec!["pt".into()];
        let (s, _avisos) = aberta_e_parada(m);
        s.comando(Comando::Selecionar(TipoDeFaixa::Legenda, Some(1)));
        // Uma fala embutida que já começou só volta com um pulo.
        s.comando(Comando::IrPara(0.0));
        ate(nome, || {
            linhas(&s).is_some_and(|(alto, pe)| alto > 280 && pe < 350)
        });
        s.fechar();
    }

    // Soltas: o `.sup`, e o par `.idx` e `.sub` do DVD, aberto por qualquer um dos dois.
    pasta.gerar_vobsub(&sup);
    let filme = pasta.preto_simples();
    for solta in ["l.sup", "v.idx", "v.sub"] {
        let (s, _avisos) = aberta_e_parada(Midia::arquivo(&filme));
        somar(&s, pasta.0.join(solta));
        ate(solta, || {
            linhas(&s).is_some_and(|(alto, pe)| alto > 280 && pe < 350)
        });
        assert!(ligada(&s).unwrap().codificacao.is_none());
        s.fechar();
    }
}

impl Pasta {
    fn gerar_vobsub(&self, sup: &Path) {
        let saida = Command::new("ffmpeg")
            .args(["-y", "-nostdin", "-loglevel", "error", "-i"])
            .arg(sup)
            .args(["-c:s", "dvdsub", "-f", "vob"])
            .arg(self.0.join("v.sub"))
            .output()
            .unwrap();
        assert!(
            saida.status.success(),
            "{}",
            String::from_utf8_lossy(&saida.stderr)
        );
        self.escrever(
            "v.idx",
            "# VobSub index file, v7 (do not modify this line!)\nsize: 640x360\npalette: 000000, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff, ffffff\nid: en, index: 0\ntimestamp: 00:00:00:000, filepos: 000000000\n",
        );
    }
}

#[test]
fn a_legenda_que_comeca_ligada() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("inicial");
    let dentro = pasta.escrever("dentro.txt.srt", srt("dentro"));
    let dentro = dentro.to_string_lossy().into_owned();
    let mut args = vec!["-i", &dentro, "-i", &dentro];
    args.extend(
        "-map 0:v -map 1:s -map 2:s -c:v mpeg4 -g 1 -c:s srt -metadata:s:s:0 language=eng -metadata:s:s:1 language=eng -disposition:s:0 0 -disposition:s:1 forced"
            .split(' '),
    );
    let filme = pasta.preto("Filme.mkv", &args);
    for (nome, fala) in [
        ("Filme.pt-BR.srt", "lado"),
        ("Filme.fr.srt", "outro"),
        ("Outro.srt", "alheia"),
    ] {
        pasta.escrever(nome, srt(fala));
    }
    let abrir = |prefere: &str, inicial: LegendaInicial, lado: bool| {
        let mut m = Midia::arquivo(&filme);
        m.idiomas_de_legenda = prefere.split(',').map(str::to_string).collect();
        m.legenda_inicial = inicial;
        m.legendas_ao_lado = lado;
        let (s, _avisos) = aberta_e_parada(m);
        let r = (
            s.faixas().de(TipoDeFaixa::Legenda).count(),
            ligada(&s).map(|f| (f.idioma.unwrap_or_default(), f.externa, f.forcada)),
        );
        s.fechar();
        r
    };
    use LegendaInicial::*;
    let eng = |forcada| Some(("eng".to_string(), false, forcada));
    let pt = Some(("pt-BR".to_string(), true, false));
    assert_eq!(abrir("en", Automatica, false), (2, eng(false)));
    assert_eq!(abrir("pt,en", Automatica, true), (4, pt));
    assert_eq!(abrir("en,pt", Automatica, true), (4, eng(false)));
    assert_eq!(abrir("en", SoForcada, true), (4, eng(true)));
    assert_eq!(abrir("pt", SoForcada, true), (4, None));
    assert_eq!(abrir("pt", Nenhuma, true), (4, None));
}

#[test]
fn legenda_de_dentro_do_zip_no_filme() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("zip-mpv");
    let filme = pasta.preto_simples();
    let zip = pasta.0.join("l.zip");
    let mut z = zip::ZipWriter::new(std::fs::File::create(&zip).unwrap());
    for (nome, fala) in [("b.en.srt", "bbb"), ("a.pt.srt", "aaa")] {
        z.start_file(nome, zip::write::SimpleFileOptions::default())
            .unwrap();
        std::io::Write::write_all(&mut z, srt(fala).as_bytes()).unwrap();
    }
    z.finish().unwrap();
    let (s, _avisos) = aberta_e_parada(Midia::arquivo(&filme).legenda(&zip));
    let faixas = s.faixas();
    let de: Vec<_> = faixas.de(TipoDeFaixa::Legenda).collect();
    assert_eq!(de.len(), 2);
    assert_eq!(
        (
            de[0].titulo.as_deref(),
            de[0].idioma.as_deref(),
            de[0].selecionada
        ),
        (Some("a.pt"), Some("pt"), true)
    );
    assert_eq!(de[0].arquivo.as_deref(), Some(&*zip));
    foto(&s);
    // O mesmo pacote outra vez não repete as faixas.
    somar(&s, zip);
    std::thread::sleep(Duration::from_millis(500));
    ate("repetiu", || {
        s.faixas().de(TipoDeFaixa::Legenda).count() == 2
    });
    s.fechar();
}

#[test]
#[cfg(target_os = "linux")]
fn a_placa_e_a_cpu_pintam_a_mesma_imagem() {
    if !pronto() {
        return;
    }
    let pasta = Pasta::nova("pintura");
    let filme = pasta.mp4();
    let srt = pasta.escrever("l.srt", "1\n00:00:00,000 --> 00:00:09,000\nAÇÃO\n");
    let pinta = |pintura| {
        let motor = motor_com(Opcoes {
            som: false,
            placa: false,
            pintura,
        });
        let s = Sessao::nova(motor, |_| {});
        // Mais larga que o filme, para ter faixas; e a linha não é múltipla de 64 bytes.
        s.tamanho(Some(Tamanho::new(601, 200)));
        s.abrir(
            Midia::arquivo(&filme)
                .inicio(1.0)
                .pausada(true)
                .legenda(srt.to_str().unwrap()),
        );
        esperar(&s, "abrir", |e| e.status == Status::Pausada);
        ate("sem imagem", || tem_imagem(&s));
        ate("sem legenda", || {
            s.faixas().selecionada(TipoDeFaixa::Legenda).is_some()
        });
        std::thread::sleep(Duration::from_millis(500));
        s.tela().atual()
    };
    let (cpu, placa) = (pinta(Pintura::Cpu), pinta(Pintura::Placa));
    assert_eq!((cpu.tamanho, cpu.passo), (placa.tamanho, placa.passo));
    let linhas = |q: &glacier_media::Quadro| {
        q.pixels
            .chunks(q.passo)
            .flat_map(|l| l[..601 * 4].chunks(4).map(|p| [p[0], p[1], p[2]]))
            .collect::<Vec<_>>()
    };
    let (a, b) = (linhas(&cpu), linhas(&placa));
    let diferenca = |a: &[[u8; 3]], b: &mut dyn Iterator<Item = &[u8; 3]>| {
        let soma: u64 = a
            .iter()
            .zip(b)
            .map(|(a, b)| (0..3).map(|i| u64::from(a[i].abs_diff(b[i]))).sum::<u64>())
            .sum();
        soma as f64 / (a.len() * 3) as f64
    };
    let igual = diferenca(&a, &mut b.iter());
    let ao_contrario = diferenca(&a, &mut b.iter().rev());
    assert!(igual < 6.0, "{igual:.1}");
    assert!(ao_contrario > igual * 4.0, "{igual:.1} {ao_contrario:.1}");
}
