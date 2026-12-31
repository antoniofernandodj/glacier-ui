//! Runner de testes da camada Luau — o que está por trás de `glacier test`.
//!
//! Um teste é um arquivo `*.test.luau` (ou `*_test.luau`). Ele roda numa VM com
//! TODOS os globais do motor e as extensões do app (`lua_extension`), mais:
//!
//! - cada função global `test_*` é um teste (descoberta pelo nome, na ordem em
//!   que aparece no arquivo; aparece no relatório como um caminho Rust,
//!   `pasta::arquivo::test_x`, e cada um sai assim que termina); `setup()`, se existir, roda antes de cada um;
//! - `assert_eq / assert_ne / assert_nil / assert_not_nil / assert_true /
//!   assert_false / assert_has / assert_match / assert_fails / assert_complete`,
//!   sempre `(obtido, esperado)`, e `each(casos, fn)` para tabela de casos;
//! - `fail(msg)`;
//! - o comentário `---` logo acima de um `test_*` é a documentação dele (ver
//!   `doc_above`): aparece com `-vv` e **sempre** quando o teste falha;
//! - `component(caminho, ctx_inicial?)`: carrega um `.gv`/`.gv` com `script`
//!   como o motor carregaria e devolve um objeto com `:call(acao, valor?)`,
//!   `:get(chave)`, `:set(chave, valor)`, `:data()`, `:toasts()` e
//!   `:eval(código)` (roda um trecho Luau **na VM do componente**, para injetar o
//!   que o handler usa — um `State.api` falso —, e só ali enxerga o `ctx` e o
//!   `require` dele) e `:answer(valor)` (responde o diálogo em que o handler
//!   suspendeu — `confirm`, `prompt`, `open_dialog` — e o retoma). O `ctx` inicial e o
//!   `:set` aceitam tabelas (viram JSON, como `ctx.x = {...}` num script). Um handler
//!   que falha **lança** o erro (em produção ele viraria um toast); `:missing()`
//!   avalia o template contra o `ctx` de agora e devolve as chaves que o markup
//!   **lê e ninguém publicou** (ver `missing_keys`);
//! - a **árvore avaliada**: `:render()`, `:texts()`, `:buttons()`, `:find(q)`,
//!   `:find_all(q)`, `:set_viewport(w, h)` e `:style(no)` (ver `no_para_lua`),
//!   mais `assert_renders(caminho)` e `assert_has_text`/`assert_has_button`
//!   (e os `assert_no_*`). Cada chamada reavalia a tela do zero contra o `ctx`
//!   de agora.
//!
//! `require` funciona como no app (relativo ao arquivo de teste), então módulos
//! Luau puros testam-se só com `require` + `assert_*`.
//!
//! O `fetch` não é resolvido aqui: o handler roda até a suspensão e para. Um
//! diálogo (`confirm`, `prompt`, `open_dialog`) também para o handler, mas dá para
//! respondê-lo com `:answer(valor)`.

use crate::component::{PropsMontadas, VmChamada};
use mlua::{AnyUserData, LuaSerdeExt, MultiValue, ObjectLike};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use mlua::{Lua, UserData, UserDataMethods, Value};

use super::LuauComponent;
use crate::ContextMap;
use crate::asset_source::DiskAssets;
use crate::component::Context;
use crate::ctx_types::{Tag, texto_para_numero};

const TEST_PRELUDE: &str = include_str!("testing.luau");

/// Variável de ambiente que faz o app rodar os testes em vez de abrir janela
/// (lida por `GlacierDaemon::run`). Vazia = todos os testes; senão, o caminho
/// de um arquivo ou diretório. `GLACIER_TEST_FILTER` filtra pelo nome do teste.
pub const ENV_VAR: &str = "GLACIER_TEST";
/// Filtro opcional por trecho do nome do teste.
pub const ENV_FILTER: &str = "GLACIER_TEST_FILTER";
/// Nível de verbosidade (`-v` = 1, `-vv` = 2, `-vvv` = 3).
pub const ENV_VERBOSE: &str = "GLACIER_TEST_VERBOSE";
/// `1` esconde os logs (`print`, `console.*`) dos testes (`-s`).
pub const ENV_SILENT: &str = "GLACIER_TEST_SILENT";

/// Como o relatório é impresso.
///
/// | nível | mostra |
/// |---|---|
/// | 0 | uma linha por arquivo; as falhas por inteiro |
/// | 1 (`-v`) | o nome de cada teste |
/// | 2 (`-vv`) | + a documentação (`---`) de cada teste |
/// | 3 (`-vvv`) | + o tempo de cada teste e o stacktrace das falhas |
///
/// Os logs que o teste escreveu (`print`, `console.*`) aparecem em todos os
/// níveis, a não ser com `silent` (`-s`). A falha mostra sempre a documentação,
/// a linha e o obtido/esperado.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub verbosity: u8,
    pub silent: bool,
}

impl Options {
    fn from_env() -> Self {
        Self {
            verbosity: std::env::var(ENV_VERBOSE)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            silent: std::env::var(ENV_SILENT).is_ok_and(|v| v == "1"),
        }
    }
}

/// Resultado agregado de uma execução.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub passed: usize,
    pub failed: usize,
    /// Arquivos que nem carregaram (erro de sintaxe, `require` quebrado…).
    pub broken_files: usize,
}

impl Summary {
    pub fn ok(&self) -> bool {
        self.failed == 0 && self.broken_files == 0
    }
}

/// Acha os arquivos de teste: o próprio `target` se for arquivo; senão,
/// recursivamente, tudo que termina em `.test.luau`/`_test.luau`. Sem `target`,
/// procura em `views/` e `tests/`.
pub fn discover(target: Option<&str>) -> Vec<PathBuf> {
    let roots: Vec<PathBuf> = match target {
        Some(t) if !t.is_empty() => vec![PathBuf::from(t)],
        _ => vec![PathBuf::from("views"), PathBuf::from("tests")],
    };
    let mut found = Vec::new();
    for root in roots {
        walk(&root, &mut found);
    }
    found.sort();
    found
}

fn is_test_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".test.luau") || n.ends_with("_test.luau"))
}

fn walk(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        // Um arquivo dado explicitamente roda mesmo sem o sufixo de convenção.
        out.push(path.to_path_buf());
    } else if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk(&p, out);
            } else if is_test_file(&p) {
                out.push(p);
            }
        }
    }
}

/// Roda os testes e imprime o relatório. Devolve o código de saída do processo.
pub fn run_cli(target: Option<&str>, filter: Option<&str>, opts: Options) -> i32 {
    let files = discover(target);
    if files.is_empty() {
        eprintln!("nenhum arquivo *.test.luau encontrado (procurei em views/ e tests/)");
        return 1;
    }
    let mut total = Summary::default();
    for file in &files {
        let s = run_file(file, filter, opts);
        total.passed += s.passed;
        total.failed += s.failed;
        total.broken_files += s.broken_files;
    }
    println!(
        "\n{} passaram, {} falharam{}",
        paint(Green, &total.passed.to_string()),
        paint(
            if total.failed > 0 { Red } else { Green },
            &total.failed.to_string()
        ),
        if total.broken_files > 0 {
            format!(", {} arquivo(s) não carregaram", total.broken_files)
        } else {
            String::new()
        }
    );
    if total.ok() { 0 } else { 1 }
}

/// Entrada para o gancho do `GlacierDaemon::run`: lê as variáveis de ambiente.
pub fn run_from_env() -> Option<i32> {
    let target = std::env::var(ENV_VAR).ok()?;
    let filter = std::env::var(ENV_FILTER).ok().filter(|f| !f.is_empty());
    Some(run_cli(
        Some(&target),
        filter.as_deref(),
        Options::from_env(),
    ))
}

/// O que o runner Luau devolve por teste.
#[derive(Debug, Default)]
struct Outcome {
    name: String,
    ok: bool,
    /// Linha da definição do `test_*`.
    line: Option<i64>,
    /// A asserção que falhou (`assert_eq`…), se foi uma.
    kind: Option<String>,
    detail: String,
    /// Linha do `assert_*` que falhou.
    assert_line: Option<i64>,
    trace: String,
    ms: f64,
    logs: Vec<String>,
}

impl Outcome {
    fn from_lua(r: &mlua::Table) -> Self {
        Self {
            name: r.get("name").unwrap_or_default(),
            ok: r.get("ok").unwrap_or(false),
            line: r.get("line").ok(),
            kind: r.get("kind").ok(),
            detail: r.get("detail").unwrap_or_default(),
            assert_line: r.get("assert_line").ok(),
            trace: r.get("trace").unwrap_or_default(),
            ms: r.get("ms").unwrap_or_default(),
            logs: r
                .get::<mlua::Table>("logs")
                .map(|t| t.sequence_values::<String>().flatten().collect())
                .unwrap_or_default(),
        }
    }
}

/// A documentação de um teste: os `---` consecutivos imediatamente acima da
/// linha `line` (1-based) de `source`, sem o marcador. Vazia se não houver.
///
/// O Luau não tem docstring; o comentário `---` é a convenção que o `luau-lsp`
/// já mostra no hover. O runner lê o texto do arquivo, então não custa nada em
/// execução.
pub fn doc_above(source: &str, line: usize) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut doc = Vec::new();
    let mut i = line.saturating_sub(1);
    while i > 0 {
        let t = lines[i - 1].trim_start();
        // `----` é régua de comentário, não documentação.
        match t.strip_prefix("---") {
            Some(rest) if !rest.starts_with('-') => {
                doc.push(
                    rest.strip_prefix(' ')
                        .unwrap_or(rest)
                        .trim_end()
                        .to_string(),
                );
            }
            _ => break,
        }
        i -= 1;
    }
    doc.reverse();
    doc
}

/// O primeiro parágrafo de uma documentação (até a primeira linha em branco).
fn first_paragraph(doc: &[String]) -> &[String] {
    let end = doc.iter().position(|l| l.is_empty()).unwrap_or(doc.len());
    &doc[..end]
}

/// Os `test_*` definidos mais de uma vez no arquivo: a segunda definição
/// sobrescreve a primeira em silêncio, e quem lê o texto consegue avisar.
fn duplicate_tests(source: &str) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut dups: Vec<String> = Vec::new();
    for line in source.lines() {
        let Some(rest) = line.trim_start().strip_prefix("function test_") else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if seen.contains(&name) {
            if !dups.contains(&name) {
                dups.push(name);
            }
        } else {
            seen.push(name);
        }
    }
    dups
}

/// Roda um arquivo de teste e imprime o relatório (ver [`Options`]).
pub fn run_file(path: &Path, filter: Option<&str>, opts: Options) -> Summary {
    let mut summary = Summary::default();
    let script = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            println!("{}\n  ✗ não consegui ler: {e}", path.display());
            summary.broken_files = 1;
            return summary;
        }
    };
    let path_str = path.to_string_lossy().into_owned();
    let install = |lua: &Lua| -> mlua::Result<()> {
        lua.load(TEST_PRELUDE).set_name("<glacier test>").exec()?;
        install_component(lua)
    };
    let comp = match LuauComponent::build_with(
        &script,
        path_str.clone(),
        path_str.clone(),
        path,
        Arc::new(DiskAssets),
        Some(&install),
    ) {
        Ok(c) => c,
        Err(e) => {
            println!("{}\n  ✗ não carregou: {e}", path.display());
            summary.broken_files = 1;
            return summary;
        }
    };
    let run: mlua::Function = match comp.luau.globals().get("__glacier_run") {
        Ok(f) => f,
        Err(e) => {
            println!("{}\n  ✗ {e}", path.display());
            summary.broken_files = 1;
            return summary;
        }
    };
    // O cabeçalho sai antes do primeiro teste; cada resultado, assim que termina.
    println!("{}", path.display());
    flush();
    for dup in duplicate_tests(&script) {
        println!("  aviso: test_{dup} é definida mais de uma vez; só a última roda");
    }
    let tally = Rc::new(Cell::new((0usize, 0usize)));
    let emit = {
        let tally = Rc::clone(&tally);
        let script = script.clone();
        let path = path.to_path_buf();
        comp.luau.create_function(move |_, r: mlua::Table| {
            let o = Outcome::from_lua(&r);
            let (p, f) = tally.get();
            tally.set(if o.ok { (p + 1, f) } else { (p, f + 1) });
            print_outcome(&path, &script, &o, opts);
            flush();
            Ok(())
        })
    };
    let emit = match emit {
        Ok(f) => f,
        Err(e) => {
            println!("  {} {e}", paint(Red, "✗"));
            summary.broken_files = 1;
            return summary;
        }
    };
    // Um `storage` vazio por teste, numa pasta temporária que some no fim do
    // arquivo: o que um teste grava não vaza para o próximo nem para o
    // `.glacier-storage` de quem desenvolve o app.
    let storage_base = std::env::temp_dir().join(format!(
        "glacier-test-storage-{}-{}",
        std::process::id(),
        module_prefix(path).replace(['/', ':', '.'], "_")
    ));
    let contador = Rc::new(Cell::new(0usize));
    let fresh_storage = {
        let base = storage_base.clone();
        let contador = Rc::clone(&contador);
        comp.luau.create_function(move |_, ()| {
            let n = contador.get() + 1;
            contador.set(n);
            let dir = base.join(n.to_string());
            let _ = std::fs::create_dir_all(&dir);
            super::set_test_storage(Some(dir));
            Ok(())
        })
    };
    let fresh_storage = match fresh_storage {
        Ok(f) => f,
        Err(e) => {
            println!("  {} {e}", paint(Red, "✗"));
            summary.broken_files = 1;
            return summary;
        }
    };
    let resultado = run.call::<()>((filter, module_prefix(path), emit, fresh_storage));
    super::set_test_storage(None);
    let _ = std::fs::remove_dir_all(&storage_base);
    if let Err(e) = resultado {
        println!("  {} {e}", paint(Red, "✗"));
        summary.broken_files = 1;
    }
    (summary.passed, summary.failed) = tally.get();

    if opts.verbosity == 0 {
        println!(
            "  {} {}{}",
            summary.passed,
            paint(Green, "✓"),
            if summary.failed > 0 {
                format!("  {} {}", summary.failed, paint(Red, "✗"))
            } else {
                String::new()
            }
        );
    }
    summary
}

