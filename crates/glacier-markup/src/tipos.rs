//! Os tipos que uma tela declara (`type Servico = { … }`, `nome: string` em `props` e
//! `state`) e a leitura deles.
//!
//! A mesma gramática serve ao `.gv` e ao subconjunto do Luau que ele importa
//! (`export type`), porque as duas escritas são a mesma: muda o comentário (`//` ou
//! `--`) e o que fazer com o que está fora do subconjunto (erro no `.gv`; `any`, com o
//! motivo anotado, no Luau).
//!
//! Nada daqui chega ao avaliador: em execução uma prop continua com o tipo raso de
//! [`TipoProp`]. Quem usa a forma inteira é o `glacier check`.

use std::collections::{HashMap, HashSet};

/// Um tipo declarado.
#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Texto,
    Numero,
    Bool,
    /// `any`: não conferir.
    Qualquer,
    Lista(Box<Tipo>),
    Objeto(Vec<(String, Tipo)>),
    /// `{ [string]: T }`.
    Mapa(Box<Tipo>),
    /// `T?`.
    Opcional(Box<Tipo>),
    /// `"a" | "b"`.
    Uniao(Vec<String>),
    /// Um tipo nomeado. Numa [`Tabela`] o nome leva o arquivo de origem
    /// (`models/x.luau#Servico`): dois arquivos podem usar o mesmo nome.
    Nome(String),
    Acao,
    Componente,
}

impl Tipo {
    /// O tipo de uma prop na escrita `prop(name = x, type = y)`. Um objeto sem campos
    /// declarados não diz nada sobre os campos dele.
    pub fn do_raso(t: TipoProp) -> Tipo {
        match t {
            TipoProp::Texto => Tipo::Texto,
            TipoProp::Numero => Tipo::Numero,
            TipoProp::Bool => Tipo::Bool,
            TipoProp::Lista => Tipo::Lista(Box::new(Tipo::Qualquer)),
            TipoProp::Objeto => Tipo::Mapa(Box::new(Tipo::Qualquer)),
            TipoProp::Acao => Tipo::Acao,
            TipoProp::Componente => Tipo::Componente,
        }
    }

    /// O tipo que o motor confere em execução. `None` = qualquer valor.
    pub fn raso(&self, tabela: &Tabela) -> Option<TipoProp> {
        Some(match tabela.resolve(self)? {
            Tipo::Texto | Tipo::Uniao(_) => TipoProp::Texto,
            Tipo::Numero => TipoProp::Numero,
            Tipo::Bool => TipoProp::Bool,
            Tipo::Lista(_) => TipoProp::Lista,
            Tipo::Objeto(_) | Tipo::Mapa(_) => TipoProp::Objeto,
            Tipo::Acao => TipoProp::Acao,
            Tipo::Componente => TipoProp::Componente,
            Tipo::Qualquer | Tipo::Opcional(_) | Tipo::Nome(_) => return None,
        })
    }

    /// Troca cada nome por `f(nome)`.
    pub fn renomeia(&mut self, f: &dyn Fn(&str) -> String) {
        match self {
            Tipo::Nome(n) => *n = f(n),
            Tipo::Lista(t) | Tipo::Mapa(t) | Tipo::Opcional(t) => t.renomeia(f),
            Tipo::Objeto(campos) => campos.iter_mut().for_each(|(_, t)| t.renomeia(f)),
            _ => {}
        }
    }

    /// Os nomes que este tipo cita.
    pub fn nomes(&self, out: &mut Vec<String>) {
        match self {
            Tipo::Nome(n) => out.push(n.clone()),
            Tipo::Lista(t) | Tipo::Mapa(t) | Tipo::Opcional(t) => t.nomes(out),
            Tipo::Objeto(campos) => campos.iter().for_each(|(_, t)| t.nomes(out)),
            _ => {}
        }
    }
}

