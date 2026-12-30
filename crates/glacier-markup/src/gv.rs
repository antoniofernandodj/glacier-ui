//! `.gv` — o markup de blocos do Glacier.
//!
//! A sintaxe está descrita no `AGENTS.md` dos projetos gerados. O motor não interpreta o texto do
//! `.gv` diretamente: [`desugar`] o traduz para o XML que o parser
//! (`UiNode::parse_xml_with_source`) consome, e é esse XML — um formato
//! **interno**, que ninguém escreve à mão — que alimenta `eval`, builtins e
//! diagnósticos. Eles não sabem que o `.gv` existe.
//!
//! **Cada linha do `.gv` emite na mesma linha do XML.** É o truque do
//! `protect_style_bodies`: o `line` que o roxmltree reporta passa a ser o do
//! arquivo que o autor escreveu. A coluna não é preservada (o XML gerado não
//! tem a mesma largura), então o erro aponta a linha certa e a coluna só serve
//! de dica. Na prática isso sai de graça por construção: o emissor só avança
//! no número de linha ([`Out::at`]), nunca recua, e cada token é posto na
//! linha em que a fonte o tinha.
//!
//! O pipeline é `texto → AST ([`Node`]) → XML`. A AST existe porque a tag abre
//! antes de os atributos acabarem: o emissor precisa de cada nó inteiro (com o
//! texto e as linhas) para escrever abertura, corpo e fechamento.

use crate::error::{Diagnostic, GlacierError, Result};
use crate::texto;
use crate::tipos::{Escrita, Leitor, Tabela, Tipo};
use crate::viewmodel::Leitura;
use std::sync::Arc;

/// A extensão do markup de blocos.
pub const EXTENSAO: &str = "gv";

/// Ações embutidas que o motor despacha em Rust pelo prefixo `nome:arg`
/// (`src/lib.rs`, `dispatch`). Na forma de chamada (`textarea_end("log")`) elas
/// viram `nome:arg`, e não a chamada JSON de um handler Luau.
pub const ACOES_EMBUTIDAS_COM_PREFIXO: &[&str] = &[
    "textarea_end",
    "textarea_top",
    "clipboard",
    "open",
    "audio",
    "video",
    "whatsthis",
];

/// Os prefixos de ação que são do **motor**, não de um handler do app
/// (`window.minimize()`, `"clipboard:k"`, `field("x")`).
pub const ACOES_DO_MOTOR: &[&str] = &[
    "clipboard",
    "open",
    "window",
    "style",
    "dialog",
    "app",
    "tray",
    "notifications",
    "audio",
    "video",
    "field",
    "whatsthis",
    "textarea_end",
    "textarea_top",
];

/// Se `path` é um template `.gv`.
pub fn eh_gv(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(EXTENSAO))
}

/// Dessugara o texto de um `Template::Inline`: o mesmo
/// `.gv`, só que embutido no binário.
pub fn desugar_inline(src: &str) -> Result<String> {
    desugar(src).map_err(|d| GlacierError::Xml(Box::new(d.with_source(src))))
}

/// Dessugara um `.gv` para o XML interno equivalente, linha por linha.
// O `Diagnostic` é grande (posição, trecho, dica), e o clippy pede um `Box`.
// Não compensa: isto roda uma vez por arquivo, não num laço quente, e trocar o
// tipo do erro quebraria a API pública.
#[allow(clippy::result_large_err)]
pub fn desugar(src: &str) -> std::result::Result<String, Diagnostic> {
    desugar_with(src, true)
}

/// O [`desugar`] do compilador das telas: não há onde ler um `.vm.luau`, então um
/// `viewmodel` fica como está, e as formas antigas passam.
pub fn desugar_para_compilar(src: &str) -> std::result::Result<String, Diagnostic> {
    let mut p = Parser::new(src).com_leitura(Arc::new(crate::viewmodel::SoTexto));
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    let mut out = Out::default();
    for n in &nodes {
        out.node(n);
    }
    Ok(out.buf)
}

/// Como [`desugar`], mas **sem interpolação**: `@nome` e `@{nome}` ficam como estão.
/// É o dessugar de um `.gv` que chega como dado — o texto de um artigo vindo do
/// banco, num `prose(syntax = gv, content = "…")` —, em que `a@b.com` é um e-mail, e
/// não uma ligação a uma chave do contexto.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn desugar_literal(src: &str) -> std::result::Result<String, Diagnostic> {
    let mut p = Parser::new(src);
    p.literal = true;
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    let mut out = Out::default();
    for n in &nodes {
        out.node(n);
    }
    Ok(out.buf)
}

/// Como [`desugar`], mas com `strict = false` aceita uma ligação sem o `:`
/// (`value = chave`), que é como os `.gv` eram escritos antes da marca. Existe
/// para as ferramentas de migração; o motor usa sempre [`desugar`].
#[allow(clippy::result_large_err)] // ver `desugar`
/// [`desugar`] de um arquivo: o mesmo resultado, e as formas depreciadas que ele
/// usa avisadas no `stderr` — uma linha por forma, com a primeira ocorrência e
/// quantas mais há no arquivo (o `glacier fmt --migrate` reescreve todas).
pub fn desugar_em(src: &str, file: &str) -> std::result::Result<String, Diagnostic> {
    desugar_em_com(src, file, formas_antigas_erro(), None)
}

/// [`desugar_em`] com a fonte de onde ler um `.vm.luau`. É o caminho de
/// `crate::asset_source::read_markup` — o único lugar em que um `.gv` tem arquivo
/// ao lado dele, e portanto o único onde um `viewmodel(src = …)` pode ser lido.
/// Sem isto, a declaração é erro (ver [`crate::viewmodel::SemLeitura`]).
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn desugar_em_lendo(
    src: &str,
    file: &str,
    leitura: Arc<dyn Leitura>,
) -> std::result::Result<String, Diagnostic> {
    desugar_em_com(src, file, formas_antigas_erro(), Some(leitura))
}

/// [`desugar_em`] com a decisão sobre as formas antigas explícita (os testes não
/// mexem no estado global).
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn desugar_em_com(
    src: &str,
    file: &str,
    antigas_sao_erro: bool,
    leitura: Option<Arc<dyn Leitura>>,
) -> std::result::Result<String, Diagnostic> {
    let mut p = match leitura {
        Some(l) => Parser::new(src).com_leitura(l),
        None => Parser::new(src),
    };
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    // Frente 10, a `feat!`: num arquivo `.gv`, a forma antiga é erro de parse.
    if antigas_sao_erro
        && let Some((linha, _, msg)) = p
            .avisos
            .iter()
            .find(|(_, forma, _)| !FORMAS_SO_AVISADAS.contains(forma))
    {
        return Err(Error {
            line: *linha,
            col: 1,
            msg: msg.replace("está depreciado", "não é mais aceito"),
            hint: Some(
                "`glacier fmt --migrate` reescreve todas as formas antigas; para carregar enquanto migra, `GLACIER_FORMAS_ANTIGAS=aviso` (ou `glacier_ui::gv::set_formas_antigas_erro(false)`)",
            ),
        }
        .into_diagnostic());
    }
    let mut out = Out::default();
    for n in &nodes {
        out.node(n);
    }
    let mut vistas: Vec<(&'static str, u32, &'static str, usize)> = Vec::new();
    for (linha, forma, msg) in &p.avisos {
        match vistas.iter_mut().find(|v| v.0 == *forma) {
            Some(v) => v.3 += 1,
            None => vistas.push((forma, *linha, msg, 0)),
        }
    }
    for (_, linha, msg, mais) in vistas {
        let resto = if mais > 0 {
            format!(" (e mais {mais} neste arquivo)")
        } else {
            String::new()
        };
        eprintln!("glacier-ui: {file}:{linha}: {msg}{resto} — `glacier fmt --migrate` reescreve");
    }
    Ok(out.buf)
}

/// As formas antigas que continuam só **avisadas** depois da `feat!` da Frente 10:
/// `@x == "true"` é uma expressão válida (compara texto) — o `check` aponta, e só o
/// tipo da chave diz se é engano.
///
/// `on_x = "audio:play:x"` (um embutido do motor com alvo, entre aspas) também:
/// o `fmt --migrate` o deixa como está de propósito (o sufixo é alvo, não método).
pub const FORMAS_SO_AVISADAS: &[&str] = &["bool-como-texto", "acao-embutida"];

/// 0 = ainda não decidido (lê `GLACIER_FORMAS_ANTIGAS`), 1 = erro, 2 = aviso.
static FORMAS_ANTIGAS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Desde a 0.171 (a `feat!` da Frente 10 do `TODO.md`), as formas antigas do `.gv`
/// — `on_x = nome` sem parênteses, `:attr = nome`, `class:x = …`, `{x|padrão}`,
/// `template(if/:for_each)`, `equals =` & cia. e a expressão composta sem `:` — são
/// **erro de parse** num arquivo `.gv`. `set_formas_antigas_erro(false)` (ou a
/// variável `GLACIER_FORMAS_ANTIGAS=aviso`) volta ao aviso, para carregar um app
/// enquanto o `glacier fmt --migrate` não passou nele. Os templates embutidos em
/// Rust (`Template::Inline`) não passam por aqui.
pub fn set_formas_antigas_erro(erro: bool) {
    FORMAS_ANTIGAS.store(
        if erro { 1 } else { 2 },
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// Ver [`set_formas_antigas_erro`].
pub fn formas_antigas_erro() -> bool {
    use std::sync::atomic::Ordering;
    match FORMAS_ANTIGAS.load(Ordering::Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let aviso = std::env::var("GLACIER_FORMAS_ANTIGAS")
                .is_ok_and(|v| matches!(v.trim(), "aviso" | "warn" | "0"));
            FORMAS_ANTIGAS.store(if aviso { 2 } else { 1 }, Ordering::Relaxed);
            !aviso
        }
    }
}

/// O corpo de `script` de um `.gv` (o Luau da tela ou do componente), vazio
/// quando não há. É o que o `glacier check` lê para conferir os handlers contra
/// as ações do template (Frente 6 do `TODO.md`).
pub fn script_do_gv(src: &str) -> String {
    match desugar(src) {
        Ok(xml) => texto::strip_script(&xml).1.unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// Um nome que um `.gv` declara no escopo de um componente ou de um laço — o que
/// o aviso de sombra do `glacier check` confere (Frente 11 do `TODO.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct NomeDeclarado {
    pub nome: String,
    pub linha: u32,
    pub tipo: TipoDeNome,
    /// `prop(name = x, shadow = true)`: a sombra é intencional.
    pub sombra_ok: bool,
    /// O que o nome esconde **dentro do arquivo** (a variável de um `each` de
    /// fora, uma prop do componente), já descrito para a mensagem.
    pub esconde: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeNome {
    Prop,
    Estado,
    Each,
    Computed,
}

/// Os nomes declarados por um `.gv` — props, `state` e variáveis de `each` — com
/// o que cada um esconde no próprio arquivo. Lido da árvore do parser: um `each`
/// dentro de outro, ou dentro de um componente com prop do mesmo nome, é sombra.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn nomes_declarados(src: &str) -> std::result::Result<Vec<NomeDeclarado>, Diagnostic> {
    nomes_com(Parser::new(src).com_leitura(Arc::new(crate::viewmodel::SoTexto)))
}

/// [`nomes_declarados`] de um `.gv` lido por `leitura`: o `state` e os `computed` do
/// ViewModel dele entram como nomes do componente.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn nomes_declarados_com(
    src: &str,
    leitura: Arc<dyn Leitura>,
) -> std::result::Result<Vec<NomeDeclarado>, Diagnostic> {
    nomes_com(Parser::new(src).com_leitura(leitura))
}

#[allow(clippy::result_large_err)] // ver `desugar`
pub fn nomes_com(mut p: Parser) -> std::result::Result<Vec<NomeDeclarado>, Diagnostic> {
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    let mut out = Vec::new();
    let mut escopo: Vec<(String, String)> = Vec::new();
    nomes_em(&nodes, &mut escopo, &mut out);
    Ok(out)
}

pub fn attr_de<'a>(n: &'a Node, nome: &str) -> Option<&'a str> {
    n.attrs
        .iter()
        .find(|a| a.name == nome)
        .map(|a| a.value.as_str())
}

pub fn nomes_em(nodes: &[Node], escopo: &mut Vec<(String, String)>, out: &mut Vec<NomeDeclarado>) {
    for n in nodes {
        let base = escopo.len();
        if n.tag == "component" {
            let comp = attr_de(n, "name").unwrap_or("?").to_string();
            for props in n.children.iter().filter(|c| c.tag == "props") {
                for pr in props.children.iter().filter(|c| c.tag == "prop") {
                    let Some(nome) = attr_de(pr, "name").filter(|x| !x.is_empty()) else {
                        continue;
                    };
                    let estado = attr_de(pr, "estado").is_some() || attr_de(pr, "state").is_some();
                    let sombra_ok = matches!(
                        attr_de(pr, "shadow").or(attr_de(pr, "sombra")),
                        Some("true" | "1" | "")
                    );
                    out.push(NomeDeclarado {
                        nome: nome.to_string(),
                        linha: pr.line,
                        tipo: if estado {
                            TipoDeNome::Estado
                        } else {
                            TipoDeNome::Prop
                        },
                        sombra_ok,
                        esconde: None,
                    });
                    let o_que = if estado { "o estado" } else { "a prop" };
                    escopo.push((
                        nome.to_string(),
                        format!("{o_que} `{nome}` do componente `{comp}`"),
                    ));
                }
            }
        }
        for bloco in n.children.iter().filter(|c| c.tag == "computed") {
            for d in &bloco.children {
                let Some(nome) = attr_de(d, "name") else {
                    continue;
                };
                out.push(NomeDeclarado {
                    nome: nome.to_string(),
                    linha: d.line,
                    tipo: TipoDeNome::Computed,
                    sombra_ok: false,
                    esconde: None,
                });
                escopo.push((
                    nome.to_string(),
                    format!("o computed `{nome}` da linha {}", d.line),
                ));
            }
        }
        let laco = n.tag == "foreach" || attr_de(n, ":for_each").is_some();
        if laco && let Some(var) = attr_de(n, "var").filter(|v| !v.is_empty()) {
            let esconde = escopo
                .iter()
                .rev()
                .find(|(k, _)| k == var)
                .map(|(_, d)| d.clone());
            out.push(NomeDeclarado {
                nome: var.to_string(),
                linha: n.line,
                tipo: TipoDeNome::Each,
                sombra_ok: false,
                esconde,
            });
            escopo.push((
                var.to_string(),
                format!("a variável `{var}` do `each` da linha {}", n.line),
            ));
        }
        nomes_em(&n.children, escopo, out);
        escopo.truncate(base);
    }
}

/// As leituras de um `.gv` em `caminho` que não têm dono: `(linha, chave)` de toda
/// chave que uma expressão (`@x`, `{x}`, um argumento de `t(…)`) lê e que nenhum
/// nome em escopo declara — prop, `state`, `computed`, campo do ViewModel (store
/// incluído) ou variável de `each`. É o que cai no `ctx` global. Para o
/// `glacier check --sem-ctx`.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn leituras_sem_dono_com(
    src: &str,
    leitura: Arc<dyn Leitura>,
) -> std::result::Result<Vec<(u32, String)>, Diagnostic> {
    let mut p = Parser::new(src).com_leitura(leitura);
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    let mut out = Vec::new();
    let mut escopo: Vec<String> = Vec::new();
    sem_dono_em(&nodes, &mut escopo, &mut out);
    Ok(out)
}

/// (nome, é estado, tipo raso).
pub type AnotadoRaso = (String, bool, Option<crate::tipos::TipoProp>);

/// Os `nome: T` de `props` e `state` de um `.gv`. Vazio se não parseia.
pub fn anotados_rasos(src: &str) -> Vec<AnotadoRaso> {
    let mut p = Parser::new(src).com_leitura(Arc::new(crate::viewmodel::SoTexto));
    let Ok(nodes) = p.file() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    pub fn anda(nodes: &[Node], anotados: &[Anotado], out: &mut Vec<AnotadoRaso>) {
        for n in nodes {
            if n.tag == "prop"
                && let Some(nome) = attr_de(n, "name")
                && anotados.iter().any(|a| a.linha == n.line && a.nome == nome)
            {
                out.push((
                    nome.to_string(),
                    attr_de(n, "estado").is_some(),
                    attr_de(n, "type").and_then(crate::tipos::TipoProp::parse),
                ));
            }
            anda(&n.children, anotados, out);
        }
    }
    anda(&nodes, &p.anotados, &mut out);
    out
}

/// Os trechos `{…}` de um valor já interpolado, respeitando aspas.
pub fn trechos_de_expressao(valor: &str) -> Vec<String> {
    let cs: Vec<char> = valor.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] != '{' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut aspas: Option<char> = None;
        while j < cs.len() {
            match (aspas, cs[j]) {
                (None, '}') => break,
                (None, q @ ('"' | '\'')) => aspas = Some(q),
                (Some(q), c) if c == q => aspas = None,
                _ => {}
            }
            j += 1;
        }
        if j < cs.len() {
            out.push(cs[i + 1..j].iter().collect());
        }
        i = j + 1;
    }
    out
}

pub fn sem_dono_em(nodes: &[Node], escopo: &mut Vec<String>, out: &mut Vec<(u32, String)>) {
    // O que não é expressão: CSS, script, e os atributos de declaração.
    const SEM_EXPRESSAO: &[&str] = &["style", "script", "link"];
    const ATTRS_DE_DECLARACAO: &[&str] = &["default", "__chave", "name", "var", "src", "type"];
    for n in nodes {
        if SEM_EXPRESSAO.contains(&n.tag.as_str()) {
            continue;
        }
        let base = escopo.len();
        if n.tag == "component" {
            for props in n.children.iter().filter(|c| c.tag == "props") {
                for pr in props.children.iter().filter(|c| c.tag == "prop") {
                    if let Some(nome) = attr_de(pr, "name").filter(|x| !x.is_empty()) {
                        escopo.push(nome.to_string());
                    }
                }
            }
        }
        for bloco in n.children.iter().filter(|c| c.tag == "computed") {
            for d in &bloco.children {
                if let Some(nome) = attr_de(d, "name") {
                    escopo.push(nome.to_string());
                }
            }
        }
        // `scope = parent`: o dono do que o componente lê sem declarar é quem o
        // chama, e isso não se resolve olhando só este arquivo.
        let do_pai = n.children.iter().filter(|c| c.tag == "props").any(|p| {
            p.children
                .iter()
                .any(|pr| attr_de(pr, "name") == Some(PROP_ESCOPO_DO_PAI))
        });
        if n.tag == "component" && do_pai {
            continue;
        }
        // `each`, `tableview`, `list`…: todo nó com `var` dá nome ao item — dos
        // filhos e, no `each = @lista as v` como atributo, dos outros atributos
        // do próprio nó.
        if n.tag != "prop"
            && let Some(var) = attr_de(n, "var").filter(|v| !v.is_empty())
        {
            escopo.push(var.to_string());
        }
        let mut valores: Vec<(&str, u32)> = n
            .attrs
            .iter()
            .filter(|a| !(n.tag == "prop" && ATTRS_DE_DECLARACAO.contains(&a.name.as_str())))
            .filter(|a| a.name != "var" && a.name != "__chave")
            .map(|a| (a.value.as_str(), a.line))
            .collect();
        if let Some(t) = &n.text {
            valores.push((t.value.as_str(), t.line));
        }
        // A lista do `each` é lida fora do laço; a variável só vale dentro.
        for (valor, linha) in valores {
            for trecho in trechos_de_expressao(valor) {
                let Ok(e) = crate::expr::parse(&trecho) else {
                    continue;
                };
                let mut lidas = Vec::new();
                crate::expr::chaves_lidas(&e, &mut lidas);
                for k in lidas {
                    let raiz = k.split('.').next().unwrap_or(&k);
                    // `__…` é do dessugar; `glacier_…` o motor escreve (o estado da
                    // janela, por exemplo), e `media.…`/`container.…` também.
                    let medida = matches!(raiz, "media" | "container") && k.contains('.');
                    let interna = medida
                        || raiz.starts_with("__")
                        || raiz.starts_with("glacier_")
                        || k.starts_with(PREFIXO_ESTADO);
                    if !interna && !escopo.iter().any(|d| d == raiz) {
                        out.push((linha, k));
                    }
                }
            }
        }
        sem_dono_em(&n.children, escopo, out);
        escopo.truncate(base);
    }
}

/// As formas depreciadas de um `.gv`: (linha, mensagem), na ordem do arquivo. É o
/// que o `glacier check` lista.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn formas_depreciadas(src: &str) -> std::result::Result<Vec<(u32, &'static str)>, Diagnostic> {
    avisos_de(Parser::new(src).com_leitura(Arc::new(crate::viewmodel::SoTexto)))
}

