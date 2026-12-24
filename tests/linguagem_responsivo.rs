use glacier_ui::stylesheet::StyleSheet;
use glacier_ui::{NodeType, StyleContext, UiNode, eval};
use std::collections::HashMap;

static VAZIO: std::sync::LazyLock<HashMap<String, Vec<StyleSheet>>> =
    std::sync::LazyLock::new(HashMap::new);

fn styles<'a>(sheets: &'a [StyleSheet], viewport: Option<(f32, f32)>) -> StyleContext<'a> {
    StyleContext {
        global: sheets,
        by_component: &VAZIO,
        viewport,
        has_tag_rules: sheets.iter().any(|s| s.has_tag_rules()),
        has_complex_rules: sheets.iter().any(|s| s.has_complex_rules()),
        has_structural: sheets.iter().any(|s| s.has_structural()),
        hover_ancestral: sheets.iter().flat_map(|s| s.compostos_de_hover()).collect(),
        posicao: Default::default(),
        posicao_fixa: Default::default(),
        ancestors: Default::default(),
        pending_root: Default::default(),
        arrasto: Default::default(),
        container: Default::default(),
    }
}

fn avalia(xml: &str, gss: &str, viewport: Option<(f32, f32)>) -> UiNode {
    let sheets = vec![StyleSheet::parse(gss).unwrap()];
    let styles = styles(&sheets, viewport);
    glacier_ui::eval::evaluate_node(
        &UiNode::parse_xml(xml).unwrap(),
        &glacier_ui::ContextMap::default(),
        &HashMap::default(),
        &styles,
        None,
    )
    .unwrap()
}

#[test]
fn direction_do_gss_troca_row_column() {
    let xml = r#"<row class="shell"><text>menu</text><text>conteudo</text></row>"#;
    let gss =
        ".shell { direction: row; } @media (max-width: 720) { .shell { direction: column; } }";
    assert!(matches!(
        avalia(xml, gss, Some((800.0, 600.0))).kind,
        NodeType::Row
    ));
    assert!(matches!(
        avalia(xml, gss, Some((400.0, 800.0))).kind,
        NodeType::Column
    ));

    let inline = r#"<row class="shell" direction="row"><text>a</text></row>"#;
    assert!(matches!(
        avalia(inline, gss, Some((400.0, 800.0))).kind,
        NodeType::Row
    ));
}

#[test]
fn columns_do_gss_vao_ao_grid_e_o_inline_vence() {
    let xml = r#"<grid class="cartoes"><text>a</text></grid>"#;
    let gss = ".cartoes { columns: 3; } @media (breakpoint: tablet) { .cartoes { columns: 2; } } @media (breakpoint: mobile) { .cartoes { columns: 1; } }";
    let arvore = |w: f32| {
        let n = avalia(xml, gss, Some((w, 800.0)));
        match n.kind {
            NodeType::Grid { columns, .. } => columns,
            _ => panic!("era grid"),
        }
    };
    assert_eq!(arvore(400.0), "1");
    assert_eq!(arvore(700.0), "2");
    assert_eq!(arvore(1100.0), "3");

    let n = avalia(
        r#"<grid columns="4" class="cartoes" />"#,
        gss,
        Some((400.0, 800.0)),
    );
    assert!(matches!(n.kind, NodeType::Grid { columns, .. } if columns == "4"));
}

#[test]
fn breakpoint_tambem_vale_no_gss() {
    let xml = r#"<text class="titulo">a</text>"#;
    let gss = "@breakpoints { mobile: 0 600; desktop: 600; } .titulo { size: 24; } @media (breakpoint: mobile) { .titulo { size: 12; } }";
    let n = avalia(xml, gss, Some((599.0, 800.0)));
    assert!(matches!(
        n.kind,
        NodeType::Text {
            size: Some(12.0),
            ..
        }
    ));
    let n = avalia(xml, gss, Some((600.0, 800.0)));
    assert!(matches!(
        n.kind,
        NodeType::Text {
            size: Some(24.0),
            ..
        }
    ));
}

