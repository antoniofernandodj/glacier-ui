//! A linguagem de expressão do `.gv` (Fase 1 do `docs/PLANO_LINGUAGEM_GV_GSS.md`).
//!
//! Vale em três lugares: na condição de um bloco (`if @a && !@b { … }`), no valor de
//! um atributo (`disabled = @busy || !@valido`) e dentro de `{ … }` em qualquer
//! string (`text("{@cpu > 80 ? '⚠ ' : ''}@cpu")`). Os três chegam aqui pelo mesmo
//! caminho: o `.gv` emite a expressão entre chaves, e o `process_tpl` do `eval.rs`
//! a reconhece.
//!
//! ```text
//! expr    := ternary
//! ternary := default ( '?' expr ( ':' expr )? )?
//! default := or ( '|' texto-livre )?           (só na forma `{chave|padrão}`)
//! or      := and ( '||' and )*
//! and     := not ( '&&' not )*
//! not     := '!' not | cmp
//! cmp     := primary ( op primary )?
//!          | primary 'in' primary
//!          | primary 'is' 'not'? 'empty'
//! op      := '==' | '!=' | '<' | '<=' | '>' | '>='
//! primary := '@'? caminho | string | número | true | false | null
//!          | '[' expr ( ',' expr )* ']' | chamada | '(' expr ')'
//! chamada := nome '(' ( expr | nome '=' expr ) ( ',' … )* ')'
//! ```
//!
//! # Tipos
//!
//! O contexto guarda strings (o `ctx` tipado põe o tipo **ao lado**, e grava as
//! canônicas: `"true"`/`"false"`, número sem `.0`, JSON compacto). Uma leitura
//! devolve a string, e o tipo é **inferido** na hora da operação, do jeito mais
//! conservador possível:
//!
//! - `==`/`!=`: strings iguais são iguais; senão, se os dois lados são número,
//!   compara número (`"1.0" == 1`); senão, diferentes. Nunca há coerção de texto
//!   em booleano por igualdade.
//! - `<`, `<=`, `>`, `>=`: só número. Com um lado que não é número o resultado é
//!   falso (e o motor avisa uma vez por expressão).
//! - Verdade: **vem do tipo**. Falso é o bool `false`, o número `0`, `null` ou a
//!   chave ausente, a lista ou o objeto vazio, e o texto `""`. Todo outro texto é
//!   verdadeiro — `"0"`, `"false"`, `"não"`, `"[]"` também, porque são texto.
//! - `is empty`: ausente, `null`, lista ou objeto vazio, e o texto `""`.
//! - `in`: a lista pode ser literal (`["a", "b"]`), um array JSON do contexto ou um
//!   texto separado por vírgula, ponto e vírgula ou espaço.
//!
//! # Desempenho
//!
//! O parse acontece uma vez por texto de expressão (cache por thread em
//! [`parse_cached`]); a avaliação percorre a árvore lendo o contexto por uma
//! closure — que, no motor, é o `EvalCtx::get`, e por isso **registra cada
//! dependência**. Um ramo não avaliado (curto-circuito) não registra as chaves
//! dele, o que é correto: se o lado que decidiu mudar, a reavaliação acontece
//! por ele.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Uma expressão já lida.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal: string, número, `true`/`false`/`null`.
    Lit(Valor),
    /// Leitura de uma chave do contexto (`@x`, `x`, `@item.campo`).
    Ref(String),
    /// Lista literal `[a, b]`.
    Lista(Vec<Expr>),
    Nao(Box<Expr>),
    E(Box<Expr>, Box<Expr>),
    Ou(Box<Expr>, Box<Expr>),
    Cmp(Op, Box<Expr>, Box<Expr>),
    /// `item in lista`.
    Em(Box<Expr>, Box<Expr>),
    /// `x is empty` (`false`) / `x is not empty` (`true`).
    Vazio(Box<Expr>, bool),
    /// `c ? a : b` (sem `: b`, o falso dá `""`).
    Se(Box<Expr>, Box<Expr>, Option<Box<Expr>>),
    /// `a ?? b`: `b` só quando `a` está **ausente** (a chave não existe). É a
    /// forma nova do `{chave|padrão}` (Frente 10 de `TODO.md`).
    Senao(Box<Expr>, Box<Expr>),
    /// `{chave|padrão}`: a chave, ou o texto quando ela está ausente.
    Padrao(String, String),
    /// `nome(args, nomeado = expr)`.
    Chamada(String, Vec<Expr>, Vec<(String, Expr)>),
    /// Texto entre aspas com `@chave` dentro (`"@tab.id"`, `"v@versao"`): os
    /// pedaços literais e as chaves lidas, concatenados. Um texto entre aspas
    /// interpola em todo lugar do `.gv`, e dentro de uma expressão também —
    /// `if @atual == "@alvo"` compara com o VALOR de `alvo` (era assim antes da
    /// 0.169, quando o `if` de bloco virava `equals = "@alvo"`). `@@` é o `@`.
    Interp(Vec<Parte>),
}

