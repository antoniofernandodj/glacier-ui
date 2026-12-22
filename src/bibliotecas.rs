//! Bibliotecas de UI: componentes de terceiros entregues como **só markup**
//! (`.gv`, `.gss`, `.luau`), vendorizadas no repositório do app.
//!
//! Uma biblioteca mora em `<raiz>/<nome>/`, com um `glacier-lib.toml` na raiz
//! dela; a raiz padrão é [`RAIZ_PADRAO`], onde o `glacier add` as põe. O app
//! chega nela pelo prefixo `@nome/`:
//!
//! ```text
//! link(rel = import, href = "@ui-kit/stat_card.gv", as = StatCard)
//! local fmt = require("@ui-kit/format")
//! ```
//!
//! O prefixo é traduzido para um caminho comum logo na entrada, então o resto do
//! motor (assets embutidos, hot-reload, chave de import) não sabe que aquilo é
//! uma biblioteca. O que muda para um arquivo dela é o escopo: nada que ele
//! declara vaza para o app — ver `GlacierUI::prepara_biblioteca`.
//!
//! Desenho e porquês: `docs/PLANO_EXTENSIBILIDADE.md`.

use crate::asset_source::{AssetSource, normalize_key};
use crate::parser::NodeType;
use std::path::Path;
use std::sync::RwLock;

/// Onde as bibliotecas ficam, relativo ao diretório de onde o app roda.
pub const RAIZ_PADRAO: &str = ".glacier/libs";

/// O manifesto que toda biblioteca tem na raiz.
pub const MANIFESTO: &str = "glacier-lib.toml";

static RAIZ: RwLock<Option<String>> = RwLock::new(None);

/// Troca a pasta das bibliotecas. É configuração do **processo** (vale para todas
/// as janelas e para o `glacier check`/`test`), como a raiz do `storage`: chame
/// antes do primeiro motor. Num app, use
/// [`GlacierDaemon::libs`](crate::GlacierDaemon::libs).
pub fn definir_raiz(pasta: &str) {
    let pasta = normalize_key(Path::new(pasta));
    *RAIZ.write().unwrap_or_else(|e| e.into_inner()) = Some(pasta);
}

/// A pasta das bibliotecas em vigor.
pub fn raiz() -> String {
    RAIZ.read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_else(|| RAIZ_PADRAO.to_string())
}

/// Separa `@nome/resto`. `None` quando o caminho não é de biblioteca.
fn separa(caminho: &str) -> Option<(&str, &str)> {
    let (nome, resto) = caminho.strip_prefix('@')?.split_once('/')?;
    nome_valido(nome).then_some((nome, resto))
}

/// Letras minúsculas, dígitos, `-` e `_`: o nome vira pasta e prefixo de `href`.
pub(crate) fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

/// O `glacier-lib.toml`, no que o motor usa dele.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Manifesto {
    pub name: String,
    /// O motor mínimo: `">=0.193"`.
    pub glacier: Option<String>,
    /// Pasta dos `.gv`, para o app escrever `@ui-kit/x.gv` e não `@ui-kit/components/x.gv`.
    pub components: Option<String>,
    /// Pasta dos módulos do `require("@ui-kit/x")`.
    pub luau: Option<String>,
    /// Pasta dos catálogos de tradução (`locales/pt-BR.json`).
    pub locales: Option<String>,
    /// Pasta das folhas que valem para todos os componentes da biblioteca.
    pub styles: Option<String>,
}

