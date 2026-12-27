//! `flow(virtualize = …, item_width = …)`: as duas medidas chegam à árvore avaliada, também
//! quando vêm do contexto, e o `flow` sem elas continua o de sempre.

use glacier_ui::parser::NodeType;
use glacier_ui::{AssetSource, EmbeddedAssets, GlacierUI, UiNode};
use std::sync::Arc;

static ARQUIVOS: &[(&str, &[u8])] = &[(
    "grade.gv",
    b"component {
  column {
    flow(spacing = 8, virtualize = 90, item_width = 60) {
      each @itens as i (key = id) { text(@i.nome) }
    }
    flow(spacing = 8, virtualize = @altura, item_width = @largura) {
      each @itens as i (key = id) { text(@i.nome) }
    }
    flow(spacing = 8, row_spacing = 4) {
      each @itens as i (key = id) { text(@i.nome) }
    }
  }
}",
)];

fn medidas(no: &UiNode, out: &mut Vec<(Option<f32>, Option<f32>, usize)>) {
    if let NodeType::Flow { item_width, .. } = &no.kind {
        out.push((no.virtualize, *item_width, no.children.len()));
    }
    no.children.iter().for_each(|c| medidas(c, out));
}

#[test]
fn as_medidas_chegam_a_arvore_avaliada() {
    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(ARQUIVOS));
    let mut motor = GlacierUI::new().with_asset_source(assets);
    let itens: Vec<_> = (0..40)
        .map(|i| serde_json::json!({ "id": i, "nome": format!("n{i}") }))
        .collect();
    motor.define_data("itens", &serde_json::Value::from(itens).to_string());
    motor.define_data("altura", "237");
    motor.define_data("largura", "134");
    motor.register_component("grade", "grade.gv").unwrap();
    motor.navigate_to("grade");

    let mut vistas = Vec::new();
    medidas(motor.evaluated("grade").unwrap(), &mut vistas);
    assert_eq!(
        vistas,
        [
            (Some(90.0), Some(60.0), 40),
            (Some(237.0), Some(134.0), 40),
            (None, None, 40),
        ]
    );
    // E a tela monta com elas.
    assert!(motor.render("grade").is_ok());
}
