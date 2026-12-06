//! G3 do `docs/PLANO_VIEWMODEL.md`: `validate` e `can` por instância.
//!
//! A lista de testes do plano: erro invisível antes da tentativa; visível e ao vivo
//! depois; `run` não chamado com erro; `reset` limpa a tentativa; `can` desabilita e
//! bloqueia o despacho.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join("glacier_viewmodel_g3").join(nome);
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

/// O nó de botão pelo texto, para ler `disabled` (que a avaliação resolve para
/// `Option<bool>`).
fn botao<'a>(m: &'a mut GlacierUI, tela: &str, rotulo: &str) -> Option<&'a UiNode> {
    fn anda<'x>(no: &'x UiNode, rotulo: &str) -> Option<&'x UiNode> {
        if let NodeType::Button { text, .. } = &no.kind
            && text == rotulo
        {
            return Some(no);
        }
        for c in &no.children {
            if let Some(n) = anda(c, rotulo) {
                return Some(n);
            }
        }
        None
    }
    let raiz = m.evaluated(tela).unwrap();
    anda(raiz, rotulo)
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

/// Monta tela + componente com ViewModel. `props` é o bloco `props { … }` (vazio quando
/// não há), `uso` como a tela instancia o componente.
fn tela_com_vm(nome: &str, vm: &str, corpo: &str, props: &str, uso: &str) -> GlacierUI {
    let d = pasta(nome);
    escreve(&d, "peca.vm.luau", vm);
    escreve(
        &d,
        "peca.component.gv",
        format!(
            "component {{\n  resources {{\n    viewmodel(src = \"peca.vm.luau\")\n  }}\n{props}  column {{\n{corpo}\n  }}\n}}\n"
        )
            .as_str(),
    );
    escreve(
        &d,
        "tela.gv",
        format!(
            "component {{\n  resources {{\n    link(rel = import, href = \"peca.component.gv\", as = Peça)\n    script(src = \"tela.luau\")\n  }}\n  column {{ {uso} }}\n}}\n"
        )
            .as_str(),
    );
    escreve(
        &d,
        "tela.luau",
        "function on_error(msg)\n    ctx.__erro = msg\nend\n",
    );
    let mut m = GlacierUI::new();
    m.register_component(nome, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(nome);
    m.reevaluate_all().unwrap();
    m
}

const FORM_VM: &str = r#"return viewmodel {
    state = { dominio = "" },
    validate = {
        dominio = function(vm)
            if vm.dominio == "" then return "domínio vazio" end
            return nil
        end,
    },
    commands = {
        adicionar = { validate = true, run = function(vm) vm.dominio = "" end },
        limpar = function(vm) vm:reset() end,
    },
}
"#;

const FORM_CORPO: &str = r#"    text("diz: [@dominio]")
    text("erro: [@errors.dominio]")
    button("adicionar", on_click = adicionar())
    button("limpar", on_click = limpar())"#;

#[test]
fn erro_e_invisivel_antes_da_primeira_tentativa() {
    let mut m = tela_com_vm("antes", FORM_VM, FORM_CORPO, "", "Peça()");
    assert_eq!(
        textos(&mut m, "antes"),
        ["diz: []", "erro: []"],
        "o erro apareceu sem ninguém ter tentado"
    );
}

#[test]
fn erro_aparece_na_tentativa_e_sai_ao_corrigir() {
    let mut m = tela_com_vm("aovivo", FORM_VM, FORM_CORPO, "", "Peça()");
    clica(&mut m, "aovivo", "adicionar", 0);
    assert_eq!(
        textos(&mut m, "aovivo"),
        ["diz: []", "erro: [domínio vazio]"],
        "a tentativa com campo inválido não mostrou o erro"
    );
    // Ao vivo: corrigir o campo (por outra via que não o comando) refaz o erro no
    // turno seguinte, sem nova tentativa.
    let inst = acoes(&mut m, "aovivo", "adicionar")
        .remove(0)
        .split_once("@@")
        .and_then(|(_, r)| r.split_once("::"))
        .map(|(i, _)| i.to_string())
        .unwrap();
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: format!("__estado.{inst}.dominio"),
        value: "x.br".to_string(),
    });
    assert_eq!(
        textos(&mut m, "aovivo"),
        ["diz: [x.br]", "erro: []"],
        "o erro não acompanhou a correção"
    );
}