/// Como o autor o escreveria no `.gv`, sem o arquivo de origem dos nomes.
impl std::fmt::Display for Tipo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tipo::Texto => f.write_str("string"),
            Tipo::Numero => f.write_str("number"),
            Tipo::Bool => f.write_str("bool"),
            Tipo::Qualquer => f.write_str("any"),
            Tipo::Lista(t) => write!(f, "{{{t}}}"),
            Tipo::Mapa(t) => write!(f, "{{ [string]: {t} }}"),
            Tipo::Objeto(campos) => {
                let c: Vec<String> = campos.iter().map(|(n, t)| format!("{n}: {t}")).collect();
                write!(f, "{{ {} }}", c.join(", "))
            }
            Tipo::Opcional(t) => match **t {
                Tipo::Uniao(_) => write!(f, "({t})?"),
                _ => write!(f, "{t}?"),
            },
            Tipo::Uniao(v) => {
                let v: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
                f.write_str(&v.join(" | "))
            }
            Tipo::Nome(n) => f.write_str(curto(n)),
            Tipo::Acao => f.write_str("action"),
            Tipo::Componente => f.write_str("component"),
        }
    }
}

/// `models/x.luau#Servico` → `Servico`.
pub fn curto(nome: &str) -> &str {
    nome.rsplit('#').next().unwrap_or(nome)
}

/// Os tipos nomeados, por nome qualificado.
#[derive(Debug, Clone, Default)]
pub struct Tabela(pub HashMap<String, Tipo>);

impl Tabela {
    /// O tipo por trás dos nomes e do `?`. `None` para um nome que não existe ou que só
    /// aponta para si mesmo.
    pub fn resolve<'a>(&'a self, t: &'a Tipo) -> Option<&'a Tipo> {
        let mut atual = t;
        for _ in 0..32 {
            atual = match atual {
                Tipo::Nome(n) => self.0.get(n)?,
                Tipo::Opcional(t) => t,
                outro => return Some(outro),
            };
        }
        None
    }

    /// O tipo pode faltar: `T?`, direto ou por trás de um nome.
    pub fn opcional(&self, t: &Tipo) -> bool {
        let mut atual = t;
        for _ in 0..32 {
            atual = match atual {
                Tipo::Opcional(_) => return true,
                Tipo::Nome(n) => match self.0.get(n) {
                    Some(t) => t,
                    None => return false,
                },
                _ => return false,
            };
        }
        false
    }

    /// Um valor de tipo `dado` serve onde se espera `esperado`? `Err` diz o motivo.
    ///
    /// Compara a forma, não o nome. Na dúvida, serve: `any`, um `T?` onde se pede `T`,
    /// e os escalares que o motor converte (um número numa prop de texto).
    pub fn cabe(&self, dado: &Tipo, esperado: &Tipo) -> Result<(), String> {
        self.cabe_em(dado, esperado, &mut HashSet::new())
    }

    pub fn cabe_em(
        &self,
        dado: &Tipo,
        esperado: &Tipo,
        vistos: &mut HashSet<(String, String)>,
    ) -> Result<(), String> {
        // Um tipo recursivo compara cada par de nomes uma vez.
        if let (Tipo::Nome(a), Tipo::Nome(b)) = (dado, esperado)
            && (a == b || !vistos.insert((a.clone(), b.clone())))
        {
            return Ok(());
        }
        let (Some(d), Some(e)) = (self.resolve(dado), self.resolve(esperado)) else {
            return Ok(());
        };
        let diferente = || Err(format!("é `{dado}`, e se espera `{esperado}`"));
        match (d, e) {
            (Tipo::Qualquer, _) | (_, Tipo::Qualquer) => Ok(()),
            (Tipo::Lista(a), Tipo::Lista(b)) => self
                .cabe_em(a, b, vistos)
                .map_err(|m| format!("o item da lista {m}")),
            (Tipo::Mapa(a), Tipo::Mapa(b)) => self.cabe_em(a, b, vistos),
            (Tipo::Mapa(_), Tipo::Objeto(_)) => Ok(()),
            (Tipo::Objeto(campos), Tipo::Mapa(b)) => {
                for (n, t) in campos {
                    self.cabe_em(t, b, vistos)
                        .map_err(|m| format!("o campo `{n}` {m}"))?;
                }
                Ok(())
            }
            (Tipo::Objeto(campos), Tipo::Objeto(pedidos)) => {
                for (n, pedido) in pedidos {
                    match campos.iter().find(|(m, _)| m == n) {
                        Some((_, t)) => self
                            .cabe_em(t, pedido, vistos)
                            .map_err(|m| format!("o campo `{n}` {m}"))?,
                        None if self.opcional(pedido) => {}
                        None => return Err(format!("não tem o campo `{n}`")),
                    }
                }
                Ok(())
            }
            (Tipo::Uniao(a), Tipo::Uniao(b)) => match a.iter().find(|x| !b.contains(x)) {
                Some(x) => Err(format!("pode ser \"{x}\", que `{esperado}` não tem")),
                None => Ok(()),
            },
            // A lista ou o objeto vira JSON num texto, e um texto num número, num bool ou
            // numa lista é o caso de um valor que chegou por escrito. O engano que se vê
            // sem dúvida é trocar um escalar por uma estrutura.
            (Tipo::Texto | Tipo::Uniao(_), Tipo::Lista(_) | Tipo::Objeto(_) | Tipo::Mapa(_))
            | (Tipo::Lista(_) | Tipo::Objeto(_) | Tipo::Mapa(_), Tipo::Texto | Tipo::Uniao(_)) => {
                diferente()
            }
            (Tipo::Numero | Tipo::Bool, Tipo::Texto)
            | (Tipo::Texto | Tipo::Uniao(_), Tipo::Texto | Tipo::Numero | Tipo::Bool)
            | (Tipo::Texto, Tipo::Uniao(_)) => Ok(()),
            (a, b) if a == b => Ok(()),
            _ => diferente(),
        }
    }

