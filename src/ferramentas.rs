//! `glacier check` e `glacier fmt --migrate` (seção 9 do
//! `docs/PLANO_LINGUAGEM_GV_GSS.md`).
//!
//! Rodam **dentro do app** (o CLI faz `cargo run` com uma variável de ambiente,
//! como o `glacier test`), para usar exatamente o motor da versão do projeto.
//!
//! - **check**: parse de todo `.gv` e `.gss`, formas depreciadas, classes usadas
//!   e nunca definidas (e o contrário), e regra que pinta a cor do tema. Com
//!   `--strict`, qualquer achado reprova.
//! - **migrate**: reescreve as formas depreciadas no próprio texto — trocas
//!   pontuais, que preservam comentários, indentação e o resto do arquivo. Uma
//!   reimpressão a partir da árvore perderia os comentários (o parser os
//!   descarta), e por isso não é assim que se faz aqui.

use std::path::{Path, PathBuf};

use regex::Regex;

/// Um `Regex` de padrão fixo, compilado uma vez (e não a cada arquivo de uma
/// árvore grande, nem a cada volta de um laço).
macro_rules! re {
    ($p:expr) => {{
        static R: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new($p).unwrap());
        &*R
    }};
}

/// `glacier check`: a variável com o diretório das views.
pub const ENV_CHECK: &str = "GLACIER_CHECK";
/// `glacier check --strict`.
pub const ENV_CHECK_STRICT: &str = "GLACIER_CHECK_STRICT";
/// `glacier check --sem-ctx`: o app fechou o `ctx` global. Todo `ctx` em Luau
/// das views e toda leitura de `.gv` sem dono (nem prop, nem `state`, nem campo
/// de ViewModel/store, nem variável de `each`) viram achado.
pub const ENV_CHECK_SEM_CTX: &str = "GLACIER_CHECK_SEM_CTX";
/// `glacier check --vm-inline <pasta>`: escreve cada `viewmodel { … }` dos `.gv`
/// num `.luau` dentro da pasta (mesmo caminho relativo, mesmas linhas), para o
/// luau-lsp conferir o que só existe dentro do markup.
pub const ENV_CHECK_VM_INLINE: &str = "GLACIER_CHECK_VM_INLINE";
/// `glacier check --json`: os achados num array JSON, sozinho no `stdout`.
pub const ENV_CHECK_JSON: &str = "GLACIER_CHECK_JSON";
/// `glacier fmt`: a variável com o diretório das views.
pub const ENV_FMT: &str = "GLACIER_FMT";
/// `glacier fmt --migrate`: reescreve as formas depreciadas.
pub const ENV_FMT_MIGRATE: &str = "GLACIER_FMT_MIGRATE";
/// `glacier fmt --migrate-color`: passa o `.gss` para a semântica de cor do CSS
/// e tira o `gss_color = legacy` do `app` (o CSS é o padrão desde a 0.171).
pub const ENV_FMT_COLOR: &str = "GLACIER_FMT_COLOR";
/// `glacier fmt --check`: só diz o que mudaria, sem gravar.
pub const ENV_FMT_DRY: &str = "GLACIER_FMT_DRY";
/// `glacier check --tipos`: escreve o `ctx.d.luau` com o tipo de cada chave do
/// contexto (além dos achados). `1` usa `<raiz>/scripts/ctx.d.luau`; um caminho
/// absolute escreve ali.
pub const ENV_CHECK_TIPOS: &str = "GLACIER_CHECK_TIPOS";
/// Com o `--tipos`: só confere — o `ctx.d.luau` gravado tem de ser o que a árvore
/// geraria agora (a porta de CI). Nada é escrito.
pub const ENV_CHECK_TIPOS_CONFERE: &str = "GLACIER_CHECK_TIPOS_CONFERE";

/// Um achado do `check`. Em texto, `arquivo:linha: mensagem`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Achado {
    pub arquivo: String,
    pub linha: u32,
    pub msg: String,
    /// O nome estável da regra (`classe-orfa`), para quem lê a saída de `--json`.
    pub codigo: &'static str,
    /// A troca que resolve o achado, só quando ela é mecânica.
    pub correcao: Option<Correcao>,
}

/// Troque os bytes `inicio..fim` do arquivo por `texto`. Duas correções do mesmo arquivo
/// não se sobrepõem; aplique-as do fim para o começo, para as posições continuarem valendo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Correcao {
    pub inicio: usize,
    pub fim: usize,
    pub texto: String,
}

/// O peso de um [`Achado`]. Uma dica nunca reprova, nem com `--strict`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gravidade {
    Erro,
    Aviso,
    Dica,
}

impl Achado {
    pub fn gravidade(&self) -> Gravidade {
        match self.codigo {
            "sintaxe" | "estilo-invalido" | "nome-repetido" => Gravidade::Erro,
            "lista-sem-virtualize" => Gravidade::Dica,
            _ => Gravidade::Aviso,
        }
    }

    fn json(&self) -> serde_json::Value {
        let mut v = serde_json::json!({
            "arquivo": self.arquivo,
            "linha": self.linha,
            "codigo": self.codigo,
            "gravidade": match self.gravidade() {
                Gravidade::Erro => "erro",
                Gravidade::Aviso => "aviso",
                Gravidade::Dica => "dica",
            },
            "msg": self.msg,
        });
        if let Some(c) = &self.correcao {
            v["correcao"] =
                serde_json::json!({ "inicio": c.inicio, "fim": c.fim, "texto": c.texto });
        }
        v
    }
}

impl std::fmt::Display for Achado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let dica = if self.gravidade() == Gravidade::Dica {
            "dica: "
        } else {
            ""
        };
        write!(f, "{}:{}: {dica}{}", self.arquivo, self.linha, self.msg)
    }
}

/// Todos os arquivos com uma das extensões, recursivamente, em ordem.
///
/// Uma biblioteca de UI dentro da árvore é outra raiz, e fica de fora: o `fmt` não
/// reescreve a cópia de terceiro, e o `check` a lê com as regras dela
/// ([`verificar_lib`]). Quando a própria `raiz` é uma biblioteca, fica de fora o app de
/// demonstração (uma pasta com `Cargo.toml`), que segue as regras de um app.
fn arquivos(raiz: &Path, ext: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn anda(d: &Path, ext: &[&str], outra_raiz: &dyn Fn(&Path) -> bool, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        let mut es: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        es.sort();
        for p in es {
            if p.is_dir() {
                if !outra_raiz(&p) {
                    anda(&p, ext, outra_raiz, out);
                }
            } else if p
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| ext.contains(&x))
            {
                out.push(p);
            }
        }
    }
    let em_lib = pasta_da_lib(raiz).is_some();
    let outra_raiz = |d: &Path| {
        d.join(crate::bibliotecas::MANIFESTO).is_file() || em_lib && d.join("Cargo.toml").is_file()
    };
    anda(raiz, ext, &outra_raiz, &mut out);
    out
}

// ───────────────────────────── check ─────────────────────────────

/// Um bloco `style { … }` achado no texto de um `.gv`, em posições de byte.
struct BlocoStyle {
    /// Onde começa a palavra `style`.
    inicio: usize,
    /// O CSS, entre o `{` e o `}`.
    corpo: std::ops::Range<usize>,
}

/// Os blocos `style { … }` de um `.gv`, na ordem. Um `style` dentro de comentário
/// ou de string não conta.
fn blocos_style(src: &str) -> Vec<BlocoStyle> {
    let re = re!(r"(?m)\bstyle(?:\s*\([^()]*\))?\s*\{");
    let mut out: Vec<BlocoStyle> = Vec::new();
    for m in re.find_iter(src) {
        if out.last().is_some_and(|b| m.start() < b.corpo.end) {
            continue;
        }
        let inicio_da_linha = src[..m.start()].rfind('\n').map_or(0, |i| i + 1);
        let antes = src[inicio_da_linha..m.start()].trim_start();
        if antes.starts_with("/*") || antes.contains("//") || antes.matches('"').count() % 2 == 1 {
            continue;
        }
        if let Some(fim) = fecha_css(src, m.end()) {
            out.push(BlocoStyle {
                inicio: m.start(),
                corpo: m.end()..fim,
            });
        }
    }
    out
}

/// A posição do `}` que fecha o CSS começado em `ini`.
fn fecha_css(src: &str, ini: usize) -> Option<usize> {
    let b = src.as_bytes();
    let (mut i, mut prof) = (ini, 0u32);
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += 2 + src.get(i + 2..)?.find("*/")? + 2;
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < b.len() && b[i] != q && b[i] != b'\n' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'{' => prof += 1,
            b'}' if prof == 0 => return Some(i),
            b'}' => prof -= 1,
            _ => {}
        }
        i += 1;
    }
    None
}

/// Os blocos `style { … }` de um `.gv`: (linha do corpo, corpo).
fn styles_do_gv(src: &str) -> Vec<(u32, String)> {
    blocos_style(src)
        .into_iter()
        .map(|b| {
            let linha = src[..b.corpo.start].matches('\n').count() as u32 + 1;
            (linha, src[b.corpo].to_string())
        })
        .collect()
}

/// `style """…"""` (a forma antiga) vira `style { … }`.
fn migrar_style_em_bloco(src: &str) -> (String, usize) {
    let re = re!(r#"(?s)\b(style(?:\s*\([^()]*\))?)\s*"""(.*?)""""#);
    let mut n = 0;
    let s = re.replace_all(src, |c: &regex::Captures| {
        let todo = c.get(0).unwrap();
        let inicio_da_linha = src[..todo.start()].rfind('\n').map_or(0, |i| i + 1);
        if src[inicio_da_linha..todo.start()].contains("//") {
            return todo.as_str().to_string();
        }
        n += 1;
        format!("{} {{{}}}", &c[1], &c[2])
    });
    (s.into_owned(), n)
}

/// As classes ESTÁTICAS que um `.gv` usa: os nomes de `class = …` (sem as partes
/// `{…}`, que são dinâmicas) e os de `class:nome = …`, com a linha.
fn classes_usadas(src: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    // `class = [a, b]` é lida mais abaixo, item por item.
    // `class` e os atributos de classe de um widget (`panel_class`, `item_class`,
    // `button_class`, `row_class`…), que pintam um nó de dentro.
    let attr = re!(r#"\b(?:class|[a-z]+_class)\s*=\s*(?:"([^"]*)"|([^\s,)"\[=][^\s,)"\[]*))"#);
    let cond = re!(r"\bclass:([A-Za-z0-9_-]+)\s*=");
    let chaves = re!(r"\{[^}]*\}");
    for c in attr.captures_iter(src) {
        let m = c.get(1).or(c.get(2)).unwrap();
        let linha = src[..m.start()].matches('\n').count() as u32 + 1;
        // Uma expressão `{…}` inteira pode ter espaço dentro: tira-a primeiro
        // (marcando o lugar), e o token que tocava nela (`b--{@x}`) é dinâmico.
        let fixo = chaves.replace_all(m.as_str(), "\u{1}");
        for nome in fixo.split_whitespace() {
            if !nome.contains(['\u{1}', '@', '{', '}']) {
                out.push((nome.to_string(), linha));
            }
        }
    }
    for c in cond.captures_iter(src) {
        let m = c.get(1).unwrap();
        let linha = src[..m.start()].matches('\n').count() as u32 + 1;
        out.push((m.as_str().to_string(), linha));
    }
    // As formas da 0.170: `class = [a, b--x, @extra]` e `:class.nome = expr`.
    let lista = re!(r"\bclass\s*=\s*\[([^\]]*)\]");
    for c in lista.captures_iter(src) {
        let m = c.get(1).unwrap();
        let linha = src[..m.start()].matches('\n').count() as u32 + 1;
        for nome in m.as_str().split(',').map(str::trim) {
            if !nome.is_empty() && !nome.contains(['@', '{', '}', '"']) {
                out.push((nome.to_string(), linha));
            }
        }
    }
    let ponto = re!(r":class\.([A-Za-z0-9_-]+)\s*=");
    for c in ponto.captures_iter(src) {
        let m = c.get(1).unwrap();
        let linha = src[..m.start()].matches('\n').count() as u32 + 1;
        out.push((m.as_str().to_string(), linha));
    }
    out
}

/// Frente 11: o `style { … }` sem marca de um arquivo cujas classes outro arquivo
/// usa. Hoje ele vaza para o app inteiro, e é desse vazamento que a outra tela
/// vive; quando o `style` ficar local por padrão, ela perde o estilo. O
/// `--migrate` o marca `style(global = true)` — o que ele já é, dito por escrito.
fn marca_styles_globais(gvs: &[(PathBuf, String)]) -> std::collections::HashMap<PathBuf, String> {
    use std::collections::{HashMap, HashSet};
    let usadas: Vec<HashSet<String>> = gvs
        .iter()
        .map(|(_, src)| classes_usadas(src).into_iter().map(|(c, _)| c).collect())
        .collect();
    let mut out = HashMap::new();
    for (i, (p, src)) in gvs.iter().enumerate() {
        let (src, _) = migrar_style_em_bloco(src);
        let mut novo = src.clone();
        // De trás para a frente: inserir não desloca o que ainda falta.
        for bloco in blocos_style(&src).into_iter().rev() {
            let cabeca = &src[bloco.inicio..bloco.corpo.start - 1];
            if cabeca.contains('(') {
                continue;
            }
            let definidas: HashSet<String> = classes_definidas(&src[bloco.corpo])
                .into_iter()
                .map(|(n, _)| n)
                .collect();
            let fora = usadas
                .iter()
                .enumerate()
                .any(|(j, u)| j != i && u.iter().any(|x| definidas.contains(x)));
            if fora {
                novo.insert_str(bloco.inicio + "style".len(), "(global = true)");
            }
        }
        if novo != src {
            out.insert(p.clone(), novo);
        }
    }
    out
}

/// As classes que um texto `.gss` define (em qualquer posição de um seletor),
/// com a linha (relativa ao texto).
fn classes_definidas(gss: &str) -> Vec<(String, u32)> {
    let sem_coment = re!(r"(?s)/\*.*?\*/").replace_all(gss, |c: &regex::Captures| {
        c[0].chars()
            .map(|ch| if ch == '\n' { '\n' } else { ' ' })
            .collect::<String>()
    });
    let seletor = re!(r"([^{};]*)\{");
    let classe = re!(r"\.([A-Za-z_][A-Za-z0-9_-]*)");
    let mut out = Vec::new();
    for c in seletor.captures_iter(&sem_coment) {
        let s = c.get(1).unwrap();
        if s.as_str().trim_start().starts_with('@') {
            continue;
        }
        let linha = sem_coment[..s.start()].matches('\n').count() as u32 + 1;
        // `&--x` (aninhamento) não define uma classe solta; o nome completo
        // depende do pai — e o pai já foi contado.
        for k in classe.captures_iter(s.as_str()) {
            out.push((k[1].to_string(), linha));
        }
    }
    out
}

/// O `glacier check` de um diretório de views. Devolve os achados; `Err` só para
/// erro de E/S.
///
/// Num app, confere também cada biblioteca instalada, mas só no que quebraria ou
/// alcançaria o app ([`verificar_lib`]): estilo e classe órfã são assunto do autor dela,
/// que os vê rodando o `check` na pasta da biblioteca.
pub fn check(raiz: &Path, estrito: bool) -> std::io::Result<Vec<Achado>> {
    crate::stylesheet::set_estrito(estrito);
    let mut achados = Vec::new();
    let gvs = arquivos(raiz, &["gv"]);
    let gsss = arquivos(raiz, &["gss"]);
    let lus = arquivos(raiz, &["luau"]);
    let mut usadas: Vec<(String, String, u32)> = Vec::new();
    let mut definidas: Vec<(String, String, u32)> = Vec::new();
    let mut breakpoints: Vec<String> = Vec::new();
    let mut tema_fundo: Option<String> = None;

    for p in &gvs {
        let nome = p.display().to_string();
        let src = std::fs::read_to_string(p)?;
        match crate::gv::formas_depreciadas_em(&src, p) {
            Ok(formas) => {
                for (linha, msg) in formas {
                    achados.push(Achado {
                        codigo: "forma-depreciada",
                        correcao: None,
                        arquivo: nome.clone(),
                        linha,
                        msg: msg.to_string(),
                    });
                }
            }
            Err(d) => achados.push(Achado {
                codigo: "sintaxe",
                correcao: None,
                arquivo: nome.clone(),
                linha: d.line,
                msg: d.message,
            }),
        }
        for (c, l) in classes_usadas(&src) {
            usadas.push((c, nome.clone(), l));
        }
        for (linha0, corpo) in styles_do_gv(&src) {
            if let Err(e) = crate::stylesheet::StyleSheet::parse_in(&corpo, Some(&nome), linha0) {
                achados.push(Achado {
                    codigo: "estilo-invalido",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha0,
                    msg: e.to_string(),
                });
            }
            for (c, l) in classes_definidas(&corpo) {
                definidas.push((c, nome.clone(), linha0 + l - 1));
            }
        }
    }
    let mut regras_com_fundo: Vec<(String, u32, String, String)> = Vec::new();
    for p in &gsss {
        let nome = p.display().to_string();
        let src = std::fs::read_to_string(p)?;
        match crate::stylesheet::StyleSheet::parse_in(&src, Some(&nome), 1) {
            Ok(sheet) => {
                breakpoints.extend(sheet.breakpoints.iter().map(|b| b.name.clone()));
                if let Some(t) = &sheet.theme
                    && let Some(bg) = t.get("background")
                {
                    tema_fundo = Some(crate::stylesheet::substitute_vars(bg, &sheet.variables));
                }
                let propositais = fundos_propositais(&src);
                for (classe, regra) in &sheet.rules {
                    if let Some(bg) = &regra.background {
                        if propositais.contains(classe.as_str()) {
                            continue;
                        }
                        let bg = crate::stylesheet::substitute_vars(bg, &sheet.variables);
                        regras_com_fundo.push((nome.clone(), 0, format!(".{classe}"), bg));
                    }
                }
            }
            Err(e) => achados.push(Achado {
                codigo: "estilo-invalido",
                correcao: None,
                arquivo: nome.clone(),
                linha: 1,
                msg: e.to_string(),
            }),
        }
        for (c, l) in classes_definidas(&src) {
            definidas.push((c, nome.clone(), l));
        }
    }
    // O fundo do tema também pode vir de um `theme.json` ao lado.
    if tema_fundo.is_none() {
        for p in arquivos(raiz, &["json"]) {
            if p.file_name().is_some_and(|n| n == "theme.json")
                && let Ok(t) = std::fs::read_to_string(&p)
                && let Ok(v) = serde_json::from_str::<serde_json::Value>(&t)
                && let Some(bg) = v.get("background").and_then(|b| b.as_str())
            {
                tema_fundo = Some(bg.to_string());
            }
        }
    }
    if let Some(tema) = &tema_fundo {
        for (arq, linha, sel, bg) in &regras_com_fundo {
            if bg.trim().eq_ignore_ascii_case(tema.trim()) {
                achados.push(Achado {
                    codigo: "fundo-do-tema",
                    correcao: None,
                    arquivo: arq.clone(),
                    linha: (*linha).max(1),
                    msg: format!(
                        "`{sel}` pinta a cor do tema ({bg}) — o tema já pinta a janela; numa caixa grande isso é uma camada redobrada por quadro (PRIMITIVAS.md, \"O que custa num quadro\")"
                    ),
                });
            }
        }
    }
    // Classes: usada e nunca definida; definida e nunca usada.
    let def: std::collections::HashSet<&str> = definidas.iter().map(|d| d.0.as_str()).collect();
    let mut uso: std::collections::HashSet<&str> = usadas.iter().map(|u| u.0.as_str()).collect();
    // O app pode repintar as classes que um componente embutido usa (`.field-label`
    // do `field`): essas contam como usadas.
    let das_embutidas = classes_dos_embutidos();
    uso.extend(das_embutidas.iter().map(String::as_str));
    // Uma classe do app que só uma biblioteca usa: a folha global alcança o markup dela.
    let das_libs: Vec<String> = libs_do_app(raiz)
        .iter()
        .flat_map(|l| arquivos(l, &["gv"]))
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .flat_map(|src| classes_usadas(&src))
        .map(|(c, _)| c)
        .collect();
    uso.extend(das_libs.iter().map(String::as_str));
    // E as que os diálogos do motor leem (`confirm`, `open_dialog`…).
    uso.extend(crate::dialogs::DIALOG_CLASSES.iter().copied());
    let mut vistas = std::collections::HashSet::new();
    for (c, arq, l) in &usadas {
        if !def.contains(c.as_str()) && vistas.insert(("u", c.clone())) {
            achados.push(Achado {
                codigo: "classe-indefinida",
                correcao: None,
                arquivo: arq.clone(),
                linha: *l,
                msg: format!("a classe `{c}` é usada e nenhum `.gss` nem `style` a define"),
            });
        }
    }
    for (c, arq, l) in &definidas {
        // Utilitários (`u-*`) e modificadores podem existir para uso futuro ou
        // por interpolação (`x--{@estado}`); o aviso só vale para o resto.
        let dinamico_possivel = c.contains("--");
        if !uso.contains(c.as_str())
            && !c.starts_with("u-")
            && !dinamico_possivel
            && vistas.insert(("d", c.clone()))
        {
            achados.push(Achado {
                codigo: "classe-orfa",
                correcao: None,
                arquivo: arq.clone(),
                linha: *l,
                msg: format!("a classe `{c}` é definida e nenhum `.gv` a usa"),
            });
        }
    }
    // ── o que as Frentes 1, 6, 8 e 11 do `TODO.md` acrescentam ──────────────
    let pan = panorama(raiz)?;
    achados.extend(verificar_handlers(&gvs, &pan, estrito));
    achados.extend(verificar_acao_nua(&gvs, &pan));
    achados.extend(verificar_nome_solto(&gvs));
    achados.extend(verificar_verdade(&gvs, &pan));
    achados.extend(verificar_imports(&gvs, &pan));
    achados.extend(verificar_lazy_imports(&gvs, &lus, raiz));
    achados.extend(verificar_sombra(&gvs, &pan));
    achados.extend(verificar_conflitos(&pan));
    achados.extend(verificar_cor(&gvs, &gsss));
    achados.extend(verificar_media(&gvs, &gsss, &lus, breakpoints));
    achados.extend(verificar_arvore(&gvs, &gsss));
    let de_tipo = verificar_tipos(raiz, &gvs, &lus, estrito, &achados);
    achados.extend(de_tipo);
    corrigir(&mut achados, &pan);
    match pasta_da_lib(raiz) {
        Some(lib) => achados.extend(verificar_lib(lib, &gvs, &lus)?),
        None => {
            if std::env::var(ENV_CHECK_SEM_CTX).is_ok_and(|v| v == "1") {
                achados.extend(verificar_sem_ctx(raiz, &gvs)?);
            }
            achados.extend(verificar_referencias_a_libs(&gvs, &lus));
            for lib in libs_do_app(raiz) {
                let gvs = arquivos(&lib, &["gv"]);
                let lus = arquivos(&lib, &["luau"]);
                achados.extend(verificar_sintaxe(&gvs, &arquivos(&lib, &["gss"]))?);
                achados.extend(verificar_lib(&lib, &gvs, &lus)?);
            }
        }
    }

    crate::stylesheet::set_estrito(false);
    Ok(achados)
}

fn textos(arquivos: &[PathBuf]) -> impl Iterator<Item = String> {
    arquivos
        .iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
}

/// Nomes para o leitor de tela e listas sem `virtualize` ([`crate::gv::conferencia`]).
/// Um `.gv` que não parseia já tem o achado dele.
fn verificar_arvore(gvs: &[PathBuf], gsss: &[PathBuf]) -> Vec<Achado> {
    let mut out = Vec::new();
    // Uma folha quebrada já tem o achado dela.
    let mut folhas: Vec<_> = textos(gsss)
        .filter_map(|src| crate::stylesheet::parse_gss(&src).ok())
        .collect();
    for src in textos(gvs) {
        folhas.extend(
            blocos_style(&src)
                .iter()
                .filter_map(|b| crate::stylesheet::parse_gss(&src[b.corpo.clone()]).ok()),
        );
    }
    for p in gvs {
        let problemas = std::fs::read_to_string(p)
            .ok()
            .and_then(|src| crate::gv::conferencia::conferir(&src, p, &folhas).ok());
        for (linha, problema) in problemas.into_iter().flatten() {
            out.push(Achado {
                arquivo: p.display().to_string(),
                linha,
                msg: problema.msg().to_string(),
                codigo: problema.codigo(),
                correcao: None,
            });
        }
    }
    out
}

/// O tipo de cada `@caminho` ([`crate::gv::tipagem`]). `ja` são os achados anteriores: o
/// argumento de uma ação que a conferência de assinaturas já acusou não sai duas vezes.
fn verificar_tipos(
    raiz: &Path,
    gvs: &[PathBuf],
    luaus: &[PathBuf],
    estrito: bool,
    ja: &[Achado],
) -> Vec<Achado> {
    crate::gv::tipagem::conferir(raiz, gvs, luaus, estrito)
        .into_iter()
        .map(|p| Achado {
            arquivo: p.arquivo.display().to_string(),
            linha: p.linha,
            msg: p.msg,
            codigo: p.codigo,
            correcao: None,
        })
        .filter(|a| {
            let Some(inicio) = a.msg.split(" (`").next() else {
                return true;
            };
            a.codigo != "argumento-incompativel"
                || !ja.iter().any(|j| {
                    j.arquivo == a.arquivo && j.linha == a.linha && j.msg.starts_with(inicio)
                })
        })
        .collect()
}

/// Preenche a [`Correcao`] dos achados que o `fmt --migrate` sabe reescrever. Uma por
/// linha: no segundo achado da mesma linha ela seria a mesma troca, aplicada duas vezes.
fn corrigir(achados: &mut [Achado], pan: &Panorama) {
    let bools = chaves_bool(pan);
    let mut arquivos: std::collections::HashMap<String, Option<(String, String)>> =
        Default::default();
    let mut linhas = std::collections::HashSet::new();
    for a in achados {
        if !matches!(a.codigo, "forma-depreciada" | "acao-nua") {
            continue;
        }
        let textos = arquivos.entry(a.arquivo.clone()).or_insert_with(|| {
            let src = std::fs::read_to_string(&a.arquivo).ok()?;
            let (novo, _) = migrar_gv_com(&src, Some(&bools));
            let (novo, _) = migrar_props_de_acao(&novo, &pan.props_de_acao);
            Some((src, novo))
        });
        if let Some((src, novo)) = textos
            && !linhas.contains(&(a.arquivo.clone(), a.linha))
            && let Some(c) = troca_na_linha(src, novo, a.linha)
            && resolve(src, &c, a.codigo, pan)
        {
            a.correcao = Some(c);
            linhas.insert((a.arquivo.clone(), a.linha));
        }
    }
}

/// A diferença entre os dois textos na linha `linha` (a partir de 1), sem o começo e o
/// fim em comum. `None` se a reescrita mudou o número de linhas: aí a troca não cabe numa.
fn troca_na_linha(src: &str, novo: &str, linha: u32) -> Option<Correcao> {
    if src.split('\n').count() != novo.split('\n').count() {
        return None;
    }
    let i = (linha as usize).checked_sub(1)?;
    let (velha, nova) = (src.split('\n').nth(i)?, novo.split('\n').nth(i)?);
    if velha == nova {
        return None;
    }
    let comeco: usize = src.split('\n').take(i).map(|l| l.len() + 1).sum();
    let iguais = |a: &mut dyn Iterator<Item = char>, b: &mut dyn Iterator<Item = char>| {
        a.zip(b)
            .take_while(|(x, y)| x == y)
            .map(|(x, _)| x.len_utf8())
            .sum::<usize>()
    };
    let antes = iguais(&mut velha.chars(), &mut nova.chars());
    let depois = iguais(
        &mut velha[antes..].chars().rev(),
        &mut nova[antes..].chars().rev(),
    );
    Some(Correcao {
        inicio: comeco + antes,
        fim: comeco + velha.len() - depois,
        texto: nova[antes..nova.len() - depois].to_string(),
    })
}

/// Aplicada sozinha, a troca deixa o arquivo parseando e com menos achados da regra dela?
fn resolve(src: &str, c: &Correcao, codigo: &str, pan: &Panorama) -> bool {
    let novo = format!("{}{}{}", &src[..c.inicio], c.texto, &src[c.fim..]);
    let conta = |s: &str| {
        let formas = crate::gv::formas_depreciadas(s).ok()?;
        Some(match codigo {
            "acao-nua" => acoes_nuas_em_props(s, &pan.props_de_acao).len(),
            _ => formas.len(),
        })
    };
    matches!((conta(src), conta(&novo)), (Some(a), Some(b)) if b < a)
}

/// As chaves que a árvore grava como bool: só nelas o `== "true"` vira teste de verdade
/// (Frente 1). O resto é texto comparando com texto.
fn chaves_bool(pan: &Panorama) -> std::collections::HashSet<String> {
    pan.chaves
        .tipos
        .iter()
        .filter(|(_, t)| **t == crate::handlers::Tipo::Bool)
        .map(|(k, _)| k.clone())
        .collect()
}

/// Widgets cujo texto digitado mora no próprio widget enquanto não há `::value`:
/// trocado o ramo do `if @media`, o que a pessoa escreveu some com ele. Alternância
/// de regex, na grafia do parser (`src/parser.rs`).
const CAMPOS_DE_TEXTO: &str = "textinput|input|textarea|texteditor|editor|maskedinput|comboedit|editablecombo|autocomplete|completer|otpinput";

/// Os campos que `@media.` resolve. Outro nome depois do ponto não é o viewport:
/// cai no contexto como a chave literal `media.<nome>` e lê vazio.
const CAMPOS_DO_MEDIA: &[&str] = &["width", "height", "portrait", "platform", "is", "between"];

/// Os de `@container.`.
const CAMPOS_DO_CONTAINER: &[&str] = &["width", "height", "portrait", "is", "between"];

/// O texto com `//` e `/* … */` trocados por espaços, um caractere por caractere,
/// com as quebras preservadas — para as varreduras de `@media` não acusarem o que
/// está escrito em comentário.
///
/// Não reusa [`crate::stylesheet::strip_comments`]: ele não conhece strings, e num
/// `.gv` um `https://` **dentro de aspas** é texto (sem aspas é que vira comentário
/// — a armadilha está no `AGENTS.md` dos presets). Engolir a aspa de fechamento
/// deixaria os balanceadores deste módulo sem par e silenciaria achados verdadeiros
/// dali em diante no arquivo.
///
/// A troca é 1-para-1 em **caracteres**, não em bytes: comentário com acento encolhe
/// em bytes. Daí a varredura usar só o texto limpo, também no `linha_de` — o offset
/// do texto limpo não fatia o original.
fn sem_comentarios(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < c.len() {
        // String de bloco `"""` (o prefixo `l`/`s` cai aqui mesmo): vai literal.
        if c[i] == '"' && c.get(i + 1) == Some(&'"') && c.get(i + 2) == Some(&'"') {
            out.push_str("\"\"\"");
            i += 3;
            while i < c.len() {
                if c[i] == '"' && c.get(i + 1) == Some(&'"') && c.get(i + 2) == Some(&'"') {
                    out.push_str("\"\"\"");
                    i += 3;
                    break;
                }
                out.push(c[i]);
                i += 1;
            }
            continue;
        }
        if c[i] == '"' || c[i] == '\'' {
            let q = c[i];
            out.push(q);
            i += 1;
            while i < c.len() && c[i] != q && c[i] != '\n' {
                if c[i] == '\\' && i + 1 < c.len() {
                    out.push(c[i]);
                    i += 1;
                }
                out.push(c[i]);
                i += 1;
            }
            if i < c.len() && c[i] == q {
                out.push(c[i]);
                i += 1;
            }
            continue;
        }
        if c[i] == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if c[i] == '/' && c.get(i + 1) == Some(&'*') {
            out.push_str("  ");
            i += 2;
            while i < c.len() {
                if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    out.push_str("  ");
                    i += 2;
                    break;
                }
                out.push(if c[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Media responsiva: breakpoint desconhecido, faixa invalida (`between` com a
/// esquerda >= direita), leitura de tamanho que não tem limiar extraível, chave de
/// contexto chamada `media` (o prefixo é reservado) e campo de texto sem vínculo
/// dentro de um ramo que depende do viewport.
fn verificar_media(
    gvs: &[PathBuf],
    gsss: &[PathBuf],
    lus: &[PathBuf],
    breakpoints: Vec<String>,
) -> Vec<Achado> {
    let mut out = Vec::new();
    // O motor cai nos três padrões (`breakpoints_ativas` → `breakpoints_padrao`)
    // quando nenhum `.gss` declara `@breakpoints`, então um `@media.is("mobile")`
    // sem a folha é válido e não pode ser achado. A lista vinha só do que estava
    // declarado — e no ramo do `.gv` isso acusava `mobile`, `tablet` e `desktop`
    // em qualquer app que não escreveu `@breakpoints`.
    let breakpoints = if breakpoints.is_empty() {
        crate::stylesheet::breakpoints_padrao()
            .into_iter()
            .map(|b| b.name)
            .collect()
    } else {
        breakpoints
    };
    let bps: std::collections::HashSet<&str> = breakpoints.iter().map(String::as_str).collect();

    for p in gsss {
        let nome = p.display().to_string();
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        // Comentário de CSS não é consulta de verdade: `/* @media (breakpoint:
        // velho) */` não casa nada e não deve ser achado.
        let src = sem_comentarios(&src);
        for c in re!(r"@(?:media|container)\s*\([^)]*\bbreakpoint\s*:\s*([^)\s]+)\s*\)")
            .captures_iter(&src)
        {
            let nome_bp = c[1].trim().trim_matches(['"', '\'']);
            if !bps.contains(nome_bp) {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, c.get(1).unwrap().start()),
                    msg: format!("o breakpoint '{nome_bp}' não existe em `@breakpoints`"),
                });
            }
        }
    }

    // `container` não é reservado: se o app tem um nome desses, `@container.x` é dele.
    let nome_do_app = re!(
        r#"\bas\s+container\b|\bctx\.container\b|\bname\s*=\s*"?container\b|\bcontainer\s*(?:=[^=]|:)"#
    );
    let container_no_luau = textos(lus).any(|src| nome_do_app.is_match(&src));

    for p in gvs {
        let nome = p.display().to_string();
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        // Foi o que o primeiro contato com um app real mostrou: um `// … ver @media`
        // num `.gv` virava achado, e com `--strict` isso quebra a porta de CI por um
        // comentário. Toda a varredura abaixo anda no texto limpo, inclusive o
        // `linha_de` — ver [`sem_comentarios`] sobre os offsets.
        let src = sem_comentarios(&src);
        let estilos = blocos_style(&src);
        let em_css = |off: usize| estilos.iter().any(|b| b.corpo.contains(&off));
        let container_do_app =
            container_no_luau || nome_do_app.find_iter(&src).any(|m| !em_css(m.start()));
        for c in re!(r#"@(?:media|container)\.is\s*\(\s*["']([^"']+)["']"#).captures_iter(&src) {
            let nome_bp = c[1].trim();
            if !bps.contains(nome_bp) {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, c.get(1).unwrap().start()),
                    msg: format!("o breakpoint '{nome_bp}' não existe em `@breakpoints`"),
                });
            }
        }
        for c in re!(r"@(media|container)\.between\s*\(\s*([^,\s)]+)\s*,\s*([^)\s]+)\s*\)")
            .captures_iter(&src)
        {
            if let (Ok(a), Ok(b)) = (c[2].parse::<f32>(), c[3].parse::<f32>())
                && a >= b
            {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, c.get(0).unwrap().start()),
                    msg: format!(
                        "`@{}.between({a}, {b})` é vazia: a faixa é `[min, max)`",
                        &c[1]
                    ),
                });
            }
        }
        // Uma comparação simples tem limiar extraível. O resto (texto, soma,
        // igualdade) reavalia a cada resize; ainda funciona, mas o check avisa.
        for c in re!(r"@(media|container)\.(?:width|height)").captures_iter(&src) {
            let ini = c.get(0).unwrap().start();
            let prefixo = &c[1];
            if prefixo == "container" && container_do_app {
                continue;
            }
            let fim = (ini + 160).min(src.len());
            let janela = &src[ini..fim];
            let tem_limiar = janela.contains(['<', '>']);
            if !tem_limiar {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, ini),
                    msg: format!("`@{prefixo}.width`/`height` fora de `<`/`>` reavalia a cada resize; use `@{prefixo}.between` ou uma comparação simples"),
                });
            }
        }
        // `media` é prefixo reservado, como o `app` de `@app.x`: uma chave de
        // contexto com esse nome não é lida pelo template (`@media.width` resolve
        // no viewport), e `@media.<outra-coisa>` cai no contexto como a chave
        // literal `media.<outra-coisa>` — quase sempre um typo silencioso.
        //
        // Os blocos `style { … }` do `.gv` ficam de fora: ali dentro o texto é CSS,
        // e `@media (max-width: 600)` é a at-rule, não o prefixo do template.
        // O crate `regex` não tem lookahead: casa o `@media` com o byte seguinte e
        // decide em código. Letra/dígito/_ é outro nome (não é a chave `media`);
        // `.` é o prefixo do viewport (o campo desconhecido tem aviso próprio);
        // `(` é uma chamada.
        for c in re!(r"@media(.)?").captures_iter(&src) {
            if let Some(antes) = c.get(1) {
                let ch = antes.as_str().chars().next().unwrap_or(' ');
                if ch.is_alphanumeric() || ch == '_' || ch == '.' || ch == '(' {
                    continue;
                }
            }
            if em_css(c.get(0).unwrap().start()) {
                continue;
            }
            out.push(Achado {
                codigo: "media",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_de(&src, c.get(0).unwrap().start()),
                msg: "`@media` aqui é uma chave de contexto, e `media` é prefixo reservado do viewport: o nome solto ainda é lido, mas `@media.width` não — renomeie a chave de contexto".into(),
            });
        }
        for c in re!(r"\{media\}").find_iter(&src) {
            out.push(Achado {
                codigo: "media",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_de(&src, c.start()),
                msg: "`{media}` lê uma chave de contexto chamada `media`, que é prefixo reservado — renomeie".into(),
            });
        }
        for c in re!(r#"\bctx\.media\b|\bctx\[\s*["']media["']\s*\]"#).find_iter(&src) {
            out.push(Achado {
                codigo: "media",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_de(&src, c.start()),
                msg:
                    "`ctx.media` não é lido pelo template: `media` é prefixo reservado do viewport"
                        .into(),
            });
        }
        for c in re!(r"@container\.([a-zA-Z_][\w]*)").captures_iter(&src) {
            let campo = &c[1];
            if container_do_app || CAMPOS_DO_CONTAINER.contains(&campo) {
                continue;
            }
            out.push(Achado {
                codigo: "media",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_de(&src, c.get(1).unwrap().start()),
                msg: format!(
                    "`@container.{campo}` não existe — os campos são `{}`",
                    CAMPOS_DO_CONTAINER.join("`, `")
                ),
            });
        }
        for c in re!(r"@media\.([a-zA-Z_][\w]*)").captures_iter(&src) {
            let campo = c.get(1).unwrap().as_str();
            if em_css(c.get(0).unwrap().start()) {
                continue;
            }
            if !CAMPOS_DO_MEDIA.contains(&campo) {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, c.get(1).unwrap().start()),
                    msg: format!(
                        "`@media.{campo}` não existe — os campos são {}; se é uma chave sua, o nome colide com o prefixo reservado",
                        CAMPOS_DO_MEDIA[..4].join("`, `")
                    ),
                });
            }
        }
        // Um ramo que depende do viewport recria os nós de dentro, e o texto
        // digitado num campo sem `::value` vive no próprio widget: troca o ramo,
        // troca a instância do iced, some o que a pessoa escreveu. Vale também na
        // forma curta (`textinput(if = @media…, …)`), que é o mesmo decision point.
        let ramos = ramos_media_em(&src);
        for (off, tag, ini_a, fim_a) in campos_de_texto(&src) {
            let attrs = &src[ini_a..fim_a];
            if attrs.contains("::") {
                continue;
            }
            let dentro = ramos.iter().any(|(i, f)| off >= *i && off < *f);
            let curto = re!(r"(?i)(?:^|[,(\s])(?:if|else_if)\s*=\s*[^)]*@(?:media|container\.(?:width|height|portrait|is|between))").is_match(attrs);
            if dentro || curto {
                out.push(Achado {
                    codigo: "media",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha: linha_de(&src, off),
                    msg: format!(
                        "`{tag}` sem vínculo dentro de um ramo de `@media` ou `@container`: trocar de ramo destrói o que foi digitado — ligue a chave (`::value = @nome`)"
                    ),
                });
            }
        }
    }

    // Um módulo `.luau` que grava `ctx.media` também perde a chave para o template:
    // o prefixo é do motor. Os `.d.luau` ficam fora — ali o nome é declarado, não
    // escrito.
    for p in lus {
        let nome = p.display().to_string();
        if nome.ends_with(".d.luau") {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        for c in re!(r#"\bctx\.media\b|\bctx\[\s*["']media["']\s*\]"#).find_iter(&src) {
            out.push(Achado {
                codigo: "media",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_de(&src, c.start()),
                msg:
                    "`ctx.media` não é lido pelo template: `media` é prefixo reservado do viewport"
                        .into(),
            });
        }
    }
    out
}

