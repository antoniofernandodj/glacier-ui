//! `docs/PLANO_CHAVE_MATCH_COMPUTED.md`: a `key` como identidade do item, o
//! `match` e o `computed`, pela árvore avaliada.

use glacier_ui::{GlacierUI, NodeType, UiNode, gv};

fn pasta(nome: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("glacier_chave_{}_{nome}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn motor_com(nome: &str, src: &str) -> GlacierUI {
    let path = pasta(nome).join(format!("{nome}.gv"));
    std::fs::write(&path, src).unwrap();
    let mut motor = GlacierUI::new();
    motor
        .register_component(nome, path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{nome}: {e}"));
    motor
}

fn anda<'a>(no: &'a UiNode, f: &mut dyn FnMut(&'a UiNode)) {
    f(no);
    for c in &no.children {
        anda(c, f);
    }
}

fn textos(m: &mut GlacierUI, nome: &str) -> Vec<String> {
    let mut out = Vec::new();
    anda(m.evaluated(nome).unwrap(), &mut |n| {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
    });
    out
}

/// O id de instância de cada botão cujo dono tem `state`, na ordem da árvore.
fn instancias(m: &mut GlacierUI, nome: &str) -> Vec<String> {
    let mut out = Vec::new();
    anda(m.evaluated(nome).unwrap(), &mut |n| {
        if let NodeType::Button {
            on_click: Some(a), ..
        } = &n.kind
            && let Some((_, resto)) = a.split_once("@@")
        {
            out.push(resto.split("::").next().unwrap_or_default().to_string());
        }
    });
    out
}

fn todos_distintos(ids: &[String]) -> bool {
    let unicos: std::collections::HashSet<&String> = ids.iter().collect();
    unicos.len() == ids.len()
}

/// Um app com um componente `Chip` que tem `state`, usado pela `tela` dada.
fn app_com_chip(nome: &str, tela: &str) -> GlacierUI {
    let dir = pasta(nome);
    std::fs::write(
        dir.join("chip.gv"),
        r#"component {
  props { prop(name = rotulo) }
  state { aberto = false }
  column {
    button("t", on_click = alterna())
    text("@rotulo=@aberto")
  }
}
"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("grupo.gv"),
        r#"component {
  link(rel = import, href = "chip.gv", as = Chip)
  props { prop(name = nome) prop(name = itens) }
  column {
    each @itens as i {
      Chip(rotulo = "@nome/@i.id")
    }
  }
}
"#,
    )
    .unwrap();
    let app = dir.join("app.gv");
    std::fs::write(
        &app,
        format!(
            r#"app(id = {nome}) {{
  resources {{
    link(rel = import, href = "chip.gv", as = Chip)
    link(rel = import, href = "grupo.gv", as = Grupo)
  }}
  screen(name = {nome}, initial = true) {{
    column {{
      {tela}
    }}
  }}
}}
"#
        ),
    )
    .unwrap();
    let mut motor = GlacierUI::new();
    motor.register_app(app.to_str().unwrap()).unwrap();
    motor
}

const GRUPOS: &str =
    r#"[{"id":"A","itens":[{"id":"1"},{"id":"2"}]},{"id":"B","itens":[{"id":"1"},{"id":"2"}]}]"#;

#[test]
fn each_com_key_aninhado_nao_divide_estado() {
    let mut m = app_com_chip(
        "aninhado",
        r#"each @grupos as g (key = id) {
        column {
          each @g.itens as i (key = id) { Chip(rotulo = "@g.id/@i.id") }
        }
      }"#,
    );
    m.define_data("grupos", GRUPOS);
    let ids = instancias(&mut m, "aninhado");
    assert_eq!(ids.len(), 4);
    assert!(todos_distintos(&ids), "{ids:?}");
}