    /// O tipo em Luau. Um nome em `exportados` sai pelo nome; os outros saem por
    /// extenso, e o recursivo sem nome vira `any`.
    pub fn luau(&self, t: &Tipo, exportados: &HashSet<String>) -> String {
        self.luau_em(t, exportados, &mut Vec::new())
    }

    pub fn luau_em(&self, t: &Tipo, exp: &HashSet<String>, pilha: &mut Vec<String>) -> String {
        match t {
            Tipo::Texto | Tipo::Acao | Tipo::Componente => "string".into(),
            Tipo::Numero => "number".into(),
            Tipo::Bool => "boolean".into(),
            Tipo::Qualquer => "any".into(),
            Tipo::Lista(t) => format!("{{ {} }}", self.luau_em(t, exp, pilha)),
            Tipo::Mapa(t) => format!("{{ [string]: {} }}", self.luau_em(t, exp, pilha)),
            Tipo::Objeto(campos) => {
                let c: Vec<String> = campos
                    .iter()
                    .map(|(n, t)| format!("{n}: {}", self.luau_em(t, exp, pilha)))
                    .collect();
                format!("{{ {} }}", c.join(", "))
            }
            Tipo::Opcional(t) => {
                let dentro = self.luau_em(t, exp, pilha);
                if dentro.contains(" | ") && !dentro.starts_with('{') {
                    format!("({dentro})?")
                } else {
                    format!("{dentro}?")
                }
            }
            Tipo::Uniao(v) => v
                .iter()
                .map(|x| format!("{x:?}"))
                .collect::<Vec<_>>()
                .join(" | "),
            Tipo::Nome(n) if exp.contains(n) => curto(n).to_string(),
            Tipo::Nome(n) => match self.0.get(n) {
                Some(t) if !pilha.contains(n) => {
                    pilha.push(n.clone());
                    let s = self.luau_em(t, exp, pilha);
                    pilha.pop();
                    s
                }
                _ => "any".into(),
            },
        }
    }
}

/// Em que escrita o tipo está.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escrita {
    Gv,
    Luau,
}

/// Um erro de leitura: a posição (em caracteres) e a mensagem.
#[derive(Debug, Clone, PartialEq)]
pub struct Erro {
    pub pos: usize,
    pub msg: String,
}

/// O leitor de um tipo dentro de um texto maior.
pub struct Leitor<'a> {
    pub cs: &'a [char],
    pub pos: usize,
    pub escrita: Escrita,
    /// O que ficou de fora do subconjunto (só no Luau): cada um virou `any`.
    pub fora: Vec<String>,
}

pub type Lido<T> = Result<T, Erro>;

impl<'a> Leitor<'a> {
    pub fn new(cs: &'a [char], pos: usize, escrita: Escrita) -> Self {
        Self {
            cs,
            pos,
            escrita,
            fora: Vec::new(),
        }
    }

    pub fn peek(&self) -> Option<char> {
        self.cs.get(self.pos).copied()
    }

