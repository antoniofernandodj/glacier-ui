//! G2 do `docs/PLANO_VIEWMODEL.md`: montagem, `init`, `reset_on` e derivados.
//!
//! O que cada teste trava é um item da seção 3.2 + a lista de testes da G2: `init` uma
//! vez por instância e não ao reavaliar; `reset_on`; derivado atualizando depois de
//! digitar, de comando e de prop; derivado de derivado; ciclo; escrita proibida; e o
//! laço de passadas tendo teto — que é o que faz um `init` que escreve o estado de que
//! um derivado depende custar oito reavaliações e não travar a UI.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join("glacier_viewmodel_g2").join(nome);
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

/// Monta `tela.gv` + `peca.component.gv` + `peca.vm.luau` e avalia. O `script` da tela é
/// sempre declarado: é na VM dela que o módulo do ViewModel é carregado.
fn tela_com_vm(nome: &str, vm: &str, corpo: &str, props: &str, uso: &str) -> GlacierUI {
    let d = pasta(nome);
    escreve(&d, "peca.vm.luau", vm);
    escreve(
        &d,
        "peca.component.gv",
        format!(
            "component {{\n  viewmodel(src = \"peca.vm.luau\")\n{props}  column {{\n{corpo}\n  }}\n}}\n"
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

#[test]
fn init_roda_uma_vez_por_instancia() {
    let mut m = tela_com_vm(
        "init_uma_vez",
        r#"return viewmodel {
    state = { marca = "", contagem = 0 },
    init = function(vm)
        vm.contagem = vm.contagem + 1
        vm.marca = "montado" .. tostring(vm.contagem)
    end,
    commands = {
        nada = function(vm) end,
    },
}
"#,
        "    text(\"[@marca]\")\n    button(\"nada\", on_click = nada())",
        "",
        "Peça() Peça()",
    );
    // As duas instâncias se montaram cada uma uma vez.
    assert_eq!(
        textos(&mut m, "init_uma_vez"),
        ["[montado1]", "[montado1]"],
        "o init não rodou por instância"
    );
    // Reavaliar (por comando, por dado novo) não remonta nada.
    clica(&mut m, "init_uma_vez", "nada", 0);
    m.define_data("gira", "1");
    assert_eq!(
        textos(&mut m, "init_uma_vez"),
        ["[montado1]", "[montado1]"],
        "o init rodou de novo ao reavaliar"
    );
}

#[test]
fn reset_on_volta_ao_padrao_quando_a_prop_muda() {
    let mut m = tela_com_vm(
        "reset_on",
        r#"return viewmodel {
    state = { filtro = "" },
    reset_on = { "id" },
    commands = {
        digitar = function(vm) vm.filtro = "sujo" end,
    },
}
"#,
        "    text(\"[@id]:[@filtro]\")\n    button(\"sujar\", on_click = digitar())",
        "  props {\n    prop(name = id, type = string)\n  }\n",
        "Peça(id = @id_ativo)",
    );
    m.define_data("id_ativo", "um");
    clica(&mut m, "reset_on", "sujar", 0);
    assert_eq!(
        textos(&mut m, "reset_on"),
        ["[um]:[sujo]"],
        "o comando não gravou"
    );
    // Trocar a prop que está em `reset_on` devolve o estado ao padrão.
    m.define_data("id_ativo", "dois");
    assert_eq!(
        textos(&mut m, "reset_on"),
        ["[dois]:[]"],
        "reset_on não limpou o estado da instância"
    );
}

#[test]
fn prop_fora_do_reset_on_nao_limpa() {
    let mut m = tela_com_vm(
        "reset_so_com_lista",
        r#"return viewmodel {
    state = { filtro = "" },
    commands = {
        digitar = function(vm) vm.filtro = "sujo" end,
    },
}
"#,
        "    text(\"[@id]:[@filtro]\")\n    button(\"sujar\", on_click = digitar())",
        "  props {\n    prop(name = id, type = string)\n  }\n",
        "Peça(id = @id_ativo)",
    );
    m.define_data("id_ativo", "um");
    clica(&mut m, "reset_so_com_lista", "sujar", 0);
    m.define_data("id_ativo", "dois");
    assert_eq!(
        textos(&mut m, "reset_so_com_lista"),
        ["[dois]:[sujo]"],
        "mudar prop sem reset_on apagou o estado"
    );
}

