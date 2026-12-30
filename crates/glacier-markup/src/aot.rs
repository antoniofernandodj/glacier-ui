//! O compilador das telas: cada texto com buraco de um `.gv` vira uma função Rust.
//!
//! A saída é uma expressão Rust (`&'static [Texto]`) que chama `glacier_ui::aot`. O que o
//! compilador não traduz fica de fora da tabela, e o interpretador avalia.

use crate::expr::{
    Expr, Op, Parte, Pedaco, Valor, buraco_unico, eh_caminho, parse_do_buraco, pedacos,
};
use std::collections::BTreeSet;
use std::fmt::Write;

/// Os textos com buraco de um `.gv`, do jeito que o parser do motor os entrega, e os que são
/// inválidos (com o motivo).
#[derive(Debug, Default)]
pub struct Coleta {
    pub textos: BTreeSet<String>,
    pub recusados: Vec<(String, String)>,
}

impl Coleta {
    /// Lê um `.gv`. O erro é o de sintaxe do arquivo.
    pub fn gv(&mut self, src: &str) -> Result<(), String> {
        let xml = crate::gv::desugar_para_compilar(src).map_err(|d| d.to_string())?;
        self.xml(&xml)
    }

    /// Lê o XML interno.
    pub fn xml(&mut self, xml: &str) -> Result<(), String> {
        let (xml, _) = crate::texto::strip_script(xml);
        // O corpo de um `style` é CSS: não interpola, e pode ter `<` e `&`.
        static ESTILO: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
            regex::Regex::new(r"(?is)<style\b[^>]*>.*?</style\s*>").expect("regex válida")
        });
        let xml = ESTILO.replace_all(&xml, "");
        let xml = format!("<r>{}</r>", crate::texto::normalize_bare_directives(&xml));
        let doc = roxmltree::Document::parse(&xml).map_err(|e| e.to_string())?;
        for n in doc.descendants() {
            for a in n.attributes() {
                self.texto(a.value());
            }
            // O texto de um `viewmodel` ou `script` é Luau.
            let luau = |p: roxmltree::Node| matches!(p.tag_name().name(), "viewmodel" | "script");
            if n.is_text() && !n.parent().is_some_and(luau) {
                self.texto(n.text().unwrap_or_default());
            }
        }
        Ok(())
    }

    /// Acrescenta um texto, se ele tiver buraco.
    pub fn texto(&mut self, s: &str) {
        if !s.contains('{') {
            return;
        }
        // O parser do motor apara o texto de um elemento e a condição.
        for s in [s, s.trim()] {
            if self.textos.contains(s) {
                continue;
            }
            match traduz(s) {
                Ok(Some(_)) => {
                    self.textos.insert(s.to_string());
                }
                Ok(None) => {}
                Err(e) => {
                    if !self.recusados.iter().any(|(t, _)| t == s) {
                        self.recusados.push((s.to_string(), e));
                    }
                }
            }
        }
    }

    /// O código. `motor` é o caminho do crate do motor (`glacier_ui`, ou `crate`).
    pub fn gera(&self, motor: &str) -> String {
        let mut f = String::new();
        let mut t = String::new();
        let mut n = 0;
        for s in &self.textos {
            if let Ok(Some(c)) = traduz(s) {
                let _ = writeln!(f, "fn t{n}(c: &C<'_>, o: &mut String) {{ {} }}", c.texto);
                let mut opcional = |letra: char, ret: &str, corpo: &Option<String>| match corpo {
                    Some(b) => {
                        let _ = writeln!(f, "fn {letra}{n}(c: &C<'_>) -> {ret} {{ {b} }}");
                        format!("Some({letra}{n})")
                    }
                    None => "None".to_string(),
                };
                let valor = opcional('v', "Option<V>", &c.valor);
                let verdade = opcional('b', "bool", &c.verdade);
                let _ = writeln!(
                    t,
                    "a::Texto {{ fonte: {s:?}, texto: t{n}, valor: {valor}, verdade: {verdade} }},"
                );
                n += 1;
            }
        }
        format!(
            "{{\n#[allow(warnings, clippy::all)]\nmod gerado {{\n\
             use {motor}::aot::{{self as a, C, Op, V}};\n{f}\
             pub static TEXTOS: &[a::Texto] = &[\n{t}];\n}}\ngerado::TEXTOS\n}}\n"
        )
    }
}

struct Codigo {
    texto: String,
    valor: Option<String>,
    verdade: Option<String>,
}

/// `Ok(None)` = não há buraco que se avalie; `Err` = há uma expressão inválida.
fn traduz(s: &str) -> Result<Option<Codigo>, String> {
    let ps: Vec<Pedaco> = pedacos(s).collect();
    if !ps.iter().any(|p| matches!(p, Pedaco::Buraco(_))) {
        return Ok(None);
    }
    // Um buraco só: também tem valor com tipo e verdade.
    if let (Some(k), [Pedaco::Buraco(_)]) = (buraco_unico(s), ps.as_slice()) {
        return Ok(Some(match le(k)? {
            Buraco::Chave(c) => Codigo {
                texto: format!("a::poe(c, {c:?}, o);"),
                valor: Some(format!("a::lida(c, {c:?})")),
                verdade: Some(format!("a::lida(c, {c:?}).is_some_and(|v| v.verdadeiro())")),
            },
            Buraco::Expr(Expr::Padrao(c, p)) => Codigo {
                texto: format!("a::poe_ou(c, {c:?}, {p:?}, o);"),
                valor: Some(format!("a::lida_ou(c, {c:?}, {p:?})")),
                verdade: Some(format!(
                    "a::lida_ou(c, {c:?}, {p:?}).is_some_and(|v| v.verdadeiro())"
                )),
            },
            Buraco::Expr(e) => Codigo {
                texto: format!("o.push_str(&{}.texto());", entre(&valor(&e))),
                valor: Some(format!("Some({})", valor(&e))),
                verdade: Some(verdade(&e)),
            },
        }));
    }
    let mut texto = String::new();
    for p in ps {
        let _ = match p {
            Pedaco::Texto(t) => write!(texto, "o.push_str({t:?}); "),
            Pedaco::Buraco(k) => match le(k.trim())? {
                Buraco::Chave(c) => write!(texto, "a::poe(c, {c:?}, o); "),
                Buraco::Expr(Expr::Padrao(c, p)) => {
                    write!(texto, "a::poe_ou(c, {c:?}, {p:?}, o); ")
                }
                Buraco::Expr(e) => {
                    write!(texto, "o.push_str(&{}.texto()); ", entre(&valor(&e)))
                }
            },
        };
    }
    Ok(Some(Codigo {
        texto,
        valor: None,
        verdade: None,
    }))
}