    pub fn comeca(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.cs.get(self.pos + i) == Some(&c))
    }

    pub fn ate(&mut self, fim: &str) {
        while self.pos < self.cs.len() && !self.comeca(fim) {
            self.pos += 1;
        }
    }

    pub fn espaco(&mut self) {
        loop {
            match (self.peek(), self.escrita) {
                (Some(c), _) if c.is_whitespace() => self.pos += 1,
                (Some('/'), Escrita::Gv) if self.comeca("//") => self.ate("\n"),
                (Some('/'), Escrita::Gv) if self.comeca("/*") => {
                    self.ate("*/");
                    self.pos = (self.pos + 2).min(self.cs.len());
                }
                (Some('-'), Escrita::Luau) if self.comeca("--[[") => {
                    self.ate("]]");
                    self.pos = (self.pos + 2).min(self.cs.len());
                }
                (Some('-'), Escrita::Luau) if self.comeca("--") => self.ate("\n"),
                _ => return,
            }
        }
    }

    pub fn erro<T>(&self, msg: impl Into<String>) -> Lido<T> {
        Err(Erro {
            pos: self.pos,
            msg: msg.into(),
        })
    }

    pub fn nome(&mut self) -> String {
        let ini = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        self.cs[ini..self.pos].iter().collect()
    }

    pub fn texto(&mut self) -> Lido<String> {
        let Some(q @ ('"' | '\'')) = self.peek() else {
            return self.erro("esperava um texto entre aspas");
        };
        self.pos += 1;
        let mut s = String::new();
        loop {
            match self.peek() {
                None | Some('\n') => return self.erro("texto nunca fechado"),
                Some(c) if c == q => {
                    self.pos += 1;
                    return Ok(s);
                }
                Some('\\') => {
                    self.pos += 1;
                    s.extend(self.peek());
                    self.pos += 1;
                }
                Some(c) => {
                    s.push(c);
                    self.pos += 1;
                }
            }
        }
    }

    /// Um tipo inteiro: `A | B`, com o `?` no fim de cada parte.
    pub fn tipo(&mut self) -> Lido<Tipo> {
        self.espaco();
        if self.peek() == Some('|') {
            self.pos += 1;
        }
        let ini = self.pos;
        let mut partes = vec![self.parte()?];
        loop {
            let m = self.pos;
            self.espaco();
            match self.peek() {
                Some('|') => {
                    self.pos += 1;
                    partes.push(self.parte()?);
                }
                Some('&') => return self.erro("interseção (`&`) não faz parte dos tipos da tela"),
                _ => {
                    self.pos = m;
                    break;
                }
            }
        }
        if partes.len() == 1 {
            return Ok(partes
                .remove(0)
                .unwrap_or(Tipo::Opcional(Box::new(Tipo::Qualquer))));
        }
        let mut falta = false;
        let mut textos = Vec::new();
        let mut outros = Vec::new();
        for p in partes {
            match p {
                None => falta = true,
                Some(Tipo::Uniao(v)) => textos.extend(v),
                Some(Tipo::Opcional(t)) => {
                    falta = true;
                    match *t {
                        Tipo::Uniao(v) => textos.extend(v),
                        t => outros.push(t),
                    }
                }
                Some(t) => outros.push(t),
            }
        }
        let t = match (textos.is_empty(), outros.len()) {
            (false, 0) => {
                let mut vistos = HashSet::new();
                textos.retain(|t| vistos.insert(t.clone()));
                Tipo::Uniao(textos)
            }
            (true, 1) => outros.remove(0),
            _ => {
                self.pos = ini;
                return self.erro("uma união é só de textos: `\"live\" | \"stopped\"`");
            }
        };
        Ok(if falta {
            Tipo::Opcional(Box::new(t))
        } else {
            t
        })
    }

    /// Uma parte de união. `None` = `nil`.
    pub fn parte(&mut self) -> Lido<Option<Tipo>> {
        self.espaco();
        let ini = self.pos;
        let mut t = match self.peek() {
            Some('{') => Some(self.chaves()?),
            Some('(') => {
                self.pos += 1;
                let t = self.tipo()?;
                self.espaco();
                if self.peek() != Some(')') {
                    self.pos = ini;
                    return self.erro("tipo de função não faz parte dos tipos da tela");
                }
                self.pos += 1;
                if self.seta() {
                    self.pos = ini;
                    return self.erro("tipo de função não faz parte dos tipos da tela");
                }
                Some(t)
            }
            Some('"' | '\'') => Some(Tipo::Uniao(vec![self.texto()?])),
            Some(c) if c.is_alphabetic() || c == '_' => {
                let mut nome = self.nome();
                if self.peek() == Some('.') {
                    self.pos += 1;
                    nome = format!("{nome}.{}", self.nome());
                }
                if matches!(self.peek(), Some('<' | '(')) {
                    self.pos = ini;
                    return self.erro(format!(
                        "`{nome}` com parâmetro não faz parte dos tipos da tela"
                    ));
                }
                match nome.as_str() {
                    "string" => Some(Tipo::Texto),
                    "number" => Some(Tipo::Numero),
                    "bool" | "boolean" => Some(Tipo::Bool),
                    "any" | "unknown" => Some(Tipo::Qualquer),
                    "nil" => None,
                    "action" if self.escrita == Escrita::Gv => Some(Tipo::Acao),
                    "component" if self.escrita == Escrita::Gv => Some(Tipo::Componente),
                    "list" | "object" if self.escrita == Escrita::Gv => {
                        self.pos = ini;
                        return self.erro(
                            "diga o que tem dentro: `{T}` é uma lista, `{ campo: T }` um objeto, `{any}` uma lista de qualquer coisa",
                        );
                    }
                    _ => Some(Tipo::Nome(nome)),
                }
            }
            _ => {
                return self.erro(
                    "esperava um tipo (`string`, `number`, `bool`, `{T}`, `{ campo: T }`, um nome)",
                );
            }
        };
        while self.peek() == Some('?') {
            self.pos += 1;
            if let Some(x) = t.take() {
                t = Some(match x {
                    Tipo::Opcional(_) => x,
                    x => Tipo::Opcional(Box::new(x)),
                });
            }
        }
        Ok(t)
    }

    pub fn seta(&mut self) -> bool {
        let m = self.pos;
        self.espaco();
        let sim = self.comeca("->");
        self.pos = m;
        sim
    }

    /// `{T}`, `{ campo: T }` ou `{ [string]: T }`.
    pub fn chaves(&mut self) -> Lido<Tipo> {
        let abre = self.pos;
        self.pos += 1;
        self.espaco();
        if self.peek() == Some('}') {
            self.pos += 1;
            return Ok(Tipo::Objeto(Vec::new()));
        }
        if self.peek() == Some('[') {
            self.pos += 1;
            self.espaco();
            let chave = self.nome();
            self.espaco();
            if chave != "string" || self.peek() != Some(']') {
                return self.erro("a chave de um mapa é `[string]`");
            }
            self.pos += 1;
            self.espaco();
            if self.peek() != Some(':') {
                return self.erro("esperava `:` depois de `[string]`");
            }
            self.pos += 1;
            let t = self.tipo()?;
            self.separador();
            return self.fecha(abre, Tipo::Mapa(Box::new(t)));
        }
        if !self.campo_a_vista() {
            let t = self.tipo()?;
            return self.fecha(abre, Tipo::Lista(Box::new(t)));
        }
        let mut campos: Vec<(String, Tipo)> = Vec::new();
        loop {
            self.espaco();
            match self.peek() {
                Some('}') => {
                    self.pos += 1;
                    return Ok(Tipo::Objeto(campos));
                }
                None => {
                    self.pos = abre;
                    return self.erro("este `{` do tipo nunca é fechado");
                }
                _ => {}
            }
            if !self.campo_a_vista() {
                return self.erro("esperava `campo: tipo`");
            }
            let ini = self.pos;
            let nome = self.nome();
            self.espaco();
            self.pos += 1; // `:`
            if campos.iter().any(|(n, _)| *n == nome) {
                self.pos = ini;
                return self.erro(format!("o campo `{nome}` aparece duas vezes"));
            }
            let antes = self.pos;
            let mut t = self.tipo();
            // Só no Luau: um campo fora do subconjunto não derruba os outros.
            if self.escrita == Escrita::Luau {
                if t.is_ok() {
                    let m = self.pos;
                    self.espaco();
                    if !matches!(self.peek(), Some(',' | ';' | '}')) {
                        t = self.erro("não faz parte dos tipos da tela");
                    } else {
                        self.pos = m;
                    }
                }
                if let Err(e) = &t {
                    self.fora.push(format!("campo `{nome}`: {}", e.msg));
                    self.pos = antes;
                    self.pula_campo();
                    t = Ok(Tipo::Qualquer);
                }
            }
            campos.push((nome, t?));
            self.separador();
        }
    }

    pub fn separador(&mut self) {
        self.espaco();
        if matches!(self.peek(), Some(',' | ';')) {
            self.pos += 1;
        }
    }

    pub fn fecha(&mut self, abre: usize, t: Tipo) -> Lido<Tipo> {
        self.espaco();
        if self.peek() != Some('}') {
            if self.peek().is_none() {
                self.pos = abre;
                return self.erro("este `{` do tipo nunca é fechado");
            }
            return self.erro("esperava `}` no fim do tipo");
        }
        self.pos += 1;
        Ok(t)
    }

    /// O cursor está num `nome :`.
    pub fn campo_a_vista(&mut self) -> bool {
        let m = self.pos;
        let tem = !self.nome().is_empty() && {
            self.espaco();
            self.peek() == Some(':')
        };
        self.pos = m;
        tem
    }

    /// Até a `,`, o `;` ou o `}` que termina o campo.
    pub fn pula_campo(&mut self) {
        let mut prof = 0i32;
        while let Some(c) = self.peek() {
            match c {
                '-' if self.comeca("--") => {
                    self.espaco();
                    continue;
                }
                '"' | '\'' if self.texto().is_ok() => continue,
                '(' | '{' | '[' | '<' => prof += 1,
                // O `>` de uma seta não fecha nada.
                '>' if self.pos > 0 && self.cs[self.pos - 1] == '-' => {}
                '}' if prof == 0 => return,
                ')' | '}' | ']' | '>' => prof -= 1,
                ',' | ';' if prof == 0 => return,
                _ => {}
            }
            self.pos += 1;
        }
    }
}

