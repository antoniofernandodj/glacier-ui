use glacier_ui::{GlacierUI, NodeType, UiNode};

#[test]
fn test_parser_basic() {
    let xml = r##"
    <container padding="15" width="200" background="#FFFFFF">
        <column spacing="10">
            <text content="Hello World" size="20" bold="true" />
            <button text="Click Me" on_click="btn_click" />
        </column>
    </container>
    "##;

    let ast = UiNode::parse_xml(xml).unwrap();

    assert_eq!(ast.kind, NodeType::Container);
    assert_eq!(ast.padding.as_deref(), Some("15"));
    assert_eq!(ast.width.as_deref(), Some("200"));
    assert_eq!(ast.background.as_deref(), Some("#FFFFFF"));

    assert_eq!(ast.children.len(), 1);
    let column = &ast.children[0];
    assert_eq!(column.kind, NodeType::Column);
    assert_eq!(column.spacing, Some(10.0));

    assert_eq!(column.children.len(), 2);

    let text = &column.children[0];
    if let NodeType::Text {
        content,
        size,
        bold,
        ..
    } = &text.kind
    {
        assert_eq!(content, "Hello World");
        assert_eq!(*size, Some(20.0));
        assert!(bold);
    } else {
        panic!("First child of Column should be Text");
    }

    let button = &column.children[1];
    if let NodeType::Button { text, on_click, .. } = &button.kind {
        assert_eq!(text, "Click Me");
        assert_eq!(on_click.as_deref(), Some("btn_click"));
    } else {
        panic!("Second child of Column should be Button");
    }
}

#[test]
fn test_interpolation() {
    let mut motor = GlacierUI::new();

    let temp_xml_path = "templates/test_temp.xml";
    std::fs::create_dir_all("templates").ok();
    std::fs::write(
        temp_xml_path,
        envolve(r##"<text content="Welcome, {user_name}! Role: {user_role}" />"##),
    )
    .unwrap();

    motor
        .register_component("test_comp", temp_xml_path)
        .unwrap();

    motor.define_data("user_name", "Bob");
    motor.define_data("user_role", "Admin");

    let evaluated = motor.evaluated("test_comp").unwrap();
    if let NodeType::Text { content, .. } = &evaluated.kind {
        assert_eq!(content, "Welcome, Bob! Role: Admin");
    } else {
        panic!("Root node should be evaluated Text");
    }

    std::fs::remove_file(temp_xml_path).ok();
}

#[test]
fn test_includes() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();

    let main_path = "templates/test_main.xml";
    let card_path = "templates/test_card.xml";

    std::fs::write(
        card_path,
        envolve(r##"<container background="#222"><text content="User: {name}" /></container>"##),
    )
    .unwrap();

    std::fs::write(
        main_path,
        envolve(
            r##"
        <column>
            <include src="test_card" name="Alice" />
            <include src="test_card" name="Charlie" />
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("test_card", card_path).unwrap();
    motor.register_component("test_main", main_path).unwrap();

    let evaluated = motor.evaluated("test_main").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    assert_eq!(evaluated.children.len(), 2);

    let first_child = &evaluated.children[0];
    assert_eq!(first_child.kind, NodeType::Container);
    if let NodeType::Text { content, .. } = &first_child.children[0].kind {
        assert_eq!(content, "User: Alice");
    } else {
        panic!("Included first child should contain text 'User: Alice'");
    }

    let second_child = &evaluated.children[1];
    if let NodeType::Text { content, .. } = &second_child.children[0].kind {
        assert_eq!(content, "User: Charlie");
    } else {
        panic!("Included second child should contain text 'User: Charlie'");
    }

    std::fs::remove_file(main_path).ok();
    std::fs::remove_file(card_path).ok();
}

#[test]
fn test_if_else() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_if.xml";
    std::fs::write(
        path,
        envolve(
            r##"
        <column>
            <template if="{logado}">
                <text content="Olá, {usuario}" />
            </template>
            <template else>
                <text content="Entre, por favor" />
            </template>
            <template if="{papel}" equals="admin">
                <text content="painel admin" />
            </template>
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("cond", path).unwrap();

    // Estado inicial: deslogado, papel comum.
    motor.define_value("logado", false);
    motor.define_data("usuario", "Ana");
    motor.define_data("papel", "user");

    let ev = motor.evaluated("cond").unwrap();
    assert_eq!(ev.children.len(), 1, "só o ramo else deve aparecer");
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "Entre, por favor");
    } else {
        panic!("esperava o Text do else");
    }

    // Loga como admin: ramo if + comparação equals=admin.
    motor.define_value("logado", true);
    motor.define_data("papel", "admin");

    let ev = motor.evaluated("cond").unwrap();
    assert_eq!(ev.children.len(), 2, "ramo if verdadeiro + bloco admin");
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "Olá, Ana");
    } else {
        panic!("esperava o Text do if");
    }
    if let NodeType::Text { content, .. } = &ev.children[1].kind {
        assert_eq!(content, "painel admin");
    } else {
        panic!("esperava o Text do bloco admin");
    }

    std::fs::remove_file(path).ok();
}

#[test]
fn test_import_recursivo() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();

    let main_path = "templates/test_imp_main.xml";
    let card_path = "templates/test_imp_card.xml";
    let badge_path = "templates/test_imp_badge.xml";

    // badge: folha, sem imports.
    std::fs::write(badge_path, envolve(r##"<text content="[{label}]" />"##)).unwrap();

    // card: importa badge e o usa pelo nome.
    std::fs::write(
        card_path,
        envolve(
            r##"<import name="badge" from="templates/test_imp_badge.xml" />
        <container background="#222">
            <column>
                <text content="User: {name}" />
                <badge label="ok" />
            </column>
        </container>"##,
        ),
    )
    .unwrap();

    // main: importa card (que por sua vez importa badge — recursivo).
    std::fs::write(
        main_path,
        envolve(
            r##"<import name="card" from="templates/test_imp_card.xml" />
        <column>
            <card name="Alice" />
        </column>"##,
        ),
    )
    .unwrap();

    // Apenas o componente de entrada é registrado.
    motor.register_component("main", main_path).unwrap();

    // Os imports recursivos devem ter sido carregados automaticamente.
    assert!(
        motor.is_registered("card"),
        "Card deveria ter sido importado"
    );
    assert!(
        motor.is_registered("badge"),
        "Badge deveria ter sido importado recursivamente"
    );

    let evaluated = motor.evaluated("main").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    // O Card expande para um Container; o import declarado não deve virar filho visível.
    assert_eq!(evaluated.children.len(), 1);
    let card = &evaluated.children[0];
    assert_eq!(card.kind, NodeType::Container);

    let inner_col = &card.children[0];
    assert_eq!(inner_col.kind, NodeType::Column);
    // Column interna: Text "User: Alice" + Badge expandido para Text "[ok]".
    assert_eq!(inner_col.children.len(), 2);
    if let NodeType::Text { content, .. } = &inner_col.children[0].kind {
        assert_eq!(content, "User: Alice");
    } else {
        panic!("Esperava Text 'User: Alice'");
    }
    if let NodeType::Text { content, .. } = &inner_col.children[1].kind {
        assert_eq!(content, "[ok]");
    } else {
        panic!("Esperava Badge expandido em Text '[ok]'");
    }

    std::fs::remove_file(main_path).ok();
    std::fs::remove_file(card_path).ok();
    std::fs::remove_file(badge_path).ok();
}

#[test]
fn test_componente_por_nome() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();

    let main_path = "templates/test_main_comp.xml";
    let card_path = "templates/test_card_comp.xml";

    std::fs::write(
        card_path,
        envolve(r##"<container background="#222"><text content="User: {name}" /></container>"##),
    )
    .unwrap();

    // Reuse via the component's own tag name instead of <include>
    std::fs::write(
        main_path,
        envolve(
            r##"
        <column>
            <UserCard name="Alice" />
            <UserCard name="Charlie" />
        </column>
        "##,
        ),
    )
    .unwrap();

    // The registered name must match the tag used in the XML.
    motor.register_component("UserCard", card_path).unwrap();
    motor
        .register_component("test_main_comp", main_path)
        .unwrap();

    let evaluated = motor.evaluated("test_main_comp").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    assert_eq!(evaluated.children.len(), 2);

    let first_child = &evaluated.children[0];
    assert_eq!(first_child.kind, NodeType::Container);
    if let NodeType::Text { content, .. } = &first_child.children[0].kind {
        assert_eq!(content, "User: Alice");
    } else {
        panic!("Component first child should contain text 'User: Alice'");
    }

    if let NodeType::Text { content, .. } = &evaluated.children[1].children[0].kind {
        assert_eq!(content, "User: Charlie");
    } else {
        panic!("Component second child should contain text 'User: Charlie'");
    }

    std::fs::remove_file(main_path).ok();
    std::fs::remove_file(card_path).ok();
}

#[test]
fn test_builtin_badge_disponivel_sem_registro() {
    // O app NÃO registra `Badge` — a lib já o registrou sozinha em `new()`.
    // Uma tela pode referenciá-lo por tag e ele resolve, com default e com
    // props sobrescrevendo por instância.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_badge.xml";
    std::fs::write(
        tela_path,
        envolve(
            r##"
        <column>
            <badge />
            <badge badge_text="Novo" badge_bg="#A6E3A1" />
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("tela_badge", tela_path).unwrap();

    let evaluated = motor.evaluated("tela_badge").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    assert_eq!(evaluated.children.len(), 2);

    // 1º Badge: sem props -> defaults inline (`{prop|default}`), sem estado global.
    let padrao = &evaluated.children[0];
    assert_eq!(padrao.kind, NodeType::Container);
    assert_eq!(padrao.background.as_deref(), Some("#89B4FA"));
    match &padrao.children[0].kind {
        NodeType::Text {
            content,
            color,
            size,
            ..
        } => {
            assert_eq!(content, "Badge");
            assert_eq!(color.as_deref(), Some("#11111B"));
            assert_eq!(*size, Some(13.0)); // default numérico templado
        }
        _ => panic!("Badge padrão deveria conter um Text"),
    }

    // 2º Badge: props sobrescrevem por instância; a omitida (`badge_fg`) mantém o default.
    let custom = &evaluated.children[1];
    assert_eq!(custom.background.as_deref(), Some("#A6E3A1"));
    match &custom.children[0].kind {
        NodeType::Text { content, color, .. } => {
            assert_eq!(content, "Novo");
            assert_eq!(color.as_deref(), Some("#11111B"));
        }
        _ => panic!("Badge custom deveria conter um Text"),
    }

    // O contexto global NÃO foi poluído com defaults (chaves `badge_*`).
    assert!(!motor.context().contains_key("badge_text"));
    assert!(!motor.context().contains_key("badge_bg"));

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_builtin_spinbox_soma_satura_e_nao_colide() {
    // `SpinBox` é o primeiro builtin com comportamento próprio: o `update` dele
    // faz a aritmética. Como o `ctx` é global, a chave-alvo vem por prop e viaja
    // DENTRO da ação (`inc:qtd|1|3|1|`) — é isso que deixa duas instâncias na
    // mesma tela independentes. O teste percorre o caminho inteiro: template
    // avaliado -> ação namespaceada -> `dispatch` -> contexto.
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_spinbox.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <spinbox value="qtd" min="1" max="3" />
            <spinbox value="preco" min="0" max="1" step="0.25" width="90" />
        </column>
        "#,
        ),
    )
    .unwrap();

    motor.register_component("tela_spin", tela_path).unwrap();

    // --- o markup gerado -----------------------------------------------------
    let avaliado = motor.evaluated("tela_spin").unwrap();
    let qtd = &avaliado.children[0];
    assert_eq!(qtd.kind, NodeType::Row);
    // Forma `stacked` (o default): o campo e, colado nele, a coluna com os dois
    // degraus. O `<style>` do template não conta como filho (declaração, não
    // layout) e o `<template if>` não deixa embrulho.
    assert_eq!(qtd.children.len(), 2, "campo + coluna dos degraus");

    match &qtd.children[0].kind {
        NodeType::TextInput {
            value_var,
            on_change,
            ..
        } => {
            assert_eq!(value_var, "qtd", "o campo escreve na chave do app");
            assert_eq!(on_change, "spinbox::edit:qtd|1|3|1|");
        }
        outro => panic!("esperava o campo, veio {outro:?}"),
    }
    assert_eq!(qtd.children[0].width.as_deref(), Some("72")); // default inline

    let degraus = &qtd.children[1];
    assert_eq!(degraus.kind, NodeType::Column);
    assert_eq!(degraus.children.len(), 2, "▴ em cima, ▾ embaixo");
    // O glifo é filho do botão (é ele que carrega o `size`), não o `text=`.
    assert_eq!(
        degraus.children[0].children[0].kind,
        NodeType::Text {
            content: "▴".to_string(),
            size: Some(11.0),
            bold: false,
            color: None,
        }
    );
    // A ação sai prefixada com o dono (`namespace_action`), que é o que faz o
    // motor devolvê-la ao `update` do próprio SpinBox e não à tela.
    let acao_inc = match &degraus.children[0].kind {
        NodeType::Button { on_click, .. } => on_click.clone().expect("degrau ▴ sem ação"),
        outro => panic!("esperava o degrau ▴, veio {outro:?}"),
    };
    assert_eq!(acao_inc, "spinbox::inc:qtd|1|3|1|");

    // --- a aritmética --------------------------------------------------------
    // Chave ainda vazia: o primeiro clique inicializa no mínimo (não min+step).
    let _ = motor.dispatch(&EngineMessage::UiClick(acao_inc.clone()));
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("1"));

    let _ = motor.dispatch(&EngineMessage::UiClick(acao_inc.clone()));
    let _ = motor.dispatch(&EngineMessage::UiClick(acao_inc.clone()));
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("3"));

    // No teto, clicar de novo não passa do `max`.
    let _ = motor.dispatch(&EngineMessage::UiClick(acao_inc.clone()));
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("3"));

    // --- a segunda instância: casas decimais do `step`, e sem colisão ---------
    let preco = &motor.evaluated("tela_spin").unwrap().children[1];
    let inc_preco = match &preco.children[1].children[0].kind {
        NodeType::Button { on_click, .. } => on_click.clone().unwrap(),
        outro => panic!("esperava o degrau ▴ do preço, veio {outro:?}"),
    };
    assert_eq!(inc_preco, "spinbox::inc:preco|0|1|0.25|");

    let _ = motor.dispatch(&EngineMessage::UiClick(inc_preco.clone()));
    // `step="0.25"` -> 2 casas, inclusive na inicialização.
    assert_eq!(
        motor.context().get("preco").map(String::as_str),
        Some("0.00")
    );
    let _ = motor.dispatch(&EngineMessage::UiClick(inc_preco.clone()));
    assert_eq!(
        motor.context().get("preco").map(String::as_str),
        Some("0.25")
    );
    // Soma de f64 sem lixo de ponto flutuante: 0.25*3 formata como "0.75".
    let _ = motor.dispatch(&EngineMessage::UiClick(inc_preco.clone()));
    let _ = motor.dispatch(&EngineMessage::UiClick(inc_preco.clone()));
    assert_eq!(
        motor.context().get("preco").map(String::as_str),
        Some("0.75")
    );

    // A outra instância não se mexeu — o ponto da chave vir por prop.
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("3"));

    // --- digitação -----------------------------------------------------------
    // O `edit` filtra o que não é número e escreve na chave (sem saturar,
    // como o QSpinBox, que só valida ao terminar a edição).
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "spinbox::edit:qtd|1|3|1|".into(),
        value: "12a.5x".into(),
    });
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("12.5"));
    // E o clique seguinte satura o que a digitação deixou fora da faixa.
    let _ = motor.dispatch(&EngineMessage::UiClick(acao_inc));
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("3"));

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_primitivas_onda1_slider_space_radio() {
    // As três primitivas da onda 1 (`PLANO_WIDGETS.md` §6). O `Slider` e o
    // `Radio` seguem o contrato do `<textinput>`/`<checkbox>`: disparam a ação
    // com o valor novo e NÃO gravam a chave — quem grava é o app.
    let mut motor = GlacierUI::new();
    motor.define_data("volume", "42");
    motor.define_data("plano", "pro");

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_onda1_primitivas.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <slider value="volume" min="0" max="100" step="5" on_change="ajustar" />
            <space />
            <radio label="Free" value="free" group="plano" on_change="escolher" />
            <radio label="Pro" value="pro" group="plano" on_change="escolher" />
        </column>
        "#,
        ),
    )
    .unwrap();
    motor.register_component("tela_onda1", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_onda1").unwrap();
    assert_eq!(avaliado.children.len(), 4);

    match &avaliado.children[0].kind {
        NodeType::Slider {
            value_var,
            on_change,
            min,
            max,
            step,
            step_raw,
            vertical,
            ..
        } => {
            assert_eq!(value_var, "volume");
            assert_eq!(on_change, "ajustar", "a ação é da tela, não namespaceada");
            assert_eq!((*min, *max, *step), (0.0, 100.0, 5.0));
            // O texto cru do step sobrevive ao parse: é dele que saem as casas
            // decimais da saída (ver `NodeType::Slider`).
            assert_eq!(step_raw, "5");
            assert!(!*vertical);
        }
        outro => panic!("esperava o Slider, veio {outro:?}"),
    }
    assert_eq!(avaliado.children[1].kind, NodeType::Space);

    // `group` é o NOME da chave, não o valor — a mesma convenção do `checked=`
    // do `<checkbox>`. Quem compara é o render (`ctx.get(group) == value`).
    // Interpolar aqui (`group="{plano}"`) faria a busca cair numa chave chamada
    // "free", que não existe, e o grupo inteiro apareceria desmarcado.
    match (&avaliado.children[2].kind, &avaliado.children[3].kind) {
        (
            NodeType::Radio {
                value: v_free,
                group_var: g_free,
                ..
            },
            NodeType::Radio {
                value: v_pro,
                group_var: g_pro,
                ..
            },
        ) => {
            assert_eq!((v_free.as_str(), g_free.as_str()), ("free", "plano"));
            assert_eq!((v_pro.as_str(), g_pro.as_str()), ("pro", "plano"));
        }
        outros => panic!("esperava os dois Radio, veio {outros:?}"),
    }

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_builtin_radiogroup_escreve_a_chave_do_app() {
    // Ao contrário da primitiva `<radio>`, o builtin grava a chave sozinho —
    // padrão do `SpinBox`: a chave vem por prop e viaja dentro da ação.
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor.define_data(
        "planos",
        r#"[{"id":"free","label":"Grátis"},{"id":"pro","label":"Pro"}]"#,
    );
    motor.define_data("plano", "free");

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_radiogroup.xml";
    std::fs::write(
        tela_path,
        envolve(r#"<radiogroup value="plano" items="planos" />"#),
    )
    .unwrap();
    motor.register_component("tela_rg", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_rg").unwrap();
    // Column (a raiz do builtin) com uma opção por item da coleção.
    assert_eq!(avaliado.kind, NodeType::Column);
    assert_eq!(avaliado.children.len(), 2);

    let acao_pro = match &avaliado.children[1].kind {
        NodeType::Radio {
            on_change,
            value,
            group_var,
            ..
        } => {
            assert_eq!(value, "pro");
            // O builtin repassa o NOME da chave para a primitiva, que resolve a
            // marcação sozinha — é por isso que ele não precisa de um `active`
            // como o `TabBar` (ver a docstring do RadioGroup).
            assert_eq!(group_var, "plano");
            on_change.clone()
        }
        outro => panic!("esperava a opção Pro, veio {outro:?}"),
    };
    assert_eq!(acao_pro, "radiogroup::pick:plano|pro");

    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: acao_pro,
        value: "pro".into(),
    });
    assert_eq!(
        motor.context().get("plano").map(String::as_str),
        Some("pro")
    );

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_link_import_sobrescreve_builtin_de_mesmo_nome() {
    // A regra é "registro explícito do app vence o builtin", e ela valia para o
    // `<import>` mas NÃO para o `<link rel="import" as="…">`, que só checava se
    // o nome estava livre. Ficou invisível enquanto os builtins se chamavam
    // `Badge`/`SpinBox`/`TimePicker`; com `Card`/`Frame`/`Avatar` na biblioteca,
    // um app que importasse o próprio `Card` via `<link>` era silenciosamente
    // ignorado e via o builtin renderizar no lugar dele.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let meu_card = "templates/test_meu_card.xml";
    std::fs::write(
        meu_card,
        r#"<component><text content="CARD DO APP" /></component>"#,
    )
    .unwrap();

    let tela_path = "templates/test_link_import_card.xml";
    std::fs::write(
        tela_path,
        format!(
            r#"<screen title="T">
                <resources><link rel="import" href="{meu_card}" as="card" /></resources>
                <column><card /></column>
            </screen>"#
        ),
    )
    .unwrap();
    motor.register_component("tela_card", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_card").unwrap();
    match &avaliado.children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(
            content, "CARD DO APP",
            "o import do app tem de vencer o builtin `Card`"
        ),
        outro => panic!("veio o builtin no lugar do componente do app: {outro:?}"),
    }

    std::fs::remove_file(tela_path).ok();
    std::fs::remove_file(meu_card).ok();
}

#[test]
fn test_builtin_em_minusculas_resolve_e_roteia() {
    // Toda primitiva sempre aceitou a grafia minúscula (o `match` de tags lista
    // as variantes à mão); um builtin resolve por igualdade exata de nome, e por
    // isso precisa de um segundo registro — ver `builtins::builtin_aliases`.
    // O teste cobre as duas metades: a tag resolve, E a ação que ela produz
    // (namespaceada com o nome minúsculo) chega no `update` do widget.
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor.define_data("qtd", "1");

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_minusculo.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <groupbox title="Grupo">
                <spinbox value="qtd" min="1" max="3" />
            </groupbox>
            <avatar initials="AF" />
        </column>
        "#,
        ),
    )
    .unwrap();
    motor.register_component("tela_min", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_min").unwrap();
    assert_eq!(
        avaliado.children.len(),
        2,
        "o groupbox e o avatar resolveram"
    );

    // A ação sai prefixada com o nome pelo qual a tag foi resolvida.
    let inc = encontra_acao(avaliado).expect("o degrau ▴ do spinbox minúsculo");
    assert_eq!(inc, "spinbox::inc:qtd|1|3|1|");

    // E o roteamento acha o alias no mapa de componentes e delega ao widget.
    let _ = motor.dispatch(&EngineMessage::UiClick(inc));
    assert_eq!(motor.context().get("qtd").map(String::as_str), Some("2"));

    std::fs::remove_file(tela_path).ok();
}

/// Primeira ação de botão encontrada na subárvore, em ordem de documento.
fn encontra_acao(no: &UiNode) -> Option<String> {
    if let NodeType::Button {
        on_click: Some(a), ..
    } = &no.kind
        && !a.is_empty()
    {
        return Some(a.clone());
    }
    no.children.iter().find_map(encontra_acao)
}

#[test]
fn test_slot_conteudo_do_uso_pertence_a_quem_escreveu() {
    // O `<slot/>` (0.65) é o que destrancou a família dos recipientes. A
    // garantia que o faz valer a pena não é "o conteúdo aparece" — é DE QUEM
    // ele é: avaliado no contexto e com o dono de quem escreveu, não do
    // componente que o embrulha. Sem isso, `on_click="salvar"` viraria
    // `GroupBox::salvar` e morreria no `update` do widget.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_slot_dono.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <groupbox title="Rede">
            <button text="Salvar" on_click="salvar" />
            <text content="{host}" />
        </groupbox>
        "#,
        ),
    )
    .unwrap();
    motor.define_data("host", "127.0.0.1");
    motor.register_component("tela_slot", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_slot").unwrap();
    // `GroupBox` = Column[ título, Container[ Column[ …conteúdo… ] ] ].
    assert_eq!(avaliado.kind, NodeType::Column);
    let moldura = avaliado
        .children
        .iter()
        .find(|c| c.kind == NodeType::Container)
        .expect("a moldura do GroupBox");
    let corpo = &moldura.children[0];
    assert_eq!(corpo.kind, NodeType::Column);
    assert_eq!(corpo.children.len(), 2, "os dois filhos do uso");

    match &corpo.children[0].kind {
        NodeType::Button { on_click, .. } => assert_eq!(
            on_click.as_deref(),
            Some("salvar"),
            "a ação é da TELA — não pode virar `GroupBox::salvar`"
        ),
        outro => panic!("esperava o botão do conteúdo, veio {outro:?}"),
    }
    // E o conteúdo enxerga o contexto de quem o escreveu, não o do componente.
    match &corpo.children[1].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "127.0.0.1"),
        outro => panic!("esperava o texto do conteúdo, veio {outro:?}"),
    }

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_slot_nomeado_reparte_o_conteudo_por_destino() {
    // Um slot anônimo não bastava para um widget com mais de uma região. Com
    // `slot="footer"` no uso e `<slot name="footer"/>` no template, o conteúdo
    // é repartido — e o que não foi etiquetado continua indo para o anônimo.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_slot_nomeado.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <card title="Servidor">
            <text content="corpo A" />
            <template slot="footer"><button text="Reiniciar" on_click="reiniciar" /></template>
            <text content="corpo B" />
        </card>
        "#,
        ),
    )
    .unwrap();
    motor
        .register_component("tela_slot_nom", tela_path)
        .unwrap();

    let avaliado = motor.evaluated("tela_slot_nom").unwrap();
    // O corpo ficou com os DOIS textos anônimos, em ordem de documento, mesmo
    // com o bloco `footer` escrito entre eles.
    assert!(contem_texto(avaliado, "corpo A"));
    assert!(contem_texto(avaliado, "corpo B"));

    // A ação do rodapé é da tela — a regra de posse do slot vale igual para o
    // conteúdo etiquetado.
    let acao = encontra_acao(avaliado).expect("o botão do rodapé");
    assert_eq!(acao, "reiniciar");

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_slot_nomeado_marcador_permite_decorar_o_opcional() {
    // O template não tem como perguntar "veio rodapé?" — o nome do slot não é
    // uma prop. O motor semeia `{slot_<nome>}` na fronteira do componente para
    // cada slot nomeado preenchido, e é isso que deixa o `<card>` pagar a linha
    // divisória do rodapé só quando existe rodapé.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_slot_marcador.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <card title="Com"><text content="c" /><template slot="footer"><text content="pe" /></template></card>
            <card title="Sem"><text content="c" /></card>
        </column>
        "#,
        ),
    )
    .unwrap();
    motor
        .register_component("tela_marcador", tela_path)
        .unwrap();

    let avaliado = motor.evaluated("tela_marcador").unwrap();
    let com = &avaliado.children[0];
    let sem = &avaliado.children[1];

    assert!(contem_texto(com, "pe"));
    assert!(
        conta_regras(com) > conta_regras(sem),
        "o cartão com rodapé paga uma <rule> a mais que o sem"
    );
    // E o marcador não vaza para o contexto global do app.
    assert!(!motor.context().contains_key("slot_footer"));

    std::fs::remove_file(tela_path).ok();
}

/// Quantas `<rule>` a subárvore tem.
fn conta_regras(no: &UiNode) -> usize {
    let eu = usize::from(matches!(no.kind, NodeType::Rule { .. }));
    eu + no.children.iter().map(conta_regras).sum::<usize>()
}

#[test]
fn test_slot_reserva_quando_o_uso_nao_passa_nada() {
    // Os filhos do próprio `<slot>` são o conteúdo de reserva: entram só quando
    // quem usou não escreveu nada dentro da tag. Ao contrário do conteúdo do
    // uso, esses são do COMPONENTE — avaliam no contexto dele e enxergam as
    // props da instância.
    let mut motor = GlacierUI::new();
    motor.register(Box::new(CaixaComReserva)).unwrap();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_slot_reserva.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <CaixaComReserva titulo="Rede" />
            <CaixaComReserva titulo="Disco"><text content="conteudo do uso" /></CaixaComReserva>
        </column>
        "#,
        ),
    )
    .unwrap();
    motor.register_component("tela_reserva", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_reserva").unwrap();
    match &avaliado.children[0].children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "vazio: Rede"),
        outro => panic!("esperava a reserva, veio {outro:?}"),
    }
    match &avaliado.children[1].children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "conteudo do uso"),
        outro => panic!("esperava o conteúdo do uso, veio {outro:?}"),
    }

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_builtins_onda2_disponiveis_sem_registro() {
    // Os seis recipientes da "onda 2" (`PLANO_WIDGETS.md` §6) resolvem por tag
    // sem o app registrar nada, e cada um embrulha o conteúdo do uso.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtins_onda2.xml";
    std::fs::write(
        tela_path,
        envolve(
            r#"
        <column>
            <frame shape="none"><text content="F" /></frame>
            <card title="T" subtitle="S"><text content="C" /></card>
            <toolbar><text content="TB" /></toolbar>
            <statusbar message="Pronto"><text content="SB" /></statusbar>
        </column>
        "#,
        ),
    )
    .unwrap();
    motor.register_component("tela_onda2", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_onda2").unwrap();
    assert_eq!(avaliado.children.len(), 4);

    // Cada um dos quatro tem de conter, em algum lugar, o texto do uso.
    for (i, esperado) in ["F", "C", "TB", "SB"].iter().enumerate() {
        assert!(
            contem_texto(&avaliado.children[i], esperado),
            "o widget {i} deveria ter embrulhado o conteúdo {esperado:?}"
        );
    }
    // O cabeçalho do Card sai do par título/subtítulo, que são props.
    assert!(contem_texto(&avaliado.children[1], "T"));
    assert!(contem_texto(&avaliado.children[1], "S"));
    // A mensagem da StatusBar também é prop, não conteúdo.
    assert!(contem_texto(&avaliado.children[3], "Pronto"));

    // Nenhum default de prop vazou para o contexto global.
    assert!(!motor.context().contains_key("shape"));
    assert!(!motor.context().contains_key("message"));

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_builtin_tabbar_active_bold_false_tira_o_negrito_da_ativa() {
    // Negrito é mais largo: sem isso a aba ativa cresce e empurra as vizinhas.
    let mut motor = GlacierUI::new();
    motor.define_data(
        "abas",
        r#"[{"id":"geral","label":"Geral"},{"id":"rede","label":"Rede"}]"#,
    );
    motor.define_data("aba", "geral");

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_tabbar_active_bold.xml";
    std::fs::write(
        tela_path,
        envolve(r#"<tabbar value="aba" active="{aba}" items="abas" active_bold="false" />"#),
    )
    .unwrap();
    motor.register_component("tela_tabs_ab", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_tabs_ab").unwrap();
    match &avaliado.children[0].children[0].kind {
        NodeType::Text { bold, .. } => assert!(!*bold, "active_bold=false"),
        outro => panic!("esperava o rótulo da aba, veio {outro:?}"),
    }
    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_builtin_tabbar_escreve_a_chave_do_app() {
    // `TabBar` usa o padrão do `SpinBox`: a chave vem por prop e viaja dentro
    // da ação (`pick:aba|rede`), então o `update` do widget sabe onde escrever
    // e duas barras na mesma tela não colidem.
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor.define_data(
        "abas",
        r#"[{"id":"geral","label":"Geral"},{"id":"rede","label":"Rede"}]"#,
    );
    motor.define_data("aba", "geral");

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_tabbar.xml";
    std::fs::write(
        tela_path,
        envolve(r#"<tabbar value="aba" active="{aba}" items="abas" />"#),
    )
    .unwrap();
    motor.register_component("tela_tabs", tela_path).unwrap();

    let avaliado = motor.evaluated("tela_tabs").unwrap();
    assert_eq!(avaliado.kind, NodeType::Row);
    assert_eq!(avaliado.children.len(), 2, "uma aba por item da coleção");

    // A ativa é a que veio em `active` — o destaque sai do `bold` do rótulo.
    match &avaliado.children[0].children[0].kind {
        NodeType::Text { bold, .. } => assert!(*bold, "a aba ativa vem em negrito"),
        outro => panic!("esperava o rótulo da aba, veio {outro:?}"),
    }
    match &avaliado.children[1].children[0].kind {
        NodeType::Text { bold, .. } => assert!(!*bold, "a inativa não"),
        outro => panic!("esperava o rótulo da aba, veio {outro:?}"),
    }

    let clique_rede = match &avaliado.children[1].kind {
        NodeType::Button { on_click, .. } => on_click.clone().expect("aba sem ação"),
        outro => panic!("esperava a aba, veio {outro:?}"),
    };
    assert_eq!(clique_rede, "tabbar::pick:aba|rede");

    let _ = motor.dispatch(&EngineMessage::UiClick(clique_rede));
    assert_eq!(motor.context().get("aba").map(String::as_str), Some("rede"));

    std::fs::remove_file(tela_path).ok();
}

/// Componente de teste cujo `<slot>` traz conteúdo de reserva.
struct CaixaComReserva;
impl glacier_ui::Component for CaixaComReserva {
    fn name(&self) -> &str {
        "CaixaComReserva"
    }
    fn template(&self) -> glacier_ui::Template {
        glacier_ui::Template::Inline(
            r##"
column {
  slot {
    text(content = "vazio: {titulo}")
  }
}
"##
            .into(),
        )
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut glacier_ui::Context) {}
}

/// Procura um `Text` com este conteúdo em qualquer profundidade da subárvore.
fn contem_texto(no: &UiNode, alvo: &str) -> bool {
    if let NodeType::Text { content, .. } = &no.kind
        && content == alvo
    {
        return true;
    }
    no.children.iter().any(|f| contem_texto(f, alvo))
}

#[test]
fn test_builtin_spinbox_layout_inline() {
    // A prop `layout="inline"` troca a forma: os dois degraus vão para as
    // pontas (`−  campo  +`, o SpinBox do Qt Quick) em vez de empilharem à
    // direita do campo. É um `<template if equals>` dentro do builtin, então o
    // teste também cobre que o ramo não escolhido não deixa nó nenhum para trás.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let tela_path = "templates/test_builtin_spinbox_inline.xml";
    std::fs::write(
        tela_path,
        envolve(r#"<spinbox value="zoom" min="25" max="400" step="25" layout="inline" />"#),
    )
    .unwrap();
    motor
        .register_component("tela_spin_inline", tela_path)
        .unwrap();

    let spin = motor.evaluated("tela_spin_inline").unwrap();
    assert_eq!(spin.kind, NodeType::Row);
    assert_eq!(spin.children.len(), 3, "− + campo + +");

    let acao = |n: &UiNode| match &n.kind {
        NodeType::Button { on_click, .. } => on_click.clone().expect("degrau sem ação"),
        outro => panic!("esperava um degrau, veio {outro:?}"),
    };
    assert_eq!(acao(&spin.children[0]), "spinbox::dec:zoom|25|400|25|");
    assert_eq!(acao(&spin.children[2]), "spinbox::inc:zoom|25|400|25|");
    // Os glifos desta forma são `−`/`+` (os `▾`/`▴` são os do `stacked`).
    let glifo = |n: &UiNode| match &n.children[0].kind {
        NodeType::Text { content, .. } => content.clone(),
        outro => panic!("esperava o glifo, veio {outro:?}"),
    };
    assert_eq!(glifo(&spin.children[0]), "−");
    assert_eq!(glifo(&spin.children[2]), "+");
    assert!(matches!(spin.children[1].kind, NodeType::TextInput { .. }));

    std::fs::remove_file(tela_path).ok();
}

#[test]
fn test_prefixo_app_escapa_do_namespace_do_dono() {
    // O escape em si, isolado do TimePicker: dentro de um componente, `app:`
    // impede o prefixo de dono; sem ele, a ação continua namespaceada.
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let comp_path = "templates/test_app_prefix_comp.xml";
    let tela_path = "templates/test_app_prefix_tela.xml";
    std::fs::write(
        comp_path,
        envolve(
            r#"<column>
                <button text="dele" on_click="minha_acao" />
                <button text="do app" on_click="app:acao_do_app" />
            </column>"#,
        ),
    )
    .unwrap();
    std::fs::write(
        tela_path,
        envolve(
            r#"<column>
                <import name="Delegante" from="templates/test_app_prefix_comp.xml" />
                <Delegante />
            </column>"#,
        ),
    )
    .unwrap();

    motor
        .register_component("tela_app_prefix", tela_path)
        .unwrap();

    let avaliado = motor.evaluated("tela_app_prefix").unwrap();
    let col = &avaliado.children[0];
    let acao = |i: usize| match &col.children[i].kind {
        NodeType::Button { on_click, .. } => on_click.clone().unwrap_or_default(),
        outro => panic!("esperava botão, veio {outro:?}"),
    };
    assert_eq!(acao(0), "Delegante::minha_acao");
    assert_eq!(acao(1), "acao_do_app");

    std::fs::remove_file(comp_path).ok();
    std::fs::remove_file(tela_path).ok();
}

/// Guarda o exemplo `examples/timepicker/`: as três tags do Qt, ligadas às
/// chaves certas, e nenhum script.
///
/// Até a 0.67 este exemplo tinha ~40 linhas de Luau montando um seletor à mão,
/// porque o `TimePicker` era um builtin que só delegava. Virou primitiva.
#[test]
fn test_exemplo_timepicker_ponta_a_ponta() {
    let mut motor = GlacierUI::new();
    motor
        .register_component("tela_hora", "examples/timepicker/app.gv")
        .expect("registrar a tela do exemplo");
    motor.define_data("data", "2026-09-01");
    motor.define_data("hora", "13:45:02");
    motor.set_initial_screen("tela_hora");

    let tela = motor.evaluated("tela_hora").unwrap();
    let mut achados: Vec<(String, bool, bool)> = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<(String, bool, bool)>) {
        if let NodeType::DateTimeEdit {
            value_var,
            date,
            time,
            ..
        } = &n.kind
        {
            out.push((value_var.clone(), *date, *time));
        }
        for f in &n.children {
            anda(f, out);
        }
    }
    anda(tela, &mut achados);

    // Um `<dateedit>`, um `<timeedit>` e um `<datetimeedit>`, no mínimo.
    assert!(
        achados.iter().any(|(k, d, t)| k == "data" && *d && !*t),
        "faltou o QDateEdit ligado a 'data': {achados:?}"
    );
    assert!(
        achados.iter().any(|(k, d, t)| k == "hora" && !*d && *t),
        "faltou o QTimeEdit ligado a 'hora': {achados:?}"
    );
    assert!(
        achados.iter().any(|(k, d, t)| k == "quando" && *d && *t),
        "faltou o QDateTimeEdit ligado a 'quando': {achados:?}"
    );
}

// --- Componente declarado no `<resources>` (`<component name="…">`) ----------

/// A **terceira forma** de ter um componente: declará-lo no próprio template.
/// O corpo é o mesmo que estaria num `.xml` — `<props>` e layout —, e a tag
/// passa a existir dali para baixo como qualquer outra.
#[test]
fn componente_declarado_no_resources_vira_tag() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_define_basico.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Local">
            <resources>
                <component name="Linha">
                    <props>
                        <prop name="nome" />
                        <prop name="estado" default="ok" />
                    </props>
                    <row>
                        <text content="{nome}" />
                        <text content="{estado}" />
                    </row>
                </component>
            </resources>

            <column>
                <Linha nome="api" />
                <Linha nome="db" estado="lento" />
            </column>
        </screen>"#,
    )
    .unwrap();
    motor.register_component("tela_define", tpl).unwrap();
    motor.set_initial_screen("tela_define");

    // As props funcionam como as de um componente de arquivo, `default`
    // incluído — o `<props>` é o mesmo bloco, lido pelo mesmo caminho.
    assert_eq!(
        all_texts(motor.evaluated("tela_define").unwrap()),
        vec![
            "api".to_string(),
            "ok".to_string(),
            "db".to_string(),
            "lento".to_string()
        ]
    );

    std::fs::remove_file(tpl).ok();
}

/// A declaração local **não desenha por si**: ela é declaração, como um
/// `<style>` ou um `<import>`, e o `<resources>` inteiro é stripado na
/// avaliação. Sem isto, o corpo do componente apareceria uma vez a mais na
/// tela — o sintoma mais óbvio de a tag não ter entrado na lista de nós
/// descartados.
#[test]
fn declaracao_local_nao_desenha_sozinha() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_define_nao_desenha.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Local">
            <resources>
                <component name="Aviso">
                    <text content="corpo do componente" />
                </component>
            </resources>
            <column><text content="layout" /></column>
        </screen>"#,
    )
    .unwrap();
    motor.register_component("tela_define2", tpl).unwrap();
    motor.set_initial_screen("tela_define2");

    assert_eq!(
        all_texts(motor.evaluated("tela_define2").unwrap()),
        vec!["layout".to_string()],
        "o corpo da declaração não pode aparecer na tela que a declarou"
    );

    std::fs::remove_file(tpl).ok();
}

/// A ação escrita dentro de um componente local cai no `update` da **tela que
/// o declarou**, e não num dono novo.
///
/// Isso não é acaso nem exceção: a ação é prefixada com o nome do componente,
/// como em qualquer outro (`BotaoLinha::salvar`), e o roteamento do motor cai
/// para a tela atual quando o prefixo não é um componente **com
/// comportamento** — que é sempre o caso aqui, porque uma declaração inline não
/// tem arquivo, logo não tem `<script>`, logo não tem `update` próprio.
///
/// É o comportamento desejado, e é o que torna a declaração local útil para as
/// peças pequenas de uma tela só: quem trata o clique é quem escreveu a tela.
#[test]
fn acao_de_componente_local_cai_na_tela() {
    /// A tela, com um `update` que registra o que recebeu.
    struct TelaComDefine;
    impl Component for TelaComDefine {
        fn name(&self) -> &str {
            "tela_define3"
        }
        fn template(&self) -> Template {
            Template::File("templates/test_define_acao.xml".into())
        }
        fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
            ctx.set("recebi", action.to_string());
        }
    }

    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_define_acao.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Local">
            <resources>
                <component name="BotaoLinha">
                    <props><prop name="acao" /></props>
                    <button text="ir" on_click="{acao}" />
                </component>
            </resources>
            <column><BotaoLinha acao="salvar" /></column>
        </screen>"#,
    )
    .unwrap();

    let mut motor = GlacierUI::new();
    motor.register(Box::new(TelaComDefine)).unwrap();
    motor.set_initial_screen("tela_define3");

    // Na árvore, a ação carrega o nome do componente — como a de qualquer
    // outro. O que decide não é a string; é para onde ela é roteada.
    let mut acoes = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Button {
            on_click: Some(a), ..
        } = &n.kind
        {
            out.push(a.clone());
        }
        for f in &n.children {
            anda(f, out);
        }
    }
    anda(motor.evaluated("tela_define3").unwrap(), &mut acoes);
    assert_eq!(acoes, vec!["BotaoLinha::salvar".to_string()]);

    let _ = motor.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
    assert_eq!(
        motor.context().get("recebi").map(String::as_str),
        Some("salvar"),
        "o clique tem de chegar na TELA, com o nome sem prefixo"
    );

    std::fs::remove_file(tpl).ok();
}

