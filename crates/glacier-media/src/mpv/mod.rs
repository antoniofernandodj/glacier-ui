//! O motor de verdade: a libmpv, carregada em execução.

mod ffi;
mod fluxo;
#[cfg(target_os = "linux")]
mod placa;

use std::ffi::{CStr, CString, c_int, c_void};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ffi::{Alca, Api, Param, evento, formato, param};

use crate::endereco::{self, Destino};
use crate::legenda::{self, Conteudo, EstiloDaLegenda, LegendaInicial};
use crate::motor::{
    Capitulo, Comando, Encaixe, Evento, Fabrica, Faixa, Faixas, Metades, Motor, Pintor, Recursos,
    Sinais, TipoDeFaixa,
};
use crate::quadro::trancar;
use crate::{Erro, Midia, Origem, Tamanho, TipoDeErro};

type Acordar = Arc<dyn Fn() + Send + Sync>;

#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Decodifica pela placa quando ela sabe. Senão, ou se falhar, vai pela CPU.
    pub placa: bool,
    pub pintura: Pintura,
    /// Sem saída de som, o relógio é o do sistema: para testes.
    pub som: bool,
}

/// Quem converte as cores do quadro e o leva ao tamanho pedido.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Pintura {
    /// A placa, se houver uma; senão, a CPU. `GLACIER_VIDEO_PINTURA`, com `placa` ou `cpu`, decide
    /// no lugar dela.
    #[default]
    Automatica,
    /// A placa, mesmo que por trás dela esteja a CPU. Só no Linux.
    Placa,
    Cpu,
}

impl Default for Opcoes {
    fn default() -> Self {
        Self {
            placa: true,
            pintura: Pintura::default(),
            som: true,
        }
    }
}

/// A fábrica para [`Sessao::nova`](crate::Sessao::nova), com as opções padrão.
pub fn motor() -> Fabrica {
    motor_com(Opcoes::default())
}

pub fn motor_com(opcoes: Opcoes) -> Fabrica {
    Arc::new(move |sinais| criar(&opcoes, sinais))
}

/// `Err` diz o que falta, e como instalar.
pub fn disponivel() -> Result<(), Erro> {
    ffi::carregar().map(|_| ())
}

/// Sem estas a biblioteca não serve: uma protege, e a outra liga o quadro.
const EXIGIDAS: [(&CStr, &CStr); 4] = [
    (c"vo", c"libmpv"),
    (c"config", c"no"),
    (c"access-references", c"no"),
    (c"load-unsafe-playlists", c"no"),
];

/// Uma versão sem alguma destas não tem o recurso que ela desliga.
const DESEJADAS: [(&CStr, &CStr); 25] = [
    (c"load-scripts", c"no"),
    (c"ytdl", c"no"),
    (c"osc", c"no"),
    (c"load-stats-overlay", c"no"),
    (c"load-osd-console", c"no"),
    (c"load-console", c"no"),
    (c"load-commands", c"no"),
    (c"load-select", c"no"),
    (c"load-positioning", c"no"),
    (c"load-auto-profiles", c"no"),
    (c"osd-level", c"0"),
    (c"terminal", c"no"),
    (c"input-default-bindings", c"no"),
    (c"input-vo-keyboard", c"no"),
    (c"resume-playback", c"no"),
    // Quem procura legenda ao lado do vídeo é o app.
    (c"autoload-files", c"no"),
    // No fim, segue aberta: dá para recuar.
    (c"keep-open", c"always"),
    (c"keep-open-pause", c"no"),
    (c"volume-max", c"200"),
    // O quadro vem este tanto antes da hora: um caro de decodificar ou de pintar não atrasa.
    (c"video-timing-offset", c"0.05"),
    // Decodifica adiantado, em outra thread: num arquivo de muitos bits por segundo, um quadro caro
    // não segura os outros. O teto é de memória, porque um quadro em 4K tem 24 MB.
    (c"vd-queue-enable", c"yes"),
    (c"vd-queue-max-bytes", c"96MiB"),
    (c"vd-queue-max-secs", c"0.5"),
    // O teto da memória com vídeo já lido, para a frente e para trás.
    (c"demuxer-max-bytes", c"100MiB"),
    (c"demuxer-max-back-bytes", c"32MiB"),
];

#[derive(Clone, Copy, PartialEq)]
enum Observada {
    Posicao,
    Duracao,
    Carregado,
    PodeAvancar,
    Pausada,
    Esperando,
    Pulando,
    Fim,
    Faixas,
}

const OBSERVADAS: [(&CStr, c_int, Observada); 10] = [
    (c"time-pos", formato::REAL, Observada::Posicao),
    (c"duration", formato::REAL, Observada::Duracao),
    (c"demuxer-cache-time", formato::REAL, Observada::Carregado),
    (c"seekable", formato::LOGICO, Observada::PodeAvancar),
    (c"pause", formato::LOGICO, Observada::Pausada),
    (c"paused-for-cache", formato::LOGICO, Observada::Esperando),
    (c"seeking", formato::LOGICO, Observada::Pulando),
    (c"eof-reached", formato::LOGICO, Observada::Fim),
    // Sem valor: só avisa, e a lista é lida campo a campo.
    (c"track-list", formato::NENHUM, Observada::Faixas),
    (c"chapter-list", formato::NENHUM, Observada::Faixas),
];

/// A instância. Morre quando o motor e o pintor a largam, e só então a libmpv é destruída.
struct Nucleo {
    api: Api,
    m: Alca,
    /// Os dois são ponteiros na mão da libmpv enquanto ela vive.
    acordar: Box<Acordar>,
    balcao: Box<fluxo::Balcao>,
    /// Quem pinta: o nome da placa, ou a CPU.
    pintura: std::sync::Mutex<String>,
}

// SAFETY: a libmpv aceita chamadas de qualquer thread numa mesma alça.
unsafe impl Send for Nucleo {}
unsafe impl Sync for Nucleo {}

impl Drop for Nucleo {
    fn drop(&mut self) {
        // SAFETY: é a última referência. Depois disto nenhum callback roda, e os campos podem ir.
        unsafe { (self.api.destruir)(self.m) }
    }
}

/// Chama a [`Acordar`] do outro lado do ponteiro.
unsafe extern "C" fn acordar(dado: *mut c_void) {
    unsafe { (*(dado as *const Acordar))() }
}

fn texto(s: impl Into<Vec<u8>>) -> Result<CString, Erro> {
    CString::new(s).map_err(|_| Erro::new(TipoDeErro::Comando, "o texto tem um byte nulo"))
}

fn caminho(p: &Path) -> Result<CString, Erro> {
    #[cfg(unix)]
    return texto(std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str()));
    #[cfg(not(unix))]
    texto(p.to_string_lossy().into_owned())
}

impl Nucleo {
    fn conferir(&self, o_que: &CStr, codigo: c_int) -> Result<(), Erro> {
        if codigo >= 0 {
            return Ok(());
        }
        let motivo = self.api.texto_do_erro(codigo);
        Err(Erro::new(
            TipoDeErro::Comando,
            format!("{}: {motivo}", o_que.to_string_lossy()),
        ))
    }