#[test]
fn each_sem_key_dentro_de_item_com_key_nao_divide_estado() {
    let mut m = app_com_chip(
        "solto",
        r#"each @grupos as g (key = id) { Grupo(nome = "@g.id", itens = @g.itens) }"#,
    );
    m.define_data("grupos", GRUPOS);
    let ids = instancias(&mut m, "solto");
    assert_eq!(ids.len(), 4);
    assert!(todos_distintos(&ids), "{ids:?}");
}

#[test]
fn o_estado_segue_o_item_ao_reordenar_e_inserir_no_topo() {
    let mut m = app_com_chip(
        "ordem",
        r#"each @lista as i (key = id) { Chip(rotulo = "@i.id") }"#,
    );
    m.define_data("lista", r#"[{"id":1},{"id":2}]"#);
    let antes = instancias(&mut m, "ordem");
    m.define_value(&format!("__estado.{}.aberto", antes[1]), true);
    assert_eq!(textos(&mut m, "ordem"), ["1=false", "2=true"]);

    m.define_data("lista", r#"[{"id":2},{"id":1}]"#);
    assert_eq!(textos(&mut m, "ordem"), ["2=true", "1=false"]);
    assert_eq!(
        instancias(&mut m, "ordem"),
        [antes[1].clone(), antes[0].clone()]
    );

    m.define_data("lista", r#"[{"id":3},{"id":2},{"id":1}]"#);
    assert_eq!(textos(&mut m, "ordem"), ["3=false", "2=true", "1=false"]);
}

#[test]
fn key_repetida_nao_divide_estado() {
    let mut m = app_com_chip(
        "repetida",
        r#"each @lista as i (key = id) { Chip(rotulo = "@i.id") }"#,
    );
    m.define_data("lista", r#"[{"id":"x"},{"id":"x"}]"#);
    let ids = instancias(&mut m, "repetida");
    assert!(todos_distintos(&ids), "{ids:?}");
}

#[test]
fn key_numerica_entra_na_ordem_do_arrasto() {
    let mut m = motor_com(
        "arrasto",
        r#"component {
  column {
    each @lista as i (key = id, on_reorder = reordenar()) {
      row { text(@i.id, drag_handle = true) }
    }
  }
}
"#,
    );
    m.define_data("lista", r#"[{"id":7},{"id":9}]"#);
    let mut ordens = Vec::new();
    anda(m.evaluated("arrasto").unwrap(), &mut |n| {
        if let Some(o) = n.drag_order() {
            ordens.push(o.to_vec());
        }
    });
    assert_eq!(ordens.first().unwrap(), &["7", "9"]);
}

const MATCH: &str = r#"component {
  column {
    match @estado {
      "erro" { text("falhou") }
      "ok", "live" { text("no ar") }
      3 { text("tres") }
      true { text("sim") }
      else { text("parado") }
    }
    text("fim")
  }
}
"#;

#[test]
fn match_escolhe_um_ramo() {
    let mut m = motor_com("casa", MATCH);
    for (valor, esperado) in [
        ("erro", "falhou"),
        ("ok", "no ar"),
        ("live", "no ar"),
        ("outro", "parado"),
    ] {
        m.define_data("estado", valor);
        assert_eq!(textos(&mut m, "casa"), [esperado, "fim"], "{valor}");
    }
    m.define_value("estado", 3);
    assert_eq!(textos(&mut m, "casa"), ["tres", "fim"]);
    m.define_value("estado", true);
    assert_eq!(textos(&mut m, "casa"), ["sim", "fim"]);
}

#[test]
fn match_mal_escrito_e_erro_de_parse() {
    for (src, pedaco) in [
        (r#"match @x { "a" { } "a" { } }"#, "duas vezes"),
        (r#"match @x { @y { } }"#, "não é um padrão"),
        (r#"match @x { else { } }"#, "sem nenhum padrão"),
        (r#"match @x { "a" { } else { } "b" { } }"#, "último ramo"),
        (r#"match @x { }"#, "sem nenhum ramo"),
    ] {
        let erro = gv::desugar(&format!("component {{ column {{ {src} }} }}")).expect_err(src);
        assert!(erro.message.contains(pedaco), "{src}: {}", erro.message);
    }
}

const COMPUTED: &str = r#"component {
  resources {
    style { .nada { spacing: 3; } .algo { spacing: 9; } }
  }
  computed {
    total = len(@itens) // quantos
    vazio = @total == 0
    titulo = "@total itens", classe = @vazio ? "nada" : "algo"
  }
  column(class = @classe) {
    text(@titulo)
    text("Nada aqui", if = @vazio)
    if @total > 1 {
      computed { plural = upper("varios") }
      text(@plural)
    }
    each @itens as i (key = id) {
      computed { rotulo = "@i.id de @total" }
      text(@rotulo)
    }
  }
}
"#;

#[test]
fn computed_calcula_encadeia_e_acompanha_o_contexto() {
    let mut m = motor_com("derivado", COMPUTED);
    m.define_data("itens", "[]");
    assert_eq!(textos(&mut m, "derivado"), ["0 itens", "Nada aqui"]);
    assert_eq!(m.evaluated("derivado").unwrap().spacing, Some(3.0));

    m.define_data("itens", r#"[{"id":"a"},{"id":"b"}]"#);
    assert_eq!(
        textos(&mut m, "derivado"),
        ["2 itens", "VARIOS", "a de 2", "b de 2"]
    );
    assert_eq!(m.evaluated("derivado").unwrap().spacing, Some(9.0));

    // O item que não mudou também vê o total novo (o cache não o prende).
    m.define_data("itens", r#"[{"id":"a"},{"id":"b"},{"id":"c"}]"#);
    assert_eq!(
        textos(&mut m, "derivado"),
        ["3 itens", "VARIOS", "a de 3", "b de 3", "c de 3"]
    );
}

#[test]
fn computed_de_componente_enxerga_a_prop_e_o_global() {
    let dir = pasta("prop");
    std::fs::write(
        dir.join("selo.gv"),
        r#"component {
  props { prop(name = n, type = number) }
  computed { soma = "@n/@teto", cheio = @n >= @teto }
  column {
    text(@soma)
    text("cheio", if = @cheio)
  }
}
"#,
    )
    .unwrap();
    let app = dir.join("app.gv");
    std::fs::write(
        &app,
        r#"app(id = prop) {
  resources { link(rel = import, href = "selo.gv", as = Selo) }
  screen(name = prop, initial = true) {
    computed { dois = 2 }
    column {
      Selo(n = 1)
      Selo(:n = @dois)
    }
  }
}
"#,
    )
    .unwrap();
    let mut m = GlacierUI::new();
    m.register_app(app.to_str().unwrap()).unwrap();
    m.define_value("teto", 5);
    assert_eq!(textos(&mut m, "prop"), ["1/5", "2/5"]);
    m.define_value("teto", 2);
    assert_eq!(textos(&mut m, "prop"), ["1/2", "2/2", "cheio"]);
}

#[test]
fn computed_mal_usado_e_erro_de_parse() {
    for (src, pedaco) in [
        ("computed { a = 1, a = 2 }", "duas vezes"),
        ("computed { a = }", "sem expressão"),
        ("computed { a }", "nome = expressão"),
        (
            "computed { a = 1 }\n textinput(::value = @a)",
            "é um computed",
        ),
    ] {
        let erro = gv::desugar(&format!("component {{ column {{ {src} }} }}")).expect_err(src);
        assert!(erro.message.contains(pedaco), "{src}: {}", erro.message);
    }
}

#[test]
fn match_e_computed_continuam_valendo_como_nome_de_tag() {
    let xml = gv::desugar("component { column { match(x = 1)\n computed(y = 2) } }").unwrap();
    assert!(xml.contains("<match"), "{xml}");
    assert!(xml.contains("<computed y="), "{xml}");
}