/// Um componente local pode usar outro componente local — e um `<import>` do
/// mesmo arquivo continua funcionando ao lado. As três formas de ter um
/// componente convivem no mesmo `<resources>`.
#[test]
fn componentes_locais_se_compoem() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_define_composto.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Local">
            <resources>
                <component name="Rotulo">
                    <props><prop name="txt" /></props>
                    <text content="[{txt}]" />
                </component>
                <component name="Linha">
                    <props><prop name="nome" /></props>
                    <row><Rotulo txt="{nome}" /></row>
                </component>
            </resources>
            <column><Linha nome="api" /></column>
        </screen>"#,
    )
    .unwrap();
    motor.register_component("tela_define4", tpl).unwrap();
    motor.set_initial_screen("tela_define4");

    assert_eq!(
        all_texts(motor.evaluated("tela_define4").unwrap()),
        vec!["[api]".to_string()]
    );

    std::fs::remove_file(tpl).ok();
}

/// Um componente **de verdade** (registrado pelo app) não é atropelado por uma
/// declaração local de mesmo nome — a mesma regra do `<import>`. Um builtin da
/// lib, ao contrário, é: sombrear um builtin é justamente o que essa regra
/// permite.
#[test]
fn declaracao_local_respeita_o_registro_do_app_e_sombreia_o_builtin() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(ChildComp)).unwrap();

    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_define_colisao.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Local">
            <resources>
                <component name="ChildComp">
                    <text content="local venceu" />
                </component>
                <component name="badge">
                    <text content="badge local" />
                </component>
            </resources>
            <column><ChildComp /><badge /></column>
        </screen>"#,
    )
    .unwrap();
    motor.register_component("tela_define5", tpl).unwrap();
    motor.set_initial_screen("tela_define5");

    let textos = all_texts(motor.evaluated("tela_define5").unwrap());
    assert!(
        !textos.iter().any(|t| t == "local venceu"),
        "o componente registrado pelo app tem de vencer a declaração local: {textos:?}"
    );
    assert!(
        textos.iter().any(|t| t == "badge local"),
        "a declaração local tem de sombrear o builtin de mesmo nome: {textos:?}"
    );

    std::fs::remove_file(tpl).ok();
}

/// Os erros do bloco: sem `name`, com atributo estranho, e sem layout. Todos
/// posicionados, porque o sintoma de deixá-los passar é silencioso — a tag
/// simplesmente não existe, e quem escreveu fica olhando para um arquivo que
/// "está certo".
#[test]
fn declaracao_local_mal_escrita_da_erro_posicionado() {
    let casos: [(&str, &str); 3] = [
        (
            r#"<screen title="x"><resources><component><text content="a" /></component></resources><column /></screen>"#,
            "sem `name`",
        ),
        (
            r#"<screen title="x"><resources><component name="A" title="oi"><text content="a" /></component></resources><column /></screen>"#,
            "atributo 'title'",
        ),
        (
            r#"<screen title="x"><resources><component name="A"><props><prop name="p" /></props></component></resources><column /></screen>"#,
            "sem conteúdo",
        ),
    ];

    for (i, (markup, esperado)) in casos.iter().enumerate() {
        let mut motor = GlacierUI::new();
        std::fs::create_dir_all("templates").ok();
        let tpl = format!("templates/test_define_erro_{i}.xml");
        std::fs::write(&tpl, markup).unwrap();
        let Err(erro) = motor.register_component("tela_erro", &tpl) else {
            panic!("o caso {esperado:?} deveria falhar");
        };
        let msg = erro.to_string();
        assert!(
            msg.contains(esperado),
            "o erro do caso {esperado:?} deveria dizê-lo: {msg}"
        );
        std::fs::remove_file(&tpl).ok();
    }
}

/// Guarda o exemplo `examples/componentes_locais/`: as duas formas — a
/// declarada no `<resources>` e a trazida por `<import>` — produzem a mesma
/// árvore e se usam do mesmo jeito.
///
/// O que ele fixa de verdade é a **equivalência**: se um dia a declaração
/// inline deixar de passar pelo mesmo caminho do arquivo (props, defaults,
/// `for-each`, composição), este teste cai.
#[test]
fn test_exemplo_componentes_locais_ponta_a_ponta() {
    struct TelaLocais;
    impl Component for TelaLocais {
        fn name(&self) -> &str {
            "componentes_locais"
        }
        fn template(&self) -> Template {
            Template::File("examples/componentes_locais/app.gv".into())
        }
        fn init(&mut self, ctx: &mut Context) {
            ctx.set(
                "servicos",
                r##"[{"id":"api","nome":"API","estado":"online","cor":"#A6E3A1","uptime":"31 dias"}]"##
                    .to_string(),
            );
            ctx.set(
                "log",
                r#"[{"hora":"09:14","nivel":"info","texto":"ok"},
                    {"hora":"09:47","nivel":"erro","texto":"caiu"}]"#
                    .to_string(),
            );
            ctx.set(
                "metricas",
                r#"[{"rotulo":"p95","valor":"310 ms","delta":"+8%"},
                    {"rotulo":"Erros","valor":"3"}]"#
                    .to_string(),
            );
            ctx.set("selecionado", "api".to_string());
            ctx.set("status", "Pronto".to_string());
        }
        fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
            ctx.set("recebi", action.to_string());
        }
    }

    let mut motor = GlacierUI::new();
    motor.register(Box::new(TelaLocais)).unwrap();
    motor.set_initial_screen("componentes_locais");

    let textos = all_texts(motor.evaluated("componentes_locais").unwrap());

    // `Metrica` — um componente local com vários nós de raiz (vira Fragment) e
    // um `default=""` que apaga o terceiro nó quando a prop não vem.
    assert!(textos.iter().any(|t| t == "310 ms"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "+8%"), "{textos:?}");
    assert!(
        textos.iter().filter(|t| t.as_str() == "Erros").count() == 1,
        "a segunda métrica não tem delta, e o nó dele não pode aparecer: {textos:?}"
    );

    // `LinhaLog` — um componente local que usa OUTRO componente local
    // (`Rotulo`), com um `if`/`else-if` decidindo o badge.
    assert!(textos.iter().any(|t| t == "09:47"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "caiu"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "erro"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "info"), "{textos:?}");

    // `CartaoServico` — o mesmo mecanismo, mas vindo de um arquivo por
    // `<import>`. As duas formas convivem no mesmo `<resources>`.
    assert!(textos.iter().any(|t| t == "API"), "{textos:?}");
    assert!(textos.iter().any(|t| t == "uptime 31 dias"), "{textos:?}");

    // E a ação escrita dentro do componente de arquivo chega na tela sem
    // prefixo, com o id que a prop montou — o padrão `SpinBox`.
    let mut acoes = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Button {
            on_click: Some(a), ..
        } = &n.kind
        {
            out.push(a.clone());
        }
        for f in &n.children {
            anda(f, out);
        }
    }
    anda(motor.evaluated("componentes_locais").unwrap(), &mut acoes);
    // Na árvore a ação está na forma de chamada (`reiniciar(@id)` desde a
    // 0.171); o componente em Rust a recebe no protocolo dele, `reiniciar:api`.
    let Some(reiniciar) = acoes
        .iter()
        .find(|a| a.ends_with(r#"reiniciar(["api"])"#))
        .cloned()
    else {
        panic!("faltou o botão do cartão: {acoes:?}");
    };
    let _ = motor.dispatch(&EngineMessage::UiClick(reiniciar));
    assert_eq!(
        motor.context().get("recebi").map(String::as_str),
        Some("reiniciar:api")
    );
}

/// Guarda o exemplo `examples/onda4/`: os sete itens da onda, cada um pela sua
/// marca — a primitiva pelo `NodeType`, o builtin pela ação que ele emite.
///
/// O que este teste realmente protege é a **fronteira**: um builtin cujo
/// template quebre não some da tela, ele passa a emitir a ação errada (ou
/// nenhuma), e é isso que se fixa aqui.
#[test]
fn test_exemplo_onda4_ponta_a_ponta() {
    let mut motor = GlacierUI::new();
    motor
        .register(Box::new(TelaOnda4))
        .expect("registrar a tela do exemplo");
    motor.set_initial_screen("onda4");

    // --- Aba 1: Pagination (primitiva) e ListView (builtin) ------------------
    let mut paginacoes: Vec<(String, String, bool, String)> = Vec::new();
    fn acha_pag(n: &UiNode, out: &mut Vec<(String, String, bool, String)>) {
        if let NodeType::Pagination {
            value_var,
            total,
            ends,
            on_change,
            ..
        } = &n.kind
        {
            out.push((value_var.clone(), total.clone(), *ends, on_change.clone()));
        }
        for f in &n.children {
            acha_pag(f, out);
        }
    }
    acha_pag(motor.evaluated("onda4").unwrap(), &mut paginacoes);
    // Duas: a de cima delega (`onChange`), a do rodapé grava sozinha.
    assert!(
        paginacoes
            .iter()
            .any(|(k, t, _, oc)| k == "pagina" && t == "3" && oc == "repaginar"),
        "faltou a paginação que delega: {paginacoes:?}"
    );
    assert!(
        paginacoes
            .iter()
            .any(|(k, _, ends, oc)| k == "pagina" && !*ends && oc.is_empty()),
        "faltou a paginação que grava sozinha: {paginacoes:?}"
    );

    // O `<listview>` é builtin: o que se vê na árvore é o botão de cada linha,
    // com a ação já prefixada pelo dono e com o modo dentro do payload.
    let acoes = todas_as_acoes(motor.evaluated("onda4").unwrap());
    assert!(
        acoes
            .iter()
            .any(|a| a == "listview::pick:single|servico|api"),
        "faltou a linha do listview simples: {acoes:?}"
    );
    assert!(
        acoes
            .iter()
            .any(|a| a == "listview::pick:multi|marcados|api"),
        "faltou a linha do listview múltiplo: {acoes:?}"
    );

    // --- Aba 2: Accordion e ToolBox -----------------------------------------
    motor.define_data("aba", "secoes");
    motor.reevaluate_all().unwrap();
    let acoes = todas_as_acoes(motor.evaluated("onda4").unwrap());
    assert!(
        acoes
            .iter()
            .any(|a| a == "accordionitem::toggle:abertas|rede"),
        "faltou o cabeçalho do accordion: {acoes:?}"
    );
    assert!(
        acoes
            .iter()
            .any(|a| a == "toolboxitem::only:ferramenta|medidas"),
        "faltou o cabeçalho do toolbox: {acoes:?}"
    );
    // `abertas="rede"` — só a seção "rede" está aberta, e é o `contains` que
    // decide isso. Desde a 0.90 o corpo das FECHADAS também está na árvore
    // (dentro de um `<reveal open="false">`, que é de onde a altura encolhe ao
    // fechar), então quem responde "aberta ou não" é o `open` do reveal, não
    // mais a presença do texto.
    let reveals = todos_os_reveals(motor.evaluated("onda4").unwrap());
    assert!(
        reveals
            .iter()
            .any(|(open, textos)| open == "true"
                && textos.iter().any(|t| t.contains("api.exemplo.com"))),
        "a seção aberta deveria estar com o reveal aberto: {reveals:?}"
    );
    assert!(
        reveals
            .iter()
            .any(|(open, textos)| open == "false"
                && textos.iter().any(|t| t.contains("2 volumes"))),
        "a seção fechada deveria estar na árvore, mas com o reveal fechado: {reveals:?}"
    );
    // O toolbox abre UMA: "medidas" aberta, as outras duas fechadas.
    let ferramentas: Vec<&(String, Vec<String>)> = reveals
        .iter()
        .filter(|(_, textos)| {
            textos
                .iter()
                .any(|t| t.contains("Régua") || t.contains("Fundo, guias") || t.contains("PNG"))
        })
        .collect();
    assert_eq!(
        ferramentas.len(),
        3,
        "o toolbox tem três seções: {reveals:?}"
    );
    assert_eq!(
        ferramentas.iter().filter(|(o, _)| o == "true").count(),
        1,
        "o toolbox só pode ter uma seção aberta: {ferramentas:?}"
    );
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "usar_proxy".to_string(),
        value: "true".to_string(),
    });
    assert_eq!(
        motor.context().get("usar_proxy").map(String::as_str),
        Some("true"),
        "o checkbox dentro do accordion precisa gravar a própria chave"
    );
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "avisar".to_string(),
        value: "false".to_string(),
    });
    assert_eq!(
        motor.context().get("avisar").map(String::as_str),
        Some("false"),
        "o toggle dentro do accordion precisa gravar a própria chave"
    );

    // --- Aba 3: MaskedInput, Rating, SpinBox decimals, ButtonBox -------------
    motor.define_data("aba", "campos");
    motor.reevaluate_all().unwrap();
    let tela = motor.evaluated("onda4").unwrap();

    let mut mascaras: Vec<(String, String)> = Vec::new();
    let mut notas: Vec<(String, String, bool)> = Vec::new();
    fn acha_campos(n: &UiNode, m: &mut Vec<(String, String)>, r: &mut Vec<(String, String, bool)>) {
        match &n.kind {
            NodeType::MaskedInput {
                value_var, mask, ..
            } => m.push((value_var.clone(), mask.clone())),
            NodeType::Rating {
                value_var,
                max,
                readonly,
                ..
            } => r.push((value_var.clone(), max.clone(), *readonly)),
            _ => {}
        }
        for f in &n.children {
            acha_campos(f, m, r);
        }
    }
    acha_campos(tela, &mut mascaras, &mut notas);

    // O preset vira a máscara já no parse — o render nunca vê a palavra "cpf".
    assert!(
        mascaras.contains(&("cpf".to_string(), "###.###.###-##".to_string())),
        "o preset cpf deveria virar máscara: {mascaras:?}"
    );
    assert!(
        mascaras.contains(&("placa".to_string(), "AAA#*##".to_string())),
        "a placa é máscara mista: {mascaras:?}"
    );
    assert!(
        notas.contains(&("nota".to_string(), String::new(), false)),
        "faltou o rating padrão: {notas:?}"
    );
    assert!(
        notas.contains(&("nota".to_string(), String::new(), true)),
        "faltou o rating readonly: {notas:?}"
    );
    // Escala diferente pede chave diferente. Com os três na mesma chave, clicar
    // na 7ª estrela do de dez escrevia 7 na nota que o de cinco mostra — e o
    // rótulo ao lado dele dizia "7 de 5". O readonly compartilha `nota` de
    // propósito (mesma escala): é o que ele existe para demonstrar.
    assert!(
        notas.contains(&("nota_ampla".to_string(), "10".to_string(), false)),
        "o rating de dez estrelas precisa de chave própria: {notas:?}"
    );

    // O `decimals` viaja no payload do SpinBox — é assim que o `update` dele o
    // enxerga, já que ele não vê as props da instância.
    let acoes = todas_as_acoes(tela);
    assert!(
        acoes.iter().any(|a| a == "spinbox::inc:preco|0|999|1|2"),
        "o decimals deveria entrar no payload do spinbox: {acoes:?}"
    );
    assert!(
        acoes.iter().any(|a| a == "spinbox::inc:desconto|0|100|5|"),
        "sem decimals o campo fica vazio no payload: {acoes:?}"
    );

    // O `<buttonbox>` delega os três cliques ao app, pelo prefixo `app:`.
    for esperada in ["salvar", "cancelar", "excluir"] {
        assert!(
            acoes.iter().any(|a| a == esperada),
            "o buttonbox deveria entregar {esperada:?} à tela: {acoes:?}"
        );
    }
}

/// A tela do `examples/onda4`, reencenada aqui — o `main.rs` de um exemplo não
/// é importável, e o que o teste precisa é do mesmo template com as mesmas
/// chaves semeadas.
struct TelaOnda4;

impl glacier_ui::Component for TelaOnda4 {
    fn name(&self) -> &str {
        "onda4"
    }
    fn template(&self) -> glacier_ui::Template {
        glacier_ui::Template::File("examples/onda4/app.gv".into())
    }
    fn init(&mut self, ctx: &mut glacier_ui::Context) {
        ctx.set(
            "abas",
            r#"[{"id":"listas","label":"a"},{"id":"secoes","label":"b"},{"id":"campos","label":"c"}]"#
                .to_string(),
        );
        ctx.set("aba", "listas".to_string());
        ctx.set("pagina", "1".to_string());
        ctx.set("total_paginas", "3".to_string());
        ctx.set(
            "servicos",
            r#"[{"id":"api","label":"API"},{"id":"db","label":"Banco"}]"#.to_string(),
        );
        ctx.set("servico", "api".to_string());
        ctx.set("marcados", "api,cache".to_string());
        ctx.set("abertas", "rede".to_string());
        ctx.set("ferramenta", "medidas".to_string());
        ctx.set("nota", "4".to_string());
        ctx.set("preco", "19.90".to_string());
        ctx.set("desconto", "0".to_string());
    }
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut glacier_ui::Context) {
        if let Some(value) = value {
            ctx.set(action, value.to_string());
        }
    }
}

/// Toda ação alcançável na árvore avaliada — `on_click` de um `<button>` e o
/// `on_change` de um `<textinput>`, que é onde as ações de builtin aparecem
/// depois da expansão.
fn todas_as_acoes(n: &UiNode) -> Vec<String> {
    let mut fora = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        match &n.kind {
            NodeType::Button {
                on_click: Some(a), ..
            } => out.push(a.clone()),
            NodeType::TextInput { on_change, .. } if !on_change.is_empty() => {
                out.push(on_change.clone())
            }
            _ => {}
        }
        for f in &n.children {
            anda(f, out);
        }
    }
    anda(n, &mut fora);
    fora
}

/// Guarda o exemplo `examples/onda3/`: as três tags do calendário são a MESMA
/// primitiva, ligadas às chaves certas, com o `mode` e o `range` que a tag
/// escolheu — e com o `today` saindo de `date.today()`, não de uma data fixa.
///
/// Relativo de propósito, como o teste do `data_hora_luau`: nada aqui pode
/// envelhecer junto com o calendário.
#[test]
fn test_exemplo_onda3_ponta_a_ponta() {
    let mut motor = GlacierUI::new();
    motor
        .register_component("tela_onda3", "examples/onda3/app.gv")
        .expect("registrar a tela do exemplo");
    motor.set_initial_screen("tela_onda3");

    // A primeira aba é a do `<calendar>`; as outras duas moram atrás de um
    // `if`, então a varredura da árvore avaliada só enxerga a ativa. Trocar a
    // chave e reavaliar é como o usuário troca de aba.
    let coleta = |motor: &mut GlacierUI| -> Vec<(String, String, char, bool, u8)> {
        let mut achados = Vec::new();
        fn anda(n: &UiNode, out: &mut Vec<(String, String, char, bool, u8)>) {
            if let NodeType::Calendar {
                value_var,
                end_var,
                mode,
                range,
                months,
                ..
            } = &n.kind
            {
                out.push((value_var.clone(), end_var.clone(), *mode, *range, *months));
            }
            for f in &n.children {
                anda(f, out);
            }
        }
        anda(motor.evaluated("tela_onda3").unwrap(), &mut achados);
        achados
    };

    // `today` é prop, e a prop veio do relógio: o init do script gravou
    // `date.today()` na chave, e ela é o que a tag interpola.
    let hoje = motor.get_data("hoje").cloned().unwrap_or_default();
    assert_eq!(
        hoje.len(),
        10,
        "date.today() deveria dar YYYY-MM-DD: {hoje:?}"
    );

    let dia = coleta(&mut motor);
    assert!(
        dia.iter()
            .any(|(k, _, m, r, meses)| k == "dia" && *m == 'd' && !*r && *meses == 1),
        "faltou o <calendar> ligado a 'dia': {dia:?}"
    );
    assert!(
        dia.iter()
            .any(|(k, _, m, _, _)| k == "entrega" && *m == 'd'),
        "faltou o <calendar> com validação: {dia:?}"
    );

    motor.define_data("aba", "mes");
    motor.reevaluate_all().unwrap();
    let mes = coleta(&mut motor);
    assert!(
        mes.iter()
            .any(|(k, _, m, _, _)| k == "competencia" && *m == 'M'),
        "o <monthyearpicker> deveria nascer em mode=month: {mes:?}"
    );
    assert!(
        mes.iter()
            .any(|(k, _, m, _, _)| k == "exercicio" && *m == 'y'),
        "`mode=\"year\"` deveria sobrescrever o piso da tag: {mes:?}"
    );

    motor.define_data("aba", "intervalo");
    motor.reevaluate_all().unwrap();
    let faixa = coleta(&mut motor);
    assert!(
        faixa
            .iter()
            .any(|(inicio, fim, _, r, meses)| inicio == "entrada"
                && fim == "saida"
                && *r
                && *meses == 2),
        "o <daterangepicker> deveria ligar DUAS chaves e desenhar dois meses: {faixa:?}"
    );
}

/// O exemplo `data_hora_luau`: os campos com `onChange` **delegam**, e é o
/// script que decide se o valor entra. Guarda as duas metades — a regra que
/// aceita e a que recusa.
///
/// Desde a 0.72 o exemplo semeia tudo a partir do relógio (`date.today()`), e
/// por isso este teste é RELATIVO: nada de data fixa, que envelheceria junto
/// com o calendário. O que ele fixa são as relações — quantas noites, o que é
/// aceito, o que é recusado.
#[test]
fn test_exemplo_data_hora_luau_valida_no_script() {
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor
        .register_component("reserva", "examples/data_hora_luau/app.gv")
        .expect("registrar a tela do exemplo");
    motor.set_initial_screen("reserva");

    // O `init()` do Luau semeou tudo — o `main.rs` não chama `define_data`.
    let checkin = motor
        .context()
        .get("checkin")
        .cloned()
        .expect("o init() do app.luau precisa ter rodado");
    assert_eq!(
        checkin.len(),
        10,
        "o `date.today()` tem de sair no formato do <dateedit>: {checkin}"
    );
    assert!(
        checkin.chars().all(|c| c.is_ascii_digit() || c == '-'),
        "ISO puro, sem formato de exibição: {checkin}"
    );
    assert!(
        motor
            .context()
            .get("resumo")
            .is_some_and(|r| r.contains("2 noites")),
        "o resumo é calculado no script: {:?}",
        motor.context().get("resumo")
    );
    assert!(
        motor
            .context()
            .get("periodo")
            .is_some_and(|p| p.contains('→')),
        "o período mostra as duas pontas por extenso: {:?}",
        motor.context().get("periodo")
    );

    // `date.add` puro: mais uma noite, sem o script saber quantos dias tem o mês.
    let _ = motor.dispatch(&EngineMessage::UiClick("mais_uma_noite".into()));
    assert!(
        motor
            .context()
            .get("resumo")
            .is_some_and(|r| r.contains("3 noites"))
    );
    let checkout = motor
        .context()
        .get("checkout")
        .cloned()
        .expect("checkout semeado");
    assert_eq!(motor.context().get("aviso").map(String::as_str), Some(""));

    // Uma saída ANTES da entrada é recusada: a chave não muda e o aviso aparece.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "set_checkout".into(),
        value: checkin.clone(),
    });
    assert_eq!(
        motor.context().get("checkout"),
        Some(&checkout),
        "o valor recusado não pode ter sido gravado"
    );
    assert!(
        motor
            .context()
            .get("aviso")
            .is_some_and(|a| a.contains("depois da entrada")),
        "o script tem de explicar a recusa"
    );

    // E a regra que só existe porque o script sabe que dia é hoje.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "set_checkin".into(),
        value: "2000-01-01".into(),
    });
    assert_eq!(
        motor.context().get("checkin"),
        Some(&checkin),
        "uma entrada no passado não pode ter sido gravada"
    );
    assert!(
        motor
            .context()
            .get("aviso")
            .is_some_and(|a| a.contains("no passado"))
    );

    // Um preset escreve a chave direto, sem passar pelo widget.
    let _ = motor.dispatch(&EngineMessage::UiClick("turno_manha".into()));
    assert_eq!(
        motor.context().get("chegada").map(String::as_str),
        Some("08:00")
    );

    // O `<datetimeedit>` do lembrete tem a regra mais sutil: ele carrega hora e
    // o check-in não. Um lembrete no próprio dia da entrada entra, mesmo com
    // hora — que é o que a comparação de string inteira recusaria
    // (`"…-10 08:00" > "…-10"` é verdadeiro só porque a string é mais longa).
    // Quem resolve isso é o `date.is_after`, que compara o instante.
    let no_dia = format!("{checkin} 08:00");
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "set_lembrete".into(),
        value: no_dia.clone(),
    });
    assert_eq!(
        motor.context().get("lembrete"),
        Some(&no_dia),
        "um lembrete no dia da entrada é válido"
    );

    // Um dia depois da entrada é recusado.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "set_lembrete".into(),
        value: format!("{checkout} 08:00"),
    });
    assert_eq!(
        motor.context().get("lembrete"),
        Some(&no_dia),
        "o valor recusado não pode ter sido gravado"
    );

    // Adiar um mês anda pelo CALENDÁRIO e preserva o intervalo — a conta que
    // ninguém quer escrever à mão no script de uma tela.
    let _ = motor.dispatch(&EngineMessage::UiClick("daqui_um_mes".into()));
    assert_ne!(
        motor.context().get("checkin"),
        Some(&checkin),
        "adiar um mês tem de mover a entrada"
    );
    assert!(
        motor
            .context()
            .get("resumo")
            .is_some_and(|r| r.contains("3 noites")),
        "o número de noites tem de sobreviver ao adiamento: {:?}",
        motor.context().get("resumo")
    );
}

/// A cadeia `<script src="…luau">` -> `init()` -> `ctx` -> binding, ponta a
/// ponta, num exemplo de verdade.
///
/// Morava no teste do `timepicker` até a 0.68, quando aquele exemplo perdeu o
/// script (o widget passou a fazer o trabalho). Mudou de exemplo para a
/// cobertura não sumir junto.
#[test]
fn test_exemplo_luau_externo_ponta_a_ponta() {
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor
        .register_component("contador", "examples/contador_externo/contador_externo.gv")
        .expect("registrar a tela do exemplo");
    motor.set_initial_screen("contador");

    // O `init()` do Lua só roda se o `<script src>` foi ligado e resolvido
    // relativo ao template.
    assert_eq!(
        motor.context().get("contador").map(String::as_str),
        Some("0"),
        "o init() do .luau precisa ter rodado"
    );

    // E um handler do script responde a uma ação vinda da UI.
    let _ = motor.dispatch(&EngineMessage::UiClick("incrementar".into()));
    assert_eq!(
        motor.context().get("contador").map(String::as_str),
        Some("1")
    );
}

#[test]
fn test_template_default_inline() {
    use glacier_ui::process_template;

    let mut ctx = glacier_ui::ContextMap::default();
    ctx.insert("nome".to_string(), "Ana".to_string());

    // Chave presente: usa o valor (o default é ignorado).
    assert_eq!(process_template("Oi {nome|visitante}", &ctx), "Oi Ana");
    // Chave ausente: cai no default.
    assert_eq!(
        process_template("Oi {cargo|visitante}", &ctx),
        "Oi visitante"
    );
    // Sem default e ausente: vazio (comportamento antigo, inalterado).
    assert_eq!(process_template("Oi {cargo}", &ctx), "Oi ");
    // Espaços em torno da chave e do default são aparados.
    assert_eq!(process_template("{ cargo | dev }", &ctx), "dev");
}

