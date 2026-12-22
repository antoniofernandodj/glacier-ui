//! As traduções de uma biblioteca num app **sem** catálogo próprio. Binário à parte: o
//! catálogo é global ao processo, e aqui nenhum app pode ter carregado o dele antes.

use glacier_ui::parser::NodeType;
use glacier_ui::{EmbeddedAssets, GlacierUI, i18n};
use std::sync::Arc;

static APP: &[(&str, &[u8])] = &[
    (
        ".glacier/libs/kit/glacier-lib.toml",
        b"name = \"kit\"\nlocales = \"locales\"\n",
    ),
    (
        ".glacier/libs/kit/a.gv",
        b"component { text(t(\"kit.itens\", n = @n)) }",
    ),
    (
        ".glacier/libs/kit/locales/en.json",
        b"{\"itens\": {\"one\": \"{n} item\", \"other\": \"{n} items\"}, \"so_en\": \"only\"}",
    ),
    (
        ".glacier/libs/kit/locales/pt-BR.json",
        b"{\"itens\": {\"one\": \"{n} item\", \"other\": \"{n} itens\"}}",
    ),
    (
        "tela.gv",
        b"screen { resources { link(rel = import, href = \"@kit/a.gv\", as = A) } A() }",
    ),
];

#[test]
fn biblioteca_traduz_num_app_sem_catalogo() {
    let mut m = GlacierUI::new().with_asset_source(Arc::new(EmbeddedAssets::new(APP)));
    m.define_data("n", "3");
    m.register_component("tela", "tela.gv").unwrap();
    assert_eq!(i18n::available(), ["en", "pt-br"]);

    let mut texto = |locale: &str| {
        m.define_data("__locale", locale);
        m.set_initial_screen("tela");
        fn acha(n: &glacier_ui::UiNode) -> Option<String> {
            match &n.kind {
                NodeType::Text { content, .. } => Some(content.clone()),
                _ => n.children.iter().find_map(acha),
            }
        }
        acha(m.evaluated("tela").unwrap()).unwrap()
    };
    assert_eq!(texto("pt-br"), "3 itens");
    assert_eq!(texto("en"), "3 items");
    // Idioma que ela não tem: sai em inglês, e não a chave crua.
    assert_eq!(texto("ja"), "3 items");

    let t = |l: &str, k: &str| i18n::translate(l, k, &Default::default());
    assert_eq!(t("pt-BR", "kit.so_en"), "only");
    assert_eq!(t("en", "kit.nada"), "kit.nada");
    assert_eq!(t("en", "so_en"), "so_en", "sem o nome dela, é chave do app");

    // O app ganha um catálogo depois: as locales oferecidas passam a ser as dele, e a
    // frase que ele troca vale no idioma em que trocou.
    i18n::load_json("pt-BR", r#"{"kit": {"so_en": "só"}}"#).unwrap();
    assert_eq!(i18n::available(), ["pt-br"]);
    assert_eq!(t("pt-BR", "kit.so_en"), "só");
    assert_eq!(t("en", "kit.so_en"), "only");
}