/// O caminho de módulos de um arquivo de teste, no estilo Rust: os diretórios
/// acima e o nome do arquivo sem o sufixo (`tests/format/dashboard.test.luau` →
/// `format::dashboard`). A raiz `tests/`/`views/` não conta.
fn module_prefix(path: &Path) -> String {
    let rel = std::env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(cwd).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| path.to_path_buf());
    let mut parts: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if parts.len() > 1 && matches!(parts[0].as_str(), "tests" | "views") {
        parts.remove(0);
    }
    if let Some(last) = parts.last_mut() {
        for suffix in [".test.luau", "_test.luau", ".luau"] {
            if let Some(stem) = last.strip_suffix(suffix) {
                *last = stem.to_string();
                break;
            }
        }
    }
    parts.join("::")
}

#[derive(Clone, Copy)]
enum Tint {
    Green,
    Red,
    Yellow,
    Gray,
}
use Tint::*;

/// Cores só em terminal (ou com `FORCE_COLOR`); `NO_COLOR` desliga.
fn color_enabled() -> bool {
    use std::io::IsTerminal;
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            return false;
        }
        std::env::var_os("FORCE_COLOR").is_some_and(|v| !v.is_empty() && v != "0")
            || std::io::stdout().is_terminal()
    })
}

fn paint(tint: Tint, text: &str) -> String {
    if !color_enabled() {
        return text.to_string();
    }
    let code = match tint {
        Green => "32",
        Red => "31",
        Yellow => "33",
        Gray => "38;5;250",
    };
    format!("\x1b[{code}m{text}\x1b[0m")
}

/// Sem isto o relatório fica retido no buffer quando a saída é um pipe.
fn flush() {
    use std::io::Write;
    let _ = std::io::stdout().flush();
}

/// Imprime um teste conforme o nível de verbosidade.
fn print_outcome(path: &Path, script: &str, o: &Outcome, opts: Options) {
    let doc = o
        .line
        .map(|l| doc_above(script, l as usize))
        .unwrap_or_default();
    let logs = !opts.silent && !o.logs.is_empty();
    let timing = if opts.verbosity >= 3 {
        format!("  ({:.1} ms)", o.ms)
    } else {
        String::new()
    };

    if o.ok {
        if opts.verbosity >= 1 {
            println!("  {} {}{timing}", paint(Green, "✓"), paint(Yellow, &o.name));
            if opts.verbosity >= 2 {
                for l in first_paragraph(&doc) {
                    println!("      {}", paint(Gray, l));
                }
            }
        } else if logs {
            println!("  · {}", paint(Yellow, &o.name));
        }
    } else {
        let onde = o
            .line
            .map(|l| format!("   {}:{l}", path.display()))
            .unwrap_or_default();
        println!(
            "  {} {}{onde}{timing}",
            paint(Red, "✗"),
            paint(Yellow, &o.name)
        );
        for l in &doc {
            println!("      {}", paint(Gray, l.trim_end()));
        }
        if !doc.is_empty() {
            println!();
        }
        let em = o
            .assert_line
            .map(|l| format!(" (linha {l})"))
            .unwrap_or_default();
        match &o.kind {
            Some(kind) => println!("      {}", paint(Red, &format!("{kind}{em}"))),
            None if !em.is_empty() => println!("      {}", paint(Red, &format!("erro{em}"))),
            None => {}
        }
        for l in o.detail.lines() {
            // `detail` das asserções já vem com 2 espaços de recuo.
            println!("      {}", paint(Red, l));
        }
        if opts.verbosity >= 3 {
            let trace = o.trace.trim();
            if !trace.is_empty() {
                println!("      stacktrace:");
                // Os quadros do próprio runner (`glacier(test)`) não ajudam ninguém.
                for l in trace.lines().filter(|l| !l.contains("<glacier test>")) {
                    println!("        {}", l.trim());
                }
            }
        }
    }
    if logs {
        for entry in &o.logs {
            for l in entry.lines() {
                println!("      │ {l}");
            }
        }
    }
}

/// Um componente carregado por `component(...)`, com o contexto que ele muta.
struct TestComponent {
    comp: LuauComponent,
    /// O arquivo de onde veio, para o `:missing()` reavaliar o template.
    path: String,
    /// O contexto, com o tipo de cada chave que o script (ou `:set`) gravou.
    data: RefCell<ContextMap>,
    toasts: RefCell<Vec<(String, String)>>,
    /// O viewport de `:set_viewport(w, h)`; `None` = o do motor (o padrão).
    viewport: Cell<Option<(f32, f32)>>,
    /// O id da corrotina suspensa num diálogo (`confirm`, `prompt`, `open_dialog`),
    /// à espera de um `:answer(valor)`.
    pending_dialog: Cell<Option<u64>>,
    /// As instâncias de ViewModel já montadas aqui, com as props da última passada.
    montadas: RefCell<std::collections::HashMap<String, PropsMontadas>>,
    /// A tela carregada, uma vez por componente: a identidade de uma instância vem
    /// do nó analisado, e recarregar daria outra a cada `:render()`.
    tela: RefCell<Option<Carregada>>,
}

impl TestComponent {
    /// Depois de um `call`/`eval`/`answer`: junta os toasts e guarda o diálogo que
    /// o handler abriu e suspendeu (um novo substitui o anterior).
    fn colhe(&self, ctx: &mut Context) {
        self.atende_imports(ctx);
        for t in std::mem::take(&mut ctx.toasts) {
            self.toasts
                .borrow_mut()
                .push((format!("{:?}", t.kind).to_lowercase(), t.message));
        }
        match ctx.dialog.take() {
            Some(crate::component::DialogAction::OpenNamedResumable(_, id))
            | Some(crate::component::DialogAction::ShowResumable(_, id, _)) => {
                self.pending_dialog.set(Some(id));
            }
            _ => {}
        }
    }

    /// `import_component`: carrega de verdade no motor da tela (para o `:render()`
    /// enxergar o componente) e retoma o handler, que pode pedir outro.
    fn atende_imports(&self, ctx: &mut Context) {
        use crate::component::{DialogOutcome, PendingImport};
        while !ctx.imports.is_empty() {
            for pedido in std::mem::take(&mut ctx.imports) {
                // Não dá para usar o `com_tela`: ele relê `self.data`, que está
                // emprestado ao `ctx` enquanto o handler roda.
                let feito = self.com_tela_de(ctx.data, |c| {
                    let dono = c.name.clone();
                    Ok(match &pedido {
                        PendingImport::Load { target, alias, .. } => {
                            c.ui.importa_lazy(&dono, target, alias.as_deref())
                                .map_err(|e| e.to_string())
                        }
                        PendingImport::Unload(alias) => {
                            c.ui.descarrega(alias);
                            Ok(())
                        }
                    })
                });
                let saida = match feito {
                    Ok(Ok(())) => DialogOutcome::Cancelled,
                    Ok(Err(e)) => DialogOutcome::Value(e),
                    Err(e) => DialogOutcome::Value(e.to_string()),
                };
                if let PendingImport::Load { id, .. } = pedido
                    && let Err(e) = self.comp.resume_dialog_inner(id, saida, ctx)
                {
                    eprintln!("import_component: {e}");
                }
            }
        }
    }

    /// Avalia a tela contra o contexto de agora e entrega a árvore a `f`.
    fn arvore<R>(
        &self,
        f: impl FnOnce(&crate::parser::UiNode) -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        self.montar_viewmodels()?;
        self.com_tela(|c| {
            verificar_layout(c, &self.path, self.viewport.get())?;
            let (l, a) = c.ui.inputs.viewport();
            crate::eval::manter_identidade(|| {
                c.ui.settle_containers(&c.name, iced::Size::new(l, a))?;
                c.ui.evaluate_into_cache(&c.name)
            })
            .map_err(|e| mlua::Error::runtime(e.to_string()))?;
            let raiz =
                c.ui.evaluated_templates
                    .get(&c.name)
                    .ok_or_else(|| mlua::Error::runtime("a tela não produziu árvore"))?;
            f(raiz)
        })
    }
}