#[test]
fn test_atributo_numerico_templado() {
    // `size` (numérico) recebe `{prop}` de uma instância de componente e é
    // resolvido no eval — antes só atributos string aceitavam template.
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let card_path = "templates/test_num_card.xml";
    let main_path = "templates/test_num_main.xml";

    std::fs::write(card_path, envolve(r##"<text content="oi" size="{s}" />"##)).unwrap();
    std::fs::write(
        main_path,
        envolve(
            r##"<column>
            <NumCard s="28" />
            <NumCard />
        </column>"##,
        ),
    )
    .unwrap();

    motor.register_component("NumCard", card_path).unwrap();
    motor
        .register_component("test_num_main", main_path)
        .unwrap();

    let evaluated = motor.evaluated("test_num_main").unwrap();
    // Com prop: size templado resolve para 28.
    match &evaluated.children[0].kind {
        NodeType::Text { size, .. } => assert_eq!(*size, Some(28.0)),
        _ => panic!("esperava Text"),
    }
    // Sem prop: `{s}` resolve vazio -> não parseia -> size fica None.
    match &evaluated.children[1].kind {
        NodeType::Text { size, .. } => assert_eq!(*size, None),
        _ => panic!("esperava Text"),
    }

    std::fs::remove_file(card_path).ok();
    std::fs::remove_file(main_path).ok();
}

#[test]
fn test_foreach_com_componente() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();

    let main_path = "templates/test_lista.xml";
    let card_path = "templates/test_cartao.xml";

    // Componente reutilizável que recebe props.
    std::fs::write(
        card_path,
        envolve(
            r##"<container background="#222"><text content="{nome} - {cargo}" /></container>"##,
        ),
    )
    .unwrap();

    // Usa o componente pelo nome dentro de um ForEach, passando campos como props.
    std::fs::write(
        main_path,
        envolve(
            r##"
        <column>
            <foreach items="membros" var="m">
                <Cartao nome="{m.nome}" cargo="{m.cargo}" />
            </foreach>
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("Cartao", card_path).unwrap();
    motor.register_component("test_lista", main_path).unwrap();

    let data = r#"[
        {"nome": "Ana", "cargo": "Dev"},
        {"nome": "Bruno", "cargo": "Design"}
    ]"#;
    motor.define_data("membros", data);

    let evaluated = motor.evaluated("test_lista").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    assert_eq!(evaluated.children.len(), 2);

    // Cada iteração do loop deve produzir o Container do componente,
    // com as props já substituídas pelos valores do item.
    let primeiro = &evaluated.children[0];
    assert_eq!(primeiro.kind, NodeType::Container);
    if let NodeType::Text { content, .. } = &primeiro.children[0].kind {
        assert_eq!(content, "Ana - Dev");
    } else {
        panic!("Esperava Text dentro do primeiro cartão");
    }

    if let NodeType::Text { content, .. } = &evaluated.children[1].children[0].kind {
        assert_eq!(content, "Bruno - Design");
    } else {
        panic!("Esperava Text dentro do segundo cartão");
    }

    std::fs::remove_file(main_path).ok();
    std::fs::remove_file(card_path).ok();
}

#[test]
fn test_navegacao_historico() {
    let mut motor = GlacierUI::new();

    motor.set_initial_screen("home");
    assert_eq!(motor.current_screen(), Some("home"));

    motor.navigate_to("config");
    motor.navigate_to("perfil");
    assert_eq!(motor.current_screen(), Some("perfil"));

    // NavigateBack desempilha o histórico na ordem inversa.
    motor.navigate_back();
    assert_eq!(motor.current_screen(), Some("config"));
    motor.navigate_back();
    assert_eq!(motor.current_screen(), Some("home"));

    // Histórico vazio: navigate_back não muda a tela.
    motor.navigate_back();
    assert_eq!(motor.current_screen(), Some("home"));

    // Navigate para a tela já ativa não empilha duplicado.
    motor.navigate_to("home");
    motor.navigate_back();
    assert_eq!(motor.current_screen(), Some("home"));
}

#[test]
fn test_foreach() {
    let mut motor = GlacierUI::new();

    let path = "templates/test_foreach.xml";
    std::fs::create_dir_all("templates").ok();
    std::fs::write(
        path,
        envolve(
            r##"
        <column>
            <foreach items="items" var="it">
                <text content="Item: {it.name} ({it.val})" />
            </foreach>
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("test_for", path).unwrap();

    let data = r#"[
        {"name": "X", "val": "1"},
        {"name": "Y", "val": "2"}
    ]"#;
    motor.define_data("items", data);

    let evaluated = motor.evaluated("test_for").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    assert_eq!(evaluated.children.len(), 2);

    if let NodeType::Text { content, .. } = &evaluated.children[0].kind {
        assert_eq!(content, "Item: X (1)");
    } else {
        panic!("First child should be Text Item: X (1)");
    }

    if let NodeType::Text { content, .. } = &evaluated.children[1].kind {
        assert_eq!(content, "Item: Y (2)");
    } else {
        panic!("Second child should be Text Item: Y (2)");
    }

    std::fs::remove_file(path).ok();
}

// --- Nested components: behavior composition -------------------------------

use glacier_ui::{Component, Context, EngineMessage, Template};

/// Embrulha o layout de um template de teste no cabeçalho que todo `.xml` passou
/// a exigir na 0.61. Os testes escrevem arquivos, e é a arquivo que a regra se
/// aplica — markup inline (`Template::Inline`) segue sendo fragmento.
///
/// **Sem quebra de linha nas emendas** de propósito: alguns testes asseguram a
/// LINHA de um diagnóstico, e um `\n` depois do `<component>` deslocaria todas
/// elas em um.
fn envolve(layout: impl AsRef<str>) -> String {
    format!("<component>{}</component>", layout.as_ref())
}

/// Child component with its own behavior. Its button action is `ping`.
struct ChildComp;
impl Component for ChildComp {
    fn name(&self) -> &str {
        "ChildComp"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
container {
  button(text = C, on_click = ping)
}
"##
            .into(),
        )
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        if action == "ping" {
            ctx.set("child_pinged", "true");
        }
    }
}

/// Parent owns ChildComp and references it in its own template.
struct ParentComp;
impl Component for ParentComp {
    fn name(&self) -> &str {
        "parent"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
container {
  button(text = P, on_click = parent_act)
  ChildComp
}
"##
            .into(),
        )
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        if action == "parent_act" {
            ctx.set("parent_acted", "true");
        }
    }
    fn children(&self) -> Vec<Box<dyn Component>> {
        vec![Box::new(ChildComp)]
    }
}

/// Collects every `Button.on_click` in an evaluated tree.
fn collect_clicks(node: &UiNode, out: &mut Vec<String>) {
    if let NodeType::Button {
        on_click: Some(a), ..
    } = &node.kind
    {
        out.push(a.clone());
    }
    for c in &node.children {
        collect_clicks(c, out);
    }
}

#[test]
fn test_nested_component_action_namespacing() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(ParentComp)).unwrap();
    motor.set_initial_screen("parent");

    // Both the child template (registered in cascade) and the parent exist.
    assert!(motor.is_registered("parent"));
    assert!(motor.is_registered("ChildComp"));

    // The child's action got namespaced; the parent's stayed plain.
    let evaluated = motor.evaluated("parent").unwrap();
    let mut clicks = Vec::new();
    collect_clicks(evaluated, &mut clicks);
    assert!(
        clicks.contains(&"parent_act".to_string()),
        "got {:?}",
        clicks
    );
    assert!(
        clicks.contains(&"ChildComp::ping".to_string()),
        "got {:?}",
        clicks
    );
}

#[test]
fn test_nested_component_action_routing() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(ParentComp)).unwrap();
    motor.set_initial_screen("parent");

    // A namespaced action reaches the child's update, not the parent's.
    let _ = motor.dispatch(&EngineMessage::UiClick("ChildComp::ping".into()));
    assert_eq!(
        motor.get_data("child_pinged").map(String::as_str),
        Some("true")
    );
    assert_eq!(motor.get_data("parent_acted"), None);

    // A plain action falls back to the active screen (the parent).
    let _ = motor.dispatch(&EngineMessage::UiClick("parent_act".into()));
    assert_eq!(
        motor.get_data("parent_acted").map(String::as_str),
        Some("true")
    );
}

// --- Drag-and-drop list reordering ------------------------------------------

/// A reorderable list (`ForEach ... onReorder="reordered" reorderKey="key"`)
/// with a `dragHandle` on each item's `Text`. Records the final order it's
/// asked to persist.
struct EnvComp;
impl Component for EnvComp {
    fn name(&self) -> &str {
        "envcomp"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
column {
  foreach(items = rows, var = e, on_reorder = reordered, reorder_key = key) {
    row {
      text(content = @e.key, drag_handle = true)
    }
  }
}
"##
            .into(),
        )
    }
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
        if action == "reordered" {
            ctx.set("last_order", value.unwrap_or_default());
        }
    }
}

#[test]
fn test_drag_reorder_end_to_end() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(EnvComp)).unwrap();
    motor.set_initial_screen("envcomp");
    motor.define_data("rows", r#"[{"key":"a"},{"key":"b"},{"key":"c"}]"#);

    // Grab "a", drag it over "c" — order live-reflows to [b, c, a].
    let _ = motor.dispatch(&EngineMessage::DragStart {
        list: "rows".into(),
        reorder_key: "key".into(),
        on_reorder: "reordered".into(),
        order: vec!["a".into(), "b".into(), "c".into()],
        key: "a".into(),
    });
    let _ = motor.dispatch(&EngineMessage::DragHover {
        list: "rows".into(),
        key: "c".into(),
    });
    assert_eq!(
        motor.get_data("rows").map(String::as_str),
        Some(r#"[{"key":"b"},{"key":"c"},{"key":"a"}]"#),
        "context should reflect the live reflow while still dragging",
    );
    assert_eq!(
        motor.get_data("last_order"),
        None,
        "onReorder only fires on drop"
    );

    // Drop: the component's `update` receives the final order.
    let _ = motor.dispatch(&EngineMessage::DragEnd);
    assert_eq!(
        motor.get_data("last_order").map(String::as_str),
        Some(r#"["b","c","a"]"#)
    );

    // A stray release with nothing in progress is a harmless no-op.
    let _ = motor.dispatch(&EngineMessage::DragEnd);
}

#[test]
fn test_drag_hover_ignores_other_lists_and_self() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(EnvComp)).unwrap();
    motor.set_initial_screen("envcomp");
    motor.define_data("rows", r#"[{"key":"a"},{"key":"b"}]"#);

    let _ = motor.dispatch(&EngineMessage::DragStart {
        list: "rows".into(),
        reorder_key: "key".into(),
        on_reorder: "reordered".into(),
        order: vec!["a".into(), "b".into()],
        key: "a".into(),
    });
    // Hovering a different list, or the dragged item itself, changes nothing.
    let _ = motor.dispatch(&EngineMessage::DragHover {
        list: "other".into(),
        key: "b".into(),
    });
    let _ = motor.dispatch(&EngineMessage::DragHover {
        list: "rows".into(),
        key: "a".into(),
    });
    assert_eq!(
        motor.get_data("rows").map(String::as_str),
        Some(r#"[{"key":"a"},{"key":"b"}]"#)
    );

    let _ = motor.dispatch(&EngineMessage::DragEnd);
    assert_eq!(
        motor.get_data("last_order").map(String::as_str),
        Some(r#"["a","b"]"#)
    );
}

#[test]
fn test_gss_fill_and_max_width_resolve_from_class() {
    // `.panel { width: fill; max_width: N }` — the responsive readability-cap
    // pattern (fill up to N, shrink below). Both must land on the node.
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let gss = "templates/test_maxw.gss";
    std::fs::write(gss, ".panel { width: fill; max_width: 640; }").unwrap();

    let path = "templates/test_maxw.xml";
    std::fs::write(path, envolve(r##"<container class="panel" />"##)).unwrap();

    motor.load_stylesheet(gss).unwrap();
    motor.register_component("maxw", path).unwrap();

    let n = motor.evaluated("maxw").unwrap();
    assert_eq!(
        n.width.as_deref(),
        Some("fill"),
        "width: fill applies from the class"
    );
    assert_eq!(n.max_width, Some(640.0), "max-width applies from the class");

    std::fs::remove_file(gss).ok();
    std::fs::remove_file(path).ok();
}

#[test]
fn test_gss_size_and_bold_reach_a_textinput() {
    // Um "título editável" é um `textinput` com `size`/`bold` na classe: o
    // `.gss` precisa chegar ao nó (antes só o `Button` recebia).
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let gss = "templates/test_titulo_input.gss";
    std::fs::write(gss, ".titulo { size: 30; bold: true; }").unwrap();

    let path = "templates/test_titulo_input.xml";
    std::fs::write(path, envolve(r##"<textinput class="titulo" />"##)).unwrap();

    motor.load_stylesheet(gss).unwrap();
    motor.register_component("titulo_input", path).unwrap();

    let n = motor.evaluated("titulo_input").unwrap();
    assert_eq!(
        n.text_size(),
        Some(30.0),
        "size da classe chega ao textinput"
    );
    assert_eq!(
        n.text_bold(),
        Some(true),
        "bold da classe chega ao textinput"
    );

    std::fs::remove_file(gss).ok();
    std::fs::remove_file(path).ok();
}

/// Helper: extract the `color` of an evaluated Text node.
fn text_color(node: &NodeType) -> Option<String> {
    if let NodeType::Text { color, .. } = node {
        color.clone()
    } else {
        None
    }
}

#[test]
fn test_link_stylesheet_is_global() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let global_gss = "templates/test_global.gss";
    std::fs::write(global_gss, ".box { padding: 5; color: #111111; }").unwrap();

    // Only component A declares this <link>, but it must still reach B: a
    // `<link rel="stylesheet">` is always global, regardless of which
    // template declares it. It overrides `.box`'s padding and adds `.linked`.
    let linked_gss = "templates/test_linked.gss";
    std::fs::write(
        linked_gss,
        ".box { padding: 9; } .linked { color: #abcabc; }",
    )
    .unwrap();

    // A links the sheet (as a top-level sibling, before its root, to
    // exercise the <link> hoisting in parse_xml).
    let a_path = "templates/test_scoped_a.xml";
    std::fs::write(
        a_path,
        envolve(
            r##"
        <link rel="stylesheet" href="templates/test_linked.gss" />
        <text class="box linked" content="A" />
        "##,
        ),
    )
    .unwrap();

    // B doesn't declare the <link> itself, but should see its effect anyway.
    let b_path = "templates/test_scoped_b.xml";
    std::fs::write(
        b_path,
        envolve(r##"<text class="box linked" content="B" />"##),
    )
    .unwrap();

    motor.load_stylesheet(global_gss).unwrap();
    motor.register_component("a", a_path).unwrap();
    motor.register_component("b", b_path).unwrap();

    let a = motor.evaluated("a").unwrap().clone();
    let b = motor.evaluated("b").unwrap().clone();

    assert_eq!(
        a.padding.as_deref(),
        Some("9"),
        "linked class overrides global padding in A"
    );
    assert_eq!(
        text_color(&a.kind).as_deref(),
        Some("#abcabc"),
        "linked class color applies in A"
    );

    // B: the sheet A linked applies here too, since <link rel="stylesheet"> is global.
    assert_eq!(
        b.padding.as_deref(),
        Some("9"),
        "linked sheet reaches B even though only A declared the <link>"
    );
    assert_eq!(
        text_color(&b.kind).as_deref(),
        Some("#abcabc"),
        "linked class color reaches B too"
    );

    std::fs::remove_file(global_gss).ok();
    std::fs::remove_file(linked_gss).ok();
    std::fs::remove_file(a_path).ok();
    std::fs::remove_file(b_path).ok();
}

#[test]
fn test_inline_style_block_default_is_local() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let global_gss = "templates/test_istyle_global.gss";
    std::fs::write(global_gss, ".box { padding: 5; color: #111111; }").unwrap();

    // A declares a plain inline style, now local: it overrides the global
    // `.box` and adds `.inlined` only inside A.
    let a_path = "templates/test_istyle_a.xml";
    std::fs::write(
        a_path,
        envolve(
            r##"
        <style>
            .box { padding: 9; }
            .inlined { color: #abcabc; }
        </style>
        <text class="box inlined" content="A" />
        "##,
        ),
    )
    .unwrap();

    // B declares nothing, and must not see A's local <style>.
    let b_path = "templates/test_istyle_b.xml";
    std::fs::write(
        b_path,
        envolve(r##"<text class="box inlined" content="B" />"##),
    )
    .unwrap();

    motor.load_stylesheet(global_gss).unwrap();
    motor.register_component("a", a_path).unwrap();
    motor.register_component("b", b_path).unwrap();

    let a = motor.evaluated("a").unwrap().clone();
    let b = motor.evaluated("b").unwrap().clone();

    assert_eq!(
        a.padding.as_deref(),
        Some("9"),
        "inline <style> overrides global padding"
    );
    assert_eq!(
        text_color(&a.kind).as_deref(),
        Some("#abcabc"),
        "inline class color applies in A"
    );

    // B: the global sheet still reaches it; A's local rules do not.
    assert_eq!(
        b.padding.as_deref(),
        Some("5"),
        "B keeps the global padding and does not inherit A's local override"
    );
    assert_eq!(
        text_color(&b.kind).as_deref(),
        Some("#111111"),
        "B does not see A's local class color"
    );

    std::fs::remove_file(global_gss).ok();
    std::fs::remove_file(a_path).ok();
    std::fs::remove_file(b_path).ok();
}

#[test]
fn test_inline_style_block_scoped_true_is_scoped() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    // Global sheet seen by everyone.
    let global_gss = "templates/test_istyle_scoped_global.gss";
    std::fs::write(global_gss, ".box { padding: 5; color: #111111; }").unwrap();

    // A declares an inline <style scoped="true">, which overrides `.box` and
    // adds `.scoped` only within A's own subtree.
    let a_path = "templates/test_istyle_scoped_a.xml";
    std::fs::write(
        a_path,
        envolve(
            r##"
        <style scoped="true">
            .box { padding: 9; }
            .scoped { color: #abcabc; }
        </style>
        <text class="box scoped" content="A" />
        "##,
        ),
    )
    .unwrap();

    // B declares nothing: it only sees the global sheet.
    let b_path = "templates/test_istyle_scoped_b.xml";
    std::fs::write(
        b_path,
        envolve(r##"<text class="box scoped" content="B" />"##),
    )
    .unwrap();

    motor.load_stylesheet(global_gss).unwrap();
    motor.register_component("a", a_path).unwrap();
    motor.register_component("b", b_path).unwrap();

    let a = motor.evaluated("a").unwrap().clone();
    let b = motor.evaluated("b").unwrap().clone();

    // A: scoped `.box` overrides padding (9 vs global 5); `.scoped` provides color.
    assert_eq!(
        a.padding.as_deref(),
        Some("9"),
        "scoped class should override global padding"
    );
    assert_eq!(
        text_color(&a.kind).as_deref(),
        Some("#abcabc"),
        "scoped class color applies in A"
    );

    // B: only the global `.box` applies; `.scoped` is invisible outside A's scope.
    assert_eq!(b.padding.as_deref(), Some("5"), "B uses global padding");
    assert_eq!(
        text_color(&b.kind).as_deref(),
        Some("#111111"),
        "B uses global color; scoped class has no effect"
    );

    std::fs::remove_file(global_gss).ok();
    std::fs::remove_file(a_path).ok();
    std::fs::remove_file(b_path).ok();
}

#[test]
fn test_inline_style_overrides_linked_by_document_order() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    // A linked sheet sets the color; a later inline <style> overrides it —
    // both are global, but a component's own <link>s are installed before its
    // own inline blocks, so document order still determines who wins.
    let linked = "templates/test_istyle_order.gss";
    std::fs::write(linked, ".tag { color: #aaaaaa; padding: 3; }").unwrap();

    let path = "templates/test_istyle_order.xml";
    std::fs::write(
        path,
        envolve(
            r##"
        <link rel="stylesheet" href="templates/test_istyle_order.gss" />
        <style>.tag { color: #bbbbbb; }</style>
        <text class="tag" content="x" />
        "##,
        ),
    )
    .unwrap();

    motor.register_component("ord", path).unwrap();

    let n = motor.evaluated("ord").unwrap();
    assert_eq!(
        text_color(&n.kind).as_deref(),
        Some("#bbbbbb"),
        "later inline <style> wins over the linked sheet"
    );
    assert_eq!(
        n.padding.as_deref(),
        Some("3"),
        "padding still comes from the linked sheet"
    );

    std::fs::remove_file(linked).ok();
    std::fs::remove_file(path).ok();
}

#[test]
fn test_inline_style_reloads_with_template() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let path = "templates/test_istyle_reload.xml";
    std::fs::write(
        path,
        envolve(r##"<style>.t { color: #010101; }</style><text class="t" content="x" />"##),
    )
    .unwrap();
    motor.register_component("rel", path).unwrap();
    let n = motor.evaluated("rel").unwrap();
    assert_eq!(text_color(&n.kind).as_deref(), Some("#010101"));

    // Edit the inline style; bump mtime so the reload check picks it up.
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(
        path,
        envolve(r##"<style>.t { color: #020202; }</style><text class="t" content="x" />"##),
    )
    .unwrap();
    let _ = filetime_touch(path);
    motor.check_reload();

    let n = motor.evaluated("rel").unwrap();
    assert_eq!(
        text_color(&n.kind).as_deref(),
        Some("#020202"),
        "inline style rebuilds when the template reloads"
    );

    std::fs::remove_file(path).ok();
}

/// Sets a file's mtime to now, so `check_reload` reliably sees it as changed
/// even on filesystems with coarse timestamps.
fn filetime_touch(path: &str) -> std::io::Result<()> {
    use std::time::SystemTime;
    let f = std::fs::OpenOptions::new().write(true).open(path)?;
    f.set_modified(SystemTime::now())
}

#[test]
fn test_inline_attribute_wins_over_class() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let gss = "templates/test_inline.gss";
    std::fs::write(gss, ".tag { color: #aaaaaa; padding: 3; }").unwrap();

    let path = "templates/test_inline.xml";
    // Inline color overrides the class; padding falls back to the class.
    std::fs::write(
        path,
        envolve(r##"<text class="tag" content="x" color="#ff0000" />"##),
    )
    .unwrap();

    motor.load_stylesheet(gss).unwrap();
    motor.register_component("inline", path).unwrap();

    let n = motor.evaluated("inline").unwrap();
    assert_eq!(
        text_color(&n.kind).as_deref(),
        Some("#ff0000"),
        "inline color wins"
    );
    assert_eq!(
        n.padding.as_deref(),
        Some("3"),
        "padding comes from the class"
    );

    std::fs::remove_file(gss).ok();
    std::fs::remove_file(path).ok();
}

#[test]
fn test_link_rel_import() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let child = "templates/test_li_child.xml";
    std::fs::write(child, envolve(r##"<text content="child:{x}" />"##)).unwrap();

    let parent = "templates/test_li_parent.xml";
    // Declarative import via <link>; the component is then referenced by name.
    std::fs::write(
        parent,
        envolve(
            r##"
        <link rel="import" href="templates/test_li_child.xml" as="ChildLink" />
        <column>
            <ChildLink x="42" />
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("parent", parent).unwrap();

    // The imported component must be registered and inlined with its prop.
    assert!(
        motor.is_registered("ChildLink"),
        "import should register the component"
    );
    let ev = motor.evaluated("parent").unwrap();
    assert_eq!(ev.children.len(), 1);
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "child:42");
    } else {
        panic!("expected the imported Text");
    }

    std::fs::remove_file(child).ok();
    std::fs::remove_file(parent).ok();
}

#[test]
fn test_textarea_parses_and_syncs() {
    // A `<textarea>` parses to its own node and the engine seeds a stateful
    // editor buffer from the bound context value.
    let xml = r##"<textarea value="dotenv" placeholder="KEY=VALUE" on_change="env_changed" />"##;
    let ast = UiNode::parse_xml(xml).unwrap();
    match &ast.kind {
        NodeType::TextArea {
            value_var,
            placeholder,
            on_change,
            readonly,
            ..
        } => {
            assert_eq!(value_var, "dotenv");
            assert_eq!(placeholder, "KEY=VALUE");
            assert_eq!(on_change, "env_changed");
            assert!(!readonly, "readonly deve ser falso por padrão");
        }
        other => panic!("expected TextArea, got {other:?}"),
    }

    // `readonly` liga via atributo.
    let ro = UiNode::parse_xml(r##"<textarea value="x" read_only="true" />"##).unwrap();
    match &ro.kind {
        NodeType::TextArea { readonly, .. } => assert!(readonly, "readonly=true deve parsear"),
        other => panic!("expected TextArea, got {other:?}"),
    }

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_textarea.xml";
    std::fs::write(tpl, envolve(xml)).unwrap();
    motor.register_component("tacomp", tpl).unwrap();
    // Só a tela ativa (ou um `keep_evaluated`) fica avaliada — ver reevaluate_all.
    motor.set_initial_screen("tacomp");
    motor.define_data("dotenv", "FOO=1\nBAR=2");
    // A reevaluation seeds the editor buffer from the context without panicking.
    motor.reevaluate_all().unwrap();
    assert!(motor.render("tacomp").is_ok());

    std::fs::remove_file(tpl).ok();
}

#[test]
fn test_select_parses_and_renders() {
    // A `<select>` parses to its own node and renders from a context JSON array,
    // marking the bound value as selected.
    let xml = r##"<select options="repos" value="chosen" on_change="pick" placeholder="escolha" label_field="full_name" value_field="clone_url" />"##;
    let ast = UiNode::parse_xml(xml).unwrap();
    match &ast.kind {
        NodeType::Select {
            options,
            value_var,
            on_change,
            placeholder,
            label_field,
            value_field,
            ..
        } => {
            assert_eq!(options, "repos");
            assert_eq!(value_var, "chosen");
            assert_eq!(on_change, "pick");
            assert_eq!(placeholder, "escolha");
            assert_eq!(label_field, "full_name");
            assert_eq!(value_field, "clone_url");
        }
        other => panic!("expected Select, got {other:?}"),
    }

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_select.xml";
    std::fs::write(tpl, envolve(xml)).unwrap();
    motor.register_component("selcomp", tpl).unwrap();
    motor.set_initial_screen("selcomp");
    motor.define_data(
        "repos",
        r##"[{"full_name":"org/a","clone_url":"https://x/a.git"},{"full_name":"org/b","clone_url":"https://x/b.git"}]"##,
    );
    motor.define_data("chosen", "https://x/b.git");
    motor.reevaluate_all().unwrap();
    assert!(motor.render("selcomp").is_ok());

    std::fs::remove_file(tpl).ok();
}

#[test]
fn test_if_else_inside_foreach() {
    // Regression: `<if>`/`<template else>` nested directly under a `<foreach>` must be
    // resolved per item (only the matching branch renders), not emitted as
    // plain nodes with both branches expanded.
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let data = "templates/test_ifforeach.json";
    std::fs::write(
        data,
        r##"{ "rows": [ {"filler":"0","name":"api"}, {"filler":"1","name":"x"}, {"filler":"0","name":"web"} ] }"##,
    )
    .unwrap();

    let tpl = "templates/test_ifforeach.xml";
    std::fs::write(
        tpl,
        envolve(
            r##"
        <link rel="data" href="templates/test_ifforeach.json" as="d" />
        <column>
            <foreach items="d.rows" var="r">
                <template if="{r.filler}" equals="1">
                    <text content="GAP" />
                </template>
                <template else>
                    <text content="{r.name}" />
                </template>
            </foreach>
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("ifforeach", tpl).unwrap();

    let ev = motor.evaluated("ifforeach").unwrap();
    let texts: Vec<String> = ev
        .children
        .iter()
        .filter_map(|c| {
            if let NodeType::Text { content, .. } = &c.kind {
                Some(content.clone())
            } else {
                None
            }
        })
        .collect();
    // Exactly one node per item, picking the right branch.
    assert_eq!(texts, vec!["api", "GAP", "web"]);

    std::fs::remove_file(data).ok();
    std::fs::remove_file(tpl).ok();
}

#[test]
fn test_link_rel_data() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let data = "templates/test_data.json";
    std::fs::write(
        data,
        r##"{ "title": "Olá", "users": [ {"name": "Ana"}, {"name": "Bob"} ] }"##,
    )
    .unwrap();

    let tpl = "templates/test_data.xml";
    std::fs::write(
        tpl,
        envolve(
            r##"
        <link rel="data" href="templates/test_data.json" as="app" />
        <column>
            <text content="{app.title}" />
            <foreach items="app.users" var="u">
                <text content="{u.name}" />
            </foreach>
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("datacomp", tpl).unwrap();

    // Object field flattened to `app.title`.
    assert_eq!(motor.get_data("app.title").map(String::as_str), Some("Olá"));

    let ev = motor.evaluated("datacomp").unwrap();
    // 1 title + 2 ForEach-expanded users.
    assert_eq!(ev.children.len(), 3, "title + two users");
    let names: Vec<String> = ev
        .children
        .iter()
        .filter_map(|c| {
            if let NodeType::Text { content, .. } = &c.kind {
                Some(content.clone())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(names, vec!["Olá", "Ana", "Bob"]);

    std::fs::remove_file(data).ok();
    std::fs::remove_file(tpl).ok();
}

#[test]
fn test_link_rel_theme() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let theme = "templates/test_theme.json";
    std::fs::write(
        theme,
        r##"{ "name": "test", "background": "#102030", "text": "#FFFFFF", "primary": "#A0B0C0", "success": "#00FF00", "danger": "#FF0000" }"##,
    ).unwrap();

    let tpl = "templates/test_theme.xml";
    std::fs::write(
        tpl,
        envolve(
            r##"
        <link rel="theme" href="templates/test_theme.json" />
        <text content="x" />
        "##,
        ),
    )
    .unwrap();

    // Default theme before loading anything is Dark.
    assert!(motor.custom_theme().is_none());

    motor.register_component("themecomp", tpl).unwrap();

    assert!(
        motor.custom_theme().is_some(),
        "theme link should set a custom theme"
    );
    let bg = motor.theme().palette().background;
    assert!((bg.r - 16.0 / 255.0).abs() < 1e-6, "background red channel");
    assert!(
        (bg.g - 32.0 / 255.0).abs() < 1e-6,
        "background green channel"
    );
    assert!(
        (bg.b - 48.0 / 255.0).abs() < 1e-6,
        "background blue channel"
    );

    std::fs::remove_file(theme).ok();
    std::fs::remove_file(tpl).ok();
}

// ── New widgets & async bridge (v0.2) ───────────────────────────────────────

#[test]
fn parses_new_widget_tags() {
    let xml = r##"
    <column>
        <scrollable direction="vertical"><text content="a" /></scrollable>
        <checkbox label="Remember" checked="remember" on_toggle="toggle_remember" />
        <toggle label="Enabled" checked="enabled" on_toggle="toggle_enabled" />
        <rule direction="horizontal" />
        <svg source="icons/rocket.svg" color="#89B4FA" />
    </column>
    "##;
    let ast = UiNode::parse_xml(xml).unwrap();
    let kinds: Vec<&NodeType> = ast.children.iter().map(|c| &c.kind).collect();
    assert!(matches!(kinds[0], NodeType::Scrollable { .. }));
    assert!(matches!(kinds[1], NodeType::Checkbox { .. }));
    assert!(matches!(kinds[2], NodeType::Toggle { .. }));
    assert!(matches!(kinds[3], NodeType::Rule { horizontal: true }));
    assert!(matches!(kinds[4], NodeType::Svg { .. }));

    if let NodeType::Checkbox {
        label,
        checked_var,
        on_toggle,
        tristate,
    } = &ast.children[1].kind
    {
        assert_eq!(label, "Remember");
        assert_eq!(checked_var, "remember");
        assert_eq!(on_toggle, "toggle_remember");
        assert!(!tristate, "sem o atributo, um checkbox é binário");
    } else {
        panic!("expected checkbox");
    }
}

#[test]
fn parses_font_gradient_text_align() {
    let xml =
        r##"<text content="Hi" font="mono" gradient="180 #000000 #FFFFFF" text_align="center" />"##;
    let ast = UiNode::parse_xml(xml).unwrap();
    assert_eq!(ast.font(), Some("mono"));
    assert_eq!(ast.gradient(), Some("180 #000000 #FFFFFF"));
    assert_eq!(ast.text_align(), Some("center"));
}

#[test]
fn context_patch_merges_into_context() {
    use glacier_ui::EngineMessage;
    let mut motor = GlacierUI::new();
    let _task = motor.dispatch(&EngineMessage::ContextPatch(vec![
        ("status".into(), "ok".into()),
        ("count".into(), "3".into()),
    ]));
    assert_eq!(motor.get_data("status").map(String::as_str), Some("ok"));
    assert_eq!(motor.get_data("count").map(String::as_str), Some("3"));
}

#[test]
fn gss_supports_font_and_text_align() {
    use glacier_ui::StyleSheet;
    let sheet = StyleSheet::parse(".mono { font: mono; text_align: center; }").unwrap();
    let rule = sheet.rules.get("mono").unwrap();
    assert_eq!(rule.font.as_deref(), Some("mono"));
    assert_eq!(rule.text_align.as_deref(), Some("center"));
}

#[test]
fn test_directives_as_attributes() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_directives_attr.xml";
    std::fs::write(
        path,
        envolve(
            r##"
        <column>
            <text content="Olá, {usuario}" if="{logado}" />
            <text content="Entre, por favor" else />
            <text content="painel admin" if="{papel}" equals="admin" />
            <text content="painel comum" if="{papel}" not_equals="admin" />
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("cond_attr", path).unwrap();

    // Estado inicial: deslogado, papel comum
    motor.define_value("logado", false);
    motor.define_data("usuario", "Ana");
    motor.define_data("papel", "user");

    let ev = motor.evaluated("cond_attr").unwrap();
    // O primeiro Text (if) é ocultado. O segundo Text (else) é exibido.
    // O terceiro (if papel equals admin) é ocultado. O quarto (if papel notEquals admin) é exibido.
    assert_eq!(ev.children.len(), 2);
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "Entre, por favor");
    } else {
        panic!("esperava o Text do else");
    }
    if let NodeType::Text { content, .. } = &ev.children[1].kind {
        assert_eq!(content, "painel comum");
    } else {
        panic!("esperava o Text de papel comum");
    }

    // Logado como admin
    motor.define_value("logado", true);
    motor.define_data("papel", "admin");

    let ev = motor.evaluated("cond_attr").unwrap();
    // O primeiro Text (if) é exibido. O segundo (else) é ocultado.
    // O terceiro (if papel equals admin) é exibido. O quarto (if papel notEquals admin) é ocultado.
    assert_eq!(ev.children.len(), 2);
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "Olá, Ana");
    } else {
        panic!("esperava o Text do if");
    }
    if let NodeType::Text { content, .. } = &ev.children[1].kind {
        assert_eq!(content, "painel admin");
    } else {
        panic!("esperava o Text do admin");
    }

    std::fs::remove_file(path).ok();
}

#[test]
fn test_precedence_foreach_if_attributes() {
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_precedence.xml";
    std::fs::write(
        path,
        envolve(
            r##"
        <column>
            <text content="Item: {u.nome}" for_each="usuarios" var="u" if="{u.ativo}" />
        </column>
        "##,
        ),
    )
    .unwrap();

    motor.register_component("precedence", path).unwrap();

    let json = serde_json::json!([
        { "nome": "Clara", "ativo": true },
        { "nome": "Sophia", "ativo": false },
        { "nome": "Mateus", "ativo": true }
    ])
    .to_string();
    motor.define_data("usuarios", &json);

    let ev = motor.evaluated("precedence").unwrap();
    // Deve renderizar apenas "Clara" e "Mateus", pois "Sophia" tem ativo="false".
    assert_eq!(ev.children.len(), 2);
    if let NodeType::Text { content, .. } = &ev.children[0].kind {
        assert_eq!(content, "Item: Clara");
    } else {
        panic!("esperava o primeiro item");
    }
    if let NodeType::Text { content, .. } = &ev.children[1].kind {
        assert_eq!(content, "Item: Mateus");
    } else {
        panic!("esperava o segundo item");
    }

    std::fs::remove_file(path).ok();
}

#[test]
fn test_unknown_extension_falls_back_to_xml() {
    // Extensão desconhecida (.tmpl) deve usar o parser XML.
    let mut motor = GlacierUI::new();

    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_fallback.tmpl";
    std::fs::write(
        path,
        envolve(r##"<text content="via XML fallback" size="18" />"##),
    )
    .unwrap();

    motor.register_component("fallback", path).unwrap();

    let ev = motor.evaluated("fallback").unwrap();
    if let NodeType::Text { content, .. } = &ev.kind {
        assert_eq!(content, "via XML fallback");
    } else {
        panic!("esperava um Text parseado pelo fallback XML");
    }

    std::fs::remove_file(path).ok();
}

// --- Formulários (`<form>` / `formControl`) ---------------------------------

/// Coleta, em ordem de documento, cada nó com `formControl` definido: o nome
/// do controle e o próprio nó (já avaliado/hidratado), clonado para escapar do
/// empréstimo da árvore.
fn collect_form_inputs(node: &UiNode, out: &mut Vec<(String, UiNode)>) {
    if let Some(name) = node.form_control() {
        out.push((name.to_string(), node.clone()));
    }
    for child in &node.children {
        collect_form_inputs(child, out);
    }
}

/// Componente com um `<form>` de dois campos, usado pelos testes de
/// hidratação e de dispatch abaixo.
struct FormTestComp;
impl Component for FormTestComp {
    fn name(&self) -> &str {
        "formtest"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
form(on_submit = enviar) {
  textinput(form_control = usuario)
  textinput(form_control = senha, secure = true)
}
"##
            .into(),
        )
    }
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
        match action {
            "usuario" => {
                ctx.set("usuario", value.unwrap_or_default());
            }
            "senha" => {
                ctx.set("senha", value.unwrap_or_default());
            }
            _ => {}
        }
    }
    // `onSubmit` ("enviar") is routed to `on_form_submit`, not `update` — see
    // `test_ui_submit_always_dispatches_regardless_of_next_focus` below.
    fn on_form_submit(&mut self, _action: &str, ctx: &mut Context) {
        ctx.set("enviado", "true");
    }
}

#[test]
fn test_form_hydrates_scope_submit_and_next_focus() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(FormTestComp)).unwrap();
    motor.set_initial_screen("formtest");

    let evaluated = motor.evaluated("formtest").unwrap();
    let mut inputs = Vec::new();
    collect_form_inputs(evaluated, &mut inputs);
    assert_eq!(
        inputs.len(),
        2,
        "esperava 2 inputs ligados a formControl, veio {:?}",
        inputs.iter().map(|(n, _)| n).collect::<Vec<_>>()
    );

    let (usuario_name, usuario) = &inputs[0];
    let (senha_name, senha) = &inputs[1];
    assert_eq!(usuario_name, "usuario");
    assert_eq!(senha_name, "senha");

    // O `onSubmit` do `<form>` chega em todo controle, para o Enter sempre
    // disparar a submissão — independente de qual campo está com foco.
    assert_eq!(usuario.form_submit_action(), Some("enviar"));
    assert_eq!(senha.form_submit_action(), Some("enviar"));

    // Mesmo `scope` (prefixo do id de foco) em ambos, por pertencerem ao
    // mesmo `<form>`.
    assert!(usuario.form_scope().is_some());
    assert_eq!(usuario.form_scope(), senha.form_scope());

    // Enter em "usuario" também avança o foco para "senha"; em "senha" (o
    // último campo) não há próximo.
    assert_eq!(usuario.form_next_focus(), Some("senha"));
    assert_eq!(senha.form_next_focus(), None);
}

#[test]
fn test_form_control_input_dispatches_like_on_change() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(FormTestComp)).unwrap();
    motor.set_initial_screen("formtest");

    // `TextInput formControl="usuario"` sem `onChange` explícito usa o nome
    // do controle como ação — o mesmo canal que um `onChange` manual usaria.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "usuario".into(),
        value: "ana".into(),
    });
    assert_eq!(motor.get_data("usuario").map(String::as_str), Some("ana"));
}

#[test]
fn test_ui_submit_always_dispatches_regardless_of_next_focus() {
    // Enter num campo com próximo: dispara `onSubmit` e pede foco adiante.
    let mut motor = GlacierUI::new();
    motor.register(Box::new(FormTestComp)).unwrap();
    motor.set_initial_screen("formtest");
    let _ = motor.dispatch(&EngineMessage::UiSubmit {
        action: "enviar".into(),
        error_action: String::new(),
        error_prefix: "erro_".into(),
        scope: "formtest::".into(),
        next_focus: Some("glacier_form::formtest::senha".into()),
    });
    assert_eq!(motor.get_data("enviado").map(String::as_str), Some("true"));

    // Enter no último campo (sem próximo): ainda assim dispara `onSubmit` — a
    // decisão de aceitar ou não fica com o `on_form_submit` do componente (via
    // `Form::is_valid()`), não com o motor.
    let mut motor2 = GlacierUI::new();
    motor2.register(Box::new(FormTestComp)).unwrap();
    motor2.set_initial_screen("formtest");
    let _ = motor2.dispatch(&EngineMessage::UiSubmit {
        action: "enviar".into(),
        error_action: String::new(),
        error_prefix: "erro_".into(),
        scope: "formtest::".into(),
        next_focus: None,
    });
    assert_eq!(motor2.get_data("enviado").map(String::as_str), Some("true"));
}

#[test]
fn test_form_control_defaults_value_and_on_change() {
    let xml = r#"
        <form on_submit="entrar">
            <textinput form_control="usuario" />
        </form>
    "#;
    let ast = UiNode::parse_xml(xml).unwrap();
    match &ast.kind {
        NodeType::Form { on_submit, .. } => assert_eq!(on_submit.as_deref(), Some("entrar")),
        other => panic!("esperava NodeType::Form, veio {:?}", other),
    }

    let input = &ast.children[0];
    assert_eq!(input.form_control(), Some("usuario"));
    match &input.kind {
        NodeType::TextInput {
            value_var,
            on_change,
            ..
        } => {
            assert_eq!(value_var, "usuario");
            assert_eq!(on_change, "usuario");
        }
        other => panic!("esperava NodeType::TextInput, veio {:?}", other),
    }
}

#[test]
fn test_form_control_respects_explicit_value_and_on_change() {
    let xml = r#"
        <form>
            <textinput form_control="usuario" value="outro_valor" on_change="outraAcao" />
        </form>
    "#;
    let ast = UiNode::parse_xml(xml).unwrap();
    let input = &ast.children[0];
    match &input.kind {
        NodeType::TextInput {
            value_var,
            on_change,
            ..
        } => {
            assert_eq!(value_var, "outro_valor");
            assert_eq!(on_change, "outraAcao");
        }
        other => panic!("esperava NodeType::TextInput, veio {:?}", other),
    }
}

// ── Declarative <form> validation (rules="" / on_validation_error / :invalid) ──

struct ValidatedFormComp;
impl Component for ValidatedFormComp {
    fn name(&self) -> &str {
        "vform"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
form(name = cad, on_submit = salvar, on_validation_error = apontar) {
  input(form_control = nome, rules = "required|minlen:3", msg = "nome curto")
  input(form_control = cpf, rules = "digits:11")
  button(type = submit, text = ok)
}
"##
            .into(),
        )
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    fn on_form_submit(&mut self, _a: &str, ctx: &mut Context) {
        ctx.set("done", "yes");
    }
    fn on_form_validation_error(&mut self, _a: &str, errors_json: &str, ctx: &mut Context) {
        ctx.set("errs", errors_json);
    }
}

/// A mensagem que um clique no `<button type="submit">` produz de verdade.
///
/// O `scope` sai da **árvore avaliada**, não de um literal: o motor hidrata
/// `{dono}::{nome}` em cada controle, e o dono vem VAZIO num `<form>`
/// declarado na própria tela (o `dispatch` cobre isso caindo para a tela
/// atual). Um `"vform::cad"` escrito à mão aqui testava um scope que clique
/// nenhum manda — e, como scope que não casa não acha regra nenhuma, o teste
/// via o formulário inválido ser aceito e culpava o motor.
fn submit_vform(m: &mut GlacierUI) {
    let arvore = m.evaluated("vform").expect("avaliar vform").clone();
    let no = no_do_form(&arvore).expect("o <form> hidratado na árvore avaliada");
    let _ = m.dispatch(&EngineMessage::UiSubmit {
        action: no.form_submit_action().unwrap_or_default().to_string(),
        error_action: no.form_error_action().unwrap_or_default().to_string(),
        error_prefix: no.form_error_prefix().unwrap_or("erro_").to_string(),
        scope: no.form_scope().unwrap_or_default().to_string(),
        next_focus: None,
    });
}

/// O primeiro nó que carrega o contexto de formulário hidratado — é o que o
/// botão de submit lê para montar a mensagem.
fn no_do_form(node: &UiNode) -> Option<&UiNode> {
    if node.form_scope().is_some() && node.form_submit_action().is_some() {
        return Some(node);
    }
    for filho in &node.children {
        if let Some(achado) = no_do_form(filho) {
            return Some(achado);
        }
    }
    None
}

#[test]
fn validated_form_blocks_submit_and_publishes_per_field_errors() {
    let mut m = GlacierUI::new();
    m.register(Box::new(ValidatedFormComp)).unwrap();
    m.set_initial_screen("vform");
    submit_vform(&mut m);

    // Invalid: `on_form_submit` must NOT run; `on_form_validation_error` must.
    assert_eq!(m.get_data("done"), None);
    // `msg=""` override wins over the engine's default English text.
    assert_eq!(
        m.get_data("erro_nome").map(String::as_str),
        Some("nome curto")
    );
    // No `msg` on cpf -> engine default, but non-empty.
    assert!(
        m.get_data("erro_cpf")
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    );
    let errs = m.get_data("errs").cloned().unwrap_or_default();
    assert!(errs.contains("\"campo\":\"nome\""), "payload: {errs}");
}

#[test]
fn validated_form_submits_once_every_rule_passes() {
    let mut m = GlacierUI::new();
    m.register(Box::new(ValidatedFormComp)).unwrap();
    m.set_initial_screen("vform");
    m.define_data("nome", "Ana");
    m.define_data("cpf", "12345678901");
    submit_vform(&mut m);

    assert_eq!(m.get_data("done").map(String::as_str), Some("yes"));
    assert_eq!(m.get_data("erro_nome").map(String::as_str), Some(""));
    assert_eq!(m.get_data("erro_cpf").map(String::as_str), Some(""));
}

#[test]
fn editing_a_field_clears_its_standing_error_in_submit_mode() {
    let mut m = GlacierUI::new();
    m.register(Box::new(ValidatedFormComp)).unwrap();
    m.set_initial_screen("vform");
    submit_vform(&mut m);
    assert_eq!(
        m.get_data("erro_nome").map(String::as_str),
        Some("nome curto")
    );

    // Any edit to the field blanks its error key (default validate_on="submit").
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: "nome".into(),
        value: "Jo".into(),
    });
    assert_eq!(m.get_data("erro_nome").map(String::as_str), Some(""));
    // The other field's standing error is untouched.
    assert!(
        m.get_data("erro_cpf")
            .map(|s| !s.is_empty())
            .unwrap_or(false)
    );
}

#[test]
fn form_without_rules_keeps_the_always_submit_contract() {
    // FormTestComp has no `rules` — submit must reach `on_form_submit`
    // unconditionally, exactly as before this feature.
    let mut m = GlacierUI::new();
    m.register(Box::new(FormTestComp)).unwrap();
    m.set_initial_screen("formtest");
    let _ = m.dispatch(&EngineMessage::UiSubmit {
        action: "enviar".into(),
        error_action: String::new(),
        error_prefix: "erro_".into(),
        scope: "formtest::".into(),
        next_focus: None,
    });
    assert_eq!(m.get_data("enviado").map(String::as_str), Some("true"));
}

#[test]
fn form_parses_validation_attributes() {
    let xml = r#"
        <form name="c" on_submit="s" on_validation_error="e" validate_on="change" error_prefix="err_">
            <input form_control="nome" rules="required|minlen:3" msg="curto" pattern="\w+" />
        </form>
    "#;
    let ast = UiNode::parse_xml(xml).unwrap();
    match &ast.kind {
        NodeType::Form {
            on_submit,
            on_validation_error,
            validate_on,
            error_prefix,
            ..
        } => {
            assert_eq!(on_submit.as_deref(), Some("s"));
            assert_eq!(on_validation_error.as_deref(), Some("e"));
            assert_eq!(validate_on.as_deref(), Some("change"));
            assert_eq!(error_prefix.as_deref(), Some("err_"));
        }
        other => panic!("esperava Form, veio {other:?}"),
    }
    let input = &ast.children[0];
    assert_eq!(input.rules(), Some("required|minlen:3"));
    assert_eq!(input.form_msg(), Some("curto"));
    assert_eq!(input.form_pattern(), Some(r"\w+"));
}

struct SpinRulesComp;
impl Component for SpinRulesComp {
    fn name(&self) -> &str {
        "spinrules"
    }
    fn template(&self) -> Template {
        // `<spinbox>` forwards its props into the inner `<textinput rules="{rules|}">`;
        // that `{rules|}` must be interpolated at eval, not reach `parse_rules`
        // as a literal.
        Template::Inline(
            r##"
form(name = f, on_submit = s) {
  spinbox(:value = idade, form_control = idade, min = 14, max = 90, rules = "gte:18")
}
"##
            .into(),
        )
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
}

#[test]
fn spinbox_rules_prop_is_interpolated_not_literal() {
    let mut m = GlacierUI::new();
    m.register(Box::new(SpinRulesComp)).unwrap();
    m.set_initial_screen("spinrules");
    let evaluated = m.evaluated("spinrules").unwrap();

    let mut inputs = Vec::new();
    collect_form_inputs(evaluated, &mut inputs);
    let (_, idade) = inputs
        .iter()
        .find(|(n, _)| n == "idade")
        .expect("controle idade");
    assert_eq!(
        idade.rules(),
        Some("gte:18"),
        "o `{{rules|}}` do template do SpinBox tem de virar `gte:18`, veio {:?}",
        idade.rules()
    );
}

/// Sanity check on the actual shipped template (`examples/formulario_login.rs`
/// uses this same path): parses and evaluates end-to-end and has the two
/// expected `formControl`-bound inputs in order. Loading the real file keeps a
/// broken example template from slipping through `cargo test`.
#[test]
fn test_formulario_login_example_template_parses_and_evaluates() {
    let mut motor = GlacierUI::new();
    motor
        .register_component(
            "formulario_login_smoke",
            "examples/formulario_login/formulario_login.gv",
        )
        .expect("o template do exemplo formulario_login deve parsear e avaliar sem erro");

    let evaluated = motor.evaluated("formulario_login_smoke").unwrap();
    let mut inputs = Vec::new();
    collect_form_inputs(evaluated, &mut inputs);
    assert_eq!(
        inputs.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>(),
        vec!["username".to_string(), "password".to_string()],
    );
    assert_eq!(inputs[0].1.form_next_focus(), Some("password"));
    assert_eq!(inputs[1].1.form_next_focus(), None);
}

// ── Fragment (multi-root component templates) ───────────────────────────────

/// A component whose template is a fragment (an `if`/`else` pair) splices the
/// matching branch into the parent — no wrapper node, and the branch is chosen
/// per-instance from the passed prop.
#[test]
fn test_fragment_component_splices_if_else_branch() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let card = "templates/test_frag_card.xml";
    let main = "templates/test_frag_main.xml";
    std::fs::write(
        card,
        envolve(
            r#"
        <column if="{filler}" equals="1" class="filler" />
        <column else class="card">
          <text content="{name}" />
        </column>
        "#,
        ),
    )
    .unwrap();
    std::fs::write(
        main,
        envolve(
            r#"
        <import name="FragCard" from="templates/test_frag_card.xml" />
        <column class="grid">
          <FragCard filler="0" name="Alice" />
          <FragCard filler="1" name="Zzz" />
        </column>
        "#,
        ),
    )
    .unwrap();

    motor.register_component("test_frag_main", main).unwrap();
    let evaluated = motor.evaluated("test_frag_main").unwrap();

    assert_eq!(evaluated.kind, NodeType::Column);
    // Two spliced siblings — neither is a Fragment wrapper.
    assert_eq!(
        evaluated.children.len(),
        2,
        "fragment children should be spliced, not wrapped"
    );
    assert!(
        evaluated
            .children
            .iter()
            .all(|c| c.kind != NodeType::Fragment)
    );

    // `class` is resolved into style fields (and cleared) during evaluation,
    // so branches are identified by their structure instead: the `else` card
    // branch has the name `Text`; the `if` filler branch is empty.
    //
    // First instance (filler="0") → the `else` card branch, carrying the name.
    let first = &evaluated.children[0];
    assert_eq!(
        first.children.len(),
        1,
        "card branch has one child (the name Text)"
    );
    if let NodeType::Text { content, .. } = &first.children[0].kind {
        assert_eq!(content, "Alice");
    } else {
        panic!("card branch should contain the name Text");
    }
    // Second instance (filler="1") → the empty `if` filler branch.
    assert!(
        evaluated.children[1].children.is_empty(),
        "filler branch is empty"
    );

    std::fs::remove_file(card).ok();
    std::fs::remove_file(main).ok();
}

// ── Registro unificado: register_component liga Luau se houver <script> ──────

/// `register_component` presume que "sempre pode haver Luau": um template com um
/// bloco `<script>` tem seu comportamento Luau ligado automaticamente (sem um
/// `register_luau` à parte). O `init()` semeia o estado e a ação roteia para a
/// função Luau de mesmo nome.
#[test]
fn test_register_component_wires_luau_when_script_present() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_scripted_unified.xml";
    std::fs::write(
        path,
        envolve(
            r#"
<container>
  <text content="{n}" />
  <button text="+" on_click="inc" />
</container>
<script>
function init() ctx.n = ctx.n or 0 end
function inc() ctx.n = ctx.n + 1 end
</script>
"#,
        ),
    )
    .unwrap();

    motor.register_component("scripted", path).unwrap();
    motor.set_initial_screen("scripted");

    // init() do <script> semeou o estado.
    assert_eq!(motor.context().get("n").map(String::as_str), Some("0"));

    // A ação "inc" roteia para a função Luau homônima do componente scriptado.
    let _ = motor.dispatch(&glacier_ui::EngineMessage::UiClick("inc".into()));
    assert_eq!(motor.context().get("n").map(String::as_str), Some("1"));

    std::fs::remove_file(path).ok();
}

/// Sem `<script>`, `register_component` continua só-UI: nenhuma behavior é
/// registrada, então uma ação sem dono simplesmente não faz nada (não entra em
/// pânico) — o mesmo que antes da unificação.
#[test]
fn test_register_component_ui_only_when_no_script() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_uionly_unified.xml";
    std::fs::write(
        path,
        envolve(r#"<container><button text="x" on_click="nada" /></container>"#),
    )
    .unwrap();

    motor.register_component("uionly", path).unwrap();
    motor.set_initial_screen("uionly");
    // Ação sem behavior é no-op (não deve entrar em pânico).
    let _ = motor.dispatch(&glacier_ui::EngineMessage::UiClick("nada".into()));

    std::fs::remove_file(path).ok();
}

/// `GlacierUI::register` (o caminho `Box<dyn Component>`) também liga o
/// `<script>` do template, quando houver: por ação, a função Lua de mesmo
/// nome vence se existir; senão cai no hook Rust correspondente.
struct HybridComp;
impl Component for HybridComp {
    fn name(&self) -> &str {
        "hybrid"
    }
    fn template(&self) -> Template {
        Template::File("templates/test_hybrid_register.xml".into())
    }
    fn init(&mut self, ctx: &mut Context) {
        // O <script> não define init(): este init() Rust deve rodar no lugar.
        ctx.set("seeded", "rust-init");
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        // O <script> não define "rust_only": esta ação deve cair aqui.
        if action == "rust_only" {
            ctx.set("from", "rust");
        }
    }
}

#[test]
fn test_register_wires_luau_as_layer_over_rust_component() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_hybrid_register.xml";
    std::fs::write(
        path,
        envolve(
            r#"
<container>
  <button text="lua" on_click="lua_only" />
  <button text="rust" on_click="rust_only" />
</container>
<script>
function lua_only() ctx.from = "lua" end
</script>
"#,
        ),
    )
    .unwrap();

    motor.register(Box::new(HybridComp)).unwrap();
    motor.set_initial_screen("hybrid");

    // init() Rust rodou (o <script> não define init()).
    assert_eq!(
        motor.get_data("seeded").map(String::as_str),
        Some("rust-init")
    );

    // Ação com função Lua correspondente: o Lua vence.
    let _ = motor.dispatch(&EngineMessage::UiClick("lua_only".into()));
    assert_eq!(motor.get_data("from").map(String::as_str), Some("lua"));

    // Ação que o <script> não trata: cai no update() Rust.
    let _ = motor.dispatch(&EngineMessage::UiClick("rust_only".into()));
    assert_eq!(motor.get_data("from").map(String::as_str), Some("rust"));

    std::fs::remove_file(path).ok();
}

#[test]
fn test_text_child_content() {
    // Child text is accepted and normalized (trim + collapse whitespace).
    let xml = "<text>  lorem   ipsum \n  dolor  </text>";
    let ast = UiNode::parse_xml(xml).unwrap();
    if let NodeType::Text { content, .. } = &ast.kind {
        assert_eq!(content, "lorem ipsum dolor");
    } else {
        panic!("Root should be Text");
    }
}

#[test]
fn test_text_child_wins_over_attribute() {
    // When both are given, the child takes precedence.
    let xml = r#"<text content="from attr">from child</text>"#;
    let ast = UiNode::parse_xml(xml).unwrap();
    if let NodeType::Text { content, .. } = &ast.kind {
        assert_eq!(content, "from child");
    } else {
        panic!("Root should be Text");
    }
}

#[test]
fn test_text_attribute_fallback_when_no_child() {
    let xml = r#"<text content="only attr" />"#;
    let ast = UiNode::parse_xml(xml).unwrap();
    if let NodeType::Text { content, .. } = &ast.kind {
        assert_eq!(content, "only attr");
    } else {
        panic!("Root should be Text");
    }
}

#[test]
fn tooltip_parses_interpolates_and_renders() {
    // Atributo cru: `tooltip` e o alias `title` (HTML-like) parseiam pro mesmo
    // campo; `tooltipPosition` é opcional (default resolvido em widget.rs, não
    // no parser — aqui só confere que o valor cru sobrevive).
    let ast = UiNode::parse_xml(r#"<button text="x" tooltip="Ajuda" />"#).unwrap();
    assert_eq!(ast.tooltip(), Some("Ajuda"));

    let ast_alias = UiNode::parse_xml(r#"<button text="x" title="Ajuda 2" />"#).unwrap();
    assert_eq!(ast_alias.tooltip(), Some("Ajuda 2"));

    let ast_pos =
        UiNode::parse_xml(r#"<button text="x" tooltip="Ajuda" tooltip_position="left" />"#)
            .unwrap();
    assert_eq!(ast_pos.tooltip_position(), Some("left"));

    // Sem tooltip, o campo fica None (não vira string vazia nem afeta o render).
    let ast_none = UiNode::parse_xml(r#"<button text="x" />"#).unwrap();
    assert_eq!(ast_none.tooltip(), None);

    // Interpolação (`tooltip="{var}"`) + render de ponta a ponta, com um botão
    // (mouse_area) E um nó puro (row, sem on_press) — o wrap de tooltip fica
    // depois do mouse_area em widget.rs; isso confere que ambos os caminhos
    // (com e sem mouse_area) compilam/renderizam sem panicar.
    let xml = r#"
        <column>
            <button text="Doc" tooltip="{help_text}" on_click="noop" />
            <row tooltip="linha sem clique" tooltip_position="bottom">
                <text content="ícone" />
            </row>
        </column>
    "#;
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_tooltip.xml";
    std::fs::write(tpl, envolve(xml)).unwrap();
    motor.register_component("tipcomp", tpl).unwrap();
    motor.define_data("help_text", "Ajuda interpolada");
    motor.reevaluate_all().unwrap();

    let evaluated = motor.evaluated("tipcomp").unwrap();
    let button_node = &evaluated.children[0];
    assert_eq!(button_node.tooltip(), Some("Ajuda interpolada"));
    let row_node = &evaluated.children[1];
    assert_eq!(row_node.tooltip(), Some("linha sem clique"));
    assert_eq!(row_node.tooltip_position(), Some("bottom"));

    assert!(
        motor.render("tipcomp").is_ok(),
        "render com tooltip não deve panicar"
    );

    std::fs::remove_file(tpl).ok();
}

// --- Estilos builtin (glacier_ui::style) ------------------------------------

/// Componente mínimo com um Button "pelado" (sem class/color inline) — o alvo
/// típico de uma regra de tag `Button { }` de um estilo builtin.
struct GaleriaMinima;
impl Component for GaleriaMinima {
    fn name(&self) -> &str {
        "galeria_minima"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
container {
  button(text = Ok, on_click = ok)
}
"##
            .into(),
        )
    }
    fn update(&mut self, _action: &str, _v: Option<&str>, _ctx: &mut Context) {}
}

/// Cor de fundo do primeiro Button da tela avaliada (o `color` do nó).
fn cor_do_botao(motor: &mut GlacierUI, tela: &str) -> Option<String> {
    fn acha(node: &UiNode) -> Option<String> {
        if let NodeType::Button { color, .. } = &node.kind {
            return color.clone();
        }
        node.children.iter().find_map(acha)
    }
    acha(motor.evaluated(tela).unwrap())
}

#[test]
fn set_style_aplica_tag_rule_tema_e_contexto() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(GaleriaMinima)).unwrap();
    motor.set_initial_screen("galeria_minima");

    // Sem estilo: botão pelado não tem cor (fica no default do iced).
    assert_eq!(cor_do_botao(&mut motor, "galeria_minima"), None);

    motor.set_style(&glacier_ui::style::FUSION_DARK).unwrap();

    // A regra de tag `Button { color }` do estilo pintou o botão…
    assert_eq!(
        cor_do_botao(&mut motor, "galeria_minima").as_deref(),
        Some("#3c3f41")
    );
    // …o tema custom foi instalado com a paleta do estilo…
    assert!(motor.custom_theme().is_some());
    // …e o nome do ativo foi publicado no contexto.
    assert_eq!(
        motor
            .get_data(glacier_ui::style::CONTEXT_KEY)
            .map(String::as_str),
        Some("fusion-dark")
    );
}

#[test]
fn estilo_e_underlay_gss_do_app_vence() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(GaleriaMinima)).unwrap();
    motor.set_initial_screen("galeria_minima");

    // App carrega seu próprio `.gss` com uma regra de tag para Button…
    let gss = "templates/test_estilo_app.gss";
    std::fs::create_dir_all("templates").ok();
    // Cor do CSS (o padrão desde a 0.171): o fundo de um botão é `background`.
    std::fs::write(gss, "Button { background: #ff0000; }").unwrap();
    motor.load_stylesheet(gss).unwrap();

    // …e só então o estilo builtin entra (a ordem não importa: underlay fica
    // sempre abaixo). A regra do app vence.
    motor.set_style(&glacier_ui::style::FUSION).unwrap();
    assert_eq!(
        cor_do_botao(&mut motor, "galeria_minima").as_deref(),
        Some("#ff0000")
    );

    std::fs::remove_file(gss).ok();
}

#[test]
fn trocar_estilo_substitui_a_folha_em_vez_de_empilhar() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(GaleriaMinima)).unwrap();
    motor.set_initial_screen("galeria_minima");

    motor.set_style(&glacier_ui::style::FROST).unwrap();
    let quantas = motor.stylesheets().len();
    motor.set_style(&glacier_ui::style::PHANTOM).unwrap();
    assert_eq!(motor.stylesheets().len(), quantas);
    assert_eq!(
        cor_do_botao(&mut motor, "galeria_minima").as_deref(),
        Some("#46494c")
    );
}

