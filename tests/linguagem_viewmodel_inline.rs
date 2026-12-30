//! A lógica dentro do `.gv`: `viewmodel { … }` no `resources`, Luau normal que devolve a tabela.
//! Mesma semântica do `viewmodel(src = …)`; só muda onde o corpo mora.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join("glacier_viewmodel_inline")
        .join(nome);
    std::fs::remove_dir_all(&d).ok();
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn escreve(d: &std::path::Path, nome: &str, conteudo: &str) {
    std::fs::write(d.join(nome), conteudo).unwrap();
}

fn textos(m: &mut GlacierUI, tela: &str) -> Vec<String> {
    fn anda(no: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &no.kind {
            out.push(content.clone());
        }
        for c in &no.children {
            anda(c, out);
        }
    }
    let mut out = Vec::new();
    anda(m.evaluated(tela).unwrap(), &mut out);
    out
}

fn clica(m: &mut GlacierUI, tela: &str, rotulo: &str, indice: usize) {
    fn anda(no: &UiNode, rotulo: &str, out: &mut Vec<String>) {
        if let NodeType::Button { text, on_click, .. } = &no.kind
            && text == rotulo
            && let Some(a) = on_click
        {
            out.push(a.clone());
        }
        for c in &no.children {
            anda(c, rotulo, out);
        }
    }
    let mut acoes = Vec::new();
    anda(m.evaluated(tela).unwrap(), rotulo, &mut acoes);
    let acao = acoes
        .into_iter()
        .nth(indice)
        .unwrap_or_else(|| panic!("{indice}º botão '{rotulo}'"));
    let _ = m.dispatch(&EngineMessage::UiClick(acao));
}

const CONTADOR: &str = r#"component {
  viewmodel {
    return {
      state = { valor = 0 },
      commands = {
        subir = function(vm) vm.valor = vm.valor + 1 end,
      },
    }
  }
  props {
    prop(name = rotulo, type = string)
  }
  column {
    text("@rotulo")
    text("valor: @valor")
    button("subir", on_click = subir())
  }
}
"#;

const TELA: &str = r#"component {
  resources {
    link(rel = import, href = "contador.component.gv", as = Contador)
    script(src = "tela.luau")
  }
  column {
    Contador(rotulo = "um")
    Contador(rotulo = "dois")
  }
}
"#;