/// Um pedaço de [`Expr::Interp`].
#[derive(Debug, Clone, PartialEq)]
pub enum Parte {
    Texto(String),
    Chave(String),
}

/// Quebra o conteúdo de um texto entre aspas em pedaços, se ele tiver alguma
/// `@chave`; `None` quando é só texto (o `@@` já vira `@`).
pub fn interpola(s: &str) -> Result<Expr, String> {
    let cs: Vec<char> = s.chars().collect();
    let mut partes = Vec::new();
    let mut txt = String::new();
    let mut tem_chave = false;
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '@' {
            if cs.get(i + 1) == Some(&'@') {
                txt.push('@');
                i += 2;
                continue;
            }
            // O mesmo nome de chave de `@x` fora das aspas (ver `caminho`).
            let mut k = String::new();
            let mut j = i + 1;
            while j < cs.len() {
                let c = cs[j];
                let continua = cs
                    .get(j + 1)
                    .is_some_and(|n| n.is_alphanumeric() || *n == '_');
                let ok = c.is_alphanumeric()
                    || c == '_'
                    || ((c == '.' || c == '-') && continua && !k.is_empty());
                if !ok {
                    break;
                }
                k.push(c);
                j += 1;
            }
            if !k.is_empty() && !k.starts_with(|c: char| c.is_ascii_digit()) {
                if !txt.is_empty() {
                    partes.push(Parte::Texto(std::mem::take(&mut txt)));
                }
                partes.push(Parte::Chave(k));
                tem_chave = true;
                i = j;
                continue;
            }
        }
        txt.push(cs[i]);
        i += 1;
    }
    if !tem_chave {
        return Err(txt);
    }
    if !txt.is_empty() {
        partes.push(Parte::Texto(txt));
    }
    Ok(Expr::Interp(partes))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
}

/// O valor de uma expressão.
#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    /// Chave ausente / `null`.
    Nulo,
    Bool(bool),
    Num(f64),
    /// Texto — inclusive o que veio do contexto, cujo tipo é inferido na hora.
    Texto(String),
    Lista(Vec<Valor>),
    /// Um objeto com tipo (uma tabela gravada no `ctx`), pelo JSON compacto dele.
    /// Existe para a verdade e o `is empty`: `{}` é falso/vazio, o resto não.
    Objeto(String),
}