#[test]
fn acoes_builtin_style_trocam_o_estilo() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(GaleriaMinima)).unwrap();
    motor.set_initial_screen("galeria_minima");

    // Botão: `on_click="style:<nome>"`.
    let _ = motor.dispatch(&EngineMessage::UiClick("style:fusion".into()));
    assert_eq!(
        motor
            .get_data(glacier_ui::style::CONTEXT_KEY)
            .map(String::as_str),
        Some("fusion")
    );

    // Select: `onChange="style:set"` com o valor escolhido.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "style:set".into(),
        value: "phantom".into(),
    });
    assert_eq!(
        motor
            .get_data(glacier_ui::style::CONTEXT_KEY)
            .map(String::as_str),
        Some("phantom")
    );

    // Nome desconhecido: ignorado (loga e mantém o estilo atual).
    let _ = motor.dispatch(&EngineMessage::UiClick("style:nao_existe".into()));
    assert_eq!(
        motor
            .get_data(glacier_ui::style::CONTEXT_KEY)
            .map(String::as_str),
        Some("phantom")
    );
}

#[test]
fn checkbox_tristate_parseia() {
    let ast = UiNode::parse_xml(
        r#"<checkbox label="Tri" checked="estado" on_toggle="estado" tri_state="true" />"#,
    )
    .unwrap();
    assert!(matches!(
        ast.kind,
        NodeType::Checkbox { tristate: true, .. }
    ));
}

// --- `<button>` com filhos (Fase 1, item 1 do plano de convergência de
// templates GUI↔webui: elimina o hack de `<row on_click>` no lugar de um
// `<button>` de verdade — ver `docs/plano-convergencia-templates-gui-webui.md`
// no rustploy) --------------------------------------------------------------

/// `text="…"` continua funcionando (nenhum filho) — o atalho não quebrou.
#[test]
fn button_sem_filhos_usa_o_atalho_text() {
    let ast = UiNode::parse_xml(r#"<button text="Salvar" on_click="save" />"#).unwrap();
    assert_eq!(ast.children.len(), 0);
    match &ast.kind {
        NodeType::Button { text, .. } => assert_eq!(text, "Salvar"),
        other => panic!("esperava Button, veio {other:?}"),
    }
}

/// Um filho único (ex.: só um ícone) é capturado como filho do Button, não
/// jogado fora — antes deste item o parser já guardava `children` (o campo é
/// genérico pra todo `NodeType`), só o renderer ignorava.
#[test]
fn button_com_um_filho_captura_o_filho() {
    let ast =
        UiNode::parse_xml(r#"<button on_click="menu"><text content="☰" /></button>"#).unwrap();
    assert_eq!(ast.children.len(), 1);
    match &ast.children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "☰"),
        other => panic!("esperava Text, veio {other:?}"),
    }
}

/// Vários filhos (o caso que `nav_item.xml` cobria com `<row on_press>` em vez
/// de `<button>`: ícone + rótulo lado a lado) — todos capturados, na ordem.
#[test]
fn button_com_varios_filhos_captura_todos_em_ordem() {
    let ast = UiNode::parse_xml(
        r#"<button on_click="nav_projects"><text content="▤" /><text content="Projects" /></button>"#,
    )
    .unwrap();
    assert_eq!(ast.children.len(), 2);
    let contents: Vec<&str> = ast
        .children
        .iter()
        .map(|c| match &c.kind {
            NodeType::Text { content, .. } => content.as_str(),
            other => panic!("esperava Text, veio {other:?}"),
        })
        .collect();
    assert_eq!(contents, ["▤", "Projects"]);
}

/// Ponta a ponta: um `<button>` com filhos (ícone+rótulo, o caso que
/// `nav_item.xml` cobria com `<row on_press>`) renderiza sem panicar — a
/// mudança em `widget.rs` (conteúdo do botão vira `children` quando há
/// algum, em vez de só `text=`) constrói o `Row` implícito sem quebrar.
#[test]
fn button_com_filhos_renderiza() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_button_children.xml";
    std::fs::write(
        tpl,
        envolve(r#"<button on_click="nav_projects"><text content="▤" /><text content="Projects" /></button>"#),
    )
    .unwrap();
    motor.register_component("btncomp", tpl).unwrap();
    motor.set_initial_screen("btncomp");
    motor.reevaluate_all().unwrap();
    assert!(motor.render("btncomp").is_ok());

    std::fs::remove_file(tpl).ok();
}

// --- `else-if` (Fase 1, item 2 do plano de convergência de templates:
// aplaina cadeias de tela que hoje precisam de um `<if>` aninhado dentro de
// cada `<template else>` — ver `docs/plano-convergencia-templates-gui-webui.md` no
// rustploy) -----------------------------------------------------------------

