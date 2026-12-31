//! O vídeo dentro da janela: a primitiva `video`.
//!
//! Quem decodifica é a `glacier-media` (feature **`video`**, com a libmpv carregada em tempo de
//! execução). Sem a feature, no navegador ou sem a biblioteca na máquina, o app abre igual e o
//! erro aparece no lugar da imagem, no `::state` e no `on_error`. Ver `docs/VIDEO.md`.
//!
//! # O caminho
//!
//! 1. O nó avaliado ([`VideoNode`]) vira uma [`Montagem`]. Avaliar a tela não abre nada: o
//!    `glacier check`, a prévia e os testes de layout passam por aí sem tocar som.
//! 2. O **widget** ([`widget`]) publica a montagem na primeira vez que aparece numa janela, e o
//!    motor daquela janela abre a sessão. Ele também segura uma [`Presenca`]: quando o último
//!    `video` de um nome sai da tela, a sessão fecha.
//! 3. A sessão avisa por um canal que o daemon escuta ([`avisos`]), e o motor grava o `::state` e
//!    dispara as ações. Não depende de haver redesenho: uma janela escondida não tem nenhum, e o
//!    `on_ended` chega do mesmo jeito.
//! 4. O quadro não passa por nada disso: o widget pede só o redesenho, mirado na hora do próximo,
//!    e a `view` não roda por quadro.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
mod acordado;
pub(crate) mod amostra;
pub(crate) mod estilo;
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
mod placa;
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
mod quadros;
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
mod ritmo;
#[cfg_attr(
    all(feature = "video", not(target_arch = "wasm32")),
    path = "sessao.rs"
)]
#[cfg_attr(
    not(all(feature = "video", not(target_arch = "wasm32"))),
    path = "sem.rs"
)]
mod servico;
#[cfg(all(test, feature = "video"))]
mod testes;
pub(crate) mod widget;

pub use estilo::EstiloDaLegenda;
pub use servico::*;

/// Quanto a sessão espera sem ninguém na tela antes de fechar: a tela cheia e o hot reload
/// trocam o widget de lugar, e isso não pode interromper o filme.
const CARENCIA: Duration = Duration::from_millis(300);

/// O nó `video` como o `.gv` o escreveu; o `eval` troca cada `{…}` pelo valor. Tudo é texto: todo
/// atributo aceita um dado.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoNode {
    pub name: String,
    pub src: String,
    pub start: String,
    pub autoplay: String,
    pub looping: String,
    pub muted: String,
    pub volume: String,
    pub speed: String,
    pub subtitle: String,
    pub subtitle_lang: String,
    /// Qual já começa ligada: `auto`, `forced` ou `off`.
    pub subtitles: String,
    /// Procurar as que estão ao lado do vídeo.
    pub subtitle_sidecar: String,
    pub subtitle_encoding: String,
    pub subtitle_delay: String,
    /// O registro, em JSON. Ver [`EstiloDaLegenda`].
    pub subtitle_style: String,
    /// Quantos pontos do pé do vídeo estão cobertos: a legenda sobe acima deles.
    pub subtitle_inset: String,
    pub audio_lang: String,
    pub network: String,
    pub fit: String,
    pub max_render_height: String,
    pub poster: String,
    /// Os NOMES das chaves de `::state` e `::tracks`.
    pub state: String,
    pub tracks: String,
    /// As mesmas coisas numa segunda chave: um componente que embrulha o `video` lê o estado na
    /// dele e ainda o entrega a quem o usa.
    pub mirror_state: String,
    pub mirror_tracks: String,
    pub on_ready: String,
    pub on_ended: String,
    pub on_error: String,
    pub on_tracks: String,
    /// Quais gestos o vídeo entende sozinho. Ver [`Gestos`].
    pub gestures: String,
    /// O `id` do nó que ocupa a janela quando o duplo clique pede a tela cheia.
    pub fullscreen_target: String,
    pub keep_awake: String,
}