/// Um tipo escrito sozinho num texto (a anotação de um parâmetro, `:: { T }`).
pub fn ler_solto(texto: &str) -> Option<Tipo> {
    let cs: Vec<char> = texto.chars().collect();
    let mut l = Leitor::new(&cs, 0, Escrita::Luau);
    let t = l.tipo().ok()?;
    l.espaco();
    (l.pos == cs.len()).then_some(t)
}

/// Um `type` de um módulo Luau.
#[derive(Debug, Clone)]
pub struct DoLuau {
    pub nome: String,
    pub exportado: bool,
    pub tipo: Tipo,
    /// O que ficou de fora e virou `any`.
    pub fora: Vec<String>,
}

/// Os `type X = …` e `export type X = …` de um módulo Luau.
pub fn do_luau(fonte: &str) -> Vec<DoLuau> {
    // `limpo` tira comentário e texto e mantém as linhas: um `type X =` dentro deles
    // não é declaração.
    let limpo = limpo(fonte);
    let mut limpas = limpo.split('\n');
    let cs: Vec<char> = fonte.chars().collect();
    let mut out: Vec<DoLuau> = Vec::new();
    let mut i = 0;
    while i <= cs.len() {
        // `i` está no começo de uma linha.
        let fim = (i..cs.len()).find(|&j| cs[j] == '\n').unwrap_or(cs.len());
        let limpa: Vec<char> = limpas.next().unwrap_or("").chars().collect();
        if cabeca_de_tipo(&limpa).is_some()
            && let Some((exportado, nome, depois)) = cabeca_de_tipo(&cs[i..fim])
        {
            let mut l = Leitor::new(&cs, i + depois, Escrita::Luau);
            let (tipo, fora) = match l.tipo() {
                Ok(t) => (t, l.fora),
                Err(e) => (Tipo::Qualquer, vec![e.msg]),
            };
            out.push(DoLuau {
                nome,
                exportado,
                tipo,
                fora,
            });
        }
        i = fim + 1;
    }
    out
}