    fn opcao(&self, nome: &CStr, valor: &CStr) -> Result<(), Erro> {
        self.conferir(nome, unsafe {
            (self.api.opcao)(self.m, nome.as_ptr(), valor.as_ptr())
        })
    }

    fn mudar(&self, nome: &CStr, valor: &str) -> Result<(), Erro> {
        let valor = texto(valor)?;
        self.conferir(nome, unsafe {
            (self.api.mudar)(self.m, nome.as_ptr(), valor.as_ptr())
        })
    }

    /// O primeiro nome que esta versão conhece: a mpv renomeou algumas opções.
    fn mudar_uma(&self, nomes: &[&CStr], valor: &str) {
        for nome in nomes {
            if self.mudar(nome, valor).is_ok() {
                return;
            }
        }
    }

    fn comando(&self, partes: &[&CStr]) -> Result<(), Erro> {
        let mut ponteiros: Vec<_> = partes.iter().map(|p| p.as_ptr()).collect();
        ponteiros.push(std::ptr::null());
        self.conferir(partes[0], unsafe {
            (self.api.comando)(self.m, ponteiros.as_ptr())
        })
    }

    /// `None` quando a propriedade não existe, ou não tem valor agora.
    fn ler(&self, nome: &str) -> Option<String> {
        let nome = texto(nome).ok()?;
        // SAFETY: o texto é nosso até o `soltar`.
        unsafe {
            let valor = (self.api.ler)(self.m, nome.as_ptr());
            if valor.is_null() {
                return None;
            }
            let copia = CStr::from_ptr(valor).to_string_lossy().into_owned();
            (self.api.soltar)(valor.cast());
            Some(copia).filter(|c| !c.is_empty())
        }
    }

    fn numero<T: std::str::FromStr>(&self, nome: &str) -> Option<T> {
        self.ler(nome)?.parse().ok()
    }

    fn faixas(&self) -> Faixas {
        let total = self.numero("track-list/count").unwrap_or(0);
        let faixas = (0..total).filter_map(|i: usize| self.faixa(i)).collect();
        let total = self.numero("chapter-list/count").unwrap_or(0);
        let capitulos = (0..total)
            .filter_map(|i: usize| {
                Some(Capitulo {
                    inicio: self.numero(&format!("chapter-list/{i}/time"))?,
                    titulo: self.ler(&format!("chapter-list/{i}/title")),
                })
            })
            .collect();
        Faixas { faixas, capitulos }
    }

    fn faixa(&self, i: usize) -> Option<Faixa> {
        let ler = |campo: &str| self.ler(&format!("track-list/{i}/{campo}"));
        let sim = |campo: &str| ler(campo).as_deref() == Some("yes");
        let tipo = match ler("type")?.as_str() {
            "video" => TipoDeFaixa::Video,
            "audio" => TipoDeFaixa::Audio,
            "sub" => TipoDeFaixa::Legenda,
            _ => return None,
        };
        let numero = |campo: &str| ler(campo)?.parse::<u32>().ok();
        Some(Faixa {
            titulo: ler("title"),
            idioma: ler("lang"),
            codec: ler("codec"),
            selecionada: sim("selected"),
            padrao: sim("default"),
            forcada: sim("forced"),
            externa: sim("external"),
            arquivo: ler("external-filename").map(PathBuf::from),
            capa: sim("albumart"),
            tamanho: numero("demux-w").zip(numero("demux-h")),
            quadros_por_segundo: ler("demux-fps").and_then(|f| f.parse().ok()),
            ..Faixa::new(tipo, ler("id")?.parse().ok()?)
        })
    }
}

/// A forma `copy` traz o quadro para a memória, que é onde ele é preciso.
const HWDEC_PADRAO: &CStr = c"auto-copy-safe";

/// O `hwdec` da mpv: o que a pessoa pôs em `GLACIER_HWDEC`, ou o padrão se ela não pôs nada.
fn decodificadores(pedido: Option<String>) -> CString {
    pedido
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .and_then(|p| CString::new(p).ok())
        .unwrap_or_else(|| HWDEC_PADRAO.to_owned())
}

fn criar(opcoes: &Opcoes, sinais: Sinais) -> Result<Metades, Erro> {
    let api = ffi::carregar()?;
    let ruim = |m: String| Erro::new(TipoDeErro::Biblioteca, m);
    // SAFETY: a alça passa a ser do `Nucleo`, que a destrói uma vez.
    let m = unsafe { (api.criar)() };
    if m.is_null() {
        // Quem muda isso é, em geral, o GTK, com um `setlocale(LC_ALL, "")`.
        return Err(ruim(
            "a libmpv não iniciou: ela exige `LC_NUMERIC=C` no processo".into(),
        ));
    }
    let nucleo = Arc::new(Nucleo {
        api,
        m,
        acordar: Box::new(sinais.eventos),
        balcao: Box::default(),
        pintura: std::sync::Mutex::new("CPU".into()),
    });
    for (nome, valor) in EXIGIDAS {
        nucleo.opcao(nome, valor).map_err(|e| ruim(e.mensagem))?;
    }
    for (nome, valor) in DESEJADAS {
        let _ = nucleo.opcao(nome, valor);
    }
    if opcoes.placa {
        let pedido = decodificadores(std::env::var("GLACIER_HWDEC").ok());
        if nucleo.opcao(c"hwdec", &pedido).is_err() {
            let _ = nucleo.opcao(c"hwdec", HWDEC_PADRAO);
        }
    }
    if !opcoes.som {
        nucleo.opcao(c"ao", c"null").map_err(|e| ruim(e.mensagem))?;
    }
    unsafe {
        let codigo = (api.iniciar)(m);
        nucleo
            .conferir(c"mpv_initialize", codigo)
            .map_err(|e| ruim(e.mensagem))?;
        let codigo = (api.fluxo)(
            m,
            c"glacier".as_ptr(),
            ponteiro(&*nucleo.balcao),
            fluxo::abrir,
        );
        nucleo
            .conferir(c"mpv_stream_cb_add_ro", codigo)
            .map_err(|e| ruim(e.mensagem))?;
        let codigo = (api.gancho)(m, 0, c"on_load".as_ptr(), 0);
        nucleo
            .conferir(c"mpv_hook_add", codigo)
            .map_err(|e| ruim(e.mensagem))?;
    }
    for (i, (nome, formato, _)) in OBSERVADAS.iter().enumerate() {
        let codigo = unsafe { (api.observar)(m, i as u64, nome.as_ptr(), *formato) };
        nucleo
            .conferir(nome, codigo)
            .map_err(|e| ruim(e.mensagem))?;
    }

    let pintor = PintorMpv::novo(&nucleo, opcoes, Box::new(sinais.quadro))?;
    unsafe {
        (api.render_ao_mudar)(pintor.render, acordar, ponteiro(&*pintor.acordar));
        (api.ao_acordar)(m, acordar, ponteiro(&*nucleo.acordar));
    }
    let motor = MotorMpv {
        nucleo,
        carga: None,
        atual: false,
        legendas: vec![],
        video: None,
        inicial: LegendaInicial::default(),
        preferidas: vec![],
        externas: vec![],
        protocolos: "",
        estilo: EstiloDaLegenda::default(),
        recuo: 0.0,
        numero_da_fonte: 0,
        na_rede: false,
        pulo: None,
        espera: None,
        chegou: None,
        pulando: false,
        reabrindo: None,
    };
    Ok((Box::new(motor), Box::new(pintor)))
}