impl VideoNode {
    /// Todos os campos, com o que cada um é: um texto, o nome de uma chave ou uma ação.
    pub(crate) fn mapear(&self, mut f: impl FnMut(Campo, &str) -> String) -> Self {
        use Campo::*;
        Self {
            name: f(Texto, &self.name),
            src: f(Texto, &self.src),
            start: f(Texto, &self.start),
            autoplay: f(Texto, &self.autoplay),
            looping: f(Texto, &self.looping),
            muted: f(Texto, &self.muted),
            volume: f(Texto, &self.volume),
            speed: f(Texto, &self.speed),
            subtitle: f(Texto, &self.subtitle),
            subtitle_lang: f(Texto, &self.subtitle_lang),
            subtitles: f(Texto, &self.subtitles),
            subtitle_sidecar: f(Texto, &self.subtitle_sidecar),
            subtitle_encoding: f(Texto, &self.subtitle_encoding),
            subtitle_delay: f(Texto, &self.subtitle_delay),
            subtitle_style: f(Texto, &self.subtitle_style),
            subtitle_inset: f(Texto, &self.subtitle_inset),
            audio_lang: f(Texto, &self.audio_lang),
            network: f(Texto, &self.network),
            fit: f(Texto, &self.fit),
            max_render_height: f(Texto, &self.max_render_height),
            poster: f(Texto, &self.poster),
            state: f(Chave, &self.state),
            tracks: f(Chave, &self.tracks),
            mirror_state: f(Chave, &self.mirror_state),
            mirror_tracks: f(Chave, &self.mirror_tracks),
            on_ready: f(Acao, &self.on_ready),
            on_ended: f(Acao, &self.on_ended),
            on_error: f(Acao, &self.on_error),
            on_tracks: f(Acao, &self.on_tracks),
            gestures: f(Texto, &self.gestures),
            fullscreen_target: f(Texto, &self.fullscreen_target),
            keep_awake: f(Texto, &self.keep_awake),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Campo {
    Texto,
    Chave,
    Acao,
}

/// Os atributos de um [`VideoNode`] avaliado, já com o tipo de cada um.
#[derive(Debug, Clone, PartialEq)]
pub struct Montagem {
    pub nome: String,
    pub src: String,
    pub inicio: f64,
    pub autoplay: bool,
    pub repetir: bool,
    pub mudo: bool,
    pub volume: f64,
    pub velocidade: f64,
    pub legenda: String,
    pub idiomas_de_legenda: Vec<String>,
    pub legenda_inicial: LegendaInicial,
    pub ao_lado: bool,
    /// Vazia a descobre.
    pub codificacao: String,
    pub atraso: f64,
    pub estilo: EstiloDaLegenda,
    pub recuo: f64,
    pub idiomas_de_audio: Vec<String>,
    pub rede: bool,
    pub encaixe: Encaixe,
    /// As chaves que recebem o estado, e as que recebem as faixas.
    pub estado: Vec<String>,
    pub faixas: Vec<String>,
    pub ao_abrir: String,
    pub ao_terminar: String,
    pub ao_errar: String,
    pub ao_mudar_faixas: String,
    /// Tocando na tela, o computador não apaga a tela nem dorme.
    pub acordado: bool,
}

/// O `gestures`: `true` liga todos; uma lista, só os dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Gestos {
    /// Um clique toca ou pausa.
    pub clique: bool,
    /// Dois, e a janela entra ou sai da tela cheia.
    pub duplo: bool,
    /// A roda muda o volume.
    pub roda: bool,
    /// Dois toques: nas laterais pulam 10 s, no meio tocam ou pausam.
    pub toque: bool,
}

impl Gestos {
    pub fn ler(s: &str) -> Self {
        let mut g = Self::default();
        for nome in lista(s) {
            match nome.as_str() {
                "true" => {
                    g = Self {
                        clique: true,
                        duplo: true,
                        roda: true,
                        toque: true,
                    }
                }
                "false" => {}
                "click" => g.clique = true,
                "double_click" => g.duplo = true,
                "wheel" => g.roda = true,
                "touch" => g.toque = true,
                _ => avisar_uma_vez(&format!(
                    "video(gestures = …) não conhece {nome:?}; os aceitos: true, false, click, double_click, wheel, touch"
                )),
            }
        }
        g
    }
}

/// O `fit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Encaixe {
    #[default]
    Contain,
    Cover,
    Fill,
    None,
}

impl Encaixe {
    pub(crate) fn ler(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "" | "contain" => Self::Contain,
            "cover" => Self::Cover,
            "fill" => Self::Fill,
            "none" => Self::None,
            _ => return None,
        })
    }
}