impl Manifesto {
    /// Lê os pares `chave = "texto"` do topo do arquivo. Chave que o motor não
    /// usa (`version`, ou uma de um motor mais novo) e tabela `[x]` passam em
    /// branco: o arquivo é da biblioteca, e exigir que ela não traga nada além
    /// disto a prenderia a uma versão do motor.
    pub(crate) fn ler(texto: &str) -> Self {
        let mut m = Self::default();
        for linha in texto.lines() {
            let linha = linha.trim();
            if linha.starts_with('[') {
                break;
            }
            let Some((chave, valor)) = linha.split_once('=') else {
                continue;
            };
            let valor = valor.trim_start();
            let Some(aspa) = valor.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
                continue;
            };
            let Some((valor, _)) = valor[1..].split_once(aspa) else {
                continue;
            };
            let valor = valor.to_string();
            match chave.trim() {
                "name" => m.name = valor,
                "glacier" => m.glacier = Some(valor),
                "components" => m.components = Some(valor),
                "luau" => m.luau = Some(valor),
                "locales" => m.locales = Some(valor),
                "styles" => m.styles = Some(valor),
                _ => {}
            }
        }
        m
    }
}

fn manifesto(nome: &str, assets: &dyn AssetSource) -> Option<Manifesto> {
    let texto = assets
        .read_to_string(&format!("{}/{nome}/{MANIFESTO}", raiz()))
        .ok()?;
    Some(Manifesto::ler(&texto))
}

/// Traduz `@nome/resto` para o caminho do arquivo. Procura em `components` e
/// depois na raiz da biblioteca; se não acha em nenhuma, devolve o primeiro
/// candidato, que é o que a mensagem de erro deve citar. `None` quando `href` não é de
/// biblioteca, ou quando um `..` o tiraria da pasta dela.
pub(crate) fn resolve(href: &str, assets: &dyn AssetSource) -> Option<String> {
    let (nome, resto) = separa(href)?;
    let base = format!("{}/{nome}", raiz());
    let pasta = manifesto(nome, assets).and_then(|m| m.components);
    let candidatos: Vec<String> = pasta
        .iter()
        .map(|p| format!("{base}/{p}/{resto}"))
        .chain([format!("{base}/{resto}")])
        .map(|c| normalize_key(Path::new(&c)))
        .filter(|c| c.starts_with(&format!("{base}/")))
        .collect();
    candidatos
        .iter()
        .find(|c| assets.exists(c))
        .or(candidatos.first())
        .cloned()
}

/// As pastas onde `require("@nome/…")` procura, com o resto do nome do módulo.
pub(crate) fn raizes_do_modulo(
    modname: &str,
    assets: &dyn AssetSource,
) -> Option<(Vec<std::path::PathBuf>, String)> {
    let (nome, resto) = separa(modname)?;
    let base = format!("{}/{nome}", raiz());
    let pasta = manifesto(nome, assets).and_then(|m| m.luau);
    let raizes = pasta
        .iter()
        .map(|p| format!("{base}/{p}").into())
        .chain([base.clone().into()])
        .collect();
    Some((raizes, resto.to_string()))
}

/// A biblioteca de um `@nome/…`, escrito num `href` ou num `require`.
pub(crate) fn nome_no_href(href: &str) -> Option<&str> {
    separa(href).map(|(nome, _)| nome)
}

/// A biblioteca dona de um arquivo já resolvido, se ele for de uma.
pub(crate) fn dona(caminho: &str) -> Option<String> {
    let chave = normalize_key(Path::new(caminho));
    let resto = chave.strip_prefix(&raiz())?.strip_prefix('/')?;
    let (nome, _) = resto.split_once('/')?;
    nome_valido(nome).then(|| nome.to_string())
}

