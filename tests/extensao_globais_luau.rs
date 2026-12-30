//! Amarra as duas listas fechadas que descrevem a mesma coisa: os globais que o
//! motor injeta (declarados no `glacier.d.luau` do preset) e os que a extensão do
//! `.gv` realça como tal (`glacier-luau.tmLanguage.json`).
//!
//! Elas divergiram em silêncio: a de realce tinha 15 nomes contra 76 declarados,
//! então `media.width`, `app.emit` e até `app_reset()` — API pública desde a 0.183 —
//! apareciam como texto comum dentro do `script` de um `.gv`. Quem escreveu a lista
//! nova de tipos não sabia que existia uma segunda.

const PRESET: &str = "crates/glacier-cli/templates/_comum/views/scripts/glacier.d.luau";
const GRAMATICA: &str = "editors/vscode-gv/syntaxes/glacier-luau.tmLanguage.json";

/// O DSL de teste só existe em `*.test.luau`, fora do `script` de um `.gv`, e por
/// isso fica de fora do realce embutido de propósito.
fn e_de_teste(nome: &str) -> bool {
    nome.starts_with("assert_")
        || matches!(
            nome,
            "fail" | "new" | "viewmodel_test" | "component" | "each" | "value" | "vm" | "viewmodel"
        )
}

#[test]
fn globais_do_preset_estao_no_realce_luau() {
    let preset = std::fs::read_to_string(PRESET).expect(PRESET);
    let gramatica = std::fs::read_to_string(GRAMATICA).expect(GRAMATICA);

    // `declare ctx:` e `declare function fetch(url, …)` — o nome é o primeiro
    // identificador depois de `declare` (com o `function` opcional no meio).
    let declarados: Vec<String> = preset
        .lines()
        .filter_map(|l| l.strip_prefix("declare "))
        .map(|r| {
            r.trim_start_matches("function ")
                .split([':', '('])
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .collect();

    // A linha da regra: `"match": "\\b(ctx|console|…)\\b(?=\\s*[.:(\\[])"`.
    let linha = gramatica
        .lines()
        .find(|l| l.contains("\"match\"") && l.contains("open_window"))
        .expect("a regra de globais do motor sumiu da gramática de Luau");
    // No JSON cada barra vem dobrada: os bytes são `\\b(ctx|…)\\b`.
    let agulha = "\\\\b(";
    let ini = linha.find(agulha).expect("alternância de globais sem '('") + agulha.len();
    let fim = linha[ini..]
        .find(')')
        .expect("alternância de globais sem ')'");
    let realcados: Vec<&str> = linha[ini..ini + fim].split('|').collect();

    // Guarda contra o teste passar porque uma das duas listas esvaziou.
    assert!(
        declarados.len() > 50,
        "o preset declara pouco: {}",
        declarados.len()
    );
    assert!(
        realcados.len() > 40,
        "a gramática realça pouco: {}",
        realcados.len()
    );

    let faltando: Vec<&String> = declarados
        .iter()
        .filter(|n| !e_de_teste(n) && !realcados.contains(&n.as_str()))
        .collect();
    assert!(
        faltando.is_empty(),
        "estes globais o motor injeta e o preset tipa, mas a extensão do `.gv` não \
         realça como tal (fica com cara de função do app): {faltando:?}"
    );
}
