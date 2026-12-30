//! As telas compiladas do release.
//!
//! O `build.rs` do app (`glacier_build::compile_views`) traduz cada texto com buraco, cada
//! expressão e cada condição dos `.gv` em uma função Rust ([`glacier_markup::aot`]). O
//! avaliador acha a função pelo **próprio texto**: `"Olá, {usuario}"` quer dizer a mesma
//! coisa em qualquer arquivo. Por isso um `.gv` que mudou depois do build não tem como usar
//! código velho: o texto novo não está na tabela, e o interpretador o avalia.
//!
//! O que monta o nó (o tipo, o estilo, os filhos, o cache) é o [`crate::eval`] nos dois
//! modos. Os operadores são os de [`crate::expr`], também nos dois.
//!
//! Tudo aqui é público só para o código gerado.

pub use crate::eval::EvalCtx as C;
pub use crate::expr::{Op, Valor as V};
use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

/// Um texto do template compilado.
pub struct Texto {
    /// O texto como o parser o entrega, com os buracos.
    pub fonte: &'static str,
    pub texto: fn(&C<'_>, &mut String),
    /// O valor com tipo, quando o texto inteiro é um buraco só. `None` nos outros.
    pub valor: Option<fn(&C<'_>) -> Option<V>>,
    /// A verdade dele, também só para um buraco só.
    pub verdade: Option<fn(&C<'_>) -> bool>,
}

type Tabela = crate::eval::FxMapPub<&'static str, &'static Texto>;

/// Os textos do app, e os dos componentes embutidos.
static APP: OnceLock<Tabela> = OnceLock::new();
static EMBUTIDOS: OnceLock<Tabela> = OnceLock::new();

thread_local! {
    /// 0 = o padrão do processo; 1 = só o interpretador; 2 = compilado.
    static MODO: Cell<u8> = const { Cell::new(0) };
    static CONTA: RefCell<Option<(usize, Vec<String>)>> = const { RefCell::new(None) };
}

fn tabela(textos: &'static [Texto]) -> Tabela {
    textos.iter().map(|t| (t.fonte, t)).collect()
}

/// Entrega as telas compiladas do app. A primeira chamada vale.
pub fn instala(textos: &'static [Texto]) {
    if !textos.is_empty() {
        let _ = APP.set(tabela(textos));
    }
}

/// Quantos textos do app estão compilados e em uso.
pub(crate) fn em_uso() -> usize {
    APP.get().filter(|_| ligado()).map_or(0, |t| t.len())
}

/// O padrão: compilado no release, interpretado no debug. `GLACIER_AOT=0`/`1` força, na
/// compilação do app (o que o `build.rs` gera) e ao rodar.
fn ligado() -> bool {
    static LIGADO: OnceLock<bool> = OnceLock::new();
    *LIGADO.get_or_init(|| match std::env::var("GLACIER_AOT").as_deref() {
        Ok("0") => false,
        Ok(_) => true,
        Err(_) => !cfg!(debug_assertions) || APP.get().is_some(),
    })
}

/// O código compilado de um texto com buraco.
pub(crate) fn acha(texto: &str) -> Option<&'static Texto> {
    let sim = match MODO.with(Cell::get) {
        0 => ligado(),
        m => m == 2,
    };
    if !sim {
        return None;
    }
    let achado = APP
        .get()
        .and_then(|t| t.get(texto))
        .or_else(|| {
            EMBUTIDOS
                .get_or_init(|| tabela(crate::builtins::compilado::TEXTOS))
                .get(texto)
        })
        .copied();
    CONTA.with_borrow_mut(|c| {
        if let Some((sim, faltam)) = c {
            match achado {
                Some(_) => *sim += 1,
                None => faltam.push(texto.to_string()),
            }
        }
    });
    achado
}

/// `false` só no modo de referência dos testes: ali cada nó é avaliado sempre.
pub(crate) fn guarda_estaticas() -> bool {
    MODO.with(Cell::get) != 1
}

/// Roda `f` nesta thread como o release (compilado, com as subárvores estáticas guardadas)
/// ou como a referência (interpretado, avaliando todo nó), e devolve quantas buscas
/// acharam função, e os textos que não têm uma. É o que os testes de equivalência usam.
pub fn com_modo<R>(compilado: bool, f: impl FnOnce() -> R) -> (R, (usize, Vec<String>)) {
    let antes = (
        MODO.with(|m| m.replace(if compilado { 2 } else { 1 })),
        CONTA.replace(Some((0, Vec::new()))),
    );
    let r = f();
    MODO.with(|m| m.set(antes.0));
    let conta = CONTA.replace(antes.1).unwrap_or_default();
    (r, conta)
}

/// As telas que o `build.rs` compilou, para o [`crate::GlacierDaemon::compiled_views`].
#[macro_export]
macro_rules! compiled_views {
    () => {
        ::core::include!(::core::concat!(::core::env!("OUT_DIR"), "/glacier_aot.rs"))
    };
}

// ───────────────────────── o que o código gerado chama ─────────────────────────

/// `{chave}` num texto.
pub fn poe(c: &C, chave: &str, o: &mut String) {
    crate::eval::poe_chave(chave, c, o);
}

/// `{chave|padrão}` num texto.
pub fn poe_ou(c: &C, chave: &str, padrao: &str, o: &mut String) {
    crate::eval::poe_chave_ou(chave, padrao, c, o);
}

/// `{chave}` inteiro, com o tipo.
pub fn lida(c: &C, chave: &str) -> Option<V> {
    crate::eval::chave_lida(chave, c)
}

/// `{chave|padrão}` inteiro, com o tipo.
pub fn lida_ou(c: &C, chave: &str, padrao: &str) -> Option<V> {
    Some(crate::eval::chave_lida_ou(chave, padrao, c))
}

/// `@chave` dentro de uma expressão.
pub fn ler(c: &C, chave: &str) -> V {
    c.valor(chave).unwrap_or(V::Nulo)
}

/// `@chave` dentro de um texto entre aspas de uma expressão.
pub fn junta(c: &C, chave: &str, o: &mut String) {
    if let Some(v) = c.valor(chave) {
        o.push_str(&v.texto());
    }
}

pub fn txt(s: &str) -> V {
    V::Texto(s.to_string())
}

pub fn cmp(op: Op, a: &V, b: &V) -> bool {
    crate::expr::compara(op, a, b)
}

pub fn contido(item: &V, lista: &V) -> bool {
    crate::expr::contido(item, lista)
}

pub fn json(itens: &[V]) -> V {
    crate::expr::json(itens)
}

pub fn chama(c: &C, nome: &str, pos: &[V], nomeados: &[(&str, V)]) -> V {
    if nome == "value_of" {
        let partes: Vec<_> = pos.iter().map(|p| p.texto()).collect();
        return ler(c, &partes.join("."));
    }
    let pos: Vec<String> = pos.iter().map(|v| v.texto().into_owned()).collect();
    let nomeados: Vec<(String, String)> = nomeados
        .iter()
        .map(|(k, v)| (k.to_string(), v.texto().into_owned()))
        .collect();
    crate::expr::chama(nome, &pos, &nomeados, &mut |k| {
        c.valor(k).map(|v| v.texto().into_owned())
    })
}

// ───────────────────────────── para os testes ─────────────────────────────

/// O que um texto dá por cada um dos três caminhos do avaliador: o texto, a verdade, o
/// valor com o tipo, e as chaves lidas.
pub fn prova(texto: &str, ctx: &crate::ContextMap) -> (String, bool, String, crate::eval::Deps) {
    crate::eval::prova(texto, ctx)
}

/// Recomeça os contadores de nó e de versão, para dois motores montados um depois do outro
/// darem árvores comparáveis campo a campo. Só com um motor por vez no processo.
pub fn zera_contadores() {
    use std::sync::atomic::Ordering::Relaxed;
    // Os embutidos são parseados uma vez por processo: os ids deles ficam embaixo.
    for c in crate::builtins::builtin_aliases() {
        crate::builtins::template(c.name());
    }
    crate::parser::NEXT_NODE_ID.store(1_000_000, Relaxed);
    crate::ctx_types::PROXIMA_VERSAO.store(1, Relaxed);
}
