//! `component(scope = parent)`: um pedaço de tela que usa o ViewModel de quem o usa — lê, grava e
//! chama comandos —, sem que isso mude o comportamento de componente que não pediu.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join("glacier_viewmodel_heranca")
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

const FILHO: &str = r#"component(scope = parent) {
  column {
    text("filho: @nome")
    input(::value = @nome)
    input(::value = @fora)
    button("gritar", on_click = gritar())
  }
}
"#;

const PAI: &str = r#"component {
  resources {
    link(rel = import, href = "filho.component.gv", as = Filho)
  }
  viewmodel {
    return {
      state = { nome = "inicial", eco = "-" },
      commands = { gritar = function(vm) vm.eco = "pai viu " .. vm.nome end },
    }
  }
  column {
    Filho
    text("@eco")
  }
}
"#;

const TELA: &str = r#"component {
  resources {
    link(rel = import, href = "pai.component.gv", as = Pai)
    script(src = "tela.luau")
  }
  column {
    Pai
    Pai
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

fn vinculos(m: &mut GlacierUI, tela: &str) -> Vec<String> {
    fn anda(no: &UiNode, out: &mut Vec<String>) {
        if let NodeType::TextInput { value_var, .. } = &no.kind {
            out.push(value_var.clone());
        }
        for c in &no.children {
            anda(c, out);
        }
    }
    let mut out = Vec::new();
    anda(m.evaluated(tela).unwrap(), &mut out);
    out
}

#[test]
fn filho_grava_e_chama_o_viewmodel_do_pai_de_cada_instancia() {
    let d = pasta("pai_filho");
    escreve(&d, "filho.component.gv", FILHO);
    escreve(&d, "pai.component.gv", PAI);
    escreve(&d, "tela.gv", TELA);
    let mut m = motor(&d, "pai_filho");
    let v = vinculos(&mut m, "pai_filho");
    assert!(
        v[0].starts_with("__estado.") && v[0].ends_with(".nome"),
        "{v:?}"
    );
    // Chave que o pai não declara continua global.
    assert_eq!(v[1], "fora");
    assert_ne!(v[0], v[2], "cada instância do pai tem a sua");
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: v[0].clone(),
        value: "abc".into(),
    });
    clica(&mut m, "pai_filho", "gritar", 0);
    assert_eq!(
        textos(&mut m, "pai_filho"),
        ["filho: abc", "pai viu abc", "filho: inicial", "-"]
    );
}

#[test]
fn filho_fora_de_um_viewmodel_continua_global() {
    let d = pasta("solto");
    escreve(&d, "filho.component.gv", FILHO);
    escreve(
        &d,
        "tela.gv",
        &TELA.replace("pai.component.gv", "filho.component.gv"),
    );
    let mut m = motor(&d, "solto");
    assert_eq!(vinculos(&mut m, "solto"), ["nome", "fora", "nome", "fora"]);
}