/// As chamadas de campo de texto de um `.gv`: `(offset da tag, offset do primeiro
/// atributo, offset do `)`)`. A lista de nomes é a dos widgets cujo valor digitado
/// mora no widget enquanto não há vínculo.
fn campos_de_texto(src: &str) -> Vec<(usize, String, usize, usize)> {
    static RE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(&format!(r"(?mi)(?:^|[,({{\s])({CAMPOS_DE_TEXTO})\s*\(")).unwrap()
    });
    let mut out = Vec::new();
    for c in RE.captures_iter(src) {
        let nome = c[1].to_string();
        let ini = c.get(1).unwrap().start();
        // O `(` é o último byte do achado.
        let abre = c.get(0).unwrap().end() - 1;
        let Some(fim) = fecha_parentes(src, abre) else {
            continue;
        };
        out.push((ini, nome, abre + 1, fim));
    }
    out
}

/// O `)` que fecha o `(` em `abre`, em offsets de bytes.
///
/// Não reusa [`fecha_parentese`] nem [`fecha_parentese_em`]: os dois alternam a
/// aspa a cada `"`, então um `l"""…"""` no meio da lista (é como
/// `examples/texto_rico` escreve o corpo do `markdown`, e o `textarea` aceita o
/// mesmo) faz eles fecharem cedo — e o `::value` que vem depois deixaria de ser
/// visto. Os comentários são por via das dúvidas: um `//` entre atributos é aceito
/// pela gramática, mas não achei nenhum no repo. Os chamados do migrador dependem
/// do comportamento atual daqueles dois, então a variante estrita fica aqui em vez
/// de alterar os dois.
fn fecha_parentes(src: &str, abre: usize) -> Option<usize> {
    let b = src.as_bytes();
    let (mut i, mut prof) = (abre, 0u32);
    while i < b.len() {
        match b[i] {
            // Um `(` ou `)` dentro de comentário truncaria a lista de atributos.
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += src.get(i + 2..)?.find("*/")? + 4;
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            q @ (b'"' | b'\'') => {
                if q == b'"' && b.get(i + 1) == Some(&b'"') && b.get(i + 2) == Some(&b'"') {
                    i += src.get(i + 3..)?.find("\"\"\"")? + 6;
                    continue;
                }
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' => prof += 1,
            b')' => {
                prof -= 1;
                if prof == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Os corpos de todo `if @media …{ … }` de um `.gv`, com a cadeia `else`/
/// `else if` que o segue (quem cai no `else` também é decidido pelo viewport).
/// Devolve offsets `[início_do_corpo, fim)` no texto.
fn ramos_media_em(src: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for c in re!(r"(?m)(?:^|[\s{}])(?:else\s+)?if\s+[^{;]*@(?:media|container\.(?:width|height|portrait|is|between))[^{]*\{").find_iter(src) {
        let abre = c.end() - 1;
        let Some(fim) = fecha_chave_gv(src, abre) else {
            continue;
        };
        let mut ultimo = fim;
        // `} else { … }` e `} else if … { … }` encadeados, mesmo que a condição do
        // degrau seguinte não cite `@media`: o ramo é um só decision point.
        loop {
            let depois = &src[ultimo + 1..];
            let Some(pos_else) = depois.find("else") else {
                break;
            };
            let antes = &depois[..pos_else];
            if !antes
                .chars()
                .all(|ch| ch.is_whitespace() || ch == '/' || ch == '*')
            {
                break;
            }
            let ate_chave = match depois[pos_else..].find('{') {
                Some(k) => pos_else + k,
                None => break,
            };
            let Some(fim_seguinte) = fecha_chave_gv(src, ultimo + 1 + ate_chave) else {
                break;
            };
            ultimo = fim_seguinte;
        }
        out.push((abre + 1, ultimo));
    }
    out
}

/// A posição do `}` que fecha a chave aberta em `abre` num `.gv`. Diferente de
/// [`fecha_css`]: aqui o perigo é o `"""` de um `script`/`style` embutido (três
/// aspas viram uma string só, não uma vazia seguida de uma aberta).
fn fecha_chave_gv(src: &str, abre: usize) -> Option<usize> {
    let b = src.as_bytes();
    let (mut i, mut prof) = (abre, 0u32);
    while i < b.len() {
        match b[i] {
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += src.get(i + 2..)?.find("*/")? + 4;
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'"' => {
                // `"""` (e o `l"""`/`s"""` com prefixo, que cai aqui mesmo) é
                // string de bloco: vai até o próximo `"""`.
                if b.get(i + 1) == Some(&b'"') && b.get(i + 2) == Some(&b'"') {
                    i += src.get(i + 3..)?.find("\"\"\"")? + 6;
                    continue;
                }
                i += 1;
                while i < b.len() && b[i] != b'"' && b[i] != b'\n' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                continue;
            }
            b'{' => prof += 1,
            b'}' => {
                prof -= 1;
                if prof == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Offset em bytes → linha (1-based), para os achados por regex.
fn linha_de(src: &str, offset: usize) -> u32 {
    src[..offset.min(src.len())].matches('\n').count() as u32 + 1
}

/// `--sem-ctx`: o `ctx` global não é mais lugar de estado. Acusa (1) todo `ctx`
/// em código Luau das views — fora de comentário de linha e dos `.d.luau` — e (2)
/// toda leitura de `.gv` sem dono ([`crate::gv::leituras_sem_dono_em`]).
fn verificar_sem_ctx(raiz: &Path, gvs: &[PathBuf]) -> std::io::Result<Vec<Achado>> {
    let mut out = Vec::new();
    let uso = re!(r"\bctx\b");
    for p in arquivos(raiz, &["luau"]) {
        let nome = p.display().to_string();
        if nome.ends_with(".d.luau") {
            continue;
        }
        let src = std::fs::read_to_string(&p)?;
        for (linha, codigo) in linhas_de_luau(&src) {
            if uso.is_match(codigo) {
                out.push(Achado {
                    codigo: "ctx-global",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha,
                    msg: "usa o `ctx` global (o app declarou --sem-ctx): ponha o dado num `app_store` ou no `state` do ViewModel".into(),
                });
            }
        }
    }
    out.extend(leituras_globais(gvs)?);
    Ok(out)
}

/// As linhas de um trecho de Luau, numeradas, sem os comentários (`--` e `--[[ … ]]`).
fn linhas_de_luau(src: &str) -> Vec<(u32, &str)> {
    let mut out = Vec::new();
    let mut em_bloco = false;
    for (i, linha) in src.lines().enumerate() {
        let mut codigo = linha;
        if em_bloco {
            match codigo.find("]]") {
                Some(f) => {
                    em_bloco = false;
                    codigo = &codigo[f + 2..];
                }
                None => continue,
            }
        }
        if let Some(c) = codigo.find("--") {
            let resto = &codigo[c..];
            if resto.starts_with("--[[") || resto.starts_with("--[=[") {
                em_bloco = !resto.contains("]]");
            }
            codigo = &codigo[..c];
        }
        out.push((i as u32 + 1, codigo));
    }
    out
}

/// Cada chave que um `.gv` lê do `ctx` global, uma vez por arquivo.
fn leituras_globais(gvs: &[PathBuf]) -> std::io::Result<Vec<Achado>> {
    let mut out = Vec::new();
    for p in gvs {
        let src = std::fs::read_to_string(p)?;
        // Um `.gv` que não parseia já é acusado pelo resto do `check`.
        let Ok(lidas) = crate::gv::leituras_sem_dono_em(&src, p) else {
            continue;
        };
        let mut vistas = std::collections::HashSet::new();
        for (linha, k) in lidas {
            if vistas.insert(k.clone()) {
                out.push(Achado {
                    codigo: "ctx-global",
                    correcao: None,
                    arquivo: p.display().to_string(),
                    linha,
                    msg: format!(
                        "`{k}` não tem dono aqui (nem prop, nem `state`, nem campo de ViewModel/store, nem variável de `each`): é lida do `ctx` global"
                    ),
                });
            }
        }
    }
    Ok(out)
}

// ───────────────────────── bibliotecas de UI ─────────────────────────

/// As bibliotecas instaladas (as pastas com manifesto em [`crate::bibliotecas::raiz`]),
/// em ordem. Nenhuma quando `raiz` já é uma: biblioteca não depende de biblioteca.
pub(crate) fn libs_do_app(raiz: &Path) -> Vec<PathBuf> {
    if pasta_da_lib(raiz).is_some() {
        return Vec::new();
    }
    let mut libs: Vec<PathBuf> = std::fs::read_dir(crate::bibliotecas::raiz())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|d| d.join(crate::bibliotecas::MANIFESTO).is_file())
        .collect();
    libs.sort();
    libs
}

/// A pasta da biblioteca de UI em que `p` está (ou que `p` é): a que tem um
/// `glacier-lib.toml`. Vale na cópia dentro de um app e no repositório da biblioteca.
fn pasta_da_lib(p: &Path) -> Option<&Path> {
    let tem = |d: &Path, nome: &str| d.join(nome).is_file();
    // Um `Cargo.toml` antes do manifesto é o app de demonstração no repositório dela.
    p.ancestors()
        .find(|d| tem(d, crate::bibliotecas::MANIFESTO) || tem(d, "Cargo.toml"))
        .filter(|d| tem(d, crate::bibliotecas::MANIFESTO))
}

fn manifesto_em(lib: &Path) -> crate::bibliotecas::Manifesto {
    let toml = std::fs::read_to_string(lib.join(crate::bibliotecas::MANIFESTO));
    crate::bibliotecas::Manifesto::ler(&toml.unwrap_or_default())
}

/// O texto de um `.gv` ou `.luau` para as buscas abaixo: sem os comentários.
fn sem_comentarios_de(p: &Path) -> std::io::Result<String> {
    let src = std::fs::read_to_string(p)?;
    Ok(if crate::gv::eh_gv(&p.to_string_lossy()) {
        sem_comentarios(&src)
    } else {
        src
    })
}

/// Só o que impede de carregar um `.gv` ou um `.gss`.
fn verificar_sintaxe(gvs: &[PathBuf], gsss: &[PathBuf]) -> std::io::Result<Vec<Achado>> {
    let mut out = Vec::new();
    for p in gvs {
        if let Err(d) = crate::gv::formas_depreciadas_em(&std::fs::read_to_string(p)?, p) {
            out.push(Achado {
                codigo: "sintaxe",
                correcao: None,
                arquivo: p.display().to_string(),
                linha: d.line,
                msg: d.message,
            });
        }
    }
    for p in gsss {
        let nome = p.display().to_string();
        let src = std::fs::read_to_string(p)?;
        if let Err(e) = crate::stylesheet::StyleSheet::parse_in(&src, Some(&nome), 1) {
            out.push(Achado {
                codigo: "sintaxe",
                correcao: None,
                arquivo: nome,
                linha: 1,
                msg: e.to_string(),
            });
        }
    }
    Ok(out)
}

/// As regras de uma biblioteca, que valem sem `--sem-ctx` nem `--strict`: o manifesto
/// serve, nada alcança o app (folha global, tema, `ctx`), todo arquivo que ela pede existe
/// dentro dela, e as traduções são dela.
fn verificar_lib(lib: &Path, gvs: &[PathBuf], luaus: &[PathBuf]) -> std::io::Result<Vec<Achado>> {
    let m = manifesto_em(lib);
    let mut out = verificar_manifesto(lib, &m);
    for p in gvs {
        out.extend(alcances(p)?);
    }
    out.extend(verificar_ctx_de_lib(lib, gvs, luaus)?);
    for p in gvs.iter().chain(luaus) {
        out.extend(verificar_arquivos_pedidos(p, lib, &m)?);
    }
    out.extend(verificar_chaves_de_lib(lib, &m, gvs, luaus)?);
    Ok(out)
}

fn verificar_manifesto(lib: &Path, m: &crate::bibliotecas::Manifesto) -> Vec<Achado> {
    let mut msgs = Vec::new();
    if !crate::bibliotecas::nome_valido(&m.name) {
        msgs.push("falta `name = \"…\"`, só com a-z, 0-9, `-` e `_`".to_string());
    }
    // Na cópia de um app a pasta tem o nome da biblioteca; no repositório dela, qualquer um.
    let instalada = lib
        .parent()
        .is_some_and(|d| normaliza(d) == normaliza(Path::new(&crate::bibliotecas::raiz())));
    if instalada && lib.file_name().is_some_and(|n| n != m.name.as_str()) {
        msgs.push(format!("`name = \"{}\"` não é o nome da pasta", m.name));
    }
    msgs.extend(crate::bibliotecas::motor_recusado(m));
    for (chave, pasta) in [
        ("components", &m.components),
        ("luau", &m.luau),
        ("locales", &m.locales),
        ("styles", &m.styles),
    ] {
        if let Some(p) = pasta
            && !lib.join(p).is_dir()
        {
            msgs.push(format!("`{chave} = \"{p}\"`: a pasta não existe"));
        }
    }
    msgs.into_iter()
        .map(|msg| Achado {
            codigo: "biblioteca",
            correcao: None,
            arquivo: lib
                .join(crate::bibliotecas::MANIFESTO)
                .display()
                .to_string(),
            linha: 1,
            msg,
        })
        .collect()
}

/// O que, num `.gv` de biblioteca, mexeria no app inteiro. A mesma regra da carga
/// ([`crate::bibliotecas::alcanca_o_app`]), sobre a mesma árvore.
fn alcances(p: &Path) -> std::io::Result<Vec<Achado>> {
    fn anda(n: &crate::parser::UiNode, out: &mut Vec<String>) {
        out.extend(crate::bibliotecas::alcanca_o_app(&n.kind));
        n.children.iter().for_each(|c| anda(c, out));
    }
    // Um `.gv` que não parseia já é acusado pelo resto do `check`.
    let Ok(markup) = crate::gv::desugar_file(p) else {
        return Ok(Vec::new());
    };
    let Ok((arvore, _)) = crate::parse_markup(None, &markup) else {
        return Ok(Vec::new());
    };
    let mut motivos = Vec::new();
    anda(&arvore, &mut motivos);
    // A árvore não guarda a linha: é a da n-ésima vez que o trecho aparece no texto.
    let src = sem_comentarios_de(p)?;
    let mut vezes = std::collections::HashMap::new();
    Ok(motivos
        .into_iter()
        .map(|motivo| {
            let trecho = match motivo.split_once("rel = ") {
                Some((_, r)) => format!(
                    r#"\brel\s*=\s*"?{}\b"#,
                    r.split(')').next().unwrap_or_default()
                ),
                None => r"\bglobal\s*=\s*(?:true|1)\b".to_string(),
            };
            let n = vezes.entry(trecho.clone()).or_insert(0);
            let onde = Regex::new(&trecho)
                .ok()
                .and_then(|r| r.find_iter(&src).nth(*n).map(|m| m.start()));
            *n += 1;
            Achado {
                codigo: "biblioteca",
                correcao: None,
                arquivo: p.display().to_string(),
                linha: onde.map_or(1, |o| linha_de(&src, o)),
                msg: format!("{motivo}, e um arquivo de biblioteca não pode"),
            }
        })
        .collect())
}

/// Biblioteca não toca o `ctx` global. Num script, `ctx.x` só vale quando `x` é prop ou
/// `state` do `.gv` que o declara (é a instância, e não o global).
fn verificar_ctx_de_lib(
    lib: &Path,
    gvs: &[PathBuf],
    luaus: &[PathBuf],
) -> std::io::Result<Vec<Achado>> {
    use std::collections::{HashMap, HashSet};
    let mut out = leituras_globais(gvs)?;
    // `.luau` → os nomes da instância de quem o usa com `script(src = …)`.
    let mut donos: HashMap<PathBuf, HashSet<String>> = HashMap::new();
    let mut trechos: Vec<(&PathBuf, u32, String, HashSet<String>)> = Vec::new();
    for p in gvs {
        let src = sem_comentarios_de(p)?;
        let nomes: HashSet<String> = crate::gv::nomes_declarados_em(&src, p)
            .map(|ns| ns.into_iter().map(|d| d.nome).collect())
            .unwrap_or_default();
        for c in re!(r#"\bscript\s*\([^)]*\bsrc\s*=\s*"([^"]+)""#).captures_iter(&src) {
            if let Some(alvo) = resolve_href(p, &c[1], lib) {
                donos.entry(alvo).or_default().extend(nomes.iter().cloned());
            }
        }
        for c in re!(r#"(?s)\bscript\s*(?:\([^)]*\))?\s*"""(.*?)""""#).captures_iter(&src) {
            let corpo = c.get(1).unwrap();
            let antes = linha_de(&src, corpo.start()) - 1;
            trechos.push((p, antes, corpo.as_str().to_string(), nomes.clone()));
        }
        let cs: Vec<char> = src.chars().collect();
        let mut lido = 0;
        for m in re!(r"\bviewmodel\s*\{").find_iter(&src) {
            let ini = src[..m.end()].chars().count();
            // O `return viewmodel { … }` de dentro do bloco já foi lido com ele.
            if ini < lido {
                continue;
            }
            if let Some(fim) = crate::gv::fim_do_bloco_luau(&cs, ini) {
                lido = fim;
                // O estado de um ViewModel é o `vm`: nele nenhum `ctx.x` é da instância.
                let corpo = cs[ini..fim].iter().collect();
                trechos.push((p, linha_de(&src, m.end()) - 1, corpo, HashSet::new()));
            }
        }
    }
    for p in luaus {
        if p.to_string_lossy().ends_with(".d.luau") {
            continue;
        }
        let nomes = p.canonicalize().ok().and_then(|c| donos.remove(&c));
        let src = std::fs::read_to_string(p)?;
        trechos.push((p, 0, src, nomes.unwrap_or_default()));
    }
    for (p, antes, corpo, nomes) in trechos {
        for (linha, codigo) in linhas_de_luau(&corpo) {
            let solto = re!(r"\bctx\b(?:\.([A-Za-z_]\w*))?")
                .captures_iter(codigo)
                .find(|c| c.get(1).is_none_or(|k| !nomes.contains(k.as_str())));
            if let Some(c) = solto {
                out.push(Achado {
                    codigo: "biblioteca",
                    correcao: None,
                    arquivo: p.display().to_string(),
                    linha: antes + linha,
                    msg: format!(
                        "`{}` é o `ctx` global do app, e uma biblioteca não o lê nem escreve: use `props`, `state` ou um ViewModel",
                        &c[0]
                    ),
                });
            }
        }
    }
    Ok(out)
}

/// Os `@nome/…` de um arquivo: `(linha, nome da biblioteca, resto, é require)`.
fn arrobas(src: &str) -> Vec<(u32, String, String, bool)> {
    let re = re!(
        r#"(?:\b(?:href|src|from)\s*=\s*|\b(require)\s*\(?\s*)["']@([a-z0-9_-]+)/([^"']+)["']"#
    );
    re.captures_iter(src)
        .map(|c| {
            let linha = linha_de(src, c.get(0).unwrap().start());
            (
                linha,
                c[2].to_string(),
                c[3].to_string(),
                c.get(1).is_some(),
            )
        })
        .collect()
}

/// O arquivo de `@nome/resto` numa biblioteca em disco, como a carga o procura.
fn existe_na_lib(lib: &Path, m: &crate::bibliotecas::Manifesto, resto: &str, modulo: bool) -> bool {
    let pasta = if modulo { &m.luau } else { &m.components };
    pasta
        .iter()
        .map(|p| lib.join(p))
        .chain([lib.to_path_buf()])
        .any(|base| {
            if modulo {
                base.join(format!("{resto}.luau")).is_file()
                    || base.join(resto).join("init.luau").is_file()
            } else {
                base.join(resto).is_file()
            }
        })
}

/// Num app: cada `@nome/…` aponta para uma biblioteca instalada e um arquivo dela.
fn verificar_referencias_a_libs(gvs: &[PathBuf], luaus: &[PathBuf]) -> Vec<Achado> {
    let raiz = PathBuf::from(crate::bibliotecas::raiz());
    let mut out = Vec::new();
    for p in gvs.iter().chain(luaus) {
        let Ok(src) = sem_comentarios_de(p) else {
            continue;
        };
        for (linha, nome, resto, modulo) in arrobas(&src) {
            let lib = raiz.join(&nome);
            let msg = if !lib.join(crate::bibliotecas::MANIFESTO).is_file() {
                format!(
                    "a biblioteca `{nome}` não está em {}; rode `glacier deps sync`",
                    lib.display()
                )
            } else if !existe_na_lib(&lib, &manifesto_em(&lib), &resto, modulo) {
                format!("`@{nome}/{resto}`: a biblioteca não tem esse arquivo")
            } else {
                continue;
            };
            out.push(Achado {
                codigo: "biblioteca",
                correcao: None,
                arquivo: p.display().to_string(),
                linha,
                msg,
            });
        }
    }
    out
}

/// Numa biblioteca: o que um arquivo importa existe, e está dentro dela.
fn verificar_arquivos_pedidos(
    p: &Path,
    lib: &Path,
    m: &crate::bibliotecas::Manifesto,
) -> std::io::Result<Vec<Achado>> {
    let src = sem_comentarios_de(p)?;
    let mut msgs = Vec::new();
    for (linha, nome, resto, modulo) in arrobas(&src) {
        if nome != m.name {
            msgs.push((
                linha,
                format!("`@{nome}/{resto}`: uma biblioteca não pode depender de outra"),
            ));
        } else if !existe_na_lib(lib, m, &resto, modulo) {
            msgs.push((linha, format!("`@{nome}/{resto}`: o arquivo não existe")));
        }
    }
    if crate::gv::eh_gv(&p.to_string_lossy()) {
        let dentro = lib.canonicalize()?;
        for l in links_de_import(&src) {
            if l.href.starts_with('@') {
                continue;
            }
            let msg = match p.with_file_name(&l.href).canonicalize() {
                Err(_) => format!("`{}` não existe ao lado deste arquivo", l.href),
                Ok(alvo) if !alvo.starts_with(&dentro) => {
                    format!("`{}` sai da pasta da biblioteca", l.href)
                }
                Ok(_) => continue,
            };
            msgs.push((linha_do(&src, &l.href), msg));
        }
    }
    Ok(msgs
        .into_iter()
        .map(|(linha, msg)| Achado {
            codigo: "biblioteca",
            correcao: None,
            arquivo: p.display().to_string(),
            linha,
            msg,
        })
        .collect())
}

/// A chave literal de um `t("…")` precisa do nome da biblioteca na frente (sem ele, a
/// busca é no catálogo do app) e tem de existir no catálogo dela.
fn verificar_chaves_de_lib(
    lib: &Path,
    m: &crate::bibliotecas::Manifesto,
    gvs: &[PathBuf],
    luaus: &[PathBuf],
) -> std::io::Result<Vec<Achado>> {
    let chamada = re!(r#"(?:^|[^\w.:]|\bi18n\.)t\(\s*\\?["']([^"'\\{}]+)\\?["']"#);
    let nome = &m.name;
    let mut chaves = std::collections::HashSet::new();
    for json in m
        .locales
        .iter()
        .flat_map(|l| arquivos(&lib.join(l), &["json"]))
    {
        chaves.extend(crate::i18n::chaves_do_json(&std::fs::read_to_string(json)?));
    }
    let mut out = Vec::new();
    for p in gvs.iter().chain(luaus) {
        for (i, linha) in sem_comentarios_de(p)?.lines().enumerate() {
            // Comentário de Luau, no `.luau` e no `script` de um `.gv`.
            if linha.trim_start().starts_with("--") {
                continue;
            }
            for c in chamada.captures_iter(linha) {
                let chave = &c[1];
                let msg = match chave.strip_prefix(&format!("{nome}.")) {
                    None => format!(
                        "`t(\"{chave}\")` numa biblioteca procura no catálogo do app: escreva `t(\"{nome}.{chave}\")`"
                    ),
                    Some(resto) if !chaves.contains(resto) => format!(
                        "a chave `{resto}` não está em nenhum catálogo de `locales` da biblioteca `{nome}`"
                    ),
                    Some(_) => continue,
                };
                out.push(Achado {
                    codigo: "biblioteca",
                    correcao: None,
                    arquivo: p.display().to_string(),
                    linha: i as u32 + 1,
                    msg,
                });
            }
        }
    }
    Ok(out)
}

// ─────────────────────────── o panorama da árvore ───────────────────────────

/// O que o `check` sabe sobre a árvore de views: os handlers de cada script, o
/// tipo de cada chave do contexto e os componentes registrados.Montado uma vez
/// por `check`, lido por todas as verificações.
pub(crate) struct Panorama {
    /// As funções globais declaradas por qualquer `.luau` da árvore.
    pub funcoes: Vec<crate::handlers::Funcao>,
    /// `chave → tipo` do que os scripts gravam no `ctx` e do que `props`/`state`
    /// declaram.
    pub chaves: crate::handlers::Chaves,
    /// Os handlers referenciados por algum `.gv`.
    pub chamados: std::collections::HashSet<String>,
    /// As chaves em que um script grava o **texto** `"false"` ou `"0"`: texto não
    /// vazio é verdadeiro, e um teste nu nelas liga em vez de desligar.
    pub textos_falsos: std::collections::HashSet<String>,
    /// As chaves escritas no contexto global por script ou widget nenhum `.gv` de
    /// componente — o que um `state`/`prop` de mesmo nome esconderia.
    pub globais: std::collections::HashSet<String>,
    /// Os nomes de componente registrados na árvore (por `component(name = …)` ou
    /// por arquivo `.component.gv`).
    pub componentes: std::collections::HashSet<String>,
    /// Os nomes que podem ser dono de uma ação (`Dono::acao()`): componentes, telas
    /// (`screen(name = x)`, o nome do arquivo) e `app`.
    pub donos: std::collections::HashSet<String>,
    /// As props `type = action` de algum componente da árvore: o valor delas é
    /// ação, e é conferido como uma (Frente 6).
    pub props_de_acao: std::collections::HashSet<String>,
    /// `(arquivo, handler, linha)` dos scripts de um diretório de handler — onde
    /// "definido e nunca chamado por `.gv` nenhum" é um aviso honesto.
    pub nunca_chamados: Vec<(String, String, u32)>,
}

/// Lê a árvore inteira uma vez: scripts, `.gv`, imports.
fn panorama(raiz: &Path) -> std::io::Result<Panorama> {
    use std::collections::HashSet;
    let mut p = Panorama {
        funcoes: Vec::new(),
        chaves: crate::handlers::Chaves::default(),
        chamados: HashSet::new(),
        textos_falsos: HashSet::new(),
        globais: HashSet::new(),
        componentes: HashSet::new(),
        props_de_acao: HashSet::new(),
        donos: HashSet::new(),
        nunca_chamados: Vec::new(),
    };
    for f in arquivos(raiz, &["luau", "lua"]) {
        // `glacier.d.luau`, `ctx.d.luau`: definições de tipo para o editor
        // (`declare function …`), não script — nenhum handler mora ali.
        if f.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".d.luau"))
        {
            continue;
        }
        let src = std::fs::read_to_string(&f)?;
        let funcoes = crate::handlers::assinaturas(&src);
        // Um script de módulo (`utils.luau`) é chamado de dentro de outro Luau; o
        // aviso só vale onde a convenção do app põe handler de template.
        let de_handler = f
            .display()
            .to_string()
            .replace('\\', "/")
            .contains("handler");
        // Só o handler de verdade: função global declarada pelo nome. A função de
        // módulo (`function M.load`, que `assinaturas` também guarda como `load`) e
        // os ganchos de ciclo de vida (`init`, `on_error`…) não são chamados por
        // `.gv` por natureza — avisar deles é ruído.
        const CICLO_DE_VIDA: &[&str] = &[
            "init",
            "on_enter",
            "on_leave",
            "on_back",
            "on_destroy",
            "on_app_event",
            "on_error",
            "on_broadcast",
            "on_close",
            "on_open",
            "on_resize",
            "on_message",
        ];
        let de_modulo: std::collections::HashSet<(String, u32)> = funcoes
            .iter()
            .filter_map(|f| {
                let i = f.nome.rfind(['.', ':'])?;
                Some((f.nome[i + 1..].to_string(), f.linha))
            })
            .collect();
        let de_tabela = campos_funcao_em_tabela(&src);
        for fu in &funcoes {
            let so_luau = fu.nome.contains(['.', ':'])
                || de_modulo.contains(&(fu.nome.clone(), fu.linha))
                || de_tabela.contains(&(fu.nome.clone(), fu.linha))
                || CICLO_DE_VIDA.contains(&fu.nome.as_str());
            if de_handler && !so_luau {
                p.nunca_chamados
                    .push((f.display().to_string(), fu.nome.clone(), fu.linha));
            }
        }
        p.funcoes.extend(funcoes);
        p.chaves.do_script_em(&src, &f.display().to_string());
        p.textos_falsos.extend(textos_falsos(&src));
    }
    // As chaves que um SCRIPT grava com tipo são globais. Lidas aqui, antes dos
    // `.gv`: o `do_gv` abaixo põe no mesmo mapa as props e o `state` de cada
    // componente, que são da instância — contá-los como globais fazia toda prop
    // tipada "esconder uma chave global" que ninguém escreve.
    let do_script: Vec<String> = p.chaves.tipos.keys().cloned().collect();
    for f in arquivos(raiz, &["gv"]) {
        let src = std::fs::read_to_string(&f)?;
        p.chaves.do_gv(&src);
        // O `script """ … """` de dentro de um componente também declara handler
        // (o do próprio componente). Só as funções: o `ctx.x` que ele grava é o
        // `state` da instância, não uma chave global.
        for c in re!(r#"(?s)\bscript\s*(?:\([^)]*\))?\s*"""(.*?)""""#).captures_iter(&src) {
            p.funcoes.extend(crate::handlers::assinaturas(&c[1]));
        }
        p.props_de_acao
            .extend(crate::handlers::Chaves::props_de_acao(&src));
        for c in re!(r"(?m)\bscreen\s*\([^)]*\bname\s*=\s*\x22?(\w+)").captures_iter(&src) {
            p.donos.insert(c[1].to_string());
        }
        if let Some(stem) = f.file_stem().and_then(|n| n.to_str()) {
            p.donos
                .insert(stem.strip_suffix(".component").unwrap_or(stem).to_string());
        }
        for a in crate::handlers::acoes(&src) {
            p.chamados.insert(a.handler.clone());
        }
        // `component(name = X)` e o nome do arquivo `.component.gv`.
        for c in re!(r"(?m)^\s*component\s*\([^)]*name\s*=\s*([\w]+)").captures_iter(&src) {
            p.componentes.insert(c[1].to_string());
        }
        if let Some(n) = f.file_name().and_then(|n| n.to_str())
            && let Some(stem) = n.strip_suffix(".component.gv")
        {
            p.componentes.insert(nome_de_arquivo(stem));
        }
        // O nome dado por um import (`as = StatCard`) também é componente: um
        // arquivo `stat_card.gv` que começa por `component {` não diz o nome.
        for l in links_de_import(&src) {
            if let Some(n) = l.nome {
                p.componentes.insert(n);
            }
        }
        // Chaves que recebem TEXTO de um widget, e o que viaja no global. Um nome
        // que o próprio arquivo declara como prop/estado é dele, não do global: o
        // `@has_warm` lido dentro do componente que tem a prop `has_warm`.
        let locais: std::collections::HashSet<String> = crate::gv::nomes_declarados_em(&src, &f)
            .map(|ns| ns.into_iter().map(|d| d.nome).collect())
            .unwrap_or_default();
        // Num `component(scope = parent)` os nomes são os do ViewModel de quem o
        // usa: nem o vínculo nem a condição fazem deles chaves globais.
        let do_pai = e_scope_parent(&src);
        let src_global = if do_pai { "" } else { src.as_str() };
        let raiz_de = |k: &str| k.split('.').next().unwrap_or(k).to_string();
        for c in re!(r"(?mi)(?:^|[(,\s])(?:textinput|input|textarea|texteditor|maskedinput|checkbox|toggle|toggler|comboedit|select|calendar|colorwheel|rating|spinbox|slider)\s*\([^)]*?::?[a-z_]+\s*=\s*@?([\w.]+)")
            .captures_iter(src_global)
        {
            if locais.contains(&raiz_de(&c[1])) {
                continue;
            }
            p.globais.insert(c[1].to_string());
        }
        for c in re!(r#"(?mi)\b(?:disabled|hidden|busy|if|else_if)\s*=\s*[@{(]*\s*!?\s*@([\w.]+)"#)
            .captures_iter(src_global)
        {
            if locais.contains(&raiz_de(&c[1])) {
                continue;
            }
            p.globais.insert(c[1].to_string());
        }
    }
    for f in arquivos(raiz, &["md"]) {
        let src = std::fs::read_to_string(&f)?;
        p.chaves.do_gv(&src);
    }
    p.globais.extend(do_script);
    p.componentes.remove("");
    p.donos.extend(p.componentes.iter().cloned());
    p.donos.insert("app".to_string());
    // Um builtin com comportamento é dono legítimo (`app:drawer::toggle:menu`).
    for c in crate::builtins::builtin_aliases() {
        p.donos.insert(c.name().to_string());
    }
    // As das bibliotecas também: `Cartao(abrir = abrir_detalhe())` passa um handler do app.
    for f in libs_do_app(raiz).iter().flat_map(|l| arquivos(l, &["gv"])) {
        p.props_de_acao
            .extend(crate::handlers::Chaves::props_de_acao(
                &std::fs::read_to_string(&f)?,
            ));
    }
    // Agora que as props de ação da árvore são conhecidas: o handler passado a um
    // componente (`Cartao(abrir = abrir_detalhe())`) é chamado, sim.
    if !p.props_de_acao.is_empty() {
        for f in arquivos(raiz, &["gv"]) {
            let src = std::fs::read_to_string(&f)?;
            for a in crate::handlers::acoes_com(&src, &p.props_de_acao) {
                p.chamados.insert(a.handler);
            }
        }
    }
    Ok(p)
}

/// `service_card` → `ServiceCard` (o nome com que um arquivo `.component.gv` é
/// usado no markup, quando ninguém dá `as =`).
pub(crate) fn nome_de_arquivo(stem: &str) -> String {
    let mut out = String::new();
    let mut maiuscula = true;
    for c in stem.chars() {
        if c == '_' || c == '-' {
            maiuscula = true;
            continue;
        }
        out.push(if maiuscula { c.to_ascii_uppercase() } else { c });
        maiuscula = false;
    }
    out
}

// ─────────────────────── Frente 6: handler ↔ template ───────────────────────

/// Confere cada ação de cada `.gv` contra os scripts da árvore: existe, aridade,
/// tipo de argumento. É o que substitui o `tools/busy_actions.py --check` de um
/// app na parte "o handler do template existe no script".
fn verificar_handlers(gvs: &[PathBuf], pan: &Panorama, estrito: bool) -> Vec<Achado> {
    use crate::handlers as h;
    let mut out = Vec::new();
    let builtins: std::collections::HashSet<String> = crate::builtins::builtin_aliases()
        .iter()
        .map(|c| c.name().to_string())
        .collect();
    // Os comandos de todo ViewModel da árvore: um `component(scope = parent)`
    // chama os de quem o usa, que o arquivo dele não diz quem é.
    let todos: Vec<_> = gvs
        .iter()
        .filter_map(|p| viewmodel_do_arquivo(&std::fs::read_to_string(p).ok()?, p))
        .collect();
    for p in gvs {
        let nome = p.display().to_string();
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let do_pai = e_scope_parent(&src);
        let vm = viewmodel_do_arquivo(&src, p);
        if let Some(vm) = &vm {
            out.extend(escritas_no_global(vm, estrito));
        }
        for a in h::acoes_com(&src, &pan.props_de_acao) {
            let prefixo = a.handler.split('.').next().unwrap_or("");
            if h::EMBUTIDAS.contains(&prefixo) {
                if !a.nua
                    && let Some(msg) = h::conferir_embutida(&a)
                {
                    out.push(Achado {
                        codigo: "handler",
                        correcao: None,
                        arquivo: nome.clone(),
                        linha: a.linha,
                        msg,
                    });
                }
                continue;
            }
            let linha = a.linha;
            if let Some((consulta, metodo)) = a.handler.split_once('.') {
                let existe = vm.iter().chain(todos.iter().filter(|_| do_pai));
                let existe = existe.into_iter().any(|vm| vm.e_consulta(consulta));
                let msg = if !existe {
                    format!(
                        "`{}()`: `{consulta}` não é uma consulta de `queries` deste componente nem uma ação do motor",
                        a.handler
                    )
                } else if metodo != "reload" || !a.args.is_empty() {
                    format!(
                        "`{}(…)`: de uma consulta só se chama `{consulta}.reload()`",
                        a.handler
                    )
                } else {
                    continue;
                };
                out.push(Achado {
                    codigo: "handler",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha,
                    msg,
                });
                continue;
            }
            // Um comando do ViewModel deste arquivo é conferido contra o módulo dele.
            if a.dono.is_none()
                && let Some(vm) = &vm
                && vm.e_comando(&a.handler)
            {
                let assinatura = assinatura_do_comando(&vm.fonte, &a.handler);
                if let Some(problema) = h::conferir(&a, &assinatura, &pan.chaves)
                    && let Some(msg) = mensagem_do_problema(&a, problema, &assinatura)
                {
                    out.push(Achado {
                        codigo: "handler",
                        correcao: None,
                        arquivo: nome.clone(),
                        linha,
                        msg,
                    });
                }
                continue;
            }
            if do_pai && a.dono.is_none() && todos.iter().any(|vm| vm.e_comando(&a.handler)) {
                continue;
            }
            // Dono que é builtin (`drawer::toggle:menu`): a ação é dele, tratada em
            // Rust — não há handler de script para conferir.
            if a.dono.as_deref().is_some_and(|d| builtins.contains(d)) {
                continue;
            }
            if let Some(d) = &a.dono
                && !pan.donos.contains(d)
            {
                out.push(Achado {
                    codigo: "handler",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha,
                    msg: format!(
                        "`{d}::{}` — `{d}` não é componente, tela nem `app`: a ação cairia na tela atual em silêncio",
                        a.handler
                    ),
                });
            }
            if a.nua {
                out.push(Achado {
                    codigo: "handler",
                    correcao: None,
                    arquivo: nome.clone(),
                    linha,
                    msg: format!(
                        "ação `{}` no `{}` está na forma nua — ação é sempre chamada: `{}()`",
                        a.handler, a.attr, a.handler
                    ),
                });
            }
            match h::conferir(&a, &pan.funcoes, &pan.chaves) {
                // Sem script Luau nenhum na árvore, os handlers são de um `impl
                // Component` em Rust (o preset `rust`, o `minimo`): o `check` não os
                // lê, e acusá-los seria só ruído.
                Some(h::Problema::Ausente) if pan.funcoes.is_empty() => {}
                Some(problema) => {
                    if let Some(msg) = mensagem_do_problema(&a, problema, &pan.funcoes) {
                        out.push(Achado {
                            codigo: "handler",
                            correcao: None,
                            arquivo: nome.clone(),
                            linha,
                            msg,
                        });
                    }
                }
                None => {}
            }
        }
    }
    // Handler definido e nunca chamado por `.gv` nenhum — aviso, e só nos
    // diretórios de handler do app (um módulo é chamado de dentro do Luau).
    for (arquivo, nome, linha) in &pan.nunca_chamados {
        if !pan.chamados.contains(nome) {
            out.push(Achado {
                codigo: "handler",
                correcao: None,
                arquivo: arquivo.clone(),
                linha: *linha,
                msg: format!(
                    "o handler `{nome}` não é chamado por nenhum `.gv` (se só o Luau o chama, não tem conserto aqui)"
                ),
            });
        }
    }
    out
}

/// A frase de um [`crate::handlers::Problema`] de uma ação.
fn mensagem_do_problema(
    a: &crate::handlers::Acao,
    problema: crate::handlers::Problema,
    funcoes: &[crate::handlers::Funcao],
) -> Option<String> {
    use crate::handlers as h;
    Some(match problema {
        h::Problema::Ausente => {
            let dica = h::sugerir(&a.handler, funcoes)
                .map_or_else(String::new, |s| format!("; o mais próximo é `{s}`"));
            format!(
                "o handler `{}` de `{}` não existe em nenhum script da árvore{dica}",
                a.handler, a.attr
            )
        }
        h::Problema::Aride { dada, esperada } => format!(
            "`{}` recebe {dada} argumento(s); a assinatura espera {esperada}",
            a.handler
        ),
        h::Problema::Tipo {
            pos,
            esperado,
            dado,
        } => format!(
            "o argumento {pos} de `{}` é {dado}; a assinatura anota `{esperado}`",
            a.handler
        ),
    })
}

/// O ViewModel escrito dentro do `.gv` (`viewmodel { … }`), se ele tem um.
pub(crate) fn viewmodel_inline_de(
    src: &str,
    caminho: &Path,
) -> Option<std::sync::Arc<crate::viewmodel::Declaracao>> {
    re!(r#"\bviewmodel\s*\{"#).find(src)?;
    viewmodel_do_arquivo(src, caminho)
}

/// O ViewModel que o `.gv` de `caminho` declara, se declara e o módulo é válido (o
/// inválido já é acusado pela leitura do próprio `.gv`).
fn viewmodel_do_arquivo(
    src: &str,
    caminho: &Path,
) -> Option<std::sync::Arc<crate::viewmodel::Declaracao>> {
    // `viewmodel { … }`: a lógica escrita no próprio `.gv`.
    if let Some(m) = re!(r#"\bviewmodel\s*\{"#).find(src) {
        use crate::viewmodel::Leitura;
        let chars: Vec<char> = src.chars().collect();
        let ini = src[..m.end()].chars().count();
        let fim = crate::gv::fim_do_bloco_luau(&chars, ini)?;
        let corpo: String = chars[ini..fim].iter().collect();
        let linha = src[..m.end()].matches('\n').count() as u32 + 1;
        let leitura = crate::viewmodel::ComAssets {
            assets: crate::asset_source::arc_disk(),
            caminho: caminho.to_path_buf(),
        };
        return leitura
            .ler_inline(&corpo, linha)
            .ok()
            .flatten()
            .map(|(_, d)| d);
    }
    let declarado = re!(r#"\bviewmodel\s*\(\s*(?:src|href)\s*=\s*"([^"]+)""#).captures(src)?;
    let arquivo = crate::viewmodel::resolver(caminho, &declarado[1]);
    crate::viewmodel::ler_por_arquivo(&crate::asset_source::arc_disk(), &arquivo).ok()
}

/// A assinatura de um comando como o markup o chama: os parâmetros depois do `vm`.
fn assinatura_do_comando(fonte: &str, comando: &str) -> Vec<crate::handlers::Funcao> {
    let Some(parametros) = lista_de_parametros(fonte, comando) else {
        return Vec::new();
    };
    let resto = parametros.split_once(',').map_or("", |(_, r)| r);
    crate::handlers::assinaturas(&format!("function {comando}({resto}) end"))
}

/// A anotação de cada parâmetro de um comando, contando o `vm`; vazia = sem anotação.
pub(crate) fn parametros_do_comando(fonte: &str, comando: &str) -> Vec<String> {
    lista_de_parametros(fonte, comando)
        .map(|p| crate::handlers::anotacoes_da_lista(&p))
        .unwrap_or_default()
}

fn lista_de_parametros(fonte: &str, comando: &str) -> Option<String> {
    let curta = regex::Regex::new(&format!(r"\b{comando}\s*=\s*function\s*\(([^)]*)\)"));
    let longa = regex::Regex::new(&format!(
        r"(?s)\b{comando}\s*=\s*\{{.*?\brun\s*=\s*function\s*\(([^)]*)\)"
    ));
    [curta, longa]
        .into_iter()
        .filter_map(|re| re.ok())
        .find_map(|re| re.captures(fonte).map(|c| c[1].to_string()))
}

/// `--strict`: um ViewModel que escreve no `ctx` fura o isolamento da instância.
fn escritas_no_global(vm: &crate::viewmodel::Declaracao, estrito: bool) -> Vec<Achado> {
    if !estrito {
        return Vec::new();
    }
    let escrita = re!(r#"^[^-]*?\bctx(?:\.[A-Za-z_]\w*|\[[^\]]*\])\s*=[^=]"#);
    vm.fonte
        .lines()
        .enumerate()
        .filter(|(_, linha)| escrita.is_match(linha))
        .map(|(i, _)| Achado {
            codigo: "ctx-global",
            correcao: None,
            arquivo: vm.arquivo.clone(),
            linha: i as u32 + 1,
            msg: "o ViewModel escreve no `ctx` global; prefira um campo do `state`".into(),
        })
        .collect()
}

// ────────────────────── a verdade vem do tipo ──────────────────────

/// As chaves em que um trecho de Luau grava o texto `"false"` ou `"0"`:
/// `ctx.x = "false"`, `ctx["x"] = "0"`.
fn textos_falsos(src: &str) -> Vec<String> {
    // A lista de alvos inteira, para a atribuição múltipla (`ctx.a, ctx.b = x, y`)
    // casar cada chave com o valor da sua posição.
    let re = re!(
        r#"(?m)((?:\bctx(?:\.[A-Za-z_]\w*|\[\s*["'][\w.]+["']\s*\])\s*,\s*)*\bctx(?:\.[A-Za-z_]\w*|\[\s*["'][\w.]+["']\s*\]))\s*=([^=\n][^\n]*)"#
    );
    let alvo = re!(r#"ctx(?:\.([A-Za-z_]\w*)|\[\s*["']([\w.]+)["']\s*\])"#);
    let mut out = Vec::new();
    for c in re.captures_iter(src) {
        // `--` antes na mesma linha: é comentário.
        let ini = c.get(0).map_or(0, |m| m.start());
        if src[src[..ini].rfind('\n').map_or(0, |i| i + 1)..ini].contains("--") {
            continue;
        }
        for (k, valor) in alvo.captures_iter(&c[1]).zip(c[2].split(',')) {
            let valor = valor.split("--").next().unwrap_or_default().trim();
            let valor = valor.trim_end_matches([';', ' ']);
            if matches!(valor, r#""false""# | r#""0""# | "'false'" | "'0'")
                && let Some(m) = k.get(1).or_else(|| k.get(2))
            {
                out.push(m.as_str().to_string());
            }
        }
    }
    out
}

/// Os testes de verdade numa chave em que um script grava o texto `"false"` ou
/// `"0"`: os dois são texto não vazio, portanto **verdadeiros**.
fn verificar_verdade(gvs: &[PathBuf], pan: &Panorama) -> Vec<Achado> {
    let mut out = Vec::new();
    // Só o teste NU (`if = @x`, `if = !@x`, `if @x {`): `if = @x != "false"` já
    // compara, e não depende da regra de verdade.
    let re = re!(
        r"(?mi)\b(if|else_if|hidden|disabled|busy|checked|open|class[:.]\w[\w-]*)(?:\s*=)?\s*!?\s*@([\w.]+)\s*(?:[,){\n]|$)"
    );
    for p in gvs {
        let nome = p.display().to_string();
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let mut vistas = std::collections::HashSet::new();
        for c in re.captures_iter(&src) {
            let chave = c[2].to_string();
            if !pan.textos_falsos.contains(&chave) || !vistas.insert(chave.clone()) {
                continue;
            }
            out.push(Achado {
                codigo: "texto-verdadeiro",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_do(&src, &c[0]),
                msg: format!(
                    "`{} @{chave}`: um script grava o TEXTO \"false\"/\"0\" em `{chave}`, e texto não vazio é verdadeiro — grave o bool ou o número (`ctx.{chave} = false`)",
                    &c[1]
                ),
            });
        }
    }
    out
}

/// A linha (1-based) de um trecho dentro do arquivo.
fn linha_do(src: &str, trecho: &str) -> u32 {
    match src.find(trecho) {
        Some(i) => src[..i].matches('\n').count() as u32 + 1,
        None => 1,
    }
}

/// Tira o `truthy = …` (ou `verdade = …`) do `app(...)`.
fn tira_truthy(src: &str) -> (String, usize) {
    let linha = re!(r#"(?m)^[ \t]*(?:truthy|verdade)\s*=\s*"?\w+"?\s*,?[ \t]*\r?\n"#);
    let meio = re!(
        r#"(\bapp\s*\([^)]*?)(?:\b(?:truthy|verdade)\s*=\s*"?\w+"?\s*,\s*|,\s*\b(?:truthy|verdade)\s*=\s*"?\w+"?)"#
    );
    // Só dentro do cabeçalho do `app(...)`: um componente pode ter uma prop `verdade`.
    let Some(ini) = re!(r"(?m)^\s*app\s*\(").find(src).map(|m| m.start()) else {
        return (src.to_string(), 0);
    };
    let Some(fim) = src[ini..].find(')').map(|i| ini + i + 1) else {
        return (src.to_string(), 0);
    };
    let cabeca = &src[ini..fim];
    let n = usize::from(linha.is_match(cabeca) || meio.is_match(cabeca));
    if n == 0 {
        return (src.to_string(), 0);
    }
    let nova = linha.replace(cabeca, "");
    let nova = meio.replace(&nova, "$1");
    (format!("{}{nova}{}", &src[..ini], &src[fim..]), n)
}

// ───────────────── Frente 11: import e escopo local ─────────────────

/// Um `link(rel = import, href = …, as = …)` lido do texto de um `.gv`.
pub(crate) struct LinkDeImport {
    pub nome: Option<String>,
    pub href: String,
    pub global: bool,
    /// `lazy_import(…)`: carregado só por `import_component` no Luau.
    pub lazy: bool,
}

pub(crate) fn links_de_import(src: &str) -> Vec<LinkDeImport> {
    let re = re!(r#"(?s)\b(link|lazy_import)\s*\(([^)]*)\)"#);
    let rel = re!(r#"rel\s*=\s*"?(import|component)\b"#);
    let as_ = re!(r#"\bas\s*=\s*"?([A-Za-z_]\w*)"#);
    let href = re!(r#"\b(?:href|src|from)\s*=\s*(?:"([^"]+)"|([^\s,)"]+))"#);
    let global = re!(r#"\bglobal\s*=\s*(?:true|1)\b"#);
    let mut out = Vec::new();
    for c in re.captures_iter(src) {
        let dentro = &c[2];
        let lazy = &c[1] == "lazy_import";
        if !lazy && !rel.is_match(dentro) {
            continue;
        }
        let Some(h) = href.captures(dentro).and_then(|h| h.get(1).or(h.get(2))) else {
            continue;
        };
        out.push(LinkDeImport {
            nome: as_.captures(dentro).map(|n| n[1].to_string()),
            href: h.as_str().to_string(),
            global: global.is_match(dentro),
            lazy,
        });
    }
    out
}

/// O arquivo de um `href` como o motor o resolve: relativo ao importador, ou como
/// está (relativo ao diretório de trabalho), ou relativo à raiz das views.
/// `@lib/x.gv` é da biblioteca, na pasta dela.
pub(crate) fn resolve_href(importador: &Path, href: &str, raiz: &Path) -> Option<PathBuf> {
    if let Some(p) = crate::bibliotecas::resolve(href, &crate::asset_source::DiskAssets) {
        return PathBuf::from(p).canonicalize().ok();
    }
    let dir = importador.parent().unwrap_or(Path::new(""));
    [dir.join(href), PathBuf::from(href), raiz.join(href)]
        .into_iter()
        .find(|c| c.is_file())
        .and_then(|c| c.canonicalize().ok())
}

/// `p` sem `.` nem `..`, sem tocar o disco.
fn normaliza(p: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            outro => out.push(outro.as_os_str()),
        }
    }
    out
}

/// `de` (um diretório) até `alvo` (um arquivo), os dois canônicos: `../x/Y.gv`.
fn caminho_relativo(de: &Path, alvo: &Path) -> String {
    let a: Vec<_> = de.components().collect();
    let b: Vec<_> = alvo.components().collect();
    let comum = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut partes: Vec<String> = vec!["..".to_string(); a.len() - comum];
    partes.extend(
        b[comum..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    partes.join("/")
}

/// Frente 11: os imports que cada `.gv` precisa acrescentar — o componente que
/// ele usa e hoje vem do registro global (alguém importou primeiro). Devolve
/// `arquivo → [linha de link]`, cada uma pronta para entrar no `resources`.
fn imports_faltando(
    gvs: &[(PathBuf, String)],
    raiz: &Path,
) -> std::collections::HashMap<PathBuf, Vec<String>> {
    use std::collections::{HashMap, HashSet};
    // De onde vem cada nome: o primeiro import que resolve, ou o `.component.gv`.
    let mut origem: HashMap<String, PathBuf> = HashMap::new();
    let mut globais: HashSet<String> = HashSet::new();
    for (p, src) in gvs {
        if let Some(stem) = p
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".component.gv"))
            && let Ok(c) = p.canonicalize()
        {
            origem.entry(nome_de_arquivo(stem)).or_insert(c);
        }
        let eh_app = p.file_name().is_some_and(|n| n == "app.gv");
        for l in links_de_import(src) {
            let nome = match &l.nome {
                Some(n) => n.clone(),
                None => {
                    let stem = l.href.rsplit('/').next().unwrap_or("");
                    let stem = stem.strip_suffix(".gv").unwrap_or(stem);
                    nome_de_arquivo(stem.strip_suffix(".component").unwrap_or(stem))
                }
            };
            if eh_app && l.global {
                globais.insert(nome.clone());
            }
            if let Some(alvo) = resolve_href(p, &l.href, raiz) {
                origem.entry(nome).or_insert(alvo);
            }
        }
    }
    let re_uso = re!(r"(?m)^\s*([A-Z][A-Za-z0-9_]*)\s*[({]");
    let mut out = HashMap::new();
    for (p, src) in gvs {
        if p.file_name().is_some_and(|n| n == "app.gv") {
            continue;
        }
        let importados = imports_do_arquivo(src);
        let declarados = declares_do_arquivo(src);
        let eu = p.canonicalize().ok();
        let dir = eu
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let mut linhas = Vec::new();
        let mut vistos = HashSet::new();
        for c in re_uso.captures_iter(src) {
            let t = c[1].to_string();
            if importados.contains(&t)
                || declarados.contains(&t)
                || globais.contains(&t)
                || !vistos.insert(t.clone())
            {
                continue;
            }
            let Some(alvo) = origem.get(&t) else { continue };
            // O próprio arquivo (um componente recursivo) não se importa.
            if eu.as_deref() == Some(alvo.as_path()) {
                continue;
            }
            linhas.push(format!(
                "link(rel = import, href = \"{}\", as = {t})",
                caminho_relativo(&dir, alvo)
            ));
        }
        if !linhas.is_empty() {
            out.insert(p.clone(), linhas);
        }
    }
    out
}

/// Põe as linhas de `link` no `resources { … }` do arquivo — o primeiro, logo
/// depois de abrir — ou cria um `resources` logo depois do `{` da raiz.
fn insere_imports(src: &str, links: &[String]) -> String {
    let linhas: Vec<&str> = src.lines().collect();
    if let Some(i) = linhas.iter().position(|l| {
        let t = l.trim();
        t == "resources {" || t.starts_with("resources {") && !t.contains('}')
    }) {
        let recuo: String = linhas[i]
            .chars()
            .take_while(|c| c.is_whitespace())
            .collect();
        let mut out: Vec<String> = linhas[..=i].iter().map(|s| s.to_string()).collect();
        out.extend(links.iter().map(|l| format!("{recuo}  {l}")));
        out.extend(linhas[i + 1..].iter().map(|s| s.to_string()));
        let mut t = out.join("\n");
        if src.ends_with('\n') {
            t.push('\n');
        }
        return t;
    }
    // Sem `resources`: depois do primeiro `{` fora de string, comentário e
    // parênteses — o da raiz (`screen(…) {`, `component {`).
    let cs: Vec<char> = src.chars().collect();
    let (mut i, mut par) = (0usize, 0i32);
    let mut abre = None;
    while i < cs.len() {
        match cs[i] {
            '/' if cs.get(i + 1) == Some(&'/') => {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1;
                }
            }
            '"' => {
                let triplo = cs.get(i + 1) == Some(&'"') && cs.get(i + 2) == Some(&'"');
                i += if triplo { 3 } else { 1 };
                while i < cs.len() {
                    if triplo
                        && cs[i] == '"'
                        && cs.get(i + 1) == Some(&'"')
                        && cs.get(i + 2) == Some(&'"')
                    {
                        i += 2;
                        break;
                    }
                    if !triplo && cs[i] == '\\' {
                        i += 1;
                    } else if !triplo && cs[i] == '"' {
                        break;
                    }
                    i += 1;
                }
            }
            '(' => par += 1,
            ')' => par -= 1,
            '{' if par == 0 => {
                abre = Some(i);
                break;
            }
            _ => {}
        }
        i += 1;
    }
    let Some(abre) = abre else {
        return src.to_string();
    };
    let fim_da_linha = cs[abre..]
        .iter()
        .position(|c| *c == '\n')
        .map_or(cs.len(), |k| abre + k);
    let antes: String = cs[..fim_da_linha].iter().collect();
    let depois: String = cs[fim_da_linha..].iter().collect();
    let mut bloco = String::from("\n  resources {");
    for l in links {
        bloco.push_str(&format!("\n    {l}"));
    }
    bloco.push_str("\n  }");
    format!("{antes}{bloco}{depois}")
}

/// O nome usado sem `link(rel = import)` no arquivo. Hoje o registro é global e
/// vence quem importou primeiro; com o escopo local por padrão, usar sem importar
/// é erro com a linha e o `link` a acrescentar.
fn verificar_imports(gvs: &[PathBuf], pan: &Panorama) -> Vec<Achado> {
    let mut out = Vec::new();
    if pan.componentes.is_empty() {
        return out;
    }
    let globais = imports_globais(gvs);
    let re_uso = re!(r"(?m)^\s*([A-Z][A-Za-z0-9_]*)\s*[({]");
    for p in gvs {
        let nome = p.display().to_string();
        if nome.ends_with("app.gv") {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let importados = imports_do_arquivo(&src);
        let declarados = declares_do_arquivo(&src);
        let mut vistas = std::collections::HashSet::new();
        for c in re_uso.captures_iter(&src) {
            let t = &c[1];
            if !pan.componentes.contains(t)
                || importados.contains(t)
                || declarados.contains(t)
                || globais.contains(t)
                || !vistas.insert(t.to_string())
            {
                continue;
            }
            out.push(Achado {
                codigo: "import-ausente",
                correcao: None,
                arquivo: nome.clone(),
                linha: linha_do(&src, &c[0]),
                msg: format!(
                    "`{t}` é usado sem `link(rel = import, href = \"…\", as = {t})` neste arquivo — o import é local ao arquivo",
                ),
            });
        }
    }
    out
}

/// `lazy_import` e `import_component`: o que só falharia quando o handler rodasse.
/// O caminho declarado tem de existir, e o alias pedido no Luau tem de estar
/// declarado em algum `.gv`.
fn verificar_lazy_imports(gvs: &[PathBuf], luaus: &[PathBuf], raiz: &Path) -> Vec<Achado> {
    let mut out = Vec::new();
    let mut aliases = std::collections::HashSet::new();
    for p in gvs {
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        for l in links_de_import(&src).into_iter().filter(|l| l.lazy) {
            aliases.insert(l.nome.clone().unwrap_or_else(|| crate::file_stem(&l.href)));
            if resolve_href(p, &l.href, raiz).is_none() {
                out.push(Achado {
                    codigo: "lazy-import",
                    correcao: None,
                    arquivo: p.display().to_string(),
                    linha: linha_do(&src, &l.href),
                    msg: format!("`lazy_import`: o arquivo '{}' não existe", l.href),
                });
            }
        }
    }
    let chamada = re!(r#"\bimport_component\s*\(?\s*["']([^"']+)["']\s*(,)?"#);
    for p in luaus.iter().chain(gvs) {
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        for c in chamada.captures_iter(&src) {
            // Com dois argumentos o primeiro é o caminho, sem declaração no markup.
            if c.get(2).is_some() || aliases.contains(&c[1]) {
                continue;
            }
            out.push(Achado {
                codigo: "lazy-import",
                correcao: None,
                arquivo: p.display().to_string(),
                linha: linha_do(&src, &c[0]),
                msg: format!(
                    "`import_component(\"{0}\")`: nenhum `.gv` declara `lazy_import(href = \"…\", as = {0})`",
                    &c[1]
                ),
            });
        }
    }
    out
}

/// Os nomes que um `.gv` importa (`link(rel = import, …, as = Nome)`), e os que o
/// arquivo declara por si (`component(name = …)`).
pub(crate) fn e_scope_parent(src: &str) -> bool {
    re!(r"(?m)^\s*component\s*\([^)]*scope\s*=\s*parent").is_match(src)
}

fn imports_do_arquivo(src: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let re = re!(
        r#"(?mi)(?:link\s*\([^)]*(?:rel\s*=\s*import|rel\s*=\s*\"import\")[^)]*\)|\blazy_import\s*\([^)]*\))"#
    );
    for c in re.captures_iter(src) {
        let bloco = &c[0];
        if let Some(n) = re!(r#"as\s*=\s*\"?([\w]+)"#).captures(bloco) {
            out.insert(n[1].to_string());
        } else if let Some(h) = re!(r#"(?:href|src|from)\s*=\s*\"?([^\" ,)]+)"#).captures(bloco) {
            let stem = h[1]
                .rsplit('/')
                .next()
                .unwrap_or("")
                .strip_suffix(".gv")
                .unwrap_or("");
            let stem = stem.strip_suffix(".component").unwrap_or(stem);
            if !stem.is_empty() {
                out.insert(nome_de_arquivo(stem));
            }
        }
    }
    out
}

fn declares_do_arquivo(src: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for c in re!(r"(?m)^\s*component\s*\([^)]*name\s*=\s*([\w]+)").captures_iter(src) {
        out.insert(c[1].to_string());
    }
    out
}

/// Os `global = true` do `app.gv` — a única forma de um nome valer para o app.
fn imports_globais(gvs: &[PathBuf]) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for p in gvs {
        if !p.display().to_string().ends_with("app.gv") {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let re = re!(r"(?mi)link\s*\([^)]*global\s*=\s*(?:true|1)[^)]*\)");
        for c in re.captures_iter(&src) {
            if let Some(n) = re!(r#"as\s*=\s*\"?([\w]+)"#).captures(&c[0]) {
                out.insert(n[1].to_string());
            }
        }
    }
    out
}

/// Frente 11: um nome que esconde outro em silêncio.
///
/// - `state`/`prop` com o nome de uma chave global que o app escreve (silenciável
///   por `prop(name = x, shadow = true)`);
/// - a variável de um `each` que esconde uma chave global, uma prop/estado do
///   componente em volta ou a variável de um `each` de fora.
fn verificar_sombra(gvs: &[PathBuf], pan: &Panorama) -> Vec<Achado> {
    use crate::gv::TipoDeNome;
    let mut out = Vec::new();
    for p in gvs {
        let nome = p.display().to_string();
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        // Um `.gv` que não parseia já é acusado pelo resto do `check`.
        let Ok(nomes) = crate::gv::nomes_declarados_em(&src, p) else {
            continue;
        };
        for d in nomes {
            let k = &d.nome;
            let msg = match d.tipo {
                TipoDeNome::Prop | TipoDeNome::Estado if d.sombra_ok => continue,
                TipoDeNome::Computed if pan.globais.contains(k) => format!(
                    "o computed `{k}` esconde a chave global `{k}`, que o app também escreve — renomeie, ou leia a global como `@app.{k}`"
                ),
                TipoDeNome::Prop | TipoDeNome::Estado if pan.globais.contains(k) => {
                    let o_que = if d.tipo == TipoDeNome::Estado {
                        "o estado"
                    } else {
                        "a prop"
                    };
                    format!(
                        "{o_que} `{k}` esconde a chave global `{k}`, que o app também escreve — renomeie, leia a global como `@app.{k}`, ou declare `prop(name = {k}, shadow = true)` se a sombra é de propósito"
                    )
                }
                TipoDeNome::Each => match &d.esconde {
                    Some(o_que) => format!(
                        "a variável `{k}` do `each` esconde {o_que} — dentro do laço `@{k}` é o item, não o que estava fora; renomeie a variável"
                    ),
                    None if pan.globais.contains(k) => format!(
                        "a variável `{k}` do `each` esconde a chave global `{k}` — dentro do laço `@{k}` é o item; renomeie a variável ou leia a global como `@app.{k}`"
                    ),
                    None => continue,
                },
                _ => continue,
            };
            out.push(Achado {
                codigo: "nome-sombreado",
                correcao: None,
                arquivo: nome.clone(),
                linha: d.linha,
                msg,
            });
        }
    }
    out
}

/// Frente 2: a mesma chave global gravada com dois tipos. O aviso sai no segundo
/// lugar, com o primeiro na mensagem.
fn verificar_conflitos(pan: &Panorama) -> Vec<Achado> {
    pan.chaves
        .conflitos
        .iter()
        .map(|c| Achado {
            codigo: "tipo-em-conflito",
            correcao: None,
            arquivo: c.agora.1.clone(),
            linha: c.agora.2.max(1),
            msg: format!(
                "`ctx.{}` é gravada como {} aqui e como {} em {}:{} — o template lê um tipo só; escolha um (o texto `\"0\"` é verdadeiro e o número `0` é falso)",
                c.chave,
                c.agora.0.nome(),
                c.antes.0.nome(),
                c.antes.1,
                c.antes.2
            ),
        })
        .collect()
}

// ───────────────── Frente 8: cor do CSS como padrão ─────────────────

/// `text_color` sobrando num app já migrado para `gss_color = css`, e o aviso de
/// depreiação de quem ainda pede `legacy`.
fn verificar_cor(gvs: &[PathBuf], gsss: &[PathBuf]) -> Vec<Achado> {
    let mut out = Vec::new();
    let mut css = false;
    let mut legacy = None;
    for p in gvs {
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        let n = p.display().to_string();
        // O CSS é o padrão (Frente 8): todo app é CSS, a menos que peça `legacy`.
        css = true;
        if src.contains("gss_color = legacy") {
            legacy = Some(n);
        }
    }
    if let Some(a) = legacy {
        out.push(Achado {
            codigo: "cor-legada",
            correcao: None,
            arquivo: a,
            linha: 1,
            msg: "`app(gss_color = legacy)` está depreciado e sai numa versão seguinte — `glacier fmt --migrate-color` passa o `.gss` para a semântica do CSS (`background` é o fundo, `color` é o conteúdo)".to_string(),
        });
    }
    if css {
        let re = re!(r"(?m)^\s*text_color\s*:");
        for p in gsss {
            let src = std::fs::read_to_string(p).unwrap_or_default();
            // Um achado por arquivo: o primeiro `text_color`.
            if let Some(c) = re.captures_iter(&src).next() {
                out.push(Achado {
                    codigo: "cor-legada",
                    correcao: None,
                    arquivo: p.display().to_string(),
                    linha: linha_do(&src, &c[0]),
                    msg: "`text_color` é da semântica `legacy`; com a cor do CSS (o padrão) o conteúdo é o `color` — `glacier fmt --migrate-color`".to_string(),
                });
            }
        }
        for p in gvs {
            let src = std::fs::read_to_string(p).unwrap_or_default();
            if src.contains("text_color:") {
                for (linha0, corpo) in styles_do_gv(&src) {
                    if re.is_match(&corpo) {
                        out.push(Achado {
                            codigo: "cor-legada",
                            correcao: None,
                            arquivo: p.display().to_string(),
                            linha: linha0,
                            msg: "`text_color` num `style` é da semântica `legacy`; com a cor do CSS (o padrão) o conteúdo é o `color` — `glacier fmt --migrate-color`".to_string(),
                        });
                    }
                }
            }
        }
    }
    out
}

/// O texto do `ctx.d.luau` da árvore: a declaração do `ctx` com o tipo de cada
/// chave que o `check` reconhece, para o luau-lsp. É gerado, não escrito à mão.
///
/// A forma é um registro **com reserva** (`[string]: any`): o tipo declarado vale
/// para a chave conhecida (`ctx.ativo = "x"` vira erro no editor quando `ativo` é
/// bool), e o resto ainda passa. Para fechar o contrato de vez — toda chave do app
/// declarada, nada fora dela — remova a linha da reserva: é o passo que quebra um
/// app grande (ver o `TODO.md`, "adaptar o rustploy").
pub(crate) fn tipos_do_ctx(pan: &Panorama) -> String {
    tipos_do_ctx_com(pan, true)
}

/// [`tipos_do_ctx`] escolhendo a reserva: `false` é o contrato FECHADO — escrever
/// numa chave que nenhum `.gv`/`.luau` declara vira erro no editor.
pub(crate) fn tipos_do_ctx_com(pan: &Panorama, reserva: bool) -> String {
    use crate::handlers::Tipo;
    let mut chaves: Vec<&String> = pan.chaves.tipos.keys().collect();
    for k in &pan.globais {
        if !pan.chaves.tipos.contains_key(k.as_str()) {
            chaves.push(k);
        }
    }
    chaves.sort();
    chaves.dedup();
    // Só o que é nome de campo em Luau: `c.can_remove` é o campo de uma variável
    // de `each` (ou de um objeto), não uma chave do `ctx` — e um ponto num tipo de
    // tabela faz o luau-lsp recusar o arquivo inteiro.
    chaves.retain(|k| {
        k.chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
            && k.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !matches!(
                k.as_str(),
                "and"
                    | "or"
                    | "not"
                    | "nil"
                    | "true"
                    | "false"
                    | "end"
                    | "function"
                    | "local"
                    | "return"
                    | "if"
                    | "then"
                    | "else"
                    | "elseif"
                    | "for"
                    | "in"
                    | "do"
                    | "while"
                    | "repeat"
                    | "until"
                    | "break"
            )
    });

    // O cabeçalho só descreve o que o arquivo tem: um app sem script que grave
    // no `ctx` (MVVM inteiro) não vê `ctx.x = …` citado como origem.
    let por_script = chaves.iter().any(|k| {
        pan.chaves.tipos.contains_key(k.as_str())
            && pan.chaves.origem.get(k.as_str()).copied().unwrap_or("ctx") == "ctx"
    });
    let mut out = String::from(
        "--!strict
-- GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração
-- apaga.
--
-- O `ctx` é injetado pelo motor; este arquivo é o que o editor sabe sobre
-- ele.",
    );
    out.push_str(if por_script {
        " Cada chave vem de um `.luau` que a grava, de um
-- `props { prop(type = …) }` ou de um `state { … }` dos `.gv` da árvore.
"
    } else {
        " Cada chave vem de um `props { prop(type = …) }` ou de um
-- `state { … }` dos `.gv` da árvore.
"
    });
    out.push_str(if reserva {
        "-- A reserva `[string]: any`, no fim, deixa passar o que o scanner não
-- conheceu — tirá-la é o contrato fechado.
declare ctx: {
"
    } else {
        "-- Contrato fechado: sem a reserva `[string]: any`, chave que o scanner
-- não conheceu é erro do luau-lsp.
declare ctx: {
"
    });
    let rotulo = |o: &str| match o {
        "estado" => "-- estado local (`state { … }` dos componentes)",
        "prop" => "-- props declaradas (`props { prop(type = …) }`)",
        _ => "-- gravadas por script",
    };
    let mut vistas = 0usize;
    for origem in ["ctx", "prop", "estado"] {
        let itens: Vec<String> = chaves
            .iter()
            // Só as tipadas: a chave que só o markup leu vai no bloco do fim — uma
            // chave repetida num tipo de tabela é erro do luau-lsp.
            .filter(|k| pan.chaves.tipos.contains_key(k.as_str()))
            .filter(|k| pan.chaves.origem.get(k.as_str()).copied().unwrap_or("ctx") == origem)
            .map(|k| {
                if let Some(t) = pan.chaves.inteiros.get(k.as_str()) {
                    return format!("    {k}: {t},\n");
                }
                let t = match pan.chaves.tipos.get(k.as_str()) {
                    Some(Tipo::Bool) => "boolean",
                    Some(Tipo::Num) => "number",
                    Some(Tipo::Str) => "string",
                    // `table` não é tipo em Luau (o luau-lsp recusaria o arquivo).
                    Some(Tipo::Tabela) => "{ [any]: any }",
                    Some(Tipo::Outro) | None => "any",
                };
                format!("    {k}: {t},\n")
            })
            .collect();
        if itens.is_empty() {
            continue;
        }
        vistas += itens.len();
        out.push_str(&format!("    {}\n", rotulo(origem)));
        for i in itens {
            out.push_str(&i);
        }
    }
    // O que o `globais` viu mas nenhum script tipou: existe, tipo desconhecido.
    let resto: Vec<String> = chaves
        .iter()
        .filter(|k| !pan.chaves.tipos.contains_key(k.as_str()))
        .map(|k| format!("    {k}: any,\n"))
        .collect();
    if !resto.is_empty() {
        vistas += resto.len();
        out.push_str("    -- lidas no markup, escritas por caminho nenhum que o scanner visse\n");
        for i in resto {
            out.push_str(&i);
        }
    }
    if reserva {
        out.push_str("    [string]: any,\n");
    }
    out.push_str("}\n");
    out.push_str(&format!(
        "\n-- {} chave(s) em {} vista(s) pelo scanner da árvore.\n",
        vistas,
        pan.chaves.tipos.len()
    ));
    out
}

/// O `glacier check --tipos`: a árvore lida e o texto do `ctx.d.luau`.
pub fn tipos(raiz: &Path) -> std::io::Result<String> {
    let mut texto = tipos_do_ctx(&panorama_com_tipos(raiz)?);
    texto.push_str(&tipos_das_telas(raiz));
    texto.push_str(&tipos_dos_viewmodels(raiz));
    Ok(texto)
}

/// O `ctx.d.luau` regerado mantendo a escolha de quem o fechou: um arquivo que já
/// existe SEM a reserva `[string]: any` continua sem ela.
fn tipos_mantendo_contrato(raiz: &Path, anterior: &str) -> std::io::Result<String> {
    let fechado = anterior.contains("declare ctx") && !anterior.contains("    [string]: any,");
    let mut texto = tipos_do_ctx_com(&panorama_com_tipos(raiz)?, !fechado);
    texto.push_str(&tipos_das_telas(raiz));
    texto.push_str(&tipos_dos_viewmodels(raiz));
    Ok(texto)
}

fn exportados(raiz: &Path) -> crate::gv::tipagem::Exportados {
    crate::gv::tipagem::exportar(raiz, &arquivos(raiz, &["gv"]))
}

/// O [`panorama`] com o tipo inteiro das chaves anotadas. Uma chave que dois componentes
/// anotam com tipos diferentes fica com o tipo raso.
fn panorama_com_tipos(raiz: &Path) -> std::io::Result<Panorama> {
    let mut pan = panorama(raiz)?;
    let mut arquivos: Vec<_> = exportados(raiz).campos.into_iter().collect();
    arquivos.sort_by(|a, b| a.0.cmp(&b.0));
    let mut divergentes = std::collections::HashSet::new();
    for (nome, estado, tipo) in arquivos.into_iter().flat_map(|(_, c)| c) {
        if pan.chaves.origem.get(&nome) == Some(&"ctx") || divergentes.contains(&nome) {
            continue;
        }
        match pan.chaves.inteiros.get(&nome) {
            Some(antes) if *antes != tipo => {
                pan.chaves.inteiros.remove(&nome);
                divergentes.insert(nome);
            }
            _ => {
                // Um tipo importado não tem tipo raso, mas aqui já se sabe qual é. `string`
                // sem tipo raso é uma ação.
                if tipo != "string" && !pan.chaves.tipos.contains_key(&nome) {
                    pan.chaves
                        .tipos
                        .insert(nome.clone(), crate::handlers::Tipo::Outro);
                    let origem = if estado { "estado" } else { "prop" };
                    pan.chaves.origem.insert(nome.clone(), origem);
                }
                pan.chaves.inteiros.insert(nome, tipo);
            }
        }
    }
    Ok(pan)
}

/// Os `type` escritos em `.gv`, como `export type`.
fn tipos_das_telas(raiz: &Path) -> String {
    let tipos = exportados(raiz).tipos;
    if tipos.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "\n-- ── Tipos das telas ─────────────────────────────────────────────────────────\n",
    );
    for (nome, (arquivo, tipo)) in tipos {
        let relativo = arquivo.strip_prefix(raiz).unwrap_or(&arquivo).display();
        out.push_str(&format!("\n-- {relativo}\nexport type {nome} = {tipo}\n"));
    }
    out
}

/// `nome = function(…)` dentro de um construtor de tabela (`setup { after = function() … end }`):
/// é campo da tabela, não handler global — o despacho nunca o enxerga.
fn campos_funcao_em_tabela(src: &str) -> std::collections::HashSet<(String, u32)> {
    let texto = crate::handlers::limpo(src);
    let mut out = std::collections::HashSet::new();
    let mut profundidade: i32 = 0;
    let mut linha: u32 = 1;
    let cs: Vec<char> = texto.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '\n' => linha += 1,
            '{' => profundidade += 1,
            '}' => profundidade -= 1,
            '=' if profundidade > 0
                && cs.get(i + 1) != Some(&'=')
                && i > 0
                && !matches!(cs[i - 1], '=' | '~' | '<' | '>') =>
            {
                let depois: String = cs[i + 1..].iter().take(40).collect();
                if depois.trim_start().starts_with("function") {
                    let antes: String = cs[..i].iter().collect();
                    let nome: String = antes
                        .trim_end()
                        .chars()
                        .rev()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    if !nome.is_empty() {
                        out.insert((nome, linha));
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// As classes cuja regra traz o comentário `/* glacier: fundo-proposital */`: o fundo
/// igual ao do tema é de propósito (uma caixa recuada dentro de um cartão de outra
/// cor), e o `check` não o aponta.
fn fundos_propositais(gss: &str) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    for c in re!(r"([^{}]*)\{([^}]*)\}").captures_iter(gss) {
        if !c[2].contains("glacier: fundo-proposital") {
            continue;
        }
        let seletor = re!(r"(?s)/\*.*?\*/").replace_all(&c[1], "");
        for k in re!(r"\.([A-Za-z_][A-Za-z0-9_-]*)").captures_iter(&seletor) {
            out.insert(k[1].to_string());
        }
    }
    out
}

/// As classes que os componentes embutidos (`field`, `card`…) põem nos nós deles.
fn classes_dos_embutidos() -> Vec<String> {
    let mut out = Vec::new();
    for c in crate::builtins::builtin_components() {
        if let crate::component::Template::Inline(src) = c.template() {
            for (classe, _) in classes_usadas(&src) {
                out.push(classe);
            }
        }
    }
    out
}

/// O corpo de cada `viewmodel { … }` dos `.gv` de `raiz`, gravado em
/// `destino/<caminho do .gv>.vm.luau` com as linhas de antes em branco: o erro do
/// luau-lsp aponta a linha do `.gv`. Devolve quantos escreveu.
pub fn extrair_viewmodels_inline(raiz: &Path, destino: &Path) -> std::io::Result<usize> {
    let mut n = 0;
    for gv in arquivos(raiz, &["gv"]) {
        let src = std::fs::read_to_string(&gv)?;
        let Some(m) = re!(r#"\bviewmodel\s*\{"#).find(&src) else {
            continue;
        };
        let chars: Vec<char> = src.chars().collect();
        let ini = src[..m.end()].chars().count();
        let Some(fim) = crate::gv::fim_do_bloco_luau(&chars, ini) else {
            continue;
        };
        let corpo: String = chars[ini..fim].iter().collect();
        let linha = src[..m.end()].matches('\n').count();
        let relativo = gv.strip_prefix(raiz).unwrap_or(&gv);
        let mut alvo = destino.join(relativo);
        alvo.set_extension("vm.luau");
        if let Some(pai) = alvo.parent() {
            std::fs::create_dir_all(pai)?;
        }
        // O `require` relativo é do `.gv`; na cópia, vira o caminho da cópia até o
        // arquivo de verdade.
        let dir_gv = std::fs::canonicalize(gv.parent().unwrap_or(raiz))?;
        let dir_alvo = std::fs::canonicalize(alvo.parent().unwrap_or(destino))?;
        let corpo = re!(r#"require\(\s*"(\.\.?/[^"]*)"\s*\)"#).replace_all(
            &corpo,
            |c: &regex::Captures| {
                let real = dir_gv.join(&c[1]);
                {
                    // `..` resolvido no texto: o arquivo pode nem ter a extensão no nome.
                    let real = normaliza(&real);
                    let rel = caminho_relativo(&dir_alvo, &real);
                    let rel = if rel.starts_with("..") {
                        rel
                    } else {
                        format!("./{rel}")
                    };
                    format!("require(\"{rel}\")")
                }
            },
        );
        std::fs::write(&alvo, format!("{}{corpo}\n", "\n".repeat(linha)))?;
        n += 1;
    }
    Ok(n)
}

/// O nome do tipo do `vm` de um ViewModel, tirado do caminho relativo à raiz:
/// `service/dados/dados.vm.luau` → `ServiceDadosVm` (a pasta com o nome do
/// arquivo conta uma vez). O ViewModel escrito no `.gv` usa o caminho do `.gv`.
pub(crate) fn nome_do_tipo_vm(relativo: &str) -> String {
    let sem_ext = relativo
        .split('#')
        .next()
        .unwrap_or(relativo)
        .trim_end_matches(".vm.luau")
        .trim_end_matches(".component.gv")
        .trim_end_matches(".screen.gv")
        .trim_end_matches(".gv");
    let mut partes: Vec<&str> = Vec::new();
    for p in sem_ext.split('/').filter(|p| !p.is_empty() && *p != ".") {
        if partes.last() != Some(&p) {
            partes.push(p);
        }
    }
    let mut nome = String::new();
    for parte in partes {
        for pedaco in parte.split(|c: char| !c.is_ascii_alphanumeric()) {
            let mut cs = pedaco.chars();
            if let Some(c) = cs.next() {
                nome.extend(c.to_uppercase());
                nome.push_str(cs.as_str());
            }
        }
    }
    if nome.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        nome.insert(0, 'V');
    }
    nome.push_str("Vm");
    nome
}

/// As props de um `.gv` com o tipo escrito (`None` = sem `type =`).
fn props_do_gv(src: &str) -> Vec<(String, Option<String>)> {
    let nome = re!(r"name\s*=\s*([\w]+)");
    let tipo = re!(r"type\s*=\s*(\w+)");
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for c in re!(r"(?s)\bprop\s*\(([^)]*)\)").captures_iter(src) {
        let dentro = &c[1];
        let Some(n) = nome.captures(dentro).map(|k| k[1].to_string()) else {
            continue;
        };
        if out.iter().any(|(m, _)| *m == n) {
            continue;
        }
        out.push((n, tipo.captures(dentro).map(|k| k[1].to_string())));
    }
    out
}

/// O tipo Luau de um campo do estado (as palavras de [`crate::viewmodel::Campo`]).
fn tipo_luau_de_campo(tipo: &str) -> &'static str {
    match tipo {
        "string" => "string",
        "number" => "number",
        "bool" => "boolean",
        "list" => "{ any }",
        "object" => "{ [string]: any }",
        _ => "unknown",
    }
}

/// O tipo Luau do `type =` de uma prop. Sem `type =`, `any`: é o que a prop é
/// enquanto não declara o tipo.
fn tipo_luau_de_prop(tipo: Option<&str>) -> &'static str {
    match tipo.and_then(crate::parser::TipoProp::parse) {
        Some(crate::parser::TipoProp::Texto) => "string",
        Some(crate::parser::TipoProp::Numero) => "number",
        Some(crate::parser::TipoProp::Bool) => "boolean",
        Some(crate::parser::TipoProp::Lista) => "{ any }",
        Some(crate::parser::TipoProp::Objeto) => "{ [string]: any }",
        Some(crate::parser::TipoProp::Acao) | Some(crate::parser::TipoProp::Componente) => "string",
        None => "any",
    }
}

/// Os blocos `export type` dos ViewModels de `raiz`, por nome do tipo. Um nome que `blocos`
/// já tem fica como está.
fn blocos_de_viewmodel(
    raiz: &Path,
    prefixo: &str,
    blocos: &mut std::collections::BTreeMap<String, String>,
) {
    let mut da_raiz = std::collections::BTreeMap::new();
    let exportados = exportados(raiz);
    for gv in arquivos(raiz, &["gv"]) {
        let Ok(src) = std::fs::read_to_string(&gv) else {
            continue;
        };
        let Some(vm) = viewmodel_do_arquivo(&src, &gv) else {
            continue;
        };
        let origem = if vm.arquivo.contains("#viewmodel-") {
            gv.clone()
        } else {
            PathBuf::from(&vm.arquivo)
        };
        let relativo = origem
            .strip_prefix(raiz)
            .unwrap_or(&origem)
            .to_string_lossy()
            .replace('\\', "/");
        let nome = nome_do_tipo_vm(&relativo);
        let mut t = format!("-- {prefixo}{relativo}\nexport type {nome} = {{\n");
        let do_store: std::collections::HashSet<&str> =
            vm.chaves.iter().map(|(n, _)| n.as_str()).collect();
        let anotados = exportados.do_vm.get(&gv);
        for c in &vm.estado {
            if let Some(tipo) = anotados.and_then(|a| a.get(&c.nome)) {
                t.push_str(&format!("    {}: {tipo},\n", c.nome));
                continue;
            }
            // `{}` vazio não diz se é lista ou mapa (`picked = {}`).
            let tipo = if c.tipo == "list" && c.default.trim() == "[]" {
                "{ [any]: any }"
            } else {
                tipo_luau_de_campo(&c.tipo)
            };
            t.push_str(&format!("    {}: {tipo},\n", c.nome));
        }
        for c in &vm.campos_store {
            let tipo = match c.tipo.as_str() {
                "list" | "object" => "string",
                outro => tipo_luau_de_campo(outro),
            };
            t.push_str(&format!("    {}: {tipo},\n", c.nome));
        }
        for d in vm
            .derivados
            .iter()
            .filter(|d| !do_store.contains(d.as_str()))
        {
            t.push_str(&format!("    {d}: unknown,\n"));
        }
        for q in &vm.consultas {
            // O dado só existe depois da primeira resposta.
            let dado = match anotados.and_then(|a| a.get(&q.nome)) {
                Some(tipo) if tipo.ends_with('?') => tipo.clone(),
                Some(tipo) => format!("({tipo})?"),
                None => "any".to_string(),
            };
            t.push_str(&format!(
                "    {}: {{ status: \"loading\" | \"error\" | \"ready\", data: {dado}, error: string, refreshing: boolean }},\n",
                q.nome
            ));
        }
        let mut props: Vec<(String, String)> = props_do_gv(&src)
            .into_iter()
            .map(|(p, tipo)| (p, tipo_luau_de_prop(tipo.as_deref()).to_string()))
            .collect();
        let anotadas = exportados.campos.get(&gv).into_iter().flatten();
        for (p, _, tipo) in anotadas.filter(|(_, estado, _)| !estado) {
            if !props.iter().any(|(m, _)| m == p) {
                props.push((p.clone(), tipo.clone()));
            }
        }
        if props.is_empty() {
            t.push_str("    props: {},\n");
        } else {
            t.push_str("    props: {\n");
            for (p, tipo) in &props {
                t.push_str(&format!("        {p}: {tipo},\n"));
            }
            t.push_str("    },\n");
        }
        t.push_str(&format!(
            "    reset: (self: {nome}, ...string) -> (),\n    valid: (self: {nome}, ...string) -> boolean,\n"
        ));
        if !vm.consultas.is_empty() {
            t.push_str(&format!("    reload: (self: {nome}, string) -> (),\n"));
        }
        t.push_str("}\n");
        da_raiz.insert(nome, t);
    }
    for (nome, t) in da_raiz {
        blocos.entry(nome).or_insert(t);
    }
}

/// O tipo do `vm` de cada ViewModel da árvore, para o luau-lsp: os campos do
/// `state` (leitura e escrita), os do `store` (só leitura; lista e objeto chegam
/// como o JSON em texto), os `computed`, as `props` e os métodos. O `.vm.luau`
/// anota o parâmetro: `add = function(vm: ServiceDomainsVm) … end`.
///
/// Os das bibliotecas instaladas entram com o nome que têm no repositório delas (o caminho
/// a partir da raiz da biblioteca), que é o que os `.vm.luau` delas anotam. Num nome
/// repetido, vale o do app.
pub(crate) fn tipos_dos_viewmodels(raiz: &Path) -> String {
    let mut blocos = Default::default();
    blocos_de_viewmodel(raiz, "", &mut blocos);
    for lib in libs_do_app(raiz) {
        let nome = manifesto_em(&lib).name;
        blocos_de_viewmodel(&lib, &format!("@{nome}/"), &mut blocos);
    }
    if blocos.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "
-- ── ViewModels ──────────────────────────────────────────────────────────────
-- O `vm` de cada `.vm.luau`: anote o parâmetro (`function(vm: NomeVm)`). Campo
-- de `store` é só leitura (grava-se pelo `Stores.x.set`), e lista ou objeto de
-- store chega ao `vm` como o JSON em texto. Prop sem tipo é `any`.
",
    );
    for (_, t) in blocos {
        out.push('\n');
        out.push_str(&t);
    }
    out
}

/// `GLACIER_CHECK=dir` (o `glacier check`): roda o [`check`] e devolve o código
/// de saída do processo.
pub fn check_from_env() -> Option<i32> {
    let raiz = std::env::var(ENV_CHECK).ok()?;
    let estrito = std::env::var(ENV_CHECK_STRICT).is_ok_and(|v| v == "1");
    // Em JSON, o `stdout` é só dos achados.
    let em_json = std::env::var(ENV_CHECK_JSON).is_ok_and(|v| v == "1");
    macro_rules! diz {
        ($($a:tt)*) => { if em_json { eprintln!($($a)*) } else { println!($($a)*) } };
    }
    // `--tipos`: escreve o `ctx.d.luau` antes de qualquer outra coisa — o tipo das
    // chaves é o que o editor precisa, e não depende dos achados abaixo.
    if let Ok(pasta) = std::env::var(ENV_CHECK_VM_INLINE) {
        match extrair_viewmodels_inline(Path::new(&raiz), Path::new(&pasta)) {
            Ok(n) => diz!("{pasta}: {n} ViewModel(s) escrito(s) no `.gv` extraído(s)"),
            Err(e) => {
                eprintln!("glacier check --vm-inline: {e}");
                return Some(2);
            }
        }
    }
    if let Ok(destino) = std::env::var(ENV_CHECK_TIPOS) {
        let caminho = if destino == "1" || destino.is_empty() {
            Path::new(&raiz).join("scripts").join("ctx.d.luau")
        } else {
            PathBuf::from(destino)
        };
        let atual = std::fs::read_to_string(&caminho).unwrap_or_default();
        match tipos_mantendo_contrato(Path::new(&raiz), &atual) {
            Ok(texto) if std::env::var(ENV_CHECK_TIPOS_CONFERE).is_ok_and(|v| v == "1") => {
                let anterior = std::fs::read_to_string(&caminho).unwrap_or_default();
                if anterior != texto {
                    diz!(
                        "{}: desatualizado — rode `glacier check --tipos` e faça o commit do arquivo",
                        caminho.display()
                    );
                    return Some(1);
                }
                diz!("{}: em dia", caminho.display());
            }
            Ok(texto) => {
                let anterior = std::fs::read_to_string(&caminho).unwrap_or_default();
                if let Some(pai) = caminho.parent()
                    && let Err(e) = std::fs::create_dir_all(pai)
                {
                    eprintln!("glacier check --tipos: {e}");
                    return Some(2);
                }
                if let Err(e) = std::fs::write(&caminho, &texto) {
                    eprintln!("glacier check --tipos: {e}");
                    return Some(2);
                }
                diz!(
                    "{}: {}",
                    caminho.display(),
                    if anterior == texto {
                        "já em dia"
                    } else {
                        "escrito"
                    }
                );
                // Dois `declare ctx` numa mesma árvore de sources é erro do
                // luau-lsp: o preset declara um em `glacier.d.luau`.
                if let Some(irmao) = caminho.parent().map(|d| d.join("glacier.d.luau")) {
                    // A declaração de verdade, no começo da linha — não a menção
                    // dela num comentário.
                    if std::fs::read_to_string(&irmao)
                        .is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("declare ctx")))
                    {
                        diz!(
                            "{}: tem um `declare ctx` — tire-o de lá, senão o editor vê dois",
                            irmao.display()
                        );
                    }
                }
            }
            Err(e) => {
                eprintln!("glacier check --tipos: {e}");
                return Some(2);
            }
        }
    }
    match check(Path::new(&raiz), estrito) {
        Ok(achados) => {
            if em_json {
                let lista: Vec<_> = achados.iter().map(Achado::json).collect();
                println!("{}", serde_json::Value::from(lista));
            } else {
                for a in &achados {
                    println!("{a}");
                }
                println!("{} achado(s) em {raiz}", achados.len());
            }
            let reprova = achados.iter().any(|a| a.gravidade() != Gravidade::Dica);
            Some(if estrito && reprova { 1 } else { 0 })
        }
        Err(e) => {
            eprintln!("glacier check: {e}");
            Some(2)
        }
    }
}

// ───────────────────────────── migrate ─────────────────────────────

// Os prefixos de ação que o motor trata em Rust (ou o prelúdio Luau, por
// nome): não viram a forma de chamada `nome(…)`.
use crate::gv::ACOES_DO_MOTOR;

/// Um valor de atributo como literal de expressão: `"…"` fica, `@x` fica, o resto
/// ganha aspas.
fn como_literal(v: &str) -> String {
    let v = v.trim();
    // `"@tab.id"` / `"{tab.id}"` sozinhos entre aspas eram a chave interpolada:
    // na expressão, a forma clara é a própria chave.
    let dentro = v
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .unwrap_or("");
    let chave = dentro
        .strip_prefix('@')
        .or_else(|| dentro.strip_prefix('{').and_then(|x| x.strip_suffix('}')));
    if let Some(k) = chave
        && !k.is_empty()
        && k.chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
    {
        return format!("@{k}");
    }
    if v.starts_with('"') || v.starts_with('@') {
        v.to_string()
    } else {
        format!("\"{v}\"")
    }
}

/// As bordas de um comentário guardado que ainda conta como espaço em branco, e as do que não.
const GUARDADO: char = '\u{205F}';
const OPACO: char = '\u{E000}';

/// Os trechos de comentário de um `.gv` (`// …` até o fim da linha e `/* … */`), em bytes, fora
/// das strings.
fn comentarios(src: &str) -> Vec<std::ops::Range<usize>> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"\"\"\"") {
            i = src[i + 3..].find("\"\"\"").map_or(b.len(), |k| i + k + 6);
        } else if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
        } else if b[i..].starts_with(b"//") {
            let fim = src[i..].find('\n').map_or(b.len(), |k| i + k);
            out.push(i..fim);
            i = fim;
        } else if b[i..].starts_with(b"/*") {
            let fim = src[i + 2..].find("*/").map_or(b.len(), |k| i + k + 4);
            out.push(i..fim);
            i = fim;
        } else {
            i += 1;
        }
    }
    out
}

/// Roda `f` com os comentários fora do caminho, e os devolve como estavam. Para `f`, cada um é
/// espaço em branco: uma troca passa por cima dele, e o que ele diz não é reescrito. Um que `f`
/// apague (o que estava entre dois atributos que viraram um) é posto de volta e a troca é
/// refeita com ele à vista, o que a impede ali.
fn guardando_comentarios(src: &str, f: impl Fn(&str) -> (String, usize)) -> (String, usize) {
    let trechos = comentarios(src);
    if trechos.is_empty() {
        return f(src);
    }
    let mut opacos = vec![false; trechos.len()];
    loop {
        let marcas: Vec<String> = (0..trechos.len())
            .map(|k| {
                let (borda, zero) = if opacos[k] {
                    (OPACO, '\u{E010}')
                } else {
                    (GUARDADO, '\u{2000}')
                };
                let digitos = k.to_string();
                let digitos = digitos
                    .bytes()
                    .filter_map(|d| char::from_u32(zero as u32 + u32::from(d - b'0')));
                std::iter::once(borda)
                    .chain(digitos)
                    .chain(std::iter::once(borda))
                    .collect()
            })
            .collect();
        let mut mascarado = String::with_capacity(src.len());
        let mut de = 0;
        for (t, m) in trechos.iter().zip(&marcas) {
            mascarado.push_str(&src[de..t.start]);
            mascarado.push_str(m);
            de = t.end;
        }
        mascarado.push_str(&src[de..]);
        let (novo, n) = f(&mascarado);
        let perdidos: Vec<usize> = (0..trechos.len())
            .filter(|&k| novo.matches(&marcas[k]).count() != 1)
            .collect();
        if perdidos.is_empty() {
            let mut out = novo;
            for (t, m) in trechos.iter().zip(&marcas) {
                out = out.replacen(m, &src[t.clone()], 1);
            }
            return (out, n);
        }
        if perdidos.iter().all(|&k| opacos[k]) {
            return (src.to_string(), 0);
        }
        for k in perdidos {
            opacos[k] = true;
        }
    }
}

/// Reescreve as formas depreciadas de um `.gv`. Devolve o texto novo e quantas
/// trocas fez. O que está num comentário fica como está.
pub fn migrar_gv(src: &str) -> (String, usize) {
    guardando_comentarios(src, migrar_gv_nu)
}

fn migrar_gv_nu(src: &str) -> (String, usize) {
    let mut s = src.to_string();
    let mut n = 0usize;
    let valor = r#"("[^"]*"|@[\w.]+|[^\s,)"]+)"#;
    let cond = r"(if|else_if)\s*=\s*(@[\w.]+)";

    // 1. Comparadores ao lado de `if =`/`else_if =` → expressão.
    let pares: [(&str, &str); 4] = [
        ("(?:equals|eq)", "=="),
        ("(?:not_equals|ne)", "!="),
        ("(?:one_of|equals_any)", "in"),
        ("(?:contains|has)", "contains"),
    ];
    for (nome, op) in pares {
        let re = Regex::new(&format!(r"{cond}\s*,\s*{nome}\s*=\s*{valor}")).unwrap();
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                n += 1;
                let (k, x, v) = (&c[1], &c[2], &c[3]);
                match op {
                    // `one_of = @alvo`: a lista vem da chave — `in @alvo`, não a
                    // lista literal `["@alvo"]` (que compararia com o texto).
                    "in" if v.trim().starts_with('@') => format!("{k} = {x} in {}", v.trim()),
                    "in" => {
                        let itens: Vec<String> = v
                            .trim_matches('"')
                            .split_whitespace()
                            .map(|i| format!("\"{i}\""))
                            .collect();
                        format!("{k} = {x} in [{}]", itens.join(", "))
                    }
                    "contains" => format!("{k} = {} in {x}", como_literal(v)),
                    _ => format!("{k} = {x} {op} {}", como_literal(v)),
                }
            })
            .into_owned();
    }
    for (nome, forma) in [("not_empty", "is not empty"), ("empty", "is empty")] {
        // `empty`, `empty = true` e `empty = ""` (o marcador escrito com valor
        // vazio) são a mesma coisa.
        let re = Regex::new(&format!(r#"{cond}\s*,\s*{nome}(?:\s*=\s*(?:true|"")|\b)"#)).unwrap();
        s = re
            .replace_all(&s, |c: &regex::Captures| {
                n += 1;
                format!("{} = {} {forma}", &c[1], &c[2])
            })
            .into_owned();
    }

    // 2. `template(…)` → bloco.
    let mut out = String::with_capacity(s.len());
    let mut resto = s.as_str();
    while let Some(i) = resto.find("template(") {
        out.push_str(&resto[..i]);
        let depois = &resto[i + "template(".len()..];
        let Some(fim) = fecha_parentese(depois) else {
            out.push_str(&resto[i..]);
            resto = "";
            break;
        };
        let dentro = &depois[..fim];
        let apos = &depois[fim + 1..];
        let attrs = partes(dentro);
        let troca = match attrs.as_slice() {
            [a] if a == "else" => Some("else".to_string()),
            [a] if a.starts_with("if") && a[2..].trim_start().starts_with('=') => {
                Some(format!("if {}", a[2..].trim_start()[1..].trim()))
            }
            [a] if a.starts_with("else_if") => {
                Some(format!("else if {}", a[7..].trim_start()[1..].trim()))
            }
            _ => {
                let fe = attrs.iter().find_map(|a| {
                    a.strip_prefix(":for_each")
                        .map(|r| r.trim_start_matches([' ', '=']).trim().to_string())
                });
                let var = attrs.iter().find_map(|a| {
                    a.strip_prefix("var")
                        .filter(|r| r.trim_start().starts_with('='))
                        .map(|r| r.trim_start_matches([' ', '=']).trim().to_string())
                });
                match (fe, var) {
                    (Some(l), Some(v)) => {
                        let outros: Vec<String> = attrs
                            .iter()
                            .filter(|a| {
                                let eh_var = a
                                    .strip_prefix("var")
                                    .is_some_and(|r| r.trim_start().starts_with('='));
                                !a.starts_with(":for_each") && !eh_var
                            })
                            .map(|a| a.replacen("reorder_key", "key", 1))
                            .collect();
                        if outros.is_empty() {
                            Some(format!("each @{l} as {v}"))
                        } else {
                            Some(format!("each @{l} as {v} ({})", outros.join(", ")))
                        }
                    }
                    _ => None,
                }
            }
        };
        match troca {
            Some(t) => {
                n += 1;
                out.push_str(&t);
            }
            None => {
                out.push_str("template(");
                out.push_str(dentro);
                out.push(')');
            }
        }
        resto = apos;
    }
    out.push_str(resto);
    s = out;

    // 3. `:for_each = x, var = v` num nó → `each = @x as v`.
    let re = re!(r":for_each\s*=\s*([\w.]+)\s*,(\s*)var\s*=\s*(\w+)");
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            n += 1;
            format!("each = @{} as {}", &c[1], &c[3])
        })
        .into_owned();

    // 4. `"{t('chave')}"` sozinho → `t("chave")`; com argumentos também.
    let re = re!(r#""\{t\('([^']*)'((?:,\s*[\w.]+\s*=\s*[\w.@]+)*)\)\}""#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            n += 1;
            let args = c[2]
                .split(',')
                .filter(|a| !a.trim().is_empty())
                .map(|a| {
                    let (k, v) = a.split_once('=').unwrap_or((a, ""));
                    format!(", {} = {}", k.trim(), v.trim())
                })
                .collect::<String>();
            format!("t(\"{}\"{args})", &c[1])
        })
        .into_owned();

    // 5. `on_x = handler:arg` → `on_x = handler(arg)` (fora os do motor).
    let re = re!(r#"(\bon_\w+\s*=\s*)([A-Za-z_]\w*):(@[\w.]+|[\w.-]+)(\s*[,)\n])"#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            if ACOES_DO_MOTOR.contains(&&c[2]) {
                return c[0].to_string();
            }
            n += 1;
            format!("{}{}({}){}", &c[1], &c[2], como_literal(&c[3]), &c[4])
        })
        .into_owned();

    // 6. A mesma coisa entre aspas: `on_x = "remover:{c.id}"` → `remover(@c.id)`,
    //    `on_x = "ir:home"` → `ir("home")`, `"dizer:menu Novo"` → `dizer("menu
    //    Novo")`. Só o sufixo de UMA interpolação inteira ou de um texto sem `{`
    //    nem `@`: `"f:a-{x}"` (texto montado) fica como está.
    let re = re!(r#"(\bon_\w+\s*=\s*)"([A-Za-z_]\w*):(?:\{([A-Za-z_][\w.]*)\}|([^"{}@]+))""#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            if ACOES_DO_MOTOR.contains(&&c[2]) {
                // Fica: entre aspas, o sufixo de um embutido é alvo ou argumento
                // (`"textarea_top:log"`, `"clipboard:k"`), não método — reescrever
                // aqui mudaria o que o app faz. A forma de chamada desses sai em
                // `migrar_gv_com` (regra 7), só para a escrita nua. Ver
                // `embutido_textarea_nao_vira_chamada`.
                return c[0].to_string();
            }
            n += 1;
            let arg = match (c.get(3), c.get(4)) {
                (Some(chave), _) => format!("@{}", chave.as_str()),
                (_, Some(lit)) => como_literal(lit.as_str()),
                _ => unreachable!(),
            };
            format!("{}{}({})", &c[1], &c[2], arg)
        })
        .into_owned();

    (s, n)
}

/// [`migrar_gv`] com o conjunto das chaves que a árvore grava como **bool**: só
/// elas têm o `@x == "true"` trocado pela forma tipada (Frente 1). Sem o
/// conjunto, a troca é só avisada pelo `check`.
pub fn migrar_gv_com(
    src: &str,
    bools: Option<&std::collections::HashSet<String>>,
) -> (String, usize) {
    guardando_comentarios(src, |s| migrar_gv_com_nu(s, bools))
}

fn migrar_gv_com_nu(
    src: &str,
    bools: Option<&std::collections::HashSet<String>>,
) -> (String, usize) {
    let (mut s, mut n) = migrar_gv_nu(src);

    // 7. Frente 6: ação é sempre chamada. `on_x = nome` → `nome()`; os embutidos
    //    vão à forma de chamada deles (`window:minimize` → `window.minimize()`,
    //    `field:nome` → `field("nome")`).
    let re_nua = re!(r"(\bon_\w+\s*=\s*)([A-Za-z_][A-Za-z0-9_.:@]*)(\s*[,)\n])");
    s = re_nua
        .replace_all(&s, |c: &regex::Captures| {
            let nome = &c[2];
            let nova = if nome.contains(':') {
                // Um prefixo que não é do motor (`def:nv_painel:resumo`): o despacho
                // antigo chamava `def` com o resto como UM argumento.
                acao_de_chamada(nome).or_else(|| {
                    // `drawer::toggle:menu` é um endereço com dono: não é chamada.
                    if nome.contains("::") {
                        return None;
                    }
                    let (pre, resto) = nome.split_once(':')?;
                    (!pre.is_empty() && !resto.is_empty() && !resto.contains(['@', '{', '"']))
                        .then(|| format!("{pre}(\"{resto}\")"))
                })
            } else if nome.contains('@')
                || ACOES_DO_MOTOR.contains(&nome.split(['.', ':']).next().unwrap_or(nome))
            {
                None
            } else {
                Some(format!("{nome}()"))
            };
            match nova {
                Some(v) => {
                    n += 1;
                    format!("{}{}{}", &c[1], v, &c[3])
                }
                None => c[0].to_string(),
            }
        })
        .into_owned();
    // 7b. A mesma ação de handler do app escrita entre aspas: `"alternar:@s.id"` →
    //     `alternar(@s.id)`, `"ir:painel"` → `ir("painel")`. Um prefixo do motor
    //     entre aspas (`"audio:play:x"`, `"clipboard:k"`) fica: ali o sufixo é
    //     alvo, e a forma entre aspas continua aceita.
    let re_aspas = re!(r#"(\bon_\w+\s*=\s*)"([A-Za-z_]\w*):(@?[A-Za-z_][\w.]*)"(\s*[,)\n])"#);
    s = re_aspas
        .replace_all(&s, |c: &regex::Captures| {
            let (pre, arg) = (&c[2], &c[3]);
            if ACOES_DO_MOTOR.contains(&pre) {
                return c[0].to_string();
            }
            n += 1;
            let arg = if arg.starts_with('@') {
                arg.to_string()
            } else {
                format!("\"{arg}\"")
            };
            format!("{}{pre}({arg}){}", &c[1], &c[4])
        })
        .into_owned();

    // 8. Frente 1: `@x == "true"` é o bool como texto. Só troca quando a chave é
    //    bool conhecida — senão é texto comparando com texto, e tem razão.
    if let Some(bools) = bools {
        for (de, para) in [
            (r#"([@!]?[\w.]+)\s*==\s*"true""#, "um"),
            (r#"([@!]?[\w.]+)\s*!=\s*"true""#, "nao_um"),
            (r#"([@!]?[\w.]+)\s*==\s*"false""#, "nao_um"),
            (r#"([@!]?[\w.]+)\s*!=\s*"false""#, "um"),
        ] {
            let re = Regex::new(de).unwrap();
            s = re
                .replace_all(&s, |c: &regex::Captures| {
                    let a = &c[1];
                    let Some(chave) = a.strip_prefix('@') else {
                        return c[0].to_string();
                    };
                    if !bools.contains(chave) {
                        return c[0].to_string();
                    }
                    n += 1;
                    match para {
                        "um" => a.to_string(),
                        _ => format!("!{a}"),
                    }
                })
                .into_owned();
        }
    }

    // 9. Frente 10: `class:nome = expr` → `:class.nome = expr`.
    let re = re!(r"(?m)([\s(,])class:([\w\-]+)\s*=\s*([^,)\n]+)");
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            n += 1;
            format!("{}:class.{} = {}", &c[1], &c[2], &c[3])
        })
        .into_owned();

    // 10. Frente 10: a lista de classes. `"a b"` sem interpolação é uma lista.
    let re = re!(r#"(?m)([\s(,])class\s*=\s*"([\w\- ]+)""#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            let itens: Vec<&str> = c[2].split_whitespace().collect();
            if itens.len() < 2 {
                return c[0].to_string();
            }
            n += 1;
            format!("{}class = [{}]", &c[1], itens.join(", "))
        })
        .into_owned();

    // 11. Frente 10: `{chave|padrão}` → `{@chave ?? "padrão"}`.
    let re = re!(r#"\{([\w.\-]+)\|([^{}"'`]+)\}"#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            n += 1;
            // O buraco mora dentro de um texto entre aspas duplas: o padrão vai
            // entre aspas simples (a string de dentro de um `{…}`).
            let p = c[2].trim();
            if p.contains('\'') {
                format!("{{@{} ?? \"{}\"}}", &c[1], p)
            } else {
                format!("{{@{} ?? '{}'}}", &c[1], p)
            }
        })
        .into_owned();

    // 13. Frente 10: par numérico como lista.
    let re = re!(r#"(?m)([\s(,])(size|min_size|max_size|fixed_size)\s*=\s*"(\d+)\s+(\d+)""#);
    s = re
        .replace_all(&s, |c: &regex::Captures| {
            n += 1;
            format!("{}{} = [{}, {}]", &c[1], &c[2], &c[3], &c[4])
        })
        .into_owned();

    // 12/14. Frente 10, ciente da tag: o vínculo antigo `:x = nome` vira `::x =
    //     @nome` (ligação da tabela) ou `x = nome` (fora dela); o atributo com
    //     expressão sem `:` ganha o `:`.
    let (novo, k) = editar_chamadas(&s, sinais_da_frente_10);
    s = novo;
    n += k;

    // 15. Frente 2/9: o trio de campo (`form_control` + `:value` + `on_change =
    //     field:x`) vira o vínculo só.
    let (novo, k) = editar_chamadas(&s, |_, a| colapsa_trio(a));
    s = novo;
    n += k;

    (s, n)
}

/// Os sinais da Frente 10 numa chamada — o que o parser avisa, reescrito:
/// - `:x = nome` (o vínculo antigo, pelo nome) → `::x = @nome` quando `x` é uma
///   ligação do widget (`bindings::is_binding`), senão `x = nome` — o mesmo
///   atributo que o widget sempre leu (o `:` só marcava). `:x = @nome` seria a
///   troca errada: entrega o VALOR da chave onde o widget lia o NOME. Um nome
///   montado (`campo_@v.idx`) fica: não tem forma nova;
/// - `x = expr` (função da linguagem, `!`, `(`, `[`, ou `@` composto) → `:x = expr`,
///   fora das diretivas, do conteúdo posicional e das listas de palavras.
fn sinais_da_frente_10(tag: &str, attrs: &[AttrDeChamada]) -> Edicao {
    let mut trocas = Vec::new();
    for (i, a) in attrs.iter().enumerate() {
        let nome = a.nome.as_str();
        if nome.is_empty() || nome.starts_with("on_") || nome.starts_with("::") {
            continue;
        }
        let v = a.valor.trim();
        if let Some(x) = nome.strip_prefix(':') {
            if x.starts_with("class") || x == "for_each" || v.is_empty() {
                continue;
            }
            let nome_nu = v
                .chars()
                .next()
                .is_some_and(|c| c.is_alphabetic() || c == '_')
                && v.chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'));
            if !nome_nu || v == "true" || v == "false" || v == "null" {
                continue;
            }
            let novo = if crate::bindings::is_binding(tag, x) {
                format!("::{x} = @{v}")
            } else {
                format!("{x} = {v}")
            };
            trocas.push((i, novo));
            continue;
        }
        if crate::gv::DIRECTIVAS_DE_EXPRESSAO.contains(&nome)
            || crate::gv::posicional(tag) == Some(nome)
            || crate::gv::LISTAS_DE_PALAVRAS.contains(&nome)
            || crate::gv::default_de_prop(tag, nome)
            || nome == "class"
        {
            continue;
        }
        let funcao = crate::expr::FUNCOES
            .iter()
            .any(|f| v.strip_prefix(f).is_some_and(|r| r.starts_with('(')));
        let expressao = (funcao || v.starts_with(['@', '!', '(', '[']))
            && !(crate::expr::eh_caminho(v) || v.starts_with("@{"))
            && crate::expr::parse(v).is_ok();
        if expressao {
            trocas.push((i, format!(":{nome} = {v}")));
        }
    }
    (Vec::new(), trocas)
}

/// Um atributo de uma chamada `tag(…)`: onde está no texto e o que diz.
struct AttrDeChamada {
    /// Do primeiro caractere não-branco ao último, no texto inteiro.
    ini: usize,
    fim: usize,
    nome: String,
    valor: String,
}

/// O que fazer com os atributos de uma chamada: os índices a apagar e as trocas
/// de texto `(índice, texto novo do atributo inteiro)`.
type Edicao = (Vec<usize>, Vec<(usize, String)>);

/// Percorre cada `tag(…)` do `.gv` (strings, `"""` e comentários de fora) e
/// aplica `f` à lista de atributos dela. As edições são por intervalo de texto:
/// o que a função não toca sai como estava, inclusive a quebra de linha.
fn editar_chamadas(src: &str, f: impl Fn(&str, &[AttrDeChamada]) -> Edicao) -> (String, usize) {
    guardando_comentarios(src, |s| editar_chamadas_nu(s, &f))
}

fn editar_chamadas_nu(src: &str, f: impl Fn(&str, &[AttrDeChamada]) -> Edicao) -> (String, usize) {
    let cs: Vec<char> = src.chars().collect();
    // (início, fim) em índices de char; trocadas no fim, de trás para a frente.
    let mut trocas: Vec<(usize, usize, String)> = Vec::new();
    // Pilha de chamadas abertas: (posição do `(`, posições das vírgulas de topo).
    let mut pilha: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' {
            let triplo = cs.get(i + 1) == Some(&'"') && cs.get(i + 2) == Some(&'"');
            i += if triplo { 3 } else { 1 };
            while i < cs.len() {
                if triplo {
                    if cs[i] == '"' && cs.get(i + 1) == Some(&'"') && cs.get(i + 2) == Some(&'"') {
                        i += 3;
                        break;
                    }
                } else if cs[i] == '\\' {
                    i += 1;
                } else if cs[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        match c {
            '(' | '[' | '{' => pilha.push((if c == '(' { i } else { usize::MAX }, Vec::new())),
            ')' | ']' | '}' => {
                if let Some((abre, virgulas)) = pilha.pop()
                    && c == ')'
                    && abre != usize::MAX
                {
                    let mut cortes = vec![abre];
                    cortes.extend(virgulas);
                    cortes.push(i);
                    let mut attrs = Vec::new();
                    for w in cortes.windows(2) {
                        let (a, b) = (w[0] + 1, w[1]);
                        let Some(ini) = (a..b).find(|&k| !cs[k].is_whitespace()) else {
                            continue;
                        };
                        let fim = (a..b).rev().find(|&k| !cs[k].is_whitespace()).unwrap() + 1;
                        let texto: String = cs[ini..fim].iter().collect();
                        let (nome, valor) = match texto.split_once('=') {
                            // Com um comentário no meio, o atributo fica como está.
                            Some((n, v)) if !v.starts_with('=') && !texto.contains(OPACO) => {
                                (n.trim().to_string(), v.trim().to_string())
                            }
                            _ => (String::new(), texto.clone()),
                        };
                        attrs.push(AttrDeChamada {
                            ini,
                            fim,
                            nome,
                            valor,
                        });
                    }
                    // A tag: o nome colado antes do `(`.
                    let tag: String = {
                        let mut k = abre;
                        while k > 0 && (cs[k - 1].is_alphanumeric() || cs[k - 1] == '_') {
                            k -= 1;
                        }
                        cs[k..abre].iter().collect()
                    };
                    let (apagar, novos) = f(&tag, &attrs);
                    for (k, t) in novos {
                        trocas.push((attrs[k].ini, attrs[k].fim, t));
                    }
                    for k in apagar {
                        // Apaga o atributo com a vírgula de depois (ou, se for o
                        // último sem vírgula final, com a de antes).
                        let a = &attrs[k];
                        let (ini, fim) = match attrs.get(k + 1) {
                            Some(prox) => (a.ini, prox.ini),
                            None => {
                                let depois = (a.fim..i).find(|&j| cs[j] == ',');
                                match (depois, k.checked_sub(1).map(|p| attrs[p].fim)) {
                                    (Some(v), _) => (
                                        a.ini,
                                        (v + 1..=i)
                                            .find(|&j| !cs[j].is_whitespace() || j == i)
                                            .unwrap_or(v + 1),
                                    ),
                                    (None, Some(ant)) => (ant, a.fim),
                                    (None, None) => (a.ini, a.fim),
                                }
                            }
                        };
                        // O comentário do vizinho não vai junto.
                        let ini = if cs[ini..a.ini].contains(&GUARDADO) {
                            a.ini
                        } else {
                            ini
                        };
                        let fim = (a.fim..fim).find(|&j| cs[j] == GUARDADO).unwrap_or(fim);
                        trocas.push((ini, fim, String::new()));
                    }
                }
            }
            ',' => {
                if let Some((_, v)) = pilha.last_mut() {
                    v.push(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    if trocas.is_empty() {
        return (src.to_string(), 0);
    }
    trocas.sort_by_key(|t| std::cmp::Reverse(t.0));
    let n = trocas.len();
    let mut out = cs;
    for (ini, fim, t) in trocas {
        out.splice(ini..fim, t.chars());
    }
    (out.into_iter().collect(), n)
}

/// A chave de `field("x")`, `field:x` ou `"field:x"`.
fn chave_de_field(v: &str) -> Option<String> {
    let v = v.trim().trim_matches('"');
    if let Some(r) = v.strip_prefix("field:") {
        return Some(r.to_string());
    }
    let r = v.strip_prefix("field(")?.strip_suffix(')')?.trim();
    Some(r.trim_matches('"').to_string())
}

/// O trio de campo: `::value = @x` (ou `:value = x`) com `on_change = field("x")`
/// — o `on_change` repete o que o vínculo já grava, e sai. Um `form_control = x`
/// ao lado sai também, a menos que a validação dele (`rules`, `msg`, `pattern`)
/// esteja em uso: aí o form precisa saber do campo.
fn colapsa_trio(attrs: &[AttrDeChamada]) -> Edicao {
    let mut apagar = Vec::new();
    let mut trocas = Vec::new();
    let vinculo = attrs.iter().enumerate().find_map(|(i, a)| {
        let chave = match a.nome.as_str() {
            "::value" | "::checked" => a.valor.strip_prefix('@')?.to_string(),
            // Só um nome simples: `campo_@v.idx` (montado com o item) não tem forma nova.
            ":value" | ":checked"
                if !a.valor.contains(['@', '{', '"'])
                    && a.valor
                        .chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-')) =>
            {
                a.valor.trim_start_matches('@').to_string()
            }
            _ => return None,
        };
        Some((i, chave))
    });
    let Some((iv, chave)) = vinculo else {
        return (apagar, trocas);
    };
    let Some(ic) = attrs.iter().position(|a| {
        a.nome == "on_change" && chave_de_field(&a.valor).as_deref() == Some(chave.as_str())
    }) else {
        return (apagar, trocas);
    };
    apagar.push(ic);
    if attrs[iv].nome.starts_with(":v") || attrs[iv].nome.starts_with(":c") {
        let attr = attrs[iv].nome.trim_start_matches(':');
        trocas.push((iv, format!("::{attr} = @{chave}")));
    }
    let valida = attrs
        .iter()
        .any(|a| matches!(a.nome.as_str(), "rules" | "msg" | "error_msg" | "pattern"));
    if !valida
        && let Some(ifc) = attrs
            .iter()
            .position(|a| a.nome == "form_control" && a.valor.trim_matches('"') == chave)
    {
        apagar.push(ifc);
    }
    (apagar, trocas)
}

/// O idioma antigo de "a ação é o nome da chave": `checkbox(::checked = @k,
/// on_toggle = k)` sem handler `k` — o despacho gravava o valor na chave `k`, o que
/// o vínculo `::` já faz. Sai, mas só quando nenhum script define `k` (senão é uma
/// ação de verdade, e fica).
fn tira_acao_que_e_a_chave(
    attrs: &[AttrDeChamada],
    funcoes: &std::collections::HashSet<String>,
) -> Edicao {
    let ligadas: Vec<&str> = attrs
        .iter()
        .filter(|a| a.nome.starts_with("::"))
        .filter_map(|a| a.valor.strip_prefix('@'))
        .collect();
    let apagar = attrs
        .iter()
        .enumerate()
        .filter(|(_, a)| a.nome.starts_with("on_"))
        .filter_map(|(i, a)| {
            let k = a.valor.trim().strip_suffix("()")?;
            (ligadas.contains(&k) && !funcoes.contains(k)).then_some(i)
        })
        .collect();
    (apagar, Vec::new())
}

/// Os handlers Luau que são **só** um setter: `function h(v) ctx.k = v end` (o
/// parâmetro pode ter tipo, e o retorno `(): ()`). Devolve `h → k`. Um corpo com
/// qualquer outra linha não entra — ali o handler faz mais do que o vínculo, e a
/// ação fica.
///
/// Vale para `.luau` e para o bloco `script` de um `.gv`: o texto inteiro é
/// varrido, e um `.d.luau` (só tipos) nunca tem corpo de função para casar.
pub(crate) fn setters_puros(fontes: &[String]) -> std::collections::HashMap<String, String> {
    let re = re!(
        r"(?m)^[ \t]*function\s+([A-Za-z_]\w*)\s*\(\s*([A-Za-z_]\w*)\s*(?::\s*[A-Za-z_?]+\s*)?\)\s*(?::\s*\(\s*\))?\s*ctx\.([A-Za-z_]\w*)\s*=\s*([A-Za-z_]\w*)\s*;?\s*end\b"
    );
    let mut out = std::collections::HashMap::new();
    let mut repetidos = std::collections::HashSet::new();
    for src in fontes {
        for c in re.captures_iter(src) {
            if c[2] != c[4] {
                continue;
            }
            let nome = c[1].to_string();
            // Dois `function h` com corpos diferentes (dois scripts): sem certeza
            // de qual roda, nenhum vale.
            if out.get(&nome).is_some_and(|k: &String| k != &c[3]) {
                repetidos.insert(nome.clone());
            }
            out.insert(nome, c[3].to_string());
        }
    }
    for r in repetidos {
        out.remove(&r);
    }
    out
}

/// O trio com handler de nome diferente da chave (o que o [`colapsa_trio`] não
/// alcança): `::value = @email` + `on_change = set_email()` onde `set_email(v)`
/// é só `ctx.email = v`. O handler repete o que o vínculo já grava; a ação sai
/// (e o `form_control = email` também, nas mesmas condições do trio). A função
/// fica no script — o `check` avisa quando ninguém mais a chama.
fn tira_setter_do_vinculo(
    attrs: &[AttrDeChamada],
    setters: &std::collections::HashMap<String, String>,
) -> Edicao {
    let mut apagar = Vec::new();
    if setters.is_empty() {
        return (apagar, Vec::new());
    }
    let ligadas: Vec<&str> = attrs
        .iter()
        .filter(|a| a.nome.starts_with("::"))
        .filter_map(|a| a.valor.trim().strip_prefix('@'))
        .collect();
    let mut chaves_tiradas = Vec::new();
    for (i, a) in attrs.iter().enumerate() {
        if !matches!(
            a.nome.as_str(),
            "on_change" | "on_input" | "on_toggle" | "on_select"
        ) {
            continue;
        }
        let v = a.valor.trim().trim_matches('"');
        let nome = v.strip_suffix("()").unwrap_or(v).trim();
        if let Some(k) = setters.get(nome)
            && ligadas.contains(&k.as_str())
        {
            apagar.push(i);
            chaves_tiradas.push(k.clone());
        }
    }
    let valida = attrs
        .iter()
        .any(|a| matches!(a.nome.as_str(), "rules" | "msg" | "error_msg" | "pattern"));
    if !valida
        && let Some(ifc) = attrs.iter().position(|a| {
            a.nome == "form_control"
                && chaves_tiradas
                    .iter()
                    .any(|k| a.valor.trim_matches('"') == k)
        })
    {
        apagar.push(ifc);
    }
    (apagar, Vec::new())
}

/// Num app com `busy_buttons = true`, o `disabled = @busy_salvar` (ou
/// `@__busy.salvar`) do botão cujo `on_click` é `salvar(…)` é o que o motor já
/// faz: sai. Uma combinação (`@busy_salvar || !@valido`) fica — é a regra do app.
fn tira_disabled_de_busy(
    attrs: &[AttrDeChamada],
    submits: &std::collections::HashSet<String>,
) -> Edicao {
    // Um `button(type = submit)` é ocupado pelo `on_submit` do `form` (Frente 4):
    // vale qualquer handler de submit do arquivo.
    let submit = attrs
        .iter()
        .any(|a| a.nome == "type" && a.valor.trim_matches('"') == "submit");
    if submit {
        let apagar = attrs
            .iter()
            .position(|a| {
                matches!(a.nome.as_str(), "disabled" | ":disabled")
                    && submits.iter().any(|h| {
                        let v = a.valor.trim_matches('"');
                        v == format!("@busy_{h}") || v == format!("@__busy.{h}")
                    })
            })
            .into_iter()
            .collect();
        return (apagar, Vec::new());
    }
    let handler = attrs.iter().find(|a| a.nome == "on_click").map(|a| {
        let v = a.valor.trim_matches('"');
        v.split(['(', ':'])
            .next()
            .unwrap_or(v)
            .rsplit("::")
            .next()
            .unwrap_or(v)
            .trim()
            .to_string()
    });
    let Some(h) = handler.filter(|h| !h.is_empty()) else {
        return (Vec::new(), Vec::new());
    };
    let apagar = attrs
        .iter()
        .position(|a| {
            matches!(a.nome.as_str(), "disabled" | ":disabled")
                && matches!(a.valor.trim_matches('"').trim_start_matches('{').trim_end_matches('}'),
                    v if v == format!("@busy_{h}") || v == format!("@__busy.{h}")
                        || v == format!("busy_{h}") || v == format!("__busy.{h}"))
        })
        .into_iter()
        .collect();
    (apagar, Vec::new())
}

/// A forma de chamada de um embutido escrito à moda antiga: `janela:resize:nw` →
/// `janela.resize("nw")`, `field:nome` → `field("nome")`, `tray:open` →
/// `tray.open()`. `None` quando não é um embutido conhecido (fica como está, e o
/// `check` acusa o handler ausente).
fn acao_de_chamada(nome: &str) -> Option<String> {
    let partes: Vec<&str> = nome.split(':').collect();
    let (pre, resto) = partes.split_first()?;
    if pre.is_empty() || resto.is_empty() || resto.iter().any(|p| p.is_empty()) {
        return None;
    }
    if !ACOES_DO_MOTOR.contains(pre) {
        return None;
    }
    let aspas = |ps: &[&str]| {
        ps.iter()
            .map(|p| format!("\"{p}\""))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Os de argumento (`field:nome`, `clipboard:k`): o que vem depois do `:` é o
    // argumento, não um método.
    if *pre == "field"
        || (!matches!(*pre, "audio" | "video")
            && crate::gv::ACOES_EMBUTIDAS_COM_PREFIXO.contains(pre))
    {
        return Some(format!("{pre}({})", aspas(resto)));
    }
    // Os de método (`window:resize:nw`, `tray:open`).
    let (metodo, args) = resto.split_first()?;
    Some(format!("{pre}.{metodo}({})", aspas(args)))
}

/// [`migrar_gv`] aplicado só aos blocos ` ```gv ` de um Markdown — a
/// documentação de um app (um `AGENTS.md`, um README) anda junto com o código.
/// A prosa fica como está: ela pode estar explicando justamente a forma antiga.
pub fn migrar_markdown(src: &str) -> (String, usize) {
    let mut out = String::with_capacity(src.len());
    let mut n = 0;
    let mut resto = src;
    while let Some(i) = resto.find("```gv\n") {
        let ini = i + "```gv\n".len();
        out.push_str(&resto[..ini]);
        let Some(fim) = resto[ini..].find("```") else {
            out.push_str(&resto[ini..]);
            resto = "";
            break;
        };
        let (bloco, k0) = migrar_style_em_bloco(&resto[ini..ini + fim]);
        let (bloco, k) = migrar_gv_com(&bloco, None);
        n += k0 + k;
        out.push_str(&bloco);
        resto = &resto[ini + fim..];
    }
    out.push_str(resto);
    (out, n)
}

/// O índice do `)` que fecha o `(` já consumido, respeitando aspas e aninhamento.
fn fecha_parentese(s: &str) -> Option<usize> {
    let mut prof = 0i32;
    let mut aspas = false;
    for (i, c) in s.char_indices() {
        match c {
            '"' => aspas = !aspas,
            '(' if !aspas => prof += 1,
            ')' if !aspas => {
                if prof == 0 {
                    return Some(i);
                }
                prof -= 1;
            }
            _ => {}
        }
    }
    None
}

/// Os atributos de uma lista `a = 1, b = "x, y"`, pela vírgula de fora.
fn partes(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut prof = 0i32;
    for c in s.chars() {
        match c {
            '"' => aspas = !aspas,
            '(' | '[' if !aspas => prof += 1,
            ')' | ']' if !aspas => prof -= 1,
            ',' if !aspas && prof == 0 => {
                let t = atual.trim().to_string();
                if !t.is_empty() {
                    out.push(t);
                }
                atual.clear();
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    let t = atual.trim().to_string();
    if !t.is_empty() {
        out.push(t);
    }
    out
}

/// Reescreve as formas depreciadas de um `.gss` (`hidden: true` → `display: none`).
pub fn migrar_gss(src: &str) -> (String, usize) {
    let mut n = 0;
    let re = re!(r"\bhidden\s*:\s*(true|false|1|0)\b");
    let s = re
        .replace_all(src, |c: &regex::Captures| {
            n += 1;
            if matches!(&c[1], "true" | "1") {
                "display: none".to_string()
            } else {
                "display: flex".to_string()
            }
        })
        .into_owned();
    (s, n)
}

/// `--migrate-color`: nas regras cujo seletor é só `.classe` (ou `.classe:estado`)
/// de uma classe usada num `button`/`select`/`comboedit`/`menu`, troca o sentido
/// antigo do `color` (fundo) pelo do CSS. As regras de outras classes não mudam
/// (lá o `color` já era a cor do conteúdo). Uma classe usada nos dois tipos de
/// nó é ambígua: ganha um comentário `TODO glacier-migrate` e fica como está.
pub fn migrar_cor_gss(
    src: &str,
    de_botao: &std::collections::HashSet<String>,
    ambiguas: &std::collections::HashSet<String>,
) -> (String, usize) {
    let re = re!(r"(?m)^(\s*)\.([A-Za-z_][\w-]*)(:[a-z]+)?(\s*)\{([^{}]*)\}");
    let mut n = 0;
    let s = re
        .replace_all(src, |c: &regex::Captures| {
            let (ind, classe, estado, vao, corpo) = (
                &c[1],
                &c[2],
                c.get(3).map_or("", |m| m.as_str()),
                &c[4],
                &c[5],
            );
            // Uma regra ambígua sem cor nenhuma não tem o que revisar.
            if ambiguas.contains(classe) && re!(r"\b(text_)?color\s*:").is_match(corpo) {
                n += 1;
                return format!("{ind}/* TODO glacier-migrate: `.{classe}` é usada em botão e em outro nó — revise o `color` */\n{}", c[0].trim_start_matches(['\n']));
            }
            if !de_botao.contains(classe) || ambiguas.contains(classe) {
                return c[0].to_string();
            }
            n += 1;
            let novo = if estado.is_empty() {
                // `color` (fundo) → `background`; `text_color` (rótulo) → `color`.
                let t = re!(r"\bcolor\s*:").replace_all(corpo, "__FUNDO__:");
                let t = re!(r"\btext_color\s*:").replace_all(&t, "color:");
                t.replace("__FUNDO__:", "background:")
            } else {
                // Num estado, o sentido antigo só lia `background` e `text_color`:
                // um `color` ali era ignorado — e quem o escreveu queria o fundo.
                // Vira `background` (ou sai, se o estado já tem um).
                let t = if re!(r"\bbackground\s*:").is_match(corpo) {
                    re!(r"\bcolor\s*:[^;}]*;?\s*").replace_all(corpo, "").into_owned()
                } else {
                    re!(r"\bcolor\s*:").replace_all(corpo, "__FUNDO__:").into_owned()
                };
                re!(r"\btext_color\s*:")
                    .replace_all(&t, "color:")
                    .replace("__FUNDO__:", "background:")
            };
            // Uma regra sem cor a trocar sai como estava (alinhamento incluído).
            if novo == corpo {
                n -= 1;
                return c[0].to_string();
            }
            format!("{ind}.{classe}{estado}{vao}{{{novo}}}")
        })
        .into_owned();
    (s, n)
}

/// Só a parte de cor do `glacier fmt --migrate-color`, sem reindentar nem
/// tocar em mais nada: os `.gss` da árvore, os `style { … }` dos `.gv` e o
/// `gss_color` do `app`. É o que passou os exemplos do repositório para a cor
/// do CSS (Frente 8) sem um diff de formatação junto.
pub fn migrar_cor_arvore(raiz: &Path, seco: bool) -> std::io::Result<Vec<(PathBuf, usize)>> {
    let gvs: Vec<(PathBuf, String)> = arquivos(raiz, &["gv"])
        .into_iter()
        .map(|p| std::fs::read_to_string(&p).map(|s| (p, s)))
        .collect::<std::io::Result<_>>()?;
    let (botao, outro) = classes_por_tipo(&gvs);
    let ambiguas: std::collections::HashSet<String> = botao.intersection(&outro).cloned().collect();
    let so_botao: std::collections::HashSet<String> =
        botao.difference(&ambiguas).cloned().collect();
    let mut mudados = Vec::new();
    let mut grava = |p: PathBuf, antes: &str, depois: String, k: usize| -> std::io::Result<()> {
        if depois != antes {
            if !seco {
                std::fs::write(&p, &depois)?;
            }
            mudados.push((p, k));
        }
        Ok(())
    };
    for (p, src) in &gvs {
        let (mut novo, mut k) = migrar_cor_gss(src, &so_botao, &ambiguas);
        let (inline, ki) = migrar_cor_inline(&novo);
        novo = inline;
        k += ki;
        let sem = tira_gss_color(&novo);
        if sem != novo {
            novo = sem;
            k += 1;
        }
        grava(p.clone(), src, novo, k)?;
    }
    for p in arquivos(raiz, &["gss"]) {
        let src = std::fs::read_to_string(&p)?;
        let (novo, k) = migrar_cor_gss(&src, &so_botao, &ambiguas);
        grava(p, &src, novo, k)?;
    }
    Ok(mudados)
}

/// A cor **inline** de um `button`/`select`/`comboedit`/`menu` no sentido do CSS:
/// `color = x` (o fundo, no sentido antigo) → `background = x`, e `text_color = y`
/// (o rótulo) → `color = y`. Vale também para as formas `:color`/`:text_color`.
pub fn migrar_cor_inline(src: &str) -> (String, usize) {
    editar_chamadas(src, |tag, attrs| {
        let mut trocas = Vec::new();
        if !crate::stylesheet::TAGS_COM_FUNDO_PROPRIO.contains(&tag) {
            return (Vec::new(), trocas);
        }
        // Quem já escreveu `background` está no sentido novo: não mexe.
        if attrs
            .iter()
            .any(|a| a.nome.trim_start_matches(':') == "background")
        {
            return (Vec::new(), trocas);
        }
        for (i, a) in attrs.iter().enumerate() {
            let dois = if a.nome.starts_with(':') { ":" } else { "" };
            match a.nome.trim_start_matches(':') {
                "color" => trocas.push((i, format!("{dois}background = {}", a.valor))),
                "text_color" => trocas.push((i, format!("{dois}color = {}", a.valor))),
                _ => {}
            }
        }
        (Vec::new(), trocas)
    })
}

/// Tira o `gss_color = legacy|css` de um `.gv` (Frente 8: o CSS é o padrão), com
/// uma vírgula só — a de depois, se houver; senão a de antes — e a linha inteira
/// quando ela fica vazia.
pub(crate) fn tira_gss_color(src: &str) -> String {
    let re = re!(r"\bgss_color\s*=\s*(legacy|css)\b");
    let mut s = src.to_string();
    let mut de = 0;
    while let Some(m) = re.find_at(&s, de) {
        let (mut ini, mut fim) = (m.start(), m.end());
        // Num comentário (`// gss_color = css: …`), é prosa: fica.
        let ini_linha = s[..ini].rfind('\n').map_or(0, |i| i + 1);
        if s[ini_linha..ini].contains("//") || s[ini_linha..ini].trim_start().starts_with('*') {
            de = fim;
            continue;
        }
        let depois = &s[fim..];
        let vazio_depois = depois.len() - depois.trim_start_matches([' ', '\t']).len();
        if depois[vazio_depois..].starts_with(',') {
            fim += vazio_depois + 1;
            let resto = &s[fim..];
            fim += resto.len() - resto.trim_start_matches([' ', '\t']).len();
        } else {
            let antes = &s[..ini];
            let sem_branco = antes.trim_end_matches([' ', '\t', '\n']);
            if sem_branco.ends_with(',') {
                ini = sem_branco.len() - 1;
            }
        }
        // A linha que sobrou só com recuo some inteira.
        let ini_linha = s[..ini].rfind('\n').map_or(0, |i| i + 1);
        let so_recuo = s[ini_linha..ini].trim().is_empty();
        if so_recuo && s[fim..].starts_with('\n') {
            ini = ini_linha;
            fim += 1;
        }
        s.replace_range(ini..fim, "");
    }
    s
}

/// As classes estáticas usadas em nós `button`/`select`/`comboedit`/`menu` e as
/// usadas em qualquer outro nó, de todos os `.gv`.
fn classes_por_tipo(
    gvs: &[(PathBuf, String)],
) -> (
    std::collections::HashSet<String>,
    std::collections::HashSet<String>,
) {
    let re = re!(r#"\b([a-z][a-z_]*)\s*\(([^()]*(?:\([^()]*\)[^()]*)*)\)"#);
    let mut botao = std::collections::HashSet::new();
    let mut outro = std::collections::HashSet::new();
    for (_, src) in gvs {
        for c in re.captures_iter(src) {
            let tag = &c[1];
            let mut args = c[2].to_string();
            // As classes que um builtin aplica num `button`/`menu` de dentro dele
            // (`tabbar(tab_class = aba)`, `dropdownbutton(button_class = x)`) são de
            // botão, mesmo a tag do uso não sendo — e saem da conta do "outro".
            let attr = re!(r#"\b([a-z_]+_class)\s*=\s*(?:"([^"]*)"|([^\s,)"\[=][^\s,)"\[]*))"#);
            let de_botao = |nome: &str| {
                CLASSES_DE_BOTAO_DE_BUILTIN.contains(&nome)
                    || (BUILTINS_DE_ITEM_BOTAO.contains(&tag)
                        && matches!(nome, "item_class" | "selected_class"))
            };
            for a in attr.captures_iter(&c[2]) {
                if de_botao(&a[1]) {
                    let v = a.get(2).or(a.get(3)).map_or("", |m| m.as_str());
                    for nome in v.split_whitespace() {
                        if !nome.contains(['{', '}', '@']) {
                            botao.insert(nome.to_string());
                        }
                    }
                }
            }
            args = attr
                .replace_all(&args, |a: &regex::Captures| {
                    if de_botao(&a[1]) {
                        String::new()
                    } else {
                        a[0].to_string()
                    }
                })
                .into_owned();
            let alvo = if crate::stylesheet::TAGS_COM_FUNDO_PROPRIO.contains(&tag) {
                &mut botao
            } else {
                &mut outro
            };
            for (cl, _) in classes_usadas(&args) {
                alvo.insert(cl);
            }
        }
    }
    (botao, outro)
}

/// Os atributos de classe que um builtin aplica num `button`/`menu` de dentro dele,
/// em qualquer uso (ver [`classes_por_tipo`]).
const CLASSES_DE_BOTAO_DE_BUILTIN: &[&str] = &[
    "tab_class",
    "tab_active_class",
    "step_class",
    "action_class",
    "close_class",
    "button_class",
    "head_class",
];

/// Os builtins cujo `item_class`/`selected_class` pinta um `button` (cada item).
const BUILTINS_DE_ITEM_BOTAO: &[&str] = &["listview", "fontselect", "command"];

// ───────────────────────────── o fmt que reindenta ─────────────────────────────

/// Largura-alvo de uma linha de `.gv`/`.gss` (a convenção do `CLAUDE.md`).
pub const LARGURA: usize = 100;

/// Reindentação de um `.gv` que **não toca em caractere nenhum além do espaço de
/// fim de linha**: um tokenizador de texto, com as strings `"""…"""`, `l"""…"""`
/// e os comentários `//` / `/* */` reconhecidos e atravessados intactos. É assim
/// que o `fmt` reindenta sem perder comentário nenhum (Frente 7 do `TODO.md`):
/// reimprimir a partir da árvore perderia, porque o parser os descarta.
///
/// A regra é a profundidade do aninhamento: `(` abre um nível de atributo, `{`
/// abre um nível de bloco, `)`/`}` fecham. Uma linha dentro de um bloco de string
/// sai byte a byte. Idempotente por construção (o recuo depende só da estrutura).
pub fn reindentar_gv(src: &str) -> String {
    let cs: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut prof: i32 = 0;
    let mut i = 0;
    while i < cs.len() {
        // ── `viewmodel {` sozinho na linha: o corpo é Luau, e o Luau tem o recuo dele ──
        if let Some((corpo_ini, fim)) = abre_viewmodel(&cs, i) {
            let base = " ".repeat(prof.max(0) as usize * 2);
            out.push_str(&base);
            out.push_str("viewmodel {\n");
            let corpo: String = cs[corpo_ini..fim].iter().collect();
            out.push_str(&recuar_corpo_luau(&corpo, &format!("{base}  ")));
            out.push_str(&base);
            out.push('}');
            i = fim + 1;
            // o resto da linha do `}` (nada, normalmente) segue o caminho comum
            let mut resto = String::new();
            while i < cs.len() && cs[i] != '\n' {
                resto.push(cs[i]);
                i += 1;
            }
            out.push_str(resto.trim_end());
            out.push('\n');
            if i < cs.len() {
                i += 1;
            }
            continue;
        }
        // ── uma linha física: `texto` é o cru, `estrutura` só o que aninha ──
        let mut texto = String::new();
        let mut estrutura = String::new();
        while i < cs.len() && cs[i] != '\n' {
            let c = cs[i];
            if c == '"' && cs.get(i + 1) == Some(&'"') && cs.get(i + 2) == Some(&'"') {
                let ini = i;
                let fim = busca_troca(&cs, i + 3).map(|f| f + 3).unwrap_or(cs.len());
                texto.extend(&cs[ini..fim]);
                i = fim;
                continue;
            }
            if c == '"' || c == '\'' {
                let ini = i;
                let q = c;
                let mut j = i + 1;
                while j < cs.len() && cs[j] != q && cs[j] != '\n' {
                    if cs[j] == '\\' {
                        j += 1;
                    }
                    j += 1;
                }
                let fim = (j + 1).min(cs.len());
                texto.extend(&cs[ini..fim]);
                i = fim;
                continue;
            }
            if c == '/' && cs.get(i + 1) == Some(&'/') {
                while i < cs.len() && cs[i] != '\n' {
                    texto.push(cs[i]);
                    i += 1;
                }
                break;
            }
            if c == '/' && cs.get(i + 1) == Some(&'*') {
                let ini = i;
                let fim = busca_bloco_comentario(&cs, i + 2)
                    .map(|f| f + 2)
                    .unwrap_or(cs.len());
                texto.extend(&cs[ini..fim]);
                // A estrutura vê o que havia antes e depois do comentário, e o
                // que ele tinha dentro não conta.
                i = fim;
                continue;
            }
            texto.push(c);
            estrutura.push(c);
            i += 1;
        }
        if i < cs.len() {
            i += 1; // o `\n`
        }
        // ── o recuo: profundidade corrente, menos o que a própria linha fecha ──
        let nu = texto.trim();
        if nu.is_empty() {
            out.push('\n');
            continue;
        }
        let fecha_na_frente = estrutura
            .chars()
            .take_while(|c| c.is_whitespace() || matches!(c, ')' | '}' | ','))
            .filter(|c| matches!(c, ')' | '}'))
            .count() as i32;
        let recuo = (prof - fecha_na_frente).max(0) as usize * 2;
        out.push_str(&" ".repeat(recuo));
        out.push_str(nu);
        out.push('\n');
        let abre = estrutura.chars().filter(|c| matches!(c, '{' | '(')).count() as i32;
        let fecha = estrutura.chars().filter(|c| matches!(c, '}' | ')')).count() as i32;
        prof = (prof + abre - fecha).max(0);
    }
    out
}

/// Na linha que começa em `i`: é um `viewmodel {` sozinho? Devolve onde o corpo começa (logo depois
/// do `\n` da abertura) e onde está o `}` que o fecha.
fn abre_viewmodel(cs: &[char], i: usize) -> Option<(usize, usize)> {
    let fim_linha = cs[i..].iter().position(|c| *c == '\n').map(|p| i + p)?;
    let linha: String = cs[i..fim_linha].iter().collect();
    if linha.trim() != "viewmodel {" {
        return None;
    }
    let chave = i + linha.find('{')?;
    let fim = crate::gv::fim_do_bloco_luau(cs, chave + 1)?;
    Some((fim_linha + 1, fim))
}

/// O corpo Luau de um `viewmodel { … }` com o recuo do bloco: tira a indentação comum que ele já tinha
/// e põe `base` no lugar, mantendo o aninhamento relativo (e o que está dentro de um `[[ … ]]`, byte a
/// byte não, mas o que o autor escreveu em cada linha segue igual além da base).
fn recuar_corpo_luau(corpo: &str, base: &str) -> String {
    let linhas: Vec<&str> = corpo.split('\n').collect();
    // a última "linha" é o recuo do `}` que fecha: não é código
    let linhas = &linhas[..linhas.len().saturating_sub(1)];
    let comum = linhas
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| *c == ' ').count())
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for l in linhas {
        if l.trim().is_empty() {
            out.push('\n');
        } else {
            out.push_str(base);
            out.push_str(l.chars().skip(comum).collect::<String>().trim_end());
            out.push('\n');
        }
    }
    out
}

fn busca_troca(cs: &[char], mut i: usize) -> Option<usize> {
    while i + 2 < cs.len() {
        if cs[i] == '"' && cs[i + 1] == '"' && cs[i + 2] == '"' {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn busca_bloco_comentario(cs: &[char], mut i: usize) -> Option<usize> {
    while i + 1 < cs.len() {
        if cs[i] == '*' && cs[i + 1] == '/' {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Os valores de props `type = action` escritos como palavra solta
/// (`abrir = detalhe`): linha, atributo e palavra. Só a chamada é ação com
/// certeza; a palavra solta é a forma antiga, que o `fmt --migrate` reescreve.
/// Ficam de fora literais (`true`, número), `@chave`, texto entre aspas e o
/// endereço com dono (`drawer::toggle:menu`).
fn acoes_nuas_em_props(
    src: &str,
    props: &std::collections::HashSet<String>,
) -> Vec<(u32, String, String)> {
    let mut out = Vec::new();
    if props.is_empty() {
        return out;
    }
    let re = re!(r"(?:^|[(,\s])([A-Za-z_]\w*)\s*=\s*([A-Za-z_][A-Za-z0-9_]*)\s*(?:[,)]|$)");
    let mut em_prop = false;
    for (n, linha) in src.lines().enumerate() {
        let limpa = crate::handlers::sem_comentario(linha);
        // A declaração `prop(name = x, type = action, default = …)` não é uso.
        if limpa.contains("prop(") {
            em_prop = !limpa.contains(')');
            continue;
        }
        if em_prop {
            em_prop = !limpa.contains(')');
            continue;
        }
        for c in re.captures_iter(&limpa) {
            let (attr, valor) = (&c[1], &c[2]);
            if !props.contains(attr)
                || matches!(valor, "true" | "false" | "null" | "nil")
                || ACOES_DO_MOTOR.contains(&valor)
            {
                continue;
            }
            out.push(((n + 1) as u32, attr.to_string(), valor.to_string()));
        }
    }
    out
}

/// F1.3 do plano de tipagem: `abrir = detalhe` numa prop `type = action` vira
/// `abrir = detalhe()`. Devolve o texto e quantas trocas fez.
pub fn migrar_props_de_acao(
    src: &str,
    props: &std::collections::HashSet<String>,
) -> (String, usize) {
    let nuas = acoes_nuas_em_props(src, props);
    if nuas.is_empty() {
        return (src.to_string(), 0);
    }
    let mut linhas: Vec<String> = src.split('\n').map(str::to_string).collect();
    let mut n = 0;
    for (linha, attr, valor) in &nuas {
        let Some(l) = linhas.get_mut(*linha as usize - 1) else {
            continue;
        };
        let re = regex::Regex::new(&format!(
            r"(\b{}\s*=\s*){}(\s*(?:[,)]|$))",
            regex::escape(attr),
            regex::escape(valor)
        ))
        .expect("regex de prop de ação");
        let novo = re.replace(l, format!("${{1}}{valor}()${{2}}")).into_owned();
        if novo != *l {
            *l = novo;
            n += 1;
        }
    }
    (linhas.join("\n"), n)
}

/// O achado de [`acoes_nuas_em_props`]: hoje aviso, numa versão seguinte erro
/// de parse (a política de estabilidade, `docs/LINGUAGEM.md`).
fn verificar_acao_nua(gvs: &[PathBuf], pan: &Panorama) -> Vec<Achado> {
    let mut out = Vec::new();
    for p in gvs {
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        for (linha, attr, valor) in acoes_nuas_em_props(&src, &pan.props_de_acao) {
            out.push(Achado {
                codigo: "acao-nua",
                correcao: None,
                arquivo: p.display().to_string(),
                linha,
                msg: format!(
                    "`{attr} = {valor}`: `{attr}` é uma prop `type = action` e o valor não é chamada — escreva `{valor}()` (o `glacier fmt --migrate` reescreve); a forma solta vira erro na próxima versão menor"
                ),
            });
        }
    }
    out
}

/// As palavras que uma expressão aceita soltas sem serem chave.
const PALAVRAS_DE_EXPRESSAO: &[&str] = &[
    "true", "false", "null", "nil", "in", "is", "not", "empty", "and", "or",
];

/// Os nomes soltos de uma expressão (`a == b` → `a`, `b`): identificador que não
/// vem depois de `@` nem de `.`, não é chamada (`len(`), literal nem palavra da
/// linguagem, fora de texto entre aspas. Devolve o deslocamento de cada um.
fn nomes_soltos(expr: &str) -> Vec<(usize, String)> {
    let cs: Vec<(usize, char)> = expr.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    let mut aspas: Option<char> = None;
    while i < cs.len() {
        let (pos, c) = cs[i];
        if let Some(q) = aspas {
            if c == q {
                aspas = None;
            }
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            aspas = Some(c);
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            while i < cs.len() && (cs[i].1.is_ascii_alphanumeric() || cs[i].1 == '.') {
                i += 1;
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let ini = i;
            while i < cs.len() && (cs[i].1.is_alphanumeric() || cs[i].1 == '_') {
                i += 1;
            }
            let nome: String = cs[ini..i].iter().map(|(_, c)| c).collect();
            let antes = cs[..ini]
                .iter()
                .rev()
                .map(|(_, c)| *c)
                .find(|c| !c.is_whitespace());
            let depois = cs[i..].iter().map(|(_, c)| *c).find(|c| !c.is_whitespace());
            let ligado = matches!(antes, Some('@' | '.' | '-'))
                || matches!(cs.get(i).map(|x| x.1), Some('-'))
                || depois == Some('(')
                // `t("k", n = @x)`: o `n` é o nome do argumento.
                || (depois == Some('=')
                    && cs[i..].iter().map(|(_, c)| *c).filter(|c| !c.is_whitespace()).nth(1)
                        != Some('='))
                || PALAVRAS_DE_EXPRESSAO.contains(&nome.as_str());
            if !ligado {
                out.push((pos, nome));
            }
            continue;
        }
        i += 1;
    }
    out
}

/// O fim do parêntese que abre em `abre` (o índice do `(`), respeitando aspas.
fn fecha_parentese_em(cs: &[char], abre: usize) -> Option<usize> {
    let mut prof = 0i32;
    let mut aspas: Option<char> = None;
    for (j, c) in cs.iter().enumerate().skip(abre) {
        if let Some(q) = aspas {
            if *c == q {
                aspas = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => aspas = Some(*c),
            '(' => prof += 1,
            ')' => {
                prof -= 1;
                if prof == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

/// F1.4 do plano de tipagem: nome solto numa expressão (`t("k", n = count)`,
/// `if = ativo`, `:text = a ? b : c`) lê a chave do mesmo nome, mas a forma é
/// `@chave` — o nome solto é o da classe, do handler e do enum. Linha e nome.
pub(crate) fn nomes_soltos_em_expressoes(src: &str) -> Vec<(u32, String)> {
    // Comentário fora, mantendo o comprimento das linhas (o deslocamento vira linha).
    let limpo: String = src
        .lines()
        .map(|l| {
            let sem = crate::handlers::sem_comentario(l);
            format!("{sem:<width$}", width = l.len())
        })
        .collect::<Vec<_>>()
        .join("\n");
    let cs: Vec<char> = limpo.chars().collect();
    let linha_de = |i: usize| (cs[..i].iter().filter(|c| **c == '\n').count() + 1) as u32;
    let mut out: Vec<(u32, String)> = Vec::new();
    let acusar = |base: usize, expr: &str, out: &mut Vec<(u32, String)>| {
        for (desloc, nome) in nomes_soltos(expr) {
            let chars_antes = expr[..desloc].chars().count();
            out.push((linha_de(base + chars_antes), nome));
        }
    };
    let eh_ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut i = 0;
    while i < cs.len() {
        let antes = if i == 0 { None } else { Some(cs[i - 1]) };
        let livre = !antes.is_some_and(|c| eh_ident(c) || c == '@' || c == '.');
        // `t(...)`: os argumentos depois da chave.
        if livre
            && cs[i] == 't'
            && cs.get(i + 1) == Some(&'(')
            && let Some(fim) = fecha_parentese_em(&cs, i + 1)
        {
            {
                let dentro: String = cs[i + 2..fim].iter().collect();
                let mut desloc = i + 2;
                for (n, arg) in crate::handlers::split_top(&dentro, ',')
                    .into_iter()
                    .enumerate()
                {
                    let tam = arg.chars().count();
                    if n > 0 {
                        let valor_ini = arg.find('=').map_or(0, |e| e + 1);
                        let valor = &arg[valor_ini..];
                        let base = desloc + arg[..valor_ini].chars().count();
                        acusar(base, valor, &mut out);
                    }
                    desloc += tam + 1;
                }
                i = fim + 1;
                continue;
            }
        }
        // `if = expr` e `:attr = expr` (menos `:class`, onde o nome é classe).
        if livre && (cs[i] == ':' || cs[i] == 'i') {
            let resto: String = cs[i..(i + 64).min(cs.len())].iter().collect();
            let atributo = if let Some(r) = resto.strip_prefix(':') {
                (antes != Some(':')
                    && r.starts_with(|c: char| c.is_alphabetic())
                    && !r.starts_with("class"))
                .then(|| {
                    r.find('=').filter(|e| {
                        r[..*e].trim().chars().all(|c| eh_ident(c) || c == '.')
                            && !r[*e + 1..].starts_with('=')
                    })
                })
                .flatten()
                .map(|e| 1 + e + 1)
            } else if let Some(r) = resto.strip_prefix("if") {
                let t = r.trim_start();
                (t.starts_with('=') && !t.starts_with("==")).then(|| 2 + (r.len() - t.len()) + 1)
            } else {
                None
            };
            if let Some(salto) = atributo {
                let ini = i + resto[..salto].chars().count();
                let valor: Vec<char> = cs[ini..].to_vec();
                let fim = crate::handlers::fim_do_valor(&valor);
                let expr: String = valor[..fim].iter().collect();
                acusar(ini, &expr, &mut out);
                i = ini + fim;
                continue;
            }
        }
        // `if expr {` e `else if expr {` (o bloco).
        if livre
            && cs[i] == 'i'
            && cs.get(i + 1) == Some(&'f')
            && cs.get(i + 2).is_some_and(|c| *c == ' ')
        {
            let ini = i + 3;
            if let Some(abre) = cs[ini..].iter().position(|c| *c == '{' || *c == '\n') {
                if cs[ini + abre] == '{' {
                    let expr: String = cs[ini..ini + abre].iter().collect();
                    acusar(ini, &expr, &mut out);
                }
                i = ini + abre;
                continue;
            }
        }
        i += 1;
    }
    out.sort();
    out.dedup();
    out
}

/// `src` com o Luau do `viewmodel { … }` apagado, nas mesmas linhas.
fn sem_viewmodel_inline(src: &str) -> String {
    let Some(m) = re!(r#"\bviewmodel\s*\{"#).find(src) else {
        return src.to_string();
    };
    let chars: Vec<char> = src.chars().collect();
    let ini = src[..m.end()].chars().count();
    let Some(fim) = crate::gv::fim_do_bloco_luau(&chars, ini) else {
        return src.to_string();
    };
    chars[..ini]
        .iter()
        .chain(chars[ini..fim].iter().filter(|c| **c == '\n'))
        .chain(&chars[fim..])
        .collect()
}

/// O achado de [`nomes_soltos_em_expressoes`].
fn verificar_nome_solto(gvs: &[PathBuf]) -> Vec<Achado> {
    let mut out = Vec::new();
    for p in gvs {
        let Ok(src) = std::fs::read_to_string(p) else {
            continue;
        };
        for (linha, nome) in nomes_soltos_em_expressoes(&sem_viewmodel_inline(&src)) {
            out.push(Achado {
                codigo: "nome-solto",
                correcao: None,
                arquivo: p.display().to_string(),
                linha,
                msg: format!(
                    "`{nome}` solto numa expressão lê a chave `{nome}`: escreva `@{nome}` (nome sem `@` é de classe, handler ou enum)"
                ),
            });
        }
    }
    out
}

/// [`fmt`] de um arquivo `.gv`: reindentação + as trocas de migração.
fn formatar_gv(
    src: &str,
    migrar: bool,
    bools: Option<&std::collections::HashSet<String>>,
) -> (String, usize) {
    let (s, mut n) = if migrar {
        let (blocos, k) = migrar_style_em_bloco(src);
        let (s, n) = migrar_gv_com(&blocos, bools);
        (s, n + k)
    } else {
        (src.to_string(), 0)
    };
    let re = quebrar_linhas_longas(&reindentar_gv(&s));
    if re != s {
        n += 1;
    }
    (re, n)
}

/// A largura a partir da qual o `fmt` põe um atributo por linha (`CLAUDE.md`).
pub const LARGURA_GV: usize = 100;

/// Frente 7: uma linha de `.gv` com mais de [`LARGURA_GV`] colunas cujo primeiro
/// `(` fecha na mesma linha vira um atributo por linha, com vírgula final:
///
/// ```text
/// button("Salvar", class = primario, on_click = salvar(@item.id, true), disabled = @x) {
/// ```
/// →
/// ```text
/// button(
///   "Salvar",
///   class = primario,
///   …
/// ) {
/// ```
///
/// Não toca linha com comentário, nem o que está dentro de `"""…"""`, nem a
/// linha cujo parêntese não fecha nela (já está quebrada à mão). Idempotente: o
/// que sai é curto, e a reindentação o deixa onde está.
pub fn quebrar_linhas_longas(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut em_triplo = false;
    for linha in src.split_inclusive('\n') {
        let triplos = linha.matches("\"\"\"").count();
        let tocavel = !em_triplo && triplos == 0;
        if triplos % 2 == 1 {
            em_triplo = !em_triplo;
        }
        let corpo = linha.trim_end_matches('\n');
        if tocavel
            && corpo.chars().count() > LARGURA_GV
            && let Some(q) = quebra_atributos(corpo)
        {
            out.push_str(&q);
            if linha.ends_with('\n') {
                out.push('\n');
            }
            continue;
        }
        out.push_str(linha);
    }
    out
}

fn quebra_atributos(linha: &str) -> Option<String> {
    let cs: Vec<char> = linha.chars().collect();
    let recuo: String = cs.iter().take_while(|c| **c == ' ').collect();
    // O primeiro `(` de fora de string, o `)` que o fecha e as vírgulas de topo.
    let (mut abre, mut fecha) = (None, None);
    let mut virgulas = Vec::new();
    let mut prof = 0i32;
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        match c {
            '"' | '\'' => {
                let mut j = i + 1;
                while j < cs.len() && cs[j] != c {
                    if cs[j] == '\\' {
                        j += 1;
                    }
                    j += 1;
                }
                if j >= cs.len() {
                    return None;
                }
                i = j;
            }
            '/' if matches!(cs.get(i + 1), Some('/' | '*')) => return None,
            '(' | '[' | '{' => {
                if c == '(' && abre.is_none() {
                    abre = Some(i);
                } else if c == '{' && abre.is_none() {
                    return None; // `row {` sem parênteses: nada a quebrar
                }
                prof += 1;
            }
            ')' | ']' | '}' => {
                prof -= 1;
                if c == ')' && prof == 0 && abre.is_some() && fecha.is_none() {
                    fecha = Some(i);
                    break;
                }
            }
            ',' if prof == 1 && abre.is_some() => virgulas.push(i),
            _ => {}
        }
        i += 1;
    }
    let (abre, fecha) = (abre?, fecha?);
    // Só a chamada de uma TAG (o primeiro nome da linha) se abre: `t(…)`, `len(…)`
    // e afins são expressão, e uma vírgula final dentro de expressão é erro.
    let cabeca_nome: String = cs[..abre].iter().collect::<String>().trim().to_string();
    if cabeca_nome.is_empty()
        || !cabeca_nome
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '.')
        || crate::expr::FUNCOES.contains(&cabeca_nome.as_str())
    {
        return None;
    }
    let mut args = Vec::new();
    let mut ini = abre + 1;
    for v in virgulas.into_iter().chain(std::iter::once(fecha)) {
        let a: String = cs[ini..v].iter().collect::<String>().trim().to_string();
        if !a.is_empty() {
            args.push(a);
        }
        ini = v + 1;
    }
    if args.len() < 2 {
        return None;
    }
    let cabeca: String = cs[..=abre].iter().collect();
    let cauda: String = cs[fecha..].iter().collect();
    // Um comentário (ou uma string) depois do `)`: a linha fica como o autor a deixou.
    if cauda.contains("//") || cauda.contains("/*") || cauda.contains('"') {
        return None;
    }
    let mut q = cabeca.trim_end().to_string();
    for a in args {
        q.push('\n');
        q.push_str(&recuo);
        q.push_str("  ");
        q.push_str(&a);
        q.push(',');
    }
    q.push('\n');
    q.push_str(&recuo);
    q.push_str(cauda.trim_end());
    Some(q)
}

/// `GLACIER_FMT=dir` (o `glacier fmt`): migra e grava (ou, com `--check`, só lista).
pub fn fmt_from_env() -> Option<i32> {
    let raiz = std::env::var(ENV_FMT).ok()?;
    let migrar = std::env::var(ENV_FMT_MIGRATE).is_ok_and(|v| v == "1");
    let cor = std::env::var(ENV_FMT_COLOR).is_ok_and(|v| v == "1");
    let seco = std::env::var(ENV_FMT_DRY).is_ok_and(|v| v == "1");
    Some(match fmt(Path::new(&raiz), migrar, cor, seco) {
        Ok(mudados) => {
            for (p, k) in &mudados {
                println!(
                    "{}: {k} troca(s){}",
                    p.display(),
                    if seco { " (não gravado)" } else { "" }
                );
            }
            println!(
                "{} arquivo(s) {}",
                mudados.len(),
                if seco { "mudariam" } else { "mudados" }
            );
            if seco && !mudados.is_empty() { 1 } else { 0 }
        }
        Err(e) => {
            eprintln!("glacier fmt: {e}");
            2
        }
    })
}

/// O `glacier fmt` de um diretório: devolve os arquivos que mudaram (ou
/// mudariam, com `seco`) e quantas trocas cada um teve. Sempre normaliza o
/// espaço no fim das linhas e a quebra de linha final. Com `migrar`, os blocos
/// ` ```gv ` de um `.md` também são reescritos ([`migrar_markdown`]).
pub fn fmt(
    raiz: &Path,
    migrar: bool,
    cor: bool,
    seco: bool,
) -> std::io::Result<Vec<(PathBuf, usize)>> {
    let mut mudados = Vec::new();
    let gvs: Vec<(PathBuf, String)> = arquivos(raiz, &["gv"])
        .into_iter()
        .map(|p| std::fs::read_to_string(&p).map(|s| (p, s)))
        .collect::<std::io::Result<_>>()?;
    let (botao, outro) = if cor {
        classes_por_tipo(&gvs)
    } else {
        Default::default()
    };
    let ambiguas: std::collections::HashSet<String> = botao.intersection(&outro).cloned().collect();
    let so_botao: std::collections::HashSet<String> =
        botao.difference(&ambiguas).cloned().collect();

    let normaliza = |s: &str| -> String {
        let mut o: String = s
            .lines()
            .map(|l| l.trim_end())
            .collect::<Vec<_>>()
            .join("\n");
        o.push('\n');
        o
    };
    let pan = panorama(raiz).ok();
    let bools = pan.as_ref().map(chaves_bool).unwrap_or_default();
    // Frente 11: o import é local ao arquivo — o `--migrate` acrescenta os que o
    // registro global cobria em silêncio.
    let faltam = if migrar {
        imports_faltando(&gvs, raiz)
    } else {
        Default::default()
    };
    let globais = if migrar {
        marca_styles_globais(&gvs)
    } else {
        Default::default()
    };
    let funcoes: std::collections::HashSet<String> = pan
        .as_ref()
        .map(|p| p.funcoes.iter().map(|f| f.nome.clone()).collect())
        .unwrap_or_default();
    // Handlers que são só `ctx.k = v`: com o vínculo `::` ao lado, saem do `.gv`.
    let setters = if migrar {
        let mut fontes: Vec<String> = arquivos(raiz, &["luau"])
            .into_iter()
            .filter(|p| {
                !p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with(".d.luau"))
            })
            .filter_map(|p| std::fs::read_to_string(p).ok())
            .collect();
        fontes.extend(gvs.iter().map(|(_, s)| s.clone()));
        setters_puros(&fontes)
    } else {
        Default::default()
    };
    // O `busy_buttons` é do `app(...)` — que pode vir depois de um comentário de
    // cabeçalho; nenhum outro `.gv` o declara.
    let ocupado_do_motor = gvs.iter().any(|(p, s)| {
        p.file_name().is_some_and(|n| n == "app.gv")
            && re!(r"(?m)^[^/\n]*busy_buttons\s*=\s*true").is_match(s)
    });
    for (p, src) in &gvs {
        let base = globais.get(p).unwrap_or(src);
        let (mut novo, mut k) = formatar_gv(base, migrar, Some(&bools));
        if globais.contains_key(p) {
            k += 1;
        }
        // F1.3: numa prop `type = action`, a palavra solta vira chamada.
        if migrar && let Some(pan) = &pan {
            let (b, kb) = migrar_props_de_acao(&novo, &pan.props_de_acao);
            novo = b;
            k += kb;
        }
        // O `on_change = chave` ao lado de `::value = @chave`, sem handler: sai.
        if migrar {
            let (b, kb) = editar_chamadas(&novo, |_, a| tira_acao_que_e_a_chave(a, &funcoes));
            novo = b;
            k += kb;
            let (b, kb) = editar_chamadas(&novo, |_, a| tira_setter_do_vinculo(a, &setters));
            novo = b;
            k += kb;
        }
        // Frente 4/9: com o botão ocupado do motor ligado, a trava à mão sai.
        if migrar && ocupado_do_motor {
            let submits: std::collections::HashSet<String> =
                re!(r"on_submit\s*=\s*\x22?([A-Za-z_]\w*)")
                    .captures_iter(&novo)
                    .map(|c| c[1].to_string())
                    .collect();
            let (b, kb) = editar_chamadas(&novo, |_, a| tira_disabled_de_busy(a, &submits));
            novo = b;
            k += kb;
        }
        if let Some(links) = faltam.get(p) {
            novo = insere_imports(&novo, links);
            k += links.len();
        }
        // `app(truthy = …)` saiu da API: a verdade vem sempre do tipo.
        if migrar {
            let (b, kb) = tira_truthy(&novo);
            novo = b;
            k += kb;
        }
        if cor {
            // O `style { … }` de um `.gv` também é `.gss`.
            let (c, kc) = migrar_cor_gss(&novo, &so_botao, &ambiguas);
            novo = c;
            k += kc;
            let (c, kc) = migrar_cor_inline(&novo);
            novo = c;
            k += kc;
            // O CSS é o padrão: o `gss_color` do `app` (`legacy` ou o `css`
            // redundante) sai.
            let sem = tira_gss_color(&novo);
            if sem != novo {
                novo = sem;
                k += 1;
            }
        }
        if migrar {
            let (g, kg) = migrar_gss(&novo);
            novo = g;
            k += kg;
        }
        let novo = normaliza(&novo);
        if novo != *src {
            if !seco {
                std::fs::write(p, &novo)?;
            }
            mudados.push((p.clone(), k));
        }
    }
    for p in arquivos(raiz, &["gss"]) {
        let src = std::fs::read_to_string(&p)?;
        let (mut novo, mut k) = if migrar {
            migrar_gss(&src)
        } else {
            (src.clone(), 0)
        };
        if cor {
            let (c, kc) = migrar_cor_gss(&novo, &so_botao, &ambiguas);
            novo = c;
            k += kc;
        }
        let novo = normaliza(&novo);
        if novo != src {
            if !seco {
                std::fs::write(&p, &novo)?;
            }
            mudados.push((p, k));
        }
    }
    if migrar {
        for p in arquivos(raiz, &["md"]) {
            let src = std::fs::read_to_string(&p)?;
            let (novo, k) = migrar_markdown(&src);
            if novo != src {
                if !seco {
                    std::fs::write(&p, &novo)?;
                }
                mudados.push((p, k));
            }
        }
    }
    Ok(mudados)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leitura_sem_dono_e_acusada_e_as_com_dono_nao() {
        let d = std::env::temp_dir().join(format!("glacier_sem_dono_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let gv = d.join("peca.component.gv");
        std::fs::write(
            &gv,
            r#"component {
  props {
    prop(name = titulo)
  }
  state { aberto = false }
  computed { contagem = @titulo }
  column {
    text("@titulo @aberto @contagem")
    each @titulo as item {
      text("@item.nome")
    }
    Linha(each = @titulo as l, rotulo = @l.nome)
    text("@solta")
    text(t("k", n = contagem_global))
    text("@glacier_window_maximized @__inst")
    text("x", if = @media.portrait && @media.height < 500 || @container.width > 3)
  }
}
"#,
        )
        .unwrap();
        let src = std::fs::read_to_string(&gv).unwrap();
        let lidas: Vec<String> = crate::gv::leituras_sem_dono_em(&src, &gv)
            .unwrap()
            .into_iter()
            .map(|(_, k)| k)
            .collect();
        assert_eq!(lidas, ["solta", "contagem_global"], "{lidas:?}");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn media_check_acusa_faixa_vazia_breakpoint_desconhecido_e_leitura_crua() {
        let d = std::env::temp_dir().join(format!("glacier_media_check_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let gss = d.join("app.gss");
        std::fs::write(
            &gss,
            "@breakpoints { mobile: 0 600; tablet: 600 1024; desktop: 1024; }\n.a { padding: 1; }\n",
        )
        .unwrap();
        let gv = d.join("tela.gv");
        std::fs::write(
            &gv,
            "text(\"x\", if = @media.between(600, 600))\ntext(\"y\", if = @media.is(\"celular\"))\ntext(\"{@media.width}\")\n",
        )
        .unwrap();
        let achados = verificar_media(
            std::slice::from_ref(&gv),
            std::slice::from_ref(&gss),
            &[],
            vec!["mobile".into(), "tablet".into(), "desktop".into()],
        );
        assert!(
            achados.iter().any(|a| a.msg.contains("é vazia")),
            "{achados:?}"
        );
        assert!(
            achados
                .iter()
                .any(|a| a.msg.contains("breakpoint 'celular'")),
            "{achados:?}"
        );
        assert!(
            achados
                .iter()
                .any(|a| a.msg.contains("reavalia a cada resize")),
            "{achados:?}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn container_tem_as_regras_do_media_sem_reservar_o_nome() {
        let d = std::env::temp_dir().join(format!("glacier_cont_check_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (gv, gss, lu) = (d.join("tela.gv"), d.join("app.gss"), d.join("a.luau"));
        std::fs::write(&gss, "@container (breakpoint: celular) { .a { size: 1; } }").unwrap();
        let acha = |src: &str, luau: &str| -> Vec<(usize, String)> {
            std::fs::write(&gv, src).unwrap();
            std::fs::write(&lu, luau).unwrap();
            let lus = std::slice::from_ref(&lu);
            verificar_media(std::slice::from_ref(&gv), &[], lus, vec![])
                .into_iter()
                .map(|a| (a.linha as usize, a.msg))
                .collect()
        };
        let errada = "style { .p { container: true; } }\n\
                      text(\"a\", if = @container.largura < 3)\n\
                      text(\"b\", if = @container.platform == \"web\")\n\
                      text(\"c\", if = @container.between(3, 3))\n\
                      text(\"d\", if = @container.is(\"celular\"))\n\
                      if @container.width < 300 {\n textinput(placeholder = \"x\")\n}\n\
                      text(\"{@container.width}\")\n";
        let mut linhas: Vec<_> = acha(errada, "").into_iter().map(|a| a.0).collect();
        linhas.sort();
        assert_eq!(linhas, [2, 3, 4, 5, 7, 9]);
        let certa = "text(\"a\", if = @container.width < 300)\n// @container.largura\n";
        assert_eq!(acha(certa, ""), []);
        // O nome é do app: item de `each`, prop, ou chave gravada pelo script.
        let item =
            "each @docker as container {\n text(@container.nome)\n text(@container.width)\n}";
        assert_eq!(acha(item, ""), []);
        assert_eq!(acha("text(@container.nome)", "ctx.container = x"), []);
        let folha = verificar_media(&[], std::slice::from_ref(&gss), &[], vec![]);
        assert!(folha[0].msg.contains("breakpoint 'celular'"), "{folha:?}");
        std::fs::remove_dir_all(&d).ok();
    }

    /// Os dois avisos que o plano pedia e faltavam: a chave de contexto chamada
    /// `media` (o prefixo é reservado) e o campo de texto sem vínculo dentro de um
    /// ramo que depende do viewport. Os casos negativos são a metade que importa —
    /// um `style { @media (…) }` é CSS, não template, e um campo ligado sobrevive
    /// à troca de ramo.
    #[test]
    fn media_check_acusa_media_reservado_e_campo_solto_em_ramo() {
        let d = std::env::temp_dir().join(format!("glacier_media_reserva_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let gss = d.join("app.gss");
        std::fs::write(&gss, "@breakpoints { mobile: 0 600; desktop: 600; }\n").unwrap();
        let gv = d.join("tela.gv");
        std::fs::write(
            &gv,
            r#"screen(tela) {
  resources {
    script """
      function init() ctx.media = "x" end
    """
    style {
      @media (max-width: 600) { .tela { padding: 4; } }
    }
  }
  if @media.is("mobile") {
    textinput(placeholder = "nome")
    textinput(::value = @apelido, placeholder = "apelido")
  }
  textinput(placeholder = "fora", if = @media.width < 700)
  text("largura", if = @media)
  text("{media}")
  text("@media.largura")
}
"#,
        )
        .unwrap();
        let luau = d.join("modulo.luau");
        std::fs::write(
            &luau,
            "--!strict\nlocal p = {}\nfunction p.guardar(ctx: any) ctx.media = \"x\" end\nreturn p\n",
        )
        .unwrap();
        let achados = verificar_media(
            std::slice::from_ref(&gv),
            std::slice::from_ref(&gss),
            &[d.join("modulo.luau")],
            vec!["mobile".into(), "desktop".into()],
        );
        let msgs: Vec<&str> = achados.iter().map(|a| a.msg.as_str()).collect();

        assert!(msgs.iter().any(|m| m.contains("ctx.media")), "{msgs:?}");
        assert!(msgs.iter().any(|m| m.contains("`{media}`")), "{msgs:?}");
        assert!(
            msgs.iter().any(|m| m.contains("@media.largura")),
            "{msgs:?}"
        );

        // Dois campos soltos: o do ramo e o da forma curta. O ligado por `::value`
        // não é achado nenhum.
        let soltos = msgs.iter().filter(|m| m.contains("sem vínculo")).count();
        assert_eq!(soltos, 2, "{msgs:?}");

        // O módulo `.luau` separado grava no mesmo `ctx` que o markup lê.
        assert!(
            achados
                .iter()
                .any(|a| a.arquivo.ends_with("modulo.luau") && a.msg.contains("ctx.media")),
            "{msgs:?}"
        );

        // O `@media (max-width: 600)` do `style` embutido é a at-rule do CSS. Se a
        // varredura não encobrir o bloco, ele entra aqui — e o aviso cai na linha
        // errada, que é o pior tipo de falso positivo: ensina a desconfiar do check.
        let src = std::fs::read_to_string(&gv).unwrap();
        let linha_do_bare = |a: &Achado| a.msg.contains("renomeie a chave de contexto");
        let bare: Vec<&Achado> = achados.iter().filter(|a| linha_do_bare(a)).collect();
        assert_eq!(bare.len(), 1, "{msgs:?}");
        assert_eq!(
            bare[0].linha,
            linha_de(&src, src.find("if = @media)").unwrap()),
            "o aviso de `media` reservado tem de apontar o markup, não o CSS"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// Comentário não é uso. Caso vindo do rustploy-gui em 2026-12-18: um
    /// `// … (ver @media)` num `.gv` gerava achado, e com `--strict` isso reprova a
    /// porta de CI por um comentário — exatamente o que se queria evitar.
    #[test]
    fn media_check_nao_acusa_o_prefixo_em_comentario() {
        let d =
            std::env::temp_dir().join(format!("glacier_media_comentario_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let gss = d.join("app.gss");
        std::fs::write(&gss, "@breakpoints { mobile: 0 600; desktop: 600; }\n").unwrap();
        let gv = d.join("tela.gv");
        std::fs::write(
            &gv,
            "// Janela estreita: as seções viram abas (ver @media).\n\
             /* @media (breakpoint: velho) { .a { padding: 1; } } */\n\
             component {\n  \
             // url com barra dupla não é comentário, e engolir a aspa de fechamento\n  \
             // silenciaria tudo o que viesse depois neste arquivo.\n  \
             button(\"abrir\", on_click = \"https://exemplo.com\")\n  \
             text(\"largura\", if = @media)\n}\n",
        )
        .unwrap();
        let achados = verificar_media(
            std::slice::from_ref(&gv),
            std::slice::from_ref(&gss),
            &[],
            vec!["mobile".into(), "desktop".into()],
        );
        let msgs: Vec<&str> = achados.iter().map(|a| a.msg.as_str()).collect();
        // Os dois comentários calam; o `@media` de verdade, não.
        assert_eq!(
            achados
                .iter()
                .filter(|a| a.msg.contains("renomeie a chave de contexto"))
                .count(),
            1,
            "{msgs:?}"
        );
        assert_eq!(
            achados
                .iter()
                .find(|a| a.msg.contains("renomeie a chave de contexto"))
                .unwrap()
                .linha,
            7,
            "o único achado tem de ser o `if = @media`, na linha 7: {msgs:?}"
        );
        assert!(
            !msgs.iter().any(|m| m.contains("velho")),
            "breakpoint citado em comentário de bloco não é achado: {msgs:?}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    /// Sem `@breakpoints` declarado o motor cai nos três padrões
    /// (`breakpoints_ativas` → `breakpoints_padrao`), então `@media.is("mobile")` é
    /// escrito correta e não achado. Era falso positivo em qualquer app que não
    /// declara a folha — revelado pelo gate do rustploy-gui, que não tem
    /// `@breakpoints` algum.
    #[test]
    fn media_check_nao_acusa_os_breakpoints_padrao_sem_folha() {
        let d = std::env::temp_dir().join(format!("glacier_media_padrao_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let gss = d.join("app.gss");
        std::fs::write(&gss, ".a { padding: 1; }\n").unwrap();
        let gv = d.join("tela.gv");
        std::fs::write(
            &gv,
            "if @media.is(\"mobile\") { text(\"a\") }\nelse if @media.is(\"tablet\") { text(\"b\") }\nelse { text(\"c\") }\nif @media.is(\"celular\") { text(\"d\") }\n",
        )
        .unwrap();
        let achados = verificar_media(
            std::slice::from_ref(&gv),
            std::slice::from_ref(&gss),
            &[],
            vec![],
        );
        let msgs: Vec<&str> = achados.iter().map(|a| a.msg.as_str()).collect();
        for padrao in ["mobile", "tablet", "desktop"] {
            assert!(
                !msgs.iter().any(|m| m.contains(padrao)),
                "o padrão `{padrao}` sem `@breakpoints` não é achado: {msgs:?}"
            );
        }
        assert!(
            msgs.iter().any(|m| m.contains("celular")),
            "nome que não existe nem na folha nem nos padrões continua acusado: {msgs:?}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn comparadores_viram_expressao() {
        let (s, n) = migrar_gv(
            r#"text("a", if = @x, equals = admin)
text("b", if = @x, not_equals = "")
text("c", if = @view, one_of = "a b")
text("d", if = @l, empty)
text("e", else_if = @t, equals = logs)
text("f", if = @m, empty = "", class = x)"#,
        );
        assert_eq!(n, 6);
        assert!(s.contains("if = @m is empty, class = x"), "{s}");
        assert!(s.contains(r#"if = @x == "admin""#), "{s}");
        assert!(s.contains(r#"if = @x != """#), "{s}");
        assert!(s.contains(r#"if = @view in ["a", "b"]"#), "{s}");
        assert!(s.contains("if = @l is empty"), "{s}");
        assert!(s.contains(r#"else_if = @t == "logs""#), "{s}");
    }

    #[test]
    fn template_vira_bloco() {
        let (s, _) = migrar_gv(
            "template(if = @a == \"x\") {\n  text(\"1\")\n}\ntemplate(else) {\n  text(\"2\")\n}\ntemplate(:for_each = l, var = v, reorder_key = id) {\n  text(\"@v\")\n}\n",
        );
        assert!(s.starts_with("if @a == \"x\" {"), "{s}");
        assert!(s.contains("\nelse {"), "{s}");
        assert!(s.contains("each @l as v (key = id) {"), "{s}");
    }

    #[test]
    fn for_each_i18n_e_acoes() {
        let (s, _) = migrar_gv(
            r#"Row(:for_each = itens, var = s, title = @s.name)
text("{t('comum.ok')}")
text("{t('svc.nome', nome=nome)}")
button("x", on_click = abrir:@id, on_change = field:nome)
button("y", on_click = window:drag)"#,
        );
        assert!(s.contains("each = @itens as s"), "{s}");
        assert!(s.contains(r#"text(t("comum.ok"))"#), "{s}");
        assert!(s.contains(r#"t("svc.nome", nome = nome)"#), "{s}");
        assert!(s.contains("on_click = abrir(@id)"), "{s}");
        assert!(
            s.contains("on_change = field:nome"),
            "o prefixo do motor fica: {s}"
        );
        assert!(s.contains("on_click = window:drag"), "{s}");
    }

    #[test]
    fn one_of_com_chave_vira_in_da_chave() {
        let (s, n) = migrar_gv("button(\"x\", if = @view, one_of = @target, on_click = ir)\n");
        assert_eq!(n, 1);
        assert!(s.contains("if = @view in @target,"), "{s}");
        let (s, _) = migrar_gv("text(\"x\", if = @aba, one_of = \"a b\")\n");
        assert!(s.contains(r#"if = @aba in ["a", "b"]"#), "{s}");
    }

    #[test]
    fn chave_entre_aspas_vira_a_chave() {
        let (s, _) = migrar_gv("button(\"x\", if = @aba, equals = \"@tab.id\", on_click = ir)\n");
        assert!(s.contains("if = @aba == @tab.id,"), "{s}");
        let (s, _) = migrar_gv("text(\"x\", if = @aba, not_equals = \"{tab.id}\")\n");
        assert!(s.contains("if = @aba != @tab.id"), "{s}");
    }

    #[test]
    fn embutido_textarea_nao_vira_chamada() {
        let src = "button(\"↓\", on_click = textarea_end:log)\nbutton(\"↑\", on_click = \"textarea_top:log\")\n";
        let (s, n) = migrar_gv(src);
        assert_eq!(n, 0, "{s}");
        assert_eq!(s, src);
    }

    #[test]
    fn acao_entre_aspas_vira_chamada() {
        let src = "button(\"x\", on_click = \"remover:{c.id}\")\nbutton(\"y\", on_click = \"ir:home\")\nbutton(\"z\", on_click = \"clipboard:k\")\nbutton(\"w\", on_click = \"f:a-{x}\")\n";
        let (s, n) = migrar_gv(src);
        assert_eq!(n, 2, "{s}");
        assert!(s.contains("on_click = remover(@c.id)"), "{s}");
        assert!(s.contains("on_click = ir(\"home\")"), "{s}");
        assert!(
            s.contains("on_click = \"clipboard:k\""),
            "embutido do motor fica: {s}"
        );
        assert!(
            s.contains("on_click = \"f:a-{x}\""),
            "texto montado fica: {s}"
        );
        assert_eq!(migrar_gv(&s).1, 0, "idempotente");
        let (t, _) = migrar_gv("menuitem(label = A, on_click = \"dizer:menu Novo\")\n");
        assert!(t.contains("on_click = dizer(\"menu Novo\")"), "{t}");
    }

    #[test]
    fn migracao_e_idempotente() {
        let src = "text(\"a\", if = @x, equals = y)\n";
        let (uma, _) = migrar_gv(src);
        let (duas, n) = migrar_gv(&uma);
        assert_eq!(uma, duas);
        assert_eq!(n, 0);
    }

    #[test]
    fn markdown_so_migra_os_blocos_gv() {
        let md = "Antes: `if = @x, equals = y` era a forma.\n\n```gv\ntext(\"a\", if = @x, equals = y)\n```\n";
        let (s, n) = migrar_markdown(md);
        assert_eq!(n, 1);
        assert!(
            s.contains("Antes: `if = @x, equals = y`"),
            "a prosa fica: {s}"
        );
        assert!(s.contains("text(\"a\", if = @x == \"y\")"), "{s}");
    }

    #[test]
    fn fmt_migra_os_blocos_gv_de_um_markdown() {
        let d = std::env::temp_dir().join("glacier_fmt_markdown");
        std::fs::create_dir_all(&d).unwrap();
        let md = d.join("AGENTS.md");
        std::fs::write(
            &md,
            "Prosa `equals = y` fica.\n\n```gv\ntext(\"a\", if = @x, equals = y)\n```\n",
        )
        .unwrap();
        let mudados = fmt(&d, true, false, false).unwrap();
        assert!(
            mudados.iter().any(|(p, k)| p == &md && *k == 1),
            "{mudados:?}"
        );
        let s = std::fs::read_to_string(&md).unwrap();
        assert!(s.contains("Prosa `equals = y` fica."), "{s}");
        assert!(s.contains("if = @x == \"y\""), "{s}");
    }

    #[test]
    fn hidden_vira_display() {
        let (s, n) = migrar_gss(".a { hidden: true; }\n.b { hidden: false; }");
        assert_eq!(n, 2);
        assert!(
            s.contains("display: none") && s.contains("display: flex"),
            "{s}"
        );
    }

    #[test]
    fn cor_de_botao_troca_de_sentido() {
        let botao: std::collections::HashSet<String> = ["btn".to_string()].into();
        let (s, _) = migrar_cor_gss(
            ".btn { color: #111; text_color: #fff; }\n.btn:hover { background: #222; text_color: #000; }\n.rotulo { color: #333; }",
            &botao,
            &Default::default(),
        );
        assert!(s.contains(".btn { background: #111; color: #fff; }"), "{s}");
        assert!(
            s.contains(".btn:hover { background: #222; color: #000; }"),
            "{s}"
        );
        assert!(s.contains(".rotulo { color: #333; }"), "{s}");
        // O `color` de um estado era ignorado no sentido antigo: vira o fundo.
        let (s, _) = migrar_cor_gss(
            ".btn:hover { color: #444; text_color: #fff; }\n.btn:active { background: #1; color: #2; }",
            &botao,
            &Default::default(),
        );
        assert!(
            s.contains(".btn:hover { background: #444; color: #fff; }"),
            "{s}"
        );
        assert!(s.contains(".btn:active { background: #1; }"), "{s}");
    }

    #[test]
    fn classes_usadas_e_definidas() {
        let u =
            classes_usadas(r#"column(class = "a b--{@x} {@y}", class:c--on = @z) text(class = d)"#);
        let nomes: Vec<&str> = u.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(nomes, ["a", "d", "c--on"]);
        let p = classes_usadas("drawer(panel_class = gaveta, item_class = \"linha {x}\")");
        let pn: Vec<&str> = p.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(pn, ["gaveta", "linha"]);
        let d = classes_definidas(
            ".a { x: 1; }\n/* .nao */\n.b > .c:hover { y: 2; }\n@media (max-width: 1) { .e { z: 1; } }",
        );
        let nomes: Vec<&str> = d.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(nomes, ["a", "b", "c", "e"]);
    }

    #[test]
    fn classes_dos_dialogos_do_motor_contam_como_usadas() {
        let raiz =
            std::env::temp_dir().join(format!("glacier_check_dialogo_{}", std::process::id()));
        std::fs::create_dir_all(&raiz).unwrap();
        std::fs::write(
            raiz.join("tela.gv"),
            "screen {\n  text(\"oi\", class = usada)\n}\n",
        )
        .unwrap();
        std::fs::write(
            raiz.join("app.gss"),
            ".usada { size: 1; }\n.dialog { width: 2; }\n.dialog__title { size: 3; }\n.sobra { size: 4; }\n",
        )
        .unwrap();
        let msgs: Vec<String> = check(&raiz, false)
            .unwrap()
            .into_iter()
            .map(|a| a.msg)
            .collect();
        assert!(msgs.iter().any(|m| m.contains("`sobra`")), "{msgs:?}");
        assert!(!msgs.iter().any(|m| m.contains("`dialog")), "{msgs:?}");
    }
}

// ─────────────────── testes das Frentes 6, 7, 10 e 11 ───────────────────
//
// Escrita junto com o código e **não executada nesta entrega**: rodar com
// `make test` (ou `cargo test --lib ferramentas`) antes de publicar. Ver o
// registro no `TODO.md`.
#[cfg(test)]
mod testes_frentes {
    use super::*;

    fn m(src: &str) -> (String, usize) {
        migrar_gv_com(src, None)
    }

    /// Um projeto com os arquivos dados, conferido e apagado.
    fn achados_de(nome: &str, arquivos: &[(&str, &str)]) -> Vec<Achado> {
        let d = std::env::temp_dir().join(format!("glacier_check_{nome}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for (a, texto) in arquivos {
            std::fs::write(d.join(a), texto).unwrap();
        }
        let r = check(&d, false).unwrap();
        std::fs::remove_dir_all(&d).ok();
        r
    }

    #[test]
    fn a_correcao_resolve_o_achado_e_so_uma_por_linha() {
        let src = "component {\n  row {\n    button(\"Olá é\", on_click = salvar) button(\"b\", on_click = sair)\n    text(\"fim\")\n  }\n}\n";
        let achados = achados_de("correcao", &[("a.gv", src)]);
        let com: Vec<&Correcao> = achados.iter().filter_map(|a| a.correcao.as_ref()).collect();
        assert_eq!(com.len(), 1, "{achados:#?}");
        let c = com[0];
        let novo = format!("{}{}{}", &src[..c.inicio], c.texto, &src[c.fim..]);
        assert!(novo.contains("on_click = salvar()"), "{novo}");
        assert!(novo.contains("on_click = sair()"), "{novo}");
        assert!(crate::gv::formas_depreciadas(&novo).unwrap().is_empty());
    }

    #[test]
    fn sem_troca_mecanica_nao_ha_correcao() {
        let achados = achados_de(
            "palpite",
            &[
                ("a.gv", "component {\n  text(\"x\", class = titlo)\n}\n"),
                ("a.gss", ".titulo { size: 12; }\n"),
            ],
        );
        let a = achados.iter().find(|a| a.codigo == "classe-indefinida");
        assert_eq!(a.unwrap().correcao, None, "{achados:#?}");
    }

    #[test]
    fn o_json_tem_os_campos_prometidos() {
        let a = Achado {
            arquivo: "a.gv".into(),
            linha: 3,
            msg: "m \"x\"".into(),
            codigo: "forma-depreciada",
            correcao: Some(Correcao {
                inicio: 1,
                fim: 2,
                texto: "()".into(),
            }),
        };
        assert_eq!(
            a.json(),
            serde_json::json!({
                "arquivo": "a.gv", "linha": 3, "codigo": "forma-depreciada",
                "gravidade": "aviso", "msg": "m \"x\"",
                "correcao": { "inicio": 1, "fim": 2, "texto": "()" },
            })
        );
        let sem = Achado {
            codigo: "sintaxe",
            ..Default::default()
        }
        .json();
        assert_eq!(sem["gravidade"], "erro");
        assert!(sem.get("correcao").is_none());
    }

    #[test]
    fn acao_nua_vira_chamada() {
        let (s, n) = m(r#"button("S", on_click = salvar)
button("E", on_click = exportar(@item.key, true))"#);
        assert!(s.contains("on_click = salvar()"), "{s}");
        assert!(s.contains("on_click = exportar(@item.key, true)"), "{s}");
        assert!(n >= 1, "{n}");
    }

    #[test]
    fn embutidos_vao_a_forma_de_chamada() {
        let (s, _) = m(r#"button("_", on_click = window:minimize)
button("↖", on_click = window:resize:nw)
textinput(on_change = field:nome)
item(on_click = tray:open)"#);
        assert!(s.contains("on_click = window.minimize()"), "{s}");
        assert!(s.contains(r#"on_click = window.resize("nw")"#), "{s}");
        assert!(s.contains(r#"on_change = field("nome")"#), "{s}");
        assert!(s.contains("on_click = tray.open()"), "{s}");
    }

    #[test]
    fn a_vinculacao_de_campo_vira_dois_pontos() {
        let (s, n) = m(r#"textinput(:value = nome, on_change = field:nome)"#);
        assert!(s.contains("::value = @nome"), "{s}");
        assert!(n >= 1, "{n}");
    }

    #[test]
    fn classe_condicional_e_lista() {
        let (s, _) = m(r#"row(class:ativa = @v == @a, class = "btn btn--lg")"#);
        assert!(s.contains(":class.ativa = @v == @a"), "{s}");
        assert!(s.contains("class = [btn, btn--lg]"), "{s}");
    }

    #[test]
    fn padrao_de_barra_vira_coalescencia() {
        // Dentro de um texto entre aspas duplas, o padrão vai entre aspas simples
        // (aspas duplas fechariam a string de fora).
        let (s, _) = m(r#"text("total: {n|zero}")"#);
        assert!(s.contains(r#"{@n ?? 'zero'}"#), "{s}");
    }

    #[test]
    fn expressao_de_uma_via_ganha_o_dois_pontos() {
        let (s, n) = m(r#"button("S", disabled = @a && @b)"#);
        assert!(s.contains(":disabled = @a && @b"), "{s}");
        assert!(n >= 1, "{n}");
        // Uma chave sozinha não é "expressão composta": fica como está.
        let (t, k) = m(r#"button("S", disabled = @ocupado)"#);
        assert!(t.contains("disabled = @ocupado"), "{t}");
        assert_eq!(k, 0, "{t}");
    }

    #[test]
    fn so_troca_bool_conhecido() {
        let src = r#"text("a", if = @ativo == "true")
text("b", if = @resposta == "true")"#;
        // Sem o conjunto de bools da árvore, nada é reescrito (só o `check` avisa).
        let (s, _) = migrar_gv(src);
        assert!(s.contains(r#"@ativo == "true""#), "{s}");
        let bools: std::collections::HashSet<String> = ["ativo".to_string()].into_iter().collect();
        let (t, n) = migrar_gv_com(src, Some(&bools));
        assert!(t.contains("if = @ativo"), "{t}");
        assert!(t.contains(r#"@resposta == "true""#), "{t}");
        assert!(n >= 1, "{n}");
        // O contrário também.
        let (u, _) = migrar_gv_com(r#"text(if = @ativo != "true")"#, Some(&bools));
        assert!(u.contains("if = !@ativo"), "{u}");
    }

    #[test]
    fn migracao_nova_e_idempotente() {
        let src = r#"row(class:ativa = @v, class = "a b") {
  textinput(:value = nome, on_change = field:nome, disabled = @x || @y)
  button("S", on_click = salvar)
}"#;
        let (um, _) = m(src);
        let (dois, k) = m(&um);
        assert_eq!(
            um, dois,
            "segunda passada mudou o texto:\n{um}\n---\n{dois}"
        );
        assert_eq!(k, 0);
    }

    #[test]
    fn reindentar_nao_perde_comentario_nem_string() {
        let baguncado = "app(id = x) {\n\tscreen(s) {\n\t\t\ttext(\"oi\")  // ola\n\t\tscript \"\"\"\n  local  a   = 1\n\t\t\"\"\"\n}\n}\n";
        let s = reindentar_gv(baguncado);
        assert!(s.contains("// ola"), "{s}");
        // O corpo do `script` sai byte a byte: `local  a   = 1` com os espaços dele.
        assert!(s.contains("local  a   = 1"), "{s}");
        assert!(s.contains("  screen(s) {"), "{s}");
        // O espaço antes do comentário é do autor (alinhamento): fica como está.
        assert!(s.contains("    text(\"oi\")  // ola"), "{s}");
        // Nem uma vírgula dentro de string muda o aninhamento.
        let t = reindentar_gv("row {\ntext(\"a, b ) ( c\")\ntext(\"fim\")\n}\n");
        assert!(t.contains("  text(\"a, b ) ( c\")"), "{t}");
    }

    /// Frente 7: o `fmt` sobre todo `.gv` do repositório — idempotente, sem perder
    /// comentário, e com o mesmo resultado dessugarado (a menos de espaço em branco,
    /// porque quebrar uma linha muda onde o XML quebra também).
    #[test]
    fn fmt_preserva_o_recuo_do_luau_no_viewmodel() {
        // Corpo achatado (como saiu de um `fmt` antigo): o recuo relativo que ele tem é o que vale.
        let src = "component {\n  viewmodel {\n  local function f()\n    return 1\n  end\n\n  return {\n    state = { a = 1 },\n  }\n  }\n  column {\n  text(\"x\")\n  }\n}\n";
        let out = reindentar_gv(src);
        assert_eq!(
            out,
            "component {\n  viewmodel {\n    local function f()\n      return 1\n    end\n\n    return {\n      state = { a = 1 },\n    }\n  }\n  column {\n    text(\"x\")\n  }\n}\n"
        );
        assert_eq!(reindentar_gv(&out), out, "idempotente");
        // Uma `}` em string no corpo não fecha o bloco.
        let c = "component {\n  viewmodel {\n    return { s = \"}\" }\n  }\n  text(\"x\")\n}\n";
        assert_eq!(reindentar_gv(c), c);
    }

    #[test]
    fn fmt_no_corpus_do_repositorio() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut gvs = Vec::new();
        for d in ["examples", "templates", "crates/glacier-cli/templates"] {
            gvs.extend(arquivos(&raiz.join(d), &["gv"]));
        }
        assert!(gvs.len() > 20, "{}", gvs.len());
        let comentarios = |t: &str| -> Vec<String> {
            // O que sobra da linha depois do código: o comentário de fora de string.
            t.lines()
                .filter_map(|l| {
                    let codigo = crate::handlers::sem_comentario(l);
                    let resto = l.get(codigo.len()..).unwrap_or("").trim_end();
                    (!resto.is_empty()).then(|| resto.to_string())
                })
                .collect()
        };
        let sem_espaco = |t: &str| t.split_whitespace().collect::<String>();
        let mut falhas = Vec::new();
        for p in &gvs {
            let Ok(src) = std::fs::read_to_string(p) else {
                continue;
            };
            let (um, _) = formatar_gv(&src, false, None);
            let (dois, _) = formatar_gv(&um, false, None);
            if um != dois {
                falhas.push(format!("{}: não idempotente", p.display()));
                continue;
            }
            if comentarios(&src) != comentarios(&um) {
                falhas.push(format!("{}: comentário mudou", p.display()));
            }
            if let Ok(antes) = crate::gv::desugar(&src) {
                match crate::gv::desugar(&um) {
                    // A vírgula final que a quebra põe não aparece no XML.
                    Ok(depois) if sem_espaco(&antes) == sem_espaco(&depois) => {}
                    Ok(_) => falhas.push(format!("{}: o XML mudou", p.display())),
                    Err(e) => {
                        falhas.push(format!("{}: deixou de parsear: {}", p.display(), e.message))
                    }
                }
            }
        }
        assert!(
            falhas.is_empty(),
            "{} de {}:\n{}",
            falhas.len(),
            gvs.len(),
            falhas.join("\n")
        );
    }

    #[test]
    fn comparacao_com_campo_class_nao_e_uso_de_classe() {
        // `image_class` é um campo do item comparado numa expressão, não o
        // atributo `*_class` de um widget: a classe `=` não existe.
        let usadas = classes_usadas("text(\"x\", if = @p.image_class == \"u-ok\", class = u-ok)");
        let nomes: Vec<&str> = usadas.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(nomes, ["u-ok"], "{usadas:?}");
    }

    #[test]
    fn sinais_da_frente_10_pela_tag() {
        let (s, _) = m("select(:options = opcoes, :value = escolhido)\n");
        assert!(s.contains(":options = @opcoes"), "{s}");
        assert!(s.contains("::value = @escolhido"), "{s}");
        // Fora da tabela de ligações, o `:` só marcava: o widget lê o mesmo
        // atributo, então sai sem `:` — `:icon = @x` daria o VALOR de `x`.
        let (s, _) = m("avatar(:icon = foto)\n");
        assert_eq!(s.trim(), "avatar(icon = foto)", "{s}");
        // O builtin que lê o nome pela tabela ganha o `::`.
        let (s, _) = m("descriptionlist(:items = ficha)\n");
        assert_eq!(s.trim(), "descriptionlist(::items = @ficha)", "{s}");
        // Nome montado com o item: não tem forma nova, fica.
        let (s, _) = m("input(:value = campo_@v.idx)\n");
        assert!(s.contains(":value = campo_@v.idx"), "{s}");
        assert!(!s.contains("::"), "{s}");
        // Função da linguagem num atributo ganha o `:`; no conteúdo posicional, não.
        let (s, _) = m("button(t(\"a\"), tooltip = t(\"b\"), title = @x)\n");
        assert!(s.contains(":tooltip = t(\"b\")"), "{s}");
        assert!(s.starts_with("button(t(\"a\")"), "{s}");
        assert!(
            s.contains("title = @x"),
            "a chave simples é valor comum: {s}"
        );
        assert_eq!(m(&s).1, 0, "idempotente");
    }

    #[test]
    fn acao_que_e_a_chave_sai_se_nao_ha_handler() {
        let funcoes: std::collections::HashSet<String> =
            ["salvar".to_string()].into_iter().collect();
        let src = "checkbox(::checked = @cache, on_toggle = cache())\ncheckbox(::checked = @salvar, on_toggle = salvar())\n";
        let (s, n) = editar_chamadas(src, |_, a| tira_acao_que_e_a_chave(a, &funcoes));
        assert_eq!(n, 1, "{s}");
        assert!(s.starts_with("checkbox(::checked = @cache)\n"), "{s}");
        assert!(
            s.contains("on_toggle = salvar()"),
            "handler de verdade fica: {s}"
        );
    }

    #[test]
    fn prefixo_do_app_com_dois_pontos_vira_um_argumento() {
        let (s, _) = m("button(\"R\", on_click = def:nv_painel:resumo)\n");
        assert!(s.contains(r#"on_click = def("nv_painel:resumo")"#), "{s}");
        let (t, _) = m("button(\"☰\", on_click = drawer::toggle:menu)\n");
        assert!(
            t.contains("on_click = drawer::toggle:menu"),
            "endereço com dono fica: {t}"
        );
    }

    /// A ação de embutido muda de forma só na escrita **nua** (`tray:open` →
    /// `tray.open()`, pela regra 7). Entre aspas ela fica onde o sufixo é alvo ou
    /// argumento (`"textarea_top:log"`, `"clipboard:k"` — ver
    /// `embutido_textarea_nao_vira_chamada`): ali o migrador não pode adivinhar o
    /// que o sufixo é, e a doc que quiser a forma de chamada escreve a forma nua.
    #[test]
    fn embutido_muda_de_forma_so_na_escrita_nua() {
        let (s, n) = m("button(\"A\", on_click = tray:open)\n");
        assert!(s.contains("on_click = tray.open()"), "{s}");
        assert_eq!(n, 1, "{s}");
        let (q, _) = m("button(\"A\", on_click = \"tray:open\")\n");
        assert!(
            q.contains(r#"on_click = "tray:open""#),
            "entre aspas o migrador não decide o que o sufixo é: {q}"
        );
    }

    /// Um bloco ` ```gv ` de doc é markup tanto quanto um `.gv`: se a doc do projeto
    /// migrar com um jogo de regras mais fraco que o do código, ela continua
    /// ensinando a escrita antiga depois de `glacier fmt --migrate` — foi assim que o
    /// `AGENTS.md` dos presets sobreviveu a duas entregas.
    #[test]
    fn markdown_migra_com_as_mesmas_regras_do_gv() {
        let src = "Prosa `on_click = salvar` fica.\n\n```gv\nscreen(size = \"320 240\") {\n  button(\"S\", on_click = salvar)\n}\n```\n";
        let (novo, n) = migrar_markdown(src);
        assert!(novo.contains("size = [320, 240]"), "{novo}");
        assert!(novo.contains("on_click = salvar()"), "{novo}");
        assert!(novo.contains("Prosa `on_click = salvar` fica."), "{novo}");
        assert_eq!(n, 2, "{novo}");
    }

    #[test]
    fn migrate_nao_confunde_on_dentro_de_outro_nome() {
        let src = "text(t(\"x\", daemon_version = daemon_version, migration_status = migration_status))\n";
        let (s, _) = m(src);
        assert_eq!(s, src, "nenhuma ação aqui");
    }

    #[test]
    fn quebra_nao_abre_funcao_de_expressao() {
        let l = format!("        t(\"{}\", a = b, c = d),", "x".repeat(90));
        assert_eq!(quebrar_linhas_longas(&l), l);
    }

    /// Um `//` entre os atributos virava parte do atributo seguinte (`:// …`), e o que ele
    /// dizia era reescrito junto.
    #[test]
    fn o_migrate_nao_toca_em_comentario() {
        let antes = r#"component {
  text(
    "oi",
    // o rótulo: class = "a b", on_click = salvar, @x == "true"
    class = "a b", // no fim (com um parêntese aberto
    /* bloco: on_click = nada */
    :value = nome,
    // antes do último
    on_click = salvar // sem vírgula
  )
  field(
    ::value = @email,
    // fica: diz o que o campo é
    on_change = field("email"),
    // e este também
    label = "E-mail",
  )
  text(
    "x",
    if = @n,
    // entre os dois que virariam um
    equals = 1,
  )
}
"#;
        let depois = r#"component {
  text(
    "oi",
    // o rótulo: class = "a b", on_click = salvar, @x == "true"
    class = [a, b], // no fim (com um parêntese aberto
    /* bloco: on_click = nada */
    value = nome,
    // antes do último
    on_click = salvar() // sem vírgula
  )
  field(
    ::value = @email,
    // fica: diz o que o campo é
    // e este também
    label = "E-mail",
  )
  text(
    "x",
    if = @n,
    // entre os dois que virariam um
    equals = 1,
  )
}
"#;
        let (novo, _) = super::migrar_gv_com(antes, None);
        assert_eq!(novo, depois);
        assert_eq!(super::migrar_gv_com(&novo, None), (novo.clone(), 0));
    }

    #[test]
    fn style_em_string_vira_bloco_no_migrate() {
        let antigo = "screen {\n  style \"\"\"\n    .a { padding: 4; }\n  \"\"\"\n  // style \"\"\" x \"\"\"\n}\n";
        let (novo, n) = migrar_style_em_bloco(antigo);
        assert_eq!(n, 1, "{novo}");
        assert!(
            novo.contains("  style {\n    .a { padding: 4; }\n  }\n"),
            "{novo}"
        );
        assert_eq!(
            styles_do_gv(&novo),
            vec![(2, "\n    .a { padding: 4; }\n  ".to_string())]
        );
    }

    #[test]
    fn style_usado_por_outro_arquivo_vira_global() {
        let a = "screen {\n  style {\n    .cartao { padding: 4; }\n  }\n  style {\n    .so-aqui { padding: 1; }\n  }\n  text(\"x\", class = so-aqui)\n}\n".to_string();
        let gvs = vec![
            (PathBuf::from("a.gv"), a),
            (
                PathBuf::from("b.gv"),
                "screen {\n  column(class = [cartao, outra])\n}\n".to_string(),
            ),
        ];
        let m = marca_styles_globais(&gvs);
        let a = &m[&PathBuf::from("a.gv")];
        assert_eq!(a.matches("style(global = true)").count(), 1, "{a}");
        assert!(a.contains("style(global = true) {\n    .cartao"), "{a}");
        assert!(!m.contains_key(&PathBuf::from("b.gv")));
    }

    #[test]
    fn trio_de_campo_vira_o_vinculo() {
        let (s, _) = m("textinput(:value = nome, on_change = field:nome)");
        assert_eq!(s.trim(), "textinput(::value = @nome)", "{s}");
        let (s, _) = m(
            "textinput(form_control = email, ::value = @email, on_change = field(\"email\"), class = campo)",
        );
        assert_eq!(
            s.trim(),
            "textinput(::value = @email, class = campo)",
            "{s}"
        );
        // Com validação, o form precisa do `form_control`.
        let (s, _) = m(
            "textinput(form_control = email, :value = email, on_change = field:email, rules = required)",
        );
        assert_eq!(
            s.trim(),
            "textinput(form_control = email, ::value = @email, rules = required)",
            "{s}"
        );
        // Em várias linhas, com vírgula final.
        let (s, _) = m("textinput(\n  ::value = @a,\n  on_change = field(\"a\"),\n)\n");
        assert!(!s.contains("on_change"), "{s}");
        assert!(s.contains("::value = @a,"), "{s}");
        // Nome montado com o item: fica na forma antiga (não há `::` para ele).
        let (s, _) = m("input(:value = campo_@v.idx, on_change = field:campo_@v.idx)");
        assert!(!s.contains("::value"), "{s}");
        // E o `field:` montado vai à forma de chamada, que interpola o `@`.
        assert!(s.contains("on_change = field(\"campo_@v.idx\")"), "{s}");
        // Chave diferente não é trio.
        let (s, _) = m("textinput(::value = @a, on_change = field(\"b\"))");
        assert!(s.contains("on_change"), "{s}");
        let (dois, k) = m(&m("textinput(:value = x, on_change = field:x)").0);
        assert_eq!(k, 0, "idempotente: {dois}");
    }

    #[test]
    fn cor_inline_de_botao_troca_de_sentido() {
        let (s, n) = migrar_cor_inline(
            "button(\"Ok\", color = #111, text_color = #fff)\ntext(\"x\", color = #222)\nbutton(\"B\", background = #1, color = #2)\n",
        );
        assert_eq!(n, 2, "as duas cores do primeiro botão: {s}");
        assert!(
            s.contains("button(\"Ok\", background = #111, color = #fff)"),
            "{s}"
        );
        assert!(s.contains("text(\"x\", color = #222)"), "{s}");
        assert!(
            s.contains("button(\"B\", background = #1, color = #2)"),
            "{s}"
        );
    }

    #[test]
    fn classe_que_o_builtin_poe_no_botao_conta_como_de_botao() {
        let gvs = vec![(
            PathBuf::from("a.gv"),
            "tabbar(tab_class = aba, tab_active_class = \"aba_ativa\", class = barra)\nlistview(item_class = item)\ndrawer(item_class = linha)\n".to_string(),
        )];
        let (botao, outro) = classes_por_tipo(&gvs);
        for c in ["aba", "aba_ativa", "item"] {
            assert!(
                botao.contains(c) && !outro.contains(c),
                "{c}: {botao:?} {outro:?}"
            );
        }
        assert!(
            outro.contains("barra") && outro.contains("linha"),
            "{outro:?}"
        );
    }

    #[test]
    fn gss_color_sai_do_app_com_uma_virgula_so() {
        assert_eq!(
            tira_gss_color("app(gss_color = css, size = [1, 2]) {"),
            "app(size = [1, 2]) {"
        );
        assert_eq!(
            tira_gss_color("app(id = x, gss_color = legacy) {"),
            "app(id = x) {"
        );
        assert_eq!(
            tira_gss_color("app(\n  single_instance = true,\n  gss_color = css,\n  id = x,\n) {"),
            "app(\n  single_instance = true,\n  id = x,\n) {"
        );
        assert_eq!(tira_gss_color("app(id = x) {"), "app(id = x) {");
    }

    #[test]
    fn setter_puro_sai_com_o_vinculo_ao_lado() {
        let luau = "--!strict\nfunction set_email(v: string): ()\n    ctx.email = v\nend\n\nfunction set_nome(v)\n  ctx.nome = v\n  validar()\nend\nfunction troca(v: string) ctx.outro = v end\n".to_string();
        let setters = setters_puros(&[luau]);
        assert_eq!(setters.get("set_email").map(String::as_str), Some("email"));
        assert_eq!(setters.get("troca").map(String::as_str), Some("outro"));
        assert!(
            !setters.contains_key("set_nome"),
            "faz mais que gravar: fica"
        );

        let ed = |src: &str| editar_chamadas(src, |_, a| tira_setter_do_vinculo(a, &setters));
        let (s, n) = ed(
            "textinput(form_control = email, ::value = @email, on_change = set_email(), class = campo)",
        );
        assert_eq!(n, 2, "o `on_change` e o `form_control`: {s}");
        assert_eq!(
            s.trim(),
            "textinput(::value = @email, class = campo)",
            "{s}"
        );
        // Com validação, o `form_control` fica.
        let (s, _) = ed(
            "textinput(form_control = email, ::value = @email, on_change = set_email(), rules = required)",
        );
        assert_eq!(
            s.trim(),
            "textinput(form_control = email, ::value = @email, rules = required)",
            "{s}"
        );
        // Handler que faz mais: fica.
        let (s, n) = ed("textinput(::value = @nome, on_change = set_nome())");
        assert_eq!(n, 0, "{s}");
        // Setter de OUTRA chave: não é o vínculo, fica.
        let (s, n) = ed("textinput(::value = @email, on_change = troca())");
        assert_eq!(n, 0, "{s}");
        // Uma via (`:value`) não grava: o handler é o que grava, fica.
        let (s, n) = ed("textinput(:value = @email, on_change = set_email())");
        assert_eq!(n, 0, "{s}");
        // Duas definições diferentes do mesmo nome: nenhuma vale.
        let dois = setters_puros(&[
            "function h(v) ctx.a = v end".to_string(),
            "function h(v) ctx.b = v end".to_string(),
        ]);
        assert!(dois.is_empty(), "{dois:?}");
    }

    #[test]
    fn disabled_de_busy_sai_do_botao_do_proprio_handler() {
        let src = "button(\"S\", on_click = salvar(), disabled = @busy_salvar)\nbutton(\"T\", on_click = salvar(), disabled = @busy_salvar || !@ok)\nbutton(\"U\", on_click = outro(), disabled = @busy_salvar)\n";
        let nenhum = std::collections::HashSet::new();
        let (s, n) = editar_chamadas(src, |_, a| tira_disabled_de_busy(a, &nenhum));
        assert_eq!(n, 1, "{s}");
        // O submit é ocupado pelo `on_submit` do form.
        let submits: std::collections::HashSet<String> =
            ["criar".to_string()].into_iter().collect();
        let (t, _) = editar_chamadas(
            "form(on_submit = criar()) {\n  button(\"C\", type = submit, disabled = @busy_criar)\n}\n",
            |_, a| tira_disabled_de_busy(a, &submits),
        );
        assert!(t.contains("button(\"C\", type = submit)"), "{t}");
        assert!(s.starts_with("button(\"S\", on_click = salvar())\n"), "{s}");
        assert!(s.contains("@busy_salvar || !@ok"), "{s}");
        assert!(
            s.contains("on_click = outro(), disabled = @busy_salvar"),
            "{s}"
        );
    }

    #[test]
    fn linha_longa_vira_um_atributo_por_linha() {
        let src = "column {\n  button(\"Salvar o formulário inteiro\", class = [primario, grande], on_click = salvar(@item.id, true), disabled = @a && @b) {\n    text(\"x\")\n  }\n  text(\"curto\", class = a)\n}\n";
        let (um, _) = formatar_gv(src, false, None);
        assert!(
            um.contains("  button(\n    \"Salvar o formulário inteiro\",\n    class = [primario, grande],\n    on_click = salvar(@item.id, true),\n    disabled = @a && @b,\n  ) {\n    text(\"x\")"),
            "{um}"
        );
        assert!(um.contains("  text(\"curto\", class = a)"), "{um}");
        let (dois, _) = formatar_gv(&um, false, None);
        assert_eq!(um, dois, "idempotente");
        // Comentário e string tripla não são tocados.
        let com = format!("text(\"{}\", class = a) // nota\n", "x".repeat(100));
        assert_eq!(quebrar_linhas_longas(&com), com);
        let tri = format!("script \"\"\"\nf({}, b)\n\"\"\"\n", "a".repeat(100));
        assert_eq!(quebrar_linhas_longas(&tri), tri);
    }

    #[test]
    fn reindentar_e_idempotente_e_preserva_as_linhas() {
        for arquivo in [
            "examples/linguagem_ocupado/app.gv",
            "examples/linguagem_props/app.gv",
        ] {
            let Ok(src) = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(arquivo),
            ) else {
                continue;
            };
            let uma = reindentar_gv(&src);
            let duas = reindentar_gv(&uma);
            assert_eq!(uma, duas, "{arquivo}: fmt duas vezes != uma");
            assert_eq!(
                src.matches('\n').count(),
                uma.matches('\n').count(),
                "{arquivo}: mudou o número de linhas"
            );
            // Comentário nenhum se perde.
            for l in src.lines() {
                let nu = l.trim();
                if nu.starts_with("//") {
                    assert!(
                        uma.lines().any(|o| o.trim() == nu),
                        "{arquivo}: perdeu `{nu}`"
                    );
                }
            }
        }
    }

    #[test]
    fn estado_declarado_e_lido_pelo_check() {
        let src = "component(name = C) {\n  state {\n    aberto = false,\n    total = 0,\n  }\n  text(\"x\")\n}";
        let blocos = crate::handlers::blocos_state(src);
        assert_eq!(blocos.len(), 1, "{blocos:?}");
        assert!(blocos[0].contains("aberto = false"), "{:?}", blocos);
    }

    #[test]
    fn insere_import_no_resources_ou_cria_o_bloco() {
        let l = vec!["link(rel = import, href = \"../c/Card.gv\", as = Card)".to_string()];
        let ls = links_de_import("link(rel = import, href = login.component.gv, as = Login)");
        assert_eq!(ls[0].href, "login.component.gv");
        let com = "screen(title = \"x\") {\n  resources {\n    link(rel = stylesheet, href = \"a.gss\")\n  }\n  Card()\n}\n";
        let t = insere_imports(com, &l);
        assert!(t.contains("  resources {\n    link(rel = import, href = \"../c/Card.gv\", as = Card)\n    link(rel = stylesheet"), "{t}");
        let sem = "// cabeçalho { com chave }\nscreen(\n  title = \"a { b\",\n) {\n  Card()\n}\n";
        let t = insere_imports(sem, &l);
        assert!(
            t.contains(") {\n  resources {\n    link(rel = import"),
            "{t}"
        );
        assert!(t.ends_with("  Card()\n}\n"), "{t}");
    }

    #[test]
    fn imports_faltando_numa_arvore() {
        let base = std::env::temp_dir().join(format!("glacier_imp_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("v/shell")).unwrap();
        std::fs::create_dir_all(base.join("v/home")).unwrap();
        let w = |r: &str, t: &str| std::fs::write(base.join(r), t).unwrap();
        w("v/shell/stat_card.gv", "component {\n  text(\"x\")\n}\n");
        w(
            "v/home/dono.gv",
            "screen(title = \"a\") {\n  resources {\n    link(rel = import, href = \"../shell/stat_card.gv\", as = StatCard)\n  }\n  StatCard()\n}\n",
        );
        w(
            "v/home/usa.gv",
            "component {\n  column {\n    StatCard()\n  }\n}\n",
        );
        let gvs: Vec<(PathBuf, String)> =
            ["v/home/dono.gv", "v/home/usa.gv", "v/shell/stat_card.gv"]
                .iter()
                .map(|r| (base.join(r), std::fs::read_to_string(base.join(r)).unwrap()))
                .collect();
        let f = imports_faltando(&gvs, &base.join("v"));
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(
            f[&base.join("v/home/usa.gv")],
            vec!["link(rel = import, href = \"../shell/stat_card.gv\", as = StatCard)".to_string()]
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn o_ctx_d_luau_de_uma_arvore() {
        use crate::handlers::Chaves;
        let mut chaves = Chaves::default();
        chaves.do_script("ctx.ativo = true\nctx.limite = 4\nctx.servicos = {}\n");
        chaves.do_gv(
            r#"component(name = C) {
  props { prop(name = titulo, type = string) }
  state { aberto = false, toques = 0 }
}"#,
        );
        let pan = Panorama {
            funcoes: Vec::new(),
            chaves,
            chamados: Default::default(),
            textos_falsos: Default::default(),
            globais: ["contagem".to_string(), "c.can_remove".to_string()]
                .into_iter()
                .collect(),
            componentes: Default::default(),
            props_de_acao: Default::default(),
            donos: Default::default(),
            nunca_chamados: Vec::new(),
        };
        let t = tipos_do_ctx(&pan);
        assert!(t.starts_with("--!strict"), "{t}");
        assert!(t.contains("declare ctx: {"), "{t}");
        assert!(t.contains("    ativo: boolean,"), "{t}");
        assert!(t.contains("    limite: number,"), "{t}");
        assert!(t.contains("    servicos: { [any]: any },"), "{t}");
        assert!(!t.contains(": table"), "{t}");
        assert!(
            !t.contains("can_remove"),
            "campo de variável de `each` não é chave: {t}"
        );
        assert!(t.contains("    titulo: string,"), "{t}");
        assert!(t.contains("    aberto: boolean,"), "{t}");
        assert!(t.contains("    toques: number,"), "{t}");
        // A chave vista no markup, sem tipo nenhum, entra como `any`.
        assert!(t.contains("    contagem: any,"), "{t}");
        // A reserva está lá — tirar é o contrato fechado (e o que quebra o app).
        assert!(t.contains("    [string]: any,"), "{t}");
        // Fechado: sem a reserva, e regerar um arquivo fechado o mantém fechado.
        let f = tipos_do_ctx_com(&pan, false);
        assert!(!f.contains("[string]: any,"), "{f}");
        assert!(f.contains("    ativo: boolean,"), "{f}");
        // O cabeçalho diz o que o arquivo é: aberto explica a reserva, fechado
        // diz que fechou; nenhum dos dois cita `ctx.x` (app MVVM não grava ctx).
        assert!(t.contains("-- A reserva `[string]: any`"), "{t}");
        assert!(f.contains("-- Contrato fechado"), "{f}");
        assert!(!f.contains("-- A reserva"), "{f}");
        assert!(!t.contains("ctx.x") && !f.contains("ctx.x"), "{f}");
        // Estável: a mesma árvore dá o mesmo arquivo (CI pode exigir zero diff).
        assert_eq!(t, tipos_do_ctx(&pan));
        assert_eq!(t, tipos_do_ctx(&pan));
    }

    /// O smoke dos presets achou o `check` lendo `views/scripts/glacier.d.luau` como
    /// script de app: as `declare function` de lá viraram assinaturas de handler, o
    /// que acusou de "inexistente" todo handler de script embutido no `.gv` (a árvore
    /// passava a ter funções) e de "aridade errada" toda chamada cujo nome também é um
    /// global do motor. Arquivo `.d.luau` é definição de tipo para o editor: não é script.
    #[test]
    fn d_luau_nao_e_script_da_arvore() {
        let base = std::env::temp_dir().join(format!("glacier_dluau_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("views/scripts")).unwrap();
        std::fs::write(
            base.join("views/app.gv"),
            "screen(title = \"a\") {\n  button(\"+\", on_click = somar())\n  button(\"0\", on_click = zerar())\n}\n",
        )
        .unwrap();
        std::fs::write(
            base.join("views/scripts/glacier.d.luau"),
            "--!strict\ndeclare function toast(opts: any): ()\ndeclare function zerar(a: string, b: string): ()\n",
        )
        .unwrap();
        let achados = check(&base, false).unwrap();
        let _ = std::fs::remove_dir_all(&base);
        for a in &achados {
            assert!(
                !a.msg.contains("somar") && !a.msg.contains("zerar"),
                "o `glacier.d.luau` não é assinatura de handler: {a:?}"
            );
        }
    }

    /// O smoke do preset `completo` (0.171): o `stat_card.gv` tem uma prop tipada,
    /// um `state` e o handler no `script` do próprio componente, e o `check` acusava
    /// os três — a prop e o estado como "sombra de uma global que o app escreve"
    /// (o `do_gv` os punha no mesmo mapa das chaves de script) e o handler como
    /// inexistente (só os `.luau` eram lidos). A sombra de verdade, de uma chave
    /// que um script grava, continua acusada.
    #[test]
    fn prop_estado_e_script_do_componente_nao_sao_globais() {
        let base = std::env::temp_dir().join(format!("glacier_sombra_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("views/scripts")).unwrap();
        std::fs::write(
            base.join("views/cartao.gv"),
            "component {\n  props {\n    prop(name = destaque, type = bool, default = false)\n  }\n  state {\n    fixado = false,\n    aberto = false,\n  }\n  column(on_click = fixar()) {\n    text(\"x\", if = @destaque)\n    text(\"y\", if = @aberto)\n  }\n  script \"\"\"\n    function fixar(): ()\n      ctx.fixado = not ctx.fixado\n    end\n  \"\"\"\n}\n",
        )
        .unwrap();
        std::fs::write(
            base.join("views/scripts/app.luau"),
            "--!strict\nfunction init(): ()\n  ctx.aberto = false\nend\n",
        )
        .unwrap();
        let achados = check(&base, false).unwrap();
        let _ = std::fs::remove_dir_all(&base);
        let msgs: Vec<&str> = achados.iter().map(|a| a.msg.as_str()).collect();
        assert!(
            !msgs.iter().any(|m| m.contains("`destaque`")
                || m.contains("`fixado`")
                || m.contains("`fixar`")),
            "{msgs:?}"
        );
        assert!(
            msgs.iter()
                .any(|m| m.contains("o estado `aberto` esconde a chave global")),
            "a sombra de uma chave que o script grava continua acusada: {msgs:?}"
        );
    }

    #[test]
    fn nome_usado_por_um_filho_scope_parent_nao_e_global() {
        let base = std::env::temp_dir().join(format!("glacier_herda_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("views")).unwrap();
        std::fs::write(
            base.join("views/pai.gv"),
            "component {\n  viewmodel {\n    return {\n      state = { horas = 6 },\n      commands = { somar = function(vm) vm.horas = 7 end },\n    }\n  }\n  column {\n    text(\"@horas\")\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            base.join("views/filho.gv"),
            "component(scope = parent) {\n  column {\n    spinbox(::value = @horas)\n    button(\"x\", on_click = somar())\n  }\n}\n",
        )
        .unwrap();
        let achados = check(&base, false).unwrap();
        let _ = std::fs::remove_dir_all(&base);
        let msgs: Vec<&str> = achados.iter().map(|a| a.msg.as_str()).collect();
        assert!(
            !msgs
                .iter()
                .any(|m| m.contains("`horas`") || m.contains("`somar`")),
            "{msgs:?}"
        );
    }

    #[test]
    fn so_o_texto_falso_gravado_por_script_e_apontado() {
        let src = r#"
ctx.a = "false"
ctx["b.c"] = "0" -- comentário
ctx.d, ctx.e = "0", false
ctx.f = false
ctx.g = 0
if ctx.h == "false" then end
-- ctx.i = "false"
ctx.j = "falso"
"#;
        assert_eq!(textos_falsos(src), vec!["a", "b.c", "d"]);
    }

    #[test]
    fn o_migrate_tira_o_truthy_do_app() {
        let (s, n) = tira_truthy("app(id = x, truthy = typed) {\n}\n");
        assert_eq!((s.as_str(), n), ("app(id = x) {\n}\n", 1));
        let (s, n) = tira_truthy("app(\n  id = x,\n  truthy = typed,\n  imports = local\n) {}\n");
        assert_eq!(
            (s.as_str(), n),
            ("app(\n  id = x,\n  imports = local\n) {}\n", 1)
        );
        let igual = "component(name = C) { props { prop(name = verdade) } }\n";
        assert_eq!(tira_truthy(igual), (igual.to_string(), 0));
    }
}

/// O plano de tipagem do rustploy (F1.3, F1.4, tipo do `vm`) no `check`/`fmt`.
#[cfg(test)]
mod tipagem_tests {
    use super::*;

    fn props(nomes: &[&str]) -> std::collections::HashSet<String> {
        nomes.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn prop_de_acao_com_palavra_solta_e_achado_e_migra() {
        let src = "column {\n  NavItem(label = \"x\", action = nav_docker)\n  NavItem(action = nav_ok())\n}\n";
        let nuas = acoes_nuas_em_props(src, &props(&["action"]));
        assert_eq!(
            nuas,
            vec![(2, "action".to_string(), "nav_docker".to_string())]
        );
        let (novo, n) = migrar_props_de_acao(src, &props(&["action"]));
        assert_eq!(n, 1);
        assert!(novo.contains("action = nav_docker()"), "{novo}");
        assert!(novo.contains("action = nav_ok()"), "{novo}");
    }

    #[test]
    fn prop_de_acao_ignora_literal_chave_e_a_declaracao() {
        let src = "props {\n  prop(name = action, type = action, default = nada)\n}\nX(action = true)\nX(action = @acao)\n";
        assert!(acoes_nuas_em_props(src, &props(&["action"])).is_empty());
    }

    #[test]
    fn nome_solto_em_t_if_e_atributo_de_uma_via() {
        let src = concat!(
            "text(t(\"k\", n = contagem))\n",
            "text(t(\"k\", n = @ok))\n",
            "text(\"a\", if = aberto && @b)\n",
            "badge(:text = ligado ? \"on\" : \"off\")\n",
            "text(\"x\", class = [btn, btn--lg])\n",
            "textinput(::value = @nome)\n",
            "if visivel {\n  text(\"v\")\n}\n",
            "text(:content = len(@lista) > 0)\n",
        );
        let achados = nomes_soltos_em_expressoes(src);
        let nomes: Vec<&str> = achados.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(
            nomes,
            vec!["contagem", "aberto", "ligado", "visivel"],
            "{achados:?}"
        );
        assert_eq!(achados[0].0, 1);
        assert_eq!(achados[3].0, 7);
    }

    #[test]
    fn nome_do_tipo_do_viewmodel_sai_do_caminho() {
        assert_eq!(
            nome_do_tipo_vm("service/dados/dados.vm.luau"),
            "ServiceDadosVm"
        );
        assert_eq!(
            nome_do_tipo_vm("home/deploy_engine/fila/fila.vm.luau"),
            "HomeDeployEngineFilaVm"
        );
        assert_eq!(
            nome_do_tipo_vm("x/painel.component.gv#viewmodel-1234"),
            "XPainelVm"
        );
    }

    #[test]
    fn gancho_do_motor_nao_e_handler_sem_uso() {
        let d = std::env::temp_dir().join(format!("glacier_ganchos_{}", std::process::id()));
        std::fs::create_dir_all(d.join("handlers")).unwrap();
        std::fs::write(
            d.join("handlers/nav.luau"),
            "function on_back() end\nfunction on_enter() end\nfunction on_leave() end\n\
             function on_destroy() end\nfunction on_app_event() end\nfunction solto() end\n",
        )
        .unwrap();
        let p = panorama(&d).unwrap();
        let nomes: Vec<&str> = p
            .nunca_chamados
            .iter()
            .map(|(_, n, _)| n.as_str())
            .collect();
        assert_eq!(nomes, ["solto"]);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn funcao_em_campo_de_tabela_nao_e_handler() {
        let src = "function salvar()\nend\nCore.setup {\n  api = 1,\n  depois = function(): ()\n  end,\n}\nx = function() end\n";
        let campos = campos_funcao_em_tabela(src);
        assert!(campos.contains(&("depois".to_string(), 5)), "{campos:?}");
        assert!(!campos.iter().any(|(n, _)| n == "x" || n == "salvar"));
    }

    #[test]
    fn fundo_proposital_e_classes_dos_embutidos() {
        let gss = ".a { background: #000; }\n.b {\n  /* glacier: fundo-proposital */\n  background: #000;\n}\n";
        let p = fundos_propositais(gss);
        assert!(p.contains("b") && !p.contains("a"), "{p:?}");
        let embutidas = classes_dos_embutidos();
        assert!(
            embutidas.iter().any(|c| c == "field-label"),
            "{embutidas:?}"
        );
    }

    #[test]
    fn viewmodel_inline_extraido_com_as_linhas_e_o_require() {
        let base = std::env::temp_dir().join(format!("glacier-vm-inline-{}", std::process::id()));
        let raiz = base.join("views");
        let destino = base.join("saida");
        std::fs::create_dir_all(raiz.join("tela")).unwrap();
        std::fs::write(
            raiz.join("tela/painel.component.gv"),
            "component {\n  viewmodel {\n    local S = require(\"../scripts/s\")\n    return { state = { n = 0 } }\n  }\n  text(\"x\")\n}\n",
        )
        .unwrap();
        std::fs::create_dir_all(&destino).unwrap();
        assert_eq!(extrair_viewmodels_inline(&raiz, &destino).unwrap(), 1);
        let saida = std::fs::read_to_string(destino.join("tela/painel.component.vm.luau")).unwrap();
        let linhas: Vec<&str> = saida.lines().collect();
        assert!(linhas[2].contains("require(\"../"), "{saida}");
        assert!(linhas[2].ends_with("views/scripts/s\")"), "{saida}");
        assert!(linhas[3].contains("return { state"), "{saida}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn o_luau_do_viewmodel_nao_e_expressao() {
        let src = "component {\n  viewmodel {\n    return { computed = { x = function(vm)\n      return if vm.a then `{#vm.b} itens` else \"\" end } }\n  }\n  text(\"{solto > 1}\")\n}\n";
        assert_eq!(
            nomes_soltos_em_expressoes(&sem_viewmodel_inline(src)),
            nomes_soltos_em_expressoes("\n\n\n\n\n  text(\"{solto > 1}\")\n")
        );
    }

    #[test]
    fn props_do_gv_com_e_sem_tipo() {
        let src = "props {\n  prop(name = id, type = string)\n  prop(name = linhas, type = list, default = [])\n  prop(name = solta)\n}\n";
        assert_eq!(
            props_do_gv(src),
            vec![
                ("id".to_string(), Some("string".to_string())),
                ("linhas".to_string(), Some("list".to_string())),
                ("solta".to_string(), None),
            ]
        );
        assert_eq!(tipo_luau_de_prop(Some("list")), "{ any }");
        assert_eq!(tipo_luau_de_prop(None), "any");
    }
}
