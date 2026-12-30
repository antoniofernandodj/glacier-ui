use std::fmt;

/// O que deu errado, para o app decidir o que fazer. O texto é para a pessoa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TipoDeErro {
    /// A biblioteca do motor não está na máquina.
    SemBiblioteca,
    /// A biblioteca existe e não serve, ou não iniciou.
    Biblioteca,
    /// A regra de segurança não deixa abrir (ver [`Midia::rede`](crate::Midia::rede)).
    Recusado,
    /// O arquivo não existe, ou a leitura falhou.
    Leitura,
    /// Não é vídeo nem áudio, ou o formato não é conhecido.
    Formato,
    /// O motor não aceitou o comando.
    Comando,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Erro {
    pub tipo: TipoDeErro,
    pub mensagem: String,
}

impl Erro {
    pub fn new(tipo: TipoDeErro, mensagem: impl Into<String>) -> Self {
        Self {
            tipo,
            mensagem: mensagem.into(),
        }
    }
}

impl fmt::Display for Erro {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.mensagem)
    }
}

impl std::error::Error for Erro {}
