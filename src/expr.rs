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
fn interpola(s: &str) -> Result<Expr, String> {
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

    fn json(&self) -> serde_json::Value {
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
    fn itens(&self) -> Vec<Valor> {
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

pub(crate) fn de_json(v: serde_json::Value) -> Valor {
    match v {
        serde_json::Value::Null => Valor::Nulo,
        serde_json::Value::Bool(b) => Valor::Bool(b),
        serde_json::Value::Number(n) => Valor::Num(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => Valor::Texto(s),
        serde_json::Value::Array(a) => Valor::Lista(a.into_iter().map(de_json).collect()),
        outro @ serde_json::Value::Object(_) => Valor::Objeto(outro.to_string()),
    }
}

fn objeto_vazio(json: &str) -> bool {
    json.chars().filter(|c| !c.is_whitespace()).eq("{}".chars())
}

/// Inteiro sem `.0` quando cabe; senão o `f64` mais curto — a mesma forma
/// canônica do `ctx` tipado.
fn formata_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

fn iguais(a: &Valor, b: &Valor) -> bool {
    if a.texto() == b.texto() {
        return true;
    }
    match (a.num(), b.num()) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

// ───────────────────────────── avaliação ─────────────────────────────

/// Avalia `e` lendo o contexto como **texto** (o contexto do motor é
/// `String → String`). Uma chave volta como `Valor::Texto`, e o tipo é inferido
/// na operação — o comportamento de sempre.
pub fn avalia(e: &Expr, ler: &mut dyn FnMut(&str) -> Option<String>) -> Valor {
    let mut l = |k: &str| ler(k).map(Valor::Texto);
    avalia_tipado(e, &mut l)
}

/// Avalia `e` com o **tipo** de cada chave à mão: `ler` devolve o `Valor` da
/// chave, refeito da tag que o `ctx_types` guardou (`@ativo` é `Bool`, `@n` é
/// `Num`, `@lista` é `Lista`). É o caminho do `eval` desde a Frente 1 do
/// `TODO.md`: `if @ativo` testa o booleano, `@n > 3` testa o número, e uma lista
/// é lista sem passar por `json.encode`.
///
/// A leitura continua passando por uma única closure, e é ela que registra a
/// dependência — ver o doc do módulo.
pub fn avalia_tipado(e: &Expr, ler: &mut dyn FnMut(&str) -> Option<Valor>) -> Valor {
    match e {
        Expr::Lit(v) => v.clone(),
        Expr::Ref(k) => ler(k).unwrap_or(Valor::Nulo),
        Expr::Lista(itens) => Valor::Lista(itens.iter().map(|i| avalia_tipado(i, ler)).collect()),
        Expr::Nao(x) => Valor::Bool(!avalia_tipado(x, ler).verdadeiro()),
        Expr::E(a, b) => {
            Valor::Bool(avalia_tipado(a, ler).verdadeiro() && avalia_tipado(b, ler).verdadeiro())
        }
        Expr::Ou(a, b) => {
            Valor::Bool(avalia_tipado(a, ler).verdadeiro() || avalia_tipado(b, ler).verdadeiro())
        }
        Expr::Cmp(op, a, b) => {
            let (a, b) = (avalia_tipado(a, ler), avalia_tipado(b, ler));
            Valor::Bool(match op {
                Op::Igual => iguais(&a, &b),
                Op::Diferente => !iguais(&a, &b),
                _ => match (a.num(), b.num()) {
                    (Some(x), Some(y)) => match op {
                        Op::Menor => x < y,
                        Op::MenorIgual => x <= y,
                        Op::Maior => x > y,
                        _ => x >= y,
                    },
                    _ => false,
                },
            })
        }
        Expr::Em(item, lista) => {
            let item = avalia_tipado(item, ler);
            let lista = avalia_tipado(lista, ler);
            Valor::Bool(lista.itens().iter().any(|v| iguais(v, &item)))
        }
        Expr::Vazio(x, negado) => Valor::Bool(avalia_tipado(x, ler).vazio() != *negado),
        Expr::Se(c, a, b) => {
            if avalia_tipado(c, ler).verdadeiro() {
                avalia_tipado(a, ler)
            } else {
                match b {
                    Some(b) => avalia_tipado(b, ler),
                    None => Valor::Texto(String::new()),
                }
            }
        }
        // `@a ?? @b`: o lado esquerdo só cede quando a chave **não existe**. Uma
        // chave existente com texto vazio é o que o app gravou, não um ausente.
        Expr::Senao(a, b) => match avalia_tipado(a, ler) {
            Valor::Nulo => avalia_tipado(b, ler),
            v => v,
        },
        Expr::Interp(partes) => {
            let mut out = String::new();
            for p in partes {
                match p {
                    Parte::Texto(t) => out.push_str(t),
                    Parte::Chave(k) => {
                        if let Some(v) = ler(k) {
                            out.push_str(&v.texto());
                        }
                    }
                }
            }
            Valor::Texto(out)
        }
        Expr::Padrao(k, padrao) => match ler(k) {
            Some(v) => v,
            None => Valor::Texto(padrao.clone()),
        },
        // `json(a, b)`: os argumentos COM o tipo (literal `true` é booleano, `3` é
        // número; uma chave tipada do contexto chega com o tipo dela desde a
        // Frente 1) num array JSON — é o que a ação `nome(a, b)` do `.gv` carrega
        // até o handler Luau.
        Expr::Chamada(nome, pos, _) if nome == "json" => {
            let itens: Vec<serde_json::Value> =
                pos.iter().map(|p| avalia_tipado(p, ler).json()).collect();
            Valor::Texto(serde_json::Value::Array(itens).to_string())
        }
        Expr::Chamada(nome, pos, nomeados) => {
            let pos: Vec<String> = pos
                .iter()
                .map(|p| avalia_tipado(p, ler).texto().into_owned())
                .collect();
            let nomeados: Vec<(String, String)> = nomeados
                .iter()
                .map(|(k, v)| (k.clone(), avalia_tipado(v, ler).texto().into_owned()))
                .collect();
            chama(nome, &pos, &nomeados, &mut |k| {
                ler(k).map(|v| v.texto().into_owned())
            })
        }
    }
}

/// As funções da linguagem. `t`/`num`/`date` são do i18n; as outras, daqui.
fn chama(
    nome: &str,
    pos: &[String],
    nomeados: &[(String, String)],
    ler: &mut dyn FnMut(&str) -> Option<String>,
) -> Valor {
    let primeiro = pos.first().map(String::as_str).unwrap_or("");
    match nome {
        "media.between" => {
            let (Some(a), Some(b)) = (pos.first(), pos.get(1)) else {
                return Valor::Nulo;
            };
            let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) else {
                return Valor::Nulo;
            };
            Valor::Bool(
                a <= b
                    && crate::eval::media_width()
                        .is_some_and(|w| (a as f32..b as f32).contains(&w)),
            )
        }
        "media.is" => {
            let Some(nome) = pos.first() else {
                return Valor::Nulo;
            };
            Valor::Bool(crate::eval::media_is(nome))
        }
        "t" | "num" | "date" => {
            Valor::Texto(crate::i18n::chama(nome, pos, nomeados, ler).unwrap_or_default())
        }
        "len" => Valor::Num(match Valor::Texto(primeiro.to_string()) {
            v if primeiro.trim_start().starts_with('[') => v.itens().len() as f64,
            _ => primeiro.chars().count() as f64,
        }),
        "lower" => Valor::Texto(primeiro.to_lowercase()),
        "upper" => Valor::Texto(primeiro.to_uppercase()),
        "trim" => Valor::Texto(primeiro.trim().to_string()),
        _ => Valor::Nulo,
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
    "media.between",
    "media.is",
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
type CacheDeExpr = RefCell<HashMap<Box<str>, Result<Rc<Expr>, ErroExpr>>>;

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
        let r = parse(src).map(Rc::new);
        c.borrow_mut().insert(src.into(), r.clone());
        r
    })
}

struct Leitor<'s> {
    cs: Vec<char>,
    i: usize,
    _src: &'s str,
}

impl<'s> Leitor<'s> {
    fn novo(src: &'s str) -> Self {
        Self {
            cs: src.chars().collect(),
            i: 0,
            _src: src,
        }
    }

    fn fim(&self) -> bool {
        self.i >= self.cs.len()
    }

    fn peek(&self) -> Option<char> {
        self.cs.get(self.i).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.cs.get(self.i + n).copied()
    }

    fn espaco(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.i += 1;
        }
    }

    fn erro(&self, msg: impl Into<String>) -> ErroExpr {
        ErroExpr {
            pos: self.i,
            msg: msg.into(),
        }
    }

    fn resto_curto(&self) -> String {
        self.cs[self.i..].iter().take(12).collect()
    }

    fn come(&mut self, s: &str) -> bool {
        let n = s.chars().count();
        if self.cs[self.i..].iter().take(n).copied().eq(s.chars()) {
            self.i += n;
            true
        } else {
            false
        }
    }

    /// Uma palavra-chave inteira (não o prefixo de um nome: `inside` não é `in`).
    fn palavra(&mut self, w: &str) -> bool {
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

    fn ternario(&mut self) -> Result<Expr, ErroExpr> {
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
    fn senao(&mut self) -> Result<Expr, ErroExpr> {
        let a = self.ou()?;
        self.espaco();
        if !self.come("??") {
            return Ok(a);
        }
        self.espaco();
        Ok(Expr::Senao(Box::new(a), Box::new(self.senao()?)))
    }

    fn ou(&mut self) -> Result<Expr, ErroExpr> {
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

    fn e(&mut self) -> Result<Expr, ErroExpr> {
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

    fn nao(&mut self) -> Result<Expr, ErroExpr> {
        self.espaco();
        if self.peek() == Some('!') && self.peek_at(1) != Some('=') {
            self.i += 1;
            return Ok(Expr::Nao(Box::new(self.nao()?)));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> Result<Expr, ErroExpr> {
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

    fn primario(&mut self) -> Result<Expr, ErroExpr> {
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
                // `@media.between(...)` e `@media.is(...)` são chamadas do
                // namespace de media, não chaves com o nome literal completo.
                if nome.starts_with("media.")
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

    fn chamada(&mut self, nome: String) -> Result<Expr, ErroExpr> {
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
    fn caminho(&mut self) -> String {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(pares: &[(&str, &str)]) -> impl FnMut(&str) -> Option<String> {
        let m: HashMap<String, String> = pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| m.get(k).cloned()
    }

    fn ev(src: &str, pares: &[(&str, &str)]) -> String {
        let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut l = ctx(pares);
        avalia(&e, &mut l).texto().into_owned()
    }

    #[test]
    fn texto_entre_aspas_interpola_chave() {
        // O `TabButton` do rustploy: `if @current == "@target"` compara valores.
        assert_eq!(
            ev(
                r#"@current == "@target""#,
                &[("current", "logs"), ("target", "logs")]
            ),
            "true"
        );
        assert_eq!(
            ev(
                r#"@current == "@target""#,
                &[("current", "logs"), ("target", "env")]
            ),
            "false"
        );
        assert_eq!(
            ev(r#"@aba == "@tab.id""#, &[("aba", "web"), ("tab.id", "web")]),
            "true"
        );
        assert_eq!(ev(r#""v@versao.""#, &[("versao", "1.2")]), "v1.2.");
        assert_eq!(ev(r#"'@@admin'"#, &[("admin", "x")]), "@admin");
        assert_eq!(ev(r#""sem chave""#, &[]), "sem chave");
        assert_eq!(ev(r#""@ausente""#, &[]), "");
        assert_eq!(ev(r#""@3""#, &[]), "@3");
    }

    #[test]
    fn precedencia_e_ou_nao() {
        assert_eq!(
            ev("@a || @b && @c", &[("a", ""), ("b", "true"), ("c", "")]),
            "false"
        );
        assert_eq!(ev("(@a || @b) && !@c", &[("a", "true"), ("c", "")]), "true");
        assert_eq!(ev("!@a", &[]), "true");
    }

    #[test]
    fn comparacao_numerica_e_de_texto() {
        assert_eq!(ev("@n > 80", &[("n", "81")]), "true");
        assert_eq!(ev("@n >= 80", &[("n", "79.5")]), "false");
        assert_eq!(ev("@n == 1", &[("n", "1.0")]), "true");
        assert_eq!(ev("@s == \"api\"", &[("s", "api")]), "true");
        assert_eq!(ev("@s != 'api'", &[("s", "web")]), "true");
        // Texto contra número em `<`: falso, nunca comparação lexicográfica.
        assert_eq!(ev("@s < 3", &[("s", "abc")]), "false");
        // `"true"` do contexto é igual ao literal `true`.
        assert_eq!(ev("@b == true", &[("b", "true")]), "true");
    }

    #[test]
    fn verdade_de_texto() {
        assert_eq!(ev("@x ? 'v' : 'f'", &[("x", "")]), "f");
        for texto in ["true", "1", "abc", "false", "0", "no", "off", "null", "[]"] {
            assert_eq!(ev("@x ? 'v' : 'f'", &[("x", texto)]), "v", "{texto:?}");
        }
        assert_eq!(ev("@ausente ? 'v' : 'f'", &[]), "f");
    }

    #[test]
    fn is_empty_em_cada_tipo() {
        assert_eq!(ev("@x is empty", &[("x", "")]), "true");
        assert_eq!(ev("@x is empty", &[("x", "[]")]), "false");
        assert_eq!(ev("[] is empty", &[]), "true");
        assert_eq!(ev("@x is empty", &[]), "true");
        // A armadilha antiga: um texto comum contava como vazio.
        assert_eq!(ev("@x is empty", &[("x", "olá")]), "false");
        assert_eq!(ev("@x is not empty", &[("x", "[1,2]")]), "true");
    }

    #[test]
    fn in_com_os_tres_formatos_de_lista() {
        assert_eq!(
            ev("@k in [\"int\", \"double\"]", &[("k", "double")]),
            "true"
        );
        assert_eq!(
            ev("@k in @l", &[("k", "b"), ("l", "[\"a\",\"b\"]")]),
            "true"
        );
        assert_eq!(ev("@k in @l", &[("k", "b"), ("l", "a, b c")]), "true");
        assert_eq!(ev("\"x\" in @l", &[("l", "a b")]), "false");
        assert_eq!(ev("3 in [1, 2, 3]", &[]), "true");
    }

    #[test]
    fn ternario_e_padrao() {
        assert_eq!(ev("@n > 80 ? '⚠ ' : ''", &[("n", "90")]), "⚠ ");
        assert_eq!(ev("@ok ? 'sim'", &[("ok", "")]), "");
        assert_eq!(ev("largura|fill", &[]), "fill");
        assert_eq!(ev("largura|fill", &[("largura", "200")]), "200");
        assert_eq!(ev("@a ? @b ? 1 : 2 : 3", &[("a", "true"), ("b", "")]), "2");
    }

    #[test]
    fn nome_nu_e_arroba_sao_a_mesma_leitura() {
        assert_eq!(ev("projeto", &[("projeto", "rp")]), "rp");
        assert_eq!(ev("@item.nome", &[("item.nome", "x")]), "x");
        assert_eq!(ev("__dialog.message", &[("__dialog.message", "m")]), "m");
    }

    #[test]
    fn funcoes() {
        assert_eq!(ev("len(@l)", &[("l", "[1,2,3]")]), "3");
        assert_eq!(ev("len(@s) > 2", &[("s", "abc")]), "true");
        assert_eq!(ev("upper(@s)", &[("s", "abc")]), "ABC");
    }

    #[test]
    fn json_guarda_o_tipo_dos_literais() {
        assert_eq!(
            ev("json(@k, true, 3, 'x')", &[("k", "abc")]),
            r#"["abc",true,3,"x"]"#
        );
        assert_eq!(ev("json()", &[]), "[]");
    }

    #[test]
    fn curto_circuito_nao_le_o_outro_lado() {
        let e = parse("@a && @b").unwrap();
        let mut lidas = Vec::new();
        let mut ler = |k: &str| {
            lidas.push(k.to_string());
            if k == "a" {
                Some(String::new())
            } else {
                Some("true".to_string())
            }
        };
        assert!(!avalia(&e, &mut ler).verdadeiro());
        assert_eq!(lidas, vec!["a"]);
    }

    #[test]
    fn erros_com_posicao() {
        let e = parse("@a && ").unwrap_err();
        assert!(e.msg.contains("acabou"), "{e}");
        let e = parse("@a ==").unwrap_err();
        assert!(e.msg.contains("acabou"), "{e}");
        let e = parse("@a is cheio").unwrap_err();
        assert!(e.msg.contains("empty"), "{e}");
        let e = parse("foo(@a)").unwrap_err();
        assert!(e.msg.contains("função desconhecida"), "{e}");
        let e = parse("@a @b").unwrap_err();
        assert_eq!(e.pos, 3);
    }

    #[test]
    fn fim_do_atributo_respeita_aspas_e_parenteses() {
        let cs: Vec<char> = "@a ? \"x, y\" : t('k', n = @b), outro = 1"
            .chars()
            .collect();
        let fim = fim_no_atributo(&cs, 0);
        assert_eq!(
            cs[..fim].iter().collect::<String>(),
            "@a ? \"x, y\" : t('k', n = @b)"
        );
    }

    #[test]
    fn eh_caminho_reconhece_so_nomes() {
        assert!(eh_caminho("projeto"));
        assert!(eh_caminho("item.nome"));
        assert!(eh_caminho("@x"));
        assert!(!eh_caminho("a && b"));
        assert!(!eh_caminho("true"));
        assert!(!eh_caminho("t('x')"));
    }

    // ── Frente 1 (TODO.md): valor com tipo, não com texto ──────────────────

    /// O contexto com tags: cada par `(chave, Valor)` existe de verdade.
    fn ctx_tipado(pares: &[(&str, Valor)]) -> impl FnMut(&str) -> Option<Valor> {
        let m: HashMap<String, Valor> = pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();
        move |k| m.get(k).cloned()
    }

    fn evt(src: &str, pares: &[(&str, Valor)]) -> Valor {
        let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut l = ctx_tipado(pares);
        avalia_tipado(&e, &mut l)
    }

    #[test]
    fn chave_tipada_chega_com_o_tipo() {
        // O `@x == "true"` do rustploy: com o tipo à mão, o teste é direto.
        assert_eq!(
            evt("@ativo", &[("ativo", Valor::Bool(true))]),
            Valor::Bool(true)
        );
        assert!(!evt("@ativo", &[("ativo", Valor::Bool(false))]).verdadeiro());
        // O texto "false" não é o bool `false`: é texto, e texto é verdadeiro.
        assert!(evt("@t", &[("t", Valor::Texto("false".into()))]).verdadeiro());
        assert_eq!(evt("@n > 3", &[("n", Valor::Num(4.0))]), Valor::Bool(true));
        assert_eq!(evt("@n > 3", &[("n", Valor::Num(3.0))]), Valor::Bool(false));
    }

    #[test]
    fn lista_nao_precisa_de_json_encode() {
        let l = Valor::Lista(vec![Valor::Num(1.0), Valor::Num(2.0)]);
        assert_eq!(
            evt("@itens is not empty", &[("itens", l.clone())]),
            Valor::Bool(true)
        );
        assert_eq!(
            evt(
                "@k in @itens",
                &[("k", Valor::Num(2.0)), ("itens", l.clone())]
            ),
            Valor::Bool(true)
        );
        // `json(@itens)` leva a lista como lista, não como texto.
        assert_eq!(evt("json(@itens)", &[("itens", l)]).texto(), "[[1,2]]");
    }

    #[test]
    fn coalescencia_le_so_o_ausente() {
        assert_eq!(
            evt("@a ?? \"padrão\"", &[("a", Valor::Texto("x".into()))]).texto(),
            "x"
        );
        assert_eq!(evt("@a ?? \"padrão\"", &[]).texto(), "padrão");
        // Diferente do `|` antigo por texto: um valor existente vazioso é do app.
        assert_eq!(
            evt("@a ?? \"padrão\"", &[("a", Valor::Texto(String::new()))]).texto(),
            ""
        );
        assert_eq!(
            evt("@a ?? @b ?? \"fim\"", &[("b", Valor::Num(2.0))]).texto(),
            "2"
        );
    }

    #[test]
    fn a_verdade_vem_do_tipo() {
        let falsos = [
            Valor::Nulo,
            Valor::Bool(false),
            Valor::Num(0.0),
            Valor::Lista(vec![]),
            Valor::Objeto("{}".into()),
            Valor::Texto(String::new()),
        ];
        for v in &falsos {
            assert!(!v.verdadeiro(), "{v:?}");
        }
        let verdadeiros = [
            Valor::Bool(true),
            Valor::Num(-1.0),
            Valor::Lista(vec![Valor::Nulo]),
            Valor::Objeto(r#"{"a":1}"#.into()),
        ];
        for v in &verdadeiros {
            assert!(v.verdadeiro(), "{v:?}");
        }
        for t in [
            "0", "0.0", "false", "null", "[]", "{}", "não", "no", "off", " ",
        ] {
            assert!(texto_verdadeiro(t), "{t:?}");
            assert!(!Valor::Texto(t.into()).vazio(), "{t:?}");
        }
    }

    #[test]
    fn is_empty_segue_a_mesma_regra() {
        assert!(Valor::Nulo.vazio());
        assert!(Valor::Texto(String::new()).vazio());
        assert!(Valor::Lista(vec![]).vazio());
        assert!(Valor::Objeto("{}".into()).vazio());
        assert!(!Valor::Bool(false).vazio());
        assert!(!Valor::Num(0.0).vazio());
    }
}