/// Todo `Text` avaliado, em ordem de documento — o jeito mais simples de
/// checar "exatamente esse branch renderizou, e mais nenhum" sem depender de
/// como o widget final é montado.
fn all_texts(node: &UiNode) -> Vec<String> {
    let mut out = Vec::new();
    fn walk(node: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &node.kind {
            out.push(content.clone());
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    walk(node, &mut out);
    out
}

/// Cada `<reveal>` da árvore como `(open, textos que ele embrulha)` — é assim
/// que se pergunta "esta seção do accordion/toolbox está aberta?" desde a 0.90,
/// quando o corpo passou a existir aberto OU fechado (ver `src/reveal.rs`).
fn todos_os_reveals(node: &UiNode) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    fn walk(node: &UiNode, out: &mut Vec<(String, Vec<String>)>) {
        if let NodeType::Reveal { open, .. } = &node.kind {
            out.push((open.clone(), all_texts(node)));
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    walk(node, &mut out);
    out
}

// --- `<reveal>`: a primitiva que abre e fecha animado (0.90) ---------------

/// `open` e `duration` são **valores**, não nomes de chave — os dois passam
/// pelo interpolador na avaliação, que é o que permite ao `<accordionitem>`
/// escrever `duration="{duration|180}"` e deixar o app trocar o tempo.
#[test]
fn reveal_interpola_open_e_duration() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_reveal.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <reveal open="{mostrar}" duration="{ms}">
                <text>corpo</text>
            </reveal>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("rev", tpl).unwrap();
    motor.set_initial_screen("rev");

    for (mostrar, ms) in [("true", "300"), ("false", "0")] {
        motor.define_value("mostrar", mostrar == "true");
        motor.define_data("ms", ms);
        motor.reevaluate_all().unwrap();
        let tela = motor.evaluated("rev").unwrap();
        let mut achou = false;
        fn walk(n: &UiNode, achou: &mut bool, mostrar: &str, ms: &str) {
            if let NodeType::Reveal { open, duration, .. } = &n.kind {
                assert_eq!(open, mostrar, "o `open` do reveal precisa vir interpolado");
                assert_eq!(
                    duration.as_deref(),
                    Some(ms),
                    "a `duration` do reveal precisa vir interpolada"
                );
                *achou = true;
            }
            for f in &n.children {
                walk(f, achou, mostrar, ms);
            }
        }
        walk(tela, &mut achou, mostrar, ms);
        assert!(achou, "cadê o <reveal> na árvore?");
        // Aberto ou fechado, o corpo está SEMPRE na árvore: é de onde a altura
        // encolhe ao fechar (um nó que não existe não tem de onde animar).
        assert!(
            all_texts(tela).iter().any(|t| t == "corpo"),
            "o corpo do reveal tem que existir nos dois estados"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// O invariante de que a animação depende: os dois braços do `<accordionitem>`
/// (aberto e fechado) precisam produzir a MESMA forma de árvore —
/// cabeçalho + `<reveal>` —, porque o `iced` casa o estado do widget por
/// posição na árvore. Um braço com um filho a mais que o outro e a transição
/// some: o `<reveal>` do braço novo nasceria zerado em vez de continuar de onde
/// o antigo parou.
#[test]
fn accordion_tem_a_mesma_forma_aberto_e_fechado() {
    /// As tags dos filhos diretos da coluna do item, em ordem.
    fn forma(n: &UiNode) -> Vec<&'static str> {
        fn acha(n: &UiNode, out: &mut Vec<&'static str>) {
            if n.children
                .iter()
                .any(|f| matches!(f.kind, NodeType::Reveal { .. }))
            {
                *out = n
                    .children
                    .iter()
                    .filter_map(|f| f.kind.tag_name())
                    .collect();
                return;
            }
            for f in &n.children {
                acha(f, out);
            }
        }
        let mut out = Vec::new();
        acha(n, &mut out);
        out
    }

    // Um motor por estado (e o dado posto antes da primeira avaliação): o que
    // se compara aqui é a FORMA que cada braço produz, não a transição entre
    // eles — essa é a `test_exemplo_onda4_ponta_a_ponta`, no clique de verdade.
    let avalia = |abertas: &str, nome: &str| {
        let mut motor = GlacierUI::new();
        std::fs::create_dir_all("templates").ok();
        let tpl = format!("templates/test_{nome}.xml");
        std::fs::write(
            &tpl,
            envolve(
                r#"<accordion>
                <accordionitem title="Rede" value="abertas" open="{abertas}" id="rede">
                    <text>corpo</text>
                </accordionitem>
            </accordion>"#,
            ),
        )
        .unwrap();
        motor.define_data("abertas", abertas);
        motor.register_component(nome, &tpl).unwrap();
        motor.set_initial_screen(nome);
        let tela = motor.evaluated(nome).unwrap();
        let saida = (forma(tela), todos_os_reveals(tela));
        std::fs::remove_file(&tpl).ok();
        saida
    };

    let (forma_aberta, reveals_abertos) = avalia("rede", "accforma_on");
    let (forma_fechada, reveals_fechados) = avalia("", "accforma_off");

    assert_eq!(
        forma_aberta, forma_fechada,
        "os dois braços do accordionitem têm que ter a mesma forma, senão o \
         <reveal> perde o estado da animação ao trocar de branch"
    );
    assert_eq!(
        forma_aberta,
        vec!["button", "reveal"],
        "o item é cabeçalho + reveal, nessa ordem"
    );

    // O que muda entre os dois é só o `open` do reveal — o corpo está na árvore
    // nos dois casos, que é de onde a altura encolhe ao fechar.
    assert_eq!(
        reveals_abertos,
        vec![("true".to_string(), vec!["corpo".to_string()])]
    );
    assert_eq!(
        reveals_fechados,
        vec![("false".to_string(), vec!["corpo".to_string()])]
    );
}

/// Forma **atributo** (`else-if="{x}" equals="…"`, em qualquer elemento) —
/// varre os 4 estados (cada branch + nenhum) e confere que só o certo
/// renderiza, nunca dois ao mesmo tempo.
#[test]
fn else_if_atributo_encadeia_com_if_anterior() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_else_if_attr.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <text if="{x}" equals="a">A</text>
            <text else_if="{x}" equals="b">B</text>
            <text else_if="{x}" equals="c">C</text>
            <text else>D</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("eiattr", tpl).unwrap();
    motor.set_initial_screen("eiattr");

    for (x, expected) in [("a", "A"), ("b", "B"), ("c", "C"), ("z", "D")] {
        motor.define_data("x", x);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("eiattr").unwrap()),
            vec![expected.to_string()],
            "x={x} deveria renderizar só {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// Forma **tag** (`<template else_if="…" equals="…">`, a mesma sintaxe de
/// `<template if="…">`/`<template else>` já usadas em `shell.xml`/`home.xml`) — mesma
/// varredura da versão em atributo.
#[test]
fn else_if_tag_encadeia_com_if_anterior() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_else_if_tag.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template if="{x}" equals="a"><text>A</text></template>
            <template else_if="{x}" equals="b"><text>B</text></template>
            <template else_if="{x}" equals="c"><text>C</text></template>
            <template else><text>D</text></template>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("eitag", tpl).unwrap();
    motor.set_initial_screen("eitag");

    for (x, expected) in [("a", "A"), ("b", "B"), ("c", "C"), ("z", "D")] {
        motor.define_data("x", x);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("eitag").unwrap()),
            vec![expected.to_string()],
            "x={x} deveria renderizar só {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// Short-circuit: uma vez que um branch já casou, os `else-if` seguintes nem
/// avaliam a própria condição — mesmo que ela também desse `true` de forma
/// isolada. Aqui os dois `else-if` têm a MESMA condição (`equals="b"`); se o
/// short-circuit não existisse os dois renderizariam.
#[test]
fn else_if_nao_avalia_apos_um_branch_anterior_ja_ter_casado() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_else_if_short_circuit.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <text if="{x}" equals="a">A</text>
            <text else_if="{x}" equals="b">B1</text>
            <text else_if="{x}" equals="b">B2</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("eishort", tpl).unwrap();
    motor.set_initial_screen("eishort");
    motor.define_data("x", "b");
    motor.reevaluate_all().unwrap();
    assert_eq!(
        all_texts(motor.evaluated("eishort").unwrap()),
        vec!["B1".to_string()],
        "só o primeiro else-if que casar deve renderizar, nunca os dois"
    );

    std::fs::remove_file(tpl).ok();
}

// --- `one_of`/`equals_any` (Fase 1, item 3 do plano de convergência de
// templates: mantém um item de nav "aceso" em várias sub-telas sem inventar
// gramática de expressão — ver `docs/plano-convergencia-templates-gui-
// webui.md` no rustploy) -----------------------------------------------------

/// Forma **atributo** — `one_of="a b c"` casa qualquer token da lista;
/// qualquer outro valor não casa. Mesmo cenário do plano: manter "Projects"
/// aceso em `projects`/`project`/`new_service`/`service`.
#[test]
fn one_of_atributo_casa_qualquer_token_da_lista() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_one_of_attr.xml";
    std::fs::write(
        tpl,
        // O nó com `if=`/`one_of=` precisa ser FILHO de algo — a filtragem
        // roda em `expand_children` (quando um pai avalia seus filhos), não
        // na raiz avaliada diretamente, então a raiz sozinha ignoraria a
        // condição.
        envolve(
            r#"<column><text if="{view}" one_of="projects project new_service service">aceso</text></column>"#,
        ),
    )
    .unwrap();
    motor.register_component("oneofattr", tpl).unwrap();
    motor.set_initial_screen("oneofattr");

    for view in ["projects", "project", "new_service", "service"] {
        motor.define_data("view", view);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("oneofattr").unwrap()),
            vec!["aceso".to_string()],
            "view={view} deveria casar one_of"
        );
    }

    for view in ["deployments", "settings", ""] {
        motor.define_data("view", view);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("oneofattr").unwrap()),
            Vec::<String>::new(),
            "view={view:?} não deveria casar one_of"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// Forma **tag** — `<template if="…" one_of="a b c">`/`<elseif … one_of="…">` —
/// mesma varredura, e confirma que `one_of` funciona encadeado num
/// `else-if` também (não só no `if` inicial da cadeia).
#[test]
fn one_of_tag_funciona_em_if_e_em_else_if() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_one_of_tag.xml";
    std::fs::write(
        tpl,
        envolve(r#"<column>
            <template if="{view}" one_of="deployments deploy_engine"><text>ops</text></template>
            <template else_if="{view}" one_of="projects project new_service service"><text>projects</text></template>
            <template else><text>outro</text></template>
        </column>"#),
    )
    .unwrap();
    motor.register_component("oneoftag", tpl).unwrap();
    motor.set_initial_screen("oneoftag");

    for (view, expected) in [
        ("deployments", "ops"),
        ("deploy_engine", "ops"),
        ("project", "projects"),
        ("service", "projects"),
        ("settings", "outro"),
    ] {
        motor.define_data("view", view);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("oneoftag").unwrap()),
            vec![expected.to_string()],
            "view={view} deveria renderizar {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

// --- `contains` — o simétrico do `one_of`, e o conjunto nomeado (Onda 4 do
// PLANO_WIDGETS.md: o habilitador do Accordion e da seleção múltipla) --------

/// `contains="rede"` casa quando o **valor da chave** é uma lista que tem
/// `rede` — o inverso do `one_of`, onde a lista está no markup. Os três
/// separadores (vírgula, ponto-e-vírgula, espaço) valem ao mesmo tempo, e um
/// prefixo não conta como pertencimento (`redex` não abre a seção `rede`).
#[test]
fn contains_atributo_le_a_lista_da_chave() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_contains_attr.xml";
    std::fs::write(
        tpl,
        envolve(r#"<column><text if="{abertas}" contains="rede">aberta</text></column>"#),
    )
    .unwrap();
    motor.register_component("containsattr", tpl).unwrap();
    motor.set_initial_screen("containsattr");

    for abertas in [
        "rede",
        "geral,rede",
        "geral, rede ,disco",
        "geral rede",
        "geral;rede",
    ] {
        motor.define_data("abertas", abertas);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("containsattr").unwrap()),
            vec!["aberta".to_string()],
            "abertas={abertas:?} deveria conter rede"
        );
    }

    for abertas in ["", "geral", "redex", "prede", "geral,disco"] {
        motor.define_data("abertas", abertas);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("containsattr").unwrap()),
            Vec::<String>::new(),
            "abertas={abertas:?} não deveria conter rede"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// Forma **tag**, e encadeada: `<template if=… contains=…>` /
/// `<template else-if=… contains=…>`. O item comparado também interpola, que é
/// o que permite `contains="{item.id}"` dentro de um `for-each` — a forma que
/// o `Accordion` e o `ListView` de seleção múltipla usam.
#[test]
fn contains_tag_encadeia_e_interpola_o_item() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_contains_tag.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template if="{sel}" contains="{alvo}"><text>tem</text></template>
            <template else_if="{sel}" contains="outro"><text>outro</text></template>
            <template else><text>nada</text></template>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("containstag", tpl).unwrap();
    motor.set_initial_screen("containstag");

    for (sel, alvo, esperado) in [
        ("a,b,c", "b", "tem"),
        ("a,b,c", "z", "nada"),
        ("a,outro", "z", "outro"),
        ("", "b", "nada"),
    ] {
        motor.define_data("sel", sel);
        motor.define_data("alvo", alvo);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("containstag").unwrap()),
            vec![esperado.to_string()],
            "sel={sel:?} alvo={alvo:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

// --- `empty`/`not_empty` (Fase 1, item 4 do plano de convergência de
// templates: aposenta os `*_count` que só existiam pra comparar com
// `equals="0"` — `cond` já é o JSON cru de uma lista no contexto — ver
// `docs/plano-convergencia-templates-gui-webui.md` no rustploy) ------------

/// Forma **atributo** — `empty`/`not_empty` (bare, como `else`) direto
/// sobre uma chave de lista, sem precisar de um `*_count` companheiro.
/// Cobre lista vazia, lista com item, chave ausente e JSON malformado (os
/// dois últimos contam como vazio — "sem lista ainda").
#[test]
fn empty_e_not_empty_atributo_leem_a_lista_direto() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_empty_attr.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <text if="{items}" empty>nada</text>
            <text if="{items}" not_empty>tem coisa</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("emptyattr", tpl).unwrap();
    motor.set_initial_screen("emptyattr");

    for (items, expected) in [
        ("[]", "nada"),
        (r#"[{"name":"x"}]"#, "tem coisa"),
        ("", "nada"),         // chave ausente
        ("not json", "nada"), // JSON malformado
    ] {
        motor.define_data("items", items);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("emptyattr").unwrap()),
            vec![expected.to_string()],
            "items={items:?} deveria renderizar {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// Forma **tag** — `<template if="…" empty>`/`<elseif … not_empty>` — mesma
/// varredura, e confirma que `not_empty` funciona encadeado num `else-if`.
#[test]
fn empty_e_not_empty_tag_funcionam_em_if_e_else_if() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_empty_tag.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template if="{items}" empty><text>nada</text></template>
            <template else_if="{items}" not_empty><text>tem coisa</text></template>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("emptytag", tpl).unwrap();
    motor.set_initial_screen("emptytag");

    for (items, expected) in [("[]", "nada"), (r#"[1,2]"#, "tem coisa")] {
        motor.define_data("items", items);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("emptytag").unwrap()),
            vec![expected.to_string()],
            "items={items:?} deveria renderizar {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

// --- `<hr>` como alias de `<rule>` (Fase 1, item 5 do plano de convergência
// de templates: aliases de tag, o mecanismo já existe (if/se, on_change/
// on-change…) — só faltava esse — ver docs/plano-convergencia-templates-
// gui-webui.md no rustploy) --------------------------------------------------

#[test]
fn hr_e_alias_de_rule() {
    for tag in ["<hr />", "<hr />", "<hr />", "<rule />", "<rule />"] {
        let ast = UiNode::parse_xml(tag).unwrap_or_else(|e| panic!("{tag}: {e}"));
        assert!(
            matches!(ast.kind, NodeType::Rule { horizontal: true }),
            "{tag} deveria parsear como NodeType::Rule"
        );
    }
}

// --- `href` de `<link rel="import">` relativo ao arquivo importador (Fase
// 1, item 6 do plano de convergência de templates: mesma resolução que o
// `require` do Luau já tem desde a 0.22 — ver docs/plano-convergencia-
// templates-gui-webui.md no rustploy) ----------------------------------------

/// `href="child.xml"` (nome nu, sem `./` nem caminho completo) resolve
/// relativo ao DIRETÓRIO do `.xml` que declara o `<link>` — não ao CWD do
/// processo — mesmo quando o CWD (raiz do workspace, no teste real) é outro
/// diretório qualquer. Reproduz exatamente o caso que motivou o item: dois
/// `.xml` vizinhos numa subpasta (`components/`), um importando o outro.
#[test]
fn import_href_relativo_ao_arquivo_importador() {
    let mut motor = GlacierUI::new();
    let dir = "templates/import_rel_sub";
    std::fs::create_dir_all(dir).ok();
    let parent_path = format!("{dir}/parent.xml");
    let child_path = format!("{dir}/child.xml");

    std::fs::write(&child_path, envolve(r#"<text content="do filho" />"#)).unwrap();
    std::fs::write(
        &parent_path,
        envolve(r#"<link rel="import" href="child.xml" as="Child" /><column><Child /></column>"#),
    )
    .unwrap();

    motor
        .register_component("import_rel_parent", &parent_path)
        .unwrap();
    let evaluated = motor.evaluated("import_rel_parent").unwrap();
    assert_eq!(
        evaluated.children.len(),
        1,
        "esperava o <Child/> ter resolvido e renderizado"
    );
    match &evaluated.children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "do filho"),
        other => panic!("esperava Text, veio {other:?}"),
    }

    std::fs::remove_file(&parent_path).ok();
    std::fs::remove_file(&child_path).ok();
}

/// Retrocompatibilidade: um `href` no estilo antigo (caminho completo a
/// partir da raiz do workspace, como todo `.xml` real do rustploy escreve
/// hoje) continua funcionando quando o candidato relativo ao importador não
/// existe — a resolução cai pro `href` literal, igual ao comportamento de
/// antes deste item.
#[test]
fn import_href_absoluto_continua_funcionando_como_fallback() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates/import_abs_sub").ok();
    // O filho mora numa pasta que NÃO é a do pai — só alcançável pelo
    // caminho "absoluto" (relativo ao CWD do processo), nunca por um
    // candidato relativo ao diretório do pai.
    let child_path = "templates/import_abs_child_only_here.xml";
    let parent_path = "templates/import_abs_sub/parent.xml";

    std::fs::write(child_path, envolve(r#"<text content="raiz" />"#)).unwrap();
    std::fs::write(
        parent_path,
        envolve(format!(
            r#"<link rel="import" href="{child_path}" as="Child" /><column><Child /></column>"#
        )),
    )
    .unwrap();

    motor
        .register_component("import_abs_parent", parent_path)
        .unwrap();
    let evaluated = motor.evaluated("import_abs_parent").unwrap();
    assert_eq!(
        evaluated.children.len(),
        1,
        "esperava o <Child/> ter resolvido pelo caminho absoluto"
    );
    match &evaluated.children[0].kind {
        NodeType::Text { content, .. } => assert_eq!(content, "raiz"),
        other => panic!("esperava Text, veio {other:?}"),
    }

    std::fs::remove_file(child_path).ok();
    std::fs::remove_file(parent_path).ok();
}

// --- `platform="desktop"`/`"web"` (Fase 1, item 7 — opcional — do plano de
// convergência de templates: deixa cromo só-desktop e só-web no MESMO
// arquivo em vez de forçar dois — ver docs/plano-convergencia-templates-
// gui-webui.md no rustploy) --------------------------------------------------

/// Nenhum alvo hoje compila a wasm32, então `current_platform()` é
/// `"desktop"` sempre, em qualquer suíte de teste — trava esse fato (se
/// algum dia isso rodar num alvo wasm32, o teste avisa em vez de mentir).
#[test]
fn current_platform_e_desktop_neste_alvo() {
    assert_eq!(glacier_ui::eval::current_platform(), "desktop");
}

/// `platform=` funciona em QUALQUER elemento, sozinho — não precisa de
/// `cond`/`if=` nenhum pra existir (é um filtro independente da cadeia
/// if/else-if/else). `web` nunca casa neste alvo; `desktop` sempre casa.
#[test]
fn platform_filtra_sozinho_sem_precisar_de_cond() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_platform_bare.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <text platform="desktop">só desktop</text>
            <text platform="web">só web</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("platformbare", tpl).unwrap();
    motor.set_initial_screen("platformbare");
    motor.reevaluate_all().unwrap();
    assert_eq!(
        all_texts(motor.evaluated("platformbare").unwrap()),
        vec!["só desktop".to_string()],
        "só o nó platform=\"desktop\" deveria sobreviver neste alvo"
    );

    std::fs::remove_file(tpl).ok();
}

/// Combinado com `if`/`else-if` no MESMO nó (`platform` filtra primeiro,
/// sem participar da cadeia — não mexe em `last_if`): um `<else-if
/// platform="web">` nunca casando não atrapalha o branch seguinte.
#[test]
fn platform_combinado_com_if_nao_atrapalha_a_cadeia() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_platform_chain.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <text if="{x}" equals="a">A</text>
            <text else_if="{x}" equals="b" platform="web">B (só web, nunca aqui)</text>
            <text else_if="{x}" equals="b">B</text>
            <text else>C</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("platformchain", tpl).unwrap();
    motor.set_initial_screen("platformchain");

    for (x, expected) in [("a", "A"), ("b", "B"), ("z", "C")] {
        motor.define_data("x", x);
        motor.reevaluate_all().unwrap();
        assert_eq!(
            all_texts(motor.evaluated("platformchain").unwrap()),
            vec![expected.to_string()],
            "x={x} deveria renderizar só {expected:?}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

// --- `<template>` (estudo pós-Fase-1: unifica `<foreach>`/`<if>`/
// `<elseif>`/`<template else>` numa tag só, mapeando para os mesmos NodeType — ver
// docs/plano-convergencia-templates-gui-webui.md no rustploy e o nome
// `<template x-if>`/`<template x-for>` que a Fase 4 (transpilação p/ Alpine)
// já teria como alvo) --------------------------------------------------

/// `parse_xml` isolado: cada flavor de `<template>` resolve pro `NodeType`
/// certo, sem precisar montar um `GlacierUI` inteiro — mesmo estilo de
/// `hr_e_alias_de_rule`.
#[test]
fn template_resolve_para_o_nodetype_certo_conforme_o_atributo_presente() {
    let for_each = UiNode::parse_xml(r#"<template for_each="items" var="i"><text/></template>"#)
        .expect("for-each");
    assert!(
        matches!(for_each.kind, NodeType::ForEach { .. }),
        "template com for-each deveria virar NodeType::ForEach, foi {:?}",
        for_each.kind
    );

    // `else` bare (sem valor) só vira `else=""` via `normalize_bare_directives`,
    // que roda no carregamento de arquivo — não em `parse_xml` isolado (ver
    // `normalize_bare_directives_nao_mexe_em_else_com_valor_ja_presente`).
    let else_node = UiNode::parse_xml(r#"<template else=""><text/></template>"#).expect("else");
    assert!(
        matches!(else_node.kind, NodeType::Else),
        "template com else bare deveria virar NodeType::Else, foi {:?}",
        else_node.kind
    );

    let else_if = UiNode::parse_xml(r#"<template else_if="{x}" equals="a"><text/></template>"#)
        .expect("else-if");
    assert!(
        matches!(else_if.kind, NodeType::ElseIf { .. }),
        "template com else-if deveria virar NodeType::ElseIf, foi {:?}",
        else_if.kind
    );

    let if_node =
        UiNode::parse_xml(r#"<template if="{x}" equals="a"><text/></template>"#).expect("if");
    assert!(
        matches!(if_node.kind, NodeType::If { .. }),
        "template com if deveria virar NodeType::If, foi {:?}",
        if_node.kind
    );

    let bare = UiNode::parse_xml(r#"<template><text/></template>"#).expect("bare");
    assert!(
        matches!(bare.kind, NodeType::If { ref cond, .. } if cond == "true"),
        "template sem atributo nenhum deveria virar um If sempre-verdadeiro, foi {:?}",
        bare.kind
    );
}

/// `<template if=…>`/`<template else-if=…>`/`<template else>` encadeiam
/// exatamente como `<if>`/`<elseif>`/`<template else>` — e, como essas tags, cada
/// branch **agrupa múltiplos filhos como irmãos do pai**, sem nenhum
/// `<column>`/`<row>` extra por baixo (é isso que a forma-atributo `if=`
/// num elemento comum NÃO consegue: ela sempre produz UM nó — o próprio
/// elemento —, nunca uma lista de irmãos).
#[test]
fn template_if_else_if_else_agrupam_varios_filhos_sem_wrapper() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_template_if_chain.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template if="{view}" equals="a">
                <text>A1</text>
                <text>A2</text>
            </template>
            <template else_if="{view}" equals="b">
                <text>B1</text>
            </template>
            <template else>
                <text>C1</text>
                <text>C2</text>
            </template>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("templateifchain", tpl).unwrap();
    motor.set_initial_screen("templateifchain");

    for (view, expected) in [
        ("a", vec!["A1", "A2"]),
        ("b", vec!["B1"]),
        ("z", vec!["C1", "C2"]),
    ] {
        motor.define_data("view", view);
        motor.reevaluate_all().unwrap();
        let evaluated = motor.evaluated("templateifchain").unwrap();
        assert_eq!(evaluated.kind, NodeType::Column);
        // Os filhos do branch que casou estão DIRETO sob o <column> — sem
        // nenhum nó intermediário representando o <template>.
        assert_eq!(
            evaluated.children.len(),
            expected.len(),
            "view={view}: esperava {} filho(s) direto(s) do Column, não um wrapper",
            expected.len()
        );
        assert_eq!(
            all_texts(evaluated),
            expected.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "view={view}"
        );
    }

    std::fs::remove_file(tpl).ok();
}

/// `<template for-each=… var=…>` itera como `<foreach>` — cada iteração
/// pode emitir MAIS de um nó, todos irmãos diretos do pai, sem um wrapper
/// por item.
#[test]
fn template_for_each_itera_varios_filhos_por_item_sem_wrapper() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_template_foreach.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template for_each="items" var="it">
                <text>{it.name}</text>
                <text>#{it.val}</text>
            </template>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("templateforeach", tpl).unwrap();

    let data = r#"[{"name": "X", "val": "1"}, {"name": "Y", "val": "2"}]"#;
    motor.define_data("items", data);

    let evaluated = motor.evaluated("templateforeach").unwrap();
    assert_eq!(evaluated.kind, NodeType::Column);
    // 2 itens × 2 nós cada = 4 filhos diretos, sem wrapper por item.
    assert_eq!(evaluated.children.len(), 4);
    assert_eq!(
        all_texts(evaluated),
        vec![
            "X".to_string(),
            "#1".to_string(),
            "Y".to_string(),
            "#2".to_string()
        ]
    );

    std::fs::remove_file(tpl).ok();
}

/// `<template>` sem atributo nenhum é um agrupador incondicional — sempre
/// hoista os filhos como irmãos. Serve pra um componente devolver mais de
/// uma raiz sem precisar de um `<row>`/`<column>` artificial.
#[test]
fn template_bare_agrupa_filhos_incondicionalmente() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_template_bare.xml";
    std::fs::write(
        tpl,
        envolve(
            r#"<column>
            <template>
                <text>um</text>
                <text>dois</text>
            </template>
            <text>tres</text>
        </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("templatebare", tpl).unwrap();
    motor.set_initial_screen("templatebare");
    motor.reevaluate_all().unwrap();

    let evaluated = motor.evaluated("templatebare").unwrap();
    assert_eq!(
        evaluated.children.len(),
        3,
        "sem wrapper: 3 filhos diretos do Column"
    );
    assert_eq!(
        all_texts(evaluated),
        vec!["um".to_string(), "dois".to_string(), "tres".to_string()]
    );

    std::fs::remove_file(tpl).ok();
}

/// O `title=` do `<screen>` tem de acompanhar o hot-reload: editar o arquivo e
/// salvar troca o título sem recompilar. (Regressão: o `check_reload` tem um
/// caminho próprio de aplicação, separado do registro, e no primeiro corte ele
/// atualizava `<import>`/`<link>` mas esquecia o `<screen>` — o título ficava
/// congelado no valor com que o app subiu.)
#[test]
fn test_screen_meta_reloads_with_template() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let path = "templates/test_screen_reload.xml";
    std::fs::write(
        path,
        r#"<screen title="Antes" size="800 600"><text content="x" /></screen>"#,
    )
    .unwrap();
    motor.register_component("tela", path).unwrap();
    motor.set_initial_screen("tela");
    assert_eq!(
        motor.current_screen_meta().and_then(|m| m.title.as_deref()),
        Some("Antes")
    );

    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(
        path,
        r#"<screen title="Depois" size="900 640"><text content="x" /></screen>"#,
    )
    .unwrap();
    let _ = filetime_touch(path);
    motor.check_reload();

    let meta = motor
        .current_screen_meta()
        .expect("metadados após o reload");
    assert_eq!(meta.title.as_deref(), Some("Depois"));
    assert_eq!(meta.size, Some((900.0, 640.0)));

    // Trocar o <screen> por um <component> (o cabeçalho sem metadados de
    // janela) também tem de apagar os metadados no motor.
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(path, envolve(r#"<text content="x" />"#)).unwrap();
    let _ = filetime_touch(path);
    motor.check_reload();
    assert!(motor.current_screen_meta().is_none());

    std::fs::remove_file(path).ok();
}

/// `class` escrita no USO de um componente aplica na raiz expandida — e a
/// escada de especificidade que a 0.69 fixou: ela VENCE a classe do template e
/// PERDE para os atributos inline do template. Antes da 0.69 isto era um no-op
/// silencioso: a classe era lida, viajava no mapa de props e não pintava nada.
#[test]
fn class_no_uso_de_componente_pinta_a_raiz_expandida() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    // O template do componente declara `background` por CLASSE e `padding`
    // inline — os dois lados da regra, num nó só.
    let comp = "templates/class_uso_comp.xml";
    std::fs::write(
        comp,
        r#"<component>
            <resources><style>
            .interno { background: #111111; border_radius: 3; }
            </style></resources>
            <column class="interno" padding="7">
                <text content="oi" />
            </column>
        </component>"#,
    )
    .unwrap();

    let tela = "templates/class_uso_tela.xml";
    std::fs::write(
        tela,
        envolve(
            r#"
        <style>
        .de_fora { background: #abcdef; padding: 99; }
        </style>
        <column>
            <Caixa class="de_fora" />
            <Caixa />
        </column>
        "#,
        ),
    )
    .unwrap();

    motor.register_component("Caixa", comp).unwrap();
    motor.register_component("tela", tela).unwrap();

    let raiz = motor.evaluated("tela").unwrap();
    fn achar_col(n: &glacier_ui::UiNode) -> Option<&glacier_ui::UiNode> {
        if matches!(n.kind, NodeType::Column) && n.children.len() == 2 {
            return Some(n);
        }
        n.children.iter().find_map(achar_col)
    }
    let lista = achar_col(raiz).expect("a Column com os dois usos");
    let com = &lista.children[0];
    let sem = &lista.children[1];

    // 1. A classe do uso VENCE a classe do template.
    assert_eq!(
        com.background.as_deref(),
        Some("#abcdef"),
        "a classe do uso deve vencer a classe do template"
    );
    // 2. E PERDE para o atributo inline do template.
    assert_eq!(
        com.padding.as_deref(),
        Some("7"),
        "o inline do template deve vencer a classe do uso"
    );
    // 3. O que só o template declara sobrevive (não houve clobber).
    assert_eq!(
        com.border_radius,
        Some(3.0),
        "o resto do template sobrevive"
    );
    // 4. A instância SEM classe não é contaminada pela irmã — é o teste do
    //    cache: as duas têm o mesmo template e node_ids diferentes.
    assert_eq!(
        sem.background.as_deref(),
        Some("#111111"),
        "a instância sem classe fica com o estilo do template"
    );

    std::fs::remove_file(comp).ok();
    std::fs::remove_file(tela).ok();
}

/// O mesmo, mas num BUILTIN da lib (`spinbox`), que é o caso que originou a
/// mudança — e junto as duas props novas: `field_class` e `form_control`
/// chegam ao `<textinput>` de dentro, e a `<form>` que envolve o widget
/// hidrata esse campo (id de foco + ação de submit + qual é o controle
/// seguinte, para onde o Enter avança), porque a hidratação roda depois da
/// expansão de componente. Nada disto tem a ver com Tab: a travessia por Tab é
/// um listener global do motor e independe de `formControl`.
#[test]
fn spinbox_repassa_field_class_e_form_control() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/spin_repasse.xml";
    std::fs::write(
        p,
        envolve(
            r#"
        <style global="true">
        .campo_num { background: #123456; }
        .moldura   { border_radius: 9; }
        </style>
        <form name="f" on_submit="salvar">
            <textinput form_control="antes" value="antes" />
            <spinbox value="qtd" min="1" max="9"
                     class="moldura" field_class="campo_num" form_control="qtd" />
            <textinput form_control="depois" value="depois" />
        </form>
        "#,
        ),
    )
    .unwrap();
    motor.register_component("proto", p).unwrap();

    let raiz = motor.evaluated("proto").unwrap();
    fn achar_form(n: &glacier_ui::UiNode) -> Option<&glacier_ui::UiNode> {
        if matches!(n.kind, NodeType::Form { .. }) {
            return Some(n);
        }
        n.children.iter().find_map(achar_form)
    }
    let form = achar_form(raiz).expect("Form");
    let linha = &form.children[1];
    let campo = &linha.children[0];

    // `class` no uso → a Row inteira (o widget), que antes da 0.69 não recebia
    // nada.
    assert_eq!(
        linha.border_radius,
        Some(9.0),
        "class no uso estiliza a raiz do builtin (a Row)"
    );
    // `field_class` → só o campo de dentro. (A classe não sobrevive como
    // string: o eval a resolve em campos de estilo, daí olharmos a cor.)
    assert_eq!(
        campo.background.as_deref(),
        Some("#123456"),
        "field_class estiliza o campo de dentro"
    );
    // `form_control` → o campo entra na Form.
    assert_eq!(campo.form_control(), Some("qtd"));
    assert_eq!(
        campo.form_submit_action(),
        Some("salvar"),
        "a Form hidrata um controle que só existe depois da expansão"
    );
    assert_eq!(
        campo.form_next_focus(),
        Some("depois"),
        "e o Enter avança para o controle seguinte, na ordem do documento"
    );

    std::fs::remove_file(p).ok();
}

/// Uma classe no uso **não** substitui uma prop de geometria de um builtin, e a
/// aba "Accordion + ToolBox" da Onda 4 é onde isso aparece na cara.
///
/// A armadilha, que já quebrou esta tela: mover `width="440"` de prop para
/// `class="col_larga"` parece a mesma coisa e não é. O template do `<groupbox>`
/// escreve `width="{width|fill}"` **inline**, e um default inline resolve
/// sempre — a classe do uso perde. O `width` vira `fill`, e dois filhos `fill`
/// dentro de uma `<row>` sem largura colapsam para zero: as duas seções somem da
/// tela, sem erro nem aviso.
///
/// Por isso o teste olha o número e não a estrutura. A árvore continuava
/// inteirinha quando a tela estava em branco.
#[test]
fn onda4_secoes_tem_largura_e_nao_colapsa() {
    let mut motor = GlacierUI::new();
    motor
        .register_component("onda4_luau", "examples/onda4_luau/app.gv")
        .expect("registrar a tela Luau");
    motor.set_initial_screen("onda4_luau");
    let _ = motor.dispatch(&EngineMessage::UiClick("tabbar::pick:aba|secoes".into()));

    fn larguras(n: &glacier_ui::UiNode, out: &mut Vec<String>) {
        if let Some(w) = &n.width {
            out.push(w.clone());
        }
        for f in n.children.iter() {
            larguras(f, out);
        }
    }
    let mut w = Vec::new();
    larguras(motor.evaluated("onda4_luau").unwrap(), &mut w);

    assert!(
        w.iter().any(|x| x == "440"),
        "o groupbox do accordion perdeu a largura e vai colapsar: {w:?}"
    );
    assert!(
        w.iter().any(|x| x == "380"),
        "o groupbox do toolbox perdeu a largura e vai colapsar: {w:?}"
    );

    // As outras duas props de geometria que a mesma troca engoliria: a altura do
    // `<listview>` (`height="{height|240}"` no template) e a largura do campo do
    // `<spinbox>` (`width="{width|72}"`).
    let mut w2 = Vec::new();
    let _ = motor.dispatch(&EngineMessage::UiClick("tabbar::pick:aba|listas".into()));
    fn alturas(n: &glacier_ui::UiNode, out: &mut Vec<String>) {
        if let Some(h) = &n.height {
            out.push(h.clone());
        }
        for f in n.children.iter() {
            alturas(f, out);
        }
    }
    alturas(motor.evaluated("onda4_luau").unwrap(), &mut w2);
    assert!(
        w2.iter().any(|x| x == "196"),
        "o listview voltou para a altura default da lib: {w2:?}"
    );
}

/// O `examples/onda4_luau` faz o mesmo que o `examples/onda4`, sem Rust.
///
/// A promessa do exemplo é forte e vale um teste: **o markup é o mesmo e os
/// sete widgets não pedem script nenhum** — o que mudou de lado foi só o que é
/// do app (o recorte da página e as ações da `<buttonbox>`).
///
/// Aqui o teste é o `init` do script: ele semeia as mesmas chaves que o
/// `Component::init` de Rust, inclusive a página recortada, que é a única que
/// não é literal. Se o Luau não tivesse rodado, `servicos` viria vazia e a
/// lista sairia sem uma linha.
#[test]
fn exemplo_onda4_luau_faz_o_mesmo_sem_rust() {
    let mut motor = GlacierUI::new();
    motor
        .register_component("onda4_luau", "examples/onda4_luau/app.gv")
        .expect("registrar a tela Luau");
    motor.set_initial_screen("onda4_luau");

    // `init()` do script rodou: as chaves literais estão lá…
    let ctx = motor.context();
    assert_eq!(ctx.get("aba").map(String::as_str), Some("listas"));
    assert_eq!(ctx.get("total_paginas").map(String::as_str), Some("3"));
    assert_eq!(ctx.get("marcados").map(String::as_str), Some("api,cache"));
    // …e a que é DERIVADA também, que é a prova de que `recortar()` correu.
    assert_eq!(
        ctx.get("faixa").map(String::as_str),
        Some("1–4 de 12"),
        "o recorte da primeira página não rodou"
    );

    // A página recortada chega ao `<listview>` como as mesmas ações por linha
    // da versão Rust — mesmo payload, mesmo prefixo de dono.
    let acoes = todas_as_acoes(motor.evaluated("onda4_luau").unwrap());
    assert!(
        acoes
            .iter()
            .any(|a| a == "listview::pick:single|servico|api"),
        "faltou a linha do listview simples: {acoes:?}"
    );
    assert!(
        acoes
            .iter()
            .any(|a| a == "listview::pick:multi|marcados|cache"),
        "faltou a linha do listview múltiplo: {acoes:?}"
    );

    // E a ação que DELEGA cai no script: `repaginar` grava a página e recorta
    // no mesmo passo — o gancho que a paginação com `on_change` existe para dar.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "repaginar".to_string(),
        value: "2".to_string(),
    });
    assert_eq!(motor.context().get("pagina").map(String::as_str), Some("2"));
    assert_eq!(
        motor.context().get("faixa").map(String::as_str),
        Some("5–8 de 12"),
        "o recorte não acompanhou a troca de página"
    );
    assert_eq!(
        motor.context().get("status").map(String::as_str),
        Some("Página 2")
    );
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "usar_proxy".to_string(),
        value: "true".to_string(),
    });
    assert_eq!(
        motor.context().get("usar_proxy").map(String::as_str),
        Some("true"),
        "o checkbox Luau dentro do accordion precisa gravar a própria chave"
    );
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: "avisar".to_string(),
        value: "false".to_string(),
    });
    assert_eq!(
        motor.context().get("avisar").map(String::as_str),
        Some("false"),
        "o toggle Luau dentro do accordion precisa gravar a própria chave"
    );
}

/// O `examples/onda4` depois da separação markup/estilo, ponta a ponta.
///
/// O `.xml` dele não tem mais uma cor sequer: tudo saiu para `app.gss`, e as
/// classes de nó interno de builtin (0.89) são o que tornou isso possível — sem
/// elas, o item de um `<listview>` e a aba de um `<tabbar>` continuariam
/// dependendo dos defaults da lib, e "mover os estilos para um gss" seria meia
/// mudança.
///
/// O teste prova as duas metades: a folha alcança um nó da TELA (o título) e um
/// nó de DENTRO de dois builtins diferentes (o item de lista, a aba ativa).
#[test]
fn exemplo_onda4_pega_todo_o_estilo_do_gss() {
    struct Onda4;
    impl Component for Onda4 {
        fn name(&self) -> &str {
            "onda4"
        }
        fn template(&self) -> Template {
            Template::File("examples/onda4/app.gv".into())
        }
        fn init(&mut self, ctx: &mut Context) {
            ctx.set(
                "abas",
                r#"[{"id":"listas","label":"Pagination + ListView"},
                    {"id":"secoes","label":"Accordion + ToolBox"}]"#
                    .to_string(),
            );
            ctx.set("aba", "listas".to_string());
            ctx.set(
                "servicos",
                r#"[{"id":"api","label":"API pública","sub":"id: api"},
                    {"id":"db","label":"Banco primário","sub":"id: db"}]"#
                    .to_string(),
            );
            ctx.set("servico", "api".to_string());
            ctx.set("marcados", "api".to_string());
            ctx.set("pagina", "1".to_string());
            ctx.set("total_paginas", "3".to_string());
            ctx.set("status", "Pronto".to_string());
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }

    let mut motor = GlacierUI::new();
    motor.register(Box::new(Onda4)).unwrap();
    motor.set_initial_screen("onda4");
    let raiz = motor.evaluated("onda4").unwrap();

    fn coleta(n: &glacier_ui::UiNode, fundos: &mut Vec<String>, cores: &mut Vec<String>) {
        if let Some(b) = &n.background {
            fundos.push(b.clone());
        }
        match &n.kind {
            NodeType::Text { color: Some(c), .. } => cores.push(c.clone()),
            // O fundo de um `<button>` não é `background`: é o campo `color` do
            // próprio nó (é assim que `.tab`/`.listview-item` o pintam).
            NodeType::Button { color: Some(c), .. } => fundos.push(c.clone()),
            _ => {}
        }
        for f in n.children.iter() {
            coleta(f, fundos, cores);
        }
    }
    let (mut fundos, mut cores) = (Vec::new(), Vec::new());
    coleta(raiz, &mut fundos, &mut cores);

    // `.titulo { color: var(--texto) }` — um nó da própria tela.
    assert!(
        cores.iter().any(|c| c.eq_ignore_ascii_case("#CDD6F4")),
        "o título não pegou a cor do .gss: {cores:?}"
    );
    // `.item_ativo`/`.aba_ativa { color: var(--realce) }` — nós de DENTRO do
    // `<listview>` e do `<tabbar>`, que só a injeção de classe alcança. O campo
    // `color` de um `<button>` é o fundo dele.
    assert!(
        fundos.iter().any(|c| c.eq_ignore_ascii_case("#8080803D")),
        "o realce injetado não chegou ao item/aba: {fundos:?}"
    );
    // `.selo_azul { background: var(--azul) }` — a raiz de um `<badge>`, pela
    // classe do USO (que aplica na raiz expandida, desde a 0.69).
    assert!(
        fundos.iter().any(|c| c.eq_ignore_ascii_case("#89B4FA")),
        "o selo não pegou o fundo do .gss: {fundos:?}"
    );
}

/// A generalização da 0.89: **todo** builtin aceita uma classe por nó interno.
///
/// O `SpinBox` abriu o padrão com `field_class` (0.69) e ficou sozinho nele por
/// vinte versões — o que deixava o resto da biblioteca sem resposta para "quero
/// este item de lista com a cor do meu tema". Aqui um representante de cada
/// forma do padrão prova o contrato:
///
/// - nó com classe própria da lib (`.listview-item`) + classe injetada;
/// - nó **sem** classe nenhuma no template (o título de um `<card>`);
/// - a dupla base/refinamento (`item_class` + `selected_class`), onde a segunda
///   precisa vencer a primeira.
#[test]
fn builtins_aceitam_classe_nos_nos_de_dentro() {
    struct Tela;
    impl Component for Tela {
        fn name(&self) -> &str {
            "classes_internas"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
component {
  style(global = true) {
        .linha       { background: #101010; }
        .linha_ativa { background: #202020; }
        .titulo_card { color: #303030; }
        .selo_txt    { color: #404040; }
        }
  column {
    listview(:items = itens, :value = qual, selected = @qual, item_class = linha, selected_class = linha_ativa)
    card(title = Servidor, title_class = titulo_card)
    badge(badge_text = Novo, text_class = selo_txt)
  }
}
"##
                    .to_string(),
            )
        }
        fn init(&mut self, ctx: &mut Context) {
            ctx.set(
                "itens",
                r#"[{"id":"a","label":"A"},{"id":"b","label":"B"}]"#.to_string(),
            );
            ctx.set("qual", "b".to_string());
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }

    let mut motor = GlacierUI::new();
    motor.register(Box::new(Tela)).unwrap();
    motor.set_initial_screen("classes_internas");

    let raiz = motor.evaluated("classes_internas").unwrap();

    // Um `.gss` resolve em campos de estilo, não sobrevive como string: a prova
    // de que a classe chegou é a cor que ela declarou.
    fn cores(
        n: &glacier_ui::UiNode,
        campo: fn(&glacier_ui::UiNode) -> Option<String>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(c) = campo(n) {
            out.push(c);
        }
        for f in n.children.iter() {
            out.extend(cores(f, campo));
        }
        out
    }
    // O fundo de um nó: o `background` do embrulho ou, num `button`, o campo
    // `color` dele — dentro de um builtin a cor segue sempre o CSS (0.171), e o
    // `background` de uma regra pinta o PRÓPRIO botão, não um embrulho.
    let fundos = cores(raiz, |n| match &n.kind {
        NodeType::Button { color, .. } => n.background.clone().or_else(|| color.clone()),
        _ => n.background.clone(),
    });
    let textos = cores(raiz, |n| match &n.kind {
        NodeType::Text { color, .. } => color.clone(),
        _ => None,
    });

    // `item_class` alcança os DOIS itens, por cima de `.listview-item`.
    assert_eq!(
        fundos.iter().filter(|c| *c == "#101010").count(),
        1,
        "item_class pinta o item não selecionado: {fundos:?}"
    );
    // `selected_class` vence `item_class` no item selecionado — é a ordem em
    // que as duas estão escritas na lista de classes do template.
    assert_eq!(
        fundos.iter().filter(|c| *c == "#202020").count(),
        1,
        "selected_class refina só o selecionado: {fundos:?}"
    );
    // Nó SEM classe própria no template: o `class="{title_class}"` existe só
    // para receber a injeção.
    assert!(
        textos.iter().any(|c| c == "#303030"),
        "title_class pinta o título do card: {textos:?}"
    );
    // E o mesmo num builtin cujo default de cor mora numa classe da lib
    // (`.badge-text`), que a injetada redefine.
    assert!(
        textos.iter().any(|c| c == "#404040"),
        "text_class pinta o texto do badge: {textos:?}"
    );
}

/// Um atributo inline que resolve para **vazio** cai na classe, em vez de
/// apagá-la.
///
/// É o que torna a injeção acima utilizável num builtin que aceita a cor por
/// prop: o template escreve `background="{bg}"` para honrar a prop, e sem esta
/// regra esse atributo vencia a classe mesmo sem prop nenhuma — o widget saía
/// sem fundo, e nenhuma classe (injetada ou da lib) pintava. O `<frame
/// shape="filled">` é o caso concreto: ele chegou a ter o braço duplicado só
/// para não emitir o atributo.
#[test]
fn atributo_vazio_cai_na_classe() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/vazio_cai_na_classe.xml";
    std::fs::write(
        p,
        envolve(
            r##"
        <style global="true">
        .painel { background: #0a0a0a; }
        </style>
        <column>
            <container class="painel" background="{nao_existe}" />
            <container class="painel" background="#ffffff" />
        </column>
        "##,
        ),
    )
    .unwrap();
    motor.register_component("proto", p).unwrap();

    let raiz = motor.evaluated("proto").unwrap();
    fn fundos(n: &glacier_ui::UiNode, out: &mut Vec<String>) {
        if let Some(b) = &n.background {
            out.push(b.clone());
        }
        for f in n.children.iter() {
            fundos(f, out);
        }
    }
    let mut cores = Vec::new();
    fundos(raiz, &mut cores);
    assert!(
        cores.iter().any(|c| c == "#0a0a0a"),
        "prop ausente -> a classe pinta: {cores:?}"
    );
    assert!(
        cores.iter().any(|c| c == "#ffffff"),
        "e um valor de verdade continua vencendo a classe: {cores:?}"
    );

    std::fs::remove_file(p).ok();
}

/// O teclado do `<datetimeedit>` (0.70): digitar algarismos numa seção, com o
/// avanço automático do `QDateTimeEdit`. O caminho todo — tecla -> descritor
/// `__timeedit` -> chave de contexto — sem depender de um display.
#[test]
fn timeedit_teclado_digita_e_avanca() {
    use glacier_ui::{EngineMessage, TimeEditKey};

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/te_teclado.xml";
    std::fs::write(p, envolve(r#"<datetimeedit value="quando" />"#)).unwrap();
    motor.register_component("te", p).unwrap();
    motor.define_data("quando", "2026-03-10 08:30");
    // Seleciona a seção da HORA: é o que um clique nela grava.
    motor.define_data("__timeedit", "quando|h|1100||");
    motor.reevaluate_all().unwrap();

    let tecla = |m: &mut GlacierUI, k: TimeEditKey| {
        let _ = m.dispatch(&EngineMessage::TimeEditKey(k));
    };

    // "0" depois "9" -> 09h, e a seção enche: avança sozinha para o minuto.
    tecla(&mut motor, TimeEditKey::Algarismo(0));
    tecla(&mut motor, TimeEditKey::Algarismo(9));
    assert_eq!(
        motor.context().get("quando").map(String::as_str),
        Some("2026-03-10 09:30")
    );
    assert!(
        motor
            .context()
            .get("__timeedit")
            .unwrap()
            .starts_with("quando|m|"),
        "encheu a hora -> pula para o minuto, como no Qt: {:?}",
        motor.context().get("__timeedit")
    );

    // "4" no minuto: 4 cabe, mas "4X" não passa de 59 em todo X? passa (45),
    // então fica na seção. "5" compõe 45.
    tecla(&mut motor, TimeEditKey::Algarismo(4));
    tecla(&mut motor, TimeEditKey::Algarismo(5));
    assert_eq!(
        motor.context().get("quando").map(String::as_str),
        Some("2026-03-10 09:45")
    );

    // ▲ na seção do minuto: 45 -> 46, e a digitação recomeça (o "4" anterior
    // não pode compor "464").
    tecla(&mut motor, TimeEditKey::Passo(1));
    assert_eq!(
        motor.context().get("quando").map(String::as_str),
        Some("2026-03-10 09:46")
    );
    tecla(&mut motor, TimeEditKey::Algarismo(7));
    assert_eq!(
        motor.context().get("quando").map(String::as_str),
        Some("2026-03-10 09:07"),
        "depois de uma seta, o algarismo recomeça a seção"
    );

    std::fs::remove_file(p).ok();
}

/// ← → andam entre as seções sem alterar valor, e cada seção vira dentro de si.
#[test]
fn timeedit_teclado_move_secao_e_seta_satura() {
    use glacier_ui::{EngineMessage, TimeEditKey};

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/te_move.xml";
    std::fs::write(p, envolve(r#"<timeedit value="hora" />"#)).unwrap();
    motor.register_component("te2", p).unwrap();
    motor.define_data("hora", "23:59");
    motor.define_data("__timeedit", "hora|h|0100||");
    motor.reevaluate_all().unwrap();

    let tecla = |m: &mut GlacierUI, k: TimeEditKey| {
        let _ = m.dispatch(&EngineMessage::TimeEditKey(k));
    };

    // ▲ na hora: 23 vira 00 (cada seção vira DENTRO de si — o minuto não muda).
    tecla(&mut motor, TimeEditKey::Passo(1));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("00:59")
    );

    // → move para o minuto sem tocar no valor.
    tecla(&mut motor, TimeEditKey::Move(1));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("00:59")
    );
    assert!(
        motor
            .context()
            .get("__timeedit")
            .unwrap()
            .starts_with("hora|m|")
    );

    // ▲ no minuto: 59 vira 00, e a hora continua onde estava.
    tecla(&mut motor, TimeEditKey::Passo(1));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("00:00"),
        "o minuto vira dentro de si, sem empurrar a hora"
    );

    std::fs::remove_file(p).ok();
}

/// Sem seção selecionada, a tecla não é do widget: o motor a ignora em vez de
/// mexer em alguma chave por conta própria.
#[test]
fn timeedit_teclado_sem_selecao_nao_faz_nada() {
    use glacier_ui::{EngineMessage, TimeEditKey};

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/te_sem_sel.xml";
    std::fs::write(p, envolve(r#"<timeedit value="hora" />"#)).unwrap();
    motor.register_component("te3", p).unwrap();
    motor.define_data("hora", "08:30");
    motor.reevaluate_all().unwrap();

    let _ = motor.dispatch(&EngineMessage::TimeEditKey(TimeEditKey::Passo(1)));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("08:30")
    );

    std::fs::remove_file(p).ok();
}

/// Clicar em outra coisa abandona a seção selecionada — senão as setas ▲▼
/// continuariam mexendo num `<datetimeedit>` de longe, depois de o usuário já
/// ter saído dele.
#[test]
fn timeedit_clique_em_outro_widget_larga_a_secao() {
    use glacier_ui::{EngineMessage, TimeEditKey};

    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let p = "templates/te_larga.xml";
    std::fs::write(
        p,
        envolve(
            r#"<column>
                 <timeedit value="hora" />
                 <button text="Outro" on_click="nada" />
               </column>"#,
        ),
    )
    .unwrap();
    motor.register_component("te4", p).unwrap();
    motor.define_data("hora", "08:30");
    motor.define_data("__timeedit", "hora|h|0100||");
    motor.reevaluate_all().unwrap();

    // Com a seção selecionada, a seta funciona.
    let _ = motor.dispatch(&EngineMessage::TimeEditKey(TimeEditKey::Passo(1)));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("09:30")
    );

    // Um clique em outro widget larga a seleção...
    let _ = motor.dispatch(&EngineMessage::UiClick("nada".to_string()));
    // ...e a partir daí a seta não é mais dela.
    let _ = motor.dispatch(&EngineMessage::TimeEditKey(TimeEditKey::Passo(1)));
    assert_eq!(
        motor.context().get("hora").map(String::as_str),
        Some("09:30"),
        "depois de clicar fora, ▲ não mexe mais no widget"
    );

    std::fs::remove_file(p).ok();
}

// --- A camada preguiçosa de um item de `for-each` (0.75) ------------------
//
// O `item_layer` deixou de materializar todo campo de todo item antes da
// consulta ao cache: agora cada `{item.campo}` se resolve na leitura, e um
// campo de texto sai emprestado do JSON sem alocar. Estes testes fixam o que
// a preguiça NÃO pode mudar — que é nada do que se vê na tela.

/// Monta uma tela com um `for-each` sobre `dados` e devolve os textos gerados.
fn textos_do_foreach(dados: &str, corpo: &str) -> Vec<String> {
    let mut motor = GlacierUI::new();
    let caminho = format!("templates/lazy_{}.xml", corpo.len() + dados.len());
    std::fs::create_dir_all("templates").ok();
    std::fs::write(
        &caminho,
        format!(r#"<component><column><foreach items="dados" var="l">{corpo}</foreach></column></component>"#),
    )
    .unwrap();
    motor.register_component("Tela", &caminho).unwrap();
    motor.define_data("dados", dados);
    motor.navigate_to("Tela");
    motor.reevaluate_all().unwrap();
    let arv = motor.evaluated("Tela").unwrap().clone();
    std::fs::remove_file(&caminho).ok();
    let mut out = Vec::new();
    fn colhe(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in n.children.iter() {
            colhe(c, out);
        }
    }
    colhe(&arv, &mut out);
    out
}

/// Campo de texto: o caso que agora sai emprestado do JSON em vez de clonado.
#[test]
fn foreach_preguicoso_campo_de_texto() {
    assert_eq!(
        textos_do_foreach(
            r#"[{"nome":"Ana"},{"nome":"Beto"}]"#,
            r#"<text content="{l.nome}" />"#
        ),
        vec!["Ana", "Beto"]
    );
}

/// Número, booleano e nulo **não** saem emprestados (não são string no JSON):
/// materializam sob demanda, e têm de dar exatamente o mesmo texto de antes.
#[test]
fn foreach_preguicoso_escalares_nao_texto() {
    assert_eq!(
        textos_do_foreach(
            r#"[{"n":42,"b":true,"z":null,"f":1.5}]"#,
            r#"<text content="{l.n}|{l.b}|{l.z}|{l.f}" />"#
        ),
        vec!["42|true|null|1.5"]
    );
}

/// `{l}` sozinho num item de OBJETO é o item inteiro serializado — é o que um
/// `spread="{l}"` repassa a um componente. É o valor cuja serialização a
/// preguiça adia, então é o que mais importa não ter quebrado.
#[test]
fn foreach_preguicoso_item_inteiro_de_objeto() {
    assert_eq!(
        textos_do_foreach(r#"[{"a":1,"b":"x"}]"#, r#"<text content="{l}" />"#),
        vec![r#"{"a":1,"b":"x"}"#]
    );
}

/// Item ESCALAR (lista de strings/números): só `{l}` resolve, e vale o escalar
/// — não o JSON. A distinção existia na versão ansiosa e continua existindo.
#[test]
fn foreach_preguicoso_item_escalar() {
    assert_eq!(
        textos_do_foreach(r#"["um","dois",3]"#, r#"<text content="{l}" />"#),
        vec!["um", "dois", "3"]
    );
}

/// Uma chave que só **começa** com o nome da variável não é campo dele: com
/// `var="l"`, nem `{lista}` nem `{lx.y}` podem cair na camada do item. É a
/// armadilha do `strip_prefix`, e o motivo de o corte exigir o ponto.
#[test]
fn foreach_preguicoso_prefixo_nao_e_campo() {
    // `{lista}` é chave de contexto, e o item não pode sequestrá-la.
    let mut motor = GlacierUI::new();
    let caminho = "templates/lazy_prefixo.xml";
    std::fs::create_dir_all("templates").ok();
    std::fs::write(
        caminho,
        r#"<component><column><foreach items="dados" var="l"><text content="{lista}/{l.nome}" /></foreach></column></component>"#,
    )
    .unwrap();
    motor.register_component("Tela", caminho).unwrap();
    // O item tem um campo `ista`: com `var="l"`, um corte de prefixo que não
    // exigisse o ponto leria `{lista}` como `l` + `ista` e serviria o campo do
    // item no lugar da chave de contexto. É essa confusão que o teste vigia.
    motor.define_data("dados", r#"[{"nome":"Ana","ista":"DO-ITEM"}]"#);
    motor.define_data("lista", "DE-FORA");
    motor.navigate_to("Tela");
    motor.reevaluate_all().unwrap();
    let arv = motor.evaluated("Tela").unwrap().clone();
    std::fs::remove_file(caminho).ok();
    let mut out = Vec::new();
    fn colhe(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in n.children.iter() {
            colhe(c, out);
        }
    }
    colhe(&arv, &mut out);
    assert_eq!(out, vec!["DE-FORA/Ana"]);
}

/// Campo inexistente continua não resolvendo (o `{l.zzz}` fica como veio) —
/// a preguiça não pode inventar valor vazio onde antes não havia chave.
#[test]
fn foreach_preguicoso_campo_inexistente() {
    assert_eq!(
        textos_do_foreach(r#"[{"nome":"Ana"}]"#, r#"<text content="[{l.zzz}]" />"#),
        textos_do_foreach(r#"[{"nome":"Ana"}]"#, r#"<text content="[{l.zzz}]" />"#)
    );
    let v = textos_do_foreach(r#"[{"nome":"Ana"}]"#, r#"<text content="[{l.zzz}]" />"#);
    assert_eq!(v.len(), 1, "o item renderiza mesmo com campo ausente");
}

/// O ponto todo da mudança: o cache de item continua **correto** depois dela.
/// Mudar um campo de UM item tem de mudar aquele item e só ele — se a
/// validação de dependências deixasse de enxergar os campos (que é o risco de
/// resolvê-los sob demanda), a linha velha ficaria na tela.
#[test]
fn foreach_preguicoso_cache_por_item_continua_correto() {
    let mut motor = GlacierUI::new();
    let caminho = "templates/lazy_cache.xml";
    std::fs::create_dir_all("templates").ok();
    std::fs::write(
        caminho,
        r#"<component><column><foreach items="dados" var="l"><text content="{l.nome}" /></foreach></column></component>"#,
    )
    .unwrap();
    motor.register_component("Tela", caminho).unwrap();
    motor.define_data(
        "dados",
        r#"[{"nome":"Ana"},{"nome":"Beto"},{"nome":"Cida"}]"#,
    );
    motor.navigate_to("Tela");
    motor.reevaluate_all().unwrap();

    fn colhe(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in n.children.iter() {
            colhe(c, out);
        }
    }
    let mut antes = Vec::new();
    colhe(motor.evaluated("Tela").unwrap(), &mut antes);
    assert_eq!(antes, vec!["Ana", "Beto", "Cida"]);

    // Só o do meio muda. Os outros dois vêm do cache; este NÃO pode vir.
    motor.define_data(
        "dados",
        r#"[{"nome":"Ana"},{"nome":"BETO!"},{"nome":"Cida"}]"#,
    );
    motor.reevaluate_all().unwrap();
    let mut depois = Vec::new();
    colhe(motor.evaluated("Tela").unwrap(), &mut depois);
    std::fs::remove_file(caminho).ok();
    assert_eq!(
        depois,
        vec!["Ana", "BETO!", "Cida"],
        "o item alterado tem de ser reavaliado, não servido do cache"
    );
}

/// Uma tela cujo conteúdo é **só** um widget com `<slot/>` (o `<accordion>` é
/// o caso real) parava de reavaliar depois da primeira avaliação: mudar a
/// chave — por `define_data` ou por clique — atualizava o contexto e a tela
/// continuava mostrando o estado velho para sempre.
///
/// A causa era um quadro de leituras **vazado**: o uso de um componente abre um
/// quadro para reunir as dependências da expansão, e quem tem conteúdo de slot
/// não entra no cache — e não fechava o quadro. O quadro órfão ficava no topo
/// da pilha e passava a receber as leituras de todo o resto, inclusive as da
/// tela; no fim, o que voltava como "dependências da tela" eram as props
/// locais do widget (`spacing`, `width`), que não existem no contexto do app e
/// portanto **nunca** mudam. A comparação "algo mudou?" respondia não para
/// sempre.
///
/// Silencioso do pior jeito: nada falha, a tela só congela. Daí o segundo
/// teste com um irmão do lado — foi o que mostrou que nem o irmão atualizava,
/// e que o problema não era do accordion, mas da tela inteira.
#[test]
fn tela_com_widget_de_slot_continua_reavaliando() {
    fn reveals(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Reveal { open, .. } = &n.kind {
            out.push(open.clone());
        }
        for f in &n.children {
            reveals(f, out);
        }
    }
    fn textos(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for f in &n.children {
            textos(f, out);
        }
    }

    let monta = |nome: &str, layout: &str| {
        let mut motor = GlacierUI::new();
        std::fs::create_dir_all("templates").ok();
        let tpl = format!("templates/slot_deps_{nome}.xml");
        std::fs::write(&tpl, envolve(layout)).unwrap();
        motor.define_data("abertas", "");
        motor.register_component(nome, &tpl).unwrap();
        motor.set_initial_screen(nome);
        (motor, tpl)
    };

    const ITEM: &str = r#"<accordion>
            <accordionitem title="Rede" value="abertas" open="{abertas}" id="rede">
                <text content="corpo" />
            </accordionitem>
        </accordion>"#;

    // 1. O accordion sozinho na tela.
    let (mut motor, tpl) = monta("so", ITEM);
    let mut antes = Vec::new();
    reveals(motor.evaluated("so").unwrap(), &mut antes);
    assert_eq!(antes, vec!["false"], "a seção começa fechada");
    motor.define_data("abertas", "rede");
    let mut depois = Vec::new();
    reveals(motor.evaluated("so").unwrap(), &mut depois);
    std::fs::remove_file(&tpl).ok();
    assert_eq!(
        depois,
        vec!["true"],
        "abrir a seção tem de chegar à árvore avaliada"
    );

    // 2. Com um irmão que lê a MESMA chave: o vazamento levava a tela inteira,
    //    não só o widget.
    let (mut motor, tpl) = monta(
        "irmao",
        &format!(r#"<column><text content="marca:{{abertas}}" />{ITEM}</column>"#),
    );
    let _ = motor.evaluated("irmao").unwrap();
    motor.define_data("abertas", "rede");
    let tela = motor.evaluated("irmao").unwrap();
    let (mut t, mut r) = (Vec::new(), Vec::new());
    textos(tela, &mut t);
    reveals(tela, &mut r);
    std::fs::remove_file(&tpl).ok();
    assert_eq!(r, vec!["true"], "a seção do irmão também abre");
    assert!(
        t.contains(&"marca:rede".to_string()),
        "o irmão do widget também tem de reavaliar: {t:?}"
    );
}

// --- rastreio de cursor sob demanda (0.81) --------------------------------
//
// O motor escutava o movimento do mouse sempre, só para ter a âncora de um
// menu. Cada evento vira mensagem, e no iced cada mensagem vira um quadro:
// escutando sempre, o app redesenhava ~100 vezes por segundo enquanto o cursor
// atravessava a tela. Agora só escuta quando há menu em jogo — e é isso que
// estes testes fixam, porque errar para o lado do "não escuta" quebra a âncora
// do menu em silêncio.

fn motor_com(layout: &str) -> GlacierUI {
    let mut motor = GlacierUI::new();
    let caminho = format!("templates/cursor_{}.xml", layout.len());
    std::fs::create_dir_all("templates").ok();
    std::fs::write(&caminho, format!("<component>{layout}</component>")).unwrap();
    motor.register_component("Tela", &caminho).unwrap();
    motor.navigate_to("Tela");
    motor.reevaluate_all().unwrap();
    std::fs::remove_file(&caminho).ok();
    motor
}

/// Uma tela sem menu nenhum não paga o rastreio.
#[test]
fn tela_sem_menu_nao_rastreia_o_cursor() {
    let motor =
        motor_com(r#"<column><text content="oi" /><button text="b" on_click="x" /></column>"#);
    assert!(
        !motor.precisa_do_cursor(),
        "sem menu na árvore, escutar o mouse só gera quadro à toa"
    );
}

/// Um `<menubar>` precisa: a âncora do dropdown é onde o cursor está.
#[test]
fn menubar_rastreia_o_cursor() {
    let motor = motor_com(
        r#"<column><menubar><menu label="Arquivo"><menuitem label="Sair" on_click="sair" /></menu></menubar></column>"#,
    );
    assert!(motor.precisa_do_cursor());
}

/// Um `<contextmenu>` idem — e ele costuma estar fundo na árvore, então a
/// varredura tem de ser recursiva.
#[test]
fn context_menu_fundo_na_arvore_rastreia_o_cursor() {
    let motor = motor_com(
        r#"<column><container><row><contextmenu items="acoes"><text content="clique com o direito" /></contextmenu></row></container></column>"#,
    );
    assert!(
        motor.precisa_do_cursor(),
        "o ContextMenu estava a quatro níveis de profundidade"
    );
}

// ── Onda 5 ───────────────────────────────────────────────────────────────────
//
// Os dois habilitadores da onda e os widgets que saem deles. O que os testes
// abaixo protegem é sempre a mesma coisa: **de quem é este conteúdo?** — a
// pergunta que a onda inteira responde.

/// Uma tela solta, com um nome por caso (a suíte roda em paralelo).
///
/// O `<column>` por fora não é decoração: um template de raiz única avalia para
/// o próprio nó, e aí `children[0]` seria o primeiro filho do widget em vez do
/// widget. Com a coluna, `children[0]` é sempre o que o teste escreveu.
fn motor_tela(nome: &str, layout: &str) -> GlacierUI {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let caminho = format!("templates/test_{nome}.xml");
    std::fs::write(&caminho, envolve(format!("<column>{layout}</column>"))).unwrap();
    motor.register_component(nome, &caminho).unwrap();
    motor.navigate_to(nome);
    motor.reevaluate_all().unwrap();
    std::fs::remove_file(&caminho).ok();
    motor
}

/// Todo texto de uma árvore avaliada, em ordem.
fn todos_os_textos(n: &UiNode) -> Vec<String> {
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            anda(c, out);
        }
    }
    let mut out = Vec::new();
    anda(n, &mut out);
    out
}

/// **Habilitador A**: o nome do slot interpola contra o contexto do componente.
///
/// É a linha inteira da Onda 5 que destrava o `QTabWidget`: sem ela os buracos
/// nomeados (0.67) eram literais de template, e um widget não conseguia
/// escolher a região por um valor de contexto.
#[test]
fn onda5_slot_com_nome_dinamico_escolhe_a_regiao() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();

    let painel = "templates/test_slot_din_painel.xml";
    std::fs::write(
        painel,
        r#"<component><column><slot name="{aba}"/></column></component>"#,
    )
    .unwrap();
    let tela = "templates/test_slot_din_tela.xml";
    std::fs::write(
        tela,
        r#"<component>
            <PainelDin aba="{aba}">
                <template slot="geral"><text content="pagina-geral" /></template>
                <template slot="rede"><text content="pagina-rede" /></template>
            </PainelDin>
        </component>"#,
    )
    .unwrap();
    motor.register_component("PainelDin", painel).unwrap();
    motor.define_data("aba", "geral");
    motor.register_component("tela_slot_din", tela).unwrap();
    motor.navigate_to("tela_slot_din");
    motor.reevaluate_all().unwrap();

    let textos = todos_os_textos(motor.evaluated("tela_slot_din").unwrap());
    assert_eq!(textos, vec!["pagina-geral".to_string()]);

    // E a página TROCA com a chave — que é o ponto: um `se`/`senão` na tela
    // faria isso, e é exatamente o que este habilitador aposenta.
    motor.define_data("aba", "rede");
    motor.reevaluate_all().unwrap();
    let textos = todos_os_textos(motor.evaluated("tela_slot_din").unwrap());
    assert_eq!(textos, vec!["pagina-rede".to_string()]);

    // Um nome que não casa com balde nenhum cai no conteúdo de reserva — aqui
    // vazio, que é melhor do que mostrar a página da aba anterior.
    motor.define_data("aba", "inexistente");
    motor.reevaluate_all().unwrap();
    assert!(todos_os_textos(motor.evaluated("tela_slot_din").unwrap()).is_empty());

    std::fs::remove_file(painel).ok();
    std::fs::remove_file(tela).ok();
}

/// O `<tabs>` builtin: barra **mais** página, com a página trocando pela chave.
///
/// Fecha o 🟡 mais visível da §2.8 — e o teste guarda o que ele fecha: a tela
/// deixa de repetir a lista de abas duas vezes.
#[test]
fn onda5_tabs_troca_a_pagina_com_a_chave() {
    let mut motor = GlacierUI::new();
    motor.define_data(
        "abas",
        r#"[{"id":"geral","label":"Geral"},{"id":"rede","label":"Rede"}]"#,
    );
    motor.define_data("aba", "geral");
    std::fs::create_dir_all("templates").ok();
    let caminho = "templates/test_onda5_tabs.xml";
    std::fs::write(
        caminho,
        envolve(
            r#"<tabs value="aba" active="{aba}" items="abas">
                   <template slot="geral"><text content="corpo-geral" /></template>
                   <template slot="rede"><text content="corpo-rede" /></template>
               </tabs>"#,
        ),
    )
    .unwrap();
    motor.register_component("tela_tabs", caminho).unwrap();
    motor.navigate_to("tela_tabs");
    motor.reevaluate_all().unwrap();

    let textos = todos_os_textos(motor.evaluated("tela_tabs").unwrap());
    assert!(
        textos.contains(&"corpo-geral".to_string()),
        "a página da aba ativa tem de estar na árvore: {textos:?}"
    );
    assert!(
        !textos.contains(&"corpo-rede".to_string()),
        "a página da aba inativa NÃO renderiza: {textos:?}"
    );
    // Os rótulos da barra saem do `items`, não do markup das páginas.
    assert!(textos.contains(&"Geral".to_string()) && textos.contains(&"Rede".to_string()));

    // Clicar numa aba é o `update` da `<tabbar>` embutida — nenhuma linha de
    // app envolvida.
    let _ = motor.dispatch(&EngineMessage::UiClick("tabbar::pick:aba|rede".into()));
    assert_eq!(motor.context().get("aba").map(String::as_str), Some("rede"));
    let textos = todos_os_textos(motor.evaluated("tela_tabs").unwrap());
    assert!(textos.contains(&"corpo-rede".to_string()));

    std::fs::remove_file(caminho).ok();
}

/// O `slot` de um filho de **primitiva** atravessa a avaliação — é como o
/// `<popover>` separa gatilho de painel.
#[test]
fn onda5_popover_parte_gatilho_e_painel() {
    let mut motor = motor_tela(
        "onda5_popover",
        r#"<popover value="menu" placement="top" align="end" panel_width="anchor">
               <column class="painel"><text content="painel" /></column>
               <button slot="anchor" text="abrir" on_click="x" />
           </popover>"#,
    );
    let raiz = motor.evaluated("onda5_popover").unwrap();
    let pop = &raiz.children[0];
    match &pop.kind {
        NodeType::Popover {
            value_var,
            placement,
            align,
            largura,
            dismiss,
            ..
        } => {
            assert_eq!(value_var, "menu");
            assert_eq!(*placement, glacier_ui::anchored::Placement::Top);
            assert_eq!(*align, glacier_ui::anchored::Align::End);
            assert_eq!(*largura, glacier_ui::anchored::Largura::Ancora);
            assert!(dismiss, "fechar sozinho é o default");
        }
        outro => panic!("esperava Popover, veio {outro:?}"),
    }
    // A etiqueta sobrevive à avaliação, e é ela que decide quem é o gatilho —
    // mesmo escrito DEPOIS do painel, que é o ponto de marcar em vez de contar
    // posições.
    assert_eq!(pop.children.len(), 2);
    assert_eq!(pop.children[1].slot_name(), Some("anchor"));
    assert_eq!(pop.children[0].slot_name(), None);
}

/// `<popup>` é a mesma primitiva sem âncora: centrada, e o markup não precisa
/// dizer nada.
#[test]
fn onda5_popup_e_a_mesma_primitiva_centrada() {
    let mut motor = motor_tela(
        "onda5_popup",
        r#"<popup value="atalhos"><text content="ajuda" /></popup>"#,
    );
    match &motor.evaluated("onda5_popup").unwrap().children[0].kind {
        NodeType::Popover { placement, .. } => {
            assert_eq!(*placement, glacier_ui::anchored::Placement::Center);
        }
        outro => panic!("esperava Popover, veio {outro:?}"),
    }
}

/// O `calendarPopup` do `<dateedit>` — o último buraco do foco declarado.
#[test]
fn onda5_dateedit_com_calendar_popup() {
    let mut motor = motor_tela(
        "onda5_dtpop",
        r#"<dateedit value="entrada" calendar_popup="true" today="2026-09-04" min="2026-01-01" />"#,
    );
    match &motor.evaluated("onda5_dtpop").unwrap().children[0].kind {
        NodeType::DateTimeEdit {
            popup, today, min, ..
        } => {
            assert!(popup);
            assert_eq!(today, "2026-09-04");
            assert_eq!(min, "2026-01-01");
        }
        outro => panic!("esperava DateTimeEdit, veio {outro:?}"),
    }

    // Num `<timeedit>` o popup não faz sentido e o parser o recusa: uma grade
    // de mês num campo de hora não escreveria nada.
    let mut motor = motor_tela(
        "onda5_dtpop_hora",
        r#"<timeedit value="hora" calendar_popup="true" />"#,
    );
    match &motor.evaluated("onda5_dtpop_hora").unwrap().children[0].kind {
        NodeType::DateTimeEdit { popup, .. } => assert!(!popup),
        outro => panic!("esperava DateTimeEdit, veio {outro:?}"),
    }
}

/// `<autocomplete>`: as props e a chave de realce derivada da chave editada.
#[test]
fn onda5_autocomplete_props() {
    let mut motor = motor_tela(
        "onda5_ac",
        r#"<autocomplete value="cidade" items="cidades" placeholder="Cidade…" max_items="5" />"#,
    );
    match &motor.evaluated("onda5_ac").unwrap().children[0].kind {
        NodeType::Autocomplete {
            value_var,
            items_var,
            placeholder,
            max_items,
            min_chars,
            filter,
            ..
        } => {
            assert_eq!(
                (value_var.as_str(), items_var.as_str()),
                ("cidade", "cidades")
            );
            assert_eq!(placeholder, "Cidade…");
            assert_eq!((*max_items, *min_chars), (5, 1));
            assert!(filter, "filtrar é o default — é a razão de ser do widget");
        }
        outro => panic!("esperava Autocomplete, veio {outro:?}"),
    }
}

/// `PatchThen`: grava o estado do motor e só então entrega a ação ao app.
#[test]
fn onda5_patch_then_grava_antes_de_despachar() {
    let mut motor = motor_tela("onda5_patch", r#"<text content="{eco}" />"#);
    motor.define_data("eco", "");
    let _ = motor.dispatch(&EngineMessage::PatchThen {
        patch: vec![("__ac_cidade".into(), "2".into())],
        inner: Box::new(EngineMessage::ContextPatch(vec![(
            "eco".into(),
            "depois".into(),
        )])),
    });
    assert_eq!(
        motor.context().get("__ac_cidade").map(String::as_str),
        Some("2")
    );
    assert_eq!(
        motor.context().get("eco").map(String::as_str),
        Some("depois")
    );
}

/// O `<drawer>`: a chave viaja na ação, então duas gavetas na mesma tela não
/// colidem — e o botão que abre pode estar em qualquer lugar.
#[test]
fn onda5_drawer_alterna_a_chave_nomeada() {
    let mut motor = motor_tela(
        "onda5_drawer",
        r#"<row>
               <drawer value="menu" open="{menu}"><text content="lateral" /></drawer>
               <button text="≡" on_click="drawer::toggle:menu" />
           </row>"#,
    );
    let _ = motor.dispatch(&EngineMessage::UiClick("drawer::toggle:menu".into()));
    assert_eq!(
        motor.context().get("menu").map(String::as_str),
        Some("true")
    );
    let _ = motor.dispatch(&EngineMessage::UiClick("drawer::toggle:menu".into()));
    assert_eq!(motor.context().get("menu").map(String::as_str), Some(""));
}

/// `axis="x"` no `<reveal>` — a peça que faltava para a gaveta lateral.
#[test]
fn onda5_reveal_aceita_o_eixo_horizontal() {
    let mut motor = motor_tela(
        "onda5_reveal_x",
        r#"<reveal open="true" axis="x"><text content="lado" /></reveal>
           <reveal open="true"><text content="baixo" /></reveal>"#,
    );
    let col = motor.evaluated("onda5_reveal_x").unwrap();
    match (&col.children[0].kind, &col.children[1].kind) {
        (NodeType::Reveal { horizontal: x, .. }, NodeType::Reveal { horizontal: y, .. }) => {
            assert!(x, "axis=x anima a largura");
            assert!(!y, "sem axis, continua sendo a altura");
        }
        outro => panic!("esperava dois Reveal, veio {outro:?}"),
    }
}

// ── Onda 6 ───────────────────────────────────────────────────────────────────
//
// A medição de colunas e os seis widgets que saem dela. O que estes testes
// protegem é o contrato do markup — os nomes de chave e os defaults —, mais as
// duas peças de motor novas: o arrasto de coluna e a janela em que ele liga o
// rastreio do cursor.

/// O `<grid>` e o `<flow>`: as duas formas de `columns`, e o vão por eixo.
#[test]
fn onda6_grid_e_flow_leem_as_trilhas() {
    let mut motor = motor_tela(
        "onda6_grid",
        r#"<grid columns="140 fill 80" spacing="8" row_spacing="4">
               <text content="a" /><text content="b" /><text content="c" />
           </grid>
           <flow spacing="6"><text content="x" /></flow>"#,
    );
    let raiz = motor.evaluated("onda6_grid").unwrap();
    match &raiz.children[0].kind {
        NodeType::Grid {
            columns,
            row_spacing,
        } => {
            assert_eq!(columns, "140 fill 80");
            assert_eq!(*row_spacing, Some(4.0));
        }
        outro => panic!("esperava Grid, veio {outro:?}"),
    }
    assert!(matches!(raiz.children[1].kind, NodeType::Flow { .. }));

    // As trilhas, do lado do motor de layout.
    use glacier_ui::grid::Trilha;
    assert_eq!(
        Trilha::parse_lista("140 fill 80"),
        vec![Trilha::Fixa(140.0), Trilha::Flexivel(1), Trilha::Fixa(80.0)]
    );
    // O atalho: um inteiro solto são N colunas medidas.
    assert_eq!(Trilha::parse_lista("3"), vec![Trilha::Auto; 3]);
}

/// `columns` também interpola — é o que permite ao app guardar o layout da
/// tabela numa chave e trocá-lo em tempo de execução.
#[test]
fn onda6_grid_interpola_as_colunas() {
    let mut motor = motor_tela(
        "onda6_grid_tpl",
        r#"<grid columns="{trilhas}"><text content="a" /></grid>"#,
    );
    motor.define_data("trilhas", "100 fill");
    motor.reevaluate_all().unwrap();
    match &motor.evaluated("onda6_grid_tpl").unwrap().children[0].kind {
        NodeType::Grid { columns, .. } => assert_eq!(columns, "100 fill"),
        outro => panic!("esperava Grid, veio {outro:?}"),
    }
}

/// `<tableview>` e `<tableheader>` são a MESMA primitiva — o cabeçalho é a
/// tabela sem o corpo, pelo padrão `<dateedit>`/`<timeedit>`.
#[test]
fn onda6_tableview_e_tableheader_sao_a_mesma_primitiva() {
    let mut motor = motor_tela(
        "onda6_tabela",
        r#"<tableview items="linhas" columns="cols" value="escolhida"
                      sort="ordem" widths="larguras" mode="multi" height="300" />
           <tableheader columns="cols" sort="ordem" />"#,
    );
    let raiz = motor.evaluated("onda6_tabela").unwrap();
    match &raiz.children[0].kind {
        NodeType::TableView {
            items_var,
            columns_var,
            value_var,
            multi,
            sort_var,
            widths_var,
            header_only,
            ..
        } => {
            assert_eq!(items_var, "linhas");
            assert_eq!(columns_var, "cols");
            assert_eq!(value_var, "escolhida");
            assert_eq!(sort_var, "ordem");
            assert_eq!(widths_var, "larguras");
            assert!(multi);
            assert!(!header_only);
        }
        outro => panic!("esperava TableView, veio {outro:?}"),
    }
    match &raiz.children[1].kind {
        NodeType::TableView {
            header_only,
            widths_var,
            ..
        } => {
            assert!(header_only, "<tableheader> é a tabela sem corpo");
            assert!(
                widths_var.is_empty(),
                "sem `widths`, o cabeçalho não tem alça"
            );
        }
        outro => panic!("esperava TableView, veio {outro:?}"),
    }
}

/// Monta uma tela com `<style>` e layout próprios, semeia o contexto e avalia.
fn motor_tabela(nome: &str, estilo: &str, layout: &str, ctx: &[(&str, &str)]) -> GlacierUI {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let caminho = format!("templates/test_{nome}.xml");
    std::fs::write(
        &caminho,
        envolve(format!("<style>{estilo}</style><column>{layout}</column>")),
    )
    .unwrap();
    motor.register_component(nome, &caminho).unwrap();
    motor.navigate_to(nome);
    let _ = motor.dispatch(&EngineMessage::ContextPatch(
        ctx.iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    ));
    motor.reevaluate_all().unwrap();
    std::fs::remove_file(&caminho).ok();
    motor
}

const LINHAS_TABELA: &str = r#"[
    {"id": "a", "nome": "alfa", "n": "2", "estado": "ok"},
    {"id": "b", "nome": "beta", "n": "10", "estado": "falha"},
    {"id": "c", "nome": "gama", "n": "9", "estado": "ok"}
]"#;

/// `<tablecolumn>`: uma cabeça por coluna visível e, linha a linha na ordem do
/// `sort`, uma célula por coluna — o corpo avaliado com a linha em `@var.campo`.
#[test]
fn tablecolumn_avalia_o_corpo_por_linha_na_ordem_do_sort() {
    let mut motor = motor_tabela(
        "tabela_colunas",
        ".col_oculta { hidden: true; }",
        r#"<tableview items="linhas" sort="ordem" var="r">
               <tablecolumn key="nome" label="NOME" width="120">
                   <text content="[{r.nome}]" />
               </tablecolumn>
               <tablecolumn key="n" label="N" align="right" />
               <tablecolumn key="estado" class="col_oculta">
                   <text content="{r.estado}" />
               </tablecolumn>
               <tablecolumn label="AÇÃO">
                   <button text="Remover" on_click="rm:{r.id}" />
               </tablecolumn>
           </tableview>"#,
        &[("linhas", LINHAS_TABELA), ("ordem", "n desc")],
    );
    let tabela = &motor.evaluated("tabela_colunas").unwrap().children[0];
    assert!(matches!(tabela.kind, NodeType::TableView { .. }));

    // A coluna `estado` sai inteira (cabeça e células) pelo `hidden` da classe.
    let cabecas: Vec<(&str, &str, &str)> = tabela
        .children
        .iter()
        .filter_map(|c| match &c.kind {
            NodeType::TableColumn {
                key, label, align, ..
            } => Some((key.as_str(), label.as_str(), align.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        cabecas,
        vec![("nome", "NOME", ""), ("n", "N", "right"), ("", "AÇÃO", "")]
    );
    assert_eq!(tabela.children[0].width.as_deref(), Some("120"));

    // 3 linhas × 3 colunas visíveis, depois das 3 cabeças. Ordem numérica
    // decrescente de `n`: beta (10), gama (9), alfa (2).
    let celulas = &tabela.children[3..];
    assert_eq!(celulas.len(), 9);
    let nomes: Vec<Vec<String>> = celulas
        .chunks(3)
        .map(|linha| todos_os_textos(&linha[0]))
        .collect();
    assert_eq!(nomes, vec![vec!["[beta]"], vec!["[gama]"], vec!["[alfa]"]]);
    // Coluna sem corpo: a célula vem vazia, e o widget escreve o campo.
    assert!(celulas[1].children.is_empty());
    // A ação da linha leva a identidade dela.
    match &celulas[2].children[0].kind {
        NodeType::Button { on_click, .. } => {
            assert_eq!(on_click.as_deref(), Some("rm:b"))
        }
        outro => panic!("esperava Button, veio {outro:?}"),
    }
}

/// Os filhos que não são `<tablecolumn>` são o "sem linhas": avaliados só
/// quando a lista está vazia (ou ausente), depois das cabeças.
#[test]
fn tableview_sem_linhas_mostra_os_filhos_que_nao_sao_coluna() {
    let tabela = |linhas: &str| {
        let mut motor = motor_tabela(
            "tabela_vazia",
            "",
            r#"<tableview items="linhas" var="r">
                   <tablecolumn key="nome" />
                   <text content="nenhum item" />
               </tableview>"#,
            &[("linhas", linhas)],
        );
        motor.evaluated("tabela_vazia").unwrap().children[0].clone()
    };
    let vazia = tabela("[]");
    assert_eq!(vazia.children.len(), 2, "1 cabeça + o texto");
    assert_eq!(todos_os_textos(&vazia.children[1]), vec!["nenhum item"]);

    let cheia = tabela(LINHAS_TABELA);
    assert_eq!(
        cheia.children.len(),
        1 + 3,
        "1 cabeça + 3 células, sem o texto"
    );
    assert!(!todos_os_textos(&cheia).contains(&"nenhum item".to_string()));
}

/// `sort_key`: a coluna mostra um campo e ordena por outro — e o eval avalia
/// as células na ordem desse outro.
#[test]
fn tablecolumn_sort_key_ordena_por_outro_campo() {
    let mut motor = motor_tabela(
        "tabela_sort_key",
        "",
        r#"<tableview items="linhas" sort="ordem" var="r">
               <tablecolumn key="nome" sort_key="n">
                   <text content="{r.nome}" />
               </tablecolumn>
           </tableview>"#,
        &[("linhas", LINHAS_TABELA), ("ordem", "n asc")],
    );
    let tabela = &motor.evaluated("tabela_sort_key").unwrap().children[0];
    match &tabela.children[0].kind {
        NodeType::TableColumn { sort_key, .. } => assert_eq!(sort_key, "n"),
        outro => panic!("esperava TableColumn, veio {outro:?}"),
    }
    let nomes: Vec<String> = tabela.children[1..]
        .iter()
        .flat_map(todos_os_textos)
        .collect();
    assert_eq!(nomes, vec!["alfa", "gama", "beta"], "2 < 9 < 10, numérico");
}

/// `header_class`/`row_class` chegam ao widget já resolvidas contra as folhas,
/// com o `:hover` da linha à parte; sem nenhuma das duas, `look` é `None`.
#[test]
fn tableview_resolve_header_class_e_row_class() {
    let mut motor = motor_tabela(
        "tabela_look",
        ".cab { background: #112233; padding: 14 18; border_radius: 5; size: 11; bold: true; }
         .lin { padding: 13 18; border_color: #445566; }
         .lin:hover { background: #778899; }",
        r#"<tableview items="linhas" header_class="cab" row_class="lin">
               <tablecolumn key="nome" />
           </tableview>
           <tableview items="linhas" columns="cols" />"#,
        &[("linhas", LINHAS_TABELA)],
    );
    let raiz = motor.evaluated("tabela_look").unwrap();
    match &raiz.children[0].kind {
        NodeType::TableView {
            look: Some(look),
            row_var,
            ..
        } => {
            assert_eq!(row_var, "row", "sem `var`, a linha é `@row`");
            assert_eq!(look.header.background.as_deref(), Some("#112233"));
            assert_eq!(look.header.padding.as_deref(), Some("14 18"));
            assert_eq!(look.header.bold, Some(true));
            assert_eq!(look.row.border_color.as_deref(), Some("#445566"));
            assert_eq!(look.row_hover.background.as_deref(), Some("#778899"));
        }
        outro => panic!("esperava TableView com look, veio {outro:?}"),
    }
    match &raiz.children[1].kind {
        NodeType::TableView { look, .. } => assert!(look.is_none()),
        outro => panic!("esperava TableView, veio {outro:?}"),
    }
    assert!(
        raiz.children[1].children.is_empty(),
        "sem <tablecolumn>, nada é avaliado por linha"
    );
}

/// `<treeview>` e `<columnview>`: a mesma coleção aninhada, o caminho como
/// identidade.
#[test]
fn onda6_treeview_e_columnview() {
    let mut motor = motor_tela(
        "onda6_arvore",
        r#"<treeview items="arvore" value="no" open="abertos" indent="20" />
           <columnview items="arvore" value="caminho" column_width="200" />"#,
    );
    let raiz = motor.evaluated("onda6_arvore").unwrap();
    match &raiz.children[0].kind {
        NodeType::TreeView {
            items_var,
            value_var,
            open_var,
            indent,
            ..
        } => {
            assert_eq!((items_var.as_str(), value_var.as_str()), ("arvore", "no"));
            assert_eq!(open_var, "abertos");
            assert_eq!(*indent, 20.0);
        }
        outro => panic!("esperava TreeView, veio {outro:?}"),
    }
    match &raiz.children[1].kind {
        NodeType::ColumnView {
            value_var,
            column_width,
            ..
        } => {
            assert_eq!(value_var, "caminho");
            assert_eq!(*column_width, 200.0);
        }
        outro => panic!("esperava ColumnView, veio {outro:?}"),
    }
}

/// O arrasto da alça de coluna, do começo ao fim — a peça de motor da onda.
///
/// Três coisas, e a terceira é a que importa para o desempenho: enquanto (e só
/// enquanto) a alça está presa, o motor escuta o movimento do mouse.
#[test]
fn onda6_arrasto_de_coluna_reescreve_a_chave_de_larguras() {
    let mut motor = motor_tela(
        "onda6_arrasto",
        r#"<tableview items="linhas" columns="cols" widths="larguras" height="200" />"#,
    );
    motor.define_data("larguras", "120 fill 80");

    // Nada preso: o motor NÃO escuta o mouse. Um listener sempre ligado emite
    // uma centena de mensagens por segundo, e no iced cada mensagem é um quadro.
    assert!(!motor.precisa_do_cursor());

    // Pressionar a alça: a mensagem carrega só o que o widget sabe. O zero do
    // arrasto fica em aberto — enquanto não havia alça presa o motor não
    // escutava o mouse, então a última posição conhecida não vale nada.
    //
    // A Onda 9 generalizou esta mensagem (era `ColumnResizeStart`, com o
    // mapeamento de pixel para largura embutido no motor); as ASSERÇÕES deste
    // teste não mudaram uma linha, e é isso que ele passou a guardar além do
    // widget — ver `tests/onda9_ponteiro.rs`.
    let _ = motor.dispatch(&EngineMessage::GripStart(glacier_ui::grip::Arrasto {
        chave: "larguras".into(),
        indice: 0,
        eixo: glacier_ui::grip::Eixo::X,
        origem: None,
        origem_y: None,
        chave_y: None,
        chave_modo: None,
        valor0_y: 0.0,
        valor0: 120.0,
        alvo: glacier_ui::grip::Alvo::Trilha {
            min: 48.0,
            max: 1200.0,
        },
    }));
    assert!(
        motor.precisa_do_cursor(),
        "com a alça presa, o rastreio liga"
    );

    // O PRIMEIRO movimento só ancora: nada muda de largura ainda.
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(300.0, 40.0)));
    assert_eq!(
        motor.context().get("larguras").map(String::as_str),
        Some("120 fill 80"),
        "o primeiro movimento é o zero do arrasto, não um passo dele"
    );

    // Arrastar 40px para a direita.
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(340.0, 40.0)));
    assert_eq!(
        motor.context().get("larguras").map(String::as_str),
        Some("160 fill 80"),
        "a coluna arrastada vira FIXA; as outras ficam como estavam"
    );

    // E continua acompanhando o cursor: o zero do arrasto é o clique, não o
    // último movimento — sem isso o arrasto acumularia erro a cada quadro.
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(260.0, 40.0)));
    assert_eq!(
        motor.context().get("larguras").map(String::as_str),
        Some("80 fill 80")
    );

    // Soltar: o mesmo `DragEnd` que encerra o arrasto de uma lista reordenável
    // — só existe um botão de mouse, e só um arrasto por vez.
    let _ = motor.dispatch(&EngineMessage::DragEnd);
    assert!(
        !motor.precisa_do_cursor(),
        "soltar desliga o rastreio de novo"
    );
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(900.0, 40.0)));
    assert_eq!(
        motor.context().get("larguras").map(String::as_str),
        Some("80 fill 80"),
        "sem alça presa, mover o mouse não mexe em largura nenhuma"
    );
}

/// A largura tem piso: uma coluna de zero some da tela junto com a alça dela, e
/// não haveria como trazê-la de volta.
#[test]
fn onda6_a_coluna_arrastada_tem_piso() {
    let mut motor = motor_tela(
        "onda6_piso",
        r#"<tableview items="l" columns="c" widths="w" height="200" />"#,
    );
    motor.define_data("w", "120");
    let _ = motor.dispatch(&EngineMessage::GripStart(glacier_ui::grip::Arrasto {
        chave: "w".into(),
        indice: 0,
        eixo: glacier_ui::grip::Eixo::X,
        origem: None,
        origem_y: None,
        chave_y: None,
        chave_modo: None,
        valor0_y: 0.0,
        valor0: 120.0,
        alvo: glacier_ui::grip::Alvo::Trilha {
            min: 48.0,
            max: 1200.0,
        },
    }));
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(400.0, 10.0)));
    let _ = motor.dispatch(&EngineMessage::CursorMoved(iced::Point::new(0.0, 10.0)));
    assert_eq!(motor.context().get("w").map(String::as_str), Some("48"));
}

// ─────────────────────────────────────────────────────────────────────────────
// Onda 7 — o canvas, os medidores e os gráficos
// ─────────────────────────────────────────────────────────────────────────────

/// `<dial>`: as props, e o `step` que sobrevive à avaliação.
#[test]
fn onda7_dial_props() {
    let mut motor = motor_tela(
        "onda7_dial",
        r#"<dial value="volume" min="0" max="11" step="0.5" notches="11" show_value="true" />"#,
    );
    match &motor.evaluated("onda7_dial").unwrap().children[0].kind {
        NodeType::Dial {
            value_var,
            min,
            max,
            step,
            notches,
            show_value,
            readonly,
            ..
        } => {
            assert_eq!(value_var, "volume");
            assert_eq!((*min, *max, *step), (0.0, 11.0, 0.5));
            assert_eq!(*notches, 11);
            assert!(*show_value);
            assert!(!*readonly, "editável é o default de um knob");
        }
        outro => panic!("esperava Dial, veio {outro:?}"),
    }
}

/// O `<dial>` sem `onChange` **grava a chave sozinho** — o contrato de sempre.
/// Aqui isso é verificado pela mensagem que o widget publica, que é a mesma que
/// o `<rating>` publica: um `ContextPatch` na chave nomeada.
#[test]
fn onda7_dial_grava_a_chave_sem_on_change() {
    let mut motor = motor_tela("onda7_dial_grava", r#"<dial value="volume" max="10" />"#);
    motor.define_data("volume", "3");
    let _ = motor.dispatch(&EngineMessage::ContextPatch(vec![(
        "volume".into(),
        "7".into(),
    )]));
    assert_eq!(motor.context().get("volume").map(String::as_str), Some("7"));
}

/// `<gauge>`: o número no meio é o default (ao contrário do `<dial>`), e
/// `bands` NÃO passa pelo interpolador — um JSON tem `{}` dentro.
#[test]
fn onda7_gauge_props_e_bands_cru() {
    let bands = r##"[{"to":60,"color":"#A6E3A1"},{"to":100,"color":"#F38BA8"}]"##;
    let mut motor = motor_tela(
        "onda7_gauge",
        &format!(r#"<gauge value="cpu" max="100" unit="%" label="CPU" bands='{bands}' />"#),
    );
    match &motor.evaluated("onda7_gauge").unwrap().children[0].kind {
        NodeType::Gauge {
            value_var,
            max,
            unit,
            label,
            bands: b,
            show_value,
            ..
        } => {
            assert_eq!(value_var, "cpu");
            assert_eq!(*max, 100.0);
            assert_eq!((unit.as_str(), label.as_str()), ("%", "CPU"));
            assert_eq!(b, bands, "o JSON chega inteiro, sem interpolação");
            assert!(*show_value, "um medidor existe para ser lido");
        }
        outro => panic!("esperava Gauge, veio {outro:?}"),
    }
}

/// `<lcdnumber>`: o valor é lido como TEXTO, então um relógio passa inteiro.
#[test]
fn onda7_lcd_props() {
    let mut motor = motor_tela(
        "onda7_lcd",
        r#"<lcdnumber value="relogio" digits="5" size="40" pad="true" />"#,
    );
    motor.define_data("relogio", "12:34");
    match &motor.evaluated("onda7_lcd").unwrap().children[0].kind {
        NodeType::LcdNumber {
            value_var,
            digits,
            size,
            pad_zeros,
            ghost,
            ..
        } => {
            assert_eq!(value_var, "relogio");
            assert_eq!((*digits, *size), (5, 40.0));
            assert!(*pad_zeros);
            assert!(*ghost, "os segmentos apagados aparecem por default");
        }
        outro => panic!("esperava LcdNumber, veio {outro:?}"),
    }
}

/// `<sparkline>` é `<linechart>` sem moldura — a MESMA `NodeType`, outros
/// defaults. É a economia de uma tag no motor.
#[test]
fn onda7_sparkline_e_linechart_sem_moldura() {
    let mut motor = motor_tela(
        "onda7_spark",
        r#"<column>
             <linechart items="vendas" />
             <sparkline items="vendas" />
           </column>"#,
    );
    let tela = motor.evaluated("onda7_spark").unwrap();
    let col = &tela.children[0];

    match (&col.children[0].kind, &col.children[1].kind) {
        (
            NodeType::LineChart {
                axes: eixos_grande,
                grid: grade_grande,
                ..
            },
            NodeType::LineChart {
                axes: eixos_mini,
                grid: grade_mini,
                ..
            },
        ) => {
            assert!(*eixos_grande && *grade_grande, "o linechart tem moldura");
            assert!(!*eixos_mini && !*grade_mini, "o sparkline não tem");
        }
        (a, b) => panic!("esperava dois LineChart, veio {a:?} / {b:?}"),
    }
}

/// `min`/`max` de gráfico são `String` porque vazio significa **automático** —
/// e porque precisam interpolar.
#[test]
fn onda7_limites_de_grafico_interpolam() {
    let mut motor = motor_tela(
        "onda7_lim",
        r#"<barchart items="vendas" min="0" max="{teto}" />"#,
    );
    motor.define_data("teto", "500");
    match &motor.evaluated("onda7_lim").unwrap().children[0].kind {
        NodeType::BarChart { min, max, .. } => {
            assert_eq!(min, "0");
            assert_eq!(max, "500", "`max=\"{{teto}}\"` resolve na avaliação");
        }
        outro => panic!("esperava BarChart, veio {outro:?}"),
    }
}

/// `<donut>` é `<piechart>` com o buraco já aberto — o mesmo atalho de
/// `<popup>` para `<popover placement="center">`.
#[test]
fn onda7_donut_e_piechart_com_buraco() {
    let mut motor = motor_tela(
        "onda7_pie",
        r#"<column>
             <piechart items="fatias" />
             <donut items="fatias" />
           </column>"#,
    );
    let tela = motor.evaluated("onda7_pie").unwrap();
    let col = &tela.children[0];
    match (&col.children[0].kind, &col.children[1].kind) {
        (
            NodeType::PieChart { donut: pizza, .. },
            NodeType::PieChart {
                donut: rosquinha, ..
            },
        ) => {
            assert_eq!(*pizza, 0.0);
            assert!(*rosquinha > 0.0);
        }
        (a, b) => panic!("esperava dois PieChart, veio {a:?} / {b:?}"),
    }
}

/// A lição que um teste desta onda ensinou: um substantivo comum **não** pode
/// virar tag. `<linha>` foi registrado como apelido do `<linechart>` na
/// primeira versão e roubou o nome de todo componente chamado `Linha` — o
/// parser mapeia a tag antes de procurar componentes.
#[test]
fn onda7_nao_rouba_nome_de_componente_comum() {
    let mut motor = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let tpl = "templates/test_onda7_nomes.xml";
    std::fs::write(
        tpl,
        r#"<screen title="Nomes">
            <resources>
                <component name="Linha">
                    <props><prop name="nome" /></props>
                    <row><text content="{nome}" /></row>
                </component>
                <component name="Display">
                    <props><prop name="nome" /></props>
                    <row><text content="{nome}" /></row>
                </component>
            </resources>
            <column>
                <Linha nome="sou-componente" />
                <Display nome="tambem-sou" />
            </column>
        </screen>"#,
    )
    .unwrap();
    motor.register_component("onda7_nomes", tpl).unwrap();
    motor.set_initial_screen("onda7_nomes");
    assert_eq!(
        all_texts(motor.evaluated("onda7_nomes").unwrap()),
        vec!["sou-componente".to_string(), "tambem-sou".to_string()]
    );
    std::fs::remove_file(tpl).ok();
}

/// Tela com comportamento que embute um componente SÓ de template (sem
/// comportamento registrado) trazendo um `<form>` com `rules`.
struct TelaComFormImportado;
impl Component for TelaComFormImportado {
    fn name(&self) -> &str {
        "tela_form"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
column {
  include(src = filho_form)
}
"##
            .into(),
        )
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    fn on_form_submit(&mut self, _a: &str, ctx: &mut Context) {
        ctx.set("done", "yes");
    }
    fn on_form_validation_error(&mut self, _a: &str, errors_json: &str, ctx: &mut Context) {
        ctx.set("errs", errors_json);
    }
}

/// Um `<form>` com `rules` dentro de um componente importado (sem
/// comportamento próprio) tem o dono `filho_form` no scope. O submit tem de cair
/// na tela dona, como a ação sem regras já faz (`route_to_owner`) — antes era
/// descartado em silêncio e o botão "não fazia nada".
#[test]
fn validated_form_in_imported_component_reaches_the_screen() {
    let mut m = GlacierUI::new();
    std::fs::create_dir_all("templates").ok();
    let path = "templates/test_filho_form.xml";
    std::fs::write(
        path,
        envolve(
            r#"<form name="cad" on_submit="salvar" on_validation_error="apontar">
                <input form_control="nome" rules="required" />
                <button type="submit" text="ok" />
            </form>"#,
        ),
    )
    .unwrap();
    m.register_component("filho_form", path).unwrap();
    m.register(Box::new(TelaComFormImportado)).unwrap();
    m.set_initial_screen("tela_form");

    let arvore = m.evaluated("tela_form").expect("avaliar a tela").clone();
    let no = no_do_form(&arvore).expect("o <form> hidratado na árvore avaliada");
    let msg = |m: &mut GlacierUI| {
        let _ = m.dispatch(&EngineMessage::UiSubmit {
            action: no.form_submit_action().unwrap_or_default().to_string(),
            error_action: no.form_error_action().unwrap_or_default().to_string(),
            error_prefix: "erro_".into(),
            scope: no.form_scope().unwrap_or_default().to_string(),
            next_focus: None,
        });
    };

    msg(&mut m);
    assert!(
        m.get_data("errs").is_some(),
        "campo vazio: on_validation_error deveria rodar (scope {:?})",
        no.form_scope()
    );
    assert_eq!(m.get_data("done"), None);

    m.define_data("nome", "Ana");
    msg(&mut m);
    assert_eq!(m.get_data("done").map(String::as_str), Some("yes"));

    std::fs::remove_file(path).ok();
}

/// O exemplo dos seletores compostos (`examples/*/seletores_luau`), olhando a
/// ÁRVORE AVALIADA: cada estilo do teste vem de um seletor que só casa pelo
/// lugar do nó (`row.servico.parado > text.nome`, `.compacta .lista >
/// row.servico`, `.legenda > text`). Se o rastreio de ancestrais quebrar, o
/// exemplo continua parseando e abrindo — só que sem estilo nenhum —, e é isso
/// que este teste pega. As duas sintaxes, porque o `.gss` é o mesmo e o markup
/// não.
#[test]
fn exemplo_seletores_estiliza_pelo_lugar_na_arvore() {
    use glacier_ui::EngineMessage;

    /// `(cor, negrito)` do texto na posição `i` de `linha`.
    fn texto(linha: &UiNode, i: usize) -> (Option<String>, bool) {
        match &linha.children[i].kind {
            NodeType::Text { color, bold, .. } => (color.clone(), *bold),
            outro => panic!("esperava text, veio {outro:?}"),
        }
    }

    for (nome, arquivo) in [("seletores_gv", "examples/seletores_luau/app.gv")] {
        let mut motor = GlacierUI::new();
        motor.register_component(nome, arquivo).expect(arquivo);
        motor.set_initial_screen(nome);

        let tela = motor.evaluated(nome).unwrap().clone();
        let [cabecalho, _barra, lista, legenda] = &tela.children[..] else {
            panic!(
                "{arquivo}: a raiz deveria ter 4 filhos, tem {}",
                tela.children.len()
            );
        };

        // composto + filho: `.cabecalho > text.titulo`
        match &cabecalho.children[0].kind {
            NodeType::Text { size, bold, .. } => {
                assert_eq!((*size, *bold), (Some(22.0), true), "{arquivo}: título")
            }
            outro => panic!("{outro:?}"),
        }

        // classe vinda do dado: `api` está ativo, `cache` parado.
        assert_eq!(lista.children.len(), 5, "{arquivo}: cinco serviços");
        let (api, cache) = (&lista.children[0], &lista.children[2]);
        assert_eq!(
            texto(api, 0),
            (Some("#CDD6F4".into()), true),
            "{arquivo}: nome ativo"
        );
        assert_eq!(
            texto(api, 1).0.as_deref(),
            Some("#A6E3A1"),
            "{arquivo}: estado ativo"
        );
        assert_eq!(
            texto(cache, 0),
            (Some("#6C7086".into()), false),
            "{arquivo}: nome parado"
        );
        assert_eq!(
            texto(cache, 1).0.as_deref(),
            Some("#F38BA8"),
            "{arquivo}: estado parado"
        );
        assert_eq!(
            api.padding.as_deref(),
            Some("12 16"),
            "{arquivo}: linha confortável"
        );

        // filho x descendente na legenda
        match &legenda.children[0].kind {
            NodeType::Text { color, size, .. } => {
                assert_eq!((color.as_deref(), *size), (Some("#A6ADC8"), Some(12.0)))
            }
            outro => panic!("{outro:?}"),
        }
        assert_eq!(texto(&legenda.children[2], 0).0.as_deref(), Some("#89B4FA"));

        // classe dinâmica no ancestral: a lista (itens em cache) reestiliza.
        let _ = motor.dispatch(&EngineMessage::UiClick("densidade".into()));
        let _ = motor.dispatch(&EngineMessage::UiClick("alternar:cache".into()));
        let tela = motor.evaluated(nome).unwrap();
        let lista = &tela.children[2];
        assert_eq!(lista.spacing, Some(2.0), "{arquivo}: lista compacta");
        for linha in lista.children.iter() {
            assert_eq!(
                linha.padding.as_deref(),
                Some("4 10"),
                "{arquivo}: linha compacta"
            );
        }
        assert_eq!(
            texto(&lista.children[2], 0),
            (Some("#CDD6F4".into()), true),
            "{arquivo}: `cache` religado perde o estilo de parado"
        );
    }
}

// ── `<link rel="style">`: estilos declarados pelo app ──────────────────────

#[test]
fn link_rel_style_registra_e_set_style_troca() {
    std::fs::create_dir_all("templates").ok();
    let claro = "templates/test_estilo_claro.gss";
    let escuro = "templates/test_estilo_escuro.gss";
    std::fs::write(
        claro,
        ":root { --background: #EFEFEF; --text: #202020; --primary: #308CC6; \
         --success: #2D7D46; --danger: #B4443C; --surface: #FFFFFF; }",
    )
    .unwrap();
    std::fs::write(
        escuro,
        ":root { --background: #1E1F22; --text: #DFE1E5; --primary: #3574F0; \
         --success: #5FB865; --danger: #E06C75; --surface: #2B2D30; }",
    )
    .unwrap();
    let tpl = "templates/test_estilo.xml";
    std::fs::write(
        tpl,
        envolve(
            r##"
        <link rel="style" as="qt-claro" href="templates/test_estilo_claro.gss" />
        <link rel="style" as="qt-escuro" href="templates/test_estilo_escuro.gss" />
        <script>
          function init() set_style("qt-escuro") end
          function clarear() set_style("qt-claro") end
        </script>
        <text content="x" />
        "##,
        ),
    )
    .unwrap();

    let mut motor = GlacierUI::new();
    motor.register_component("estilos", tpl).unwrap();
    motor.set_initial_screen("estilos");
    let estilo = |m: &GlacierUI| m.get_data(glacier_ui::style::CONTEXT_KEY).cloned();

    // `set_style` no `init` já vale antes do primeiro quadro.
    assert_eq!(estilo(&motor).as_deref(), Some("qt-escuro"));
    let bg = motor.theme().palette().background;
    assert!((bg.r - 0x1E as f32 / 255.0).abs() < 1e-6, "fundo do escuro");

    // De um handler Luau.
    let _ = motor.dispatch(&EngineMessage::UiClick("clarear".into()));
    assert_eq!(estilo(&motor).as_deref(), Some("qt-claro"));
    let bg = motor.theme().palette().background;
    assert!((bg.r - 0xEF as f32 / 255.0).abs() < 1e-6, "fundo do claro");

    // A ação builtin acha o estilo do app, e um builtin continua valendo.
    let _ = motor.dispatch(&EngineMessage::UiClick("style:qt-escuro".into()));
    assert_eq!(estilo(&motor).as_deref(), Some("qt-escuro"));
    let _ = motor.dispatch(&EngineMessage::UiClick("style:fusion".into()));
    assert_eq!(estilo(&motor).as_deref(), Some("fusion"));

    for f in [claro, escuro, tpl] {
        std::fs::remove_file(f).ok();
    }
}

#[test]
fn link_rel_style_sem_paleta_e_erro() {
    std::fs::create_dir_all("templates").ok();
    let gss = "templates/test_estilo_incompleto.gss";
    std::fs::write(gss, ":root { --background: #EFEFEF; --text: #202020; }").unwrap();
    let tpl = "templates/test_estilo_incompleto.xml";
    std::fs::write(
        tpl,
        envolve(
            r##"
        <link rel="style" as="x" href="templates/test_estilo_incompleto.gss" />
        <text content="x" />
        "##,
        ),
    )
    .unwrap();
    let mut motor = GlacierUI::new();
    let erro = motor
        .register_component("incompleto", tpl)
        .unwrap_err()
        .to_string();
    assert!(erro.contains("--primary"), "{erro}");
    std::fs::remove_file(gss).ok();
    std::fs::remove_file(tpl).ok();
}

// ---------------------------------------------------------------------------
// Fase gpui-kit (0.161): `alert`, `kbd`, `descriptionlist`, `command` e a
// condição `matches=`. Todos olham a ÁRVORE AVALIADA — o ramo existe, o texto
// é o que devia, a ação é a string que o motor despacha.
// ---------------------------------------------------------------------------

/// Registra `gv` (o corpo de um `component { … }`) como a tela `nome` e devolve
/// a árvore avaliada.
fn tela_gpui(motor: &mut GlacierUI, nome: &str, gv: &str) -> UiNode {
    std::fs::create_dir_all("templates").ok();
    let caminho = format!("templates/test_gpui_{nome}.gv");
    std::fs::write(&caminho, format!("component {{\n{gv}\n}}\n")).unwrap();
    motor.register_component(nome, &caminho).unwrap();
    let ev = motor.evaluated(nome).unwrap().clone();
    std::fs::remove_file(&caminho).ok();
    ev
}

fn texto_de(n: &UiNode) -> &str {
    match &n.kind {
        NodeType::Text { content, .. } => content,
        outro => panic!("esperava Text, veio {outro:?}"),
    }
}

fn clique_de(n: &UiNode) -> String {
    match &n.kind {
        NodeType::Button { on_click, .. } => on_click.clone().expect("botão sem ação"),
        outro => panic!("esperava Button, veio {outro:?}"),
    }
}

#[test]
fn test_gpui_kbd_texto_posicional() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(&mut motor, "t_kbd", r#"row { kbd("Ctrl+K") }"#);
    // row > container (a tampinha) > text
    let tampa = &ev.children[0];
    assert_eq!(tampa.kind, NodeType::Container);
    assert_eq!(texto_de(&tampa.children[0]), "Ctrl+K");
}

#[test]
fn test_gpui_alert_variante_titulo_e_fechar() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_alert",
        r#"alert("Backup atrasado", variant = warning, description = "Há 3 dias.", on_close = fechar())"#,
    );
    assert_eq!(ev.kind, NodeType::Row);
    assert_eq!(texto_de(&ev.children[0]), "⚠", "o glifo vem da variante");
    let corpo = &ev.children[1];
    assert_eq!(
        texto_de(&corpo.children[0]),
        "Backup atrasado",
        "o texto sem nome é o título"
    );
    assert_eq!(texto_de(&corpo.children[1]), "Há 3 dias.");
    // O "×" é da TELA: `app:` tira o prefixo de dono.
    assert_eq!(clique_de(&ev.children[2]), "fechar");
}

#[test]
fn test_gpui_alert_sem_on_close_sem_x_e_icon_none() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_alert2",
        r#"alert(title = "Só título", icon = none)"#,
    );
    assert_eq!(
        ev.children.len(),
        1,
        "sem ícone e sem ×, só a coluna de texto"
    );
    assert_eq!(texto_de(&ev.children[0].children[0]), "Só título");

    let ev = tela_gpui(&mut motor, "t_alert3", r#"alert(title = "Info")"#);
    assert_eq!(texto_de(&ev.children[0]), "ℹ", "info é a variante default");
}

#[test]
fn test_gpui_descriptionlist_pares_e_valor_vazio() {
    let mut motor = GlacierUI::new();
    motor.define_data(
        "det",
        r#"[{"label":"Imagem","value":"nginx"},{"label":"Porta"},{"label":"Vazio","value":""}]"#,
    );
    let ev = tela_gpui(&mut motor, "t_dl", r#"descriptionlist(::items = @det)"#);
    assert_eq!(ev.children.len(), 3, "uma linha por par");
    let linha = &ev.children[0];
    assert_eq!(linha.kind, NodeType::Row);
    assert_eq!(texto_de(&linha.children[0]), "Imagem");
    assert_eq!(
        linha.children[0].width.as_deref(),
        Some("140"),
        "rótulo com largura fixa"
    );
    assert_eq!(texto_de(&linha.children[1]), "nginx");
    assert_eq!(texto_de(&ev.children[1].children[1]), "—", "valor ausente");
    assert_eq!(texto_de(&ev.children[2].children[1]), "—", "valor vazio");

    let ev = tela_gpui(
        &mut motor,
        "t_dlv",
        r#"descriptionlist(::items = @det, layout = vertical)"#,
    );
    assert_eq!(
        ev.children[0].kind,
        NodeType::Column,
        "vertical: rótulo em cima"
    );
}

#[test]
fn test_gpui_command_filtra_escreve_a_chave_e_delega() {
    use glacier_ui::EngineMessage;

    let mut motor = GlacierUI::new();
    motor.define_data(
        "cmds",
        r#"[{"id":"novo","label":"Nova janela","shortcut":"Ctrl+N"},
            {"id":"abrir","label":"Abrir pasta","hint":"do disco"},
            {"id":"tema","label":"Alternar tema","keywords":"escuro claro"}]"#,
    );
    motor.define_data("busca", "");
    let ev = tela_gpui(
        &mut motor,
        "t_cmd",
        r#"command(::items = @cmds, ::value = @busca, filter = @busca, on_select = executar())"#,
    );
    let campo = &ev.children[0];
    let on_change = match &campo.kind {
        NodeType::TextInput {
            value_var,
            on_change,
            ..
        } => {
            assert_eq!(value_var, "busca", "value é o NOME da chave");
            on_change.clone()
        }
        outro => panic!("esperava o campo, veio {outro:?}"),
    };
    let lista = |ev: &UiNode| ev.children[1].children[0].children.clone();
    assert_eq!(lista(&ev).len(), 3, "busca vazia mostra tudo");
    assert_eq!(
        clique_de(&lista(&ev)[0]),
        "executar:novo",
        "a escolha vai para a tela com o id"
    );
    // O atalho sai num `kbd` (container > text) à direita.
    let linha = &lista(&ev)[0].children[0];
    assert_eq!(
        texto_de(&linha.children.last().unwrap().children[0]),
        "Ctrl+N"
    );

    // Digitar grava a chave sozinho (o `update` do widget) e refiltra:
    // palavras em qualquer ordem, sem caixa.
    let _ = motor.dispatch(&EngineMessage::UiInputChanged {
        action: on_change,
        value: "JAN nova".into(),
    });
    assert_eq!(
        motor.context().get("busca").map(String::as_str),
        Some("JAN nova")
    );
    let ev = motor.evaluated("t_cmd").unwrap().clone();
    assert_eq!(lista(&ev).len(), 1);
    assert_eq!(clique_de(&lista(&ev)[0]), "executar:novo");

    // `keywords` entra na busca sem aparecer.
    motor.define_data("busca", "escuro");
    let _ = motor.reevaluate_all();
    let ev = motor.evaluated("t_cmd").unwrap().clone();
    assert_eq!(lista(&ev).len(), 1);
    assert_eq!(clique_de(&lista(&ev)[0]), "executar:tema");
}

#[test]
fn test_condicao_matches_busca_por_palavras() {
    let mut motor = GlacierUI::new();
    motor.define_data(
        "nomes",
        r#"[{"n":"Servidor de borda"},{"n":"Fila"},{"n":"Borda fria"}]"#,
    );
    motor.define_data("q", "BORDA");
    let ev = tela_gpui(
        &mut motor,
        "t_matches",
        r#"column {
  each @nomes as x {
    text("{x.n}", if = @x.n, matches = @q)
  }
}"#,
    );
    let achados: Vec<&str> = ev.children.iter().map(texto_de).collect();
    assert_eq!(achados, ["Servidor de borda", "Borda fria"]);
}

// --- `field` (0.162): a casca do campo de formulário -----------------------

#[test]
fn test_gpui_field_rotulo_obrigatorio_ajuda_e_erro() {
    let mut motor = GlacierUI::new();
    motor.define_data("erro_nome", "");
    let gv = r#"form(on_submit = salvar()) {
  field(label = Nome, required = true, description = "como aparece na lista", error = @erro_nome) {
    input(form_control = nome, rules = required)
  }
}"#;
    let ev = tela_gpui(&mut motor, "t_field", gv);
    let campo = &ev.children[0];
    // rótulo (com *) > controle > ajuda
    let rotulo = &campo.children[0];
    assert_eq!(rotulo.kind, NodeType::Row);
    assert_eq!(texto_de(&rotulo.children[0]), "Nome");
    assert_eq!(
        texto_de(&rotulo.children[1]),
        "*",
        "required desenha a marca"
    );
    assert!(
        matches!(&campo.children[1].kind, NodeType::TextInput { value_var, .. } if value_var == "nome"),
        "o controle do slot, ligado ao form_control: {:?}",
        campo.children[1].kind
    );
    assert_eq!(texto_de(&campo.children[2]), "como aparece na lista");
    assert_eq!(campo.children.len(), 3);

    // O motor publicou o erro do campo: ele toma o lugar da ajuda.
    motor.define_data("erro_nome", "informe um nome");
    let _ = motor.reevaluate_all();
    let ev = motor.evaluated("t_field").unwrap().clone();
    let campo = &ev.children[0];
    assert_eq!(texto_de(&campo.children[2]), "informe um nome");
    assert_eq!(campo.children.len(), 3, "erro NO LUGAR da ajuda, não junto");
}

#[test]
fn test_gpui_field_sem_rotulo_e_rotulo_ao_lado() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_field_nu",
        r#"field { input(form_control = x) }"#,
    );
    assert_eq!(ev.children.len(), 1, "sem label nem ajuda, só o controle");

    let ev = tela_gpui(
        &mut motor,
        "t_field_left",
        r#"field(label = Porta, label_position = left) { input(form_control = porta) }"#,
    );
    let linha = &ev.children[0];
    assert_eq!(linha.kind, NodeType::Row);
    assert_eq!(
        linha.children[0].width.as_deref(),
        Some("140"),
        "coluna do rótulo"
    );
    assert_eq!(texto_de(&linha.children[0].children[0]), "Porta");
}

#[test]
fn test_gpui_field_slot_aside_ao_lado_do_rotulo() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_field_aside",
        r#"field(label = Token) {
  template(slot = aside) { text("seguro") }
  input(form_control = token)
}"#,
    );
    let rotulo = &ev.children[0];
    assert_eq!(texto_de(&rotulo.children[0]), "Token");
    assert_eq!(texto_de(rotulo.children.last().unwrap()), "seguro");
    assert!(matches!(ev.children[1].kind, NodeType::TextInput { .. }));
}

// --- `dropdownbutton` e `inputgroup` (0.163) --------------------------------

#[test]
fn test_gpui_dropdownbutton_split_e_menu_inteiro() {
    let mut motor = GlacierUI::new();
    motor.define_data(
        "acoes",
        r#"[{"label":"Deploy sem cache","action":"deploy_limpo"}]"#,
    );
    let ev = tela_gpui(
        &mut motor,
        "t_dd_split",
        r#"dropdownbutton(label = Deploy, on_click = deploy(), ::items = @acoes) {
  menuitem(label = Reverter, on_click = reverter())
}"#,
    );
    // UM menu, que se desenha como split button: a ação principal é da tela
    // (sem o prefixo do widget), e as duas metades saem do mesmo render.
    assert_eq!(ev.children.len(), 1);
    match &ev.children[0].kind {
        NodeType::Menu {
            label,
            items,
            variant,
            on_click,
            ..
        } => {
            assert_eq!(label, "Deploy");
            assert_eq!(on_click.as_deref(), Some("deploy"));
            assert_eq!(items.as_deref(), Some("acoes"), "items é o NOME da chave");
            assert_eq!(variant.as_deref(), Some("primary"));
        }
        outro => panic!("esperava o menu, veio {outro:?}"),
    }
    // o menuitem do slot é da tela: a ação sai sem o prefixo do widget
    match &ev.children[0].children[0].kind {
        NodeType::MenuItem { on_click, .. } => assert_eq!(on_click.as_deref(), Some("reverter")),
        outro => panic!("esperava o menuitem, veio {outro:?}"),
    }

    let ev = tela_gpui(
        &mut motor,
        "t_dd_menu",
        r#"dropdownbutton(label = Exportar, variant = flat)"#,
    );
    assert_eq!(
        ev.children.len(),
        1,
        "sem on_click, o botão inteiro é o menu"
    );
    match &ev.children[0].kind {
        NodeType::Menu {
            label,
            variant,
            on_click,
            ..
        } => {
            assert_eq!(label, "Exportar ▾");
            assert_eq!(variant.as_deref(), Some("flat"));
            assert_eq!(*on_click, None, "sem on_click, não há split");
        }
        outro => panic!("esperava o menu, veio {outro:?}"),
    }
}

#[test]
fn test_gpui_inputgroup_acessorios_e_campo_sem_borda() {
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_ig",
        r#"inputgroup(prefix = "R$", suffix = ",00") { input(form_control = preco) }"#,
    );
    assert_eq!(ev.kind, NodeType::Row);
    assert_eq!(ev.border_width, Some(1.0), "a moldura é do grupo");
    assert_eq!(ev.children.len(), 3);
    assert_eq!(texto_de(&ev.children[0].children[0]), "R$");
    assert_eq!(texto_de(&ev.children[2].children[0]), ",00");
    let campo = &ev.children[1];
    assert!(matches!(campo.kind, NodeType::TextInput { .. }));
    assert_eq!(
        campo.border_width,
        Some(0.0),
        "o campo de dentro perde a borda própria"
    );

    // O slot nomeado vence a prop de mesmo nome.
    let ev = tela_gpui(
        &mut motor,
        "t_ig_slot",
        r#"inputgroup(suffix = "x") {
  input(form_control = dominio)
  template(slot = suffix) { text("✓") }
}"#,
    );
    assert_eq!(ev.children.len(), 2);
    assert_eq!(texto_de(&ev.children[1].children[0]), "✓");

    // `action`: o botão COLADO — sem container em volta, altura do campo e
    // cantos retos do lado do campo; a ação é da tela (builtin passa intacto).
    let ev = tela_gpui(
        &mut motor,
        "t_ig_action",
        r#"inputgroup(action = Copiar, on_action = "clipboard:dominio", suffix = "ignorado") {
  input(form_control = dominio)
}"#,
    );
    assert_eq!(ev.children.len(), 2, "action ocupa o lugar do suffix");
    let botao = &ev.children[1];
    assert_eq!(clique_de(botao), "clipboard:dominio");
    assert_eq!(
        botao.height, None,
        "altura natural (casa com a do campo), não `fill`"
    );
    assert_eq!(botao.padding.as_deref(), Some("5 14"));
    assert_eq!(botao.border_radius_corners(), Some([0.0, 5.0, 5.0, 0.0]));
}