impl UserData for TestComponent {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        // `:call(ação, …)`: chama a função global da tela. Um texto só vai como o valor de
        // um evento (é o `value` do handler); com vários argumentos, ou um que não é texto,
        // cada um chega separado e com o seu tipo, como em `on_click = acao(@id, true)`.
        methods.add_method("call", |lua, this, (action, args): (String, MultiValue)| {
            let argumentos: Vec<Value> = args.into_iter().collect();
            let (chamada, valor) = match argumentos.as_slice() {
                [] | [Value::Nil] => (action.clone(), None),
                [Value::String(s)] => (action.clone(), Some(s.to_str()?.to_string())),
                varios => (acao_com(lua, &action, varios)?, None),
            };
            let mut data = this.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            let ran = this
                .comp
                .run_inner(&chamada, valor.as_deref(), &mut ctx)
                .map_err(|e| mlua::Error::runtime(format!("{action}: {e}")))?;
            this.colhe(&mut ctx);
            if !ran {
                return Err(mlua::Error::runtime(format!(
                    "o componente não tem a função '{action}'"
                )));
            }
            Ok(())
        });
        // `:click(consulta)`: o que o clique no nó faz — a ação do botão, ou o `on_press`
        // de uma caixa —, no comando da instância a que ela pertence.
        methods.add_method("click", |_, this, consulta: Value| {
            let c = Criterio::de_valor(&consulta)?;
            let acao = this.arvore(|raiz| {
                let mut achados = Vec::new();
                achar(raiz, &c, true, &mut achados);
                let no = achados.first().ok_or_else(|| {
                    mlua::Error::runtime(format!("click: nenhum nó com {}", c.descricao()))
                })?;
                if no.disabled == Some(true) {
                    return Err(mlua::Error::runtime(format!(
                        "click: o nó com {} está desabilitado",
                        c.descricao()
                    )));
                }
                acao_do_clique(no).map(str::to_string).ok_or_else(|| {
                    mlua::Error::runtime(format!(
                        "click: o nó com {} não tem ação de clique",
                        c.descricao()
                    ))
                })
            })?;
            this.clica(&acao)
        });
        // `:store(nome)`: um `app_store` da tela, com `:get`, `:set` e `:reset`.
        methods.add_function("store", |lua, (dono, nome): (AnyUserData, String)| {
            TestStore::montar(lua, dono, nome, None)
        });
        // `:eval(código)`: roda um trecho Luau NA VM do componente — mesmo `ctx`,
        // mesmos globais, mesmo cache de `require` dos handlers. É como um teste
        // injeta o que o handler usa e não alcança de fora (um `State.api` falso):
        // `tela:eval('require("state").api = { ... }')`. Para ler algo de volta,
        // dê `return` no trecho: `local n = tela:eval("return #State.enviados")`.
        // Volta com o tipo; uma tabela passa de uma VM para a outra como JSON, então só
        // com dados (uma função dentro dela é erro).
        methods.add_method("eval", |lua, this, code: String| {
            let mut data = this.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            let ret = this
                .comp
                .eval_inner(&code, &mut ctx)
                .map_err(|e| mlua::Error::runtime(format!("eval: {e}")))?;
            this.colhe(&mut ctx);
            entre_vms(this.comp.lua(), lua, ret)
                .map_err(|e| mlua::Error::runtime(format!("eval: o trecho devolveu {e}")))
        });
        // `:answer(valor)`: responde o diálogo em que o handler SUSPENDEU
        // (`confirm`, `prompt`, `open_dialog`) e o retoma: `true`/`false` para um
        // `confirm{}`, uma string para o `value` de um `choice` (ou o texto de um
        // `prompt`), `nil` para desistir. Sem diálogo pendente, lança. O handler
        // retomado pode abrir outro (fica pendente para o próximo `:answer`).
        // `:answer(valor, campos?)`: os `campos` são o que o usuário preencheu no corpo de um
        // `dialog` com formulário, e chegam no 2º retorno do `open_dialog`.
        methods.add_method("answer", |lua, this, (valor, campos): (Value, Option<mlua::Table>)| {
            let Some(id) = this.pending_dialog.take() else {
                return Err(mlua::Error::runtime(
                    "answer: nenhum diálogo pendente (o handler não suspendeu em confirm/prompt/open_dialog)",
                ));
            };
            if let Some(campos) = campos {
                let mut data = this.data.borrow_mut();
                for par in campos.pairs::<String, Value>() {
                    let (campo, v) = par?;
                    let chave = format!("__dialog.{campo}");
                    let (texto, tag) = ctx_value(lua, &chave, &v)?;
                    guardar(&mut data, chave, texto, tag);
                }
            }
            let outcome = match valor {
                Value::Nil => crate::component::DialogOutcome::Cancelled,
                Value::Boolean(b) => crate::component::DialogOutcome::Confirmed(b),
                Value::String(s) => crate::component::DialogOutcome::Value(s.to_str()?.to_string()),
                outro => {
                    return Err(mlua::Error::runtime(format!(
                        "answer: esperava nil, boolean ou string, recebi {}",
                        outro.type_name()
                    )));
                }
            };
            let mut data = this.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            this.comp
                .resume_dialog_inner(id, outcome, &mut ctx)
                .map_err(|e| mlua::Error::runtime(format!("answer: {e}")))?;
            this.colhe(&mut ctx);
            Ok(())
        });
        // `:vm(componente, indice?)`: a instância montada de um componente com
        // ViewModel, na ordem em que a tela a avaliou (a partir de 1).
        methods.add_function(
            "vm",
            |lua, (dono, nome, indice): (AnyUserData, String, Option<usize>)| {
                let chamada = dono
                    .borrow::<TestComponent>()?
                    .instancia_montada(&nome, indice.unwrap_or(1))?;
                TestVm::montar(lua, dono, chamada, false)
            },
        );
        methods.add_method("missing", |lua, this, ()| {
            let data = this.data.borrow();
            let keys = missing_keys(&this.path, &data)
                .map_err(|e| mlua::Error::runtime(format!("missing: {e}")))?;
            lua.create_sequence_from(keys)
        });
        // ── a árvore avaliada (ver `no_para_lua`) ───────────────────────────
        methods.add_method("render", |lua, this, ()| {
            this.arvore(|raiz| no_para_lua(lua, raiz))
        });
        methods.add_method("texts", |lua, this, ()| {
            let mut out = Vec::new();
            this.arvore(|raiz| {
                coletar_textos(raiz, false, &mut out);
                Ok(())
            })?;
            lua.create_sequence_from(out)
        });
        methods.add_method("buttons", |lua, this, ()| {
            let mut out = Vec::new();
            this.arvore(|raiz| {
                coletar_textos(raiz, true, &mut out);
                Ok(())
            })?;
            lua.create_sequence_from(out)
        });
        // `find`, `find_all`, `has`, `count` e `click` aceitam a consulta como tabela ou, no
        // caso comum, só a classe (`"aba"`) ou o id (`"#raiz"`).
        methods.add_method("has", |_, this, criterio: Value| {
            let c = Criterio::de_valor(&criterio)?;
            this.arvore(|raiz| {
                let mut achados = Vec::new();
                achar(raiz, &c, true, &mut achados);
                Ok(!achados.is_empty())
            })
        });
        methods.add_method("count", |_, this, criterio: Value| {
            let c = Criterio::de_valor(&criterio)?;
            this.arvore(|raiz| {
                let mut achados = Vec::new();
                achar(raiz, &c, false, &mut achados);
                Ok(achados.len())
            })
        });
        methods.add_method("find", |lua, this, criterio: Value| {
            let c = Criterio::de_valor(&criterio)?;
            this.arvore(|raiz| {
                let mut achados = Vec::new();
                achar(raiz, &c, true, &mut achados);
                achados.first().map(|n| no_para_lua(lua, n)).transpose()
            })
        });
        methods.add_method("find_all", |lua, this, criterio: Value| {
            let c = Criterio::de_valor(&criterio)?;
            this.arvore(|raiz| {
                let mut achados = Vec::new();
                achar(raiz, &c, false, &mut achados);
                let lista = lua.create_table()?;
                for n in achados {
                    lista.push(no_para_lua(lua, n)?)?;
                }
                Ok(lista)
            })
        });
        methods.add_method("set_viewport", |_, this, (w, h): (f32, f32)| {
            this.viewport.set(Some((w, h)));
            Ok(())
        });
        // `:style(no)` — as propriedades resolvidas de um nó devolvido por
        // `find`/`render`; também aceita o `id` do nó, como atalho.
        methods.add_method("style", |lua, this, alvo: Value| match alvo {
            Value::Table(t) => t.get::<Value>("style"),
            Value::String(id) => {
                let id = id.to_str()?.to_string();
                let c = Criterio {
                    id: Some(id.clone()),
                    ..Default::default()
                };
                this.arvore(|raiz| {
                    let mut achados = Vec::new();
                    achar(raiz, &c, true, &mut achados);
                    match achados.first() {
                        Some(n) => no_para_lua(lua, n)?.get::<Value>("style"),
                        None => Err(mlua::Error::runtime(format!(
                            "style: nenhum nó com id '{id}'"
                        ))),
                    }
                })
            }
            _ => Err(mlua::Error::runtime(
                "style: esperava um nó (de find/render) ou um id",
            )),
        });
        methods.add_method("get", |_, this, key: String| {
            Ok(this.data.borrow().get(&key).cloned())
        });
        // `:set(chave, valor)` grava como o `ctx.chave = valor` de um script:
        // texto, número e booleano viram texto, e uma **tabela** vira JSON (uma
        // lista de objetos é uma lista de objetos, sem escrever o JSON à mão).
        // `nil` remove a chave. Para uma lista vazia, `json.array({})` — `{}`
        // sozinho é um objeto.
        methods.add_method("set", |lua, this, (key, value): (String, Value)| {
            if matches!(value, Value::Nil) {
                this.data.borrow_mut().remove(&key);
                return Ok(());
            }
            let (texto, tag) = ctx_value(lua, &key, &value)?;
            guardar(&mut this.data.borrow_mut(), key, texto, tag);
            Ok(())
        });
        // `:input(ação, valor, tipo?)` — o que um widget faz quando o usuário o usa:
        // despacha a MESMA mensagem no motor real (handler com o nome da ação, ou, sem
        // ele, a escrita direta no `ctx`). `tipo` é o do widget: "bool" (checkbox,
        // toggle), "number" (slider, rating, dial, pagination) ou omitido (texto).
        methods.add_method(
            "input",
            |_, this, (action, value, kind): (String, String, Option<String>)| {
                use crate::widget::{EngineMessage, InputKind};
                let msg = match kind.as_deref() {
                    None | Some("text") => EngineMessage::UiInputChanged { action, value },
                    Some("bool") => EngineMessage::UiInputTyped {
                        action,
                        value,
                        kind: InputKind::Bool,
                    },
                    Some("number") => EngineMessage::UiInputTyped {
                        action,
                        value,
                        kind: InputKind::Number,
                    },
                    Some(outro) => {
                        return Err(mlua::Error::runtime(format!(
                            "input: tipo '{outro}' desconhecido (use \"bool\", \"number\" ou omita)"
                        )));
                    }
                };
                this.despacha(&msg)
            },
        );
        // `:value(chave)` — como o script enxerga a chave: `boolean`/`number` se
        // ela foi gravada com tipo (e ainda vale), senão o texto. O `:get` devolve
        // sempre texto.
        methods.add_method("value", |lua, this, key: String| {
            valor_tipado(lua, &this.data.borrow(), &key)
        });
        methods.add_method("data", |lua, this, ()| {
            let t = lua.create_table()?;
            for (k, v) in this.data.borrow().iter() {
                t.set(k.as_str(), v.as_str())?;
            }
            Ok(t)
        });
        methods.add_method("toasts", |lua, this, ()| {
            let list = lua.create_table()?;
            for (kind, message) in this.toasts.borrow().iter() {
                let t = lua.create_table()?;
                t.set("kind", kind.as_str())?;
                t.set("message", message.as_str())?;
                list.push(t)?;
            }
            Ok(list)
        });
    }
}

/// `nome([…])`: a ação com argumentos, como o `.gv` a escreve depois de avaliada.
fn acao_com(lua: &Lua, nome: &str, args: &[Value]) -> mlua::Result<String> {
    let mut lista = Vec::with_capacity(args.len());
    for a in args {
        lista.push(lua.from_value::<serde_json::Value>(a.clone())?);
    }
    Ok(format!("{nome}({})", serde_json::Value::Array(lista)))
}

/// Leva um valor de uma VM para outra: o do componente e o do teste são de máquinas
/// diferentes. Uma tabela vai como JSON. O erro é o nome do que não passa.
fn entre_vms(de: &Lua, para: &Lua, valor: Value) -> Result<Value, String> {
    Ok(match valor {
        Value::Nil => Value::Nil,
        Value::Boolean(b) => Value::Boolean(b),
        Value::Integer(n) => Value::Integer(n),
        Value::Number(n) => Value::Number(n),
        Value::String(s) => Value::String(
            para.create_string(s.as_bytes())
                .map_err(|e| e.to_string())?,
        ),
        Value::Table(t) => {
            let texto = de
                .globals()
                .get::<mlua::Table>("json")
                .and_then(|j| j.get::<mlua::Function>("encode"))
                .and_then(|f| f.call::<String>(t))
                .map_err(|e| format!("uma tabela que não é só de dados: {e}"))?;
            Value::Table(super::json_to_table(para, &texto).ok_or("uma tabela ilegível")?)
        }
        outro => {
            return Err(format!(
                "{}, que não passa para o teste (use nil, booleano, número, texto ou tabela)",
                outro.type_name()
            ));
        }
    })
}

/// A ação que o clique num nó dispara.
fn acao_do_clique(n: &crate::parser::UiNode) -> Option<&str> {
    let do_botao = match &n.kind {
        crate::parser::NodeType::Button { on_click, .. } => on_click.as_deref(),
        _ => None,
    };
    do_botao.or_else(|| n.on_press()).filter(|a| !a.is_empty())
}

/// O valor de `key` como o script o enxerga (`nil` se não existe).
fn valor_tipado(lua: &Lua, data: &ContextMap, key: &str) -> mlua::Result<Value> {
    let Some(texto) = data.get(key) else {
        return Ok(Value::Nil);
    };
    valor_do_texto(lua, texto, data.tag(key))
}

fn valor_do_texto(lua: &Lua, texto: &str, tag: Option<Tag>) -> mlua::Result<Value> {
    let tipado = match tag {
        Some(Tag::Bool) => Some(Value::Boolean(texto == "true")),
        Some(Tag::Number) => texto_para_numero(texto).map(Value::Number),
        Some(Tag::Json) => super::json_to_table(lua, texto).map(Value::Table),
        None => None,
    };
    match tipado {
        Some(v) => Ok(v),
        None => lua.create_string(texto).map(Value::String),
    }
}

impl TestComponent {
    fn novo(comp: LuauComponent, path: String, data: ContextMap) -> Self {
        TestComponent {
            comp,
            path,
            data: RefCell::new(data),
            toasts: RefCell::new(Vec::new()),
            viewport: Cell::new(None),
            pending_dialog: Cell::new(None),
            montadas: Default::default(),
            tela: Default::default(),
        }
    }

    /// Dispara a ação de um clique. A de um componente vem como `Nome@@instância::ação`:
    /// com ViewModel, roda o comando daquela instância na VM deste teste (a que o `:eval`
    /// enxerga). O que não é comando nem função da tela é do motor (`drawer::toggle:x`,
    /// uma chave gravada direto), e vai pelo despacho dele.
    fn clica(&self, acao: &str) -> mlua::Result<()> {
        let (dono, nome) = acao.split_once("::").unwrap_or(("", acao));
        let chamada = match dono.split_once("@@") {
            Some((_, instancia)) => self
                .montar_viewmodels()?
                .into_iter()
                .find(|c| c.instancia == instancia),
            None => None,
        };
        if dono.is_empty() || chamada.is_some() {
            let mut data = self.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            ctx.vm = chamada;
            let rodou = self
                .comp
                .run_inner(nome, None, &mut ctx)
                .map_err(|e| mlua::Error::runtime(format!("click: {nome}: {e}")))?;
            self.colhe(&mut ctx);
            if rodou {
                return Ok(());
            }
        }
        self.despacha(&crate::widget::EngineMessage::UiClick(acao.to_string()))
    }

    /// Entrega a mensagem de um widget ao motor real e traz o contexto de volta.
    fn despacha(&self, msg: &crate::widget::EngineMessage) -> mlua::Result<()> {
        let (data, montadas) = self.com_tela(|c| {
            c.ja_montadas(&self.montadas.borrow());
            c.ui.set_initial_screen(&c.name);
            c.ui.avalia_telas()
                .map_err(|e| mlua::Error::runtime(e.to_string()))?;
            let _ = c.ui.dispatch(msg);
            Ok((c.ui.context_data.clone(), c.montadas()))
        })?;
        *self.data.borrow_mut() = data;
        self.montadas.borrow_mut().extend(montadas);
        Ok(())
    }