/// `[export] type Nome =` no começo de uma linha: se exporta, o nome e onde o tipo começa.
pub fn cabeca_de_tipo(linha: &[char]) -> Option<(bool, String, usize)> {
    let mut l = Leitor::new(linha, 0, Escrita::Luau);
    l.espaco();
    let mut palavra = l.nome();
    let exportado = palavra == "export";
    if exportado {
        l.espaco();
        palavra = l.nome();
    }
    if palavra != "type" {
        return None;
    }
    l.espaco();
    let nome = l.nome();
    l.espaco();
    // `type X<T> = …`: o leitor acusa o parâmetro no uso; aqui, não é um tipo da tela.
    if nome.is_empty() || l.peek() != Some('=') {
        return None;
    }
    Some((exportado, nome, l.pos + 1))
}

/// O tipo de uma prop (`type =` no `prop`). Um valor **literal** do tipo errado no
/// uso do componente é erro; um que vem do contexto avisa uma vez (é dado de
/// tempo de execução, e derrubar a tela por ele seria pior).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoProp {
    Texto,
    Numero,
    Bool,
    Lista,
    Objeto,
    Acao,
    Componente,
}

impl TipoProp {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim() {
            "string" | "text" | "texto" => Self::Texto,
            "number" | "numero" | "número" => Self::Numero,
            "bool" | "boolean" => Self::Bool,
            "list" | "lista" | "array" => Self::Lista,
            "object" | "objeto" => Self::Objeto,
            "action" | "acao" | "ação" => Self::Acao,
            "component" | "componente" => Self::Componente,
            _ => return None,
        })
    }

    pub fn nome(self) -> &'static str {
        match self {
            Self::Texto => "string",
            Self::Numero => "number",
            Self::Bool => "bool",
            Self::Lista => "list",
            Self::Objeto => "object",
            Self::Acao => "action",
            Self::Componente => "component",
        }
    }

    /// O valor (já interpolado) é deste tipo? Vazio vale para todos — é o "não
    /// passou nada" de uma prop opcional.
    pub fn aceita(self, v: &str) -> bool {
        let t = v.trim();
        if t.is_empty() {
            return true;
        }
        match self {
            Self::Texto | Self::Acao | Self::Componente => true,
            Self::Numero => t.parse::<f64>().is_ok_and(f64::is_finite),
            Self::Bool => matches!(t, "true" | "false" | "1" | "0"),
            Self::Lista => matches!(
                serde_json::from_str::<serde_json::Value>(t),
                Ok(serde_json::Value::Array(_))
            ),
            Self::Objeto => matches!(
                serde_json::from_str::<serde_json::Value>(t),
                Ok(serde_json::Value::Object(_))
            ),
        }
    }
}