/// Carrega as traduções da biblioteca, uma vez por processo (o catálogo é global).
/// O que falha aqui é aviso, como num catálogo do app: o texto sai como a chave.
pub(crate) fn carrega_locales(nome: &str, assets: &dyn AssetSource) {
    if crate::i18n::biblioteca_carregada(nome) {
        return;
    }
    let mut catalogos = Vec::new();
    if let Some(pasta) = manifesto(nome, assets).and_then(|m| m.locales) {
        let dir = normalize_key(Path::new(&format!("{}/{nome}/{pasta}", raiz())));
        let mut arquivos = assets.list(&dir);
        arquivos.sort();
        for arquivo in arquivos {
            let Some(locale) = arquivo.strip_suffix(".json") else {
                continue;
            };
            match assets.read_to_string(&format!("{dir}/{arquivo}")) {
                Ok(json) => catalogos.push((locale.to_string(), json.into_owned())),
                Err(e) => eprintln!("[glacier i18n] {dir}/{arquivo}: {e}"),
            }
        }
        if catalogos.is_empty() {
            eprintln!(
                "[glacier i18n] a biblioteca `{nome}` declara `locales = \"{pasta}\"`, e não há .json em {dir}"
            );
        }
    }
    crate::i18n::registra_biblioteca(nome, &catalogos);
}

/// Os `.gss` da pasta `styles` da biblioteca, em ordem alfabética: as folhas comuns a
/// todos os componentes dela.
pub(crate) fn folhas_comuns(nome: &str, assets: &dyn AssetSource) -> Vec<String> {
    let Some(pasta) = manifesto(nome, assets).and_then(|m| m.styles) else {
        return Vec::new();
    };
    let dir = normalize_key(Path::new(&format!("{}/{nome}/{pasta}", raiz())));
    let mut folhas: Vec<String> = assets
        .list(&dir)
        .into_iter()
        .filter(|f| f.ends_with(".gss"))
        .map(|f| format!("{dir}/{f}"))
        .collect();
    folhas.sort();
    if folhas.is_empty() {
        eprintln!(
            "glacier-ui: a biblioteca `{nome}` declara `styles = \"{pasta}\"`, e não há .gss em {dir}"
        );
    }
    folhas
}

/// Por que um nó não cabe num arquivo de biblioteca: o que só existe para mexer no app
/// inteiro. É a regra da carga e a do `glacier check`.
pub(crate) fn alcanca_o_app(no: &NodeType) -> Option<String> {
    match no {
        NodeType::Link { global: true, .. } | NodeType::Style { scoped: false, .. } => {
            Some("`global = true` alcançaria o app inteiro".to_string())
        }
        NodeType::Link { rel, .. } if matches!(rel.as_str(), "theme" | "style" | "data") => {
            Some(format!("`link(rel = {rel})` alcançaria o app inteiro"))
        }
        _ => None,
    }
}

/// O estado de uma biblioteca que o app referencia.
#[derive(Debug, PartialEq)]
pub(crate) enum Estado {
    Pronta,
    /// Sem `glacier-lib.toml`: não foi baixada (ou a pasta está vazia).
    Ausente,
    /// Está lá, mas não serve; a mensagem diz por quê.
    Recusada(String),
}

/// Confere se a biblioteca está na pasta, se o nome bate e se este motor a atende.
pub(crate) fn estado(nome: &str, assets: &dyn AssetSource) -> Estado {
    let Some(m) = manifesto(nome, assets) else {
        return Estado::Ausente;
    };
    let onde = format!("{}/{nome}/{MANIFESTO}", raiz());
    if m.name != nome {
        return Estado::Recusada(format!(
            "{onde}: `name = \"{}\"` não é o nome da pasta (`{nome}`)",
            m.name
        ));
    }
    match motor_recusado(&m) {
        None => Estado::Pronta,
        Some(motivo) => Estado::Recusada(format!("{onde}: {motivo}")),
    }
}

/// Por que o `glacier = "…"` do manifesto recusa este motor.
pub(crate) fn motor_recusado(m: &Manifesto) -> Option<String> {
    let atual = env!("CARGO_PKG_VERSION");
    let pedido = m.glacier.as_deref()?;
    match atende(pedido, atual) {
        Some(true) => None,
        Some(false) => Some(format!(
            "a biblioteca `{}` pede o glacier-ui {pedido}, e este app usa o {atual}",
            m.name
        )),
        None => Some(format!(
            "`glacier = \"{pedido}\"` não é um mínimo como \">=0.193\""
        )),
    }
}