    /// Roda `f` na VM do componente, com o contexto à vista dela.
    fn na_vm<R>(&self, f: impl FnOnce(&Lua) -> mlua::Result<R>) -> mlua::Result<R> {
        let mut data = self.data.borrow_mut();
        let mut ctx = Context::new(&mut data);
        self.comp.sync_to_luau(&ctx)?;
        let r = f(self.comp.lua())?;
        self.comp.sync_from_luau(&mut ctx)?;
        self.colhe(&mut ctx);
        Ok(r)
    }

    /// A tela carregada, zerada e posta contra o contexto de agora.
    fn com_tela_de<R>(
        &self,
        data: &crate::ContextMap,
        f: impl FnOnce(&mut Carregada) -> mlua::Result<R>,
    ) -> mlua::Result<R> {
        let mut guardada = self.tela.borrow_mut();
        if guardada.is_none() {
            *guardada = Some(
                carregar(&self.path, data, self.viewport.get())
                    .map_err(|e| mlua::Error::runtime(e.to_string()))?,
            );
        }
        match guardada.as_mut() {
            Some(c) => f(c),
            None => Err(mlua::Error::runtime("a tela não carregou")),
        }
    }

    fn com_tela<R>(&self, f: impl FnOnce(&mut Carregada) -> mlua::Result<R>) -> mlua::Result<R> {
        let mut guardada = self.tela.borrow_mut();
        if guardada.is_none() {
            *guardada = Some(
                carregar(&self.path, &self.data.borrow(), self.viewport.get())
                    .map_err(|e| mlua::Error::runtime(e.to_string()))?,
            );
        }
        let Some(c) = guardada.as_mut() else {
            return Err(mlua::Error::runtime("a tela não carregou"));
        };
        c.reinicia(&self.data.borrow(), self.viewport.get());
        f(c)
    }

    /// Roda a passada dos ViewModels de todas as instâncias que a tela monta, até o
    /// contexto parar de mudar, e devolve-as na ordem da tela.
    fn montar_viewmodels(&self) -> mlua::Result<Vec<VmChamada>> {
        let retrato = || -> std::collections::BTreeMap<String, String> {
            self.data
                .borrow()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect()
        };
        // `app_reset()`: as instâncias voltam a ser novas (o `init` roda de novo).
        if self.data.borrow_mut().remove(crate::APP_RESET).is_some() {
            self.montadas.borrow_mut().clear();
        }
        let mut chamadas = Vec::new();
        for _ in 0..8 {
            chamadas = self.com_tela(|c| {
                if c.ui.viewmodels.is_empty() {
                    return Ok(Vec::new());
                }
                c.ui.set_initial_screen(&c.name);
                c.ui.avalia_telas()
                    .map_err(|e| mlua::Error::runtime(e.to_string()))?;
                Ok(c.instancias())
            })?;
            let antes = retrato();
            for chamada in &chamadas {
                self.estabiliza(chamada)?;
                // Como no motor: o valor inicial do estado já está à vista da tela.
                let mut data = self.data.borrow_mut();
                let faltam =
                    crate::padroes_que_faltam(&chamada.declaracao, &chamada.instancia, &data);
                for (chave, valor, tag) in faltam {
                    data.insert_tagged(chave, valor, tag);
                }
            }
            if antes == retrato() {
                break;
            }
        }
        Ok(chamadas)
    }

    /// A `indice`-ésima instância de `componente` na tela, contra o contexto de agora.
    fn instancia_montada(&self, componente: &str, indice: usize) -> mlua::Result<VmChamada> {
        let montadas = self.montar_viewmodels()?;
        montadas
            .iter()
            .filter(|c| mesmo_componente(&c.componente, componente))
            .nth(indice.saturating_sub(1))
            .cloned()
            .ok_or_else(|| {
                // A chave de um import local é `Nome@arquivo`, então um teste que
                // endereça pelo nome curto não acharia nada. Sem listar o que de
                // fato montou, a mensagem não diz que foi isso.
                let mut nomes: Vec<&str> = montadas.iter().map(|c| c.componente.as_str()).collect();
                nomes.sort_unstable();
                nomes.dedup();
                mlua::Error::runtime(format!(
                    "vm: a tela não montou a instância {indice} de '{componente}' (montadas: {})",
                    nomes.join(", ")
                ))
            })
    }

    /// A passada de montagem do motor para uma instância, na VM deste componente:
    /// `init`/`reset_on` na primeira vez, derivados, `can` e `errors`.
    fn estabiliza(&self, chamada: &VmChamada) -> mlua::Result<()> {
        let mut chamada = chamada.clone();
        let reinicia = match self.montadas.borrow().get(&chamada.instancia) {
            None => true,
            Some(antes) => chamada.declaracao.reset_on.iter().any(|nome| {
                let valor = |p: &PropsMontadas| {
                    p.iter()
                        .find(|(k, _, _)| k == nome)
                        .map(|(_, v, _)| v.clone())
                };
                valor(antes) != valor(&chamada.props)
            }),
        };
        self.montadas
            .borrow_mut()
            .insert(chamada.instancia.clone(), chamada.props.clone());
        chamada.reinicia = reinicia;
        // Como no motor: já montada e sem nada a calcular, não há passada a rodar — e cada
        // uma copia o contexto inteiro para o Luau e de volta.
        if !reinicia && !chamada.declaracao.tem_calculo() {
            return Ok(());
        }
        for _ in 0..8 {
            let mut data = self.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            self.comp.sync_to_luau(&ctx)?;
            let mudou = self.comp.roda_passada_de_um_viewmodel(&chamada, &mut ctx)?;
            self.comp.sync_from_luau(&mut ctx)?;
            self.colhe(&mut ctx);
            chamada.reinicia = false;
            if !mudou {
                return Ok(());
            }
        }
        Err(mlua::Error::runtime(format!(
            "{}: o ViewModel não estabilizou em 8 passadas",
            chamada.componente
        )))
    }
}

/// O nome com que um teste endereça um componente. Desde que o import local é o
/// padrão, a chave de registro de um componente importado por `link` é
/// `Nome@arquivo` (ver `GlacierUI::chave_de_import`); a API do runner
/// (`tela:vm("Nome")`) sempre foi pelo nome curto, e é assim que os apps escrevem
/// seus testes. Casa os dois: o nome curto primeiro, e a chave inteira quando há
/// homônimos em arquivos diferentes e quem escreveu o teste quis distinguir.
fn mesmo_componente(chave: &str, pedido: &str) -> bool {
    chave == pedido
        || chave
            .split_once('@')
            .is_some_and(|(nome, _)| nome == pedido)
}

/// A instância de um ViewModel num teste: `viewmodel_test(...)` ou `tela:vm(...)`.
struct TestVm {
    dono: AnyUserData,
    chamada: RefCell<VmChamada>,
    /// Só o `viewmodel_test` escolhe as props; numa tela quem as dá é a tela.
    props_livres: bool,
}

impl TestVm {
    fn montar(
        lua: &Lua,
        dono: AnyUserData,
        chamada: VmChamada,
        props_livres: bool,
    ) -> mlua::Result<AnyUserData> {
        dono.borrow::<TestComponent>()?.estabiliza(&chamada)?;
        lua.create_userdata(TestVm {
            dono,
            chamada: RefCell::new(chamada),
            props_livres,
        })
    }

    fn chave(&self, nome: &str) -> String {
        format!(
            "{}{}.{nome}",
            crate::gv::PREFIXO_ESTADO,
            self.chamada.borrow().instancia
        )
    }

    fn estabiliza(&self) -> mlua::Result<()> {
        let chamada = self.chamada.borrow().clone();
        self.dono.borrow::<TestComponent>()?.estabiliza(&chamada)
    }

    fn objeto(&self, pasta: &str) -> mlua::Result<serde_json::Map<String, serde_json::Value>> {
        let dono = self.dono.borrow::<TestComponent>()?;
        let data = dono.data.borrow();
        Ok(data
            .get(&self.chave(pasta))
            .and_then(|t| serde_json::from_str(t).ok())
            .unwrap_or_default())
    }

    fn consulta_existe(&self, nome: &str) -> mlua::Result<()> {
        if self.chamada.borrow().declaracao.e_consulta(nome) {
            Ok(())
        } else {
            Err(mlua::Error::runtime(format!(
                "o ViewModel não tem a consulta '{nome}'"
            )))
        }
    }

    fn responde(
        &self,
        lua: &Lua,
        nome: &str,
        dado: Value,
        erro: Option<String>,
    ) -> mlua::Result<()> {
        self.consulta_existe(nome)?;
        {
            let dono = self.dono.borrow::<TestComponent>()?;
            let mut data = dono.data.borrow_mut();
            let mut ctx = Context::new(&mut data);
            dono.comp.sync_to_luau(&ctx)?;
            // O teste e o componente são VMs diferentes: o dado passa como JSON.
            let maquina = dono.comp.lua();
            let dado = match dado {
                Value::Nil => Value::Nil,
                outro => {
                    let texto = lua.globals().get::<mlua::Table>("json")?;
                    let texto: String = texto.get::<mlua::Function>("encode")?.call(outro)?;
                    let json = maquina.globals().get::<mlua::Table>("json")?;
                    json.get::<mlua::Function>("decode")?.call(texto)?
                }
            };
            maquina
                .globals()
                .get::<mlua::Function>("__glacier_consulta_responde")?
                .call::<()>((self.chamada.borrow().instancia.as_str(), nome, dado, erro))?;
            dono.comp.sync_from_luau(&mut ctx)?;
        }
        self.estabiliza()
    }

    fn comando_existe(&self, nome: &str) -> mlua::Result<()> {
        if self.chamada.borrow().declaracao.e_comando(nome) {
            Ok(())
        } else {
            Err(mlua::Error::runtime(format!(
                "o ViewModel não tem o comando '{nome}'"
            )))
        }
    }
}

impl UserData for TestVm {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("get", |lua, this, nome: String| {
            let dono = this.dono.borrow::<TestComponent>()?;
            let chave = this.chave(&nome);
            let data = dono.data.borrow();
            let chamada = this.chamada.borrow();
            if let Some(texto) = data.get(&chave) {
                // Lista e objeto de store: o que o `vm` lê é o texto (ver `JsonState::em_texto`).
                let de_store = chamada
                    .declaracao
                    .campos_store
                    .iter()
                    .any(|c| c.nome == nome);
                if de_store && data.tag(&chave) == Some(Tag::Json) {
                    return Ok(Value::String(lua.create_string(texto)?));
                }
                return valor_tipado(lua, &data, &chave);
            }
            let Some(campo) = chamada.declaracao.estado.iter().find(|c| c.nome == nome) else {
                return Err(mlua::Error::runtime(format!(
                    "get: '{nome}' não é estado, computed nem consulta"
                )));
            };
            let tag = match campo.tipo.as_str() {
                "bool" => Some(Tag::Bool),
                "number" => Some(Tag::Number),
                "list" | "object" => Some(Tag::Json),
                _ => None,
            };
            valor_do_texto(lua, &campo.default, tag)
        });
        methods.add_method("set", |lua, this, (nome, valor): (String, Value)| {
            if !this
                .chamada
                .borrow()
                .declaracao
                .estado
                .iter()
                .any(|c| c.nome == nome)
            {
                return Err(mlua::Error::runtime(format!(
                    "set: '{nome}' não é campo do estado"
                )));
            }
            let chave = this.chave(&nome);
            {
                let dono = this.dono.borrow::<TestComponent>()?;
                if matches!(valor, Value::Nil) {
                    dono.data.borrow_mut().remove(&chave);
                } else {
                    let (texto, tag) = ctx_value(lua, &nome, &valor)?;
                    guardar(&mut dono.data.borrow_mut(), chave, texto, tag);
                }
            }
            this.estabiliza()
        });
        methods.add_method("set_prop", |lua, this, (nome, valor): (String, Value)| {
            if !this.props_livres {
                return Err(mlua::Error::runtime(
                    "set_prop: numa tela a prop vem de quem usa; mude a chave e peça tela:vm de novo",
                ));
            }
            {
                let mut chamada = this.chamada.borrow_mut();
                chamada.props.retain(|(k, _, _)| *k != nome);
                if !matches!(valor, Value::Nil) {
                    let (texto, tag) = ctx_value(lua, &nome, &valor)?;
                    chamada.props.push((nome, texto, tag));
                }
            }
            this.estabiliza()
        });
        methods.add_method("call", |lua, this, (nome, args): (String, MultiValue)| {
            this.comando_existe(&nome)?;
            let args: Vec<Value> = args.into_iter().collect();
            let acao = acao_com(lua, &nome, &args)?;
            {
                let dono = this.dono.borrow::<TestComponent>()?;
                let mut data = dono.data.borrow_mut();
                let mut ctx = Context::new(&mut data);
                ctx.vm = Some(this.chamada.borrow().clone());
                dono.comp
                    .run_inner(&acao, None, &mut ctx)
                    .map_err(|e| mlua::Error::runtime(format!("{nome}: {e}")))?;
                dono.colhe(&mut ctx);
            }
            this.estabiliza()
        });
        // `:resolve(consulta, dado)`, `:reject(consulta, erro)`: a resposta da consulta, sem
        // rede. `:reload(consulta)` é o `consulta.reload()` da tela.
        methods.add_method("resolve", |lua, this, (nome, dado): (String, Value)| {
            this.responde(lua, &nome, dado, None)
        });
        methods.add_method("reject", |lua, this, (nome, erro): (String, String)| {
            this.responde(lua, &nome, Value::Nil, Some(erro))
        });
        methods.add_method("reload", |_, this, nome: String| {
            this.consulta_existe(&nome)?;
            {
                let dono = this.dono.borrow::<TestComponent>()?;
                let mut data = dono.data.borrow_mut();
                let mut ctx = Context::new(&mut data);
                ctx.vm = Some(this.chamada.borrow().clone());
                dono.comp
                    .run_inner(&format!("{nome}:reload"), None, &mut ctx)?;
            }
            this.estabiliza()
        });
        methods.add_method("can", |_, this, nome: String| {
            this.comando_existe(&nome)?;
            let tem_can = this
                .chamada
                .borrow()
                .declaracao
                .comando(&nome)
                .is_some_and(|c| c.tem_can);
            if !tem_can {
                return Ok(true);
            }
            Ok(this.objeto("can")?.get(&nome).and_then(|v| v.as_bool()) == Some(true))
        });
        methods.add_method("errors", |lua, this, ()| {
            let t = lua.create_table()?;
            for (campo, mensagem) in this.objeto("errors")? {
                t.set(campo, mensagem.as_str().unwrap_or_default())?;
            }
            Ok(t)
        });
        methods.add_method("store", |lua, this, nome: String| {
            let chamada = this.chamada.borrow().clone();
            TestStore::montar(lua, this.dono.clone(), nome, Some(chamada))
        });
        methods.add_method("answer", |_, this, args: MultiValue| {
            this.dono.call_method::<()>("answer", args)?;
            this.estabiliza()
        });
        methods.add_method("toasts", |_, this, ()| {
            this.dono.call_method::<mlua::Table>("toasts", ())
        });
    }
}