#[test]
fn test_border_radius_por_canto() {
    use glacier_ui::stylesheet::parse_raio_cantos;
    assert_eq!(parse_raio_cantos("6"), Some((6.0, None)));
    assert_eq!(
        parse_raio_cantos("6 0"),
        Some((6.0, Some([6.0, 0.0, 6.0, 0.0])))
    );
    assert_eq!(
        parse_raio_cantos("0 6 6 0"),
        Some((0.0, Some([0.0, 6.0, 6.0, 0.0])))
    );
    assert_eq!(
        parse_raio_cantos("1 2 3"),
        None,
        "três valores não é forma aceita"
    );

    // pela classe do .gss também
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_raio",
        r#"resources {
  style {
    .esq { border_radius: 6 0 0 6; }
  }
}
column {
  button("a", class = esq)
  button("b", border_radius = 4)
}"#,
    );
    let botoes: Vec<&UiNode> = ev
        .children
        .iter()
        .filter(|n| matches!(n.kind, NodeType::Button { .. }))
        .collect();
    assert_eq!(
        botoes[0].border_radius_corners(),
        Some([6.0, 0.0, 0.0, 6.0])
    );
    assert_eq!(
        botoes[1].border_radius_corners(),
        None,
        "raio único = sem cantos"
    );
}