impl Valor {
    /// A string que o valor vira quando sai da expressão (atributo, texto).
    pub fn texto(&self) -> Cow<'_, str> {
        match self {
            Valor::Nulo => Cow::Borrowed(""),
            Valor::Bool(true) => Cow::Borrowed("true"),
            Valor::Bool(false) => Cow::Borrowed("false"),
            Valor::Num(n) => Cow::Owned(formata_num(*n)),
            Valor::Texto(s) | Valor::Objeto(s) => Cow::Borrowed(s),
            Valor::Lista(itens) => {
                let json: Vec<serde_json::Value> = itens.iter().map(Valor::json).collect();
                Cow::Owned(serde_json::Value::Array(json).to_string())
            }
        }
    }

    pub fn json(&self) -> serde_json::Value {
        match self {
            Valor::Nulo => serde_json::Value::Null,
            Valor::Bool(b) => serde_json::Value::Bool(*b),
            // Inteiro sai sem `.0` (`3`, não `3.0`) — a mesma forma canônica do `ctx`.
            Valor::Num(n) if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 => {
                serde_json::Value::from(*n as i64)
            }
            Valor::Num(n) => serde_json::Number::from_f64(*n)
                .map(serde_json::Value::Number)
                .unwrap_or(serde_json::Value::Null),
            Valor::Texto(s) => serde_json::Value::String(s.clone()),
            Valor::Objeto(s) => {
                serde_json::from_str(s).unwrap_or_else(|_| serde_json::Value::String(s.clone()))
            }
            Valor::Lista(v) => serde_json::Value::Array(v.iter().map(Valor::json).collect()),
        }
    }

    /// O número deste valor, se ele é (ou é um texto que é) um número finito.
    pub fn num(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            Valor::Texto(s) => {
                let t = s.trim();
                if t.is_empty() {
                    return None;
                }
                t.parse::<f64>().ok().filter(|n| n.is_finite())
            }
            _ => None,
        }
    }

    /// A regra de verdade (ver o doc do módulo).
    pub fn verdadeiro(&self) -> bool {
        match self {
            Valor::Nulo => false,
            Valor::Bool(b) => *b,
            Valor::Num(n) => *n != 0.0,
            Valor::Lista(v) => !v.is_empty(),
            Valor::Texto(s) => texto_verdadeiro(s),
            Valor::Objeto(s) => !objeto_vazio(s),
        }
    }

    /// `is empty`.
    pub fn vazio(&self) -> bool {
        match self {
            Valor::Nulo => true,
            Valor::Lista(v) => v.is_empty(),
            Valor::Texto(s) => s.is_empty(),
            Valor::Objeto(s) => objeto_vazio(s),
            Valor::Bool(_) | Valor::Num(_) => false,
        }
    }

    /// Os itens deste valor, para o lado direito de um `in`.
    pub fn itens(&self) -> Vec<Valor> {
        match self {
            Valor::Lista(v) => v.clone(),
            Valor::Texto(s) => {
                let t = s.trim();
                if t.starts_with('[')
                    && let Ok(serde_json::Value::Array(a)) = serde_json::from_str(t)
                {
                    return a.into_iter().map(de_json).collect();
                }
                t.split([',', ';', ' ', '\t', '\n'])
                    .map(str::trim)
                    .filter(|p| !p.is_empty())
                    .map(|p| Valor::Texto(p.to_string()))
                    .collect()
            }
            Valor::Nulo => Vec::new(),
            outro => vec![outro.clone()],
        }
    }
}

/// A verdade de um **texto**: só o vazio é falso (ver o doc do módulo). Um valor
/// com tipo não passa por aqui — quem o testa é [`Valor::verdadeiro`].
pub fn texto_verdadeiro(s: &str) -> bool {
    !s.is_empty()
}

pub fn de_json(v: serde_json::Value) -> Valor {
    match v {
        serde_json::Value::Null => Valor::Nulo,
        serde_json::Value::Bool(b) => Valor::Bool(b),
        serde_json::Value::Number(n) => Valor::Num(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => Valor::Texto(s),
        serde_json::Value::Array(a) => Valor::Lista(a.into_iter().map(de_json).collect()),
        outro @ serde_json::Value::Object(_) => Valor::Objeto(outro.to_string()),
    }
}

pub fn objeto_vazio(json: &str) -> bool {
    json.chars().filter(|c| !c.is_whitespace()).eq("{}".chars())
}

/// Inteiro sem `.0` quando cabe; senão o `f64` mais curto — a mesma forma
/// canônica do `ctx` tipado.
pub fn formata_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

/// As funções que a linguagem conhece — o resto de `nome(` não é chamada.
pub const FUNCOES: &[&str] = &[
    "t",
    "num",
    "date",
    "len",
    "lower",
    "upper",
    "trim",
    "json",
    "duration",
    "percent",
    "value_of",
    "media.between",
    "media.is",
    "container.between",
    "container.is",
];

// ───────────────────────────── parse ─────────────────────────────

/// Erro de sintaxe: posição (em caracteres, a partir de 0) e mensagem.
#[derive(Debug, Clone, PartialEq)]
pub struct ErroExpr {
    pub pos: usize,
    pub msg: String,
}

impl std::fmt::Display for ErroExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (coluna {})", self.msg, self.pos + 1)
    }
}