/// Um `app_store` num teste: `tela:store("sessao")` ou `vm:store("sessao")`.
struct TestStore {
    dono: AnyUserData,
    nome: String,
    /// O ViewModel que o pediu, para os derivados dele acompanharem o que se grava.
    chamada: Option<VmChamada>,
}

impl TestStore {
    fn montar(
        lua: &Lua,
        dono: AnyUserData,
        nome: String,
        chamada: Option<VmChamada>,
    ) -> mlua::Result<AnyUserData> {
        {
            let tela = dono.borrow::<TestComponent>()?;
            // O módulo dos stores pode ser lido só pelo ViewModel: monta a tela e tenta de novo.
            if tela.na_vm(|vm| loja(vm, &nome)).is_err() && chamada.is_none() {
                tela.montar_viewmodels()?;
            }
            tela.na_vm(|vm| loja(vm, &nome).map(|_| ()))?;
        }
        lua.create_userdata(TestStore {
            dono,
            nome,
            chamada,
        })
    }

    /// Chama `metodo` do store com `args`, vindos da VM do teste, e refaz os derivados.
    fn chama(&self, lua: &Lua, metodo: &str, args: MultiValue) -> mlua::Result<()> {
        let tela = self.dono.borrow::<TestComponent>()?;
        tela.na_vm(|vm| {
            let mut la = Vec::with_capacity(args.len());
            for a in args {
                la.push(entre_vms(lua, vm, a).map_err(|e| {
                    mlua::Error::runtime(format!("store '{}': o valor é {e}", self.nome))
                })?);
            }
            loja(vm, &self.nome)?
                .get::<mlua::Function>(metodo)?
                .call::<()>(MultiValue::from_iter(la))
        })?;
        match &self.chamada {
            Some(c) => tela.estabiliza(c),
            // Antes de a tela montar, gravar é semear: o `init` dela já vê o valor.
            None if tela.montadas.borrow().is_empty() => Ok(()),
            None => tela.montar_viewmodels().map(|_| ()),
        }
    }
}

/// O store de nome `nome` na VM do componente.
fn loja(vm: &Lua, nome: &str) -> mlua::Result<mlua::Table> {
    let (achada, nomes): (Option<mlua::Table>, Option<String>) = vm
        .globals()
        .get::<mlua::Function>("__glacier_store")?
        .call(nome)?;
    achada.ok_or_else(|| {
        mlua::Error::runtime(format!(
            "store: a tela não declarou o app_store '{nome}' (declarados: {})",
            nomes.unwrap_or_default()
        ))
    })
}

impl UserData for TestStore {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("get", |lua, this, campo: String| {
            let tela = this.dono.borrow::<TestComponent>()?;
            tela.na_vm(|vm| {
                let valor = loja(vm, &this.nome)?.get::<Value>(campo.as_str())?;
                entre_vms(vm, lua, valor).map_err(|e| {
                    mlua::Error::runtime(format!("store '{}': '{campo}' é {e}", this.nome))
                })
            })
        });
        // Como no app: `:set("campo", valor)` ou `:set({ a = 1, b = 2 })`.
        methods.add_method("set", |lua, this, args: MultiValue| {
            this.chama(lua, "set", args)
        });
        methods.add_method("reset", |lua, this, args: MultiValue| {
            this.chama(lua, "reset", args)
        });
    }
}

/// `viewmodel_test(arquivo, props?)`: um `.vm.luau` — ou o `.gv` que o traz dentro — testado sem tela.
fn install_viewmodel_test(lua: &Lua) -> mlua::Result<()> {
    let criar = lua.create_function(|lua, (path, props): (String, Option<mlua::Table>)| {
        let assets = crate::asset_source::arc_disk();
        let falha = |e: String| mlua::Error::runtime(format!("viewmodel_test: {e}"));
        // Um `.gv` com `viewmodel """ … """`: o ViewModel é o corpo dele.
        let (declaracao, path) = if path.ends_with(".gv") {
            let src = std::fs::read_to_string(&path).map_err(|e| falha(format!("{path}: {e}")))?;
            let d = crate::ferramentas::viewmodel_inline_de(&src, std::path::Path::new(&path))
                .ok_or_else(|| falha(format!("{path}: não declara `viewmodel {{ … }}`")))?;
            let chave = d.arquivo.clone();
            (d, chave)
        } else {
            (
                crate::viewmodel::ler_por_arquivo(&assets, &path).map_err(falha)?,
                path,
            )
        };
        let comp = LuauComponent::from_source_with("", &path, &path, assets)
            .map_err(|e| mlua::Error::runtime(format!("viewmodel_test: {e}")))?;
        let mut lista = PropsMontadas::new();
        if let Some(props) = props {
            for par in props.pairs::<String, Value>() {
                let (nome, valor) = par?;
                let (texto, tag) = ctx_value(lua, &nome, &valor)?;
                lista.push((nome, texto, tag));
            }
        }
        lista.sort_by(|a, b| a.0.cmp(&b.0));
        let dono =
            lua.create_userdata(TestComponent::novo(comp, path.clone(), Default::default()))?;
        TestVm::montar(
            lua,
            dono,
            VmChamada {
                componente: path,
                instancia: "teste".into(),
                declaracao,
                props: lista,
                reinicia: false,
            },
            true,
        )
    })?;
    lua.globals().set("viewmodel_test", criar)
}

/// Uma tela carregada como o motor a carrega, pronta para ser avaliada contra
/// um contexto: o que `:missing()`, `:render()` e `assert_renders` compartilham.
struct Carregada {
    ui: crate::GlacierUI,
    name: String,
    is_app: bool,
    content: String,
}

impl Carregada {
    /// Troca o contexto e o viewport e esquece o que foi avaliado com os anteriores.
    fn reinicia(&mut self, data: &ContextMap, viewport: Option<(f32, f32)>) {
        if let Some(v) = viewport {
            self.ui.inputs.set_viewport(v);
        }
        self.ui.context_data = data.clone();
        self.ui.evaluated_templates.clear();
        self.ui.eval_deps.clear();
        self.ui.tree_bindings.clear();
        self.ui.eval_cache = Default::default();
        self.ui.instancias_montadas.clear();
        self.ui.instancias_por_template.clear();
        self.ui.vm_montagem.clear();
    }

    /// As instâncias de ViewModel da última avaliação, na ordem da tela.
    fn instancias(&self) -> Vec<VmChamada> {
        self.ui
            .instancias_por_template
            .get(&self.name)
            .into_iter()
            .flatten()
            .filter_map(|dono| {
                let (componente, instancia) = dono.split_once("@@")?;
                Some(VmChamada {
                    componente: componente.to_string(),
                    instancia: instancia.to_string(),
                    declaracao: self.ui.viewmodels.get(componente)?.clone(),
                    props: self.ui.instancias_montadas.get(dono)?.clone(),
                    reinicia: false,
                })
            })
            .collect()
    }

    /// Diz ao motor quais instâncias o teste já montou, para não rodar o `init` delas.
    fn ja_montadas(&mut self, montadas: &std::collections::HashMap<String, PropsMontadas>) {
        for componente in self.ui.viewmodels.keys() {
            for (instancia, props) in montadas {
                self.ui.vm_montagem.insert(
                    format!("{componente}@@{instancia}"),
                    crate::VmMontagem {
                        props: props.clone(),
                        deps: None,
                    },
                );
            }
        }
    }

    fn montadas(&self) -> Vec<(String, PropsMontadas)> {
        self.ui
            .vm_montagem
            .iter()
            .filter_map(|(dono, m)| Some((dono.split_once("@@")?.1.to_string(), m.props.clone())))
            .collect()
    }
}

/// Carrega `path` (um `app(...)` com seus `import`s, ou uma tela solta), troca o
/// contexto por `data` e esvazia tudo o que foi avaliado com o contexto do
/// registro. Com `viewport`, as `@media` são resolvidas para aquela largura.
///
/// Falha com o erro do parser/avaliador (arquivo e linha) se qualquer view
/// carregada estiver quebrada — inclusive uma que nenhum teste chama.
fn carregar(
    path: &str,
    data: &ContextMap,
    viewport: Option<(f32, f32)>,
) -> crate::Result<Carregada> {
    use crate::{GlacierError, GlacierUI, parser};

    let content = crate::asset_source::read_markup(&crate::asset_source::arc_disk(), path)
        .map_err(|e| GlacierError::io("template", path, e))?;
    let is_app = parser::UiNode::parse_app_xml(&content, Some(path))?.is_some();

    let mut ui = GlacierUI::new();
    let name = if is_app {
        ui.register_app(path)?;
        ui.current_screen_name()
            .map(str::to_string)
            .ok_or(GlacierError::NoActiveScreen)?
    } else {
        ui.register_component("tela", path)?;
        "tela".to_string()
    };

    let mut carregada = Carregada {
        ui,
        name,
        is_app,
        content: content.to_string(),
    };
    // O contexto do teste substitui o que o registro semeou.
    carregada.reinicia(data, viewport);
    Ok(carregada)
}

/// `glacier test --layout`: a variável de ambiente com o tamanho da janela.
pub const ENV_LAYOUT: &str = "GLACIER_TEST_LAYOUT";
/// `glacier test --layout --strict`: um nó colapsado reprova o teste.
pub const ENV_LAYOUT_STRICT: &str = "GLACIER_TEST_LAYOUT_STRICT";

/// Com `GLACIER_TEST_LAYOUT=LxA` (o `glacier test --layout`), faz o layout da
/// tela sem janela a cada `:render()` e avisa de todo nó que ficou com largura
/// ou altura zero tendo conteúdo — o defeito que avaliar a árvore não mostra.
/// Com `GLACIER_TEST_LAYOUT_STRICT=1`, o aviso reprova o teste.
fn verificar_layout(
    c: &mut Carregada,
    path: &str,
    viewport: Option<(f32, f32)>,
) -> mlua::Result<()> {
    let Ok(spec) = std::env::var(ENV_LAYOUT) else {
        return Ok(());
    };
    // `--layout 400x800,1280x820`: um teste responsivo pode exercitar as faixas
    // de uma vez. Sem lista, é um tamanho só.
    let medidas: Vec<(f32, f32)> = if spec.contains(',') {
        spec.split(',').filter_map(tamanho_de).collect()
    } else {
        vec![viewport.unwrap_or_else(|| tamanho_de(&spec).unwrap_or((1280.0, 820.0)))]
    };
    let medidas = if medidas.is_empty() {
        vec![(1280.0, 820.0)]
    } else {
        medidas
    };
    let mut colapsos = Vec::new();
    for (l, a) in &medidas {
        let achados =
            c.ui.layout_collapses(&c.name, iced::Size::new(*l, *a))
                .map_err(|e| mlua::Error::runtime(e.to_string()))?;
        colapsos.extend(achados);
    }
    if colapsos.is_empty() {
        return Ok(());
    }
    let linhas: Vec<String> = colapsos.iter().map(|x| format!("  {x}")).collect();
    let medidas_texto = medidas
        .iter()
        .map(|(l, a)| format!("{l}×{a}"))
        .collect::<Vec<_>>()
        .join(", ");
    let msg = format!(
        "layout de {path} em {medidas_texto}: {} nó(s) sem área\n{}\n  dica: um contêiner que agrupa controles leva `width = fill`; ver PRIMITIVAS.md, \"A armadilha do `Length::Fill`\"",
        colapsos.len(),
        linhas.join("\n")
    );
    if std::env::var(ENV_LAYOUT_STRICT).is_ok_and(|v| v == "1") {
        return Err(mlua::Error::runtime(msg));
    }
    eprintln!("aviso: {msg}");
    Ok(())
}

