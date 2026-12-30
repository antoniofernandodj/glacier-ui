#![doc = include_str!("../README.md")]

mod endereco;
mod erro;
pub mod falso;
mod midia;
mod motor;
pub mod mpv;
mod quadro;
mod sessao;
mod sessoes;

pub use erro::{Erro, TipoDeErro};
pub use midia::{Cancelador, Fonte, Midia, Origem};
pub use motor::{
    Capitulo, Comando, Encaixe, Evento, Fabrica, Faixa, Faixas, Metades, Motor, Pintor, Recursos,
    Sinais, TipoDeFaixa,
};
pub use quadro::{Quadro, Tamanho, Tela};
pub use sessao::{Aviso, Estado, Sessao, Status};
pub use sessoes::Sessoes;
