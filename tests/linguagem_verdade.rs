//! A verdade vem do **tipo** (0.172): falso é o bool `false`, o número `0`,
//! `null`/ausente, a lista ou o objeto vazio e o texto `""`. Todo outro texto é
//! verdadeiro. Estes testes olham a árvore avaliada pelos caminhos em que o tipo
//! se perderia: item de `each`, campo aninhado, prop, `default`, `spread`,
//! `state`, escrita de widget e `hidden`/`disabled`.

use glacier_ui::widget::{EngineMessage, InputKind};
use glacier_ui::{GlacierUI, NodeType, UiNode};

fn motor_com(nome: &str, gv: &str) -> GlacierUI {
    let dir = std::env::temp_dir().join(format!("glacier_verdade_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let caminho = dir.join(format!("{nome}.gv"));
    std::fs::write(&caminho, gv).unwrap();
    let mut m = GlacierUI::new();
    m.register_component(nome, caminho.to_str().unwrap())
        .unwrap();
    m.set_initial_screen(nome);
    m
}

fn textos(m: &mut GlacierUI, tela: &str) -> Vec<String> {
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            anda(c, out);
        }
    }
    let mut out = Vec::new();
    anda(m.evaluated(tela).unwrap(), &mut out);
    out
}

#[test]
fn texto_que_parece_falso_e_verdadeiro_e_o_valor_tipado_nao() {
    let mut m = motor_com(
        "tabela",
        r#"component {
  column {
    if @v {
      text("sim")
    } else {
      text("nao")
    }
  }
}
"#,
    );
    for t in ["0", "false", "null", "[]", "{}", "off", "não"] {
        m.define_data("v", t);
        assert_eq!(textos(&mut m, "tabela"), ["sim"], "texto {t:?}");
    }
    m.define_data("v", "");
    assert_eq!(textos(&mut m, "tabela"), ["nao"]);
    m.define_value("v", false);
    assert_eq!(textos(&mut m, "tabela"), ["nao"]);
    // O mesmo texto de exibição, tipo diferente: o cache não pode confundir.
    m.define_data("v", "false");
    assert_eq!(textos(&mut m, "tabela"), ["sim"]);
    m.define_value("v", 0.0);
    assert_eq!(textos(&mut m, "tabela"), ["nao"]);
    m.define_value("v", serde_json::json!([]));
    assert_eq!(textos(&mut m, "tabela"), ["nao"]);
    m.define_value("v", serde_json::json!({}));
    assert_eq!(textos(&mut m, "tabela"), ["nao"]);
    m.define_value("v", serde_json::json!({ "a": 1 }));
    assert_eq!(textos(&mut m, "tabela"), ["sim"]);
}

#[test]
fn item_de_each_e_campo_aninhado_chegam_com_tipo() {
    let mut m = motor_com(
        "itens",
        r#"component {
  column {
    each @linhas as r {
      text("{@r.nome}:flag", if = @r.flag)
      text("{@r.nome}:conta", if = @r.n)
      text("{@r.nome}:fundo", if = @r.a.b)
      text("{@r.nome}:nulo", if = @r.z)
    }
    text("obj", if = @cfg.ligado)
  }
}
"#,
    );
    m.define_value(
        "linhas",
        serde_json::json!([
            { "nome": "x", "flag": false, "n": 0, "a": { "b": false }, "z": null },
            { "nome": "y", "flag": "false", "n": "0", "a": { "b": true }, "z": null },
        ]),
    );
    m.define_value("cfg", serde_json::json!({ "ligado": false }));
    assert_eq!(textos(&mut m, "itens"), ["y:flag", "y:conta", "y:fundo"]);
}

#[test]
fn prop_default_e_spread_levam_o_tipo_para_dentro_do_componente() {
    let dir = std::env::temp_dir().join(format!("glacier_verdade_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("marca.gv"),
        r#"component {
  props {
    prop(name = nome)
    prop(name = on, default = false)
    prop(name = rotulo, type = string, default = "0")
  }
  column {
    text("@nome:on", if = @on)
    text("@nome:rotulo", if = @rotulo)
  }
}
"#,
    )
    .unwrap();
    let mut m = motor_com(
        "usa",
        r#"component {
  resources {
    link(rel = import, href = "marca.gv", as = Marca)
  }
  column {
    Marca(nome = chave, on = @desligado)
    Marca(nome = literal, on = false)
    Marca(nome = padrao)
    Marca(nome = texto, on = @palavra)
    Marca(spread = @obj)
  }
}
"#,
    );
    m.define_value("desligado", false);
    m.define_data("palavra", "false");
    m.define_value("obj", serde_json::json!({ "nome": "spread", "on": false }));
    assert_eq!(
        textos(&mut m, "usa"),
        [
            "chave:rotulo",
            "literal:rotulo",
            "padrao:rotulo",
            "texto:on",
            "texto:rotulo",
            "spread:rotulo"
        ]
    );
}

#[test]
fn hidden_disabled_e_escrita_de_widget() {
    let mut m = motor_com(
        "widget",
        // Com um `script`, a tela tem dono: sem ele a ação do widget não grava.
        r#"component {
  resources {
    script """
      function salvar() end
    """
  }
  column {
    checkbox(label = "x", ::checked = @marcado)
    button("salvar", disabled = @marcado, on_click = salvar())
  }
}
"#,
    );
    let desabilitado = |m: &mut GlacierUI| m.evaluated("widget").unwrap().children[1].disabled;
    for (valor, esperado) in [("false", false), ("true", true), ("false", false)] {
        let _ = m.dispatch(&EngineMessage::UiInputTyped {
            action: "marcado".to_string(),
            value: valor.to_string(),
            kind: InputKind::Bool,
        });
        assert_eq!(desabilitado(&mut m), Some(esperado), "checkbox → {valor}");
    }
    m.define_data("marcado", "false");
    assert_eq!(desabilitado(&mut m), Some(true), "texto não vazio liga");
}