/// `"1280x820"` → `(1280.0, 820.0)`.
fn tamanho_de(spec: &str) -> Option<(f32, f32)> {
    let (l, a) = spec.split_once(['x', 'X', '×'])?;
    Some((l.trim().parse().ok()?, a.trim().parse().ok()?))
}

// ── a árvore avaliada, em tabelas Luau ───────────────────────────────────────

/// O texto "principal" de um nó: o conteúdo de um `text`, o rótulo de um
/// `button`/`checkbox`/`toggle`. `None` nos que não têm um.
fn texto_do_no(n: &crate::parser::UiNode) -> Option<&str> {
    use crate::parser::NodeType as T;
    match &n.kind {
        T::Text { content, .. } => Some(content),
        T::Button { text, .. } => Some(text),
        T::Checkbox { label, .. } | T::Toggle { label, .. } => Some(label),
        _ => None,
    }
}

fn nome_do_no(n: &crate::parser::UiNode) -> &'static str {
    n.kind.tag_name().unwrap_or("node")
}

fn escondido(n: &crate::parser::UiNode) -> bool {
    n.hidden == Some(true) || n.invisivel
}

fn set_some<V: mlua::IntoLua>(t: &mlua::Table, k: &str, v: Option<V>) -> mlua::Result<()> {
    match v {
        Some(v) => t.set(k, v),
        None => Ok(()),
    }
}

/// `{ kind, text, class, id, hidden, attrs, style, children }`.
///
/// - `attrs`: o que o autor escreveu e o widget usa (`on_click`, `value_var`,
///   `checked_var`, `placeholder`, `source`, `disabled`…), com `{chave}` já
///   resolvido contra o contexto;
/// - `style`: as propriedades de caixa **depois** de seletor, combinador e
///   `@media` (`width`, `padding`, `background`, `color`, `size`…).
///
/// Só aparece o que o nó tem: um campo ausente é `nil`, não `""`.
fn no_para_lua(lua: &Lua, n: &crate::parser::UiNode) -> mlua::Result<mlua::Table> {
    use crate::parser::NodeType as T;
    let t = lua.create_table()?;
    t.set("kind", nome_do_no(n))?;
    set_some(&t, "text", texto_do_no(n))?;
    set_some(&t, "class", n.class.as_deref())?;
    set_some(&t, "id", n.id.as_deref())?;
    t.set("hidden", escondido(n))?;

    let attrs = lua.create_table()?;
    set_some(&attrs, "disabled", n.disabled)?;
    let style = lua.create_table()?;
    set_some(&style, "width", n.width.as_deref())?;
    set_some(&style, "height", n.height.as_deref())?;
    set_some(&style, "padding", n.padding.as_deref())?;
    set_some(&style, "spacing", n.spacing)?;
    set_some(&style, "background", n.background.as_deref())?;
    set_some(&style, "border_radius", n.border_radius)?;
    set_some(&style, "border_width", n.border_width)?;
    set_some(&style, "max_width", n.max_width)?;
    set_some(&style, "max_height", n.max_height)?;
    match &n.kind {
        T::Text {
            size, bold, color, ..
        } => {
            set_some(&style, "size", *size)?;
            if *bold {
                style.set("bold", true)?;
            }
            set_some(&style, "color", color.as_deref())?;
        }
        T::Button {
            on_click,
            navigate_to,
            color,
            ..
        } => {
            set_some(&attrs, "on_click", on_click.as_deref())?;
            set_some(&attrs, "navigate_to", navigate_to.as_deref())?;
            set_some(&style, "color", color.as_deref())?;
        }
        T::TextInput {
            placeholder,
            value_var,
            on_change,
            secure,
            autofocus,
            ..
        } => {
            attrs.set("placeholder", placeholder.as_str())?;
            attrs.set("value_var", value_var.as_str())?;
            attrs.set("on_change", on_change.as_str())?;
            attrs.set("secure", *secure)?;
            if *autofocus {
                attrs.set("autofocus", true)?;
            }
        }
        T::TextArea {
            placeholder,
            value_var,
            on_change,
            readonly,
            ..
        } => {
            attrs.set("placeholder", placeholder.as_str())?;
            attrs.set("value_var", value_var.as_str())?;
            attrs.set("on_change", on_change.as_str())?;
            attrs.set("readonly", *readonly)?;
        }
        T::Checkbox {
            checked_var,
            on_toggle,
            ..
        }
        | T::Toggle {
            checked_var,
            on_toggle,
            ..
        } => {
            attrs.set("checked_var", checked_var.as_str())?;
            attrs.set("on_toggle", on_toggle.as_str())?;
        }
        T::Image { source, .. } | T::Svg { source, .. } => {
            attrs.set("source", source.as_str())?;
        }
        T::ProgressBar { value_var, .. } => {
            attrs.set("value_var", value_var.as_str())?;
        }
        T::Scrollable {
            on_end, has_more, ..
        } => {
            attrs.set("on_end", on_end.as_str())?;
            set_some(&attrs, "has_more", has_more.as_deref())?;
        }
        _ => {}
    }
    t.set("attrs", attrs)?;
    t.set("style", style)?;

    let filhos = lua.create_table()?;
    for f in n.children.iter() {
        filhos.push(no_para_lua(lua, f)?)?;
    }
    t.set("children", filhos)?;
    Ok(t)
}

/// Os textos (ou rótulos de botão) **visíveis**, em ordem. Um nó `hidden` leva a
/// subárvore inteira junto, como no desenho.
fn coletar_textos(n: &crate::parser::UiNode, so_botoes: bool, out: &mut Vec<String>) {
    use crate::parser::NodeType as T;
    if escondido(n) {
        return;
    }
    let casa = if so_botoes {
        matches!(n.kind, T::Button { .. })
    } else {
        matches!(n.kind, T::Text { .. })
    };
    if casa && let Some(t) = texto_do_no(n) {
        out.push(t.to_string());
    }
    for f in n.children.iter() {
        coletar_textos(f, so_botoes, out);
    }
}

/// O que `find`/`find_all` aceitam: todo campo dado precisa casar.
#[derive(Default)]
struct Criterio {
    kind: Option<String>,
    text: Option<String>,
    class: Option<String>,
    id: Option<String>,
    /// O papel e o nome que o leitor de tela anuncia (`a11y::descreve`).
    role: Option<String>,
    name: Option<String>,
}

impl Criterio {
    fn de_lua(t: &mlua::Table) -> mlua::Result<Self> {
        Ok(Self {
            kind: t.get("kind")?,
            text: t.get("text")?,
            class: t.get("class")?,
            id: t.get("id")?,
            role: t.get("role")?,
            name: t.get("name")?,
        })
    }

    /// A tabela, ou o atalho em texto: `"aba"` é a classe, `"#raiz"` é o id.
    fn de_valor(v: &Value) -> mlua::Result<Self> {
        match v {
            Value::Table(t) => {
                let c = Self::de_lua(t)?;
                if c.descricao().is_empty() {
                    return Err(mlua::Error::runtime(
                        "a consulta não tem nenhum campo conhecido (kind, text, class, id, role, name)",
                    ));
                }
                Ok(c)
            }
            Value::String(s) => {
                let s = s.to_str()?.to_string();
                Ok(match s.strip_prefix('#') {
                    Some(id) => Self {
                        id: Some(id.to_string()),
                        ..Default::default()
                    },
                    None => Self {
                        class: Some(s),
                        ..Default::default()
                    },
                })
            }
            outro => Err(mlua::Error::runtime(format!(
                "esperava uma consulta (tabela, classe ou \"#id\"), recebi {}",
                outro.type_name()
            ))),
        }
    }

    /// `class = "aba", text = "Filmes"`, para a mensagem de erro.
    fn descricao(&self) -> String {
        [
            ("kind", &self.kind),
            ("class", &self.class),
            ("id", &self.id),
            ("text", &self.text),
            ("role", &self.role),
            ("name", &self.name),
        ]
        .into_iter()
        .filter_map(|(k, v)| Some(format!("{k} = \"{}\"", v.as_ref()?)))
        .collect::<Vec<_>>()
        .join(", ")
    }

    fn casa_semantica(&self, n: &crate::parser::UiNode) -> bool {
        if self.role.is_none() && self.name.is_none() {
            return true;
        }
        let d = crate::a11y::descreve(n, &|_| None);
        !d.oculto
            && !escondido(n)
            && self.role.as_deref().is_none_or(|r| d.papel == Some(r))
            && self
                .name
                .as_deref()
                .is_none_or(|x| d.nome.as_deref() == Some(x))
    }

    fn casa(&self, n: &crate::parser::UiNode) -> bool {
        self.kind
            .as_deref()
            .is_none_or(|k| k.eq_ignore_ascii_case(nome_do_no(n)))
            && self
                .text
                .as_deref()
                .is_none_or(|x| texto_do_no(n) == Some(x))
            && self
                .id
                .as_deref()
                .is_none_or(|x| n.id.as_deref() == Some(x))
            && self.class.as_deref().is_none_or(|c| {
                n.class
                    .as_deref()
                    .is_some_and(|cs| cs.split_whitespace().any(|x| x == c))
            })
            && self.casa_semantica(n)
    }
}

fn achar<'a>(
    n: &'a crate::parser::UiNode,
    c: &Criterio,
    primeiro: bool,
    out: &mut Vec<&'a crate::parser::UiNode>,
) {
    if primeiro && !out.is_empty() {
        return;
    }
    if c.casa(n) {
        out.push(n);
    }
    for f in n.children.iter() {
        achar(f, c, primeiro, out);
    }
}

/// As chaves que o **markup** de `path` lê do contexto e que `data` não tem.
///
/// É o cruzamento que um teste de handler não faz: o handler escreve a chave A,
/// o `.gv` lê a chave B, e a tela aparece VAZIA sem erro nenhum. Aqui o
/// template é carregado como o motor o carrega (um `app(...)` ou uma tela solta,
/// com seus `import`s), avaliado contra `data`, e o rastreamento de leituras do
/// próprio avaliador — o mesmo que decide o cache — diz o que foi consultado.
///
/// Cobre o que o avaliador lê (`{chave}`, `@chave`, `if=`, `for-each=` e afins)
/// e as **ligações** do markup (`:value`, `:items`, `:columns`…), que o widget
/// lê só ao desenhar e o avaliador nunca vê. Fica de fora o que o motor publica sozinho em tempo de
/// execução (`__*`) e o que é variável local de um `for-each`.
///
/// Não contam: a chave lida com valor padrão (`{k|padrão}`), a lida dentro do
/// template de um builtin (as props de estilo de um `card`, opcionais por
/// construção) e o `erro_<campo>` de um `form` com
/// `rules`, que o motor só publica ao enviar. Se ainda sobrar uma chave que é
/// legitimamente tardia (um `if="{status}"` que um handler publica depois), o
/// teste a **nomeia**, com o porquê; o resto da lista é a falha.
fn missing_keys(path: &str, data: &ContextMap) -> crate::Result<Vec<String>> {
    use crate::{GlacierError, parser};

    let Carregada {
        mut ui,
        name,
        is_app,
        content,
    } = carregar(path, data, None)?;
    let builtins = ui.builtin_component_names.clone();
    let (avaliado, ignoradas) =
        crate::eval::rastrear_ausentes(builtins, || ui.evaluate_into_cache(&name));
    avaliado?;

    let mut missing: Vec<String> = ui
        .eval_deps
        .get(&name)
        .into_iter()
        .flatten()
        .filter(|(key, value)| value.is_none() && !ignoradas.contains(key))
        .map(|(key, _)| key.clone())
        .collect();
    // As ligações (`:value`, `:items`, `:columns`…): o widget lê a chave só ao
    // desenhar, então o avaliador acima não as viu.
    let tela = is_app.then_some(name.as_str());
    let ligadas = parser::binding_keys(&content, tela)
        .map_err(|e| GlacierError::io("template", path, std::io::Error::other(e)))?;
    // A tela inicial que mora em outro arquivo também liga chaves.
    let mut ligadas = ligadas;
    if let Some((_, arquivo)) = tela_inicial_em_arquivo(path) {
        let fonte = crate::asset_source::read_markup(&crate::asset_source::arc_disk(), &arquivo)
            .map_err(|e| GlacierError::io("template", arquivo.as_str(), e))?;
        ligadas.extend(parser::binding_keys(&fonte, None).map_err(|e| {
            GlacierError::io("template", arquivo.as_str(), std::io::Error::other(e))
        })?);
    }
    // Uma ligação por caminho (`:items = msg.lista`) não está ausente se o caminho
    // resolve dentro de um JSON do contexto.
    missing.extend(
        ligadas
            .into_iter()
            .filter(|key| crate::ctx_path::get(data, key).is_none()),
    );
    // O `form` publica `erro_<campo>` sozinho, ao enviar: antes disso a chave
    // não existe, e não é esquecimento de ninguém.
    let erros_do_form: Vec<String> = ui
        .tree_bindings
        .get(&name)
        .into_iter()
        .flat_map(|b| b.form_fields.iter().map(|f| f.error_key.clone()))
        .collect();
    missing.retain(|key| !key.starts_with("__") && !erros_do_form.contains(key));
    missing.sort();
    missing.dedup();
    Ok(missing)
}