#[test]
fn derivado_le_o_estado_depois_de_digitar() {
    // O caso clássico do `computed`: o texto composto num único nó, que a dependência
    // fina do `if`/`text` não refazia.
    let mut m = tela_com_vm(
        "derivado_digitado",
        r#"return viewmodel {
    state = { total = 3, preco = 2 },
    computed = {
        linha = function(vm) return tostring(vm.total * vm.preco) .. " un" end,
    },
    commands = {
        subir = function(vm) vm.preco = vm.preco + 10 end,
    },
}
"#,
        "    text(\"@linha\")\n    button(\"subir\", on_click = subir())",
        "",
        "Peça()",
    );
    assert_eq!(textos(&mut m, "derivado_digitado"), ["6 un"]);
    clica(&mut m, "derivado_digitado", "subir", 0);
    assert_eq!(
        textos(&mut m, "derivado_digitado"),
        ["36 un"],
        "o derivado não seguiu o estado que o comando escreveu"
    );
}

#[test]
fn derivado_de_derivado_e_ciclo_detectado() {
    let mut m = tela_com_vm(
        "derivado_de_derivado",
        r#"return viewmodel {
    state = { base = 2 },
    computed = {
        dobro = function(vm) return vm.base * 2 end,
        dobro_do_dobro = function(vm) return vm.dobro * 2 end,
    },
    commands = {
        subir = function(vm) vm.base = vm.base + 1 end,
    },
}
"#,
        "    text(\"@dobro/@dobro_do_dobro\")\n    button(\"subir\", on_click = subir())",
        "",
        "Peça()",
    );
    assert_eq!(textos(&mut m, "derivado_de_derivado"), ["4/8"]);
    clica(&mut m, "derivado_de_derivado", "subir", 0);
    assert_eq!(
        textos(&mut m, "derivado_de_derivado"),
        ["6/12"],
        "o derivado que lê outro não acompanhou"
    );

    // Ciclo: a mensagem nomeia os envolvidos, senão a depuração começa do zero.
    let mut outro = tela_com_vm(
        "ciclo",
        r#"return viewmodel {
    state = {},
    computed = {
        a = function(vm) return vm.b end,
        b = function(vm) return vm.a end,
    },
    commands = { p = function(vm) end },
}
"#,
        "    text(\"fim\")\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    outro.reevaluate_all().unwrap();
    let erro = outro.get_data("__erro").cloned().unwrap_or_default();
    assert!(
        erro.contains("ciclo") && erro.contains("a") && erro.contains("b"),
        "o ciclo não foi dito com os nomes: {erro}"
    );
}

#[test]
fn computed_nao_escreve_nem_pede_rede() {
    // Escrita e os três globais suspensivos são barrados no modo puro.
    let mut m = tela_com_vm(
        "puro",
        r#"return viewmodel {
    state = { base = 1 },
    computed = {
        trocado = function(vm) vm.base = 9 return vm.base end,
    },
    commands = { p = function(vm) end },
}
"#,
        "    text(\"fim\")\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    m.reevaluate_all().unwrap();
    let erro = m.get_data("__erro").cloned().unwrap_or_default();
    assert!(
        erro.contains("não escreve estado"),
        "escrever estado num computed passou: {erro}"
    );

    let mut rede = tela_com_vm(
        "puro_rede",
        r#"return viewmodel {
    state = { base = 1 },
    computed = {
        lido = function(vm) fetch("http://x") return vm.base end,
    },
    commands = { p = function(vm) end },
}
"#,
        "    text(\"fim\")\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    rede.reevaluate_all().unwrap();
    let erro = rede.get_data("__erro").cloned().unwrap_or_default();
    assert!(
        erro.contains("fetch") && erro.contains("computed"),
        "fetch dentro de computed passou: {erro}"
    );
}

#[test]
fn instancia_aninhada_que_so_aparece_depois_do_init_e_montada() {
    // É o motivo do laço de passadas: a filha só existe depois de o `init` da mãe
    // escrever a condição que a desenha.
    let mut m = tela_com_vm(
        "aninhada",
        r#"return viewmodel {
    state = { pronto = false },
    init = function(vm) vm.pronto = true end,
    commands = { p = function(vm) end },
}
"#,
        "    text(\"mãe\", if = @pronto)\n    text(\"[@filha]\", if = @pronto)\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    assert_eq!(
        textos(&mut m, "aninhada"),
        ["mãe", "[]"],
        "o init não escreveu antes da árvore ler"
    );
}