/// O `subtitles`: qual legenda já começa ligada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LegendaInicial {
    #[default]
    Auto,
    Forced,
    Off,
}

impl LegendaInicial {
    fn ler(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Self::Auto,
            "forced" => Self::Forced,
            "off" => Self::Off,
            _ => return None,
        })
    }
}

/// As extensões de legenda que o `filedrop` e o "abrir arquivo" de um player aceitam.
pub const EXTENSOES_DE_LEGENDA: [&str; 11] = [
    "srt", "ass", "ssa", "vtt", "sub", "idx", "smi", "sami", "sup", "zip", "gz",
];

impl From<&VideoNode> for Montagem {
    fn from(n: &VideoNode) -> Self {
        let numero = |s: &str, padrao: f64| {
            s.trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .unwrap_or(padrao)
        };
        let sim = crate::ctx_types::literal_verdadeiro;
        Self {
            nome: n.name.clone(),
            src: n.src.trim().to_string(),
            inicio: numero(&n.start, 0.0),
            autoplay: sim(&n.autoplay),
            repetir: sim(&n.looping),
            mudo: sim(&n.muted),
            volume: numero(&n.volume, 1.0),
            velocidade: numero(&n.speed, 1.0),
            legenda: n.subtitle.trim().to_string(),
            idiomas_de_legenda: lista(&n.subtitle_lang),
            legenda_inicial: LegendaInicial::ler(&n.subtitles).unwrap_or_else(|| {
                avisar_uma_vez(&format!(
                    "video(name = {}): subtitles = {:?} não existe; os aceitos: auto, forced, off",
                    n.name, n.subtitles
                ));
                LegendaInicial::default()
            }),
            ao_lado: n.subtitle_sidecar.is_empty() || sim(&n.subtitle_sidecar),
            codificacao: n.subtitle_encoding.trim().to_string(),
            atraso: numero(&n.subtitle_delay, 0.0),
            estilo: EstiloDaLegenda::ler(&n.subtitle_style),
            recuo: numero(&n.subtitle_inset, 0.0).max(0.0),
            idiomas_de_audio: lista(&n.audio_lang),
            rede: sim(&n.network),
            encaixe: Encaixe::ler(&n.fit).unwrap_or_else(|| {
                avisar_uma_vez(&format!(
                    "video(name = {}): fit = {:?} não existe; os aceitos: contain, cover, fill, none",
                    n.name, n.fit
                ));
                Encaixe::default()
            }),
            estado: chaves([&n.state, &n.mirror_state]),
            faixas: chaves([&n.tracks, &n.mirror_tracks]),
            ao_abrir: n.on_ready.clone(),
            ao_terminar: n.on_ended.clone(),
            ao_errar: n.on_error.clone(),
            ao_mudar_faixas: n.on_tracks.clone(),
            acordado: n.keep_awake.is_empty() || sim(&n.keep_awake),
        }
    }
}

fn chaves(nomes: [&String; 2]) -> Vec<String> {
    nomes
        .into_iter()
        .filter(|c| !c.is_empty())
        .cloned()
        .collect()
}

