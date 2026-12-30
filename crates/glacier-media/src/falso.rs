//! Um motor sem vídeo nenhum, com o relógio na mão do teste.
//!
//! ```
//! use glacier_media::{Midia, Sessao, Status, falso::{Falso, Filme}};
//! use std::time::Duration;
//!
//! let filme = Falso::novo(Filme::de(120.0));
//! let sessao = Sessao::nova(filme.motor(), |_| {});
//! sessao.abrir(Midia::endereco("http://127.0.0.1/filme.mkv"));
//! sessao.esperar(Duration::from_secs(5), |e| e.status == Status::Tocando).unwrap();
//! filme.passar(120.0);
//! sessao.esperar(Duration::from_secs(5), |e| e.status == Status::Terminada).unwrap();
//! ```

use std::sync::{Arc, Mutex};

use crate::motor::{
    Comando, Evento, Fabrica, Faixa, Faixas, Motor, Pintor, Recursos, Sinais, TipoDeFaixa,
};
use crate::quadro::trancar;
use crate::{Erro, Midia, Origem, Tamanho, endereco};

/// O que o motor falso finge que há no arquivo.
#[derive(Debug, Clone, Default)]
pub struct Filme {
    pub duracao: f64,
    pub faixas: Faixas,
    pub recursos: Recursos,
    /// Em vez de abrir, falha com isto.
    pub erro: Option<Erro>,
}

impl Filme {
    /// Com um vídeo e um áudio.
    pub fn de(duracao: f64) -> Self {
        let mut video = Faixa::new(TipoDeFaixa::Video, 1);
        video.tamanho = Some((1920, 1080));
        video.quadros_por_segundo = Some(24.0);
        let mut faixas = vec![video, Faixa::new(TipoDeFaixa::Audio, 1)];
        faixas.iter_mut().for_each(|f| f.selecionada = true);
        Self {
            duracao,
            faixas: Faixas {
                faixas,
                capitulos: vec![],
            },
            ..Self::default()
        }
    }

    pub fn faixa(mut self, tipo: TipoDeFaixa, idioma: &str) -> Self {
        let id = self.faixas.de(tipo).count() as i64 + 1;
        let idioma = Some(idioma.to_string());
        self.faixas.faixas.push(Faixa {
            idioma,
            ..Faixa::new(tipo, id)
        });
        self
    }
}

struct Interno {
    filme: Filme,
    sinais: Option<Sinais>,
    eventos: Vec<Evento>,
    comandos: Vec<Comando>,
    aberta: Option<Midia>,
    faixas: Faixas,
    posicao: f64,
    pausada: bool,
    esperando: bool,
    repetir: bool,
    velocidade: f64,
    quadro_novo: bool,
}

impl Interno {
    fn contar(&mut self, eventos: impl IntoIterator<Item = Evento>) {
        self.eventos.extend(eventos);
        if let Some(s) = &self.sinais {
            (s.eventos)();
        }
    }

    fn ir_para(&mut self, posicao: f64) {
        self.posicao = posicao.clamp(0.0, self.filme.duracao);
        let fim = self.posicao >= self.filme.duracao;
        self.contar([
            Evento::Posicao(posicao.clamp(0.0, self.filme.duracao)),
            Evento::Fim(fim),
        ]);
        self.quadro_novo = true;
        if let Some(s) = &self.sinais {
            (s.quadro)();
        }
    }
}

/// O controle do teste. Clonar dá outro controle do mesmo filme.
#[derive(Clone)]
pub struct Falso(Arc<Mutex<Interno>>);

impl Falso {
    pub fn novo(filme: Filme) -> Self {
        Self(Arc::new(Mutex::new(Interno {
            faixas: filme.faixas.clone(),
            filme,
            sinais: None,
            eventos: vec![],
            comandos: vec![],
            aberta: None,
            posicao: 0.0,
            pausada: false,
            esperando: false,
            repetir: false,
            velocidade: 1.0,
            quadro_novo: false,
        })))
    }

    /// Serve a uma sessão só: duas dividiriam o relógio.
    pub fn motor(&self) -> Fabrica {
        let interno = self.0.clone();
        Arc::new(move |sinais| {
            trancar(&interno).sinais = Some(sinais);
            Ok((
                Box::new(MotorFalso(interno.clone())),
                Box::new(MotorFalso(interno.clone())),
            ))
        })
    }

    /// Passa `segundos` de relógio. Parado, pausado ou à espera de dados, a posição não anda.
    pub fn passar(&self, segundos: f64) {
        let mut i = trancar(&self.0);
        if i.aberta.is_none() || i.pausada || i.esperando || i.filme.duracao <= 0.0 {
            return;
        }
        let mut nova = i.posicao + segundos * i.velocidade;
        if i.repetir {
            nova %= i.filme.duracao;
        }
        i.ir_para(nova);
    }