/// O texto que o contexto guarda para `valor` e o tipo com que foi gravado — a
/// mesma conversão de um `ctx.chave = valor` num script. Falha (em vez de
/// descartar em silêncio) com um tipo que não cabe no contexto, como uma função.
fn ctx_value(lua: &Lua, chave: &str, valor: &Value) -> mlua::Result<(String, Option<Tag>)> {
    super::luau_value_to_ctx(lua, valor).ok_or_else(|| {
        mlua::Error::runtime(format!(
            "ctx '{chave}': um valor do tipo '{}' não cabe no contexto \
             (texto, número finito, booleano ou tabela de dados)",
            valor.type_name()
        ))
    })
}

/// Grava `texto` em `data` com o tipo com que veio (`None` = texto).
fn guardar(data: &mut ContextMap, chave: String, texto: String, tag: Option<Tag>) {
    data.insert_tagged(chave, texto, tag);
}

/// O arquivo da tela inicial de um `app(...)`, quando ela vem por `src`.
/// `None` para uma tela solta ou uma tela inicial escrita no próprio manifesto;
/// um arquivo ilegível ou quebrado também, e quem o carrega relata o erro.
fn tela_inicial_em_arquivo(path: &str) -> Option<(Option<String>, String)> {
    use crate::parser;
    let content = crate::asset_source::read_markup(&crate::asset_source::arc_disk(), path).ok()?;
    let manifest = parser::UiNode::parse_app_xml(&content, Some(path)).ok()??;
    let inicial = manifest
        .screens
        .iter()
        .find(|s| s.initial)
        .or_else(|| manifest.screens.first())?;
    match &inicial.source {
        parser::ScreenSource::File(src) => Some((
            manifest.script.clone(),
            crate::GlacierUI::new().resolve_import_href(src, Some(path)),
        )),
        _ => None,
    }
}

/// De onde `component(path)` tira o script: do próprio arquivo, ou — num
/// `app(...)` sem `script` seu e com a tela inicial em outro arquivo — dela.
fn arquivo_do_script(path: &str) -> String {
    match tela_inicial_em_arquivo(path) {
        Some((None, tela)) => tela,
        _ => path.to_string(),
    }
}