/// Tira comentários e strings de um `.luau`, **mantendo as quebras de linha**: é
/// assim que a linha de uma função bate com a linha do arquivo.
pub fn limpo(src: &str) -> String {
    let cs: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '-'
            && cs.get(i + 1) == Some(&'-')
            && cs.get(i + 2) == Some(&'[')
            && cs.get(i + 3) == Some(&'[')
        {
            let mut j = i + 4;
            while j + 1 < cs.len() && !(cs[j] == ']' && cs[j + 1] == ']') {
                if cs[j] == '\n' {
                    out.push('\n');
                }
                j += 1;
            }
            i = (j + 2).min(cs.len());
            continue;
        }
        if cs[i] == '-' && cs.get(i + 1) == Some(&'-') {
            while i < cs.len() && cs[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if cs[i] == '[' && cs.get(i + 1) == Some(&'[') {
            let mut j = i + 2;
            while j + 1 < cs.len() && !(cs[j] == ']' && cs[j + 1] == ']') {
                if cs[j] == '\n' {
                    out.push('\n');
                }
                j += 1;
            }
            i = (j + 2).min(cs.len());
            out.push_str("\"\"");
            continue;
        }
        if cs[i] == '"' || cs[i] == '\'' {
            let q = cs[i];
            // A string vira uma vazia, não um espaço: `local p = "x"` seguido de
            // `function f()` não pode ser lido como `p = function`.
            out.push_str("\"\"");
            let mut j = i + 1;
            while j < cs.len() && cs[j] != q {
                if cs[j] == '\\' {
                    j += 1;
                }
                if cs[j] == '\n' {
                    out.push('\n');
                }
                j += 1;
            }
            i = (j + 1).min(cs.len());
            continue;
        }
        out.push(cs[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    fn le(s: &str) -> Result<String, String> {
        let cs: Vec<char> = s.chars().collect();
        let mut l = Leitor::new(&cs, 0, Escrita::Gv);
        l.tipo().map(|t| t.to_string()).map_err(|e| e.msg)
    }

    #[test]
    fn le_cada_forma_da_tabela() {
        for (escrito, lido) in [
            ("string", "string"),
            ("boolean", "bool"),
            ("{Servico}", "{Servico}"),
            (
                "{ id: number, nome: string }",
                "{ id: number, nome: string }",
            ),
            (
                "{\n  id: number // o id\n  nome: string\n}",
                "{ id: number, nome: string }",
            ),
            ("{ [string]: number }", "{ [string]: number }"),
            ("Servico?", "Servico?"),
            ("\"a\" | \"b\"", "\"a\" | \"b\""),
            ("\n  | \"a\"\n  | \"b\"", "\"a\" | \"b\""),
            ("(\"a\" | \"b\")?", "(\"a\" | \"b\")?"),
            ("{ { x: number? } }", "{{ x: number? }}"),
        ] {
            assert_eq!(le(escrito).as_deref(), Ok(lido), "{escrito}");
        }
    }

    #[test]
    fn recusa_o_que_nao_e_do_subconjunto() {
        for (escrito, trecho) in [
            ("string | number", "só de textos"),
            ("(string) -> ()", "função"),
            ("{ a: number, a: string }", "duas vezes"),
            ("{ [number]: string }", "`[string]`"),
            ("list", "diga o que tem dentro"),
            ("{ a: number", "nunca é fechado"),
        ] {
            let e = le(escrito).expect_err(escrito);
            assert!(e.contains(trecho), "{escrito}: {e}");
        }
    }

    #[test]
    fn luau_fora_do_subconjunto_vira_any_so_no_campo() {
        let t = do_luau(
            "--!strict\n-- type Falso = { x: number }\nexport type Servico = {\n  id: number, -- o id\n  quando: ((string, number) -> { ok: boolean })?,\n  nome: string;\n}\ntype Interno = 'a' | 'b' | nil\nlocal type_ = 1\n",
        );
        assert_eq!(t.len(), 2, "{t:?}");
        assert!(t[0].exportado && !t[1].exportado);
        assert_eq!(
            t[0].tipo.to_string(),
            "{ id: number, quando: any, nome: string }"
        );
        assert_eq!(t[0].fora.len(), 1, "{:?}", t[0].fora);
        assert_eq!(t[1].tipo.to_string(), "(\"a\" | \"b\")?");
    }

    fn tab() -> Tabela {
        let mut t = Tabela::default();
        for (n, s) in [
            ("No", "{ nome: string, filhos: {No} }"),
            ("Arvore", "{ nome: string, filhos: {Arvore} }"),
            ("Curto", "{ nome: string }"),
        ] {
            let cs: Vec<char> = s.chars().collect();
            let tipo = Leitor::new(&cs, 0, Escrita::Gv).tipo().unwrap();
            t.0.insert(n.into(), tipo);
        }
        t
    }

    #[test]
    fn a_comparacao_e_pela_forma() {
        let t = tab();
        let n = |s: &str| Tipo::Nome(s.into());
        assert_eq!(t.cabe(&n("No"), &n("Arvore")), Ok(()));
        assert_eq!(t.cabe(&n("No"), &n("Curto")), Ok(()));
        let e = t.cabe(&n("Curto"), &n("No")).unwrap_err();
        assert!(e.contains("filhos"), "{e}");
        // Escalar no lugar de estrutura; o resto o motor converte.
        assert!(t.cabe(&Tipo::Texto, &n("No")).is_err());
        assert!(t.cabe(&Tipo::Numero, &Tipo::Bool).is_err());
        assert!(t.cabe(&Tipo::Numero, &Tipo::Texto).is_ok());
        assert!(t.cabe(&Tipo::Qualquer, &n("No")).is_ok());
        assert!(t.cabe(&Tipo::Opcional(Box::new(n("No"))), &n("No")).is_ok());
    }

    #[test]
    fn o_recursivo_sem_nome_exportado_vira_any_no_luau() {
        let t = tab();
        let no = Tipo::Nome("No".into());
        assert_eq!(
            t.luau(&no, &HashSet::new()),
            "{ nome: string, filhos: { any } }"
        );
        assert_eq!(t.luau(&no, &["No".to_string()].into()), "No");
    }
}