/// [`formas_depreciadas`] com o `.vm.luau` lido por `leitura`: um módulo
/// ausente ou inválido e um `::value` num `computed` aparecem aqui.
#[allow(clippy::result_large_err)] // ver `desugar`
pub fn formas_depreciadas_com(
    src: &str,
    leitura: Arc<dyn Leitura>,
) -> std::result::Result<Vec<(u32, &'static str)>, Diagnostic> {
    avisos_de(Parser::new(src).com_leitura(leitura))
}

#[allow(clippy::result_large_err)] // ver `desugar`
pub fn avisos_de(mut p: Parser) -> std::result::Result<Vec<(u32, &'static str)>, Diagnostic> {
    p.file().map_err(|e| e.into_diagnostic())?;
    Ok(p.avisos.into_iter().map(|(l, _, m)| (l, m)).collect())
}

#[allow(clippy::result_large_err)] // ver `desugar`
pub fn desugar_with(src: &str, strict: bool) -> std::result::Result<String, Diagnostic> {
    let mut p = Parser::new(src);
    p.strict = strict;
    let nodes = p.file().map_err(|e| e.into_diagnostic())?;
    let mut out = Out::default();
    for n in &nodes {
        out.node(n);
    }
    Ok(out.buf)
}

// ───────────────────────────── AST ─────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct Attr {
    pub name: String,
    /// Já interpolado (`@x` → `{x}`), ainda sem escape de XML.
    pub value: String,
    pub line: u32,
}

#[derive(Debug, Clone)]
pub struct Text {
    pub value: String,
    pub line: u32,
}

/// Qualquer coisa que vira uma tag: um elemento, um `if`/`else`, um `each`.
#[derive(Debug, Clone)]
pub struct Node {
    pub tag: String,
    pub attrs: Vec<Attr>,
    pub text: Option<Text>,
    pub children: Vec<Node>,
    pub line: u32,
    pub end_line: u32,
}

// ──────────────────────────── erro ─────────────────────────────

#[derive(Debug)]
pub struct Error {
    pub line: u32,
    pub col: u32,
    pub msg: String,
    pub hint: Option<&'static str>,
}

impl Error {
    pub fn into_diagnostic(self) -> Diagnostic {
        let d = Diagnostic::new(self.line, self.col, self.msg);
        match self.hint {
            Some(h) => d.with_hint(h),
            None => d,
        }
    }
}

pub type Res<T> = std::result::Result<T, Error>;

// ─────────────────────────── o parser ──────────────────────────

pub struct Parser {
    pub chars: Vec<char>,
    pub pos: usize,
    pub line: u32,
    /// Índice em `chars` do início da linha atual, para a coluna.
    pub line_start: usize,
    /// Recusa uma ligação sem o `:` (ver `check_bindings`).
    pub strict: bool,
    /// As tags cujo bloco está aberto: o pai de quem está sendo lido.
    pub open: Vec<String>,
    /// Não interpola: `@nome` fica como está. Para um `.gv` que vem de **dado**
    /// (ver [`desugar_literal`]), onde um `@` é o de um e-mail, não uma ligação.
    pub literal: bool,
    /// As formas depreciadas encontradas: (linha, chave da forma, mensagem).
    /// [`desugar_em`] as imprime, uma por forma e por arquivo.
    pub avisos: Vec<(u32, &'static str, &'static str)>,
    /// As linhas em que um `:for_each` foi GERADO pelo `each = @x as v` — a forma
    /// nova, que não pode ser avisada como a antiga que ela produz.
    pub for_each_gerado: Vec<u32>,
    /// Os atributos do elemento corrente escritos com um `:` de expressão
    /// (`:disabled = @a && @b`, Frente 10): são escolha de quem escreveu, e o
    /// `check_bindings` não pode pedir o `:` de ligação neles.
    pub uma_via: Vec<String>,
    /// De onde se lê um `.vm.luau` quando o arquivo declara um ViewModel. Padrão
    /// [`crate::viewmodel::SemLeitura`]: um `viewmodel` num `.gv` que não veio de
    /// arquivo é erro, e não estado vazio. É campo (e não parâmetro de `file()`)
    /// porque o desenho do ViewModel não mudou nada do resto da gramática — só
    /// precisou de uma janela para o mundo dos arquivos, que o `desugar` não tinha.
    pub leitura: Arc<dyn Leitura>,
    /// `(linha, atributo)` das ações escritas na forma de chamada — o aviso de
    /// ação nua olha o valor interno, que num embutido perde os parênteses.
    pub chamadas: Vec<(u32, String)>,
    /// Os `type X = …` do arquivo.
    pub tipos: Vec<TipoDoArquivo>,
    /// Os `nome: T` de `props` e `state`. A árvore só leva o tipo raso deles.
    pub anotados: Vec<Anotado>,
    /// Os `match`, que na árvore já são uma cadeia de `if`.
    pub casos: Vec<Casos>,
}

/// Um `type X = …` (ou `type X from "…"`) de um `.gv`.
#[derive(Debug, Clone)]
pub struct TipoDoArquivo {
    pub nome: String,
    pub linha: u32,
    pub origem: OrigemDoTipo,
}

#[derive(Debug, Clone)]
pub enum OrigemDoTipo {
    Aqui(Tipo),
    /// O caminho do módulo Luau, como escrito.
    Modulo(String),
}

/// Um `nome: T` de `props` ou `state`.
#[derive(Debug, Clone)]
pub struct Anotado {
    pub nome: String,
    pub linha: u32,
    pub tipo: Tipo,
}

/// Um `match`: o que o `glacier check` precisa para dizer que falta um caso.
#[derive(Debug, Clone)]
pub struct Casos {
    pub linha: u32,
    /// O primeiro ramo na árvore: a linha e a condição dele.
    pub primeiro: (u32, String),
    pub sujeito: String,
    pub literais: Vec<crate::expr::Valor>,
    pub senao: bool,
}

/// O que pode vir dentro de um bloco: um filho — ou uma cadeia
/// `if`/`else if`/`else`, que rende vários nós irmãos.
pub struct Item(Vec<Node>);

