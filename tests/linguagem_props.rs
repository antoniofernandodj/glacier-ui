//! Fase 3 do `docs/PLANO_LINGUAGEM_GV_GSS.md`: props tipados.

use glacier_ui::{GlacierUI, NodeType, UiNode};

fn textos(no: &UiNode) -> Vec<String> {
    let mut out = Vec::new();
    fn anda(no: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &no.kind {
            out.push(content.clone());
        }
        for c in &no.children {
            anda(c, out);
        }
    }
    anda(no, &mut out);
    out
}

fn tela(nome: &str, uso: &str) -> Result<GlacierUI, String> {
    let d = std::env::temp_dir().join(format!("glacier_linguagem_props_{nome}"));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("selo.component.gv"),
        r#"component {
  props {
    prop(name = rotulo, type = string)
    prop(name = ativo, type = bool, default = false)
    prop(name = total, type = number, default = 0)
  }
  column {
    text("@rotulo", if = @ativo)
    text("{@total > 9 ? '9+' : @total}")
  }
}
"#,
    )
    .unwrap();
    std::fs::write(
        d.join(format!("{nome}.gv")),
        format!(
            "component {{\n  resources {{\n    link(rel = import, href = \"selo.component.gv\", as = Selo)\n  }}\n  column {{\n    {uso}\n  }}\n}}\n"
        ),
    )
    .unwrap();
    let mut m = GlacierUI::new();
    m.register_component(nome, d.join(format!("{nome}.gv")).to_str().unwrap())
        .map_err(|e| e.to_string())?;
    m.evaluated(nome).map_err(|e| e.to_string())?;
    Ok(m)
}

#[test]
fn prop_bool_funciona_sem_comparar_com_texto() {
    let mut m = tela(
        "props_ok",
        r#"Selo(rotulo = "Novo", ativo = true, total = 12)"#,
    )
    .unwrap();
    assert_eq!(textos(m.evaluated("props_ok").unwrap()), ["Novo", "9+"]);
}

#[test]
fn literal_do_tipo_errado_e_erro() {
    let e = tela("props_ruim", r#"Selo(rotulo = "x", ativo = talvez)"#)
        .err()
        .unwrap();
    assert!(e.contains("tipo bool") && e.contains("talvez"), "{e}");
    let e = tela("props_ruim2", r#"Selo(rotulo = "x", total = muitos)"#)
        .err()
        .unwrap();
    assert!(e.contains("tipo number"), "{e}");
}

#[test]
fn valor_do_contexto_do_tipo_errado_so_avisa() {
    // Dado de tempo de execução: avisa no stderr, não derruba a tela.
    let m = tela("props_ctx", r#"Selo(rotulo = "x", total = @n)"#);
    assert!(m.is_ok(), "{:?}", m.err());
}

#[test]
fn tipo_desconhecido_e_erro_de_parse() {
    let src = "component {\n  props {\n    prop(name = x, type = inteiro)\n  }\n  column\n}\n";
    let e = UiNode::parse_gv_in(src, Some("t.gv"))
        .unwrap_err()
        .to_string();
    assert!(e.contains("tipo 'inteiro' desconhecido"), "{e}");
}

fn acoes(no: &UiNode, out: &mut Vec<(String, String)>) {
    if let NodeType::Button {
        text,
        on_click: Some(a),
        ..
    } = &no.kind
    {
        out.push((text.clone(), a.clone()));
    }
    for c in &no.children {
        acoes(c, out);
    }
}

/// O exemplo `tela_tipada`, clicado: a lista tipada, o `Servico?` nulo e a ação que
/// atravessa uma prop.
#[test]
fn tela_tipada_carrega_escolhe_e_fecha() {
    let mut m = GlacierUI::new();
    m.register_component("painel", "examples/tela_tipada/painel.component.gv")
        .unwrap();
    m.set_initial_screen("painel");
    let clica = |m: &mut GlacierUI, rotulo: &str| {
        let mut a = Vec::new();
        acoes(m.evaluated("painel").unwrap(), &mut a);
        let acao = a.iter().find(|(r, _)| r == rotulo).expect(rotulo).1.clone();
        let _ = m.dispatch(&glacier_ui::EngineMessage::UiClick(acao));
        textos(m.evaluated("painel").unwrap())
    };
    let vazio = "Nenhum serviço escolhido";
    let t = clica(&mut m, "Carregar");
    assert_eq!(
        t,
        [
            "Serviços",
            "api",
            "no ar",
            "fila",
            "falhou",
            "painel",
            "parado",
            vazio
        ]
    );
    let t = clica(&mut m, "Detalhes");
    assert_eq!(t[7..], ["api", "Porta: 8080"], "{t:?}");
    let t = clica(&mut m, "Fechar");
    assert_eq!(t[7..], [vazio], "{t:?}");
    clica(&mut m, "Detalhes");
    let t = clica(&mut m, "Parar todos");
    assert_eq!(
        t[2..],
        ["parado", "fila", "parado", "painel", "parado", vazio]
    );
}

/// `spec: { … } = {}` é o objeto vazio, e não um buraco sem expressão.
#[test]
fn prop_com_padrao_de_objeto_vazio() {
    let d = std::env::temp_dir().join("glacier_linguagem_props_objeto_vazio");
    std::fs::create_dir_all(&d).unwrap();
    let ficha = r#"component {
  props {
    spec: { [string]: any } = {}
  }
  column {
    text("{json(@spec)}")
    text("vazio", if = @spec is empty)
    text("nome @spec.nome", if = !(@spec is empty))
  }
}
"#;
    let pai = r#"component {
  resources {
    link(rel = import, href = "ficha.component.gv", as = Ficha)
  }
  column {
    Ficha
    Ficha(spec = @cheio)
  }
}
"#;
    std::fs::write(d.join("ficha.component.gv"), ficha).unwrap();
    std::fs::write(d.join("pai.gv"), pai).unwrap();
    let mut m = GlacierUI::new();
    m.define_value("cheio", serde_json::json!({ "nome": "api" }));
    m.register_component("pai", d.join("pai.gv").to_str().unwrap())
        .unwrap();
    assert_eq!(
        textos(m.evaluated("pai").unwrap()),
        ["[{}]", "vazio", r#"[{"nome":"api"}]"#, "nome api"]
    );
}