/// `atual` satisfaz `">=X.Y[.Z]"`? `None` quando o pedido não tem essa forma.
fn atende(pedido: &str, atual: &str) -> Option<bool> {
    let numeros = |v: &str| -> Option<[u32; 3]> {
        let mut out = [0; 3];
        let v = v.split(['-', '+']).next()?;
        for (i, parte) in v.split('.').enumerate() {
            *out.get_mut(i)? = parte.trim().parse().ok()?;
        }
        Some(out)
    };
    Some(numeros(atual)? >= numeros(pedido.trim().strip_prefix(">=")?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asset_source::EmbeddedAssets;

    static LIB: &[(&str, &[u8])] = &[
        (
            ".glacier/libs/ui-kit/glacier-lib.toml",
            b"name = \"ui-kit\" # o nome\nversion = \"1.0.0\"\ncomponents = \"components\"\nluau = 'luau'\nfuturo = [1]\n[outra]\nname = \"x\"\n",
        ),
        (".glacier/libs/ui-kit/components/a.gv", b""),
        (".glacier/libs/ui-kit/solto.gv", b""),
        (".glacier/libs/velha/glacier-lib.toml", b"name = \"velha\"\nglacier = \">=99.0\"\n"),
        (".glacier/libs/torta/glacier-lib.toml", b"name = \"torta\"\nglacier = \"^1\"\n"),
        (".glacier/libs/outra/glacier-lib.toml", b"name = \"nome-diferente\"\n"),
    ];

    #[test]
    fn o_arroba_vira_o_arquivo_da_biblioteca() {
        let a = EmbeddedAssets::new(LIB);
        let r = |h: &str| resolve(h, &a);
        assert_eq!(
            r("@ui-kit/a.gv").as_deref(),
            Some(".glacier/libs/ui-kit/components/a.gv")
        );
        assert_eq!(
            r("@ui-kit/solto.gv").as_deref(),
            Some(".glacier/libs/ui-kit/solto.gv")
        );
        // Não existe: o erro cita onde deveria estar.
        assert_eq!(
            r("@ui-kit/falta.gv").as_deref(),
            Some(".glacier/libs/ui-kit/components/falta.gv")
        );
        assert_eq!(r("views/a.gv"), None);
        assert_eq!(r("@Ui Kit/a.gv"), None);
        assert_eq!(
            r("@ui-kit/../../../segredo.gv"),
            None,
            "não sai da pasta dela"
        );
    }

    #[test]
    fn um_arquivo_sabe_de_que_biblioteca_e() {
        assert_eq!(
            dona("./.glacier/libs/ui-kit/components/a.gv").as_deref(),
            Some("ui-kit")
        );
        assert_eq!(dona("views/a.gv"), None);
        assert_eq!(dona(".glacier/libs-x/ui-kit/a.gv"), None);
    }

    #[test]
    fn estado_distingue_ausente_de_recusada() {
        let a = EmbeddedAssets::new(LIB);
        assert_eq!(estado("ui-kit", &a), Estado::Pronta);
        assert_eq!(estado("sumiu", &a), Estado::Ausente);
        for (nome, trecho) in [
            ("velha", ">=99.0"),
            ("torta", "não é um mínimo"),
            ("outra", "nome-diferente"),
        ] {
            match estado(nome, &a) {
                Estado::Recusada(m) => assert!(m.contains(trecho), "{m}"),
                outro => panic!("{nome}: {outro:?}"),
            }
        }
    }

    #[test]
    fn versao_minima_compara_numero_e_nao_texto() {
        assert_eq!(atende(">=0.9", "0.193.0"), Some(true));
        assert_eq!(atende(">= 0.193.1", "0.193.0"), Some(false));
        assert_eq!(atende("0.193", "0.193.0"), None);
    }
}