impl Parser {
    pub fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            line_start: 0,
            strict: true,
            open: Vec::new(),
            literal: false,
            avisos: Vec::new(),
            chamadas: Vec::new(),
            tipos: Vec::new(),
            anotados: Vec::new(),
            casos: Vec::new(),
            for_each_gerado: Vec::new(),
            uma_via: Vec::new(),
            leitura: Arc::new(crate::viewmodel::SemLeitura),
        }
    }

    /// O parser de um `.gv` que VEIO de arquivo: é o que dá a ele um ViewModel.
    pub fn com_leitura(mut self, leitura: Arc<dyn Leitura>) -> Self {
        self.leitura = leitura;
        self
    }

    pub fn interpola(&self, raw: &str) -> String {
        if self.literal {
            raw.to_string()
        } else {
            interpolate(raw)
        }
    }

    // — baixo nível —

    pub fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    pub fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    pub fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.line_start = self.pos;
        }
        Some(c)
    }

    pub fn starts_with(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.peek_at(i) == Some(c))
    }

    pub fn err<T>(&self, msg: impl Into<String>) -> Res<T> {
        Err(Error {
            line: self.line,
            col: (self.pos - self.line_start + 1) as u32,
            msg: msg.into(),
            hint: None,
        })
    }

    pub fn err_hint<T>(&self, msg: impl Into<String>, hint: &'static str) -> Res<T> {
        Err(Error {
            hint: Some(hint),
            ..self.err::<()>(msg).unwrap_err()
        })
    }

    /// Espaço e comentários (`//` e `/* … */`). A quebra de linha não significa
    /// nada (regra 1), então aqui ela é só contada.
    pub fn skip_ws(&mut self) -> Res<()> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('/') if self.peek_at(1) == Some('/') => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                Some('/') if self.peek_at(1) == Some('*') => {
                    let (line, col) = (self.line, self.pos - self.line_start + 1);
                    self.bump();
                    self.bump();
                    loop {
                        if self.starts_with("*/") {
                            self.bump();
                            self.bump();
                            break;
                        }
                        if self.bump().is_none() {
                            return Err(Error {
                                line,
                                col: col as u32,
                                msg: "comentário `/*` nunca fechado".into(),
                                hint: None,
                            });
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    pub fn is_ident(c: char) -> bool {
        c.is_alphanumeric() || c == '_' || c == '-'
    }

    pub fn ident(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek().filter(|&c| Self::is_ident(c)) {
            s.push(c);
            self.bump();
        }
        s
    }

    /// Salva/restaura a posição, para o `else` que pode não vir.
    pub fn mark(&self) -> (usize, u32, usize) {
        (self.pos, self.line, self.line_start)
    }

    pub fn reset(&mut self, m: (usize, u32, usize)) {
        (self.pos, self.line, self.line_start) = m;
    }

    // — gramática —

    pub fn file(&mut self) -> Res<Vec<Node>> {
        let mut out = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => {
                    self.anota_raso(&mut out);
                    // O ViewModel antes de tudo que lê o contrato: é ele que põe os
                    // nomes de `state` no `props`, e `fundir_estado`/`vincular_estado`
                    // passam a tratá-los como qualquer estado do arquivo.
                    let vm = materializar_viewmodel(&mut out, &*self.leitura)?;
                    injetar_can(&mut out, &vm.can, None);
                    fundir_estado(&mut out);
                    conferir_vinculo_de_derivado(&out, &vm.derivados)?;
                    vincular_estado(&mut out);
                    herdar_escopo(&mut out)?;
                    chave_do_each_curto(&mut out);
                    conferir_computed(&out, &mut Vec::new())?;
                    check_else_positions(&out)?;
                    return Ok(out);
                }
                Some('}') => return self.err("`}` sem um `{` que o abra"),
                _ => {}
            }
            if self.type_a_vista()? {
                self.tipo_do_arquivo()?;
                continue;
            }
            out.extend(self.item()?.0);
        }
    }

    /// O corpo de um `{ … }`: só filhos. Consome até o `}` e devolve a linha dele.
    pub fn block(&mut self) -> Res<(Vec<Node>, u32)> {
        let (open_line, open_col) = (self.line, (self.pos - self.line_start + 1) as u32);
        self.bump(); // `{`
        let mut children = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => {
                    return Err(Error {
                        line: open_line,
                        col: open_col,
                        msg: "este `{` nunca é fechado".into(),
                        hint: None,
                    });
                }
                Some('}') => {
                    let end = self.line;
                    self.bump();
                    fundir_estado(&mut children);
                    check_else_positions(&children)?;
                    return Ok((children, end));
                }
                Some('"') => {
                    return self.err_hint(
                        "texto solto dentro das chaves",
                        "o texto vai logo depois da tag: `text(class = nota) \"oi\"`",
                    );
                }
                _ => children.extend(self.item()?.0),
            }
        }
    }

    /// Os atributos de `( nome = valor, … )`, com o `(` sob o cursor. Devolve
    /// também a linha do `)`. A vírgula separa; a última é opcional; a quebra
    /// de linha não significa nada.
    pub fn attrs(&mut self, tag: &str) -> Res<(Vec<Attr>, u32)> {
        let (open_line, open_col) = (self.line, (self.pos - self.line_start + 1) as u32);
        self.bump(); // `(`
        self.uma_via.clear();
        let mut attrs = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => {
                    return Err(Error {
                        line: open_line,
                        col: open_col,
                        msg: "este `(` nunca é fechado".into(),
                        hint: None,
                    });
                }
                Some(')') => {
                    let end = self.line;
                    self.bump();
                    return Ok((attrs, end));
                }
                Some(c) if Self::is_ident(c) || c == ':' || c == '"' => {}
                // Expressão sem nome, primeira da lista: `text(@max ? "a" : "b")`.
                Some('@' | '!' | '(' | '[') if attrs.is_empty() && posicional(tag).is_some() => {}
                Some(c) => {
                    return self.err_hint(
                        format!("não esperava `{c}` na lista de atributos"),
                        "um atributo é `nome = valor`, separados por vírgula",
                    );
                }
            }
            let line = self.line;
            // Expressão sem nome, **primeira** da lista: `text(@a ? "x" : "y")`,
            // `button(t("comum.salvar"), …)`. Vale como o texto da tag (`content`
            // num `text`, `text` num `button`), como a string sem nome abaixo.
            let funcao_posicional = attrs.is_empty()
                && crate::expr::FUNCOES
                    .iter()
                    .any(|f| self.starts_with(f) && self.peek_at(f.chars().count()) == Some('('));
            if let Some(nome) = posicional(tag)
                && attrs.is_empty()
                && (matches!(self.peek(), Some('@' | '!' | '(' | '[')) || funcao_posicional)
            {
                let value = match self.expression_value(nome, tag)? {
                    Some(v) => v,
                    None => self.value()?,
                };
                attrs.push(Attr {
                    name: nome.to_string(),
                    value,
                    line,
                });
                self.skip_ws()?;
                match self.peek() {
                    Some(',') => {
                        self.bump();
                    }
                    Some(')') => {}
                    _ => {
                        return self.err_hint(
                            "esperava `,` ou `)` depois do texto",
                            "os demais atributos vêm depois de uma vírgula: `text(@a ? \"x\" : \"y\", class = c)`",
                        );
                    }
                }
                continue;
            }
            // Texto sem nome, **primeiro** da lista: `b("negrito")`,
            // `a("o site", href = "…")`. Vale como `content` nas tags de texto
            // (ver `posicional`); é o que `content = "…"` diria, mais curto.
            if self.peek() == Some('"') || self.starts_with("l\"\"\"") {
                let Some(nome) = posicional(tag) else {
                    return self.err_hint(
                        format!("`{tag}` não aceita texto sem nome"),
                        "um atributo é `nome = valor`; o texto sem nome só vale nas tags que carregam texto (`text`, `b`, `i`, `a`, `span`…); `prose` e `p` só têm filhos",
                    );
                };
                if !attrs.is_empty() {
                    return self.err_hint(
                        "o texto sem nome vem primeiro na lista",
                        "o texto vai antes dos atributos: `tag(\"texto\", outro = valor)`",
                    );
                }
                let value = self.value()?;
                attrs.push(Attr {
                    name: nome.to_string(),
                    value,
                    line,
                });
                self.skip_ws()?;
                match self.peek() {
                    Some(',') => {
                        self.bump();
                    }
                    Some(')') => {}
                    _ => {
                        return self.err_hint(
                            "esperava `,` ou `)` depois do texto",
                            "os demais atributos vêm depois de uma vírgula: `a(\"o site\", href = x)`",
                        );
                    }
                }
                continue;
            }
            // Dois pontos antes do nome decidem o que o valor É (Frente 10 do
            // `TODO.md`): `::attr = @x` é o vínculo nos dois sentidos (a chave),
            // `:attr = expr` é o atributo recebendo uma expressão numa via. A
            // forma antiga — `:attr = nome`, o nome nu — continua valendo e é
            // avisada; o `glacier fmt --migrate` a troca pela nova.
            let dois = self.peek() == Some(':');
            let mut dos_sentidos = false;
            if dois {
                self.bump();
                dos_sentidos = self.peek() == Some(':');
                if dos_sentidos {
                    self.bump();
                }
            }
            let name = self.ident();
            // A classe condicional: `:class.nome = expr` (a forma) e
            // `class:nome = expr` (a de antes, depreciada). Juntada ao `class` no
            // fim do elemento (ver `merge_class_directives`).
            let classe = if name == "class" && matches!(self.peek(), Some(':') | Some('.')) {
                let sep = self.peek().unwrap();
                if sep == ':' && !dois {
                    self.avisos.push((
                        line,
                        "class-diretiva",
                        "`class:nome = expr` está depreciado — a classe condicional é `:class.nome = expr`",
                    ));
                } else if sep == '.' && !dois {
                    self.bump(); // o `.` de `:class.` só faz sentido depois do `:`
                    return self.err_hint(
                        "`class.nome` precisa do `:` antes: `:class.nome = expr`",
                        "a classe condicional é `:class.ativa = @view == @alvo`",
                    );
                }
                if sep == ':' && dois {
                    return self.err_hint(
                        "`:class:nome` não existe",
                        "a classe condicional é `:class.nome = expr`",
                    );
                }
                self.bump();
                let classe = self.ident();
                if classe.is_empty() {
                    return self.err_hint(
                        "esperava o nome da classe",
                        "class:nav-item--active = @view == @target",
                    );
                }
                Some(classe)
            } else {
                None
            };
            if let Some(classe) = classe {
                self.skip_ws()?;
                if self.peek() != Some('=') {
                    return self.err_hint(
                        format!("esperava `=` depois da classe `{classe}`"),
                        "a classe condicional leva a condição: `class:nome = @expr`",
                    );
                }
                self.bump();
                self.skip_ws()?;
                let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
                let raw = self.expression_source(&[',', ')'])?;
                let src = raw.trim().to_string();
                if let Err(e) = crate::expr::parse(&src) {
                    return Err(Error {
                        line: l0,
                        col: c0 + e.pos as u32,
                        msg: format!("condição inválida em `class:{classe}`: {}", e.msg),
                        hint: Some("class:nome = @a && !@b"),
                    });
                }
                attrs.push(Attr {
                    name: format!("class:{classe}"),
                    value: src,
                    line,
                });
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            // `each = @lista as v` — o laço na forma curta, num nó só (o par do
            // bloco `each @lista as v { … }`). Vira o `:for_each`/`var` de sempre.
            if !dois && name == "each" {
                self.skip_ws()?;
                if self.peek() != Some('=') {
                    return self.err_hint("esperava `=` depois de `each`", "each = @lista as item");
                }
                self.bump();
                self.skip_ws()?;
                let lista = match self.operand()? {
                    Operand::Ref(n) => n,
                    Operand::Lit => {
                        return self.err_hint(
                            "`each =` quer uma `@lista`",
                            "PickerRow(each = @servicos as s, title = @s.name)",
                        );
                    }
                };
                self.skip_ws()?;
                if !self.word_is("as") {
                    return self.err_hint("esperava `as` depois da lista", "each = @lista as item");
                }
                self.ident();
                self.skip_ws()?;
                let var = self.ident();
                if var.is_empty() {
                    return self.err("esperava o nome da variável depois do `as`");
                }
                self.for_each_gerado.push(line);
                attrs.push(Attr {
                    name: ":for_each".into(),
                    value: lista,
                    line,
                });
                attrs.push(Attr {
                    name: "var".into(),
                    value: var,
                    line,
                });
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            let rotulo = if dos_sentidos {
                format!("::{name}")
            } else {
                name.clone()
            };
            self.skip_ws()?;
            // Um atributo sem `= valor` é um marcador (`else`, `component`): o
            // mesmo que `nome=""` no XML.
            if matches!(self.peek(), Some(',' | ')')) {
                attrs.push(Attr {
                    name: rotulo,
                    value: String::new(),
                    line,
                });
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            if self.peek() != Some('=') {
                return self.err_hint(
                    format!("esperava `=` depois de `{rotulo}`"),
                    "um atributo é `nome = valor` (e não `nome: valor`)",
                );
            }
            self.bump();
            self.skip_ws()?;
            // `::attr = @chave` — o vínculo de duas vias: vai para a ligação
            // interna do widget o NOME da chave. Não é vínculo o que o widget não
            // grava: dizer `::text = @x` seria pedir um silêncio.
            if dos_sentidos {
                let raw = self.expression_source(&[',', ')'])?.trim().to_string();
                let chave = raw
                    .strip_prefix('@')
                    .or_else(|| {
                        raw.strip_prefix("@{")
                            .map(|r| r.trim_end_matches('}').trim())
                    })
                    .unwrap_or(&raw)
                    .trim()
                    .to_string();
                if chave.is_empty() || !crate::expr::eh_caminho(&format!("x{chave}")) {
                    return self.err_hint(
                        format!("`{rotulo} = {raw}` não é uma chave"),
                        "o vínculo de duas vias quer uma chave: `::value = @form.nome`",
                    );
                }
                if !crate::bindings::leva_chave(tag, &name) {
                    return self.err_hint(
                        format!("`{name}` de `{tag}` não é um campo de formulário"),
                        "só vínculo nos dois sentidos o que o widget escreve; uma via é `:nome = expr`",
                    );
                }
                attrs.push(Attr {
                    name: format!(":{name}"),
                    value: chave,
                    line,
                });
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            // `:attr = …` de UMA via. O nome nu depois do `:` é a ligação antiga
            // (`:value = progresso`), ainda aceita e avisada; o resto é expressão.
            if dois {
                // `:attr = "texto"`: uma string não precisa de `:` para ser uma via
                // (seria o mesmo que `attr = "texto"`), então é a ligação antiga com
                // o nome interpolado — `template(:for_each = "{items}")`, a forma dos
                // builtins. Antes da 0.170 era isso, e continua sendo.
                if self.peek() == Some('"') && !self.starts_with("\"\"\"") {
                    let cru = self.value()?;
                    attrs.push(Attr {
                        name: format!(":{name}"),
                        value: cru,
                        line,
                    });
                    self.skip_ws()?;
                    if self.peek() == Some(',') {
                        self.bump();
                    }
                    continue;
                }
                // `:value = @k` num atributo de VÍNCULO (`popover(:value = @chave_do_popover)`):
                // o widget recebe um nome de chave, então uma via não faz sentido — é
                // o vínculo à chave cujo NOME está em `k` (nome dinâmico), como antes
                // da 0.170. Sem isto o widget procurava uma chave chamada pelo valor.
                if self.peek() == Some('@') && crate::bindings::is_binding(tag, &name) {
                    let m = self.mark();
                    let raw = self.expression_source(&[',', ')'])?;
                    let r = raw.trim();
                    if crate::expr::eh_caminho(r) && r.starts_with('@') {
                        attrs.push(Attr {
                            name: format!(":{name}"),
                            value: format!("{{{}}}", &r[1..]),
                            line,
                        });
                        self.skip_ws()?;
                        if self.peek() == Some(',') {
                            self.bump();
                        }
                        continue;
                    }
                    self.reset(m);
                }
                let nu = matches!(self.peek(), Some(c) if c.is_alphabetic() || c == '_');
                if nu {
                    let m = self.mark();
                    let cru = self.value()?;
                    // `:value = campo_@v.idx` — o nome da chave montado com um pedaço
                    // do item (`campo_{v.idx}` depois de interpolado). Continua sendo a
                    // ligação antiga, como era antes da 0.170.
                    static BURACO: std::sync::LazyLock<regex::Regex> =
                        std::sync::LazyLock::new(|| regex::Regex::new(r"\{[\w.]+\}").unwrap());
                    let sem_buracos = BURACO.replace_all(&cru, "x").into_owned();
                    let caminho = crate::expr::eh_caminho(&cru)
                        || (cru.contains('{') && crate::expr::eh_caminho(&sem_buracos));
                    if caminho && !self.starts_with("(") {
                        // O `:for_each = x` tem aviso próprio (vira `each = @x as v`); o
                        // nome montado com o item (`campo_{v.idx}`) não tem forma nova.
                        if name != "for_each" && !cru.contains('{') {
                            self.avisos.push((
                                line,
                                "ligacao-nu",
                                if crate::bindings::is_binding(tag, &name) {
                                    "`:attr = nome` está depreciado — o vínculo nos dois sentidos é `::attr = @nome`"
                                } else {
                                    // Fora da tabela de ligações o `:` só marcava: o
                                    // widget lê o mesmo `attr = nome`.
                                    "`:attr = nome` está depreciado — fora da tabela de ligações o widget lê o nome em `attr = nome` (sem `:`); `:attr = @nome` entregaria o VALOR"
                                },
                            ));
                        }
                        attrs.push(Attr {
                            name: format!(":{name}"),
                            value: cru,
                            line,
                        });
                        self.skip_ws()?;
                        if self.peek() == Some(',') {
                            self.bump();
                        }
                        continue;
                    }
                    self.reset(m);
                }
                let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
                let raw = self.expression_source(&[',', ')'])?;
                let src = raw.trim().to_string();
                if src.is_empty() {
                    return self.err_hint(
                        format!("esperava a expressão de `{rotulo}`"),
                        "`:disabled = @a && @b`",
                    );
                }
                if let Err(e) = crate::expr::parse(&src) {
                    return Err(Error {
                        line: l0,
                        col: c0 + e.pos as u32,
                        msg: format!("expressão inválida em `{rotulo}`: {}", e.msg),
                        hint: Some("`:` é uma expressão: `:value = @a`, `:disabled = @a || !@b`"),
                    });
                }
                self.uma_via.push(name.clone());
                attrs.push(Attr {
                    name,
                    value: format!("{{{src}}}"),
                    line,
                });
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            // `class = [btn, btn--primary, @extra]` e `size = [1280, 820]`
            // (Frente 10): `[…]` é sempre lista, e a lista vira o texto separado
            // por espaço que o atributo sempre esperou.
            if (name == "class" || LISTAS_DE_PALAVRAS.contains(&name.as_str()))
                && self.peek() == Some('[')
            {
                let v = self.lista_de_itens()?;
                attrs.push(Attr {
                    name,
                    value: v,
                    line,
                });
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
                continue;
            }
            let value = if self.peek() == Some('"') && caminho_de_carga(tag, &name) {
                // `href = "@ui-kit/card.gv"`: o `@` é o da biblioteca.
                let antes = std::mem::replace(&mut self.literal, true);
                let v = self.value();
                self.literal = antes;
                v?
            } else if let Some(v) = self.action_call(&name)? {
                // Escrita na forma de chamada (`tray.open()`), mesmo que o valor
                // interno tenha virado `tray:open`: não é ação nua.
                self.chamadas.push((line, name.clone()));
                v
            } else {
                match self.expression_value(&name, tag)? {
                    Some(v) => v,
                    None => self.value()?,
                }
            };
            attrs.push(Attr { name, value, line });
            self.skip_ws()?;
            match self.peek() {
                Some(',') => {
                    self.bump();
                }
                Some(')') => {}
                _ => {
                    return self.err_hint(
                        "esperava `,` ou `)` depois do valor",
                        "valor com espaço, vírgula ou parêntese vai entre aspas; atributos se separam por vírgula",
                    );
                }
            }
        }
    }

    pub fn item(&mut self) -> Res<Item> {
        let line = self.line;
        let Some(c) = self.peek() else {
            return self.err("fim do arquivo inesperado");
        };
        if !Self::is_ident(c) {
            return self.err_hint(
                format!("não esperava `{c}` aqui"),
                "um item começa por um nome: `tag(atributos) { filhos }`",
            );
        }
        let name = self.ident();

        // `state { … }` é a declaração de estado local de um `component` — um
        // bloco de `nome = valor`, não um elemento (Frente 2 do `TODO.md`).
        if name == "state" && !self.starts_with("=") {
            let m = self.mark();
            self.skip_ws()?;
            if matches!(self.peek(), Some('{') | Some('(')) {
                return self.state_block(line).map(|n| Item(vec![n]));
            }
            self.reset(m);
        }

        if name == "props" {
            let m = self.mark();
            self.skip_ws()?;
            if self.peek() == Some('{') {
                return self.props_escrito(line).map(|n| Item(vec![n]));
            }
            self.reset(m);
        }

        if name == "type" {
            let m = self.mark();
            self.skip_ws()?;
            if self.peek().is_some_and(|c| c.is_alphabetic() || c == '_') {
                return self.err_hint(
                    "`type` só vale no nível do arquivo",
                    "ponha o `type Nome = { … }` antes do `component`, fora de qualquer bloco",
                );
            }
            self.reset(m);
        }

        // `nome:` era o atributo solto dentro das chaves; agora é `tag(nome = v)`.
        if self.peek() == Some(':') {
            return self.err_hint(
                format!("`{name}:` — atributo fora dos parênteses"),
                "atributo vai no cabeçalho: `tag(nome = valor, outro = valor)`; as chaves são só dos filhos",
            );
        }

        // `computed { … }` e `match @x { … }` só são palavras da linguagem nesta
        // forma; com outra coisa depois, são o nome de uma tag como qualquer outra.
        if name == "computed" || name == "match" {
            let m = self.mark();
            self.skip_ws()?;
            let abre = if name == "computed" { '{' } else { '@' };
            if self.peek() == Some(abre) {
                return if name == "computed" {
                    self.computed_block(line).map(|n| Item(vec![n]))
                } else {
                    self.match_chain(line).map(Item)
                };
            }
            self.reset(m);
        }

        match name.as_str() {
            "if" => self.if_chain(line).map(Item),
            "each" => self.each(line).map(|n| Item(vec![n])),
            "else" => self.err_hint(
                "`else` sem um `if` antes",
                "o `else` tem de vir logo depois do `}` do `if`: `} else { … }`",
            ),
            _ => self.element(name, line).map(|n| Item(vec![n])),
        }
    }

    /// `tag(a = 1, b = 2) { filhos }` — os parênteses e as chaves são opcionais.
    /// O texto é um atributo como os outros (`text = "…"` num `button`,
    /// `content = "…"` num `text`); só o corpo cru de um `script`/`style`
    /// (`script(lang = python) """…"""`) fica fora dos parênteses.
    pub fn element(&mut self, tag: String, line: u32) -> Res<Node> {
        // `script` e `style` carregam código de outra linguagem: o corpo é cru —
        // sem `@`, sem escape, sem colapso de espaço (e a emissão não o escapa).
        let raw = matches!(tag.as_str(), "script" | "style");
        // `tag.classe` e `tag#id` não existem: classe e id são atributos como
        // os outros (`class = `, `id = `), e o ponto fica livre para ser só ponto.
        if matches!(self.peek(), Some('.' | '#')) {
            return self.err_hint(
                format!(
                    "`{tag}{}` — classe e id não vão na tag",
                    self.peek().unwrap()
                ),
                "escreva `tag(class = nome)` (ou `id = nome`)",
            );
        }

        let mut node = Node {
            tag,
            attrs: Vec::new(),
            text: None,
            children: Vec::new(),
            line,
            end_line: line,
        };

        // Os atributos: `(` encostado na tag, ou depois de espaço.
        let m = self.mark();
        self.skip_ws()?;
        if self.peek() == Some('(') {
            let (attrs, end) = self.attrs(&node.tag)?;
            node.attrs = merge_class_directives(attrs);
            self.avisa_formas_antigas(&node);
            node.end_line = end;
            // `content` duas vezes (sem nome e com nome) é engano, não escolha.
            if node.attrs.iter().filter(|a| a.name == "content").count() > 1 {
                return self.err_hint(
                    format!("`{}` tem o texto duas vezes", node.tag),
                    "use o texto sem nome OU `content = \"…\"`, não os dois",
                );
            }
            self.check_bindings(&node)?;
        } else {
            self.reset(m);
        }

        // O CSS de um `style` vai num bloco, lido cru: `style { .a { … } }`.
        if node.tag == "style" {
            let m = self.mark();
            self.skip_ws()?;
            if self.peek() == Some('{') {
                let tline = self.line;
                let (value, end) = self.css_block(line)?;
                node.text = Some(Text { value, line: tline });
                node.end_line = end;
                return Ok(node);
            }
            if self.peek() == Some('"') {
                self.avisos.push((
                    self.line,
                    "style-string",
                    "`style \"\"\"…\"\"\"` está depreciado — o CSS vai num bloco: `style { … }`",
                ));
            }
            self.reset(m);
        }

        // O corpo cru de um `script` (e do `style` antigo): uma string solta
        // depois do cabeçalho.
        let m = self.mark();
        self.skip_ws()?;
        if self.peek() == Some('"') && !raw {
            return self.err_hint(
                format!("texto solto depois de `{}`", node.tag),
                "o texto é um atributo: `button(text = \"Salvar\")`, `text(\"oi\")`",
            );
        }
        if self.peek() == Some('"') {
            let tline = self.line;
            let (value, end) = self.string(raw)?;
            node.text = Some(Text { value, line: tline });
            node.end_line = end;
        } else {
            self.reset(m);
        }

        // `viewmodel { … }`: o corpo é Luau normal (um módulo que devolve a tabela), e não filhos.
        if node.tag == "viewmodel" && node.attrs.is_empty() {
            let m = self.mark();
            self.skip_ws()?;
            if self.peek() == Some('{') {
                let tline = self.line;
                let (linha, coluna) = (self.line, (self.pos - self.line_start + 1) as u32);
                let ini = self.pos + 1;
                let Some(fim) = fim_do_bloco_luau(&self.chars, ini) else {
                    return Err(Error {
                        line: linha,
                        col: coluna,
                        msg: "bloco `viewmodel {` nunca fechado".into(),
                        hint: Some("falta o `}` que fecha o bloco"),
                    });
                };
                let value: String = self.chars[ini..fim].iter().collect();
                while self.pos <= fim {
                    self.bump();
                }
                node.text = Some(Text { value, line: tline });
                node.end_line = self.line;
                return Ok(node);
            }
            self.reset(m);
        }

        // Os filhos.
        let m = self.mark();
        self.skip_ws()?;
        if self.peek() == Some('{') {
            self.open.push(node.tag.clone());
            let bloco = self.block();
            self.open.pop();
            let (children, end) = bloco?;
            node.children = children;
            node.end_line = end;
        } else {
            self.reset(m);
        }

        Ok(node)
    }

    /// O corpo `{ … }` de um `style`: CSS cru, sem `@nome` nem escape. O bloco
    /// termina no `}` que equilibra o seu `{`; chaves dentro de comentário ou de
    /// string não contam.
    pub fn css_block(&mut self, tag_line: u32) -> Res<(String, u32)> {
        let recuo_do_style = self
            .chars
            .split(|c| *c == '\n')
            .nth(tag_line.saturating_sub(1) as usize)
            .map_or(0, |l| l.iter().take_while(|c| c.is_whitespace()).count());
        let (linha, coluna) = (self.line, (self.pos - self.line_start + 1) as u32);
        self.bump(); // o `{`
        let ini = self.pos;
        // Uma entrada por `{` aberto dentro do bloco: (linha, recuo dela).
        let mut abertas: Vec<(u32, usize)> = Vec::new();
        // A primeira regra fechada por um `}` MENOS recuado que ela: sozinho não
        // é erro, mas é onde procurar o `}` que faltou.
        let mut suspeita: Option<u32> = None;
        let nunca_fechada = |l: u32, c: u32| Error {
            line: l,
            col: c,
            msg: "a regra aberta nesta linha não foi fechada".into(),
            hint: Some("falta um `}` no CSS deste `style { … }`"),
        };
        loop {
            match self.peek() {
                None => {
                    return Err(match suspeita.or(abertas.last().map(|a| a.0)) {
                        Some(l) => nunca_fechada(l, 1),
                        None => Error {
                            line: linha,
                            col: coluna,
                            msg: "bloco `style {` nunca fechado".into(),
                            hint: None,
                        },
                    });
                }
                Some('/') if self.peek_at(1) == Some('*') => {
                    let (l, c) = (self.line, (self.pos - self.line_start + 1) as u32);
                    self.bump();
                    self.bump();
                    while !self.starts_with("*/") {
                        if self.bump().is_none() {
                            return Err(Error {
                                line: l,
                                col: c,
                                msg: "comentário de bloco `/* ... */` nunca fechado".into(),
                                hint: None,
                            });
                        }
                    }
                    self.bump();
                    self.bump();
                }
                Some('/') if self.peek_at(1) == Some('/') => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                Some(q @ ('"' | '\'')) => {
                    self.bump();
                    while self.peek().is_some_and(|c| c != '\n') {
                        match self.bump() {
                            Some('\\') => {
                                self.bump();
                            }
                            Some(c) if c == q => break,
                            _ => {}
                        }
                    }
                }
                Some('{') => {
                    let recuo = self.chars[self.line_start..self.pos]
                        .iter()
                        .take_while(|c| c.is_whitespace())
                        .count();
                    abertas.push((self.line, recuo));
                    self.bump();
                }
                Some('}') => {
                    let antes = &self.chars[self.line_start..self.pos];
                    let sozinho = antes.iter().all(|c| c.is_whitespace());
                    let recuo = antes.len();
                    match abertas.pop() {
                        Some((l, r)) => {
                            if sozinho && l != self.line && recuo < r {
                                suspeita.get_or_insert(l);
                            }
                            self.bump();
                        }
                        None => {
                            if let Some(l) = suspeita
                                && sozinho
                                && recuo < recuo_do_style
                            {
                                return Err(nunca_fechada(l, 1));
                            }
                            let corpo: String = self.chars[ini..self.pos].iter().collect();
                            let fim = self.line;
                            self.bump();
                            return Ok((corpo, fim));
                        }
                    }
                }
                Some(_) => {
                    self.bump();
                }
            }
        }
    }

    /// Anota as formas que o plano da linguagem deprecia (Fase 4): cada uma tem
    /// a forma nova equivalente, e o `glacier fmt --migrate` reescreve.
    pub fn avisa_formas_antigas(&mut self, node: &Node) {
        let gerados = &self.for_each_gerado;
        let tem = |n: &str| {
            node.attrs
                .iter()
                .any(|a| a.name == n && !(n == ":for_each" && gerados.contains(&a.line)))
        };
        let condicional = tem("if") || tem("else_if") || tem("else-if");
        if node.tag == "template" && (condicional || tem("else")) {
            self.avisos.push((
                node.line,
                "template-if",
                "`template(if = …)` está depreciado — use o bloco `if cond { … } else { … }`",
            ));
        }
        if node.tag == "template" && tem(":for_each") {
            self.avisos.push((
                node.line,
                "template-for-each",
                "`template(:for_each = x, var = v)` está depreciado — use o bloco `each @x as v { … }`",
            ));
        } else if tem(":for_each") {
            self.avisos.push((
                node.line,
                "for-each-no",
                "`:for_each = x, var = v` está depreciado — use `each = @x as v`",
            ));
        }
        // `matches` (busca por palavras, sem caixa) não tem equivalente na
        // linguagem de expressão: continua sendo a forma, e não é avisado.
        const COMPARADORES: &[&str] = &[
            "equals",
            "eq",
            "not_equals",
            "ne",
            "one_of",
            "equals_any",
            "contains",
            "has",
            "empty",
            "not_empty",
        ];
        if condicional
            && node
                .attrs
                .iter()
                .any(|a| COMPARADORES.contains(&a.name.as_str()))
        {
            self.avisos.push((
                node.line,
                "comparador",
                "`if = @x, equals = y` (e not_equals, one_of, contains, empty) está depreciado — use a expressão: `if = @x == \"y\"`, `if = @x in [\"a\", \"b\"]`, `if = @lista is empty`",
            ));
        }
        // Frente 6: ação é SEMPRE chamada. O nome solto (`on_click = salvar`)
        // parece um valor, e o `prefixo:arg` (`window:minimize`, `field:nome`) é a
        // mesma coisa escrita de outro jeito — `glacier fmt --migrate` troca todos
        // por `nome()`, e numa `feat!` o nome nu passa a ser erro de parse.
        for a in &node.attrs {
            if a.name.starts_with("on_") && !self.chamadas.contains(&(a.line, a.name.clone())) {
                let v = a.value.trim();
                // `Dono::acao` (`app:drawer::toggle:menu`) é um endereço de ação de
                // um componente, não um handler de script: não tem forma de chamada.
                if !v.is_empty() && !v.contains('(') && !v.starts_with('{') && !v.contains("::") {
                    // Um embutido do motor com alvo (`"audio:play:x"`, `"clipboard:k"`)
                    // continua só avisado: o `fmt --migrate` não o reescreve.
                    let prefixo = v.split(':').next().unwrap_or(v);
                    let embutido = v.contains(':') && ACOES_DO_MOTOR.contains(&prefixo);
                    self.avisos.push((
                        a.line,
                        if embutido { "acao-embutida" } else { "acao-nua" },
                        "`on_x = nome` está depreciado — ação é sempre chamada: `on_x = nome()` (`window:minimize` → `window.minimize()`, `field:nome` → `field(\"nome\")`)",
                    ));
                }
            }
            // Frente 10: `{chave|padrão}` é o único lugar em que o `|` é outra
            // coisa que `||`; a forma nova é a expressão com `??`.
            if tem_padrao_barra(&a.value) {
                self.avisos.push((
                    a.line,
                    "padrao-barra",
                    "`{chave|padrão}` está depreciado — use a expressão: `@chave ?? \"padrão\"`",
                ));
            }
            // Frente 1: um bool testado como texto.
            if a.value.contains("== \"true\"")
                || a.value.contains("!= \"true\"")
                || a.value.contains("== \"false\"")
                || a.value.contains("!= \"false\"")
            {
                self.avisos.push((
                    a.line,
                    "bool-como-texto",
                    "`@x == \"true\"` testa texto: o valor tem tipo, e o teste é `@x` (o contrário, `!@x`)",
                ));
            }
        }
    }

    /// Uma ligação (ver [`crate::bindings`]) tem de levar o `:`: sem ele, `value =
    /// progresso` é o texto "progresso" e `value = @progresso` o valor da chave,
    /// e o widget que queria o nome dela falha em silêncio.
    pub fn check_bindings(&self, node: &Node) -> Res<()> {
        // O `check` de uma `tray` é um item de bandeja: o `checked` dele é o
        // valor (`@__notifications`), não o nome de uma chave.
        let na_bandeja = self
            .open
            .last()
            .is_some_and(|t| t.eq_ignore_ascii_case("tray"));
        if !self.strict || na_bandeja {
            return Ok(());
        }
        for a in &node.attrs {
            if a.name.starts_with(':') || self.uma_via_escrita(&a.name) {
                continue;
            }
            if !crate::bindings::is_binding(&node.tag, &a.name) {
                continue;
            }
            return Err(Error {
                line: a.line,
                col: 1,
                msg: format!(
                    "`{} = …` em `{}` é uma ligação e precisa do `:`",
                    a.name, node.tag
                ),
                hint: Some(
                    "escreva `:nome = chave`: o `:` diz que o valor é o NOME de uma chave do contexto (ligação nos dois sentidos); sem ele o valor é um texto, e `@chave` é o valor dela",
                ),
            });
        }
        Ok(())
    }

    // — condicional —

    /// `if COND { … }` (o `if` já consumido), com os `else if`/`else` que o
    /// seguem. Cada ramo vira um `template` irmão — é assim que o XML interno os
    /// representa.
    pub fn if_chain(&mut self, line: u32) -> Res<Vec<Node>> {
        let mut chain = vec![self.branch("if", line)?];
        loop {
            let m = self.mark();
            self.skip_ws()?;
            if !self.word_is("else") {
                self.reset(m);
                return Ok(chain);
            }
            let l = self.line;
            self.ident();
            self.skip_ws()?;
            if self.word_is("if") {
                self.ident();
                chain.push(self.branch("else_if", l)?);
                continue;
            }
            if self.peek() != Some('{') {
                return self.err("esperava `{` (ou `if`) depois do `else`");
            }
            let (children, end_line) = self.block()?;
            let attrs = vec![Attr {
                name: "else".into(),
                value: String::new(),
                line: l,
            }];
            chain.push(Node {
                tag: "template".into(),
                attrs,
                text: None,
                children,
                line: l,
                end_line,
            });
            return Ok(chain);
        }
    }

    /// Um ramo com condição: `COND { … }`.
    pub fn branch(&mut self, key: &str, line: u32) -> Res<Node> {
        self.skip_ws()?;
        let attrs = self.condition(key, line)?;
        if self.peek() != Some('{') {
            return self.err("esperava `{` depois da condição");
        }
        let (children, end_line) = self.block()?;
        Ok(Node {
            tag: "template".into(),
            attrs,
            text: None,
            children,
            line,
            end_line,
        })
    }

    /// `COND` de um `if`/`else if`: uma **expressão** (`src/expr.rs`) — `@a && !@b`,
    /// `@n > 80`, `@tipo in ["int", "double"]`, `@lista is empty`. Vai até o `{`
    /// que abre o bloco (fora de aspas, parênteses e colchetes; a condição pode
    /// quebrar linha) e vira o atributo `key = "{expr}"`, que o `process_tpl`
    /// avalia. Um erro de sintaxe é erro de parse, apontado na coluna certa.
    /// `key` é `if` ou `else_if`.
    pub fn condition(&mut self, key: &str, line: u32) -> Res<Vec<Attr>> {
        let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
        let raw = self.expression_source(&['{'])?;
        let src = raw.trim();
        if src.is_empty() {
            return self.err_hint(
                "esperava a condição do `if`",
                "if @aba == \"x\" { … }  ·  if @a && !@b { … }  ·  if @lista is empty { … }",
            );
        }
        if let Err(e) = crate::expr::parse(src) {
            return Err(Error {
                line: l0,
                col: c0 + e.pos as u32,
                msg: format!("condição inválida: {}", e.msg),
                hint: Some(
                    "a condição é uma expressão: `@a && !@b`, `@n > 80`, `@x == \"y\"`, `@t in [\"a\", \"b\"]`, `@lista is empty`",
                ),
            });
        }
        Ok(vec![Attr {
            name: key.into(),
            value: format!("{{{src}}}"),
            line,
        }])
    }

    /// O texto-fonte de uma expressão, até o primeiro caractere de `fim` fora de
    /// aspas, parênteses e colchetes (sem consumi-lo). Comentários `//` e `/* */`
    /// no meio saem; a quebra de linha vira espaço.
    pub fn expression_source(&mut self, fim: &[char]) -> Res<String> {
        let mut raw = String::new();
        let mut prof = 0i32;
        let mut aspas: Option<char> = None;
        loop {
            let Some(c) = self.peek() else {
                return self.err("a expressão acabou no fim do arquivo");
            };
            if let Some(q) = aspas {
                if c == '\\' {
                    raw.push(c);
                    self.bump();
                    if let Some(n) = self.bump() {
                        raw.push(n);
                    }
                    continue;
                }
                if c == q {
                    aspas = None;
                }
                raw.push(c);
                self.bump();
                continue;
            }
            if prof == 0 && fim.contains(&c) {
                return Ok(raw);
            }
            if self.starts_with("//") || self.starts_with("/*") {
                // Onde a quebra de linha termina a expressão, um comentário de
                // linha também termina: o `skip_ws` levaria a quebra junto.
                if prof == 0 && fim.contains(&'\n') && self.starts_with("//") {
                    return Ok(raw);
                }
                self.skip_ws()?;
                raw.push(' ');
                continue;
            }
            match c {
                '"' | '\'' => aspas = Some(c),
                '(' | '[' => prof += 1,
                ')' | ']' => prof -= 1,
                _ => {}
            }
            raw.push(if c == '\n' { ' ' } else { c });
            self.bump();
        }
    }

    /// Uma **ação com argumentos**: `nome(arg, arg)`, cada argumento uma
    /// expressão. Vira a string de ação `nome({json(arg, arg)})`, que o motor
    /// avalia como qualquer texto do template (`nome(["x",true])`) e o despacho
    /// Luau desfaz em argumentos separados, com o tipo do JSON. `a.b(x)` é a
    /// forma de chamada dos handlers embutidos com prefixo (`window.resize("nw")`)
    /// e vira a forma antiga deles, `a:b:x`.
    ///
    /// Só quando o nome não é uma função da linguagem de expressão (`t(…)`,
    /// `len(…)` são valores, não ações).
    pub fn action_call(&mut self, name: &str) -> Res<Option<String>> {
        if self.literal || name.starts_with(':') {
            return Ok(None);
        }
        let m = self.mark();
        let mut nome = String::new();
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || c == '_' || c == '.' {
                nome.push(c);
                self.bump();
            } else {
                break;
            }
        }
        let valido = !nome.is_empty()
            && !nome.starts_with('.')
            && !nome.ends_with('.')
            && !nome.chars().next().is_some_and(|c| c.is_ascii_digit())
            && !crate::expr::FUNCOES.contains(&nome.as_str());
        if !valido || self.peek() != Some('(') {
            self.reset(m);
            return Ok(None);
        }
        let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
        self.bump(); // `(`
        let raw = self.expression_source(&[')'])?;
        self.bump(); // `)`
        let args = split_args(&raw);
        for a in &args {
            if let Err(e) = crate::expr::parse(a) {
                return Err(Error {
                    line: l0,
                    col: c0,
                    msg: format!("argumento inválido em `{nome}(…)`: `{a}`: {}", e.msg),
                    hint: Some(
                        "cada argumento da ação é uma expressão: `salvar(@item.id, true)`, `abrir(\"logs\")`",
                    ),
                });
            }
        }
        // `a.b(x)` (embutido com prefixo, `window.resize("nw")`) e os embutidos
        // que o motor trata em Rust pelo prefixo `nome:` (`textarea_end("log")`):
        // os dois voltam à forma `a:b:x` que o despacho em Rust reconhece. Sem
        // isto, `textarea_end("log")` virava a ação `textarea_end(["log"])`, que
        // nenhum prefixo casa — e o botão não fazia nada, sem erro.
        if nome.contains('.') || ACOES_EMBUTIDAS_COM_PREFIXO.contains(&nome.as_str()) {
            let mut out = nome.replace('.', ":");
            for a in &args {
                out.push(':');
                out.push_str(&format!("{{{a}}}"));
            }
            return Ok(Some(out));
        }
        if args.is_empty() {
            // `salvar()`: zero argumentos, e o despacho chama sem nenhum — a ação
            // vira o nome nu, a mesma que o roteamento já entregava (ver
            // `sem_parenteses_vazios`). Escrever `()` no XML quebrava o builtin
            // que acrescenta um sufixo ao nome que recebe: `command(on_select =
            // executar())` gerava `executar():novo`, que nenhum handler casa.
            return Ok(Some(nome));
        }
        Ok(Some(format!("{nome}({{json({})}})", args.join(", "))))
    }

    /// O valor de um atributo quando ele é uma **expressão**: começa por `@`, `!`,
    /// `(`, `[` ou por uma função da linguagem (`t(`, `len(`…) e não é só uma
    /// `@chave` — que continua pelo caminho de sempre (`@x` → `{x}`). Devolve
    /// `{expr}` (avaliado pelo `process_tpl`), ou `None` para o valor comum.
    ///
    /// Ações (`on_*`) e ligações (`:nome`) ficam de fora: o valor delas é um nome
    /// de handler ou de chave, não um dado.
    pub fn expression_value(&mut self, name: &str, tag: &str) -> Res<Option<String>> {
        if self.literal || name.starts_with(':') || name.starts_with("on_") {
            return Ok(None);
        }
        let comeca_funcao = crate::expr::FUNCOES
            .iter()
            .any(|f| self.starts_with(f) && self.peek_at(f.chars().count()) == Some('('));
        if !matches!(self.peek(), Some('@' | '!' | '(' | '[')) && !comeca_funcao {
            return Ok(None);
        }
        let m = self.mark();
        let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
        let raw = self.expression_source(&[',', ')'])?;
        let src = raw.trim();
        // Só `@chave` (ou `@{chave}`): o valor comum, que já sabe interpolar.
        if crate::expr::eh_caminho(src) || src.starts_with("@{") {
            self.reset(m);
            return Ok(None);
        }
        if let Err(e) = crate::expr::parse(src) {
            return Err(Error {
                line: l0,
                col: c0 + e.pos as u32,
                msg: format!("expressão inválida em `{name}`: {}", e.msg),
                hint: Some(
                    "um valor que começa com `@`, `!`, `(` ou `[` é uma expressão (`@a && !@b`, `@n > 0 ? \"x\" : \"y\"`); texto vai entre aspas",
                ),
            });
        }
        // Frente 10: quem escreve `:` diz que é expressão; sem ele, o nome nu é
        // texto e `@chave` é o valor da chave. Enquanto a heurística continua
        // aceitando o composto, ele é avisado — menos o conteúdo posicional
        // (`text(@ok ? "sim" : "não")`), que é expressão por definição.
        if !DIRECTIVAS_DE_EXPRESSAO.contains(&name)
            && posicional(tag) != Some(name)
            && !default_de_prop(tag, name)
        {
            self.avisos.push((
                l0,
                "expressao-sem-dos-pontos",
                "atributo com expressão sem `:` está depreciado — `:disabled = @a && @b` é uma via, `::value = @x` nos dois sentidos",
            ));
        }
        Ok(Some(format!("{{{src}}}")))
    }

    /// `state { aberto = false, itens = [] }` — o estado local de um `component`
    /// (Frente 2 do `TODO.md`). Cada linha vira um `prop(nome, default = …,
    /// type = …, estado)` do contrato do componente; `fundir_estado` junta essas
    /// declarações ao `props` escrito à mão. A forma explícita
    /// (`state { prop(name = aberto, type = bool, default = false) }`) também vale.
    pub fn state_block(&mut self, line: u32) -> Res<Node> {
        let mut decls: Vec<Node> = Vec::new();
        if self.peek() == Some('(') {
            let (attrs, _) = self.attrs("state")?;
            for a in attrs {
                decls.push(estado_decl(&a.name, &a.value, a.line));
            }
        } else {
            self.bump(); // `{`
            loop {
                self.skip_ws()?;
                match self.peek() {
                    None => return self.err("este `{` do `state` nunca é fechado"),
                    Some('}') => {
                        self.bump();
                        break;
                    }
                    _ => {}
                }
                let l = self.line;
                let nome = self.ident();
                if nome.is_empty() {
                    return self.err_hint(
                        "esperava `nome = valor` dentro de `state { … }`",
                        "state { aberto = false, filtros = [] }",
                    );
                }
                self.skip_ws()?;
                if nome == "prop" && self.peek() == Some('(') {
                    let (mut attrs, _) = self.attrs("prop")?;
                    attrs.push(Attr {
                        name: "estado".into(),
                        value: String::new(),
                        line: l,
                    });
                    decls.push(Node {
                        tag: "prop".into(),
                        attrs,
                        text: None,
                        children: Vec::new(),
                        line: l,
                        end_line: l,
                    });
                } else if self.peek() == Some('=') {
                    self.bump();
                    self.skip_ws()?;
                    let valor = self.value()?;
                    decls.push(estado_decl(&nome, &valor, l));
                } else if self.peek() == Some(':') {
                    decls.push(self.anotada(nome, l, true)?);
                } else {
                    return self.err_hint(
                        format!("`{nome}` dentro de `state` precisa de um valor inicial"),
                        "state { aberto = false }  ·  state { texto = \"\" }",
                    );
                }
                self.skip_ws()?;
                if self.peek() == Some(',') {
                    self.bump();
                }
            }
        }
        let fim = self.line;
        Ok(Node {
            tag: "state".into(),
            attrs: Vec::new(),
            text: None,
            children: decls,
            line,
            end_line: fim,
        })
    }

    /// O próximo item é um `type Nome …`?
    pub fn type_a_vista(&mut self) -> Res<bool> {
        let m = self.mark();
        let sim = self.ident() == "type" && {
            self.skip_ws()?;
            self.peek().is_some_and(|c| c.is_alphabetic() || c == '_')
        };
        self.reset(m);
        Ok(sim)
    }

    /// `type Nome = T` ou `type Nome from "modulo.luau"`. Não vira nó: o avaliador não
    /// conhece tipo nomeado.
    pub fn tipo_do_arquivo(&mut self) -> Res<()> {
        const FORMA: &str = "type Servico = { id: number, nome: string }  ·  type Servico from \"models/servicos.luau\"";
        let linha = self.line;
        self.ident(); // `type`
        self.skip_ws()?;
        let nome = self.ident();
        if !nome.starts_with(char::is_uppercase) || nome.contains('-') {
            return self.err_hint(
                format!("`{nome}`: o nome de um tipo começa por maiúscula e não leva hífen"),
                FORMA,
            );
        }
        if self.tipos.iter().any(|t| t.nome == nome) {
            return self.err(format!("o tipo `{nome}` foi declarado duas vezes"));
        }
        self.skip_ws()?;
        let origem = if self.word_is("from") {
            self.ident();
            self.skip_ws()?;
            if self.peek() != Some('"') {
                return self.err_hint("esperava o caminho do módulo depois do `from`", FORMA);
            }
            OrigemDoTipo::Modulo(self.string(true)?.0)
        } else if self.peek() == Some('=') {
            self.bump();
            OrigemDoTipo::Aqui(self.tipo_escrito()?)
        } else {
            return self.err_hint(
                format!("esperava `=` ou `from` depois de `type {nome}`"),
                FORMA,
            );
        };
        if let OrigemDoTipo::Aqui(t) = &origem
            && leva_acao(t)
        {
            return self.err("`action` e `component` são tipos de prop, não de dado");
        }
        self.tipos.push(TipoDoArquivo {
            nome,
            linha,
            origem,
        });
        Ok(())
    }

    /// Um tipo a partir do cursor.
    pub fn tipo_escrito(&mut self) -> Res<Tipo> {
        let mut l = Leitor::new(&self.chars, self.pos, Escrita::Gv);
        let lido = l.tipo();
        let ate = match &lido {
            Ok(_) => l.pos,
            Err(e) => e.pos,
        };
        while self.pos < ate {
            self.bump();
        }
        lido.or_else(|e| self.err(e.msg))
    }

    /// `props { nome: T = padrão … }`. As linhas `prop(…)` continuam valendo no meio.
    pub fn props_escrito(&mut self, line: u32) -> Res<Node> {
        let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
        self.bump(); // `{`
        let mut decls = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => {
                    return Err(Error {
                        line: l0,
                        col: c0,
                        msg: "este `{` nunca é fechado".into(),
                        hint: None,
                    });
                }
                Some('}') => break,
                Some(',') if !decls.is_empty() => {
                    self.bump();
                    continue;
                }
                _ => {}
            }
            let (m, l) = (self.mark(), self.line);
            let nome = self.ident();
            self.skip_ws()?;
            if !nome.is_empty() && self.peek() == Some(':') {
                decls.push(self.anotada(nome, l, false)?);
            } else {
                self.reset(m);
                decls.extend(self.item()?.0);
            }
        }
        let end_line = self.line;
        self.bump();
        Ok(Node {
            end_line,
            ..props_block(decls, line)
        })
    }

    /// `nome: T` ou `nome: T = valor`, com o `:` sob o cursor. Vira o `prop` de sempre;
    /// o tipo raso entra no fim do arquivo ([`Parser::anota_raso`]), quando todos os
    /// `type` já foram lidos.
    pub fn anotada(&mut self, nome: String, linha: u32, estado: bool) -> Res<Node> {
        self.bump(); // `:`
        let tipo = self.tipo_escrito()?;
        let (acao, opcional) = match &tipo {
            Tipo::Opcional(t) => (matches!(**t, Tipo::Acao | Tipo::Componente), true),
            t => (matches!(t, Tipo::Acao | Tipo::Componente), false),
        };
        if (estado && acao) || (!acao && leva_acao(&tipo)) {
            return self.err(format!(
                "`{nome}`: `action` e `component` são tipos de prop, não de dado"
            ));
        }
        let m = self.mark();
        self.skip_ws()?;
        let padrao = if self.peek() == Some('=') {
            self.bump();
            self.skip_ws()?;
            if self.word_is("null") {
                if !opcional && !matches!(tipo, Tipo::Qualquer | Tipo::Nome(_)) {
                    return self.err_hint(
                        format!("`{nome}: {tipo}` não aceita `null`"),
                        "um campo que pode faltar leva `?`: `selecionado: Servico? = null`",
                    );
                }
                self.ident();
                Some(NULO.to_string())
            } else if self.peek() == Some('[') {
                Some(self.lista_literal()?)
            } else {
                Some(self.value()?)
            }
        } else {
            self.reset(m);
            if estado {
                return self.err_hint(
                    format!("`{nome}` dentro de `state` precisa de um valor inicial"),
                    "state { filtro: string = \"\" }  ·  state { selecionado: Servico? = null }",
                );
            }
            opcional.then(|| NULO.to_string())
        };
        let attr = |name: &str, value: String| Attr {
            name: name.into(),
            value,
            line: linha,
        };
        let mut attrs = vec![attr("name", nome.clone())];
        attrs.extend(padrao.map(|v| attr("default", v)));
        if estado {
            attrs.push(attr("estado", String::new()));
        }
        self.anotados.push(Anotado { nome, linha, tipo });
        Ok(Node {
            tag: "prop".into(),
            attrs,
            text: None,
            children: Vec::new(),
            line: linha,
            end_line: linha,
        })
    }

    /// `["a", "b"]` como valor inicial, com o `[` sob o cursor.
    pub fn lista_literal(&mut self) -> Res<String> {
        let ini = self.mark();
        self.bump();
        let corpo = self.expression_source(&[']'])?;
        self.bump();
        let texto = format!("[{}]", corpo.trim());
        let lista = serde_json::from_str::<serde_json::Value>(&texto);
        if corpo.contains('{') || lista.is_err() {
            self.reset(ini);
            return self.err_hint(
                "o valor inicial de uma lista é `[]` ou uma lista de textos e números",
                "comece com `[]` e preencha no `init`",
            );
        }
        Ok(texto)
    }

    /// Põe no `prop` de cada `nome: T` o tipo raso, o que o motor confere em execução.
    /// De um tipo que vem de outro arquivo só se sabe o que o valor inicial diz.
    pub fn anota_raso(&self, nodes: &mut [Node]) {
        if self.anotados.is_empty() {
            return;
        }
        let tabela = Tabela(
            self.tipos
                .iter()
                .filter_map(|t| match &t.origem {
                    OrigemDoTipo::Aqui(tipo) => Some((t.nome.clone(), tipo.clone())),
                    OrigemDoTipo::Modulo(_) => None,
                })
                .collect(),
        );
        self.anota_raso_em(nodes, &tabela);
    }

    pub fn anota_raso_em(&self, nodes: &mut [Node], tabela: &Tabela) {
        for n in nodes {
            if n.tag == "prop"
                && let Some(nome) = attr_de(n, "name")
                && let Some(a) = self
                    .anotados
                    .iter()
                    .find(|a| a.linha == n.line && a.nome == nome)
            {
                let raso = a.tipo.raso(tabela).map(|t| t.nome()).or_else(|| {
                    let de_fora = tabela.resolve(&a.tipo).is_none();
                    attr_de(n, "default")
                        .filter(|d| de_fora && *d != NULO)
                        .map(tipo_do_valor)
                });
                if let Some(raso) = raso {
                    n.attrs.push(Attr {
                        name: "type".into(),
                        value: raso.into(),
                        line: n.line,
                    });
                }
            }
            self.anota_raso_em(&mut n.children, tabela);
        }
    }

    /// `computed { nome = expr … }`: o estado derivado de um bloco. Cada entrada é
    /// uma expressão, uma por linha ou separadas por vírgula; vira
    /// `<computed><prop name value="{expr}"/></computed>`.
    pub fn computed_block(&mut self, line: u32) -> Res<Node> {
        self.bump(); // `{`
        let mut decls: Vec<Node> = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("este `{` do `computed` nunca é fechado"),
                Some('}') => {
                    self.bump();
                    break;
                }
                Some(',') => {
                    self.bump();
                    continue;
                }
                _ => {}
            }
            let l = self.line;
            let nome = self.ident();
            self.skip_ws()?;
            if nome.is_empty() || self.peek() != Some('=') {
                return self.err_hint(
                    "esperava `nome = expressão` dentro de `computed { … }`",
                    "computed { total = len(@itens)  ·  vazio = @total == 0 }",
                );
            }
            self.bump();
            let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
            let raw = self.expression_source(&[',', '}', '\n'])?;
            let src = raw.trim();
            if src.is_empty() {
                return self.err(format!("o computed `{nome}` está sem expressão"));
            }
            if let Err(e) = crate::expr::parse(src) {
                return Err(Error {
                    line: l0,
                    col: c0 + e.pos as u32,
                    msg: format!("expressão inválida no computed `{nome}`: {}", e.msg),
                    hint: Some("para quebrar uma expressão em várias linhas, use parênteses"),
                });
            }
            if decls.iter().any(|d| attr_de(d, "name") == Some(&nome)) {
                return self.err(format!("o computed `{nome}` foi declarado duas vezes"));
            }
            let attr = |name: &str, value: String| Attr {
                name: name.into(),
                value,
                line: l,
            };
            decls.push(Node {
                tag: "prop".into(),
                attrs: vec![attr("name", nome), attr("value", format!("{{{src}}}"))],
                text: None,
                children: Vec::new(),
                line: l,
                end_line: l,
            });
        }
        Ok(Node {
            tag: "computed".into(),
            attrs: Vec::new(),
            text: None,
            children: decls,
            line,
            end_line: self.line,
        })
    }

    /// `match @x { "a" { … } "b", "c" { … } else { … } }`: açúcar para a cadeia
    /// `if`/`else if`/`else` sobre o mesmo sujeito. Os padrões são literais.
    pub fn match_chain(&mut self, line: u32) -> Res<Vec<Node>> {
        const FORMA: &str = "match @estado { \"erro\" { … } \"ok\", \"live\" { … } else { … } }";
        let raw = self.expression_source(&['{'])?;
        let sujeito = raw.trim().to_string();
        if let Err(e) = crate::expr::parse(&sujeito) {
            return self.err_hint(format!("sujeito do `match` inválido: {}", e.msg), FORMA);
        }
        self.bump(); // `{`
        let mut ramos: Vec<Node> = Vec::new();
        let mut vistos: Vec<crate::expr::Valor> = Vec::new();
        loop {
            self.skip_ws()?;
            match self.peek() {
                None => return self.err("este `{` do `match` nunca é fechado"),
                Some('}') => {
                    self.bump();
                    break;
                }
                _ => {}
            }
            let l = self.line;
            let m = self.mark();
            let senao = self.ident() == "else";
            let attrs = if senao {
                self.skip_ws()?;
                if ramos.is_empty() {
                    return self.err_hint("`else` num `match` sem nenhum padrão antes", FORMA);
                }
                if self.peek() != Some('{') {
                    return self.err_hint("esperava `{` depois do `else`", FORMA);
                }
                vec![Attr {
                    name: "else".into(),
                    value: String::new(),
                    line: l,
                }]
            } else {
                self.reset(m);
                let raw = self.expression_source(&['{', '}'])?;
                if self.peek() != Some('{') {
                    return self.err_hint("esperava `padrão { … }` no `match`", FORMA);
                }
                let mut padroes: Vec<String> = Vec::new();
                for p in split_args(raw.trim()) {
                    let p = p.trim();
                    let Ok(crate::expr::Expr::Lit(v)) = crate::expr::parse(p) else {
                        return self.err_hint(
                            format!("`{p}` não é um padrão do `match`: use um texto entre aspas, um número, `true` ou `false`"),
                            FORMA,
                        );
                    };
                    if vistos.contains(&v) {
                        return self.err(format!("o padrão `{p}` aparece duas vezes no `match`"));
                    }
                    vistos.push(v);
                    padroes.push(p.to_string());
                }
                let cond = match padroes.as_slice() {
                    [] => return self.err_hint("ramo do `match` sem padrão", FORMA),
                    [um] => format!("{{({sujeito}) == {um}}}"),
                    varios => format!("{{({sujeito}) in [{}]}}", varios.join(", ")),
                };
                vec![Attr {
                    name: if ramos.is_empty() { "if" } else { "else_if" }.into(),
                    value: cond,
                    line: l,
                }]
            };
            let (children, end_line) = self.block()?;
            ramos.push(Node {
                tag: "template".into(),
                attrs,
                text: None,
                children,
                line: l,
                end_line,
            });
            if senao {
                self.skip_ws()?;
                if self.peek() != Some('}') {
                    return self.err_hint("o `else` tem de ser o último ramo do `match`", FORMA);
                }
            }
        }
        if ramos.is_empty() {
            return self.err_hint(format!("`match` da linha {line} sem nenhum ramo"), FORMA);
        }
        self.casos.push(Casos {
            linha: line,
            primeiro: (ramos[0].line, ramos[0].attrs[0].value.clone()),
            sujeito,
            literais: vistos,
            senao: ramos.last().is_some_and(|r| attr_de(r, "else").is_some()),
        });
        Ok(ramos)
    }

    /// A lista de itens de um atributo de palavras (`class`, `size`, `padding`):
    /// nomes, números, `@chaves` e strings, unidos por espaço.
    pub fn lista_de_itens(&mut self) -> Res<String> {
        let (l0, c0) = (self.line, (self.pos - self.line_start + 1) as u32);
        // O `[` de abertura sai antes: `expression_source` conta o `]` que fecha o
        // `[` que ele mesmo viu, e o terminador da lista nunca chegava (a varredura
        // ia até o fim do arquivo).
        self.bump();
        let raw = self.expression_source(&[']'])?;
        if self.peek() != Some(']') {
            return self.err("faltou o `]` na lista");
        }
        self.bump();
        let mut out = String::new();
        for item in split_args(&raw) {
            let i = item.trim();
            if i.is_empty() {
                continue;
            }
            let pedaco = if let Some(k) = i.strip_prefix('@') {
                if !crate::expr::eh_caminho(k) {
                    return Err(Error {
                        line: l0,
                        col: c0,
                        msg: format!("`{i}` na lista de classes não é uma chave"),
                        hint: Some("class = [btn, btn--primary, @classe_extra]"),
                    });
                }
                format!("{{{k}}}")
            } else if i.starts_with('"') {
                i.trim_matches('"').to_string()
            } else if i
                .chars()
                .all(|c| Self::is_ident(c) || c == '.' || c.is_ascii_digit())
            {
                i.to_string()
            } else {
                return Err(Error {
                    line: l0,
                    col: c0,
                    msg: format!("`{i}` não é um nome de classe"),
                    hint: Some("class = [btn, btn--primary, @classe_extra]"),
                });
            };
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(&pedaco);
        }
        Ok(out)
    }

    /// Uma `::attr = …` de uma via foi escrita de propósito: o `:` ali é o de
    /// expressão, não o de ligação, e o `check_bindings` não pode pedir outro.
    pub fn uma_via_escrita(&self, nome: &str) -> bool {
        self.uma_via.iter().any(|n| n == nome)
    }

    pub fn word_is(&self, w: &str) -> bool {
        self.starts_with(w) && !self.peek_at(w.chars().count()).is_some_and(Self::is_ident)
    }

    pub fn operand(&mut self) -> Res<Operand> {
        match self.peek() {
            Some('@') => {
                self.bump();
                let braced = self.peek() == Some('{');
                if braced {
                    self.bump();
                }
                let name = self.ref_name();
                if name.is_empty() {
                    return self.err("esperava o nome de uma chave depois do `@`");
                }
                if braced {
                    if self.peek() != Some('}') {
                        return self.err("`@{` sem o `}` que o fecha");
                    }
                    self.bump();
                }
                Ok(Operand::Ref(name))
            }
            Some('"') => {
                self.string(false)?;
                Ok(Operand::Lit)
            }
            Some(c) if Self::is_ident(c) => {
                self.ident();
                Ok(Operand::Lit)
            }
            _ => self.err("esperava `@chave`, uma string ou um nome"),
        }
    }

    /// Nome de chave depois de um `@`: letras, dígitos, `_` e `.` (caminho,
    /// `@c.id`) — mas o `.` só conta se vier mais nome depois, para a frase
    /// "vale @preco." não engolir o ponto final.
    pub fn ref_name(&mut self) -> String {
        let mut s = String::new();
        while let Some(c) = self.peek() {
            let ok = c.is_alphanumeric()
                || c == '_'
                || (c == '.'
                    && self
                        .peek_at(1)
                        .is_some_and(|n| n.is_alphanumeric() || n == '_'));
            if !ok {
                break;
            }
            s.push(c);
            self.bump();
        }
        s
    }

    // — each —

    pub fn each(&mut self, line: u32) -> Res<Node> {
        self.skip_ws()?;
        let items = match self.operand()? {
            Operand::Ref(n) => n,
            Operand::Lit => {
                return self.err_hint("`each` quer uma `@lista`", "each @servicos as s { … }");
            }
        };
        self.skip_ws()?;
        if !self.word_is("as") {
            return self.err("esperava `as` depois da lista: `each @itens as item { … }`");
        }
        self.ident();
        self.skip_ws()?;
        let var = self.ident();
        if var.is_empty() {
            return self.err("esperava o nome da variável depois do `as`");
        }
        self.skip_ws()?;
        // Os atributos do `foreach` (`fallback`, `on_reorder`…) vão entre
        // parênteses, depois da variável: `each @itens as item(fallback = X) { … }`.
        let mut body_attrs = Vec::new();
        if self.peek() == Some('(') {
            body_attrs = self.attrs("")?.0;
            // `key = id`: a identidade estável do item — hoje, a chave do arrasto
            // (`reorder_key`), que é onde o motor usa identidade por item.
            for a in &mut body_attrs {
                if a.name == "key" {
                    a.name = "reorder_key".into();
                }
            }
            self.skip_ws()?;
        }
        if self.peek() != Some('{') {
            return self.err("esperava `{` depois do `each`");
        }
        let (children, end_line) = self.block()?;
        let mut attrs = vec![
            Attr {
                name: "items".into(),
                value: items,
                line,
            },
            Attr {
                name: "var".into(),
                value: var,
                line,
            },
        ];
        attrs.extend(body_attrs);
        Ok(Node {
            tag: "foreach".into(),
            attrs,
            text: None,
            children,
            line,
            end_line,
        })
    }

    // — valores —

    /// O valor de um `nome =`. Entre aspas, ou nu até o espaço, a `,` ou o `)` —
    /// e um `//` no meio de um nu é comentário (a primeira armadilha da spec).
    pub fn value(&mut self) -> Res<String> {
        match self.peek() {
            // `"""…"""` é prosa: o espaço em branco colapsa como num texto
            // HTML, então a quebra de linha é livre.
            Some('"') if self.starts_with("\"\"\"") => Ok(collapse(&self.string(false)?.0)),
            // `l"""…"""` são LINHAS: as quebras ficam e a indentação comum sai.
            // Não é "raw" (o `@nome` continua interpolando): o `l` só avisa que a
            // quebra de linha é conteúdo, ao contrário do `"""` acima.
            Some('l') if self.starts_with("l\"\"\"") => {
                self.bump(); // o `l`
                let corpo = lines_block(&self.string(true)?.0);
                Ok(self.interpola(&corpo))
            }
            Some('"') => Ok(self.string(false)?.0),
            None | Some(',' | ')') => self.err("esperava um valor depois do `=`"),
            _ => {
                let mut raw = String::new();
                while let Some(c) = self.peek() {
                    if c.is_whitespace() || c == ',' || c == ')' || self.starts_with("//") {
                        break;
                    }
                    raw.push(c);
                    self.bump();
                }
                Ok(self.interpola(&raw))
            }
        }
    }

    /// Uma string `"…"` ou `"""…"""`. Devolve o conteúdo já interpolado e a
    /// linha em que ela termina.
    pub fn string(&mut self, raw_body: bool) -> Res<(String, u32)> {
        let (sline, scol) = (self.line, (self.pos - self.line_start + 1) as u32);
        let unclosed = Error {
            line: sline,
            col: scol,
            msg: "string nunca fechada".into(),
            hint: None,
        };
        let mut raw = String::new();
        if self.starts_with("\"\"\"") {
            for _ in 0..3 {
                self.bump();
            }
            loop {
                if self.starts_with("\"\"\"") {
                    for _ in 0..3 {
                        self.bump();
                    }
                    break;
                }
                match self.bump() {
                    Some(c) => raw.push(c),
                    None => return Err(unclosed),
                }
            }
        } else {
            self.bump();
            loop {
                match self.bump() {
                    Some('"') => break,
                    Some('\\') if matches!(self.peek(), Some('"' | '\\')) => {
                        raw.push(self.bump().unwrap());
                    }
                    Some(c) => raw.push(c),
                    None => return Err(unclosed),
                }
            }
        }
        if raw_body {
            return Ok((raw, self.line));
        }
        Ok((self.interpola(&raw), self.line))
    }
}