/// `"pt-BR, pt, en"`, ou a lista JSON que `[a, b]` vira no `.gv`.
pub(crate) fn lista(s: &str) -> Vec<String> {
    let s = s.trim();
    if s.starts_with('[')
        && let Ok(v) = serde_json::from_str::<Vec<String>>(s)
    {
        return v;
    }
    s.trim_matches(['[', ']'])
        .split([',', ' '])
        .map(|p| p.trim().trim_matches('"').to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// O que a sessão conta ao motor.
#[derive(Debug, Clone, PartialEq)]
pub enum Acontecimento {
    /// Qualquer coisa do [`Retrato::estado`] mudou.
    Estado,
    Faixas,
    Terminou,
    Falhou,
    /// O último `video` desse nome saiu da tela.
    Fechou,
}

/// O que se vê de uma sessão agora.
#[derive(Debug, Clone, PartialEq)]
pub struct Retrato {
    /// O `VideoState`, em JSON.
    pub estado: serde_json::Value,
    /// A mídia abriu, e não falhou.
    pub aberta: bool,
    /// Sobe a cada mídia aberta nesse nome.
    pub abertura: u64,
}

/// O `VideoState` de um `video` que não está na tela.
pub(crate) fn estado_ocioso(erro: &str) -> serde_json::Value {
    serde_json::json!({
        "status": if erro.is_empty() { "idle" } else { "error" },
        "position": 0, "duration": 0, "buffered": 0, "seekable": false,
        "volume": 1, "muted": false, "speed": 1, "subtitle_delay": 0, "notice": "", "error": erro,
    })
}

pub(crate) fn faixas_vazias() -> serde_json::Value {
    serde_json::json!({ "audio": [], "subtitles": [], "video": [], "chapters": [] })
}

/// O que o motor de uma janela guarda de cada `video` dela.
#[derive(Debug, Clone)]
pub(crate) struct Ligado {
    pub montagem: std::sync::Arc<Montagem>,
    /// A última abertura que já disparou o `on_ready`.
    pub avisada: u64,
}

// ── O canal para o daemon ────────────────────────────────────────────────────

type Saida = iced::futures::channel::mpsc::UnboundedSender<(String, Acontecimento)>;

fn trancar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

static SAIDA: Mutex<Option<Saida>> = Mutex::new(None);

/// Os acontecimentos de todas as sessões do processo. Um ouvinte por vez: o novo substitui o
/// anterior.
pub fn avisos() -> impl iced::futures::Stream<Item = (String, Acontecimento)> {
    let (envia, recebe) = iced::futures::channel::mpsc::unbounded();
    *trancar(&SAIDA) = Some(envia);
    recebe
}

fn contar(nome: &str, a: Acontecimento) {
    if let Some(s) = &*trancar(&SAIDA) {
        let _ = s.unbounded_send((nome.to_string(), a));
    }
}

// ── Quem está na tela ────────────────────────────────────────────────────────

/// `(quantos, vez)`: a `vez` sobe a cada saída, e só a última pode fechar.
fn presentes() -> MutexGuard<'static, HashMap<String, (u32, u64)>> {
    static P: OnceLock<Mutex<HashMap<String, (u32, u64)>>> = OnceLock::new();
    trancar(P.get_or_init(Default::default))
}

/// Um `video` montado numa janela. Largá-la avisa que ele saiu.
#[derive(Debug)]
pub(crate) struct Presenca(String);

impl Presenca {
    pub fn nova(nome: &str) -> Self {
        presentes().entry(nome.to_string()).or_default().0 += 1;
        Self(nome.to_string())
    }

    pub fn nome(&self) -> &str {
        &self.0
    }
}

impl Drop for Presenca {
    fn drop(&mut self) {
        let vez = {
            let mut p = presentes();
            let Some((quantos, vez)) = p.get_mut(&self.0) else {
                return;
            };
            *quantos -= 1;
            *vez += 1;
            if *quantos > 0 {
                return;
            }
            *vez
        };
        if !existe(&self.0) {
            return;
        }
        let nome = self.0.clone();
        // Uma thread por saída de tela: rara, e curta.
        let _ = std::thread::Builder::new()
            .name("glacier-video-fecha".into())
            .spawn(move || {
                std::thread::sleep(CARENCIA);
                {
                    let mut p = presentes();
                    if p.get(&nome) != Some(&(0, vez)) {
                        return;
                    }
                    p.remove(&nome);
                }
                fechar(&nome);
                contar(&nome, Acontecimento::Fechou);
            });
    }
}

// ── As ações ─────────────────────────────────────────────────────────────────

/// Aplica `video:<verbo>:<nome>[:<arg>]`. `valor` é o do widget que disparou (a posição de um
/// `slider`), e vale quando a ação não traz o argumento. `false` se não é uma ação de vídeo.
pub fn aplica_acao(acao: &str, valor: Option<&str>) -> bool {
    let Some(resto) = acao.strip_prefix("video:") else {
        return false;
    };
    let mut partes = resto.splitn(3, ':');
    let verbo = partes.next().unwrap_or_default();
    let nome = partes.next().unwrap_or_default();
    let arg = partes.next().or(valor);
    let num = || arg.and_then(|v| v.trim().parse::<f64>().ok());
    match verbo {
        "toggle" => toggle(nome),
        "play" => play(nome),
        "pause" => pause(nome),
        "stop" => stop(nome),
        "toggle_mute" => toggle_mute(nome),
        "seek" => num().into_iter().for_each(|s| seek(nome, s)),
        "skip" => num().into_iter().for_each(|s| skip(nome, s)),
        "volume" => num().into_iter().for_each(|v| set_volume(nome, v)),
        "speed" => num().into_iter().for_each(|v| set_speed(nome, v)),
        "volume_by" => num().into_iter().for_each(|v| volume_by(nome, v)),
        "speed_by" => num().into_iter().for_each(|v| speed_by(nome, v as i32)),
        "next_audio" => next_audio(nome),
        "toggle_subtitles" => toggle_subtitles(nome),
        "subtitle_delay" => num().into_iter().for_each(|s| set_subtitle_delay(nome, s)),
        "subtitle_delay_by" => num().into_iter().for_each(|s| subtitle_delay_by(nome, s)),
        // Sem argumento, ou com `auto`, volta a descobrir.
        "subtitle_encoding" => set_subtitle_encoding(nome, arg.unwrap_or_default()),
        "add_subtitle" => {
            if let Some(a) = arg.filter(|a| !a.trim().is_empty()) {
                add_subtitle(nome, a, Legenda::default());
            }
        }
        // `select:<nome>:<tipo>:<id>`; sem id, ou com `none`, desliga.
        "select" => {
            let (tipo, id) = arg.and_then(|a| a.split_once(':')).unwrap_or_default();
            if let Err(e) = select(nome, tipo, id.trim().parse().ok()) {
                avisar_uma_vez(&format!("video.select: {e}"));
            }
        }
        _ => return false,
    }
    true
}

/// O que se sabe de uma legenda que entra por [`add_subtitle`].
#[derive(Debug, Clone, PartialEq)]
pub struct Legenda {
    pub titulo: Option<String>,
    pub idioma: Option<String>,
    /// `None` a descobre.
    pub codificacao: Option<String>,
    pub selecionar: bool,
}

impl Default for Legenda {
    fn default() -> Self {
        Self {
            titulo: None,
            idioma: None,
            codificacao: None,
            selecionar: true,
        }
    }
}

/// As velocidades por onde o `speed_by` anda.
pub const VELOCIDADES: [f64; 11] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0];

/// `passos` degraus adiante (ou atrás) de `atual`, que pode estar entre dois.
#[cfg_attr(any(not(feature = "video"), target_arch = "wasm32"), allow(dead_code))]
fn degrau(atual: f64, passos: i32) -> f64 {
    let v = &VELOCIDADES;
    let fim = v.len() as i32 - 1;
    let i = if passos > 0 {
        v.iter()
            .rposition(|x| *x <= atual + 0.01)
            .map_or(-1, |i| i as i32)
    } else {
        v.iter()
            .position(|x| *x >= atual - 0.01)
            .map_or(fim + 1, |i| i as i32)
    };
    v[(i + passos).clamp(0, fim) as usize]
}

/// Um aviso que se repetiria a cada avaliação sai uma vez só.
pub(crate) fn avisar_uma_vez(texto: &str) {
    static DITOS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut d = trancar(&DITOS);
    if !d.iter().any(|x| x == texto) {
        eprintln!("[glacier-ui] {texto}");
        d.push(texto.to_string());
    }
}