fn ponteiro<T>(dado: &T) -> *mut c_void {
    std::ptr::from_ref(dado).cast_mut().cast()
}

struct MotorMpv {
    nucleo: Arc<Nucleo>,
    /// O endereço que acabou de ser pedido. Só ele pode abrir, e uma vez.
    carga: Option<CString>,
    /// O arquivo aberto é o pedido, e não um anterior com eventos ainda na fila.
    atual: bool,
    legendas: Vec<PathBuf>,
    /// O vídeo local cuja pasta pode ter legendas.
    video: Option<PathBuf>,
    inicial: LegendaInicial,
    /// Os idiomas de legenda, por ordem.
    preferidas: Vec<String>,
    externas: Vec<Externa>,
    /// Os que o FFmpeg pode abrir na mídia atual.
    protocolos: &'static str,
    estilo: EstiloDaLegenda,
    recuo: f64,
    numero_da_fonte: u64,
    /// O que está aberto vem por HTTP.
    na_rede: bool,
    /// Desde quando um pulo não chega, e desde quando a leitura está sem dados.
    pulo: Option<Instant>,
    espera: Option<Instant>,
    /// Quando vieram os últimos dados.
    chegou: Option<Instant>,
    pulando: bool,
    /// O que devolver quando a mesma mídia voltar a abrir.
    reabrindo: Option<Reabertura>,
}

/// Uma leitura presa há mais que isto não segura um pulo.
const PRESA: Duration = Duration::from_secs(1);

struct Reabertura {
    /// O áudio e a legenda ligados, quando são do próprio arquivo.
    audio: Option<i64>,
    legenda: Option<i64>,
    /// Com o título, o idioma e se estava ligada.
    legendas: Vec<(Externa, Faixa)>,
}

/// Uma legenda que veio de um arquivo: a libmpv só conhece o endereço que demos a ela.
struct Externa {
    endereco: String,
    arquivo: PathBuf,
    entrada: Option<String>,
    codificacao: Option<&'static str>,
    forcada: bool,
}

/// O que somar, e como.
struct Pedido<'a> {
    arquivo: &'a Path,
    /// Só esta, de dentro do `.zip`.
    entrada: Option<&'a str>,
    titulo: Option<&'a str>,
    idioma: Option<&'a str>,
    codificacao: Option<&'a str>,
    selecionar: bool,
}

impl<'a> Pedido<'a> {
    fn novo(arquivo: &'a Path) -> Self {
        Self {
            arquivo,
            entrada: None,
            titulo: None,
            idioma: None,
            codificacao: None,
            selecionar: false,
        }
    }
}

impl MotorMpv {
    /// A libmpv só atende a um pulo quando a leitura em curso volta, e a de um torrent pode esperar
    /// minutos por uma peça. Presa, a leitura é largada: o mesmo endereço é aberto de novo, já no ponto
    /// pedido. Fora daqui, isso é só um pulo.
    fn pular(&mut self, para: f64) -> Result<(), Erro> {
        if self.na_rede
            && self.presa()
            && !self.ja_lido(para)
            && let Some(endereco) = self.nucleo.ler("path")
        {
            return self.reabrir(&endereco, para);
        }
        self.pulo.get_or_insert_with(Instant::now);
        self.nucleo
            .comando(&[c"seek", &texto(para.to_string())?, c"absolute"])
    }

    fn presa(&self) -> bool {
        let ha_muito = |desde: Option<Instant>| desde.is_some_and(|d| d.elapsed() >= PRESA);
        // Tocando, a leitura adiantada para do mesmo jeito, e ninguém vê: ela não está de folga, e nada
        // chega.
        let adiantada = || self.nucleo.ler("demuxer-cache-idle").as_deref() == Some("no");
        ha_muito(self.pulo) || ha_muito(self.espera) || (ha_muito(self.chegou) && adiantada())
    }

    /// Está na memória: o pulo é atendido na hora, mesmo com a leitura presa.
    fn ja_lido(&self, para: f64) -> bool {
        let estado = self.nucleo.ler("demuxer-cache-state").unwrap_or_default();
        trechos(&estado)
            .iter()
            .any(|(de, ate)| (*de..*ate).contains(&para))
    }

    fn reabrir(&mut self, endereco: &str, inicio: f64) -> Result<(), Erro> {
        let n = self.nucleo.clone();
        // Presa outra vez antes de abrir: as legendas a devolver são as mesmas.
        if self.reabrindo.is_none() {
            let faixas = n.faixas();
            let mut legendas = vec![];
            for e in std::mem::take(&mut self.externas) {
                let dela = |f: &&Faixa| f.arquivo.as_deref() == Some(Path::new(&e.endereco));
                if let Some(f) = faixas.de(TipoDeFaixa::Legenda).find(dela) {
                    legendas.push((e, f.clone()));
                }
            }
            let ligada = |tipo| {
                let f = faixas.selecionada(tipo).filter(|f| !f.externa);
                f.map(|f| f.id)
            };
            self.reabrindo = Some(Reabertura {
                audio: ligada(TipoDeFaixa::Audio),
                legenda: ligada(TipoDeFaixa::Legenda),
                legendas,
            });
        }
        let alvo = texto(endereco)?;
        n.mudar(c"start", &inicio.to_string())?;
        self.pulo = Some(Instant::now());
        self.espera = None;
        self.chegou = None;
        self.carga = Some(alvo.clone());
        self.atual = false;
        n.comando(&[c"loadfile", &alvo, c"replace"])
    }

    /// O `on_load` para a libmpv antes de abrir qualquer coisa. Uma playlist, com qualquer extensão, faz
    /// ela pedir outro arquivo: é aqui que isso é barrado.
    fn conferir_carga(&mut self) -> Result<(), Erro> {
        let pedido = self.nucleo.ler("path");
        let esperado = self.carga.take().map(|c| c.to_string_lossy().into_owned());
        if pedido.is_some() && pedido == esperado {
            self.atual = true;
            return Ok(());
        }
        // Um arquivo anterior, ainda na fila quando o novo foi pedido.
        if !self.atual {
            self.carga = esperado.and_then(|e| texto(e).ok());
            let _ = self.nucleo.mudar(c"stream-open-filename", "");
            return Ok(());
        }
        self.atual = false;
        // Sem isto a libmpv abre o endereço antes de atender ao `stop`.
        let _ = self.nucleo.mudar(c"stream-open-filename", "");
        let _ = self.nucleo.comando(&[c"stop"]);
        Err(Erro::new(
            TipoDeErro::Recusado,
            "é uma lista de reprodução, e não um vídeo",
        ))
    }