/// O padrão de um `T?` sem valor: a expressão `null`. Guardado, é o texto vazio com a
/// tag de JSON, e o avaliador o lê de volta como ausente (`??` cede, `is empty` vale).
pub const NULO: &str = "{(null)}";

/// `action` ou `component` em qualquer lugar do tipo.
pub fn leva_acao(t: &Tipo) -> bool {
    match t {
        Tipo::Acao | Tipo::Componente => true,
        Tipo::Lista(t) | Tipo::Mapa(t) | Tipo::Opcional(t) => leva_acao(t),
        Tipo::Objeto(campos) => campos.iter().any(|(_, t)| leva_acao(t)),
        _ => false,
    }
}

/// O tipo que um literal de `state { … }` declara.
pub fn tipo_do_valor(v: &str) -> &'static str {
    let t = v.trim();
    if t == "true" || t == "false" {
        "bool"
    } else if !t.is_empty() && t.parse::<f64>().is_ok() {
        "number"
    } else if t.starts_with('[') {
        "list"
    } else if t.starts_with('{') {
        "object"
    } else {
        "string"
    }
}

/// Um `nome = valor` de `state { … }` vira a `prop` marcada `estado` do contrato.
pub fn estado_decl(nome: &str, valor: &str, line: u32) -> Node {
    Node {
        tag: "prop".into(),
        attrs: vec![
            Attr {
                name: "name".into(),
                value: nome.to_string(),
                line,
            },
            Attr {
                name: "default".into(),
                value: valor.to_string(),
                line,
            },
            Attr {
                name: "type".into(),
                value: tipo_do_valor(valor).into(),
                line,
            },
            Attr {
                name: "estado".into(),
                value: String::new(),
                line,
            },
        ],
        text: None,
        children: Vec::new(),
        line,
        end_line: line,
    }
}