    /// Finge que os dados acabaram, ou que voltaram.
    pub fn esperando(&self, esperando: bool) {
        let mut i = trancar(&self.0);
        i.esperando = esperando;
        i.contar([Evento::Esperando(esperando)]);
    }

    pub fn falhar(&self, erro: Erro) {
        let mut i = trancar(&self.0);
        i.aberta = None;
        i.contar([Evento::Falhou(erro)]);
    }

    /// O que a sessão mandou até agora, na ordem.
    pub fn comandos(&self) -> Vec<Comando> {
        trancar(&self.0).comandos.clone()
    }

    pub fn midia(&self) -> Option<Midia> {
        trancar(&self.0).aberta.clone()
    }
}

struct MotorFalso(Arc<Mutex<Interno>>);

impl Motor for MotorFalso {
    /// Confere o endereço como o motor de verdade, mas não exige que o arquivo exista.
    fn abrir(&mut self, midia: &Midia) -> Result<(), Erro> {
        if let Origem::Endereco(e) = &midia.origem
            && e.contains("://")
        {
            endereco::conferir(e, midia.rede)?;
        }
        let mut i = trancar(&self.0);
        if let Some(erro) = i.filme.erro.clone() {
            return Err(erro);
        }
        i.aberta = Some(midia.clone());
        (i.pausada, i.repetir, i.velocidade) = (midia.pausada, midia.repetir, midia.velocidade);
        i.faixas = i.filme.faixas.clone();
        i.esperando = false;
        let (duracao, faixas) = (i.filme.duracao, i.faixas.clone());
        i.contar([
            Evento::Faixas(faixas),
            Evento::Duracao(Some(duracao)),
            Evento::PodeAvancar(true),
            Evento::Carregado(duracao),
            Evento::Pausada(midia.pausada),
            Evento::Abriu,
        ]);
        i.ir_para(midia.inicio);
        Ok(())
    }

    fn comando(&mut self, comando: &Comando) -> Result<(), Erro> {
        let mut i = trancar(&self.0);
        i.comandos.push(comando.clone());
        match comando {
            Comando::Tocar | Comando::Pausar => {
                i.pausada = *comando == Comando::Pausar;
                let pausada = i.pausada;
                i.contar([Evento::Pausada(pausada)]);
            }
            Comando::Parar => {
                i.aberta = None;
                i.contar([Evento::Fechou]);
            }
            Comando::IrPara(p) => i.ir_para(*p),
            Comando::Avancar(n) => {
                let nova = i.posicao + n;
                i.ir_para(nova);
            }
            Comando::Velocidade(v) => i.velocidade = *v,
            Comando::Repetir(r) => i.repetir = *r,
            Comando::Selecionar(tipo, id) => {
                for f in i.faixas.faixas.iter_mut().filter(|f| f.tipo == *tipo) {
                    f.selecionada = Some(f.id) == *id;
                }
                let faixas = i.faixas.clone();
                i.contar([Evento::Faixas(faixas)]);
            }
            Comando::AdicionarLegenda {
                arquivo,
                titulo,
                idioma,
                codificacao,
                selecionar,
            } => {
                let tipo = TipoDeFaixa::Legenda;
                if *selecionar {
                    i.faixas
                        .faixas
                        .iter_mut()
                        .filter(|f| f.tipo == tipo)
                        .for_each(|f| f.selecionada = false);
                }
                let nova = Faixa {
                    titulo: titulo.clone(),
                    idioma: idioma.clone(),
                    selecionada: *selecionar,
                    externa: true,
                    arquivo: Some(arquivo.clone()),
                    codificacao: codificacao.clone(),
                    ..Faixa::new(tipo, i.faixas.de(tipo).count() as i64 + 1)
                };
                i.faixas.faixas.push(nova);
                let faixas = i.faixas.clone();
                i.contar([Evento::Faixas(faixas)]);
            }
            Comando::CodificacaoDaLegenda(c) => {
                for f in i.faixas.faixas.iter_mut() {
                    if f.tipo == TipoDeFaixa::Legenda && f.selecionada {
                        f.codificacao = c.clone();
                    }
                }
                let faixas = i.faixas.clone();
                i.contar([Evento::Faixas(faixas)]);
            }
            _ => {}
        }
        Ok(())
    }

    fn eventos(&mut self, para: &mut Vec<Evento>) {
        para.append(&mut trancar(&self.0).eventos);
    }

    fn recursos(&self) -> Recursos {
        trancar(&self.0).filme.recursos
    }
}

/// Um cinza que clareia do começo ao fim do filme.
impl Pintor for MotorFalso {
    fn tem_novo(&mut self) -> bool {
        std::mem::take(&mut trancar(&self.0).quadro_novo)
    }

    fn pintar(&mut self, _: Tamanho, _: usize, destino: &mut [u8]) -> Result<(), Erro> {
        let i = trancar(&self.0);
        destino.fill((i.posicao / i.filme.duracao.max(1.0) * 255.0) as u8);
        Ok(())
    }

    fn pular(&mut self) {}
}