/// As chaves do contexto que a expressão lê, todas — dos dois lados de um `and`,
/// `or` ou `? :`, sem curto-circuito. O nome de um argumento nomeado
/// (`t("k", n = x)`: o `n`) não é leitura; o valor dele (`x`) é.
pub fn chaves_lidas(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Lit(_) => {}
        Expr::Ref(k) => out.push(k.clone()),
        Expr::Padrao(k, _) => out.push(k.clone()),
        Expr::Lista(xs) => xs.iter().for_each(|x| chaves_lidas(x, out)),
        Expr::Nao(a) | Expr::Vazio(a, _) => chaves_lidas(a, out),
        Expr::E(a, b)
        | Expr::Ou(a, b)
        | Expr::Cmp(_, a, b)
        | Expr::Em(a, b)
        | Expr::Senao(a, b) => {
            chaves_lidas(a, out);
            chaves_lidas(b, out);
        }
        Expr::Se(c, a, b) => {
            chaves_lidas(c, out);
            chaves_lidas(a, out);
            if let Some(b) = b {
                chaves_lidas(b, out);
            }
        }
        Expr::Chamada(_, args, nomeados) => {
            args.iter().for_each(|x| chaves_lidas(x, out));
            nomeados.iter().for_each(|(_, x)| chaves_lidas(x, out));
        }
        Expr::Interp(partes) => {
            for p in partes {
                if let Parte::Chave(k) = p {
                    out.push(k.clone());
                }
            }
        }
    }
}

/// Lê o conteúdo de um buraco. O `{}` é o objeto vazio, como em `spec: {…} = {}`.
pub fn parse_do_buraco(src: &str) -> Result<Expr, ErroExpr> {
    if src.is_empty() {
        return Ok(Expr::Lit(Valor::Objeto("{}".into())));
    }
    parse(src)
}

/// Lê uma expressão inteira (sobrar texto é erro).
pub fn parse(src: &str) -> Result<Expr, ErroExpr> {
    let mut p = Leitor::novo(src);
    p.espaco();
    if p.fim() {
        return Err(p.erro("expressão vazia"));
    }
    // `{chave|padrão}`: a forma antiga, com o padrão em texto livre. Só quando o
    // `|` não é `||` e o lado esquerdo é um nome simples.
    if let Some((k, d)) = src.split_once('|')
        && !src.contains("||")
        && eh_caminho(k.trim())
    {
        return Ok(Expr::Padrao(k.trim().to_string(), d.trim().to_string()));
    }
    let e = p.ternario()?;
    p.espaco();
    if !p.fim() {
        return Err(p.erro(format!("não esperava `{}` aqui", p.resto_curto())));
    }
    Ok(e)
}

/// `true` se `s` é só um nome de chave (`x`, `item.campo`, `__dialog.message`) —
/// o caminho rápido do `process_tpl`, que nem passa pelo parser.
pub fn eh_caminho(s: &str) -> bool {
    let s = s.strip_prefix('@').unwrap_or(s);
    !s.is_empty()
        && s.chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && !matches!(s, "true" | "false" | "null")
}

/// O cache de parse por texto de expressão.
pub type CacheDeExpr = RefCell<HashMap<Box<str>, Result<Rc<Expr>, ErroExpr>>>;

thread_local! {
    static CACHE: CacheDeExpr =
        RefCell::new(HashMap::new());
}

/// [`parse`] com cache por thread: o mesmo texto de expressão é lido uma vez.
pub fn parse_cached(src: &str) -> Result<Rc<Expr>, ErroExpr> {
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(src) {
            return r.clone();
        }
        let r = parse_do_buraco(src).map(Rc::new);
        c.borrow_mut().insert(src.into(), r.clone());
        r
    })
}

pub struct Leitor<'s> {
    pub cs: Vec<char>,
    pub i: usize,
    pub _src: &'s str,
}

impl<'s> Leitor<'s> {
    pub fn novo(src: &'s str) -> Self {
        Self {
            cs: src.chars().collect(),
            i: 0,
            _src: src,
        }
    }

    pub fn fim(&self) -> bool {
        self.i >= self.cs.len()
    }

    pub fn peek(&self) -> Option<char> {
        self.cs.get(self.i).copied()
    }

    pub fn peek_at(&self, n: usize) -> Option<char> {
        self.cs.get(self.i + n).copied()
    }

