//! `scrollable(on_end = …, end_margin = …, has_more = …)`: os três chegam à árvore avaliada, com o
//! `has_more` já resolvido. Quando o aviso sai está nos testes de `src/smooth_scroll.rs`.

use glacier_ui::parser::NodeType;
use glacier_ui::{AssetSource, EmbeddedAssets, GlacierUI, UiNode};
use std::sync::Arc;

static ARQUIVOS: &[(&str, &[u8])] = &[(
    "lista.gv",
    b"component {
  column {
    scrollable(on_end = mais(), end_margin = 250, :has_more = @tem_mais && !@carregando) {
      text(\"a\")
    }
    scrollable { text(\"b\") }
  }
}",
)];

fn fins(no: &UiNode, out: &mut Vec<(String, f32, Option<String>)>) {
    if let NodeType::Scrollable {
        on_end,
        end_margin,
        has_more,
        ..
    } = &no.kind
    {
        out.push((on_end.clone(), *end_margin, has_more.clone()));
    }
    no.children.iter().for_each(|c| fins(c, out));
}

#[test]
fn o_has_more_segue_o_contexto() {
    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(ARQUIVOS));
    let mut motor = GlacierUI::new().with_asset_source(assets);
    motor.register_component("lista", "lista.gv").unwrap();
    motor.navigate_to("lista");
    for (carregando, espera) in [(false, "true"), (true, "false")] {
        motor.define_value("tem_mais", true);
        motor.define_value("carregando", carregando);
        motor.reevaluate_all().unwrap();
        let mut vistos = Vec::new();
        fins(motor.evaluated("lista").unwrap(), &mut vistos);
        assert_eq!(vistos.len(), 2);
        assert!(vistos[0].0.contains("mais"), "{}", vistos[0].0);
        assert_eq!(vistos[0].1, 250.0);
        assert_eq!(vistos[0].2.as_deref(), Some(espera));
        assert_eq!(vistos[1], (String::new(), 600.0, None));
        assert!(motor.render("lista").is_ok());
    }
}