// — ViewModel —

/// O resultado de materializar um ViewModel, para os passes seguintes do dessugar.
pub struct VmDessugado {
    /// Os nomes de `computed` e de `queries`: ler `@nome` vale, vincular um widget a ele (`::value
    /// = @nome`) não — é o que [`conferir_vinculo_de_derivado`] barraria.
    pub derivados: Vec<String>,
    /// Os comandos que têm `can` — os que desabilitam o próprio botão (ver
    /// [`injetar_can`]).
    pub can: Vec<String>,
}

/// Onde um `viewmodel` foi encontrado decide se ele é declaração legal. A posição
/// vale porque o `viewmodel` descreve o componente que É o arquivo: um declarado
/// inline (`component(name = SemX)` no `resources` de outro) não tem arquivo nenhum
/// de que o `src` seja relativo.
#[derive(Clone, Copy, PartialEq)]
pub enum OndeVm {
    /// Filho direto da casca `component` do arquivo.
    Casca,
    /// Filho do `resources` dessa casca (onde o `viewmodel` NÃO mora: é só para o erro).
    ResourcesDaCasca,
    /// Qualquer outro lugar.
    Outro,
}

/// Acha os `viewmodel` do arquivo e confere a forma e o lugar. Erro de parse com a
/// linha do autor, como todo o resto do dessugar.
/// O `}` que fecha o bloco Luau que começa em `ini` (logo depois do `{` de abertura), ou
/// `None` se nunca fecha. Chaves dentro de comentário (`--`, `--[[ ]]`), de string
/// (`"…"`, `'…'`, `` `…` ``) e de colchete longo (`[[ ]]`, `[=[ ]=]`) não contam.
pub fn fim_do_bloco_luau(c: &[char], ini: usize) -> Option<usize> {
    let longo = |i: usize| -> Option<usize> {
        if c.get(i) != Some(&'[') {
            return None;
        }
        let mut n = 0;
        while c.get(i + 1 + n) == Some(&'=') {
            n += 1;
        }
        (c.get(i + 1 + n) == Some(&'[')).then_some(n)
    };
    let fecha_longo = |mut j: usize, n: usize| -> Option<usize> {
        while j < c.len() {
            if c[j] == ']'
                && (0..n).all(|k| c.get(j + 1 + k) == Some(&'='))
                && c.get(j + 1 + n) == Some(&']')
            {
                return Some(j + n + 2);
            }
            j += 1;
        }
        None
    };
    let mut i = ini;
    let mut fundo = 1usize;
    while i < c.len() {
        match c[i] {
            '-' if c.get(i + 1) == Some(&'-') => {
                if let Some(n) = longo(i + 2) {
                    i = fecha_longo(i + 4 + n, n)?;
                } else {
                    while i < c.len() && c[i] != '\n' {
                        i += 1;
                    }
                }
            }
            q @ ('"' | '\'' | '`') => {
                i += 1;
                while i < c.len() && c[i] != q {
                    if c[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
                i += 1;
            }
            '[' if longo(i).is_some() => {
                let n = longo(i)?;
                i = fecha_longo(i + 2 + n, n)?;
            }
            '{' => {
                fundo += 1;
                i += 1;
            }
            '}' => {
                fundo -= 1;
                if fundo == 0 {
                    return Some(i);
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// De onde vem o ViewModel: do arquivo `src = …` ou do corpo `{ … }` escrito no próprio
/// `.gv` (com a linha onde o corpo começa).
pub enum OrigemVm {
    Src(String),
    Corpo(String, u32),
}

pub fn procurar_viewmodel(nodes: &[Node], onde: OndeVm) -> Res<Vec<(u32, OrigemVm)>> {
    let mut out = Vec::new();
    for n in nodes {
        let filho = match n.tag.as_str() {
            "viewmodel" => {
                if onde == OndeVm::ResourcesDaCasca {
                    return Err(Error {
                        line: n.line,
                        col: 1,
                        msg: "viewmodel não fica dentro do resources".into(),
                        hint: Some(
                            "o ViewModel é o comportamento do componente, não um recurso: ponha-o no nível do \
                             component, ao lado do resources (`component { resources { … } viewmodel { … } … }`)",
                        ),
                    });
                }
                if onde != OndeVm::Casca {
                    return Err(Error {
                        line: n.line,
                        col: 1,
                        msg: "viewmodel não é declaração deste lugar".into(),
                        hint: Some(
                            "viewmodel só vale direto no component que É o arquivo — um componente declarado \
                             inline não tem arquivo de que o src seja relativo",
                        ),
                    });
                }
                if !out.is_empty() {
                    return Err(Error {
                        line: n.line,
                        col: 1,
                        msg: "mais de um viewmodel no mesmo componente".into(),
                        hint: Some("um ViewModel por componente; o segundo já não é o estado dele"),
                    });
                }
                if let Some(t) = &n.text {
                    // O ViewModel no próprio `.gv`: `viewmodel { … }`.
                    if !n.attrs.is_empty() {
                        return Err(Error {
                            line: n.line,
                            col: 1,
                            msg: "viewmodel com corpo não leva atributos".into(),
                            hint: Some("ou `viewmodel(src = \"x.vm.luau\")`, ou `viewmodel { … }`"),
                        });
                    }
                    if !n.children.is_empty() {
                        return Err(Error {
                            line: n.line,
                            col: 1,
                            msg: "viewmodel não tem filhos".into(),
                            hint: Some(
                                "o corpo é a tabela Luau: `viewmodel { state = {…}, commands = {…} }`",
                            ),
                        });
                    }
                    out.push((n.line, OrigemVm::Corpo(t.value.clone(), t.line)));
                    continue;
                }
                let Some(src) = attr_de(n, "src") else {
                    return Err(Error {
                        line: n.line,
                        col: 1,
                        msg: "viewmodel precisa de src ou de um corpo".into(),
                        hint: Some("viewmodel(src = \"domains.vm.luau\") ou viewmodel { … }"),
                    });
                };
                if let Some(a) = n.attrs.iter().find(|a| a.name != "src") {
                    return Err(Error {
                        line: a.line,
                        col: 1,
                        msg: format!("atributo '{}' desconhecido no viewmodel", a.name),
                        hint: Some("o viewmodel só leva src"),
                    });
                }
                if !n.children.is_empty() {
                    return Err(Error {
                        line: n.line,
                        col: 1,
                        msg: "viewmodel não tem corpo".into(),
                        hint: Some("o corpo do ViewModel é o arquivo .vm.luau"),
                    });
                }
                out.push((n.line, OrigemVm::Src(src.to_string())));
                continue;
            }
            // A casca do arquivo: `component` sem `name` na raiz do arquivo. Com
            // `name` é declaração inline → o `resources` dela não é o da casca.
            "component" if attr_de(n, "name").is_none() && onde == OndeVm::Outro => OndeVm::Casca,
            "resources" if onde == OndeVm::Casca => OndeVm::ResourcesDaCasca,
            _ => onde,
        };
        out.extend(procurar_viewmodel(&n.children, filho)?);
    }
    Ok(out)
}

/// Materializa o estado do ViewModel: cada campo de `state` do `.vm.luau` vira um
/// `prop(nome, default = …, type = …, estado)` no contrato do componente — o mesmo
/// que [`estado_decl`] produz para um `state { }` escrito no `.gv`.
///
/// Fazer isto AQUI, e não no `eval`, é o que dá ao ViewModel a máquina de estado que
/// o motor já tem para o `state {}`: `tem_estado` vale, `vincular_estado` redireciona
/// o `::value = @nome` sem nunca ouvir falar de viewmodel, o valor entra na
/// `assinatura_estado` que vai na chave do cache, e o dono das ações sai
/// `Comp@@<inst>::acao` — que é como o `route_to_owner` acha a instância. Roda antes
/// de [`fundir_estado`] e de [`vincular_estado`] por esse motivo.
///
/// O `src` é reescrito para o caminho resolvido (a chave do `AssetSource`): assim o
/// registro, adiante, carrega o módulo na VM da tela sem refazer a conta. Ver
/// `docs/PLANO_VIEWMODEL.md`, seção 0.1.
pub fn materializar_viewmodel(nodes: &mut [Node], leitura: &dyn Leitura) -> Res<VmDessugado> {
    let achados = procurar_viewmodel(nodes, OndeVm::Outro)?;
    let Some((linha, origem)) = achados.first() else {
        return Ok(VmDessugado {
            derivados: Vec::new(),
            can: Vec::new(),
        });
    };
    if !leitura.obrigatoria() {
        return Ok(VmDessugado {
            derivados: Vec::new(),
            can: Vec::new(),
        });
    }
    let (declaracao, chave_inline) = match origem {
        OrigemVm::Src(src) => (
            leitura
                .ler(src)
                .map_err(|m| Error {
                    line: *linha,
                    col: 1,
                    msg: m,
                    hint: None,
                })?
                .ok_or_else(|| Error {
                    line: *linha,
                    col: 1,
                    msg: "viewmodel num template que não veio de arquivo".into(),
                    hint: Some(
                        "um ViewModel é um arquivo `.vm.luau` ao lado do `.gv`; um template embutido em Rust não tem onde lê-lo",
                    ),
                })?,
            None,
        ),
        OrigemVm::Corpo(corpo, linha_do_corpo) => {
            let (chave, d) = leitura
                .ler_inline(corpo, *linha_do_corpo)
                .map_err(|m| Error {
                    line: *linha,
                    col: 1,
                    msg: m,
                    hint: None,
                })?
                .ok_or_else(|| Error {
                    line: *linha,
                    col: 1,
                    msg: "viewmodel num template que não veio de arquivo".into(),
                    hint: Some(
                        "um template embutido em Rust não tem de onde resolver o `require` do ViewModel",
                    ),
                })?;
            (d, Some(chave))
        }
    };
    let casca = nodes
        .iter_mut()
        .find(|n| n.tag == "component" && attr_de(n, "name").is_none())
        .expect("procurar_viewmodel só devolve achado com casca");

    // O `state { }` do `.gv` e o `state` do ViewModel são a mesma máquina escrita em
    // dois lugares — os nomes colidiriam sem explicação. Um por arquivo.
    //
    // Olha as DUAS formas de estado do contrato: o bloco `state` ainda cru (esta
    // função roda antes de `fundir_estado`, que é quem o converte em `prop(…,
    // estado)`) e o `prop` já marcado — que é o que um arquivo escrito na forma
    // explícita (`props { prop(nome, default, estado) }`) produz.
    let tem_estado_do_arquivo = casca.children.iter().any(|c| {
        c.tag == "state"
            || (c.tag == "props"
                && c.children
                    .iter()
                    .any(|p| p.attrs.iter().any(|a| a.name == "estado")))
    });
    if tem_estado_do_arquivo {
        return Err(Error {
            line: *linha,
            col: 1,
            msg: "componente com viewmodel não leva state { }".into(),
            hint: Some("o estado do componente é o `state` do .vm.luau"),
        });
    }
    let proprias: Vec<&String> = casca
        .children
        .iter()
        .filter(|c| c.tag == "props")
        .flat_map(|p| p.children.iter())
        .filter(|p| !p.attrs.iter().any(|a| a.name == "estado"))
        .filter_map(|p| p.attrs.iter().find(|a| a.name == "name").map(|a| &a.value))
        .collect();
    let linha = *linha;
    let erro = |msg: String, hint: &'static str| Error {
        line: linha,
        col: 1,
        msg,
        hint: Some(hint),
    };
    for c in &declaracao.consultas {
        let nome = &c.nome;
        if matches!(nome.as_str(), "props" | "errors" | "can" | "busy") {
            return Err(erro(
                format!("'{nome}' é nome reservado do estado do componente"),
                "props, errors, can e busy são as pastas que o motor monta",
            ));
        }
        // `window.reload()` iria para o motor, e não para a consulta.
        if ACOES_DO_MOTOR.contains(&nome.as_str()) {
            return Err(erro(
                format!("a consulta '{nome}' tem o nome de uma ação do motor"),
                "`nome.reload()` precisa de um nome que não seja window, dialog, audio…",
            ));
        }
        if proprias.contains(&nome) {
            return Err(erro(
                format!("'{nome}' é prop e consulta do mesmo componente"),
                "prop vem de quem usa; o dado da consulta é do componente",
            ));
        }
        for chave in &c.chaves {
            let existe = declaracao.estado.iter().any(|e| e.nome == *chave)
                || declaracao.e_derivado(chave)
                || proprias.contains(&chave);
            if !existe {
                return Err(erro(
                    format!("a consulta '{nome}' depende de '{chave}', que não existe"),
                    "`keys` leva nomes de campos do state, de computed ou de props declaradas",
                ));
            }
        }
    }
    for campo in &declaracao.estado {
        if campo.nome == "props"
            || campo.nome == "errors"
            || campo.nome == "can"
            || campo.nome == "busy"
        {
            return Err(Error {
                line: linha,
                col: 1,
                msg: format!("'{}' é nome reservado do estado do componente", campo.nome),
                hint: Some("props, errors, can e busy são as pastas que o motor monta"),
            });
        }
        if declaracao.e_derivado(&campo.nome) {
            return Err(Error {
                line: linha,
                col: 1,
                msg: format!("'{}' é state e computed ao mesmo tempo", campo.nome),
                hint: Some("um nome, um papel: ou é gravado, ou é derivado"),
            });
        }
        if proprias.iter().any(|p| **p == campo.nome) {
            return Err(Error {
                line: linha,
                col: 1,
                msg: format!("'{}' é prop e state do mesmo componente", campo.nome),
                hint: Some("prop vem de quem usa; state é do componente"),
            });
        }
    }

    // Injeta os `prop(…, estado)` no `props` da casca, criando o bloco se o arquivo
    // não escreveu nenhum. A linha reportada é a do `viewmodel`, não a do `.vm.luau`:
    // quem conserta o `.gv` precisa saber onde ele olha.
    //
    // O tipo vem do que o Lua DECLAROU, não de `tipo_do_valor(default)`: re-derivá-lo
    // do texto trocaria `version = "1.5"` por `number`, que é exatamente o tipo de
    // engano que o contrato existe para fechar.
    // Estado e derivados materializam juntos. Um derivado é gravado na MESMA chave
    // (`__estado.<inst>.<nome>`), e é o `prop(…, estado)` que põe a camada do contrato
    // essa chave na mão da view: sem ele, `@linha` leria uma chave global inexistente e
    // o valor calculado não apareceria em lugar nenhum. O padrão de um derivado é o
    // texto vazio (o tipo é o que a função devolver), e o default vai mesmo assim:
    // quem escreve `{…}` num computed é o `vm`, não o contrato.
    let nomes_materializados: Vec<(String, String, String)> = declaracao
        .estado
        .iter()
        .map(|c| (c.nome.clone(), c.default.clone(), c.tipo.clone()))
        .chain(
            declaracao
                .derivados
                .iter()
                .map(|n| (n.clone(), String::new(), String::new())),
        )
        // As três pastas de status que o motor monta por instância. Materializá-las é o
        // que faz a view ler `@errors.dominio`, `@can.publicar` e `@busy.publicar` pelo
        // MESMO caminho do estado — a chave existe (`__estado.<inst>.errors`, um JSON), só
        // que é da instância. Sem `prop(…, estado)` aqui, a view leria uma chave global e
        // duas linhas da mesma tela compartilhariam o erro do formulário.
        .chain(
            ["errors", "can", "busy"]
                .into_iter()
                .map(|n| (n.to_string(), String::new(), "object".to_string())),
        )
        .chain(declaracao.consultas.iter().map(|c| {
            (
                c.nome.clone(),
                crate::viewmodel::CONSULTA_INICIAL.to_string(),
                "object".to_string(),
            )
        }))
        .collect();
    let novos: Vec<Node> = nomes_materializados
        .iter()
        .map(|(nome, default, tipo)| {
            let mut attrs = vec![
                Attr {
                    name: "name".into(),
                    value: nome.clone(),
                    line: linha,
                },
                Attr {
                    name: "estado".into(),
                    value: String::new(),
                    line: linha,
                },
            ];
            // Um derivado não declara tipo: o que ele devolve manda.
            if !tipo.is_empty() {
                attrs.insert(
                    1,
                    Attr {
                        name: "type".into(),
                        value: tipo.clone(),
                        line: linha,
                    },
                );
            }
            // `{…}` num default é interpolado como template (`resolve_tipado`), e um
            // JSON de objeto tem chaves: nesses casos o padrão não vai no contrato —
            // quem o serve é o proxy `vm`, que lê o `.vm.luau` de verdade.
            if !default.contains('{') {
                attrs.push(Attr {
                    name: "default".into(),
                    value: default.clone(),
                    line: linha,
                });
            }
            if let Some((_, chave)) = declaracao.chaves.iter().find(|(n, _)| n == nome) {
                attrs.push(Attr {
                    name: "__chave".into(),
                    value: chave.clone(),
                    line: linha,
                });
            }
            Node {
                tag: "prop".into(),
                attrs,
                text: None,
                children: Vec::new(),
                line: linha,
                end_line: linha,
            }
        })
        .collect();
    match casca.children.iter_mut().find(|c| c.tag == "props") {
        Some(p) => p.children.extend(novos),
        None => casca.children.insert(0, props_block(novos, linha)),
    }

    // O caminho resolvido no lugar do escrito: é a chave com que o módulo é lido e
    // carregado, e gravá-la aqui evita refazer a resolução no registro.
    // O `viewmodel` mora no nível do component (é o comportamento dele, não um recurso), mas o
    // resto do motor o lê no `resources`: depois de resolvido, ele muda para lá.
    let mut vms: Vec<Node> = Vec::new();
    let mut resto = Vec::new();
    for c in std::mem::take(&mut casca.children) {
        if c.tag == "viewmodel" {
            vms.push(c);
        } else {
            resto.push(c);
        }
    }
    casca.children = resto;
    {
        for v in vms.iter_mut() {
            if let Some(a) = v.attrs.iter_mut().find(|a| a.name == "src") {
                a.value = declaracao.arquivo.clone();
            }
            // O corpo inline sai do nó: o que o motor carrega é a chave dele (o `src`).
            if chave_inline.is_some() && v.text.is_some() {
                v.text = None;
                v.attrs.push(Attr {
                    name: "src".into(),
                    value: declaracao.arquivo.clone(),
                    line: v.line,
                });
            }
            // Quais comandos têm `can`: é o que faz o `button` daquele comando se
            // desabilitar sozinho sem a tela escrever `disabled`. Vai no nó porque o
            // `eval` não conhece o `.vm.luau` — só o dessugar, que já o leu.
            let can = declaracao.can().join(",");
            if !can.is_empty() && v.attrs.iter().all(|a| a.name != "can") {
                v.attrs.push(Attr {
                    name: "can".into(),
                    value: can,
                    line: v.line,
                });
            }
        }
    }
    match casca.children.iter_mut().find(|c| c.tag == "resources") {
        Some(res) => res.children.extend(vms),
        None => {
            let (linha, fim) = vms.first().map(|v| (v.line, v.end_line)).unwrap_or((1, 1));
            casca.children.push(Node {
                tag: "resources".into(),
                attrs: Vec::new(),
                text: None,
                children: vms,
                line: linha,
                end_line: fim,
            });
        }
    }
    Ok(VmDessugado {
        derivados: declaracao
            .derivados
            .iter()
            .filter(|d| !declaracao.chaves.iter().any(|(n, _)| n == *d))
            .cloned()
            .chain(declaracao.consultas.iter().map(|c| c.nome.clone()))
            .collect(),
        can: declaracao.can(),
    })
}

/// Um bloco `props` com estas declarações — a mesma forma que `fundir_estado` usa
/// quando o arquivo escreveu só `state { }`.
pub fn props_block(decls: Vec<Node>, line: u32) -> Node {
    Node {
        tag: "props".into(),
        attrs: Vec::new(),
        text: None,
        children: decls,
        line,
        end_line: line,
    }
}

/// Um vínculo de widget a um nome DERIVADO (`::value = @summary`) escreveria na chave
/// que o motor recalcula, e o valor voltaria no turno seguinte como se nada tivesse
/// acontecido. Ler `@summary` vale; vincular, não. Mesmo espírito de
/// [`conferir_computed`], que já barra isso para um `computed { }` do arquivo.
pub fn conferir_vinculo_de_derivado(nodes: &[Node], derivados: &[String]) -> Res<()> {
    if derivados.is_empty() {
        return Ok(());
    }
    for n in nodes {
        if n.tag == "component" && attr_de(n, "name").is_some() {
            // Um componente aninhado tem o seu próprio estado e os seus derivados.
            continue;
        }
        for a in &n.attrs {
            if a.name.starts_with(':')
                && a.name != ":for_each"
                && !a.name.starts_with(":class")
                && derivados.iter().any(|d| d == &a.value)
            {
                return Err(Error {
                    line: a.line,
                    col: 1,
                    msg: format!("`{}` é calculado pelo ViewModel", a.value),
                    hint: Some(
                        "um computed é recalculado, e uma consulta é refeita: vincule um campo de state",
                    ),
                });
            }
        }
        conferir_vinculo_de_derivado(&n.children, derivados)?;
    }
    Ok(())
}

/// O nome de uma ação como ela chega no XML: `salvar` de `on_click = salvar()`,
/// `apagar` de `on_click = apagar(@i.id)` — o que vem depois do `(` é argumento.
pub fn nome_de_acao(valor: &str) -> &str {
    valor.split_once('(').map_or(valor, |(n, _)| n)
}

/// Um comando com `can` desabilita o botão sozinho. Em vez de uma regra nova no `eval`
/// (que não conhece o `.vm.luau`), o dessugar escreve no nó a ligação que já existiria
/// se a tela a tivesse escrito: `disabled = @can.<nome>` — a mesma forma que uma via
/// produz, e resolvida pela MESMA camada que resolve `@can` como chave da instância
/// (o `can` está materializado no contrato, então duas linhas da mesma tela têm cada
/// qual o seu).
///
/// `disabled =` escrito no nó vence: a passada só injeta onde não há nada. O mesmo vale
/// para o botão `type = submit` de um `form` cuja submissão é comando com `can` — a
/// etiqueta vai no `form`, o botão é quem precisa ficar apagado.
pub fn injetar_can(nodes: &mut [Node], can: &[String], submit: Option<&str>) {
    if can.is_empty() {
        return;
    }
    for n in nodes.iter_mut() {
        if n.tag == "component" && attr_de(n, "name").is_some() {
            // Outro componente, outro ViewModel, outro `can`.
            continue;
        }
        let mut submit: Option<String> = submit.map(str::to_string);
        if n.tag == "form" {
            submit = attr_de(n, "on_submit")
                .map(|v| nome_de_acao(v).to_string())
                .filter(|nome| can.iter().any(|c| c == nome));
        }
        let pedido = if n.tag == "button" {
            attr_de(n, "on_click")
                .map(|v| nome_de_acao(v).to_string())
                .or_else(|| submit.clone())
        } else {
            None
        };
        if let Some(nome) = pedido
            && can.iter().any(|c| c == &nome)
            && n.attrs.iter().all(|a| a.name != "disabled")
        {
            n.attrs.push(Attr {
                name: "disabled".into(),
                value: format!("{{!@can.{nome}}}"),
                line: n.line,
            });
        }
        injetar_can(&mut n.children, can, submit.as_deref());
    }
}

/// Junta o `state { … }` de um componente ao `props` dele — estado local e prop
/// compartilham o mesmo contrato no parser, e o que muda é só quem escreve: a
/// prop vem de quem usa, o estado é do componente (Frente 2 do `TODO.md`).
pub fn fundir_estado(nodes: &mut Vec<Node>) {
    for n in nodes {
        if n.children.is_empty() {
            continue;
        }
        let estados: Vec<Node> = n
            .children
            .iter()
            .filter(|c| c.tag == "state")
            .flat_map(|c| c.children.iter().cloned())
            .collect();
        // No lugar do `state` que havia, para o emissor continuar escrevendo cada
        // linha na linha do arquivo (ver o doc do módulo).
        let pos = n.children.iter().position(|c| c.tag == "state");
        n.children.retain(|c| c.tag != "state");
        if !estados.is_empty() {
            match n.children.iter_mut().find(|c| c.tag == "props") {
                Some(p) => p.children.extend(estados),
                None => {
                    let line = estados[0].line;
                    let props = Node {
                        tag: "props".into(),
                        attrs: Vec::new(),
                        text: None,
                        children: estados,
                        line,
                        end_line: line,
                    };
                    let i = pos.unwrap_or(0).min(n.children.len());
                    n.children.insert(i, props);
                }
            }
        }
        fundir_estado(&mut n.children);
    }
}

/// O prefixo da chave de contexto do estado de uma instância: o motor põe
/// `__inst` na camada do componente (o caminho da instância na árvore), e o
/// vínculo de um widget passa pelo interpolador — então `{__inst}` vira o id.
pub const PREFIXO_ESTADO: &str = "__estado.";

/// Um widget que lê uma chave **pelo nome** (`::value = @x`, `:items`…) a procura
/// no contexto global, e um `computed` não está lá: ficaria vazio em silêncio.
pub fn conferir_computed(nodes: &[Node], escopo: &mut Vec<String>) -> Res<()> {
    let base = escopo.len();
    for bloco in nodes.iter().filter(|n| n.tag == "computed") {
        escopo.extend(
            bloco
                .children
                .iter()
                .filter_map(|d| attr_de(d, "name").map(str::to_string)),
        );
    }
    for n in nodes {
        for a in &n.attrs {
            if a.name.starts_with(':') && a.name != ":for_each" && !a.name.starts_with(":class") {
                let raiz = a.value.split('.').next().unwrap_or_default();
                if escopo.iter().any(|c| c == raiz) {
                    return Err(Error {
                        line: a.line,
                        col: 1,
                        msg: format!(
                            "`{raiz}` é um computed: `{}` lê (ou grava) a chave pelo nome, no contexto",
                            a.name.trim_start_matches(':')
                        ),
                        hint: Some(
                            "ligue o widget a uma chave do contexto; o computed é só para ler",
                        ),
                    });
                }
            }
        }
        conferir_computed(&n.children, escopo)?;
    }
    escopo.truncate(base);
    Ok(())
}

/// Frente 2: dentro de um `component` com `state`, o vínculo de um widget a uma
/// chave do estado (`toggle(::checked = @aberto)`, que vira `:checked="aberto"`)
/// passa a apontar para a chave DA INSTÂNCIA, `__estado.{__inst}.aberto`. A
/// leitura (`@aberto`) não muda: o motor põe o valor da instância na camada.
/// Um `component` aninhado tem o seu próprio estado e não é tocado aqui.
pub fn vincular_estado(nodes: &mut [Node]) {
    for n in nodes.iter_mut() {
        if n.tag == "component" {
            let estado: Vec<(String, Option<String>)> = n
                .children
                .iter()
                .filter(|c| c.tag == "props")
                .flat_map(|p| p.children.iter())
                .filter(|pr| pr.attrs.iter().any(|a| a.name == "estado"))
                .filter_map(|pr| {
                    attr_de(pr, "name")
                        .map(|n| (n.to_string(), attr_de(pr, "__chave").map(str::to_string)))
                })
                .collect();
            if !estado.is_empty() {
                for c in n.children.iter_mut().filter(|c| c.tag != "props") {
                    reescreve_vinculos(c, &estado);
                }
            }
        }
        vincular_estado(&mut n.children);
    }
}

/// Um atributo que leva o NOME de uma chave sem exigir o `::`: sem tratá-lo como vínculo,
/// um `gauge(bands = faixas)` não enxergava o estado da instância, e um `popup(value = menu)`
/// o gravava na chave global.
fn chave_sem_marca(tag: &str, nome: &str) -> bool {
    !nome.starts_with(':')
        && !crate::bindings::is_binding(tag, nome)
        && crate::bindings::leva_chave(tag, nome)
}

/// A variável que um nó de laço (`each`, nas duas formas) põe no escopo.
fn variavel_do_laco(n: &Node) -> Option<String> {
    (n.tag == "foreach" || attr_de(n, ":for_each").is_some())
        .then(|| attr_de(n, "var"))
        .flatten()
        .map(str::to_string)
}

pub fn reescreve_vinculos(n: &mut Node, estado: &[(String, Option<String>)]) {
    if n.tag == "component" {
        return;
    }
    // Dentro do laço, a variável do `each` esconde o campo do estado de mesmo nome.
    let sem_a_variavel: Vec<(String, Option<String>)>;
    let estado = match variavel_do_laco(n) {
        Some(var) if estado.iter().any(|(e, _)| *e == var) => {
            sem_a_variavel = estado.iter().filter(|(e, _)| *e != var).cloned().collect();
            &sem_a_variavel
        }
        _ => estado,
    };
    let tag = n.tag.clone();
    for a in &mut n.attrs {
        // `@filme` ou `@filme.volume`: o estado é a raiz do caminho.
        let (raiz, resto) = match a.value.split_once('.') {
            Some((raiz, _)) => (raiz, &a.value[raiz.len()..]),
            None => (a.value.as_str(), ""),
        };
        if ((a.name.starts_with(':') && a.name != ":for_each" && !a.name.starts_with(":class"))
            || chave_sem_marca(&tag, &a.name))
            && let Some((_, chave)) = estado.iter().find(|(n, _)| *n == raiz)
        {
            a.value = match chave {
                Some(chave) => format!("{chave}{resto}"),
                None => format!("{PREFIXO_ESTADO}{{__inst}}.{raiz}{resto}"),
            };
        }
    }
    for c in &mut n.children {
        reescreve_vinculos(c, estado);
    }
}

/// A prop que o dessugar põe num `component(scope = parent)`: é por ela que o
/// `eval` sabe que as ações dele são do componente que o usa.
pub const PROP_ESCOPO_DO_PAI: &str = "__scope_parent";

/// `component(scope = parent)`: um pedaço de tela sem estado próprio que usa o de
/// quem o usa. O vínculo `::value = @nome` passa a perguntar, na avaliação, se o
/// pai tem um `nome` no estado (`__bind_nome`, posto na camada pela instância);
/// sem pai com ViewModel, continua a chave global.
pub fn herdar_escopo(nodes: &mut [Node]) -> Res<()> {
    for n in nodes.iter_mut().filter(|n| n.tag == "component") {
        let Some(pos) = n.attrs.iter().position(|a| a.name == "scope") else {
            continue;
        };
        let (valor, linha) = (n.attrs[pos].value.clone(), n.attrs[pos].line);
        let erro = |msg: &str, hint| Error {
            line: linha,
            col: 1,
            msg: msg.to_string(),
            hint: Some(hint),
        };
        if valor != "parent" {
            return Err(erro(
                "`scope` só aceita `parent`",
                "component(scope = parent)",
            ));
        }
        let mut proprias = Vec::new();
        for pr in n
            .children
            .iter()
            .filter(|c| c.tag == "props")
            .flat_map(|p| p.children.iter())
        {
            if attr_de(pr, "estado").is_some() {
                return Err(erro(
                    "`scope = parent` não leva estado próprio",
                    "tire o `state`/`viewmodel`, ou o `scope`",
                ));
            }
            proprias.extend(attr_de(pr, "name").map(str::to_string));
        }
        n.attrs.remove(pos);
        for c in n.children.iter_mut().filter(|c| c.tag != "props") {
            vincular_ao_pai(c, &proprias);
        }
        let marca = Node {
            tag: "prop".into(),
            attrs: [("name", PROP_ESCOPO_DO_PAI), ("default", "1")]
                .into_iter()
                .map(|(name, value)| Attr {
                    name: name.into(),
                    value: value.into(),
                    line: linha,
                })
                .collect(),
            text: None,
            children: Vec::new(),
            line: linha,
            end_line: linha,
        };
        match n.children.iter_mut().find(|c| c.tag == "props") {
            Some(p) => p.children.push(marca),
            None => n.children.insert(0, props_block(vec![marca], linha)),
        }
    }
    Ok(())
}

pub fn vincular_ao_pai(n: &mut Node, proprias: &[String]) {
    if n.tag == "component" {
        return;
    }
    let com_a_variavel: Vec<String>;
    let proprias = match variavel_do_laco(n) {
        Some(var) => {
            com_a_variavel = proprias.iter().cloned().chain([var]).collect();
            &com_a_variavel
        }
        None => proprias,
    };
    let tag = n.tag.clone();
    for a in &mut n.attrs {
        // A raiz é um nome simples; o resto do caminho pode ter um `{…}`.
        let raiz = a.value.split('.').next().unwrap_or_default().to_string();
        let simples = !raiz.is_empty() && raiz.chars().all(|c| c.is_alphanumeric() || c == '_');
        if (a.name.starts_with(':') || chave_sem_marca(&tag, &a.name))
            && a.name != ":for_each"
            && !a.name.starts_with(":class")
            && simples
            && !proprias.contains(&raiz)
        {
            a.value = format!("{{__bind_{raiz}|{raiz}}}{}", &a.value[raiz.len()..]);
        }
    }
    for c in &mut n.children {
        vincular_ao_pai(c, proprias);
    }
}

/// `row(each = @l as v, key = id)`: na forma curta o `key` é do laço — a mesma
/// identidade por item do `each … (key = id)` de bloco (Frente 5).
pub fn chave_do_each_curto(nodes: &mut [Node]) {
    for n in nodes.iter_mut() {
        if n.attrs.iter().any(|a| a.name == ":for_each") {
            for a in &mut n.attrs {
                if a.name == "key" {
                    a.name = "reorder_key".into();
                }
            }
        }
        chave_do_each_curto(&mut n.children);
    }
}

/// O que pode vir no lugar da lista de um `each`: uma `@chave` ou um literal
/// (que é erro).
pub enum Operand {
    Ref(String),
    Lit,
}

/// `{chave|padrão}`: um buraco cujo conteúdo tem um `|` que não é `||`. É o único
/// lugar da linguagem em que o `|` não é o ou, e a forma nova é a expressão com
/// `??` (Frente 10 do `TODO.md`).
pub fn tem_padrao_barra(v: &str) -> bool {
    let cs: Vec<char> = v.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] != '{' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let mut aspas: Option<char> = None;
        while j < cs.len() {
            match (aspas, cs[j]) {
                (None, '}') => break,
                (None, q @ ('"' | '\'')) => aspas = Some(q),
                (Some(q), c) if c == q => aspas = None,
                (None, '|') if cs.get(j + 1) != Some(&'|') && j > i + 1 && cs[j - 1] != '|' => {
                    return true;
                }
                _ => {}
            }
            j += 1;
        }
        i = (j + 1).min(cs.len());
    }
    false
}

/// As diretivas cujo valor É uma expressão sem precisar do `:` (Frente 10): o
/// `if`/`each` de bloco já são expressão, e a forma curta num nó segue igual.
/// O `default` de um `prop(…)` é a declaração do valor inicial
/// (`prop(name = itens, type = list, default = [])`), não um atributo de tela:
/// fica fora da regra "expressão pede `:`".
pub fn default_de_prop(tag: &str, attr: &str) -> bool {
    tag.eq_ignore_ascii_case("prop") && attr == "default"
}

pub const DIRECTIVAS_DE_EXPRESSAO: &[&str] =
    &["if", "else_if", "else-if", "each", "key", "unless", "when"];

/// Os atributos que aceitam `[…]` no lugar do texto separado por espaço
/// (Frente 10 do `TODO.md`): os pares de tamanho e a lista de classes, que é o
/// caso mais escrito. O `class` não está aqui porque já é tratado por nome.
pub const LISTAS_DE_PALAVRAS: &[&str] = &[
    "gestures",
    "features",
    "accepts",
    "size",
    "min_size",
    "max_size",
    "fixed_size",
    "padding",
    "margem",
    "anchor_rect",
];

/// Os argumentos de uma chamada, pela vírgula de fora de aspas, parênteses e
/// colchetes. Vazio → nenhum argumento.
pub fn split_args(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut atual = String::new();
    let mut prof = 0i32;
    let mut aspas: Option<char> = None;
    for c in raw.chars() {
        if let Some(q) = aspas {
            if c == q {
                aspas = None;
            }
            atual.push(c);
            continue;
        }
        match c {
            '"' | '\'' => aspas = Some(c),
            '(' | '[' => prof += 1,
            ')' | ']' => prof -= 1,
            ',' if prof == 0 => {
                out.push(std::mem::take(&mut atual).trim().to_string());
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    let fim = atual.trim().to_string();
    if !fim.is_empty() || !out.is_empty() {
        out.push(fim);
    }
    out
}

/// O `else` (e o `else_if`) **como atributo** vale para o irmão imediatamente
/// anterior, que precisa ter `if =` ou `else_if =`. Antes, um nó inserido entre
/// os dois mudava o sentido do `else` sem erro nenhum; agora a tela não
/// carrega, e o erro diz onde está o `else` e o que veio antes dele.
pub fn check_else_positions(irmaos: &[Node]) -> Res<()> {
    let tem = |n: &Node, nomes: &[&str]| n.attrs.iter().any(|a| nomes.contains(&a.name.as_str()));
    for (i, n) in irmaos.iter().enumerate() {
        let e_else = tem(n, &["else"]);
        let e_else_if = tem(n, &["else_if", "else-if"]);
        if !e_else && !e_else_if {
            continue;
        }
        let anterior = i.checked_sub(1).map(|j| &irmaos[j]);
        if anterior.is_some_and(|a| tem(a, &["if", "else_if", "else-if"])) {
            continue;
        }
        let qual = if e_else { "else" } else { "else_if" };
        let msg = match anterior {
            Some(a) => format!(
                "`{qual}` precisa vir logo depois de um irmão com `if =`; o irmão anterior (linha {}) é um `{}` sem condição",
                a.line, a.tag
            ),
            None => format!(
                "`{qual}` precisa vir logo depois de um irmão com `if =`, e é o primeiro do bloco"
            ),
        };
        return Err(Error {
            line: n.line,
            col: 1,
            msg,
            hint: Some(
                "mova o `else` para logo depois do nó com `if =`, ou use um bloco: `if cond { … } else { … }`",
            ),
        });
    }
    Ok(())
}

/// Junta as classes condicionais (`class:nome = expr`) ao `class` do elemento:
/// cada uma vira `{(expr) ? 'nome' : ''}` no fim da lista, que o motor já
/// interpola. Sem `class` no elemento, ela é criada.
pub fn merge_class_directives(attrs: Vec<Attr>) -> Vec<Attr> {
    if !attrs.iter().any(|a| a.name.starts_with("class:")) {
        return attrs;
    }
    let mut extra = String::new();
    let mut linha = None;
    let mut resto = Vec::with_capacity(attrs.len());
    for a in attrs {
        match a.name.strip_prefix("class:") {
            Some(classe) => {
                extra.push_str(&format!(" {{({}) ? '{classe}' : ''}}", a.value));
                linha.get_or_insert(a.line);
            }
            None => resto.push(a),
        }
    }
    match resto.iter_mut().find(|a| a.name == "class") {
        Some(c) => c.value.push_str(&extra),
        None => resto.push(Attr {
            name: "class".into(),
            value: extra.trim_start().to_string(),
            line: linha.unwrap_or(0),
        }),
    }
    resto
}

/// Prosa de um `"""`: sem espaço nas pontas, e cada sequência de espaço em branco
/// vira um espaço só (o `&nbsp;` fica), como `UiNode::normalize_text`.
pub fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut pending = false;
    for c in s.chars() {
        if c == '\u{A0}' {
            out.push(' ');
            pending = false;
        } else if c.is_whitespace() {
            pending = true;
        } else {
            if pending && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            pending = false;
            out.push(c);
        }
    }
    out
}

/// O corpo de um `l"""`: as quebras de linha são conteúdo e a indentação comum sai.
///
/// - a primeira linha some se for só espaço (o texto começa na linha seguinte ao
///   `l"""`), e a última também (a linha do `"""` que fecha, com o recuo dele);
/// - o recuo comum às linhas não vazias é removido — o que vier a mais fica, é o
///   que permite um YAML ou um JSON recuado dentro do texto;
/// - linha em branco fica vazia; `\r\n` vira `\n`.
///
/// Roda sobre o texto **cru**, antes do `@nome` ser interpolado.
pub fn lines_block(raw: &str) -> String {
    let mut ls: Vec<&str> = raw
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect();
    if ls.first().is_some_and(|l| l.trim().is_empty()) {
        ls.remove(0);
    }
    if ls.last().is_some_and(|l| l.trim().is_empty()) {
        ls.pop();
    }
    let recuo = ls
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| c.is_whitespace()).count())
        .min()
        .unwrap_or(0);
    ls.iter()
        .map(|l| {
            if l.trim().is_empty() {
                String::new()
            } else {
                l.chars().skip(recuo).collect()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// O caminho de um arquivo que o motor lê **na carga**, antes de haver contexto: o
/// `@` dele nunca pôde ser uma chave, e é o prefixo de biblioteca (ver
/// `crate::bibliotecas`). O `src` de um `image`/`svg` não está aqui: esse é
/// resolvido a cada avaliação e interpola.
pub fn caminho_de_carga(tag: &str, attr: &str) -> bool {
    matches!(
        (tag, attr),
        (
            "link" | "import" | "lazy_import" | "style",
            "href" | "src" | "from"
        ) | ("import", "path")
            | ("screen", "src")
    )
}

/// A regra 5: `@nome` / `@{nome}` viram `{nome}`; `@@` é um arroba literal.
/// Um `@` que não precede nome nem `{` fica como está (um e-mail não quebra).
pub fn interpolate(raw: &str) -> String {
    let cs: Vec<char> = raw.chars().collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < cs.len() {
        // `{ … }` é expressão (`src/expr.rs`) e fica como está: o `@` lá dentro é
        // da linguagem de expressão, não a regra 5 (virar `{nome}` aninharia
        // chaves). Respeita aspas, para um `'}'` num texto não fechar antes.
        if cs[i] == '{' {
            let mut j = i + 1;
            let mut aspas: Option<char> = None;
            while j < cs.len() {
                match (aspas, cs[j]) {
                    (None, '}') => break,
                    (None, q @ ('"' | '\'')) => aspas = Some(q),
                    (Some(q), c) if c == q => aspas = None,
                    _ => {}
                }
                j += 1;
            }
            let fim = (j + 1).min(cs.len());
            out.extend(&cs[i..fim]);
            i = fim;
            continue;
        }
        if cs[i] != '@' {
            out.push(cs[i]);
            i += 1;
            continue;
        }
        match cs.get(i + 1) {
            Some('@') => {
                out.push('@');
                i += 2;
            }
            Some('{') => match cs[i + 2..].iter().position(|&c| c == '}') {
                Some(end) => {
                    out.push('{');
                    out.extend(&cs[i + 2..i + 2 + end]);
                    out.push('}');
                    i += 2 + end + 1;
                }
                None => {
                    out.push('@');
                    i += 1;
                }
            },
            Some(&c) if c.is_alphanumeric() || c == '_' => {
                let mut j = i + 1;
                while j < cs.len()
                    && (cs[j].is_alphanumeric()
                        || cs[j] == '_'
                        || (cs[j] == '.'
                            && cs
                                .get(j + 1)
                                .is_some_and(|n| n.is_alphanumeric() || *n == '_')))
                {
                    j += 1;
                }
                out.push('{');
                out.extend(&cs[i + 1..j]);
                out.push('}');
                i = j;
            }
            _ => {
                out.push('@');
                i += 1;
            }
        }
    }
    out
}

// ─────────────────────────── emissor ───────────────────────────

/// O XML sendo escrito, com o contador de linha que garante a regra de ouro:
/// só se avança.
pub struct Out {
    pub buf: String,
    pub line: u32,
    /// Profundidade de tags **inline** (`prose`, `p`, `b`, `a`…) em que o emissor
    /// está. Dentro delas uma quebra de linha não pode virar texto: ver
    /// [`Out::quebra`].
    pub inline: u32,
}

impl Default for Out {
    fn default() -> Self {
        Self {
            buf: String::new(),
            line: 1,
            inline: 0,
        }
    }
}

/// Tags cujo conteúdo é texto corrido — o `prose` e tudo o que vive dentro dele. Num
/// `.gv` cada filho fica na própria linha, e no XML a quebra entre dois elementos é um
/// espaço: `b(content = "Ana")` seguido de `span(content = "!")` viraria "Ana !". Quem
/// escreve `.gv` põe o espaço **no texto** (`content = "Olá, "`), então a quebra de
/// formatação não pode contar. (`pre` fica de fora: lá o espaço é conteúdo.)
pub fn tag_inline(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "prose"
            | "p"
            | "b"
            | "strong"
            | "negrito"
            | "i"
            | "em"
            | "italico"
            | "itálico"
            | "code"
            | "codigo"
            | "código"
            | "u"
            | "underline"
            | "sublinhado"
            | "s"
            | "del"
            | "strike"
            | "tachado"
            | "a"
            | "span"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "blockquote"
            | "ul"
            | "ol"
            | "li"
            | "figure"
            | "figcaption"
            | "footer"
            | "cite"
    )
}

/// A que atributo corresponde o texto sem nome de `tag("…")`: `content`, nas tags que
/// **carregam** texto — as folhas (`text`, `markdown`, `b`, `i`, `a`, `span`…) e os
/// blocos de uma linha só (títulos, `li`, `figcaption`, `footer`, `cite`). Os
/// contêineres (`prose`, `p`, `ul`, `ol`, `blockquote`, `figure`) ficam de fora: o texto
/// vive nos filhos deles. Outras (`button` quer `text`, `textinput` quer
/// `placeholder`…) ficam de fora de propósito: lá "o texto" é ambíguo, e
/// `nome = valor` diz qual. O `button` (e o `choice` do `actions` de um `dialog`) entra com `text` (o rótulo);
/// os builtins `kbd` e `alert` entram com `keys` e `title`.
pub fn posicional(tag: &str) -> Option<&'static str> {
    let t = tag.to_ascii_lowercase();
    if matches!(t.as_str(), "button" | "choice") {
        return Some("text");
    }
    // Builtins de texto curto: `kbd("Ctrl+K")` é a tecla, `alert("Salvo")` é o
    // título do aviso. A forma com nome (`keys =`, `title =`) segue valendo.
    if t == "kbd" {
        return Some("keys");
    }
    if t == "alert" {
        return Some("title");
    }
    let carrega = matches!(t.as_str(), "text" | "texto" | "markdown" | "md")
        || (tag_inline(tag)
            && !matches!(
                t.as_str(),
                "prose" | "p" | "ul" | "ol" | "blockquote" | "figure"
            ));
    carrega.then_some("content")
}

impl Out {
    /// Leva a saída até a linha `line` (se já passou, não faz nada).
    pub fn at(&mut self, line: u32) {
        while self.line < line {
            self.buf.push('\n');
            self.line += 1;
        }
    }

    /// Escreve texto que pode conter quebras de linha, mantendo a contagem.
    pub fn push(&mut self, s: &str) {
        self.line += s.matches('\n').count() as u32;
        self.buf.push_str(s);
    }

    /// Como [`Out::at`], mas para as quebras **entre** nós: dentro de uma tag
    /// inline elas vão dentro de um comentário XML (`<!--\n-->`), que mantém a
    /// contagem de linhas e não vira texto.
    pub fn quebra(&mut self, line: u32) {
        if self.inline == 0 || self.line >= line {
            return self.at(line);
        }
        let n = (line - self.line) as usize;
        self.buf.push_str("<!--");
        self.buf.push_str(&"\n".repeat(n));
        self.buf.push_str("-->");
        self.line = line;
    }

    pub fn node(&mut self, n: &Node) {
        self.quebra(n.line);
        self.push(&format!("<{}", n.tag));
        for a in &n.attrs {
            self.at(a.line);
            self.push(&format!(" {}=\"{}\"", a.name, escape(&a.value, true)));
        }
        // `script`/`style` sempre abrem e fecham: o motor procura o ``,
        // então `script { src: "x" }` sem corpo não pode sair como `script`.
        let raw_tag = matches!(n.tag.as_str(), "script" | "style");
        if n.text.is_none() && n.children.is_empty() && !raw_tag {
            self.at(n.end_line);
            self.push("/>");
            return;
        }
        // O `>` só depois de alcançar a linha do texto: as quebras de linha
        // ficam DENTRO da tag de abertura (o XML as aceita), e não dentro do
        // corpo — que num `script`/`style` é código, e uma quebra a mais no
        // começo é conteúdo.
        if let Some(t) = &n.text {
            self.at(t.line);
        }
        self.push(">");
        if let Some(t) = &n.text {
            if matches!(n.tag.as_str(), "script" | "style") {
                self.push(&t.value);
            } else {
                self.push(&escape(&t.value, false));
            }
        }
        let inline = tag_inline(&n.tag);
        if inline {
            self.inline += 1;
        }
        for c in &n.children {
            self.node(c);
        }
        self.quebra(n.end_line);
        if inline {
            self.inline -= 1;
        }
        self.push(&format!("</{}>", n.tag));
    }
}

pub fn escape(s: &str, attr: bool) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' if attr => o.push_str("&quot;"),
            // Um `\n` num atributo viraria espaço no parser de XML; a linha
            // física, porém, tem de ser contada — então vai como referência.
            '\n' if attr => o.push_str("&#10;"),
            _ => o.push(c),
        }
    }
    o
}

// ─────────────────────────── testes da linguagem nova ───────────────────────────
//
// Cobrem as Frentes 1, 2, 6 e 10 do `TODO.md`: o `state`, os prefixos `:`/`::`, a
// classe condicional com ponto, a lista de classes, a chamada de ação e as formas
// antigas que continuam valendo — avisadas.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn props_e_state_anotados_viram_o_prop_de_sempre() {
        let src = "type Servico = {\n  id: number\n}\ntype Cor = \"a\" | \"b\"\ncomponent {\n  props {\n    servicos: {Servico}\n    cor: Cor = a\n    um: Servico?\n    livre: any = \"\"\n    on_abrir: action\n    prop(name = velha, type = bool, default = false)\n  }\n  state {\n    filtro: string = \"\", n: number = 3\n    sel: Servico? = null\n    tags: {string} = [\"x\", \"y\"]\n    velho = true\n  }\n  text(@filtro)\n}\n";
        let x = desugar(src).expect("parseia");
        for linha in [
            r#"<prop name="servicos" type="list"/>"#,
            r#"<prop name="cor" default="a" type="string"/>"#,
            r#"<prop name="um" default="{(null)}" type="object"/>"#,
            r#"<prop name="livre" default=""/>"#,
            r#"<prop name="on_abrir" type="action"/>"#,
            r#"<prop name="velha" type="bool" default="false"/>"#,
            r#"<prop name="filtro" default="" estado="" type="string"/>"#,
            r#"<prop name="n" default="3" estado="" type="number"/>"#,
            r#"<prop name="sel" default="{(null)}" estado="" type="object"/>"#,
            r#"name="tags" default="[&quot;x&quot;, &quot;y&quot;]""#,
        ] {
            assert!(x.contains(linha), "falta {linha}\n{x}");
        }
        assert!(!x.contains("Servico"), "{x}");
        // Cada linha do `.gv` continua na mesma linha do XML.
        let de = |s: &str, t: &str| s.lines().position(|l| l.contains(t));
        assert_eq!(de(&x, "name=\"cor\""), de(src, "cor: Cor"));
        assert_eq!(de(&x, "<text"), de(src, "text(@filtro)"));
    }

    #[test]
    fn anotacao_errada_e_erro_de_parse() {
        for (src, linha, trecho) in [
            ("type servico = { a: number }\n", 1, "maiúscula"),
            ("type A = string\ntype A = number\n", 2, "duas vezes"),
            ("type A = { x: lista<string> }\n", 1, "parâmetro"),
            ("type A = { f: action }\n", 1, "tipos de prop"),
            (
                "component {\n  type A = string\n  text(\"a\")\n}\n",
                2,
                "nível do arquivo",
            ),
            (
                "component {\n  state {\n    a: string\n  }\n}\n",
                3,
                "valor inicial",
            ),
            (
                "component {\n  state {\n    a: string = null\n  }\n}\n",
                3,
                "não aceita `null`",
            ),
            (
                "component {\n  state {\n    a: action = \"\"\n  }\n}\n",
                3,
                "tipos de prop",
            ),
            (
                "component {\n  state {\n    a: {any} = [{}]\n  }\n}\n",
                3,
                "valor inicial de uma lista",
            ),
            (
                "component {\n  props {\n    a: string | number\n  }\n}\n",
                3,
                "só de textos",
            ),
            // Fora de `props`, `state` e `type`, o `:` continua sendo o erro de sempre.
            ("column {\n  nome: string\n}\n", 2, "fora dos parênteses"),
        ] {
            let e = desugar(src).expect_err(src);
            assert_eq!(e.line, linha, "{src}: {}", e.message);
            assert!(e.message.contains(trecho), "{src}: {}", e.message);
        }
    }

    #[test]
    fn style_em_bloco_leva_o_css_cru() {
        let x = desugar(
            "screen {\n  style {\n    /* } */\n    .a { padding: 4; &:hover { color: #fff; } }\n    @media (max-width: 720) { .a { padding: 1; } }\n  }\n  text(\"x\")\n}\n",
        )
        .unwrap();
        assert!(x.contains("<style>\n    /* } */\n    .a {"), "{x}");
        assert!(
            x.contains("@media (max-width: 720) { .a { padding: 1; } }\n  </style>"),
            "{x}"
        );
        let y = desugar("screen { style(global = true) { .b { size: 2; } } text(\"x\") }").unwrap();
        assert!(
            y.contains("<style global=\"true\"> .b { size: 2; } </style>"),
            "{y}"
        );
    }

    #[test]
    fn chave_que_falta_no_style_aponta_a_regra() {
        let e = desugar(
            "screen {\n  resources {\n    style {\n      .a {\n        padding: 4;\n      .b {\n        size: 1;\n      }\n    }\n  }\n  text(\"x\")\n}\n",
        )
        .unwrap_err();
        assert_eq!(e.line, 4, "{e:?}");
        let e = desugar("screen {\n  style {\n    .a { padding: 4;\n").unwrap_err();
        assert_eq!(e.line, 3, "{e:?}");
    }

    #[test]
    fn style_em_string_e_forma_antiga() {
        let src = "screen {\n  style \"\"\" .a { padding: 4; } \"\"\"\n  text(\"x\")\n}\n";
        let e = desugar_em_com(src, "a.gv", true, None).unwrap_err();
        assert_eq!(e.line, 2);
        assert!(desugar_em_com(src, "a.gv", false, None).is_ok());
    }

    fn d(src: &str) -> String {
        desugar(src).unwrap_or_else(|e| panic!("{}\n{src}", e.message))
    }

    #[test]
    fn state_vira_prop_marcada_no_props() {
        let x = d(r#"component(name = Cartao) {
  state {
    aberto = false,
    total = 0,
    titulo = "",
    itens = [],
  }
  text("@titulo")
}"#);
        assert!(x.contains("<props>"), "{x}");
        assert!(x.contains(r#"name="aberto""#), "{x}");
        assert!(
            x.contains(r#"default="false""#) && x.contains(r#"type="bool""#),
            "{x}"
        );
        assert!(x.contains(r#"type="number""#), "{x}");
        assert!(x.contains(r#"type="list""#), "{x}");
        assert!(x.contains(r#"estado="""#), "{x}");
        // O `state` não desenha nada: vira declaração do componente.
        assert!(!x.contains("<state>"), "{x}");
    }

    #[test]
    fn vinculo_com_nome_dinamico_continua_vinculo() {
        // O nome da chave vem de uma prop: `popover(:value = @k)` liga à chave cujo
        // nome está em `k` — não é uma via.
        let x = d("popover(:value = @chave_do_popover) { text(\"x\") }");
        assert!(x.contains(r#":value="{chave_do_popover}""#), "{x}");
        // Num atributo que não é vínculo, `:attr = @x` segue sendo uma via.
        let y = d("progressbar(:max = @total)");
        assert!(!y.contains(":max"), "{y}");
    }

    #[test]
    fn ligacao_antiga_com_nome_montado_continua_valendo() {
        // O rustploy escreve assim, num `each`: a chave do campo leva o índice.
        let x = d("input(:value = campo_@v.idx, on_change = field:campo_@v.idx)");
        assert!(x.contains(r#":value="campo_{v.idx}""#), "{x}");
    }

    #[test]
    fn vinculo_ao_estado_aponta_para_a_instancia() {
        let x = d(r#"component(name = Cartao) {
  state { aberto = false }
  column {
    toggle(::checked = @aberto)
    textinput(::value = @nome)
    text("@aberto")
  }
}"#);
        assert!(x.contains(r#":checked="__estado.{__inst}.aberto""#), "{x}");
        // Chave que não é do estado continua global.
        assert!(x.contains(r#":value="nome""#), "{x}");
    }

    #[test]
    fn vinculo_a_um_campo_do_estado_leva_o_caminho() {
        let x = d(r#"component(name = Cartao) {
  state { filme = null, linha = null }
  column {
    slider(::value = @filme.volume)
    each @linhas as linha (key = id) { textinput(::value = @linha.nome) }
  }
}"#);
        assert!(
            x.contains(r#":value="__estado.{__inst}.filme.volume""#),
            "{x}"
        );
        // A variável do `each` esconde o campo do estado de mesmo nome.
        assert!(x.contains(r#":value="linha.nome""#), "{x}");
        let x = d(r#"component(name = Peca, scope = parent) {
  props { largo: bool = false }
  column {
    slider(::value = @filme.volume)
    each @linhas as linha (key = id) { textinput(::value = @linha.nome) }
  }
}"#);
        assert!(x.contains(r#":value="{__bind_filme|filme}.volume""#), "{x}");
        assert!(x.contains(r#":value="linha.nome""#), "{x}");
    }

    #[test]
    fn state_se_funde_com_um_props_escrito_a_mao() {
        let x = d(r#"component(name = Cartao) {
  props {
    prop(name = rotulo, type = string)
  }
  state { aberto = true }
  text("x")
}"#);
        assert_eq!(x.matches("<props>").count(), 1, "{x}");
        assert!(
            x.contains(r#"name="rotulo""#) && x.contains(r#"name="aberto""#),
            "{x}"
        );
    }

    #[test]
    fn dois_pontos_sao_uma_via_e_dobres_sao_o_vinculo() {
        // `:attr = expr` — o atributo recebe o valor da expressão.
        // (a linguagem não tem aritmética: a expressão é de escolha.)
        let x = d(r#"progressbar(:value = @ok ? @a : @b)"#);
        assert!(x.contains(r#"value="{@ok ? @a : @b}""#), "{x}");
        assert!(!x.contains(":value"), "{x}");
        // `::attr = @chave` — a ligação nos dois sentidos, pelo NOME.
        let y = d(r#"textinput(::value = @form.nome)"#);
        assert!(y.contains(r#":value="form.nome""#), "{y}");
    }

    #[test]
    fn a_forma_antiga_de_ligacao_ainda_funciona_e_e_avisada() {
        let mut p = Parser::new(r#"textinput(:value = nome)"#);
        let nodes = p.file().unwrap();
        let xml = {
            let mut o = Out::default();
            for n in &nodes {
                o.node(n);
            }
            o.buf
        };
        assert!(xml.contains(r#":value="nome""#), "{xml}");
        assert!(
            p.avisos.iter().any(|(_, f, _)| *f == "ligacao-nu"),
            "{:?}",
            p.avisos
        );
    }

    #[test]
    fn vinculo_em_campo_que_nao_e_campo_e_erro() {
        let e = desugar(r#"text(::text = @x)"#).unwrap_err();
        assert!(e.message.contains("não é um campo"), "{e}");
    }

    #[test]
    fn classe_condicional_com_ponto() {
        let x = d(r#"row(:class.ativa = @view == @alvo)"#);
        // Fundida ao `class` como sempre, pela porta de trás.
        assert!(
            x.contains(r#"class="{(@view == @alvo) ? 'ativa' : ''}""#),
            "{x}"
        );
        // A forma antiga continua valendo, e é avisada.
        let mut p = Parser::new(r#"row(class:ativa = @view)"#);
        p.file().unwrap();
        assert!(
            p.avisos.iter().any(|(_, f, _)| *f == "class-diretiva"),
            "{:?}",
            p.avisos
        );
    }

    #[test]
    fn lista_de_classes() {
        let x = d(r#"row(class = [btn, btn--primary, @extra]) { text("oi") }"#);
        assert!(x.contains(r#"class="btn btn--primary {extra}""#), "{x}");
    }

    #[test]
    fn sombra_de_each_e_de_prop_pela_arvore() {
        let src = r#"component(name = Lista) {
  props {
    prop(name = item, type = string)
    prop(name = titulo, type = string, shadow = true)
  }
  state { aberto = false }
  column {
    each @grupos as g {
      each @g.itens as g {
        text("@g")
      }
    }
    text("x", each = @outros as item)
    each @soltos as livre {
      text("@livre")
    }
  }
}"#;
        let ns = nomes_declarados(src).unwrap();
        let ach = |n: &str, linha: u32| {
            ns.iter()
                .find(|d| d.nome == n && d.linha == linha)
                .unwrap_or_else(|| panic!("{n}@{linha}: {ns:?}"))
        };
        assert_eq!(ach("item", 3).tipo, TipoDeNome::Prop);
        assert!(ach("titulo", 4).sombra_ok);
        assert_eq!(ach("aberto", 6).tipo, TipoDeNome::Estado);
        assert!(ach("g", 8).esconde.is_none());
        // O `each` de dentro esconde o de fora — a linha do de fora vai na mensagem.
        assert!(
            ach("g", 9)
                .esconde
                .as_deref()
                .is_some_and(|e| e.contains("linha 8")),
            "{ns:?}"
        );
        // A forma curta também é laço, e esconde a prop do componente.
        assert!(
            ach("item", 13)
                .esconde
                .as_deref()
                .is_some_and(|e| e.contains("prop `item`")),
            "{ns:?}"
        );
        assert!(ach("livre", 14).esconde.is_none());
    }

    #[test]
    fn embutido_na_forma_de_chamada_nao_e_acao_nua() {
        let mut p = Parser::new(
            "item(label = \"A\", on_click = tray.open())\nbutton(\"x\", on_click = window.resize(\"nw\"))",
        );
        p.file().unwrap();
        assert!(
            !p.avisos.iter().any(|(_, f, _)| *f == "acao-nua"),
            "{:?}",
            p.avisos
        );
        // A forma antiga de um embutido do motor continua AVISADA (não é erro desde
        // a 0.171): o `fmt --migrate` a reescreve, mas o prefixo do motor com alvo
        // (`"audio:play:x"`) segue aceito.
        let mut q = Parser::new("item(label = \"A\", on_click = tray:open)");
        q.file().unwrap();
        assert!(
            q.avisos.iter().any(|(_, f, _)| *f == "acao-embutida"),
            "a forma antiga continua avisada: {:?}",
            q.avisos
        );
    }

    #[test]
    fn acao_nua_e_avisada_e_a_chamada_nao() {
        let mut p = Parser::new("button(\"S\", on_click = salvar)");
        p.file().unwrap();
        assert!(
            p.avisos.iter().any(|(_, f, _)| *f == "acao-nua"),
            "{:?}",
            p.avisos
        );
        let mut q = Parser::new("button(\"S\", on_click = salvar(@id, true))");
        q.file().unwrap();
        assert!(
            !q.avisos.iter().any(|(_, f, _)| *f == "acao-nua"),
            "{:?}",
            q.avisos
        );
        // A chamada sem argumento é a forma canônica do `on_click = salvar`.
        let x = d("button(\"S\", on_click = salvar())");
        assert!(x.contains(r#"on_click="salvar""#), "{x}");
    }

    #[test]
    fn forma_antiga_e_erro_num_arquivo() {
        for (src, trecho) in [
            ("button(\"S\", on_click = salvar)", "ação é sempre chamada"),
            ("textinput(:value = nome)", "::attr = @nome"),
            ("text(\"a\", class:x = @v)", "class"),
            ("text(\"a {x|nada}\")", "??"),
            ("button(\"S\", disabled = @a && @b)", ":"),
        ] {
            let e = desugar_em_com(src, "t.gv", true, None).unwrap_err();
            assert!(
                e.message.contains("não é mais aceito"),
                "{src}: {}",
                e.message
            );
            assert!(e.message.contains(trecho), "{src}: {}", e.message);
            assert!(
                e.hint
                    .as_deref()
                    .is_some_and(|h| h.contains("fmt --migrate"))
            );
            // A válvula: com o aviso, carrega como antes.
            assert!(desugar_em_com(src, "t.gv", false, None).is_ok(), "{src}");
        }
        // Só avisadas: o bool como texto e o embutido do motor com alvo.
        for src in [
            "text(\"a\", if = @x == \"true\")",
            "button(\"T\", on_click = \"audio:play:curto\")",
            "prop(name = itens, type = list, default = [])",
        ] {
            assert!(desugar_em_com(src, "t.gv", true, None).is_ok(), "{src}");
        }
        // A forma nova passa.
        let ok = "textinput(::value = @nome, on_change = salvar())";
        assert!(desugar_em_com(ok, "t.gv", true, None).is_ok());
    }

    #[test]
    fn bool_como_texto_e_avisado() {
        for (src, forma) in [
            (r#"text("a", if = @x == "true")"#, "bool-como-texto"),
            (r#"text("a", if = "{x|nenhum}")"#, "padrao-barra"),
            (
                r#"button("S", disabled = @a && @b)"#,
                "expressao-sem-dos-pontos",
            ),
        ] {
            let mut p = Parser::new(src);
            p.file().unwrap_or_else(|e| panic!("{src}: {}", e.msg));
            assert!(
                p.avisos.iter().any(|(_, f, _)| *f == forma),
                "{src}: {:?}",
                p.avisos
            );
        }
    }

    #[test]
    fn coalescencia_e_lista_no_atributo() {
        let x = d(r#"text(:content = @a ?? "nada")"#);
        assert!(x.contains(r#"content="{@a ?? &quot;nada&quot;}"#), "{x}");
        let y = desugar("row(size = [1280, 820])").unwrap();
        // Par numérico: `[` é expressão pela heurística de sempre, e a lista vira
        // JSON — quem quer o par escrito vai de `size = "1280 820"` ou do `fmt`.
        assert!(y.contains("size="), "{y}");
    }

    #[test]
    fn a_regra_de_ouro_vale_para_as_formas_novas() {
        // Cada linha do `.gv` emite na mesma linha do XML: os erros apontam para o
        // arquivo que o autor escreveu, inclusive com `state` e `::`.
        let src = r#"app(id = x) {
  screen(principal) {
    textinput(
      ::value = @form.nome,
    )
    state {
      aberto = false,
    }
  }
}"#;
        let xml = d(src);
        assert_eq!(
            xml.matches('\n').count(),
            src.matches('\n').count(),
            "{xml}"
        );
        assert!(xml.contains(":value=\"form.nome\""), "{xml}");
    }

    #[test]
    fn desugar_nao_perde_as_formas_de_sempre() {
        let x = d(r#"each @itens as i(class = linha) {
  button("Apagar", on_click = apagar(@i.id))
  text("{@i.nome}", if = @i.visivel && !@i.apagando)
}"#);
        assert!(x.contains(r#"on_click="apagar({json(@i.id)})""#), "{x}");
        assert!(x.contains("foreach"), "{x}");
    }
}