#[test]
fn run_nao_e_chamado_quando_a_validacao_falha() {
    // O `run` limpa o domínio; com o campo vazio a validação falha e ele NÃO roda — o
    // que se vê é o valor continuar como estava.
    let mut m = tela_com_vm(
        "run_bloqueado",
        r#"return viewmodel {
    state = { dominio = "a.br", tentou_run = "" },
    validate = {
        dominio = function(vm)
            if #vm.dominio < 5 then return "curto" end
            return nil
        end,
    },
    commands = {
        guardar = { validate = true, run = function(vm) vm.dominio = "" vm.tentou_run = "rodou" end },
    },
}
"#,
        "    text(\"[@dominio]/[@tentou_run]\")\n    button(\"guardar\", on_click = guardar())",
        "",
        "Peça()",
    );
    clica(&mut m, "run_bloqueado", "guardar", 0);
    assert_eq!(
        textos(&mut m, "run_bloqueado"),
        ["[a.br]/[]"],
        "o run rodou com o campo inválido"
    );
    // E a mensagem do validador ficou gravada na pasta de erros da instância.
    let erros = {
        let inst = acoes(&mut m, "run_bloqueado", "guardar")
            .remove(0)
            .split_once("@@")
            .and_then(|(_, r)| r.split_once("::"))
            .map(|(i, _)| i.to_string())
            .unwrap();
        m.get_data(&format!("__estado.{inst}.errors"))
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(
        erros, r#"{"dominio":"curto"}"#,
        "a mensagem do validador não foi gravada"
    );
}

#[test]
fn tentativa_e_por_campo_e_reset_por_campo_limpa_a_do_formulario_enviado() {
    // Dois formulários no mesmo ViewModel: tentar um não acende o erro do outro, e
    // enviar e limpar (`vm:reset("dominio")`) não deixa o "vazio" na tela.
    let mut m = tela_com_vm(
        "porcampo",
        r#"return viewmodel {
    state = { dominio = "", porta = "" },
    validate = {
        dominio = function(vm) if vm.dominio == "" then return "domínio vazio" end return nil end,
        porta = function(vm) if vm.porta == "" then return "porta vazia" end return nil end,
    },
    commands = {
        adicionar = { validate = { "dominio" }, run = function(vm) vm:reset("dominio") end },
        preencher = function(vm) vm.dominio = "a.br" end,
    },
}
"#,
        r#"    text("erro: [@errors.dominio][@errors.porta]")
    button("adicionar", on_click = adicionar())
    button("preencher", on_click = preencher())"#,
        "",
        "Peça()",
    );
    clica(&mut m, "porcampo", "adicionar", 0);
    assert_eq!(textos(&mut m, "porcampo"), ["erro: [domínio vazio][]"]);
    clica(&mut m, "porcampo", "preencher", 0);
    clica(&mut m, "porcampo", "adicionar", 0);
    assert_eq!(textos(&mut m, "porcampo"), ["erro: [][]"]);
}

#[test]
fn vm_reset_limpa_o_estado_e_a_tentativa() {
    let mut m = tela_com_vm("reset", FORM_VM, FORM_CORPO, "", "Peça()");
    clica(&mut m, "reset", "adicionar", 0);
    assert_eq!(
        textos(&mut m, "reset"),
        ["diz: []", "erro: [domínio vazio]"],
        "a tentativa não marcou"
    );
    clica(&mut m, "reset", "limpar", 0);
    assert_eq!(
        textos(&mut m, "reset"),
        ["diz: []", "erro: []"],
        "vm:reset() não limpou a marca de tentativa"
    );
}

#[test]
fn can_desabilita_o_botao_e_bloqueia_o_despacho() {
    let mut m = tela_com_vm(
        "can",
        r#"return viewmodel {
    state = { nome = "", enviado = "" },
    commands = {
        enviar = {
            can = function(vm) return vm.nome ~= "" end,
            run = function(vm) vm.enviado = vm.nome end,
        },
    },
}
"#,
        "    text(\"enviado: [@enviado]\")\n    button(\"enviar\", on_click = enviar())",
        "",
        "Peça()",
    );
    // `can` falso: o botão nasce desabilitado sem a tela ter escrito `disabled`.
    assert_eq!(
        botao(&mut m, "can", "enviar").and_then(|b| b.disabled),
        Some(true),
        "o botão não se desabilitou sozinho"
    );
    // E chamar a ação direto (atalho de teclado, teste) não roda nada.
    clica(&mut m, "can", "enviar", 0);
    assert_eq!(
        textos(&mut m, "can"),
        ["enviado: []"],
        "o comando rodou com can falso"
    );
    // Passando a ter estado válido, habilita e roda.
    let inst = acoes(&mut m, "can", "enviar")
        .remove(0)
        .split_once("@@")
        .and_then(|(_, r)| r.split_once("::"))
        .map(|(i, _)| i.to_string())
        .unwrap();
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: format!("__estado.{inst}.nome"),
        value: "nginx".to_string(),
    });
    assert_eq!(
        botao(&mut m, "can", "enviar").and_then(|b| b.disabled),
        Some(false),
        "o botão não voltou a habilitar"
    );
    clica(&mut m, "can", "enviar", 0);
    assert_eq!(textos(&mut m, "can"), ["enviado: [nginx]"]);
}