    fn abriu(&mut self, para: &mut Vec<Evento>) {
        // Para o app, a mídia nunca fechou.
        if let Some(r) = self.reabrindo.take() {
            // Só agora: ao fechar o arquivo anterior, a libmpv esquece as escolhas.
            for (nome, tipo, id) in [
                (c"aid", TipoDeFaixa::Audio, r.audio),
                (c"sid", TipoDeFaixa::Legenda, r.legenda),
            ] {
                let agora = self.nucleo.faixas().selecionada(tipo).map(|f| f.id);
                if agora != id {
                    let _ = self
                        .nucleo
                        .mudar(nome, &id.map_or("no".into(), |i| i.to_string()));
                }
            }
            for (e, f) in r.legendas {
                let _ = self.somar(&Pedido {
                    arquivo: &e.arquivo,
                    entrada: e.entrada.as_deref(),
                    titulo: f.titulo.as_deref(),
                    idioma: f.idioma.as_deref(),
                    codificacao: e.codificacao,
                    selecionar: f.selecionada,
                });
            }
            para.push(Evento::Faixas(self.faixas()));
            para.push(self.esperando());
            return;
        }
        let mut escolhida = false;
        for arquivo in std::mem::take(&mut self.legendas) {
            let pedido = Pedido {
                selecionar: !escolhida,
                ..Pedido::novo(&arquivo)
            };
            // Uma legenda ruim não impede o vídeo.
            match self.somar(&pedido) {
                Ok(()) => escolhida = true,
                Err(e) => para.push(Evento::Recusou(e)),
            }
        }
        let achadas = self.video.take().map(|v| legenda::legendas_ao_lado(&v));
        for l in achadas.into_iter().flatten() {
            let _ = self.somar(&Pedido {
                idioma: l.idioma.as_deref(),
                ..Pedido::novo(&l.arquivo)
            });
        }
        if !escolhida && let Some(id) = self.primeira(&self.faixas()) {
            let _ = self.nucleo.mudar(c"sid", &id.to_string());
        }
        para.push(Evento::Faixas(self.faixas()));
        para.push(Evento::Abriu);
    }

    /// A legenda que começa ligada, quando não é a que a libmpv escolheu.
    fn primeira(&self, faixas: &Faixas) -> Option<i64> {
        let lugar = |f: &Faixa| legenda::preferencia(f.idioma.as_deref(), &self.preferidas);
        let legendas = || faixas.de(TipoDeFaixa::Legenda);
        match self.inicial {
            LegendaInicial::Nenhuma => None,
            LegendaInicial::SoForcada => {
                let forcadas = || legendas().filter(|f| f.forcada);
                let preferida = forcadas()
                    .filter_map(|f| Some((lugar(f)?, f.id)))
                    .min_by_key(|(l, _)| *l);
                preferida.map(|(_, id)| id).or_else(|| {
                    // Sem preferência, a que está na língua do que se ouve.
                    let som = faixas.selecionada(TipoDeFaixa::Audio)?.idioma.clone()?;
                    let som = [som];
                    forcadas()
                        .filter(|_| self.preferidas.is_empty())
                        .find(|f| legenda::preferencia(f.idioma.as_deref(), &som).is_some())
                        .map(|f| f.id)
                })
            }
            // A libmpv só escolhe entre as do próprio arquivo: a do lado ganha quando o idioma
            // dela é melhor, ou quando não há outra.
            LegendaInicial::Automatica => {
                let embutida = faixas.selecionada(TipoDeFaixa::Legenda);
                let a_bater = embutida.map(|f| lugar(f).unwrap_or(usize::MAX));
                let do_lado = || legendas().filter(|f| f.externa && !f.forcada);
                if self.preferidas.is_empty() {
                    let sem_idioma = do_lado().find(|f| f.idioma.is_none());
                    return match embutida {
                        Some(_) => None,
                        None => sem_idioma.or_else(|| do_lado().next()).map(|f| f.id),
                    };
                }
                // Quem deu à legenda o nome do vídeo, e mais nada, a quer: vale menos que um
                // idioma pedido, e mais que um que ninguém pediu.
                do_lado()
                    .filter_map(|f| {
                        let sem_idioma = f.idioma.is_none().then_some(usize::MAX - 1);
                        Some((lugar(f).or(sem_idioma)?, f.id))
                    })
                    .min_by_key(|(l, _)| *l)
                    .filter(|(l, _)| a_bater.is_none_or(|a| *l < a))
                    .map(|(_, id)| id)
            }
        }
    }

    /// Lê o arquivo e entrega à libmpv o que há nele. Um que já tinha entrado é trocado.
    fn somar(&mut self, p: &Pedido) -> Result<(), Erro> {
        let lidas = legenda::ler(p.arquivo, p.entrada, p.codificacao)?;
        let antigas = self.externas.len();
        let varias = lidas.len() > 1;
        let mut falha = None;
        let mut entrou = false;
        for l in lidas {
            let (lingua, forcada) = legenda::do_nome(&l.nome);
            let lingua = p.idioma.map(str::to_string).or(lingua);
            // Num pacote com várias, o título dado não diria qual é qual.
            let titulo = p.titulo.filter(|_| !varias).unwrap_or(&l.nome);
            let modo = if p.selecionar && !entrou {
                c"select"
            } else {
                c"auto"
            };
            let (endereco, dados, codificacao) = match l.conteudo {
                Conteudo::Arquivo(a) => (caminho(&a)?, None, None),
                Conteudo::Texto(d, c) => (self.em_memoria(&l.extensao)?, Some(d), Some(c)),
                Conteudo::Imagem(d) => (self.em_memoria(&l.extensao)?, Some(d), None),
            };
            let nome = endereco.to_string_lossy().into_owned();
            let n = self.nucleo.clone();
            match dados {
                Some(d) => {
                    let d: Arc<[u8]> = d.into();
                    let abrir = move || {
                        let fonte = fluxo::EmMemoria(std::io::Cursor::new(d.clone()));
                        Ok(Box::new(fonte) as Box<dyn crate::Fonte>)
                    };
                    let origem = Origem::Fonte(Arc::new(abrir));
                    trancar(&n.balcao).push((nome.clone(), origem));
                }
                // O `.sub` do VobSub, quem abre é o FFmpeg.
                None => n.mudar(c"demuxer-lavf-o", &protocolos("file"))?,
            }
            let r = n.comando(&[
                c"sub-add",
                &endereco,
                modo,
                &texto(titulo)?,
                &texto(lingua.unwrap_or_default())?,
            ]);
            let _ = n.mudar(c"demuxer-lavf-o", &protocolos(self.protocolos));
            trancar(&n.balcao).retain(|(e, _)| *e != nome);
            if r.is_err() {
                falha = Some(Erro::new(
                    TipoDeErro::Formato,
                    format!("não consegui ler a legenda {}", p.arquivo.display()),
                ));
                continue;
            }
            entrou = true;
            self.externas.push(Externa {
                endereco: nome,
                arquivo: p.arquivo.into(),
                entrada: l.entrada,
                codificacao,
                forcada,
            });
        }
        if !entrou {
            return Err(falha.unwrap_or_else(|| {
                Erro::new(TipoDeErro::Formato, "não há legenda neste arquivo")
            }));
        }
        let novas = self.externas.split_off(antigas);
        let (saem, ficam) = std::mem::take(&mut self.externas)
            .into_iter()
            .partition::<Vec<_>, _>(|a| {
                novas
                    .iter()
                    .any(|n| n.arquivo == a.arquivo && n.entrada == a.entrada)
            });
        self.externas = ficam;
        self.externas.extend(novas);
        for velha in saem {
            // Uma em imagem é o mesmo endereço duas vezes: sai a primeira.
            if let Some(id) = self.nucleo.faixas().de(TipoDeFaixa::Legenda).find_map(|f| {
                let dela = f.arquivo.as_deref() == Some(Path::new(&velha.endereco));
                dela.then_some(f.id)
            }) {
                let _ = self
                    .nucleo
                    .comando(&[c"sub-remove", &texto(id.to_string())?]);
            }
        }
        Ok(())
    }