enum Buraco {
    Chave(String),
    Expr(Expr),
}

fn le(k: &str) -> Result<Buraco, String> {
    if eh_caminho(k) {
        return Ok(Buraco::Chave(k.strip_prefix('@').unwrap_or(k).to_string()));
    }
    parse_do_buraco(k)
        .map(Buraco::Expr)
        .map_err(|e| e.to_string())
}

/// Um bloco `match`/`if` seguido de `.metodo()` precisa de parênteses.
fn entre(s: &str) -> String {
    format!("({s})")
}

/// O código de uma expressão que dá um `Valor`.
fn valor(e: &Expr) -> String {
    match e {
        Expr::Lit(v) => literal(v),
        Expr::Ref(k) => format!("a::ler(c, {k:?})"),
        Expr::Lista(xs) => format!("V::Lista(vec![{}])", lista(xs)),
        Expr::Nao(_)
        | Expr::E(..)
        | Expr::Ou(..)
        | Expr::Cmp(..)
        | Expr::Em(..)
        | Expr::Vazio(..) => format!("V::Bool({})", verdade(e)),
        Expr::Se(c, x, y) => format!(
            "if {} {{ {} }} else {{ {} }}",
            verdade(c),
            valor(x),
            y.as_ref()
                .map_or("V::Texto(String::new())".to_string(), |y| valor(y))
        ),
        Expr::Senao(x, y) => format!(
            "match {} {{ V::Nulo => {}, v => v }}",
            entre(&valor(x)),
            valor(y)
        ),
        // Só existe como expressão inteira, e aí [`traduz`] a trata.
        Expr::Padrao(k, p) => format!("a::lida_ou(c, {k:?}, {p:?}).unwrap_or(V::Nulo)"),
        Expr::Interp(ps) => {
            let mut s = String::from("{ let mut s = String::new(); ");
            for p in ps {
                let _ = match p {
                    Parte::Texto(t) => write!(s, "s.push_str({t:?}); "),
                    Parte::Chave(k) => write!(s, "a::junta(c, {k:?}, &mut s); "),
                };
            }
            s.push_str("V::Texto(s) }");
            s
        }
        Expr::Chamada(n, pos, _) if n == "json" => format!("a::json(&[{}])", lista(pos)),
        Expr::Chamada(n, pos, nomeados) => {
            let nomeados: Vec<String> = nomeados
                .iter()
                .map(|(k, v)| format!("({k:?}, {})", valor(v)))
                .collect();
            format!(
                "a::chama(c, {n:?}, &[{}], &[{}])",
                lista(pos),
                nomeados.join(", ")
            )
        }
    }
}

fn lista(xs: &[Expr]) -> String {
    xs.iter().map(valor).collect::<Vec<_>>().join(", ")
}

fn literal(v: &Valor) -> String {
    match v {
        Valor::Nulo => "V::Nulo".into(),
        Valor::Bool(b) => format!("V::Bool({b})"),
        Valor::Num(n) => format!("V::Num({n:?}f64)"),
        Valor::Texto(s) => format!("a::txt({s:?})"),
        Valor::Objeto(s) => format!("V::Objeto({s:?}.to_string())"),
        Valor::Lista(xs) => format!(
            "V::Lista(vec![{}])",
            xs.iter().map(literal).collect::<Vec<_>>().join(", ")
        ),
    }
}

/// O código da verdade de uma expressão: `&&`, `||` e `!` são os do Rust, com o mesmo
/// curto-circuito.
fn verdade(e: &Expr) -> String {
    match e {
        Expr::Lit(Valor::Bool(b)) => b.to_string(),
        Expr::Nao(x) => format!("!{}", entre(&verdade(x))),
        Expr::E(x, y) => format!("({} && {})", verdade(x), verdade(y)),
        Expr::Ou(x, y) => format!("({} || {})", verdade(x), verdade(y)),
        Expr::Cmp(op, x, y) => {
            let op = match op {
                Op::Igual => "Igual",
                Op::Diferente => "Diferente",
                Op::Menor => "Menor",
                Op::MenorIgual => "MenorIgual",
                Op::Maior => "Maior",
                Op::MaiorIgual => "MaiorIgual",
            };
            format!(
                "a::cmp(Op::{op}, &{}, &{})",
                entre(&valor(x)),
                entre(&valor(y))
            )
        }
        Expr::Em(x, y) => format!("a::contido(&{}, &{})", entre(&valor(x)), entre(&valor(y))),
        Expr::Vazio(x, negado) => {
            let nao = if *negado { "!" } else { "" };
            format!("{nao}{}.vazio()", entre(&valor(x)))
        }
        _ => format!("{}.verdadeiro()", entre(&valor(e))),
    }
}