fn install_component(lua: &Lua) -> mlua::Result<()> {
    let component =
        lua.create_function(|lua, (path, initial): (String, Option<mlua::Table>)| {
            let script = arquivo_do_script(&path);
            let comp = LuauComponent::from_file(script.clone(), path.clone())
                .map_err(|e| mlua::Error::runtime(e.to_string()))?;
            let mut data = ContextMap::default();
            if let Some(initial) = initial {
                for pair in initial.pairs::<String, Value>() {
                    let (k, v) = pair?;
                    if matches!(v, Value::Nil) {
                        continue;
                    }
                    let (s, tag) = ctx_value(lua, &k, &v)?;
                    guardar(&mut data, k, s, tag);
                }
            }
            Ok(TestComponent::novo(comp, path, data))
        })?;
    lua.globals().set("component", component)?;
    install_viewmodel_test(lua)?;

    // `assert_renders(path)` (em `testing.luau`) chama isto: carrega o app/tela
    // com TODOS os `import`s e avalia a tela inicial. Devolve a mensagem do
    // parser (arquivo e linha) em vez de lançar, para a asserção formatá-la.
    let render_check = lua.create_function(|_, path: String| {
        Ok(
            match carregar(&path, &ContextMap::default(), None)
                .and_then(|mut c| c.ui.evaluate_into_cache(&c.name))
            {
                Ok(()) => None,
                Err(e) => Some(e.to_string()),
            },
        )
    })?;
    lua.globals().set("__glacier_render_check", render_check)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixo_de_modulo_estilo_rust() {
        let f = |p: &str| module_prefix(Path::new(p));
        assert_eq!(f("tests/format/dashboard.test.luau"), "format::dashboard");
        assert_eq!(f("views/a_test.luau"), "a");
        assert_eq!(f("x.test.luau"), "x");
    }

    #[test]
    fn roda_um_arquivo_com_acertos_e_falhas() {
        let dir = std::env::temp_dir().join(format!("glacier_t_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("a.test.luau");
        std::fs::write(
            &file,
            "function test_ok() assert_eq(1 + 1, 2) end\n\
             function test_quebra() assert_eq({a = 1}, {a = 2}) end\n\
             function test_nega() assert_ne(1, 2) end\n\
             function test_lanca() assert_fails(function() error('boom') end, 'boom') end",
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (3, 1, 0));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cada_teste_tem_um_storage_vazio_e_o_do_app_fica_intacto() {
        let dir = std::env::temp_dir().join(format!("glacier_t_storage_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // O `.glacier-storage` "de quem desenvolve", ao lado do teste.
        let do_app = dir.join(".glacier-storage");
        std::fs::create_dir_all(&do_app).unwrap();
        let file = dir.join("s.test.luau");
        std::fs::write(
            &file,
            "function test_a_grava() storage.set('k', 'um') assert_eq(storage.get('k'), 'um') end\n\
             function test_b_nao_herda() assert_eq(storage.get('k'), nil) end",
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (2, 0, 0));
        let sobrou: Vec<_> = std::fs::read_dir(&do_app).unwrap().collect();
        assert!(
            sobrou.is_empty(),
            "o teste gravou no storage do app: {sobrou:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn component_de_um_app_acha_o_script_da_tela_inicial_em_arquivo() {
        let dir = std::env::temp_dir().join(format!("glacier-app-tela-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("app.gv"),
            "app(id = t) {\n  screen(name = home, initial = true, src = \"home.screen.gv\")\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("home.screen.gv"),
            "screen {\n  resources { script \"\"\"\n    function init() ctx.ok = true end\n  \"\"\" }\n  textinput(::value = @nome)\n}\n",
        )
        .unwrap();
        let app = dir.join("app.gv").to_string_lossy().into_owned();
        let comp = LuauComponent::from_file(arquivo_do_script(&app), app.clone()).unwrap();
        let mut data = ContextMap::default();
        let mut ctx = Context::new(&mut data);
        assert!(comp.run_inner("init", None, &mut ctx).unwrap());
        let faltam = missing_keys(&app, &ContextMap::default()).unwrap();
        assert!(faltam.contains(&"nome".to_string()), "{faltam:?}");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn component_chama_handler_e_le_o_contexto() {
        let dir = std::env::temp_dir().join(format!("glacier_tc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><script>function inc() ctx.n = ctx.n + 1 end</script></screen>",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_inc()\n\
                   local c = component({:?}, {{ n = 1 }})\n\
                   c:call('inc')\n\
                   assert_eq(c:get('n'), '2')\n\
                   assert_fails(function() c:call('nao_existe') end, 'nao_existe')\n\
                 end",
                tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Com import local (o padrão desde a 0.187) a chave de registro de um
    /// componente importado por `link` é `Nome@arquivo`. Um teste que endereça a
    /// instância pelo nome curto — `tela:vm("Eco")`, que é como os apps escrevem
    /// — tem de continuar achando. Foi assim que 128 testes do rustploy-gui
    /// morreram de uma vez ao subir para a 0.187.
    #[test]
    fn vm_da_tela_e_achada_pelo_nome_curto_com_import_local() {
        let dir = std::env::temp_dir().join(format!("glacier_vm_nome_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("eco.vm.luau"),
            "return viewmodel {\n  state = { toques = 0 },\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("eco.component.gv"),
            "component {\n  viewmodel(src = \"eco.vm.luau\")\n  column { text(\"{toques}\") }\n}\n",
        )
        .unwrap();
        let app = dir.join("app.gv");
        std::fs::write(
            &app,
            "app(id = casa, imports = local) {\n  resources {\n    \
             link(rel = import, href = \"eco.component.gv\", as = Eco)\n  }\n  \
             screen(name = sala, initial = true) {\n    Eco()\n  }\n}\n",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_vm_por_nome()\n\
                   local t = component({:?})\n\
                   local v = t:vm('Eco')\n\
                   assert_eq(v:get('toques'), 0)\n\
                 end",
                app.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `:eval` roda na VM do componente: enxerga o `ctx` e os globais dele, e o
    /// `require` devolve o MESMO módulo que o handler usa (a prova: o handler lê o
    /// que o `eval` gravou no módulo).
    #[test]
    fn eval_roda_na_vm_do_componente_e_compartilha_modulos_e_ctx() {
        let dir = std::env::temp_dir().join(format!("glacier_te_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("estado.luau"), "return { api = nil }").unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><script>\
             local Estado = require('estado')\n\
             function usa() ctx.lido = Estado.api and Estado.api.nome or 'sem api' end\
             </script></screen>",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_eval()\n\
                   local c = component({:?}, {{ n = 5 }})\n\
                   c:call('usa')\n\
                   assert_eq(c:get('lido'), 'sem api')\n\
                   c:eval('require(\"estado\").api = {{ nome = \"falso\" }}; ctx.depois = ctx.n + 1')\n\
                   assert_eq(c:get('depois'), '6')\n\
                   c:call('usa')\n\
                   assert_eq(c:get('lido'), 'falso')\n\
                   assert_fails(function() c:eval('error(\"boom\")') end, 'boom')\n\
                   assert_eq(c:eval('return ctx.n + 2'), 7)\n\
                   assert_eq(c:eval('return \"x\" .. ctx.n'), 'x5')\n\
                   assert_eq(c:eval('local _ = 1'), nil)\n\
                   assert_eq(c:eval('return {{ a = {{ 1, 2 }} }}'), {{ a = {{ 1, 2 }} }})\n\
                   assert_fails(function() c:eval('return print') end, 'function')\n\
                 end",
                tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Erro de uso do `open_dialog(nome, dados)`: `dados` é uma tabela.
    #[test]
    fn open_dialog_valida_os_argumentos() {
        let dir = std::env::temp_dir().join(format!("glacier_tod_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><script>\
             function a() open_dialog('x', 'texto') end\n\
             function c() open_dialog('x', { k = 'v' }) ctx.fim = ctx['__dialog.k'] end\
             </script></screen>",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_args()\n\
                   local c = component({:?}, {{}})\n\
                   assert_fails(function() c:call('a') end, 'tabela {{ chave = valor }}')\n\
                   c:call('c')\n\
                   c:answer(nil)\n\
                   assert_eq(c:get('fim'), 'v')\n\
                 end",
                tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `:answer` retoma o handler suspenso num diálogo: `string` (um `choice`),
    /// `nil` (desistiu) e `boolean` (um `confirm{}`); sem diálogo pendente, lança;
    /// e um handler que abre outro diálogo deixa-o pendente para o próximo answer.
    #[test]
    fn answer_retoma_o_handler_suspenso_no_dialogo() {
        let dir = std::env::temp_dir().join(format!("glacier_tans_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><script>\
             function escolher() local r = open_dialog('x') ctx.r = type(r) .. ':' .. tostring(r) end\n\
             function sim_nao() local ok = confirm({ title = 'T', message = 'M' }) ctx.c = tostring(ok) end\n\
             function ficha() local r, d = open_dialog('x', { nome = 'velho', n = 2 }) ctx.f = tostring(r) .. ':' .. d.nome .. ':' .. d.n end\n\
             function dois() local a = open_dialog('a') local b = open_dialog('b') ctx.d = tostring(a) .. '+' .. tostring(b) end\
             </script></screen>",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_answer()\n\
                   local c = component({:?}, {{}})\n\
                   assert_fails(function() c:answer('x') end, 'nenhum diálogo pendente')\n\
                   c:call('escolher')\n\
                   assert_nil(c:get('r'))\n\
                   c:answer('aceitar')\n\
                   assert_eq(c:get('r'), 'string:aceitar')\n\
                   c:call('escolher')\n\
                   c:answer(nil)\n\
                   assert_eq(c:get('r'), 'nil:nil')\n\
                   c:call('sim_nao')\n\
                   c:answer(true)\n\
                   assert_eq(c:get('c'), 'true')\n\
                   c:call('sim_nao')\n\
                   c:answer(false)\n\
                   assert_eq(c:get('c'), 'false')\n\
                   c:call('ficha')\n\
                   c:answer('salvar', {{ nome = 'novo' }})\n\
                   assert_eq(c:get('f'), 'salvar:novo:2')\n\
                   c:call('dois')\n\
                   c:answer('um')\n\
                   assert_nil(c:get('d'))\n\
                   c:answer('dois')\n\
                   assert_eq(c:get('d'), 'um+dois')\n\
                   assert_fails(function() c:answer('x') end, 'nenhum diálogo pendente')\n\
                   c:call('escolher')\n\
                   assert_fails(function() c:answer(5) end, 'esperava nil, boolean ou string')\n\
                 end",
                tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// O handler publica `certo`, o markup lê `certo`, `errado` (interpolado) e
    /// `ligada` (um `:value`): só as duas últimas são esquecimento. É a tela
    /// vazia que um teste de handler não pega.
    #[test]
    fn missing_acusa_a_chave_que_o_markup_le_e_ninguem_publicou() {
        let dir = std::env::temp_dir().join(format!("glacier_tm_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><script>function init() ctx.certo = 'x' end</script>\
             <column><text content=\"{certo} {errado} {opcional|ok}\"/>\
             <progressbar :value=\"ligada\"/></column></screen>",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_missing()\n\
                   local c = component({:?})\n\
                   c:call('init')\n\
                   assert_eq(c:missing(), {{ 'errado', 'ligada' }})\n\
                 end",
                tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A árvore avaliada: texto, botão, `if`, achar por classe/id e o estilo
    /// resolvido numa largura; e `assert_renders` acusando uma view quebrada.
    #[test]
    fn a_primeira_arvore_ja_tem_a_lista_do_estado() {
        let dir = std::env::temp_dir().join(format!("glacier_lista_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("c.gv"),
            "component {\n  viewmodel {\n    return { state = { l = { { id = \"a\" }, { id = \"b\" } } }, commands = {} }\n  }\n  column {\n    each @l as p (key = id) { button(@p.id, class = aba, on_click = window.close()) }\n  }\n}\n",
        )
        .unwrap();
        let app = dir.join("app.gv");
        std::fs::write(
            &app,
            format!(
                "app(id = m) {{\n  resources {{ link(rel = import, href = {:?}, as = Cx) }}\n  screen(name = v, initial = true) {{ Cx() }}\n}}\n",
                dir.join("c.gv")
            ),
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!("function test_a() assert_eq(new({app:?}):buttons(), {{ 'a', 'b' }}) end\n"),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0));
    }

    #[test]
    fn arvore_avaliada_texts_find_style_e_assert_renders() {
        let dir = std::env::temp_dir().join(format!("glacier_ta_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.xml");
        std::fs::write(
            &tela,
            "<screen><style>.b { width: 240; } @media (max-width: 500) { .b { width: 100; } }</style>\
             <column id=\"raiz\"><text>Oi</text>\
             <button class=\"b\" on_click=\"salvar\" text=\"Salvar\"/></column></screen>",
        )
        .unwrap();
        let quebrada = dir.join("quebrada.xml");
        std::fs::write(&quebrada, "<screen><column>").unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_arvore()\n\
                   local t = component({tela:?})\n\
                   assert_eq(t:texts(), {{ 'Oi' }})\n\
                   assert_has_button(t, 'Salvar')\n\
                   assert_no_text(t, 'Erro')\n\
                   assert_eq(t:find({{ id = 'raiz' }}).kind, 'column')\n\
                   assert_eq(t:find({{ class = 'b' }}).attrs.on_click, 'salvar')\n\
                   assert_nil(t:find({{ text = 'nada' }}))\n\
                   assert_eq(t:find({{ role = 'button' }}).attrs.on_click, 'salvar')\n\
                   assert_nil(t:find({{ role = 'button', name = 'nada' }}))\n\
                   assert_eq(t:style(t:find({{ class = 'b' }})).width, '240')\n\
                   t:set_viewport(400, 800)\n\
                   assert_eq(t:style(t:find({{ class = 'b' }})).width, '100')\n\
                 end\n\
                 function test_renders() assert_renders({tela:?}) end\n\
                 function test_quebrada()\n\
                   assert_fails(function() assert_renders({quebrada:?}) end, 'quebrada.xml')\n\
                 end",
                tela = tela.to_str().unwrap(),
                quebrada = quebrada.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (3, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `new()`, `:has`/`:count`, `:store`, `:click` e `:call` com vários argumentos, numa tela
    /// com store, ViewModel e `init`.
    #[test]
    fn new_has_store_e_click() {
        let dir = std::env::temp_dir().join(format!("glacier_tnew_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("stores.luau"),
            "local S = {}\nS.nav = app_store('nav', { aba = 'filmes', itens = json.array({}), passos = 0 })\nreturn S",
        )
        .unwrap();
        std::fs::write(
            dir.join("raiz.gv"),
            r#"component {
  viewmodel {
    local S = require("stores")
    return {
      state = { cliques = 0 },
      store = S.nav,
      commands = {
        ir = function(vm, aba) S.nav.set("aba", aba); vm.cliques += 1 end,
      },
    }
  }
  column(id = raiz) {
    text(@aba, class = titulo)
    each @itens as i { text(@i.nome, class = item) }
    button("Séries", class = [aba, forte], on_click = ir("series"))
    button("Travado", class = travado, disabled = true, on_click = ir("x"))
    row(class = caixa, on_press = ir("caixa")) { text("caixa") }
  }
}
"#,
        )
        .unwrap();
        let tela = dir.join("app.gv");
        std::fs::write(
            &tela,
            r#"screen {
  resources {
    link(rel = import, href = "raiz.gv", as = Raiz)
    script """
      local S = require("stores")
      function init() S.nav.set("passos", S.nav.passos + 1) end
      function soma(a, b) S.nav.set("passos", a + b) end
    """
  }
  Raiz
  button("Global", class = global, on_click = soma(2, 3))
}
"#,
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                r##"local TELA = {tela:?}
function test_new_roda_o_init_e_semeia()
  local t = new(TELA, {{ viewport = {{ 400, 800 }}, stores = {{ nav = {{ passos = 5 }} }} }})
  assert_eq(t:store("nav"):get("passos"), 6)
  assert_eq(new(TELA, {{ init = false }}):store("nav"):get("passos"), 0)
  assert_fails(function() new(TELA, {{ viewpot = 1 }}) end, "viewpot")
end
function test_has_e_count()
  local t = new(TELA)
  assert_true(t:has("aba"))
  assert_true(t:has("#raiz"))
  assert_true(t:has({{ text = "Séries" }}))
  assert_false(t:has("nada"))
  assert_eq(t:count("item"), 0)
  t:store("nav"):set("itens", {{ {{ nome = "a" }}, {{ nome = "b" }} }})
  assert_eq(t:count("item"), 2)
  assert_eq(t:find("titulo").text, "filmes")
  assert_eq(#t:find_all("item"), 2)
  assert_fails(function() t:has({{ clas = "x" }}) end, "nenhum campo conhecido")
end
function test_store()
  local t = new(TELA)
  local nav = t:store("nav")
  nav:set({{ aba = "anime", itens = {{ {{ nome = "z" }} }} }})
  assert_eq(nav:get("itens"), {{ {{ nome = "z" }} }})
  assert_eq(t:vm("Raiz"):get("aba"), "anime")
  nav:reset("aba")
  assert_eq(nav:get("aba"), "filmes")
  nav:reset()
  assert_eq(nav:get("itens"), {{}})
  assert_fails(function() nav:get("abba") end, "abba")
  assert_fails(function() nav:set("abba", 1) end, "abba")
  assert_fails(function() t:store("navv") end, "declarados: nav")
end
function test_click()
  local t = new(TELA)
  t:click("aba")
  assert_eq(t:store("nav"):get("aba"), "series")
  assert_eq(t:vm("Raiz"):get("cliques"), 1)
  t:click("caixa")
  assert_eq(t:store("nav"):get("aba"), "caixa")
  t:click({{ text = "Global" }})
  assert_eq(t:store("nav"):get("passos"), 5)
  assert_fails(function() t:click("travado") end, "desabilitado")
  assert_fails(function() t:click("nada") end, 'class = "nada"')
  assert_fails(function() t:click("titulo") end, "não tem ação")
end
function test_call_com_argumentos()
  local t = new(TELA)
  t:call("soma", 4, 5)
  assert_eq(t:store("nav"):get("passos"), 9)
end
"##,
                tela = tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (5, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `@container` num teste Luau: a árvore já vem assentada pelo layout, sem `--layout`.
    #[test]
    fn a_arvore_do_teste_responde_ao_container() {
        let dir = std::env::temp_dir().join(format!("glacier_tc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tela = dir.join("tela.gv");
        std::fs::write(
            &tela,
            "screen {\n resources { style { .p { container: true; width: fill; max_width: 600; }\n\
             .b { width: 240; } @container (max-width: 500) { .b { width: 100; } } } }\n\
             column(class = p) { button(\"Salvar\", class = b, on_click = salvar()) } }\n",
        )
        .unwrap();
        let file = dir.join("t.test.luau");
        std::fs::write(
            &file,
            format!(
                "function test_container()\n\
                   local t = component({tela:?})\n\
                   assert_eq(t:style(t:find({{ class = 'b' }})).width, '240')\n\
                   for _ = 1, 3 do\n\
                     t:set_viewport(400, 800)\n\
                     assert_eq(t:style(t:find({{ class = 'b' }})).width, '100')\n\
                     t:set_viewport(900, 800)\n\
                     assert_eq(t:style(t:find({{ class = 'b' }})).width, '240')\n\
                   end\n\
                 end",
                tela = tela.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn consulta_se_testa_sem_rede() {
        let dir = std::env::temp_dir().join(format!("glacier_tq_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let vm = dir.join("a.vm.luau");
        std::fs::write(
            &vm,
            "return { state = { termo = '' }, queries = { lista = { keys = { 'termo' },\n\
             run = function(vm, signal) return fetch('http://x', { signal = signal }) end } } }",
        )
        .unwrap();
        let file = dir.join("a.test.luau");
        std::fs::write(
            &file,
            format!(
                "local function novo() return viewmodel_test({vm:?}) end\n\
                 function test_resolve()\n\
                   local vm = novo()\n\
                   assert_eq(vm:get('lista').status, 'loading')\n\
                   vm:resolve('lista', {{ 'a', 'b' }})\n\
                   assert_eq(vm:get('lista').status, 'ready')\n\
                   assert_eq(vm:get('lista').data, {{ 'a', 'b' }})\n\
                   vm:set('termo', 'x')\n\
                   assert_true(vm:get('lista').refreshing)\n\
                   vm:resolve('lista', {{}})\n\
                   assert_eq(vm:get('lista').data, {{}})\n\
                   vm:reload('lista')\n\
                   assert_true(vm:get('lista').refreshing)\n\
                 end\n\
                 function test_reject()\n\
                   local vm = novo()\n\
                   vm:reject('lista', 'fora do ar')\n\
                   assert_eq(vm:get('lista').status, 'error')\n\
                   assert_eq(vm:get('lista').error, 'fora do ar')\n\
                   vm:reload('lista')\n\
                   assert_eq(vm:get('lista').status, 'loading')\n\
                 end\n\
                 function test_nome_errado()\n\
                   assert_fails(function() novo():resolve('lsita', 1) end, \"consulta 'lsita'\")\n\
                 end",
                vm = vm.to_str().unwrap()
            ),
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (3, 0, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn descobre_test_por_nome_e_roda_asserts_setup_e_each() {
        let dir = std::env::temp_dir().join(format!("glacier_tn_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("n.test.luau");
        std::fs::write(
            &file,
            "local n = 0\n\
             function setup() n = n + 1 end\n\
             --- Soma.\n\
             function test_soma() assert_eq(1 + 1, 2); assert_eq(n, 1) end\n\
             function test_quebra() assert_eq({ a = 1 }, { a = 2 }) end\n\
             function test_tabela()\n\
               each({ { 1, 2 }, { 2, 3 } }, function(a, b) assert_eq(a + 1, b) end)\n\
             end\n\
             function test_tabela_quebra()\n\
               each({ { 1, 2 }, { 2, 9 } }, function(a, b) assert_eq(a + 1, b) end)\n\
             end\n\
             function test_lanca() assert_fails(function() error('boom') end, 'boom') end\n\
             function test_nulos() assert_nil(nil); assert_not_nil(1); assert_ne(1, 2) end",
        )
        .unwrap();
        let s = run_file(&file, None, Options::default());
        assert_eq!((s.passed, s.failed, s.broken_files), (4, 2, 0), "{s:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn doc_above_junta_os_tres_tracos_acima_da_funcao() {
        // `----` é régua: corta a documentação, não entra nela.
        let src = "-- nada\n---- régua\n--- Primeira.\n---\n--- Segunda.\nfunction test_x() end";
        assert_eq!(doc_above(src, 6), vec!["Primeira.", "", "Segunda."]);
        let src = "--- Perdida.\n---- régua\nfunction test_x() end";
        assert!(doc_above(src, 3).is_empty());
        let src = "--- Primeira.\n---\n--- Segunda.\nfunction test_x() end";
        assert_eq!(doc_above(src, 4), vec!["Primeira.", "", "Segunda."]);
        assert_eq!(first_paragraph(&doc_above(src, 4)), ["Primeira."]);
        assert!(doc_above("function test_x() end", 1).is_empty());
    }

    #[test]
    fn acusa_test_definido_duas_vezes() {
        let src = "function test_a() end\nfunction test_b() end\nfunction test_a() end";
        assert_eq!(duplicate_tests(src), vec!["a".to_string()]);
    }
}