    fn em_memoria(&mut self, extensao: &str) -> Result<CString, Erro> {
        self.numero_da_fonte += 1;
        texto(format!("glacier://{}.{extensao}", self.numero_da_fonte))
    }

    /// As da libmpv, com o que só nós sabemos das externas.
    fn faixas(&self) -> Faixas {
        let mut faixas = self.nucleo.faixas();
        for f in &mut faixas.faixas {
            let Some(externa) = f
                .arquivo
                .as_deref()
                .and_then(|a| self.externas.iter().find(|e| Path::new(&e.endereco) == a))
            else {
                continue;
            };
            f.codificacao = externa.codificacao.map(str::to_string);
            f.forcada |= externa.forcada;
            f.arquivo = Some(externa.arquivo.clone());
        }
        faixas
    }

    fn recodificar(&mut self, codificacao: Option<&str>) -> Result<(), Erro> {
        let faixas = self.nucleo.faixas();
        let ligada = faixas.selecionada(TipoDeFaixa::Legenda);
        let externa = ligada.and_then(|f| {
            let endereco = f.arquivo.as_deref()?;
            let e = self
                .externas
                .iter()
                .find(|e| Path::new(&e.endereco) == endereco && e.codificacao.is_some())?;
            Some((e.arquivo.clone(), e.entrada.clone(), f))
        });
        let Some((arquivo, entrada, f)) = externa else {
            return Err(Erro::new(
                TipoDeErro::Comando,
                "a legenda ligada não veio de um arquivo de texto",
            ));
        };
        self.somar(&Pedido {
            arquivo: &arquivo,
            entrada: entrada.as_deref(),
            titulo: f.titulo.as_deref(),
            idioma: f.idioma.as_deref(),
            codificacao,
            selecionar: true,
        })
    }

    /// Nenhuma destas é essencial, e os nomes mudaram entre as versões: a que falta é pulada.
    fn estilizar(&self) {
        let (n, e) = (&self.nucleo, &self.estilo);
        let cor = |[r, g, b, a]: legenda::Cor| format!("#{a:02X}{r:02X}{g:02X}{b:02X}");
        let com_fundo = e.fundo[3] > 0;
        let fonte = if e.fonte.is_empty() {
            "sans-serif"
        } else {
            &e.fonte
        };
        n.mudar_uma(&[c"sub-font"], fonte);
        n.mudar_uma(&[c"sub-font-size"], "44");
        n.mudar_uma(&[c"sub-scale"], &e.tamanho.to_string());
        n.mudar_uma(&[c"sub-color"], &cor(e.cor));
        n.mudar_uma(&[c"sub-bold"], sim_ou_nao(e.negrito));
        n.mudar_uma(
            &[c"sub-outline-size", c"sub-border-size"],
            &e.contorno.to_string(),
        );
        n.mudar_uma(
            &[c"sub-outline-color", c"sub-border-color"],
            &cor(e.cor_do_contorno),
        );
        n.mudar_uma(&[c"sub-shadow-offset"], "0");
        n.mudar_uma(&[c"sub-back-color"], &cor(e.fundo));
        n.mudar_uma(
            &[c"sub-border-style"],
            if com_fundo {
                "background-box"
            } else {
                "outline-and-shadow"
            },
        );
        let antes = n.ler("sub-ass-override");
        if e.sobre_o_autor {
            n.mudar_uma(&[c"sub-ass-override"], "force");
        } else if n.mudar(c"sub-ass-override", "scale").is_err() {
            n.mudar_uma(&[c"sub-ass-override"], "yes");
        }
        self.posicionar();
        // Esta opção joga fora as falas já lidas. Tocando, elas voltam sozinhas; parado, só com
        // um pulo.
        if self.atual && antes != n.ler("sub-ass-override") {
            let _ = n.comando(&[c"seek", c"0", c"relative+exact"]);
        }
    }

    fn posicionar(&self) {
        let livre = (1.0 - self.recuo) * 100.0;
        let posicao = self.estilo.posicao.min(livre).round();
        self.nucleo.mudar_uma(&[c"sub-pos"], &posicao.to_string());
    }

    /// Um pulo para onde não há dados também é espera, e a libmpv não o conta como tal. Num arquivo ele
    /// é imediato, e o aviso só piscaria.
    fn esperando(&self) -> Evento {
        Evento::Esperando(self.espera.is_some() || (self.na_rede && self.pulando))
    }

    fn propriedade(
        &mut self,
        qual: Observada,
        p: &ffi::Propriedade,
        vistas: &mut bool,
        para: &mut Vec<Evento>,
    ) {
        // SAFETY: o `formato` diz o que há em `dado`; sem valor, ele vem como `NENHUM`.
        let (real, logico) = unsafe {
            match p.formato {
                formato::REAL => (Some(*(p.dado as *const f64)), None),
                formato::LOGICO => (None, Some(*(p.dado as *const c_int) != 0)),
                _ => (None, None),
            }
        };
        match qual {
            Observada::Esperando => self.espera = logico.unwrap_or(false).then(Instant::now),
            Observada::Pulando => self.pulando = logico.unwrap_or(false),
            Observada::Carregado => self.chegou = Some(Instant::now()),
            _ => {}
        }
        // Entre fechar e abrir de novo, a libmpv diz que não há duração nem como avançar.
        if self.reabrindo.is_some() && qual != Observada::Pausada {
            return;
        }
        para.extend(match qual {
            Observada::Posicao => real.map(|p| Evento::Posicao(p.max(0.0))),
            Observada::Duracao => Some(Evento::Duracao(real)),
            Observada::Carregado => real.map(Evento::Carregado),
            Observada::PodeAvancar => logico.map(Evento::PodeAvancar),
            Observada::Pausada => logico.map(Evento::Pausada),
            Observada::Esperando | Observada::Pulando => Some(self.esperando()),
            Observada::Fim => Some(Evento::Fim(logico.unwrap_or(false))),
            // As duas listas mudam juntas, e são lidas uma vez.
            Observada::Faixas => {
                *vistas = true;
                None
            }
        });
    }
}

/// `chave=%n%valor`: o formato em que a mpv não interpreta nada do valor.
fn protocolos(lista: &str) -> String {
    format!("protocol_whitelist=%{}%{lista}", lista.len())
}