// --- `otpinput` e `tooltip_delay` (0.164) -----------------------------------

#[test]
fn test_gpui_otpinput_no_e_logica_de_digitar_e_colar() {
    use glacier_ui::otp::{Modo, acrescenta, filtra};

    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_otp",
        r#"column { otpinput(::value = @codigo, length = 4, mode = alnum, secure = true, on_complete = verificar()) }"#,
    );
    match &ev.children[0].kind {
        NodeType::OtpInput {
            value_var,
            length,
            mode,
            secure,
            on_complete,
            on_change,
            ..
        } => {
            assert_eq!(value_var, "codigo", "value é o NOME da chave");
            assert_eq!(length, "4");
            assert_eq!(mode, "alnum");
            assert!(*secure);
            assert_eq!(on_complete, "verificar");
            assert!(
                on_change.is_empty(),
                "sem on_change, o widget grava a chave"
            );
        }
        outro => panic!("esperava o otpinput, veio {outro:?}"),
    }

    // colar: separadores somem, corta no comprimento, alnum vira maiúscula
    assert_eq!(filtra("123 456", Modo::Digitos, 6), "123456");
    assert_eq!(filtra("12-34-56-78", Modo::Digitos, 6), "123456");
    assert_eq!(filtra("a7k-2q9", Modo::Alfanumerico, 6), "A7K2Q9");
    // digitar: acrescenta até encher; recusa o que o modo não aceita
    assert_eq!(
        acrescenta("12", "3", Modo::Digitos, 4).as_deref(),
        Some("123")
    );
    assert_eq!(acrescenta("1234", "5", Modo::Digitos, 4), None);
    assert_eq!(acrescenta("12", "x", Modo::Digitos, 4), None);
}