    pub fn espaco(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.i += 1;
        }
    }

    pub fn erro(&self, msg: impl Into<String>) -> ErroExpr {
        ErroExpr {
            pos: self.i,
            msg: msg.into(),
        }
    }

    pub fn resto_curto(&self) -> String {
        self.cs[self.i..].iter().take(12).collect()
    }

    pub fn come(&mut self, s: &str) -> bool {
        let n = s.chars().count();
        if self.cs[self.i..].iter().take(n).copied().eq(s.chars()) {
            self.i += n;
            true
        } else {
            false
        }
    }

    /// Uma palavra-chave inteira (não o prefixo de um nome: `inside` não é `in`).
    pub fn palavra(&mut self, w: &str) -> bool {
        let n = w.chars().count();
        let casa = self.cs[self.i..].iter().take(n).copied().eq(w.chars())
            && !self
                .peek_at(n)
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if casa {
            self.i += n;
        }
        casa
    }

    pub fn ternario(&mut self) -> Result<Expr, ErroExpr> {
        let c = self.senao()?;
        self.espaco();
        if !self.come("?") || self.peek() == Some('?') {
            return Ok(c);
        }
        self.espaco();
        let a = self.ternario()?;
        self.espaco();
        let b = if self.peek() == Some(':') && self.peek_at(1) != Some('=') {
            self.i += 1;
            self.espaco();
            Some(Box::new(self.ternario()?))
        } else {
            None
        };
        Ok(Expr::Se(Box::new(c), Box::new(a), b))
    }

    /// `a ?? b` — o padrão sem o `|` de texto livre (Frente 10). Mais fraco que
    /// `||`, para `@a || @b ?? "x"` ser `(a || b) ?? "x"`.
    pub fn senao(&mut self) -> Result<Expr, ErroExpr> {
        let a = self.ou()?;
        self.espaco();
        if !self.come("??") {
            return Ok(a);
        }
        self.espaco();
        Ok(Expr::Senao(Box::new(a), Box::new(self.senao()?)))
    }

    pub fn ou(&mut self) -> Result<Expr, ErroExpr> {
        let mut e = self.e()?;
        loop {
            self.espaco();
            if self.come("||") {
                self.espaco();
                e = Expr::Ou(Box::new(e), Box::new(self.e()?));
            } else {
                return Ok(e);
            }
        }
    }

    pub fn e(&mut self) -> Result<Expr, ErroExpr> {
        let mut e = self.nao()?;
        loop {
            self.espaco();
            if self.come("&&") {
                self.espaco();
                e = Expr::E(Box::new(e), Box::new(self.nao()?));
            } else {
                return Ok(e);
            }
        }
    }

    pub fn nao(&mut self) -> Result<Expr, ErroExpr> {
        self.espaco();
        if self.peek() == Some('!') && self.peek_at(1) != Some('=') {
            self.i += 1;
            return Ok(Expr::Nao(Box::new(self.nao()?)));
        }
        self.cmp()
    }

    pub fn cmp(&mut self) -> Result<Expr, ErroExpr> {
        let a = self.primario()?;
        self.espaco();
        if self.palavra("in") {
            self.espaco();
            let b = self.primario()?;
            return Ok(Expr::Em(Box::new(a), Box::new(b)));
        }
        if self.palavra("is") {
            self.espaco();
            let negado = self.palavra("not");
            self.espaco();
            if !self.palavra("empty") {
                return Err(self.erro("depois de `is` só existe `empty` (ou `not empty`)"));
            }
            return Ok(Expr::Vazio(Box::new(a), negado));
        }
        let op = if self.come("==") {
            Op::Igual
        } else if self.come("!=") {
            Op::Diferente
        } else if self.come("<=") {
            Op::MenorIgual
        } else if self.come(">=") {
            Op::MaiorIgual
        } else if self.come("<") {
            Op::Menor
        } else if self.come(">") {
            Op::Maior
        } else {
            return Ok(a);
        };
        self.espaco();
        let b = self.primario()?;
        Ok(Expr::Cmp(op, Box::new(a), Box::new(b)))
    }

    pub fn primario(&mut self) -> Result<Expr, ErroExpr> {
        self.espaco();
        match self.peek() {
            None => Err(self.erro("a expressão acabou no meio")),
            Some('(') => {
                self.i += 1;
                let e = self.ternario()?;
                self.espaco();
                if !self.come(")") {
                    return Err(self.erro("faltou o `)`"));
                }
                Ok(e)
            }
            Some('[') => {
                self.i += 1;
                let mut itens = Vec::new();
                self.espaco();
                if self.come("]") {
                    return Ok(Expr::Lista(itens));
                }
                loop {
                    itens.push(self.ternario()?);
                    self.espaco();
                    if self.come(",") {
                        self.espaco();
                        if self.come("]") {
                            return Ok(Expr::Lista(itens));
                        }
                        continue;
                    }
                    if self.come("]") {
                        return Ok(Expr::Lista(itens));
                    }
                    return Err(self.erro("esperava `,` ou `]` na lista"));
                }
            }
            Some(q @ ('"' | '\'')) => {
                self.i += 1;
                let mut s = String::new();
                loop {
                    match self.peek() {
                        None => return Err(self.erro("texto nunca fechado")),
                        Some('\\') if self.peek_at(1).is_some_and(|c| c == q || c == '\\') => {
                            s.push(self.peek_at(1).unwrap());
                            self.i += 2;
                        }
                        Some(c) if c == q => {
                            self.i += 1;
                            return Ok(match interpola(&s) {
                                Ok(e) => e,
                                Err(texto) => Expr::Lit(Valor::Texto(texto)),
                            });
                        }
                        Some(c) => {
                            s.push(c);
                            self.i += 1;
                        }
                    }
                }
            }
            Some(c)
                if c.is_ascii_digit()
                    || (c == '-' && self.peek_at(1).is_some_and(|d| d.is_ascii_digit())) =>
            {
                let ini = self.i;
                self.i += 1;
                while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                    self.i += 1;
                }
                let txt: String = self.cs[ini..self.i].iter().collect();
                txt.parse::<f64>()
                    .map(|n| Expr::Lit(Valor::Num(n)))
                    .map_err(|_| ErroExpr {
                        pos: ini,
                        msg: format!("número inválido `{txt}`"),
                    })
            }
            Some('@') => {
                self.i += 1;
                let nome = self.caminho();
                if nome.is_empty() {
                    return Err(self.erro("esperava o nome de uma chave depois do `@`"));
                }
                // `@media.between(...)`, `@container.is(...)` e as irmãs são chamadas do
                // namespace, não chaves com o nome literal completo.
                if (nome.starts_with("media.") || nome.starts_with("container."))
                    && FUNCOES.contains(&nome.as_str())
                    && self.peek() == Some('(')
                {
                    self.i += 1;
                    return self.chamada(nome);
                }
                Ok(Expr::Ref(nome))
            }
            Some(c) if c.is_alphabetic() || c == '_' => {
                let nome = self.caminho();
                match nome.as_str() {
                    "true" => return Ok(Expr::Lit(Valor::Bool(true))),
                    "false" => return Ok(Expr::Lit(Valor::Bool(false))),
                    "null" => return Ok(Expr::Lit(Valor::Nulo)),
                    _ => {}
                }
                if self.peek() == Some('(') {
                    if !FUNCOES.contains(&nome.as_str()) {
                        return Err(self.erro(format!(
                            "função desconhecida `{nome}` (existem: {})",
                            FUNCOES.join(", ")
                        )));
                    }
                    self.i += 1;
                    return self.chamada(nome);
                }
                Ok(Expr::Ref(nome))
            }
            Some(c) => Err(self.erro(format!("não esperava `{c}` aqui"))),
        }
    }

    pub fn chamada(&mut self, nome: String) -> Result<Expr, ErroExpr> {
        let mut pos = Vec::new();
        let mut nomeados = Vec::new();
        self.espaco();
        if self.come(")") {
            return Ok(Expr::Chamada(nome, pos, nomeados));
        }
        loop {
            self.espaco();
            // `nome = expr` (argumento nomeado) — olha adiante sem consumir.
            let marca = self.i;
            let k = if self.peek().is_some_and(|c| c.is_alphabetic() || c == '_') {
                self.caminho()
            } else {
                String::new()
            };
            self.espaco();
            if !k.is_empty() && self.peek() == Some('=') && self.peek_at(1) != Some('=') {
                self.i += 1;
                self.espaco();
                nomeados.push((k, self.ternario()?));
            } else {
                self.i = marca;
                pos.push(self.ternario()?);
            }
            self.espaco();
            if self.come(",") {
                continue;
            }
            if self.come(")") {
                return Ok(Expr::Chamada(nome, pos, nomeados));
            }
            return Err(self.erro(format!("esperava `,` ou `)` na chamada de `{nome}`")));
        }
    }

    /// Nome de chave: letras, dígitos, `_`, `-` no meio e `.` quando vem mais
    /// nome depois (`@item.campo`, mas não o ponto final de uma frase).
    pub fn caminho(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            let continua = self
                .peek_at(1)
                .is_some_and(|n| n.is_alphanumeric() || n == '_');
            let ok = c.is_alphanumeric()
                || c == '_'
                || ((c == '.' || c == '-') && continua && !s.is_empty());
            if !ok {
                break;
            }
            s.push(c);
            self.i += 1;
        }
        s
    }
}