#[test]
fn can_pode_ser_nome_de_computed() {
    let mut m = tela_com_vm(
        "can_computed",
        r#"return viewmodel {
    state = { itens = json.array({}) },
    computed = {
        tem_itens = function(vm) return #vm.itens > 0 end,
    },
    commands = {
        contar = { can = "tem_itens", run = function(vm) vm.itens = json.array({}) end },
    },
}
"#,
        "    button(\"contar\", on_click = contar())",
        "",
        "Peça()",
    );
    assert_eq!(
        botao(&mut m, "can_computed", "contar").and_then(|b| b.disabled),
        Some(true),
        "can por nome de computed não habilitou/desabilitou"
    );
    let inst = acoes(&mut m, "can_computed", "contar")
        .remove(0)
        .split_once("@@")
        .and_then(|(_, r)| r.split_once("::"))
        .map(|(i, _)| i.to_string())
        .unwrap();
    let _ = m.dispatch(&EngineMessage::UiInputChanged {
        action: format!("__estado.{inst}.itens"),
        value: "[\"a\"]".to_string(),
    });
    assert_eq!(
        botao(&mut m, "can_computed", "contar").and_then(|b| b.disabled),
        Some(false),
        "o computed não acompanhou o estado"
    );
}

#[test]
fn can_e_errors_sao_por_instancia() {
    // Duas linhas do mesmo formulário: tentar numa delas não mostra erro nem habilita a
    // outra — que é exatamente o problema que o ViewModel veio fechar.
    let mut m = tela_com_vm("por_instancia", FORM_VM, FORM_CORPO, "", "Peça() Peça()");
    clica(&mut m, "por_instancia", "adicionar", 0);
    assert_eq!(
        textos(&mut m, "por_instancia"),
        ["diz: []", "erro: [domínio vazio]", "diz: []", "erro: []",],
        "o erro vazou para a outra instância"
    );
}

#[test]
fn disabled_escrito_no_no_vence_o_can() {
    let mut m = tela_com_vm(
        "vence",
        r#"return viewmodel {
    state = { ok = true },
    commands = {
        ir = { can = function(vm) return vm.ok end, run = function(vm) vm.ok = false end },
    },
}
"#,
        "    button(\"ir\", on_click = ir(), disabled = false)",
        "",
        "Peça()",
    );
    // `disabled = false` escrito na tela: a passada não injeta o do `can`.
    assert_eq!(
        botao(&mut m, "vence", "ir").and_then(|b| b.disabled),
        Some(false),
        "o disabled escrito no nó não venceu"
    );
}

#[test]
fn ocupado_e_por_instancia_e_comando() {
    glacier_ui::eval::set_busy_buttons(true);
    let mut m = tela_com_vm(
        "ocupado",
        r#"return viewmodel {
    state = { vezes = 0 },
    commands = {
        enviar = function(vm)
            vm.vezes += 1
            fetch("http://127.0.0.1:1/nunca")
        end,
    },
}
"#,
        "    text(\"[@vezes]\")\n    button(\"enviar\", on_click = enviar())",
        "",
        "Peça() Peça()",
    );
    let desabilitados = |m: &mut GlacierUI| -> Vec<bool> {
        fn anda(no: &UiNode, out: &mut Vec<bool>) {
            if let NodeType::Button { .. } = &no.kind {
                out.push(no.disabled == Some(true));
            }
            for c in &no.children {
                anda(c, out);
            }
        }
        let mut out = Vec::new();
        anda(m.evaluated("ocupado").unwrap(), &mut out);
        out
    };
    clica(&mut m, "ocupado", "enviar", 0);
    assert_eq!(
        desabilitados(&mut m),
        [true, false],
        "a trava vazou de instância"
    );
    // O segundo clique na mesma linha é descartado; a outra linha roda.
    clica(&mut m, "ocupado", "enviar", 0);
    clica(&mut m, "ocupado", "enviar", 1);
    assert_eq!(textos(&mut m, "ocupado"), ["[1]", "[1]"]);
    assert_eq!(desabilitados(&mut m), [true, true]);
    glacier_ui::eval::set_busy_buttons(false);
}