#[test]
fn init_que_escreve_estado_de_que_derivado_depende_estabiliza() {
    // `init` grava o estado → o derivado depende dele → tem de haver uma segunda
    // passada para o derivado ler o valor novo, e o laço tem de PARAR depois disso.
    let mut m = tela_com_vm(
        "estabiliza",
        r#"return viewmodel {
    state = { base = 0 },
    init = function(vm) vm.base = 21 end,
    computed = {
        dobro = function(vm) return tostring(vm.base * 2) end,
    },
    commands = { p = function(vm) end },
}
"#,
        "    text(\"@dobro\")\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    assert_eq!(
        textos(&mut m, "estabiliza"),
        ["42"],
        "o derivado não viu o que o init escreveu"
    );
}

#[test]
fn laco_de_passadas_tem_teto_e_nao_trava() {
    // Um derivado que nunca se repete (lê `math.random`) nunca estabiliza: o laço tem
    // de parar no teto e entregar a tela, em vez de girar para sempre.
    let mut m = tela_com_vm(
        "teto",
        r#"return viewmodel {
    state = { semente = 1 },
    computed = {
        bagunca = function(vm) return tostring(math.random(100000)) end,
    },
    commands = { p = function(vm) end },
}
"#,
        "    text(\"[@bagunca]\")\n    button(\"p\", on_click = p())",
        "",
        "Peça()",
    );
    let textos = textos(&mut m, "teto");
    assert_eq!(textos.len(), 1, "a tela não foi entregue: {textos:?}");
    // Um colchete de cada lado, e alguma coisa no meio: o derivado rodou.
    assert!(
        textos[0].starts_with('[') && textos[0].len() > 2,
        "sem valor derivado: {textos:?}"
    );
}

#[test]
fn derivado_por_instancia() {
    // Duas instâncias, dois derivados — a mesma máquina do estado.
    let mut m = tela_com_vm(
        "derivado_por_instancia",
        r#"return viewmodel {
    state = { n = 0 },
    computed = {
        par = function(vm) return tostring(vm.n % 2 == 0) end,
    },
    commands = {
        subir = function(vm) vm.n = vm.n + 1 end,
    },
}
"#,
        "    text(\"@n=@par\")\n    button(\"subir\", on_click = subir())",
        "",
        "Peça() Peça()",
    );
    assert_eq!(
        textos(&mut m, "derivado_por_instancia"),
        ["0=true", "0=true"]
    );
    clica(&mut m, "derivado_por_instancia", "subir", 0);
    assert_eq!(
        textos(&mut m, "derivado_por_instancia"),
        ["1=false", "0=true"],
        "o derivado não é por instância"
    );
}

#[test]
fn vinculo_num_derivado_e_erro_de_parse() {
    let d = std::env::temp_dir().join("glacier_viewmodel_g2/vinculo_derivado");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(
        d.join("peca.vm.luau"),
        "return viewmodel { state = { a = 1 }, computed = { b = function(vm) return vm.a end } }",
    )
    .unwrap();
    std::fs::write(
        d.join("peca.component.gv"),
        "component {\n  resources { viewmodel(src = \"peca.vm.luau\") }\n  textinput(::value = @b)\n}\n",
    )
    .unwrap();
    let erro = glacier_ui::GlacierUI::new()
        .register_component("p", d.join("peca.component.gv").to_str().unwrap())
        .unwrap_err()
        .to_string();
    assert!(erro.contains("derivado"), "{erro}");
}

/// `app_reset()` (fim de sessão): apaga o estado e a instância conta como nova —
/// o `init` roda de novo. Sem a marca, o estado voltaria ao padrão vazio e
/// ficaria assim, sem o que o `init` preenchia.
#[test]
fn app_reset_apaga_o_estado_e_roda_o_init_de_novo() {
    let mut m = tela_com_vm(
        "app_reset",
        r#"return viewmodel {
    state = { marca = "", lista = json.array({}) },
    init = function(vm)
        vm.marca = "montado"
    end,
    commands = {
        mexe = function(vm) vm.marca = "mexido"; vm.lista = json.array({ 1, 2 }) end,
        sair = function(vm) app_reset() end,
    },
}
"#,
        "    text(\"[@marca]\")\n    text(\"cheia\", if = @lista is not empty)\n    button(\"mexe\", on_click = mexe())\n    button(\"sair\", on_click = sair())",
        "",
        "Peça()",
    );
    assert_eq!(textos(&mut m, "app_reset"), ["[montado]"]);
    clica(&mut m, "app_reset", "mexe", 0);
    m.reevaluate_all().unwrap();
    assert_eq!(textos(&mut m, "app_reset"), ["[mexido]", "cheia"]);
    clica(&mut m, "app_reset", "sair", 0);
    m.reevaluate_all().unwrap();
    assert_eq!(
        textos(&mut m, "app_reset"),
        ["[montado]"],
        "depois do app_reset o init não rodou de novo"
    );
}
