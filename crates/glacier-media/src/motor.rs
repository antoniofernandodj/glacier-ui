//! O contrato com quem decodifica. Nada daqui nomeia a mpv.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use crate::{Erro, EstiloDaLegenda, Midia, Tamanho};

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Comando {
    /// Depois do fim, recomeça.
    Tocar,
    Pausar,
    Alternar,
    /// Fecha a mídia e deixa a sessão ociosa.
    Parar,
    /// Em segundos, do começo.
    IrPara(f64),
    /// Em segundos, da posição atual; negativo volta.
    Avancar(f64),
    /// De `0.25` a `4.0`, sem mudar o tom.
    Velocidade(f64),
    /// De `0.0` a `2.0`; `1.0` é o normal.
    Volume(f64),
    Mudo(bool),
    Repetir(bool),
    /// O `id` de uma [`Faixa`]; `None` desliga.
    Selecionar(TipoDeFaixa, Option<i64>),
    /// De um `.zip` com várias entram todas, e a primeira é a ligada.
    AdicionarLegenda {
        arquivo: PathBuf,
        /// Sem título, vale o nome do arquivo; sem idioma, o que o nome disser.
        titulo: Option<String>,
        idioma: Option<String>,
        /// `None` a descobre. Vale `windows-1251`, `cp1251`, `latin1`, `utf-16le`…
        codificacao: Option<String>,
        selecionar: bool,
    },
    /// Lê de novo a legenda ligada, que tem de ter vindo de um arquivo de texto. `None` volta a
    /// descobrir.
    CodificacaoDaLegenda(Option<String>),
    /// Em segundos; positivo atrasa a legenda.
    AtrasoDaLegenda(f64),
    /// Soma ao atraso que está valendo.
    AtrasarLegenda(f64),
    EstiloDaLegenda(Box<EstiloDaLegenda>),
    /// Quanto do pé da imagem está coberto (pelos controles), de `0.0` a `1.0`: a legenda sobe até
    /// ficar acima disso.
    RecuoDaLegenda(f64),
    Encaixar(Encaixe),
}

/// Como o vídeo ocupa um quadro de outra proporção.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Encaixe {
    /// Inteiro, com faixas pretas.
    #[default]
    Caber,
    /// Enche o quadro, e o que sobra é cortado.
    Cobrir,
    /// Enche o quadro e perde a proporção.
    Esticar,
    /// No tamanho do arquivo, sem escalar.
    Original,
}

/// O que o motor conta. O que é ordem do app (volume, velocidade) não volta por aqui.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Evento {
    Abriu,
    Fechou,
    Falhou(Erro),
    Posicao(f64),
    Duracao(Option<f64>),
    /// Até onde já há dados, em segundos.
    Carregado(f64),
    PodeAvancar(bool),
    Pausada(bool),
    /// Parou à espera de dados.
    Esperando(bool),
    /// Está no fim. Volta a `false` se alguém recuar.
    Fim(bool),
    Faixas(Faixas),
    /// Algo que a mídia pedia não deu certo (uma legenda), e ela segue mesmo assim.
    Recusou(Erro),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoDeFaixa {
    Video,
    Audio,
    Legenda,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Faixa {
    /// Único dentro do tipo.
    pub id: i64,
    pub tipo: TipoDeFaixa,
    pub titulo: Option<String>,
    pub idioma: Option<String>,
    pub codec: Option<String>,
    pub selecionada: bool,
    pub padrao: bool,
    pub forcada: bool,
    /// Veio de outro arquivo.
    pub externa: bool,
    /// O arquivo de onde veio, numa legenda externa.
    pub arquivo: Option<PathBuf>,
    /// Numa legenda externa em texto: `UTF-8`, `windows-1252`…
    pub codificacao: Option<String>,
    /// É a capa de uma música, e não um vídeo.
    pub capa: bool,
    /// Só em vídeo.
    pub tamanho: Option<(u32, u32)>,
    pub quadros_por_segundo: Option<f64>,
}

impl Faixa {
    pub fn new(tipo: TipoDeFaixa, id: i64) -> Self {
        Self {
            id,
            tipo,
            titulo: None,
            idioma: None,
            codec: None,
            selecionada: false,
            padrao: false,
            forcada: false,
            externa: false,
            arquivo: None,
            codificacao: None,
            capa: false,
            tamanho: None,
            quadros_por_segundo: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Capitulo {
    pub inicio: f64,
    pub titulo: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Faixas {
    pub faixas: Vec<Faixa>,
    pub capitulos: Vec<Capitulo>,
}

impl Faixas {
    pub fn de(&self, tipo: TipoDeFaixa) -> impl Iterator<Item = &Faixa> {
        self.faixas.iter().filter(move |f| f.tipo == tipo)
    }

    pub fn selecionada(&self, tipo: TipoDeFaixa) -> Option<&Faixa> {
        self.de(tipo).find(|f| f.selecionada)
    }
}

/// O que nem todo motor, ou nem toda versão, sabe fazer: o player esconde o botão do que falta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Recursos {
    /// Atrasar a segunda legenda à parte da primeira.
    pub atraso_da_segunda_legenda: bool,
    pub gravar: bool,
}

/// Como o motor acorda a sessão. Podem ser chamados de qualquer thread, e não esperam.
#[derive(Clone)]
pub struct Sinais {
    /// Há eventos em [`Motor::eventos`].
    pub eventos: Arc<dyn Fn() + Send + Sync>,
    /// Talvez haja um quadro em [`Pintor::tem_novo`].
    pub quadro: Arc<dyn Fn() + Send + Sync>,
}

/// A metade que comanda. Vive numa thread só dela, e largar o motor fecha tudo.
pub trait Motor: Send {
    /// Só começa a abrir: o resultado vem em [`Evento::Abriu`] ou [`Evento::Falhou`].
    fn abrir(&mut self, midia: &Midia) -> Result<(), Erro>;
    fn comando(&mut self, comando: &Comando) -> Result<(), Erro>;
    fn eventos(&mut self, para: &mut Vec<Evento>);
    fn recursos(&self) -> Recursos;
    /// O decodificador, o vídeo e os quadros perdidos, numa linha, para quem mede.
    fn tecnicos(&self) -> String {
        String::new()
    }
}

/// A metade que desenha, em outra thread: a libmpv trava se as duas dividirem uma.
pub trait Pintor: Send {
    /// Há um quadro que ainda não foi pintado nem pulado?
    fn tem_novo(&mut self) -> bool;
    /// Quando mostrar o quadro novo. Vale antes de pintá-lo; `None` é já.
    fn hora(&mut self) -> Option<Instant> {
        None
    }
    /// Escreve o quadro atual em RGBX. `destino` tem `passo * altura` bytes.
    fn pintar(&mut self, tamanho: Tamanho, passo: usize, destino: &mut [u8]) -> Result<(), Erro>;
    /// Dá o quadro por visto, sem o custo de pintar.
    fn pular(&mut self);
}

/// As duas metades de um motor.
pub type Metades = (Box<dyn Motor>, Box<dyn Pintor>);

/// Cria um motor. Chamada na thread da sessão, na primeira mídia.
pub type Fabrica = Arc<dyn Fn(Sinais) -> Result<Metades, Erro> + Send + Sync>;