/// Um pedaço de um texto do template: literal, ou o que está entre `{` e `}`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pedaco<'a> {
    Texto(&'a str),
    Buraco(&'a str),
}

/// Quebra um texto do template. É a única definição do que é um buraco: o interpretador e
/// o compilador das telas leem por aqui.
///
/// O buraco fecha no primeiro `}` **fora de aspas** (`{@a ? '}' : ''}`). Um `{` que nunca
/// fecha é texto.
pub fn pedacos(template: &str) -> impl Iterator<Item = Pedaco<'_>> {
    let mut resto = template;
    std::iter::from_fn(move || {
        if resto.is_empty() {
            return None;
        }
        let ini = resto.find('{').unwrap_or(resto.len());
        if ini > 0 {
            let (t, r) = resto.split_at(ini);
            resto = r;
            return Some(Pedaco::Texto(t));
        }
        match fim_do_buraco(&resto[1..]) {
            Some(fim) => {
                let k = &resto[1..=fim];
                resto = &resto[fim + 2..];
                Some(Pedaco::Buraco(k))
            }
            None => Some(Pedaco::Texto(std::mem::take(&mut resto))),
        }
    })
}

/// O byte do `}` que fecha, contado do primeiro caractere depois do `{`.
fn fim_do_buraco(s: &str) -> Option<usize> {
    let mut aspas: Option<u8> = None;
    for (i, b) in s.bytes().enumerate() {
        match (aspas, b) {
            (None, b'}') => return Some(i),
            (None, b'"' | b'\'') => aspas = Some(b),
            (Some(q), _) if q == b => aspas = None,
            _ => {}
        }
    }
    None
}

