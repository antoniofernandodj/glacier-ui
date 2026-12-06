//! Recalcular só o que mudou: a passada de uma instância de ViewModel guarda o que leu
//! e só roda de novo quando algo disso mudou.
//!
//! O contador é um `local` do módulo `.vm.luau`, incrementado dentro do `computed`; um
//! comando o copia para o estado para a tela poder mostrá-lo. Ler o contador é um
//! comando que escreve um campo que nenhum cálculo lê — logo, não conta como cálculo.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join("glacier_viewmodel_deps")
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

fn acoes(m: &mut GlacierUI, tela: &str, rotulo: &str) -> Vec<String> {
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
    let mut out = Vec::new();
    anda(m.evaluated(tela).unwrap(), rotulo, &mut out);
    out
}

fn clica(m: &mut GlacierUI, tela: &str, rotulo: &str, indice: usize) {
    let acao = acoes(m, tela, rotulo)
        .into_iter()
        .nth(indice)
        .unwrap_or_else(|| panic!("{indice}º botão '{rotulo}'"));
    let _ = m.dispatch(&EngineMessage::UiClick(acao));
}

fn tela(nome: &str, vm: &str, corpo: &str, script: &str, extra: &str) -> GlacierUI {
    let d = pasta(nome);
    escreve(&d, "peca.vm.luau", vm);
    escreve(
        &d,
        "peca.component.gv",
        format!(
            "component {{\n  resources {{\n    viewmodel(src = \"peca.vm.luau\")\n  }}\n  column {{\n{corpo}\n  }}\n}}\n"
        )
        .as_str(),
    );
    escreve(
        &d,
        "tela.gv",
        format!(
            "component {{\n  resources {{\n    link(rel = import, href = \"peca.component.gv\", as = Peça)\n    script(src = \"tela.luau\")\n  }}\n  column {{ Peça() {extra} }}\n}}\n"
        )
        .as_str(),
    );
    escreve(&d, "tela.luau", script);
    let mut m = GlacierUI::new();
    m.register_component(nome, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(nome);
    m.reevaluate_all().unwrap();
    m
}

fn instancia(m: &mut GlacierUI, tela: &str, rotulo: &str) -> String {
    acoes(m, tela, rotulo)
        .remove(0)
        .split_once("@@")
        .and_then(|(_, r)| r.split_once("::"))
        .map(|(i, _)| i.to_string())
        .unwrap()
}

fn digita(m: &mut GlacierUI, inst: &str, campo: &str, valor: &str) {
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: format!("__estado.{inst}.{campo}"),
        value: valor.to_string(),
    });
}

/// Quantas vezes o `computed` rodou até agora, lido pela tela.
fn calculos(m: &mut GlacierUI, tela: &str) -> u32 {
    clica(m, tela, "ler", 0);
    let t = textos(m, tela);
    let linha = t
        .iter()
        .find(|l| l.starts_with("calculos:"))
        .expect("linha de contagem");
    linha
        .trim_start_matches("calculos: [")
        .trim_end_matches(']')
        .parse()
        .unwrap_or_else(|_| panic!("contagem ilegível: {linha}"))
}

const VM_CONTADOR: &str = r#"local calculos = 0
return viewmodel {
    state = { a = "", b = "", contagem = "" },
    computed = {
        dobro = function(vm)
            calculos = calculos + 1
            return vm.a .. vm.a
        end,
    },
    commands = {
        ler = function(vm) vm.contagem = tostring(calculos) end,
    },
}
"#;

const CORPO_CONTADOR: &str = r#"    text("dobro: [@dobro]")
    text("calculos: [@contagem]")
    button("ler", on_click = ler())"#;

#[test]
fn digitar_num_campo_que_nenhum_calculo_le_nao_recalcula() {
    let mut m = tela("deps_nao_le", VM_CONTADOR, CORPO_CONTADOR, "", "");
    let inst = instancia(&mut m, "deps_nao_le", "ler");
    let antes = calculos(&mut m, "deps_nao_le");
    assert!(antes >= 1, "o derivado nunca rodou");
    for letra in ["x", "xy", "xyz"] {
        digita(&mut m, &inst, "b", letra);
    }
    assert_eq!(
        calculos(&mut m, "deps_nao_le"),
        antes,
        "digitar em `b`, que nenhum computed lê, recalculou o derivado"
    );
}

#[test]
fn digitar_no_campo_lido_recalcula_e_a_tela_acompanha() {
    let mut m = tela("deps_le", VM_CONTADOR, CORPO_CONTADOR, "", "");
    let inst = instancia(&mut m, "deps_le", "ler");
    let antes = calculos(&mut m, "deps_le");
    digita(&mut m, &inst, "a", "ab");
    assert_eq!(
        textos(&mut m, "deps_le")[0],
        "dobro: [abab]",
        "o derivado não acompanhou o campo que lê"
    );
    assert!(
        calculos(&mut m, "deps_le") > antes,
        "mudou o campo lido e o derivado não rodou"
    );
}

#[test]
fn um_modulo_que_le_o_ctx_global_nunca_e_pulado() {
    // O rastreio só enxerga o que passa pelo `vm`: quem lê o global tem de recalcular
    // sempre, senão a mudança do global ficaria invisível.
    let mut m = tela(
        "deps_global",
        r#"return viewmodel {
    state = { x = "" },
    computed = {
        viu = function(vm) return ctx.fora or "nada" end,
    },
}
"#,
        r#"    text("viu: [@viu]")"#,
        "function muda()\n    ctx.fora = \"novo\"\nend\n",
        "button(\"muda\", on_click = muda())",
    );
    assert_eq!(textos(&mut m, "deps_global")[0], "viu: [nada]");
    clica(&mut m, "deps_global", "muda", 0);
    assert_eq!(
        textos(&mut m, "deps_global")[0],
        "viu: [novo]",
        "o computed que lê o ctx global ficou velho: foi pulado"
    );
}

#[test]
fn o_validador_so_passa_a_depender_do_campo_depois_da_tentativa() {
    // Antes da tentativa a passada só lê `__tentou`; depois, lê o campo. Digitar antes
    // não pode mostrar erro; depois da tentativa, tem de acompanhar a digitação.
    let mut m = tela(
        "deps_tentativa",
        r#"return viewmodel {
    state = { dominio = "" },
    validate = {
        dominio = function(vm)
            if vm.dominio == "" then return "vazio" end
            return nil
        end,
    },
    commands = { enviar = { validate = true, run = function(vm) end } },
}
"#,
        "    text(\"erro: [@errors.dominio]\")\n    button(\"enviar\", on_click = enviar())",
        "",
        "",
    );
    let inst = instancia(&mut m, "deps_tentativa", "enviar");
    digita(&mut m, &inst, "dominio", "a");
    digita(&mut m, &inst, "dominio", "");
    assert_eq!(
        textos(&mut m, "deps_tentativa"),
        ["erro: []"],
        "erro antes da tentativa"
    );
    clica(&mut m, "deps_tentativa", "enviar", 0);
    assert_eq!(textos(&mut m, "deps_tentativa"), ["erro: [vazio]"]);
    digita(&mut m, &inst, "dominio", "ok.br");
    assert_eq!(
        textos(&mut m, "deps_tentativa"),
        ["erro: []"],
        "depois da tentativa o erro não acompanhou a digitação"
    );
    digita(&mut m, &inst, "dominio", "");
    assert_eq!(textos(&mut m, "deps_tentativa"), ["erro: [vazio]"]);
}
