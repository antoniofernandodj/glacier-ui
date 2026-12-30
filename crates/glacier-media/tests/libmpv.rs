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

use glacier_media::mpv::{Opcoes, disponivel, motor_com};
use glacier_media::{
    Aviso, Cancelador, Comando, Encaixe, Estado, Fonte, Midia, Sessao, Status, Tamanho, TipoDeErro,
    TipoDeFaixa,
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