/// Os `seekable-ranges` do JSON do `demuxer-cache-state`: `{"start":1.5,"end":9.0}`, em qualquer ordem.
fn trechos(estado: &str) -> Vec<(f64, f64)> {
    let Some((_, lista)) = estado.split_once("\"seekable-ranges\":[") else {
        return vec![];
    };
    let lista = lista.split(']').next().unwrap_or_default();
    lista
        .split('}')
        .filter_map(|trecho| {
            let campo = |nome: &str| {
                let (_, resto) = trecho.split_once(nome)?;
                resto.split(',').next()?.trim().parse().ok()
            };
            Some((campo("\"start\":")?, campo("\"end\":")?))
        })
        .collect()
}

fn sim_ou_nao(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

impl Motor for MotorMpv {
    fn abrir(&mut self, midia: &Midia) -> Result<(), Erro> {
        let destino = match &midia.origem {
            Origem::Arquivo(a) => Some(endereco::arquivo(a, midia.rede)?),
            Origem::Endereco(e) => Some(endereco::conferir(e, midia.rede)?),
            Origem::Fonte(_) => None,
        };
        self.na_rede = matches!(destino, Some(Destino::Http { .. }));
        (self.pulo, self.espera, self.chegou) = (None, None, None);
        self.reabrindo = None;
        let mut legendas = vec![];
        for l in &midia.legendas {
            legendas.push(endereco::legenda(l, midia.rede)?);
        }
        self.video = match &destino {
            Some(Destino::Arquivo(a)) if midia.legendas_ao_lado => Some(a.clone()),
            _ => None,
        };
        let n = self.nucleo.clone();
        trancar(&n.balcao).clear();
        // O que o FFmpeg pode abrir por conta própria, a partir do que está no arquivo. A própria mpv lê
        // o arquivo local e a `Fonte`, então ali não sobra nada.
        let (alvo, permitidos, prazo, lista) = match destino {
            Some(Destino::Arquivo(a)) => (caminho(&a)?, "", 30, false),
            Some(Destino::Http { url, local: true }) => (texto(url)?, "http,tcp", 300, false),
            Some(Destino::Http { url, local: false }) => {
                let fim = url.find(['?', '#']).unwrap_or(url.len());
                let nome = url[..fim].to_ascii_lowercase();
                let lista = nome.ends_with(".m3u8") || nome.ends_with(".mpd");
                (texto(url)?, "http,https,tcp,tls,crypto,data", 30, lista)
            }
            None => {
                self.numero_da_fonte += 1;
                let endereco = format!("glacier://{}", self.numero_da_fonte);
                trancar(&n.balcao).push((endereco.clone(), midia.origem.clone()));
                (texto(endereco)?, "", 30, false)
            }
        };
        n.mudar(c"stream-lavf-o", &protocolos(permitidos))?;
        n.mudar(c"demuxer-lavf-o", &protocolos(permitidos))?;
        self.protocolos = permitidos;
        // HLS e DASH são listas de endereços por natureza. Só o FFmpeg as lê, com os protocolos acima: um
        // `edl` ou um `cue` com o mesmo nome não chega aos leitores da mpv.
        n.mudar(c"access-references", sim_ou_nao(lista))?;
        n.mudar(c"demuxer", if lista { "lavf" } else { "" })?;
        let _ = n.mudar(c"network-timeout", &prazo.to_string());

        for (nome, valor) in [
            (c"vid", "auto"),
            (c"aid", "auto"),
            (
                c"sid",
                if midia.legenda_inicial == LegendaInicial::Automatica {
                    "auto"
                } else {
                    "no"
                },
            ),
        ] {
            n.mudar(nome, valor)?;
        }
        n.mudar(c"alang", &midia.idiomas_de_audio.join(","))?;
        n.mudar(c"slang", &midia.idiomas_de_legenda.join(","))?;
        n.mudar(c"sub-delay", &midia.atraso_da_legenda.to_string())?;
        n.mudar(c"start", &midia.inicio.to_string())?;
        n.mudar(c"pause", sim_ou_nao(midia.pausada))?;
        self.comando(&Comando::Repetir(midia.repetir))?;
        self.comando(&Comando::Velocidade(midia.velocidade))?;
        self.comando(&Comando::Volume(midia.volume))?;
        self.comando(&Comando::Mudo(midia.mudo))?;
        self.comando(&Comando::Encaixar(midia.encaixe))?;

        self.estilo = midia.estilo_da_legenda.clone();
        self.recuo = midia.recuo_da_legenda;
        self.estilizar();
        self.inicial = midia.legenda_inicial;
        self.preferidas = midia.idiomas_de_legenda.clone();
        self.externas.clear();
        self.legendas = legendas;
        self.carga = Some(alvo.clone());
        self.atual = false;
        n.comando(&[c"loadfile", &alvo, c"replace"])
    }

    fn comando(&mut self, comando: &Comando) -> Result<(), Erro> {
        let n = &self.nucleo.clone();
        match comando {
            Comando::Tocar => n.mudar(c"pause", "no"),
            Comando::Pausar => n.mudar(c"pause", "yes"),
            Comando::Alternar => n.comando(&[c"cycle", c"pause"]),
            Comando::Parar => {
                self.carga = None;
                n.comando(&[c"stop"])
            }
            Comando::IrPara(p) => self.pular(*p),
            Comando::Avancar(s) => match n.numero::<f64>("time-pos") {
                Some(agora) if self.na_rede => self.pular((agora + s).max(0.0)),
                _ => n.comando(&[c"seek", &texto(s.to_string())?, c"relative"]),
            },
            Comando::Velocidade(v) => n.mudar(c"speed", &v.to_string()),
            Comando::Volume(v) => n.mudar(c"volume", &(v * 100.0).to_string()),
            Comando::Mudo(m) => n.mudar(c"mute", sim_ou_nao(*m)),
            Comando::Repetir(r) => n.mudar(c"loop-file", if *r { "inf" } else { "no" }),
            Comando::Selecionar(tipo, id) => {
                let nome = match tipo {
                    TipoDeFaixa::Video => c"vid",
                    TipoDeFaixa::Audio => c"aid",
                    TipoDeFaixa::Legenda => c"sid",
                };
                // A mpv aceita um número que não existe e desliga a faixa.
                if let Some(id) = id
                    && !n.faixas().de(*tipo).any(|f| f.id == *id)
                {
                    return Err(Erro::new(TipoDeErro::Comando, format!("não há faixa {id}")));
                }
                // Ligar uma faixa do arquivo relê o que já estava na memória, e isso também espera.
                let externa = n.faixas().de(*tipo).any(|f| Some(f.id) == *id && f.externa);
                let presa = id.is_some() && !externa && self.na_rede && self.presa();
                n.mudar(nome, &id.map_or("no".into(), |i| i.to_string()))?;
                match (n.ler("path"), n.numero("time-pos")) {
                    (Some(endereco), Some(agora)) if presa => self.reabrir(&endereco, agora),
                    _ => Ok(()),
                }
            }
            Comando::AdicionarLegenda {
                arquivo,
                titulo,
                idioma,
                codificacao,
                selecionar,
            } => {
                let arquivo = endereco::legenda(arquivo, false)?;
                self.somar(&Pedido {
                    arquivo: &arquivo,
                    entrada: None,
                    titulo: titulo.as_deref(),
                    idioma: idioma.as_deref(),
                    codificacao: codificacao.as_deref(),
                    selecionar: *selecionar,
                })
            }
            Comando::CodificacaoDaLegenda(c) => self.recodificar(c.as_deref()),
            Comando::AtrasoDaLegenda(s) => n.mudar(c"sub-delay", &s.to_string()),
            // A sessão já a transformou na de cima.
            Comando::AtrasarLegenda(_) => Ok(()),
            Comando::EstiloDaLegenda(e) => {
                self.estilo = (**e).clone();
                self.estilizar();
                Ok(())
            }
            Comando::RecuoDaLegenda(r) => {
                self.recuo = *r;
                self.posicionar();
                Ok(())
            }
            Comando::Encaixar(e) => {
                n.mudar(c"keepaspect", sim_ou_nao(*e != Encaixe::Esticar))?;
                n.mudar(c"panscan", if *e == Encaixe::Cobrir { "1" } else { "0" })?;
                n.mudar(c"video-unscaled", sim_ou_nao(*e == Encaixe::Original))
            }
        }
    }

    fn eventos(&mut self, para: &mut Vec<Evento>) {
        let nucleo = self.nucleo.clone();
        let mut mudaram_as_faixas = false;
        loop {
            // SAFETY: o evento vale até a próxima chamada, e só esta thread chama. O tipo de `dado` é o do
            // evento.
            let e = unsafe { &*(nucleo.api.evento)(nucleo.m, 0.0) };
            match e.id {
                evento::NADA => break,
                evento::GANCHO => {
                    let id = unsafe { (*(e.dado as *const ffi::Gancho)).id };
                    if let Err(erro) = self.conferir_carga() {
                        para.push(Evento::Falhou(erro));
                    }
                    unsafe { (nucleo.api.seguir)(nucleo.m, id) };
                }
                evento::ABRIU if self.atual => self.abriu(para),
                // O `start` valeu. Se ficasse, a repetição voltaria para ele, e não para o começo.
                evento::RECOMECOU => {
                    self.pulo = None;
                    let _ = nucleo.mudar(c"start", "none");
                }
                evento::FIM_DO_ARQUIVO if self.atual => {
                    let fim = unsafe { &*(e.dado as *const ffi::FimDoArquivo) };
                    // Uma playlist termina e a próxima carga vem por aí: quem conta é o gancho.
                    if fim.motivo == REDIRECIONOU {
                        continue;
                    }
                    self.atual = false;
                    para.push(if fim.motivo == ffi::MOTIVO_ERRO {
                        Evento::Falhou(self.falha(fim.erro))
                    } else {
                        Evento::Fechou
                    });
                }
                evento::PROPRIEDADE => {
                    let p = unsafe { &*(e.dado as *const ffi::Propriedade) };
                    if let Some((_, _, qual)) = OBSERVADAS.get(e.dono as usize) {
                        self.propriedade(*qual, p, &mut mudaram_as_faixas, para);
                    }
                }
                _ => {}
            }
        }
        if mudaram_as_faixas && self.atual {
            para.push(Evento::Faixas(self.faixas()));
        }
    }

    fn recursos(&self) -> Recursos {
        let tem = |opcao: &str| {
            self.nucleo
                .ler(&format!("option-info/{opcao}/name"))
                .is_some()
        };
        Recursos {
            atraso_da_segunda_legenda: tem("secondary-sub-delay"),
            gravar: tem("stream-record"),
        }
    }

    fn tecnicos(&self) -> String {
        let ler = |nome: &str| self.nucleo.ler(nome).unwrap_or_else(|| "?".into());
        format!(
            "{} {}x{} {} | placa: {} | pintura: {} | bits/s {} | perdidos: mpv {}, decodificador {}",
            ler("video-format"),
            ler("video-params/w"),
            ler("video-params/h"),
            ler("video-params/pixelformat"),
            ler("hwdec-current"),
            trancar(&self.nucleo.pintura),
            ler("video-bitrate"),
            ler("frame-drop-count"),
            ler("decoder-frame-drop-count"),
        )
    }
}

const REDIRECIONOU: c_int = 5;

impl MotorMpv {
    fn falha(&self, codigo: c_int) -> Erro {
        let (tipo, texto) = match codigo {
            ffi::erro::LEITURA => (TipoDeErro::Leitura, "não consegui ler o arquivo".into()),
            ffi::erro::FORMATO => (TipoDeErro::Formato, "não conheço este formato".into()),
            ffi::erro::NADA_A_TOCAR => (
                TipoDeErro::Formato,
                "não há vídeo nem áudio que eu saiba tocar".into(),
            ),
            c => (TipoDeErro::Formato, self.nucleo.api.texto_do_erro(c)),
        };
        Erro::new(tipo, texto)
    }
}

/// Quanto falta para `hora`, no relógio em microssegundos da mpv. A 0.37 e as seguintes dizem a
/// hora em nanossegundos, contra a própria documentação: vale a leitura que cai perto de agora.
fn falta_para(hora: i64, relogio: i64) -> Option<Duration> {
    if hora == 0 {
        return None;
    }
    [hora, hora / 1000]
        .into_iter()
        .map(|h| h - relogio)
        .find(|f| f.abs() < 1_000_000)
        .map(|f| Duration::from_micros(f.max(0) as u64))
}

struct PintorMpv {
    render: Alca,
    /// Quem converte e reduz o quadro. `None` é a CPU.
    #[cfg(target_os = "linux")]
    placa: Option<Box<placa::Placa>>,
    /// Se a placa já está em uso na thread que pinta.
    #[cfg(target_os = "linux")]
    presa: bool,
    nucleo: Arc<Nucleo>,
    /// Na mão da libmpv, como o do [`Nucleo`].
    acordar: Box<Acordar>,
}

// SAFETY: só uma thread o usa por vez. O contexto da placa é solto por quem o criou, e a que pinta o
// prende antes de usar.
unsafe impl Send for PintorMpv {}

/// O mais simples que a placa faz, e o que um player comum faz: cabe na mais fraca.
#[cfg(target_os = "linux")]
const NA_PLACA: [(&CStr, &CStr); 9] = [
    (c"scale", c"bilinear"),
    (c"cscale", c"bilinear"),
    (c"dscale", c"bilinear"),
    (c"dither-depth", c"no"),
    (c"correct-downscaling", c"no"),
    (c"linear-downscaling", c"no"),
    (c"sigmoid-upscaling", c"no"),
    (c"hdr-compute-peak", c"no"),
    (c"deband", c"no"),
];

impl PintorMpv {
    fn novo(nucleo: &Arc<Nucleo>, opcoes: &Opcoes, acordar: Box<Acordar>) -> Result<Self, Erro> {
        #[cfg(target_os = "linux")]
        match Self::na_placa(nucleo, opcoes, acordar.clone()) {
            Ok(Some(p)) => return Ok(p),
            Ok(None) => {}
            Err(e) => *trancar(&nucleo.pintura) = format!("CPU: {e}"),
        }
        #[cfg(not(target_os = "linux"))]
        let _ = opcoes;
        let mut params = [Param::new(param::API, c"sw".as_ptr()), Param::FIM];
        Ok(Self {
            render: Self::criar(nucleo, &mut params)?,
            #[cfg(target_os = "linux")]
            placa: None,
            #[cfg(target_os = "linux")]
            presa: false,
            nucleo: nucleo.clone(),
            acordar,
        })
    }

    fn criar(nucleo: &Nucleo, params: &mut [Param]) -> Result<Alca, Erro> {
        let mut render = null_mut();
        let codigo =
            unsafe { (nucleo.api.render_criar)(&mut render, nucleo.m, params.as_mut_ptr()) };
        nucleo
            .conferir(c"mpv_render_context_create", codigo)
            .map_err(|e| Erro::new(TipoDeErro::Biblioteca, e.mensagem))?;
        Ok(render)
    }

    /// `None` quando a pessoa, ou o app, pediu a CPU.
    #[cfg(target_os = "linux")]
    fn na_placa(
        nucleo: &Arc<Nucleo>,
        opcoes: &Opcoes,
        acordar: Box<Acordar>,
    ) -> Result<Option<Self>, Erro> {
        let pedido = match (opcoes.pintura, std::env::var("GLACIER_VIDEO_PINTURA")) {
            (Pintura::Automatica, Ok(p)) if p == "placa" => Pintura::Placa,
            (Pintura::Automatica, Ok(p)) if p == "cpu" => Pintura::Cpu,
            (p, _) => p,
        };
        if pedido == Pintura::Cpu {
            return Ok(None);
        }
        let placa = Box::new(placa::Placa::nova(pedido == Pintura::Placa)?);
        for (nome, valor) in NA_PLACA {
            let _ = nucleo.opcao(nome, valor);
        }
        let inicio = placa.inicio();
        let mut params = [
            Param::new(param::API, c"opengl".as_ptr()),
            Param::new(param::GL_INICIO, &raw const inicio),
            Param::FIM,
        ];
        let render = Self::criar(nucleo, &mut params);
        placa.em_uso(false);
        *trancar(&nucleo.pintura) = placa.nome.clone();
        Ok(Some(Self {
            render: render?,
            placa: Some(placa),
            presa: false,
            nucleo: nucleo.clone(),
            acordar,
        }))
    }

    /// Prende a placa à thread que chama, na primeira vez.
    #[cfg(target_os = "linux")]
    fn prender(&mut self) {
        if let Some(p) = &self.placa
            && !self.presa
        {
            p.em_uso(true);
            self.presa = true;
        }
    }

    fn desenhar(&self, params: &mut [Param]) -> Result<(), Erro> {
        let codigo = unsafe { (self.nucleo.api.render_desenhar)(self.render, params.as_mut_ptr()) };
        self.nucleo.conferir(c"mpv_render_context_render", codigo)
    }
}

impl Pintor for PintorMpv {
    fn tem_novo(&mut self) -> bool {
        #[cfg(target_os = "linux")]
        self.prender();
        unsafe { (self.nucleo.api.render_novidade)(self.render) & 1 != 0 }
    }

    fn hora(&mut self) -> Option<Instant> {
        let mut proximo = ffi::Proximo::default();
        let api = &self.nucleo.api;
        let (codigo, relogio) = unsafe {
            let p = Param::new(param::PROXIMO, &raw mut proximo);
            (
                (api.render_saber)(self.render, p),
                (api.relogio)(self.nucleo.m),
            )
        };
        if codigo < 0 {
            return None;
        }
        falta_para(proximo.hora, relogio).map(|f| Instant::now() + f)
    }

    fn pintar(&mut self, tamanho: Tamanho, passo: usize, destino: &mut [u8]) -> Result<(), Erro> {
        #[cfg(target_os = "linux")]
        if let Some(mut placa) = self.placa.take() {
            let feito = placa.quadro(tamanho).and_then(|quadro| {
                self.desenhar(&mut [
                    Param::new(param::GL_QUADRO, &raw const quadro),
                    Param::new(param::ESPERAR_A_HORA, &raw const NAO),
                    Param::FIM,
                ])
            });
            if feito.is_ok() {
                placa.ler(passo, destino);
            }
            self.placa = Some(placa);
            return feito;
        }
        // A libmpv escreve por este ponteiro: a conta é a única proteção.
        assert!(passo >= tamanho.largura as usize * 4);
        assert!(destino.len() >= passo * tamanho.altura as usize);
        let lados = [tamanho.largura as c_int, tamanho.altura as c_int];
        self.desenhar(&mut [
            Param::new(param::TAMANHO, lados.as_ptr()),
            Param::new(param::FORMATO, c"rgb0".as_ptr()),
            Param::new(param::PASSO, &raw const passo),
            Param::new(param::DESTINO, destino.as_mut_ptr()),
            Param::new(param::ESPERAR_A_HORA, &raw const NAO),
            Param::FIM,
        ])
    }

    fn pular(&mut self) {
        let _ = self.desenhar(&mut [
            Param::new(param::SO_PULAR, &raw const SIM),
            Param::new(param::ESPERAR_A_HORA, &raw const NAO),
            Param::FIM,
        ]);
    }
}

static SIM: c_int = 1;
static NAO: c_int = 0;

impl Drop for PintorMpv {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(p) = &self.placa {
            p.em_uso(true);
        }
        // SAFETY: antes da instância, que o `Arc` ainda segura. Depois disto o callback não roda mais.
        unsafe { (self.nucleo.api.render_largar)(self.render) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hora_vem_em_micro_ou_em_nanossegundos() {
        let agora = 20_000_000_000;
        let em = |ms: i64| Some(Duration::from_millis(ms as u64));
        assert_eq!(falta_para(agora + 40_000, agora), em(40));
        assert_eq!(falta_para((agora + 40_000) * 1000, agora), em(40));
        assert_eq!(falta_para((agora - 5_000) * 1000, agora), em(0));
        assert_eq!(falta_para(0, agora), None);
        assert_eq!(falta_para(agora + 9_000_000, agora), None);
    }

    #[test]
    fn le_os_trechos_na_memoria() {
        let estado = r#"{"cache-end":9.5,"seekable-ranges":[{"start":0.0,"end":9.5},{"end":31,"start":30.25}],"eof":false}"#;
        assert_eq!(trechos(estado), [(0.0, 9.5), (30.25, 31.0)]);
        assert_eq!(trechos(r#"{"seekable-ranges":[],"eof":true}"#), []);
        assert_eq!(trechos(""), []);
    }

    #[test]
    fn o_hwdec_da_pessoa_vence_o_padrao() {
        let de = |p: Option<&str>| decodificadores(p.map(str::to_owned));
        assert_eq!(de(None).as_c_str(), HWDEC_PADRAO);
        assert_eq!(de(Some("  ")).as_c_str(), HWDEC_PADRAO);
        assert_eq!(de(Some(" vaapi-copy ")).as_c_str(), c"vaapi-copy");
        assert_eq!(de(Some("no")).as_c_str(), c"no");
    }
}