#[test]
fn test_tooltip_delay_unidades() {
    use glacier_ui::widget::parse_duracao;
    use std::time::Duration;

    assert_eq!(parse_duracao("3s"), Some(Duration::from_secs(3)));
    assert_eq!(parse_duracao("1.5s"), Some(Duration::from_millis(1500)));
    assert_eq!(parse_duracao("600ms"), Some(Duration::from_millis(600)));
    assert_eq!(
        parse_duracao("600"),
        Some(Duration::from_millis(600)),
        "número puro = ms"
    );
    assert_eq!(parse_duracao(" 2 S "), Some(Duration::from_secs(2)));
    assert_eq!(parse_duracao("-1s"), None);
    assert_eq!(parse_duracao("3min"), None);

    let mut motor = GlacierUI::new();
    motor.define_data("atraso", "800ms");
    let ev = tela_gpui(
        &mut motor,
        "t_tip",
        r#"column { button("?", tooltip = "ajuda", tooltip_delay = "{atraso}") }"#,
    );
    assert_eq!(ev.children[0].tooltip_delay(), Some("800ms"), "interpola");
}

// --- 0.165: o que a migração do rustploy pediu -------------------------------

#[test]
fn test_textinput_readonly_e_menu_disabled_por_chave() {
    let mut motor = GlacierUI::new();
    motor.define_value("ocupado", true);
    let ev = tela_gpui(
        &mut motor,
        "t_ro",
        r#"column {
  input(::value = @url, readonly = true)
  input(::value = @nome)
  dropdownbutton(label = Deploy, on_click = deploy(), disabled = @ocupado, tooltip = "faz o deploy") {
    menuitem(label = Reload, on_click = reload(), disabled = @ocupado)
    menuitem(label = Export, on_click = export())
  }
}"#,
    );
    assert!(matches!(
        ev.children[0].kind,
        NodeType::TextInput { readonly: true, .. }
    ));
    assert!(matches!(
        ev.children[1].kind,
        NodeType::TextInput {
            readonly: false,
            ..
        }
    ));

    // o menu do dropdownbutton: desligado pela chave, e com o tooltip repassado
    let menu = &ev.children[2].children[0];
    assert!(matches!(menu.kind, NodeType::Menu { .. }));
    assert_eq!(menu.disabled, Some(true), "disabled = @ocupado interpola");
    assert_eq!(menu.tooltip(), Some("faz o deploy"));
    // o item com `disabled = @ocupado` também
    assert_eq!(menu.children[0].disabled, Some(true));
    assert_ne!(menu.children[1].disabled, Some(true));

    motor.define_value("ocupado", false);
    let _ = motor.reevaluate_all();
    let ev = motor.evaluated("t_ro").unwrap().clone();
    assert_eq!(ev.children[2].children[0].disabled, Some(false));
}

// --- ação de widget DENTRO de um componente (0.185.1) -----------------------
//
// `dropdownbutton`, `inputgroup`, `toolbutton`… repassam a ação de quem os usa
// com `app:{on_click}`, que tira o dono do widget. Até a 0.185.0 isso também
// tirava o dono de QUEM ESCREVEU a ação: usado dentro de um componente com
// script/ViewModel, o clique do botão principal ia para a tela de fora, que não
// conhece a ação, e nada acontecia — enquanto o `menuitem` do slot (avaliado no
// escopo de quem usou) chegava certo. Visto no Deploy do rustploy-gui.

struct ServicoComAcoes;
impl Component for ServicoComAcoes {
    fn name(&self) -> &str {
        "ServicoComAcoes"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r#"column {
  dropdownbutton(label = Deploy, on_click = deploy()) {
    menuitem(label = Rebuild, on_click = rebuild())
  }
  inputgroup(action = Copiar, on_action = copiar()) {
    textinput(::value = @url)
  }
  roundbutton(text = "+", on_click = mais())
}"#
            .to_string(),
        )
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        let antes = ctx.get("servico_recebeu").cloned().unwrap_or_default();
        ctx.set("servico_recebeu", format!("{antes}{action};"));
    }
}

struct TelaDeFora;
impl Component for TelaDeFora {
    fn name(&self) -> &str {
        "tela_de_fora"
    }
    fn template(&self) -> Template {
        Template::Inline("column { ServicoComAcoes }".to_string())
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        let antes = ctx.get("tela_recebeu").cloned().unwrap_or_default();
        ctx.set("tela_recebeu", format!("{antes}{action};"));
    }
}

#[test]
fn test_acao_de_widget_dentro_de_componente_chega_no_componente() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(ServicoComAcoes)).unwrap();
    motor.register(Box::new(TelaDeFora)).unwrap();
    motor.set_initial_screen("tela_de_fora");

    let mut acoes = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        match &n.kind {
            NodeType::Menu {
                on_click: Some(a), ..
            }
            | NodeType::MenuItem {
                on_click: Some(a), ..
            }
            | NodeType::Button {
                on_click: Some(a), ..
            } => out.push(a.clone()),
            _ => {}
        }
        for f in &n.children {
            anda(f, out);
        }
    }
    anda(motor.evaluated("tela_de_fora").unwrap(), &mut acoes);
    acoes.sort();
    assert_eq!(
        acoes,
        vec![
            "ServicoComAcoes::copiar".to_string(),
            "ServicoComAcoes::deploy".to_string(),
            "ServicoComAcoes::mais".to_string(),
            "ServicoComAcoes::rebuild".to_string(),
        ],
        "toda ação escrita no componente leva o dono dele, com widget no meio ou não"
    );

    for acao in &acoes {
        let _ = motor.dispatch(&EngineMessage::UiClick(acao.clone()));
    }
    assert_eq!(
        motor.context().get("servico_recebeu").map(String::as_str),
        Some("copiar;deploy;mais;rebuild;"),
        "os quatro cliques chegam no componente"
    );
    assert_eq!(
        motor.context().get("tela_recebeu"),
        None,
        "nenhum cai na tela de fora"
    );
}

// --- `on_press`/`on_double_click` levam o dono (0.185.2) ---------------------

struct CartaoComAperto;
impl Component for CartaoComAperto {
    fn name(&self) -> &str {
        "CartaoComAperto"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r#"column {
  row(on_press = escolher("a"), on_double_click = abrir()) { text("a") }
  row(on_press = window.drag(), on_double_click = window.maximize()) { text("b") }
}"#
            .to_string(),
        )
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        let antes = ctx.get("cartao_recebeu").cloned().unwrap_or_default();
        ctx.set("cartao_recebeu", format!("{antes}{action};"));
    }
}

struct TelaComCartao;
impl Component for TelaComCartao {
    fn name(&self) -> &str {
        "tela_com_cartao"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r#"column {
  CartaoComAperto
  row(on_press = da_tela()) { text("c") }
}"#
            .to_string(),
        )
    }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        let antes = ctx.get("tela_recebeu").cloned().unwrap_or_default();
        ctx.set("tela_recebeu", format!("{antes}{action};"));
    }
}

#[test]
fn test_on_press_dentro_de_componente_chega_no_componente() {
    let mut motor = GlacierUI::new();
    motor.register(Box::new(CartaoComAperto)).unwrap();
    motor.register(Box::new(TelaComCartao)).unwrap();
    motor.set_initial_screen("tela_com_cartao");

    fn anda(n: &UiNode, out: &mut Vec<String>) {
        out.extend(n.on_press().map(str::to_string));
        out.extend(n.on_double_click().map(str::to_string));
        for f in &n.children {
            anda(f, out);
        }
    }
    let mut acoes = Vec::new();
    anda(motor.evaluated("tela_com_cartao").unwrap(), &mut acoes);
    assert_eq!(acoes.len(), 5, "{acoes:?}");
    assert!(
        acoes[0].starts_with("CartaoComAperto::escolher"),
        "{acoes:?}"
    );
    assert_eq!(
        acoes[1..],
        [
            "CartaoComAperto::abrir",
            "window:drag",
            "window:maximize",
            "da_tela"
        ],
        "os embutidos e as ações da tela seguem sem dono"
    );

    for acao in [&acoes[0], &acoes[1], &acoes[4]] {
        let _ = motor.dispatch(&EngineMessage::UiClick(acao.clone()));
    }
    let cartao = motor.context().get("cartao_recebeu").cloned();
    assert!(
        cartao
            .as_deref()
            .is_some_and(|r| r.starts_with("escolher") && r.ends_with("abrir;")),
        "{cartao:?}"
    );
    assert_eq!(
        motor.context().get("tela_recebeu").map(String::as_str),
        Some("da_tela;")
    );
}

#[test]
fn test_acao_de_widget_na_tela_continua_da_tela() {
    // Sem componente no meio nada muda: a ação principal do split button sai sem
    // dono e vai para a tela, como sempre.
    let mut motor = GlacierUI::new();
    let ev = tela_gpui(
        &mut motor,
        "t_dd_tela_raiz",
        r#"dropdownbutton(label = Deploy, on_click = deploy()) {
  menuitem(label = Rebuild, on_click = rebuild())
}"#,
    );
    match &ev.children[0].kind {
        NodeType::Menu { on_click, .. } => assert_eq!(on_click.as_deref(), Some("deploy")),
        outro => panic!("esperava o menu, veio {outro:?}"),
    }
}

// ── `link(rel = stylesheet, scoped = true)` ───────────────────────────────────

/// Escreve `arquivos` numa pasta própria do teste e devolve a pasta.
fn pasta_de_folhas(nome: &str, arquivos: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("glacier_folhas_{nome}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (arq, texto) in arquivos {
        std::fs::write(dir.join(arq), texto).unwrap();
    }
    dir
}

#[test]
fn test_link_scoped_vale_so_para_quem_declarou() {
    // Duas telas, a mesma classe, uma folha cada; o `href` é ao lado do `.gv`.
    let tela = |gss: &str| {
        format!(
            "component {{\n  resources {{\n    link(rel = stylesheet, href = \"{gss}\", scoped = true)\n  }}\n  text(\"x\", class = [titulo, extra])\n}}\n"
        )
    };
    let dir = pasta_de_folhas(
        "duas",
        &[
            (
                "global.gss",
                ":root { --tom: #333333; } .titulo { color: #000000; padding: 5; }",
            ),
            ("a.gss", ".titulo { color: #aaaaaa; } .extra { size: 40; }"),
            ("b.gss", ".titulo { color: var(--tom); }"),
            ("a.gv", &tela("a.gss")),
            ("b.gv", &tela("b.gss")),
            (
                "c.gv",
                "component {\n  text(\"x\", class = [titulo, extra])\n}\n",
            ),
        ],
    );
    let em = |n: &str| dir.join(n).display().to_string();
    let mut motor = GlacierUI::new();
    motor.load_stylesheet(&em("global.gss")).unwrap();
    for n in ["a", "b", "c"] {
        motor
            .register_component(n, &em(&format!("{n}.gv")))
            .unwrap();
    }
    let mut cor = |n: &str| text_color(&motor.evaluated(n).unwrap().kind);
    assert_eq!(cor("a").as_deref(), Some("#aaaaaa"));
    assert_eq!(
        cor("b").as_deref(),
        Some("#333333"),
        "token global na folha local"
    );
    assert_eq!(
        cor("c").as_deref(),
        Some("#000000"),
        "nenhuma das duas vazou"
    );
    // O que a folha local não declara continua vindo da global.
    assert_eq!(motor.evaluated("a").unwrap().padding.as_deref(), Some("5"));
    let mut tamanho = |n: &str| match &motor.evaluated(n).unwrap().kind {
        NodeType::Text { size, .. } => *size,
        outro => panic!("esperava text, veio {outro:?}"),
    };
    assert!(tamanho("a").is_some());
    assert!(tamanho("b").is_none() && tamanho("c").is_none());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_link_scoped_e_style_seguem_a_ordem_do_arquivo() {
    let tela = |corpo: &str| {
        format!("component {{\n  resources {{\n{corpo}\n  }}\n  text(\"x\", class = t)\n}}\n")
    };
    let link = "link(rel = stylesheet, href = \"f.gss\", scoped = true)";
    let bloco = "style { .t { color: #bbbbbb; } }";
    let dir = pasta_de_folhas(
        "ordem",
        &[
            ("f.gss", ".t { color: #aaaaaa; }"),
            ("link_antes.gv", &tela(&format!("{link}\n{bloco}"))),
            ("link_depois.gv", &tela(&format!("{bloco}\n{link}"))),
        ],
    );
    let mut motor = GlacierUI::new();
    for (n, esperada) in [("link_antes", "#bbbbbb"), ("link_depois", "#aaaaaa")] {
        let p = dir.join(format!("{n}.gv")).display().to_string();
        motor.register_component(n, &p).unwrap();
        assert_eq!(
            text_color(&motor.evaluated(n).unwrap().kind).as_deref(),
            Some(esperada),
            "{n}: a última declarada vence"
        );
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_link_scoped_recarrega_e_um_erro_mantem_a_anterior() {
    let dir = pasta_de_folhas(
        "reload",
        &[
            ("f.gss", ".t { color: #010101; }"),
            (
                "a.gv",
                "component {\n  resources {\n    link(rel = stylesheet, href = \"f.gss\", scoped = true)\n    style { .t { padding: 7; } }\n  }\n  text(\"x\", class = t)\n}\n",
            ),
            ("b.gv", "component {\n  text(\"x\", class = t)\n}\n"),
        ],
    );
    let gss = dir.join("f.gss").display().to_string();
    let mut motor = GlacierUI::new();
    for n in ["a", "b"] {
        let p = dir.join(format!("{n}.gv")).display().to_string();
        motor.register_component(n, &p).unwrap();
    }
    let salva = |texto: &str| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        std::fs::write(&gss, texto).unwrap();
        let _ = filetime_touch(&gss);
    };

    salva(".t { color: #020202; }");
    let recarregados = motor.check_reload();
    assert!(
        recarregados.iter().any(|p| p.ends_with("f.gss")),
        "{recarregados:?}"
    );
    let a = motor.evaluated("a").unwrap();
    assert_eq!(text_color(&a.kind).as_deref(), Some("#020202"));
    assert_eq!(
        a.padding.as_deref(),
        Some("7"),
        "o `style` ao lado sobrevive"
    );
    let b = motor.evaluated("b").unwrap();
    assert_eq!(
        text_color(&b.kind),
        None,
        "a recarga não a promove a global"
    );

    salva(".t { color: ");
    assert!(motor.check_reload().is_empty());
    let a = motor.evaluated("a").unwrap();
    assert_eq!(text_color(&a.kind).as_deref(), Some("#020202"));

    salva(".t { color: #030303; }");
    motor.check_reload();
    let a = motor.evaluated("a").unwrap();
    assert_eq!(text_color(&a.kind).as_deref(), Some("#030303"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_link_scoped_sem_efeito_e_erro() {
    let link = |extra: &str| format!("link({extra}, href = \"f.gss\", scoped = true)");
    let comp =
        |l: String| format!("component {{\n  resources {{\n    {l}\n  }}\n  text(\"x\")\n}}\n");
    let dir = pasta_de_folhas(
        "erros",
        &[
            ("f.gss", ".t { color: #010101; }"),
            ("rel.gv", &comp(link("rel = theme"))),
            ("global.gv", &comp(link("rel = stylesheet, global = true"))),
            (
                "app.gv",
                &format!(
                    "app(id = x) {{\n  resources {{\n    {}\n  }}\n  screen(name = tela) {{\n    text(\"x\", class = t)\n  }}\n}}\n",
                    link("rel = stylesheet")
                ),
            ),
        ],
    );
    let em = |n: &str| dir.join(n).display().to_string();
    for (n, trecho) in [("rel", "rel = theme"), ("global", "se contradizem")] {
        let e = GlacierUI::new()
            .register_component(n, &em(&format!("{n}.gv")))
            .unwrap_err()
            .to_string();
        assert!(e.contains(trecho), "{e}");
    }
    let e = GlacierUI::new()
        .register_app(&em("app.gv"))
        .unwrap_err()
        .to_string();
    assert!(e.contains("não alcança tela nenhuma"), "{e}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn test_exemplo_estilos_escopados_nao_mistura_titulos() {
    let mut motor = GlacierUI::new();
    motor
        .register_app("examples/estilos_escopados/app.gv")
        .unwrap();
    fn textos(n: &glacier_ui::UiNode, out: &mut Vec<Option<String>>) {
        if let Some(c) = text_color(&n.kind) {
            out.push(Some(c));
        } else if matches!(n.kind, NodeType::Text { .. }) {
            out.push(None);
        }
        n.children.iter().for_each(|c| textos(c, out));
    }
    let mut cores = Vec::new();
    textos(motor.evaluated("tela").unwrap(), &mut cores);
    let cores: Vec<_> = cores.iter().map(|c| c.as_deref()).collect();
    assert_eq!(cores, [Some("#CDD6F4"), Some("#89B4FA"), Some("#F38BA8")]);
}