fn motor(d: &std::path::Path, nome: &str) -> GlacierUI {
    if !d.join("tela.luau").exists() {
        escreve(
            d,
            "tela.luau",
            "function on_error(msg) ctx.__erro = msg end\n",
        );
    }
    let mut m = GlacierUI::new();
    m.register_component(nome, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(nome);
    m.reevaluate_all().unwrap();
    m
}

#[test]
fn viewmodel_inline_tem_estado_por_instancia() {
    let d = pasta("instancias");
    escreve(&d, "contador.component.gv", CONTADOR);
    escreve(&d, "tela.gv", TELA);
    let mut m = motor(&d, "instancias");
    clica(&mut m, "instancias", "subir", 0);
    assert_eq!(
        textos(&mut m, "instancias"),
        ["um", "valor: 1", "dois", "valor: 0"]
    );
}

#[test]
fn viewmodel_inline_resolve_o_require_ao_lado_do_gv() {
    let d = pasta("require");
    escreve(
        &d,
        "modelo.luau",
        "return { passo = function() return 5 end }\n",
    );
    escreve(
        &d,
        "contador.component.gv",
        &CONTADOR
            .replace(
                "return {",
                "local Modelo = require(\"modelo\")\n    return {",
            )
            .replace("vm.valor + 1", "vm.valor + Modelo.passo()"),
    );
    escreve(&d, "tela.gv", TELA);
    let mut m = motor(&d, "require");
    clica(&mut m, "require", "subir", 0);
    assert_eq!(
        textos(&mut m, "require"),
        ["um", "valor: 5", "dois", "valor: 0"]
    );
}

#[test]
fn viewmodel_inline_erro_aponta_a_linha_do_gv() {
    let d = pasta("erro");
    escreve(
        &d,
        "contador.component.gv",
        &CONTADOR.replace("return {", "return { oops = ,"),
    );
    escreve(&d, "tela.gv", TELA);
    let mut m = GlacierUI::new();
    let r = m.register_component("erro", d.join("tela.gv").to_str().unwrap());
    let msg = match r {
        Err(e) => e.to_string(),
        Ok(_) => {
            m.navigate_to("erro");
            format!("{:?}", m.reevaluate_all().err().map(|e| e.to_string()))
        }
    };
    assert!(
        msg.contains("contador.component.gv#viewmodel-") && msg.contains(":3:"),
        "{msg}"
    );
}

#[test]
fn viewmodel_com_src_e_corpo_e_erro() {
    let d = pasta("dois");
    escreve(
        &d,
        "contador.component.gv",
        &CONTADOR.replace("viewmodel {", "viewmodel(src = \"x.vm.luau\") {"),
    );
    escreve(&d, "tela.gv", TELA);
    let mut m = GlacierUI::new();
    let r = m.register_component("dois", d.join("tela.gv").to_str().unwrap());
    assert!(r.is_err(), "viewmodel com src e corpo não podia passar");
}

#[test]
fn viewmodel_ignora_chaves_em_string_e_comentario() {
    let d = pasta("chaves");
    escreve(
        &d,
        "contador.component.gv",
        &CONTADOR.replace(
            "return {",
            "-- um } solto no comentário\n      local fecha = \"}\" .. [[ } ]]\n      return {",
        ),
    );
    escreve(&d, "tela.gv", TELA);
    let mut m = motor(&d, "chaves");
    clica(&mut m, "chaves", "subir", 0);
    assert_eq!(
        textos(&mut m, "chaves"),
        ["um", "valor: 1", "dois", "valor: 0"]
    );
}

#[test]
fn viewmodel_com_src_le_o_arquivo_e_aceita_return_viewmodel() {
    let d = pasta("externo");
    escreve(
        &d,
        "contador.vm.luau",
        "return viewmodel { state = { valor = 0 }, commands = { subir = function(vm) vm.valor += 1 end } }\n",
    );
    let ini = CONTADOR.find("  viewmodel {").unwrap();
    let fim = CONTADOR.find("  props {").unwrap();
    let gv = format!(
        "{}  viewmodel(src = \"contador.vm.luau\")\n{}",
        &CONTADOR[..ini],
        &CONTADOR[fim..]
    );
    escreve(&d, "contador.component.gv", &gv);
    escreve(&d, "tela.gv", TELA);
    let mut m = motor(&d, "externo");
    clica(&mut m, "externo", "subir", 1);
    assert_eq!(
        textos(&mut m, "externo"),
        ["um", "valor: 0", "dois", "valor: 1"]
    );
}

#[test]
fn viewmodel_dentro_do_resources_e_erro_com_dica() {
    let d = pasta("no_resources");
    escreve(
        &d,
        "contador.component.gv",
        "component {\n  resources {\n    viewmodel(src = \"x.vm.luau\")\n  }\n  column {\n    text(\"oi\")\n  }\n}\n",
    );
    escreve(&d, "tela.gv", TELA);
    let mut m = GlacierUI::new();
    let e = m
        .register_component("no_resources", d.join("tela.gv").to_str().unwrap())
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(e.contains("não fica dentro do resources"), "{e}");
}

#[test]
fn bands_e_items_leem_o_estado_da_instancia() {
    let d = pasta("chaves");
    escreve(
        &d,
        "contador.component.gv",
        "component {\n  viewmodel {\n    return { state = { faixas = json.array({}), serie = json.array({ 1, 2 }) } }\n  }\n  column {\n    gauge(bands = faixas, max = 10)\n    sparkline(items = serie)\n  }\n}\n",
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources {\n    link(rel = import, href = \"contador.component.gv\", as = Contador)\n    script(src = \"tela.luau\")\n  }\n  Contador\n}\n",
    );
    let mut m = motor(&d, "chaves");
    let arvore = format!("{:?}", m.evaluated("chaves").unwrap());
    // O nome cru não sobrevive: os dois apontam para a chave da instância.
    assert!(!arvore.contains("bands: \"faixas\""), "{arvore}");
    assert!(!arvore.contains("\"serie\""), "{arvore}");
}

/// Os que não exigem o `::` (`popup(value = menu)` já se escrevia assim) o aceitam, e nas
/// duas escritas o widget liga ao estado da instância, não a uma chave global.
#[test]
fn os_vinculos_sem_marca_tambem_ligam_a_instancia() {
    let widgets = [
        ("popup", "value", "corpo"),
        ("monthyearpicker", "value", ""),
        ("daterangepicker", "start", ""),
        ("pageindicator", "value", ""),
        ("accordionitem", "value", "corpo"),
        ("toolboxitem", "value", "corpo"),
        ("sparkline", "items", ""),
        ("gauge", "bands", ""),
        ("rubberband", "items", ""),
        ("tumbler", "items", ""),
    ];
    for (i, (tag, atributo, corpo)) in widgets.into_iter().enumerate() {
        for vinculo in [
            format!("{atributo} = campo"),
            format!("::{atributo} = @campo"),
        ] {
            let d = pasta(&format!("semmarca{i}{}", vinculo.len()));
            let filho = if corpo.is_empty() {
                String::new()
            } else {
                " { button(\"a\", slot = anchor) text(\"corpo\") }".to_string()
            };
            escreve(
                &d,
                "contador.component.gv",
                &format!(
                    "component {{\n  viewmodel {{\n    return {{ state = {{ campo = \"\" }} }}\n  }}\n  column {{\n    {tag}({vinculo}, id = x){filho}\n  }}\n}}\n"
                ),
            );
            escreve(
                &d,
                "tela.gv",
                "component {\n  resources {\n    link(rel = import, href = \"contador.component.gv\", as = Contador)\n    script(src = \"tela.luau\")\n  }\n  Contador\n}\n",
            );
            let mut m = motor(&d, "chaves");
            let arvore = format!("{:?}", m.evaluated("chaves").unwrap());
            assert!(arvore.contains("__estado."), "{tag}({vinculo}): {arvore}");
            assert!(!arvore.contains("\"campo\""), "{tag}({vinculo}): {arvore}");
        }
    }
}

#[test]
fn a_tela_inicial_monta_o_viewmodel_ao_abrir_a_janela() {
    let d = pasta("inicial");
    escreve(
        &d,
        "contador.component.gv",
        "component {\n  viewmodel {\n    return { state = { valor = 0 }, init = function(vm) vm.valor = 7 end,\n      commands = { subir = function(vm) vm.valor += 1 end } }\n  }\n  column {\n    text(\"valor: @valor\")\n    button(\"subir\", on_click = subir())\n  }\n}\n",
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources {\n    link(rel = import, href = \"contador.component.gv\", as = Contador)\n  }\n  Contador\n}\n",
    );
    let mut m = GlacierUI::new();
    m.register_component("inicial", d.join("tela.gv").to_str().unwrap())
        .unwrap();
    // O caminho do daemon: tela inicial e, com a janela aberta, as tarefas do `init`.
    m.set_initial_screen("inicial");
    let _ = m.take_init_tasks();
    assert_eq!(textos(&mut m, "inicial"), ["valor: 7"]);
    clica(&mut m, "inicial", "subir", 0);
    assert_eq!(textos(&mut m, "inicial"), ["valor: 8"]);
}

#[test]
fn o_padrao_do_state_chega_aos_widgets_ligados_por_nome() {
    let d = pasta("padrao");
    escreve(
        &d,
        "contador.component.gv",
        "component {\n  viewmodel {\n    return { state = { uf = \"SP\" }, commands = { voltar = function(vm) vm:reset() end } }\n  }\n  column {\n    textinput(::value = @uf)\n    button(\"voltar\", on_click = voltar())\n  }\n}\n",
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources {\n    link(rel = import, href = \"contador.component.gv\", as = Contador)\n  }\n  Contador\n}\n",
    );
    let mut m = GlacierUI::new();
    m.register_component("padrao", d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.set_initial_screen("padrao");
    let _ = m.take_init_tasks();
    let chave_com_valor = |m: &GlacierUI| {
        m.context()
            .iter()
            .any(|(k, v)| k.starts_with("__estado.") && k.ends_with(".uf") && v == "SP")
    };
    assert!(
        chave_com_valor(&m),
        "o padrão não chegou à chave da instância"
    );
    clica(&mut m, "padrao", "voltar", 0);
    assert!(chave_com_valor(&m), "o reset apagou o padrão do widget");
}

#[test]
fn a_tela_escrita_no_app_gv_tambem_ganha_uma_vm() {
    let d = std::env::temp_dir().join(format!("glacier_vm_app_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("c.component.gv"),
        "component {\n  viewmodel {\n    return {\n      state = { n = 0 },\n      init = function(vm) vm.n = 7 end,\n    }\n  }\n\n  text(\"@n\")\n}\n",
    )
    .unwrap();
    let app = d.join("app.gv");
    std::fs::write(
        &app,
        format!(
            "app(id = t) {{\n  resources {{\n    link(rel = import, href = \"{}\", as = C)\n  }}\n  screen(name = principal, initial = true) {{\n    C\n  }}\n}}\n",
            d.join("c.component.gv").display()
        ),
    )
    .unwrap();
    let mut m = glacier_ui::GlacierUI::new();
    m.register_app(app.to_str().unwrap()).unwrap();
    m.set_initial_screen("principal");
    let _ = m.take_init_tasks();
    let valor = m
        .context()
        .iter()
        .find(|(k, _)| k.ends_with(".n"))
        .map(|(_, v)| v.clone());
    let _ = std::fs::remove_dir_all(&d);
    assert_eq!(valor.as_deref(), Some("7"), "o init não rodou");
}