#[test]
fn if_media_escolhe_exatamente_um_ramo() {
    let xml = r#"
      <template if="{@media.between(0, 600)}"><text>mobile</text></template>
      <template else_if="{@media.is('tablet')}"><text>tablet</text></template>
      <template else="true"><text>desktop</text></template>
    "#;
    let gss = "@breakpoints { mobile: 0 600; tablet: 600 1024; desktop: 1024; }";
    let textos = |w: f32| {
        let arvore = avalia(xml, gss, Some((w, 800.0)));
        let mut out = Vec::new();
        fn anda(n: &UiNode, out: &mut Vec<String>) {
            if let NodeType::Text { content, .. } = &n.kind {
                out.push(content.clone());
            }
            for c in &n.children {
                anda(c, out);
            }
        }
        anda(&arvore, &mut out);
        out
    };
    assert_eq!(textos(599.0), vec!["mobile"]);
    assert_eq!(textos(600.0), vec!["tablet"]);
    assert_eq!(textos(1023.0), vec!["tablet"]);
    assert_eq!(textos(1024.0), vec!["desktop"]);
}

#[test]
fn media_no_template_invalida_sem_gss() {
    let mut inputs = glacier_ui::render_inputs::RenderInputs::default();
    let ast =
        UiNode::parse_xml(r#"<template if="{@media.between(0,600)}"><text>m</text></template>"#)
            .unwrap();
    inputs.insert_template("tela".to_string(), ast);
    inputs.install_stylesheet(
        "gss".to_string(),
        StyleSheet::parse(".a { padding: 1; }").unwrap(),
    );
    assert!(
        // Primeiro sai da faixa do default (1280×800), para o próximo resize
        // realmente cruzar o limiar.
        !inputs.set_viewport((700.0, 100.0)),
        "700 e 1280 estão fora de [0,600)"
    );
    assert!(
        inputs.set_viewport((100.0, 100.0)),
        "do default 1280 para a faixa"
    );
    assert!(!inputs.set_viewport((150.0, 100.0)), "continua na faixa");
    assert!(inputs.set_viewport((600.0, 100.0)), "cruzou breakpoint");
}

#[test]
fn leitura_crua_reavalia_todo_resize() {
    let mut inputs = glacier_ui::render_inputs::RenderInputs::default();
    inputs.insert_template(
        "tela".to_string(),
        UiNode::parse_xml(r#"<text>{@media.width} px</text>"#).unwrap(),
    );
    assert!(inputs.set_viewport((100.0, 100.0)));
    assert!(inputs.set_viewport((101.0, 100.0)));
}

#[test]
fn portrait_e_plataforma_sao_media() {
    let xml = r#"<column><template if="{@media.portrait}"><text>alto</text></template></column>"#;
    assert!(matches!(
        avalia(xml, "", Some((400.0, 800.0))).children.first().map(|c| c.kind.clone()),
        Some(NodeType::Text { content, .. }) if content == "alto"
    ));
    assert!(avalia(xml, "", Some((800.0, 400.0))).children.is_empty());

    let xml = r#"<text>{@media.platform}</text>"#;
    if let NodeType::Text { content, .. } = avalia(xml, "", None).kind {
        assert_eq!(content, eval::current_platform());
    } else {
        panic!("era text");
    }
}

#[test]
fn safearea_zero_fora_do_android_e_injetada_vira_padding() {
    glacier_ui::safearea::set(glacier_ui::safearea::Insets::ZERO);
    let xml = r#"<safearea top="true" bottom="true"><text>a</text></safearea>"#;
    let n = UiNode::parse_xml(xml).unwrap();
    assert!(matches!(n.kind, NodeType::Container));
    assert!(
        n.padding
            .as_deref()
            .is_none_or(|p| p.split_whitespace().all(|v| v == "0"))
    );

    glacier_ui::safearea::set(glacier_ui::safearea::Insets {
        top: 24.0,
        bottom: 48.0,
        left: 0.0,
        right: 12.0,
    });
    let xml =
        r#"<safearea top="true" right="true" bottom="true" left="true"><text>a</text></safearea>"#;
    let n = UiNode::parse_xml(xml).unwrap();
    assert_eq!(n.padding.as_deref(), Some("24 12 48 0"));
    glacier_ui::safearea::set(glacier_ui::safearea::Insets::ZERO);
}

#[test]
fn exemplo_empilha_a_shell_pelo_direction_do_gss() {
    // O `direction` tem de valer no exemplo, não só na unidade acima. A árvore
    // avaliada não guarda `class` nem `id` (o motor os consome no `StyleRule`),
    // então a conta que isola o feature é por `NodeType::Row`: o exemplo só tem
    // dois `row` — a `.shell` e o `caixa` do ramo largo — e a faixa mobile é a
    // mesma nos dois. Chegar a zero em 400 px exige que **ambos** tenham
    // virado coluna; sem o `direction` do `.gss` a `.shell` ficaria em linha e
    // a conta pararia em 1, que é justamente o defeito que já houve aqui: a
    // regra declarada na folha, usada por nó nenhum.
    use glacier_ui::EngineMessage;
    let mut motor = glacier_ui::GlacierUI::new();
    motor
        .register_app("examples/responsivo/app.gv")
        .expect("montar o exemplo responsivo");
    motor.set_initial_screen("tela");

    let linhas = |motor: &mut glacier_ui::GlacierUI| -> usize {
        fn conta(n: &glacier_ui::UiNode) -> usize {
            usize::from(matches!(n.kind, glacier_ui::NodeType::Row))
                + n.children.iter().map(conta).sum::<usize>()
        }
        conta(motor.evaluated("tela").expect("avaliar a tela"))
    };

    // Default 1280×800: desktop, os dois lado a lado.
    assert_eq!(linhas(&mut motor), 2, "desktop: shell e caixa em linha");
    let _ = motor.dispatch(&EngineMessage::Viewport {
        width: 400.0,
        height: 800.0,
    });
    assert_eq!(linhas(&mut motor), 0, "mobile: nada em linha");
    let _ = motor.dispatch(&EngineMessage::Viewport {
        width: 1000.0,
        height: 800.0,
    });
    assert_eq!(linhas(&mut motor), 2, "de volta ao desktop, volta o eixo");
}

#[test]
fn viewport_semeado_decide_a_primeira_tela() {
    // O defeito que este teste fecha: o motor nascia com viewport 1280×800 e só
    // descobria o tamanho real num `Resized` — que o iced não emite para a janela
    // recém-criada. A primeira tela de um app responsivo abria, portanto, na
    // faixa errada: uma janela de 500 px nascia em linha, com a grade de 3.
    // `set_viewport` é o que o daemon chama antes de renderizar; aqui se confere
    // que ele vale para a árvore já montada, sem nenhum resize.
    let mut motor = glacier_ui::GlacierUI::new();
    motor
        .register_app("examples/responsivo/app.gv")
        .expect("montar o exemplo responsivo");
    motor.set_initial_screen("tela");
    motor.set_viewport(500.0, 700.0);

    fn linhas(n: &glacier_ui::UiNode) -> usize {
        usize::from(matches!(n.kind, glacier_ui::NodeType::Row))
            + n.children.iter().map(linhas).sum::<usize>()
    }
    let arvore = motor.evaluated("tela").expect("avaliar a tela");
    assert_eq!(
        linhas(arvore),
        0,
        "500 px é mobile: nem a shell nem a caixa em linha"
    );

    fn textos(n: &glacier_ui::UiNode, out: &mut Vec<String>) {
        if let glacier_ui::NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            textos(c, out);
        }
    }
    let mut v = Vec::new();
    textos(arvore, &mut v);
    assert!(
        v.iter().any(|t| t == "faixa: mobile"),
        "a leitura de faixa acompanha o seed: {v:?}"
    );
    assert!(
        v.iter().any(|t| t.starts_with("500×700")),
        "`@media.width` lê o tamanho semeado: {v:?}"
    );
}

#[test]
fn exemplo_responsivo_parseia_e_usa_as_faixas() {
    let mut motor = glacier_ui::GlacierUI::new();
    motor
        .register_app("examples/responsivo/app.gv")
        .map_err(|e| panic!("{e}"))
        .unwrap();
    motor.set_initial_screen("tela");
    let arvore = motor.evaluated("tela").unwrap();
    let mut textos = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            anda(c, out);
        }
    }
    anda(arvore, &mut textos);
    assert!(textos.iter().any(|t| t.contains("desktop")));
    assert!(textos.iter().any(|t| t.starts_with("Nota 1")));
    assert!(textos.iter().any(|t| t == "Aberto"));
    let _ = motor.deliver_app_event("fechar_painel", "");
    textos.clear();
    anda(motor.evaluated("tela").unwrap(), &mut textos);
    assert!(textos.iter().any(|t| t == "Painel fechado por evento"));
}
