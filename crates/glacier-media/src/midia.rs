use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use crate::{Encaixe, EstiloDaLegenda, LegendaInicial};

/// Desbloqueia uma [`Fonte`] parada numa leitura. Chamado de outra thread.
pub type Cancelador = Box<dyn Fn() + Send + Sync>;

/// Um arquivo que o app entrega por leitura, e não por caminho: um torrent, um zip, um asset.
pub trait Fonte: Send {
    /// O total de bytes, se já se sabe.
    fn tamanho(&self) -> Option<u64>;
    /// Como [`io::Read::read`]: pode esperar pelos dados, e zero é o fim.
    fn ler(&mut self, destino: &mut [u8]) -> io::Result<usize>;
    fn ir_para(&mut self, posicao: u64) -> io::Result<()>;
    /// Quem pode esperar em `ler` devolve um: sem ele, fechar a sessão espera a leitura acabar.
    /// Depois de cancelada, a fonte não é mais usada, e `ler` pode devolver erro.
    fn cancelador(&self) -> Option<Cancelador> {
        None
    }
}

type AbrirFonte = dyn Fn() -> io::Result<Box<dyn Fonte>> + Send + Sync;

/// De onde vem o que se toca.
#[derive(Clone)]
pub enum Origem {
    /// Um caminho, ou um endereço `file://`, `http://` ou `https://`.
    Endereco(String),
    Arquivo(PathBuf),
    /// Chamada a cada abertura, na thread do motor.
    Fonte(Arc<AbrirFonte>),
}

impl fmt::Debug for Origem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Endereco(e) => write!(f, "Endereco({e:?})"),
            Self::Arquivo(a) => write!(f, "Arquivo({a:?})"),
            Self::Fonte(_) => f.write_str("Fonte"),
        }
    }
}

/// O que abrir, e como começar.
#[derive(Debug, Clone)]
pub struct Midia {
    pub origem: Origem,
    /// Aceita endereço de fora da máquina. Um endereço local (`127.0.0.1`, `localhost`, `[::1]`)
    /// nunca precisa disto; ainda assim, se ele redirecionar para fora, o motor segue.
    pub rede: bool,
    /// Em segundos.
    pub inicio: f64,
    pub pausada: bool,
    pub repetir: bool,
    /// `1.0` é o normal; vai até `2.0`.
    pub volume: f64,
    pub mudo: bool,
    pub velocidade: f64,
    pub encaixe: Encaixe,
    /// Arquivos de legenda, em texto ou imagem, soltos ou dentro de um `.zip` ou `.gz`. O primeiro
    /// já entra ligado.
    pub legendas: Vec<PathBuf>,
    /// Procura as legendas que estão ao lado de um vídeo local (ver
    /// [`legendas_ao_lado`](crate::legendas_ao_lado)).
    pub legendas_ao_lado: bool,
    pub legenda_inicial: LegendaInicial,
    pub estilo_da_legenda: EstiloDaLegenda,
    /// Ver [`Comando::RecuoDaLegenda`](crate::Comando::RecuoDaLegenda).
    pub recuo_da_legenda: f64,
    /// Em segundos; positivo atrasa a legenda.
    pub atraso_da_legenda: f64,
    /// Por ordem de preferência: `["pt-BR", "pt", "en"]`.
    pub idiomas_de_audio: Vec<String>,
    pub idiomas_de_legenda: Vec<String>,
}

impl Midia {
    pub fn new(origem: Origem) -> Self {
        Self {
            origem,
            rede: false,
            inicio: 0.0,
            pausada: false,
            repetir: false,
            volume: 1.0,
            mudo: false,
            velocidade: 1.0,
            encaixe: Encaixe::Caber,
            legendas: vec![],
            legendas_ao_lado: false,
            legenda_inicial: LegendaInicial::Automatica,
            estilo_da_legenda: EstiloDaLegenda::default(),
            recuo_da_legenda: 0.0,
            atraso_da_legenda: 0.0,
            idiomas_de_audio: vec![],
            idiomas_de_legenda: vec![],
        }
    }

    pub fn arquivo(caminho: impl Into<PathBuf>) -> Self {
        Self::new(Origem::Arquivo(caminho.into()))
    }

    pub fn endereco(endereco: impl Into<String>) -> Self {
        Self::new(Origem::Endereco(endereco.into()))
    }

    pub fn fonte<F: Fonte + 'static>(
        abrir: impl Fn() -> io::Result<F> + Send + Sync + 'static,
    ) -> Self {
        Self::new(Origem::Fonte(Arc::new(move || Ok(Box::new(abrir()?)))))
    }

    pub fn rede(mut self, rede: bool) -> Self {
        self.rede = rede;
        self
    }

    pub fn inicio(mut self, segundos: f64) -> Self {
        self.inicio = segundos;
        self
    }

    pub fn pausada(mut self, pausada: bool) -> Self {
        self.pausada = pausada;
        self
    }

    pub fn repetir(mut self, repetir: bool) -> Self {
        self.repetir = repetir;
        self
    }

    pub fn legenda(mut self, arquivo: impl Into<PathBuf>) -> Self {
        self.legendas.push(arquivo.into());
        self
    }
}
