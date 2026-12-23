//! O que o `glacier tree` escreve: a árvore semântica de uma tela, em texto ou JSON.

use crate::a11y::NoSemantico;
use crate::medida::{Colapso, rotulo};
use iced::Size;
use serde_json::{Value, json};

pub(super) struct Tela {
    pub arquivo: String,
    pub tamanho: Size,
    pub locale: Option<String>,
    pub nos: Vec<No>,
    /// O que tem conteúdo e o layout deixou com largura ou altura zero.
    pub sem_area: Vec<Colapso>,
}

pub(super) struct No {
    papel: &'static str,
    nome: Option<String>,
    valor: Option<String>,
    marcado: Option<bool>,
    nivel: Option<u8>,
    desabilitado: bool,
    acao: Option<String>,
    sem_nome: bool,
    /// `button.icone`: a tag e as classes, para achar o nó no `.gv`.
    origem: Option<String>,
    filhos: Vec<No>,
}

impl No {
    pub fn de(s: &NoSemantico) -> Self {
        let d = &s.descricao;
        Self {
            papel: d.papel.unwrap_or("text"),
            nome: d.nome.clone().filter(|n| !n.is_empty()),
            valor: d.valor.clone(),
            marcado: d.marcado,
            nivel: d.nivel,
            desabilitado: s.desabilitado,
            acao: s.acao.clone(),
            sem_nome: s.sem_nome(),
            origem: s.no.map(rotulo),
            filhos: s.filhos.iter().map(No::de).collect(),
        }
    }

    fn json(&self) -> Value {
        let mut v = json!({ "papel": self.papel });
        let mut poe = |k: &str, x: Option<Value>| {
            if let Some(x) = x {
                v[k] = x;
            }
        };
        poe("nome", self.nome.clone().map(Value::from));
        poe("valor", self.valor.clone().map(Value::from));
        poe("marcado", self.marcado.map(Value::from));
        poe("nivel", self.nivel.map(Value::from));
        poe("desabilitado", self.desabilitado.then(|| true.into()));
        poe("acao", self.acao.clone().map(Value::from));
        poe("sem_nome", self.sem_nome.then(|| true.into()));
        poe("origem", self.origem.clone().map(Value::from));
        let filhos: Vec<Value> = self.filhos.iter().map(No::json).collect();
        poe("filhos", (!filhos.is_empty()).then(|| filhos.into()));
        v
    }

    fn escreve(&self, f: &mut std::fmt::Formatter<'_>, nivel: usize) -> std::fmt::Result {
        write!(f, "\n{:1$}{2}", "", nivel * 2, self.papel)?;
        if let Some(n) = self.nivel {
            write!(f, " {n}")?;
        }
        if let Some(n) = &self.nome {
            write!(f, " {}", curto(n))?;
        }
        if self.sem_nome {
            f.write_str(" (sem nome)")?;
        }
        if let Some(v) = &self.valor {
            write!(f, " valor={}", curto(v))?;
        }
        match self.marcado {
            Some(true) => f.write_str(" [x]")?,
            Some(false) => f.write_str(" [ ]")?,
            None => {}
        }
        if self.desabilitado {
            f.write_str(" desabilitado")?;
        }
        if let Some(a) = &self.acao {
            write!(f, " -> {a}")?;
        }
        if self.sem_nome
            && let Some(o) = &self.origem
        {
            write!(f, "  <{o}>")?;
        }
        self.filhos.iter().try_for_each(|n| n.escreve(f, nivel + 1))
    }
}

/// Uma linha só, e sem despejar um documento inteiro.
fn curto(s: &str) -> String {
    const TETO: usize = 100;
    match s.char_indices().nth(TETO) {
        Some((i, _)) => format!("{:?}", format!("{}…", &s[..i])),
        None => format!("{s:?}"),
    }
}

impl Tela {
    pub fn json(&self) -> Value {
        let nos: Vec<Value> = self.nos.iter().map(No::json).collect();
        let sem_area: Vec<Value> = self
            .sem_area
            .iter()
            .map(|c| json!({ "caminho": c.caminho, "largura": c.largura, "altura": c.altura }))
            .collect();
        json!({
            "arquivo": self.arquivo,
            "largura": self.tamanho.width,
            "altura": self.tamanho.height,
            "locale": self.locale,
            "nos": nos,
            "sem_area": sem_area,
        })
    }
}

impl std::fmt::Display for Tela {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (l, a) = (self.tamanho.width, self.tamanho.height);
        write!(f, "{} {l}x{a}", self.arquivo)?;
        if let Some(locale) = &self.locale {
            write!(f, " {locale}")?;
        }
        self.nos.iter().try_for_each(|n| n.escreve(f, 1))?;
        if !self.sem_area.is_empty() {
            f.write_str("\n\nsem área (tem conteúdo e não aparece):")?;
            for c in &self.sem_area {
                write!(f, "\n  {c}")?;
            }
        }
        Ok(())
    }
}