/// O conteúdo de `{…}` quando o template inteiro é um buraco só.
pub fn buraco_unico(t: &str) -> Option<&str> {
    let dentro = t.strip_prefix('{')?.strip_suffix('}')?;
    let mut aspas: Option<char> = None;
    for c in dentro.chars() {
        match (aspas, c) {
            (None, '}') => return None,
            (None, '"' | '\'') => aspas = Some(c),
            (Some(q), _) if q == c => aspas = None,
            _ => {}
        }
    }
    Some(dentro.trim())
}

/// Onde a expressão que começa em `cs[ini]` termina, num atributo do `.gv`: no
/// primeiro `,` ou `)` fora de aspas, parênteses e colchetes, ou numa quebra de
/// linha / `//` no nível de fora. Devolve o índice (exclusivo).
pub fn fim_no_atributo(cs: &[char], ini: usize) -> usize {
    let mut i = ini;
    let mut prof = 0i32;
    let mut aspas: Option<char> = None;
    while i < cs.len() {
        let c = cs[i];
        if let Some(q) = aspas {
            if c == '\\' {
                i += 2;
                continue;
            }
            if c == q {
                aspas = None;
            }
            i += 1;
            continue;
        }
        match c {
            '"' | '\'' => aspas = Some(c),
            '(' | '[' => prof += 1,
            ')' | ']' if prof > 0 => prof -= 1,
            ',' | ')' if prof == 0 => return i,
            '\n' if prof == 0 => return i,
            '/' if prof == 0 && cs.get(i + 1) == Some(&'/') => return i,
            _ => {}
        }
        i += 1;
    }
    i
}
