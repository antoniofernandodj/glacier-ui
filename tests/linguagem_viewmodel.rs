//! G1 do `docs/PLANO_VIEWMODEL.md`: módulo, estado, props e comandos.
//!
//! Cada teste é um item da semântica da seção 3.2 — o plano diz que "cada item vira
//! teste". O padrão de montagem é o de `tests/linguagem_props.rs`: arquivos reais em
//! `temp_dir()`, registrados por caminho, porque um ViewModel É um arquivo ao lado do
//! `.gv`, e não existe sem ele.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

/// Um diretório por teste: os arquivos têm sempre o mesmo nome (`tela.gv`…), e dois
/// testes escrevendo conteúdos diferentes no mesmo caminho se veriam pelo cache do
/// `AssetSource` (chaveado em caminho + mtime).
fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join("glacier_viewmodel").join(nome);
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

/// As ações dos botões de um dado texto, na ordem da árvore. Vêm como a avaliação as
/// escreveu — `Contador@@<id>::subir` —, o que já é metade do que se quer provar: sem
/// a instância ligada, a ação chegaria nua.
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
        .unwrap_or_else(|| panic!("{indice}º botão '{rotulo}' da tela {tela}"));
    let _ = m.dispatch(&EngineMessage::UiClick(acao));
}

/// Registra o `tela.gv` da pasta, deixa a tela ativa e avaliada.
/// Registra o `tela.gv` da pasta, deixa a tela ativa e avaliada.
///
/// Escreve o `tela.luau` se o teste não escreveu: é na VM da TELA que o módulo de um
/// ViewModel é carregado (para os `require` dele serem os mesmos objetos que os
/// handlers da tela usam), então uma tela sem `script` não tem onde rodar um comando.
/// Os `.gv` daqui declaram o `script`; este garante que o arquivo existe.
fn motor(d: &std::path::Path, nome: &str) -> GlacierUI {
    if !d.join("tela.luau").exists() {
        escreve(d, "tela.luau", SCRIPT_DE_ERRO);
    }
    let mut m = GlacierUI::new();
    m.register_component(nome, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(nome);
    m.reevaluate_all().unwrap();
    m
}

const CONTADOR_GV: &str = r#"component {
  resources {
    viewmodel(src = "contador.vm.luau")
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

const CONTADOR_VM: &str = r#"return viewmodel {
    state = { valor = 0 },
    commands = {
        subir = function(vm) vm.valor = vm.valor + 1 end,
    },
}
"#;

/// Grava todo erro de script no contexto (`ctx.__erro`) em vez de virar toast: é
/// assim que os testes de erro leem a mensagem — toast não é legível de fora, e o
/// motor chama um `on_error` global quando o script define um.
const SCRIPT_DE_ERRO: &str = r#"function on_error(msg)
    ctx.__erro = msg
end
"#;

fn dois_contadores(nome: &str) -> GlacierUI {
    let d = pasta(nome);
    escreve(&d, "contador.component.gv", CONTADOR_GV);
    escreve(&d, "contador.vm.luau", CONTADOR_VM);
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "contador.component.gv", as = Contador)
    script(src = "tela.luau")
  }
  column {
    Contador(rotulo = "um")
    Contador(rotulo = "dois")
  }
}
"#,
    );
    motor(&d, nome)
}

#[test]
fn duas_instancias_de_um_viewmodel_nao_se_veem() {
    let mut m = dois_contadores("isolamento");
    let acao = acoes(&mut m, "isolamento", "subir").remove(0);
    assert!(acao.contains("@@"), "a ação chegou sem instância: {acao}");
    clica(&mut m, "isolamento", "subir", 0);
    assert_eq!(
        textos(&mut m, "isolamento"),
        ["um", "valor: 1", "dois", "valor: 0"],
        "o comando mexeu nas duas instâncias"
    );
}

#[test]
fn cada_instancia_roda_o_seu_comando() {
    let mut m = dois_contadores("por_instancia");
    clica(&mut m, "por_instancia", "subir", 1);
    clica(&mut m, "por_instancia", "subir", 1);
    clica(&mut m, "por_instancia", "subir", 0);
    assert_eq!(
        textos(&mut m, "por_instancia"),
        ["um", "valor: 1", "dois", "valor: 2"],
        "o comando rodou na instância errada"
    );
}

#[test]
fn value_do_widget_grava_na_instancia() {
    let d = pasta("vinculo");
    escreve(
        &d,
        "campo.vm.luau",
        r#"return viewmodel {
    state = { dominio = "" },
    commands = {
        gravar = function(vm) vm.dominio = "tocado" end,
    },
}
"#,
    );
    escreve(
        &d,
        "campo.component.gv",
        r#"component {
  resources {
    viewmodel(src = "campo.vm.luau")
  }
  column {
    textinput(::value = @dominio)
    text("diz: [@dominio]")
    button("escreve", on_click = gravar())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "campo.component.gv", as = Campo)
    script(src = "tela.luau")
  }
  column { Campo() Campo() }
}
"#,
    );
    let mut m = motor(&d, "vinculo");
    // O vínculo do widget foi reescrito para a chave DA INSTÂNCIA — é o que o
    // `state {}` do `.gv` faz, e o ViewModel tem de fazer igual.
    let inst = acoes(&mut m, "vinculo", "escreve")
        .remove(0)
        .split_once("@@")
        .and_then(|(_, r)| r.split_once("::"))
        .map(|(i, _)| i.to_string())
        .unwrap();
    clica(&mut m, "vinculo", "escreve", 0);
    assert_eq!(
        m.get_data(&format!("__estado.{inst}.dominio"))
            .map(String::as_str),
        Some("tocado"),
        "o comando escreveu fora da chave da instância"
    );
    // E a view leu pela chave da instância também — é isto que materializar o estado
    // em `prop(…, estado)` garante.
    assert_eq!(
        textos(&mut m, "vinculo"),
        ["diz: [tocado]", "diz: []"],
        "a view não leu o estado por instância"
    );
}

#[test]
fn comando_recebe_argumento_tipado() {
    let d = pasta("argumento");
    escreve(
        &d,
        "linha.vm.luau",
        r#"return viewmodel {
    state = { ultimo = "" },
    commands = {
        escolher = function(vm, nome, quantidade)
            vm.ultimo = nome .. "/" .. tostring(quantidade) .. "/" .. type(quantidade)
        end,
    },
}
"#,
    );
    escreve(
        &d,
        "linha.component.gv",
        r#"component {
  resources {
    viewmodel(src = "linha.vm.luau")
  }
  column {
    text("@ultimo")
    button("escolhe", on_click = escolher("nginx", 80))
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "linha.component.gv", as = Linha)
    script(src = "tela.luau")
  }
  column { Linha() }
}
"#,
    );
    let mut m = motor(&d, "argumento");
    clica(&mut m, "argumento", "escolhe", 0);
    assert_eq!(
        textos(&mut m, "argumento").last(),
        Some(&"nginx/80/number".to_string()),
        "o argumento não chegou com o tipo do JSON"
    );
}

#[test]
fn nome_que_nao_e_comando_cai_no_handler_da_tela() {
    let d = pasta("global");
    escreve(&d, "puro.vm.luau", CONTADOR_VM);
    escreve(
        &d,
        "puro.component.gv",
        r#"component {
  resources {
    viewmodel(src = "puro.vm.luau")
  }
  column {
    text("valor: @valor")
    button("global", on_click = salvar())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "puro.component.gv", as = Puro)
    script(src = "tela.luau")
  }
  column { Puro() }
}
"#,
    );
    // A tela dona tem um handler `salvar`; `salvar` NÃO é comando do ViewModel, então é
    // ele que roda — exatamente como era antes de o ViewModel existir.
    escreve(
        &d,
        "tela.luau",
        r#"function salvar()
    ctx.__marco = "handler global"
end
"#,
    );
    let mut m = motor(&d, "global");
    clica(&mut m, "global", "global", 0);
    assert_eq!(
        m.get_data("__marco").map(String::as_str),
        Some("handler global"),
        "ação que não é comando não chegou ao handler da tela"
    );
}

#[test]
fn estado_sobrevive_ao_confirm_que_suspendeu_o_comando() {
    // O ponto que a troca de chaves do `drive` resolvia para o `state { }`, e que o
    // proxy do ViewModel resolve sozinho: o caminho gravado no `vm` já carrega a
    // instância, então continua certo depois de a corrotina ter dormido num diálogo.
    let d = pasta("suspende");
    escreve(
        &d,
        "adiante.vm.luau",
        r#"return viewmodel {
    state = { valor = 0 },
    commands = {
        subir = function(vm)
            if confirm({ title = "tem certeza?" }) then
                vm.valor = vm.valor + 5
            end
        end,
    },
}
"#,
    );
    escreve(
        &d,
        "adiante.component.gv",
        r#"component {
  resources {
    viewmodel(src = "adiante.vm.luau")
  }
  column {
    text("valor: @valor")
    button("subir", on_click = subir())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "adiante.component.gv", as = Adiante)
    script(src = "tela.luau")
  }
  column { Adiante() }
}
"#,
    );
    let mut m = motor(&d, "suspende");
    clica(&mut m, "suspende", "subir", 0);
    assert_eq!(
        textos(&mut m, "suspende"),
        ["valor: 0"],
        "o comando escreveu antes de a resposta chegar"
    );
    // O sim do `confirm{}` é o último botão (o motor põe cancelar antes).
    let sim = m
        .dialog()
        .expect("o confirm abriu")
        .buttons
        .last()
        .unwrap()
        .action
        .clone();
    let _ = m.dispatch(&EngineMessage::DialogButton(sim));
    assert_eq!(
        textos(&mut m, "suspende"),
        ["valor: 5"],
        "o estado escrito depois do confirm se perdeu"
    );
}

#[test]
fn campo_nao_declarado_do_vm_da_erro_com_sugestao() {
    let d = pasta("digitacao");
    escreve(
        &d,
        "peca.vm.luau",
        r#"return viewmodel {
    state = { domain = "" },
    commands = {
        bater = function(vm) vm.domian = "x" end,
    },
}
"#,
    );
    escreve(
        &d,
        "peca.component.gv",
        r#"component {
  resources {
    viewmodel(src = "peca.vm.luau")
  }
  column {
    text("[@domain]")
    button("bater", on_click = bater())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "peca.component.gv", as = Peça)
    script(src = "tela.luau")
  }
  column { Peça() }
}
"#,
    );
    escreve(&d, "tela.luau", SCRIPT_DE_ERRO);
    let mut m = motor(&d, "digitacao");
    clica(&mut m, "digitacao", "bater", 0);
    let erro = m.get_data("__erro").cloned().unwrap_or_default();
    assert!(
        erro.contains("vm.domian") && erro.contains("'domain'"),
        "o erro não citou o nome errado e o mais próximo: {erro}"
    );
}

#[test]
fn prop_do_vm_e_so_leitura() {
    let d = pasta("prop_leitura");
    escreve(
        &d,
        "rotulo.vm.luau",
        r#"return viewmodel {
    state = { visto = false },
    commands = {
        bater = function(vm) vm.rotulo = "mudado" end,
    },
}
"#,
    );
    escreve(
        &d,
        "rotulo.component.gv",
        r#"component {
  resources {
    viewmodel(src = "rotulo.vm.luau")
  }
  props {
    prop(name = rotulo, type = string)
  }
  column {
    text("@rotulo")
    button("bater", on_click = bater())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "rotulo.component.gv", as = Rotulo)
    script(src = "tela.luau")
  }
  column { Rotulo(rotulo = "fixo") }
}
"#,
    );
    escreve(&d, "tela.luau", SCRIPT_DE_ERRO);
    let mut m = motor(&d, "prop_leitura");
    clica(&mut m, "prop_leitura", "bater", 0);
    let erro = m.get_data("__erro").cloned().unwrap_or_default();
    assert!(
        erro.contains("vm.rotulo"),
        "escrever numa prop não deu erro: {erro}"
    );
    assert_eq!(
        textos(&mut m, "prop_leitura"),
        ["fixo"],
        "a prop mudou de valor"
    );
}

#[test]
fn vm_props_le_o_que_a_view_passou() {
    let d = pasta("props_do_vm");
    escreve(
        &d,
        "eco.vm.luau",
        r#"return viewmodel {
    state = { eco = "" },
    commands = {
        bater = function(vm)
            vm.eco = tostring(vm.props.rotulo) .. "/" .. tostring(vm.props.total)
        end,
    },
}
"#,
    );
    escreve(
        &d,
        "eco.component.gv",
        r#"component {
  resources {
    viewmodel(src = "eco.vm.luau")
  }
  props {
    prop(name = rotulo, type = string)
    prop(name = total, type = number, default = 0)
  }
  column {
    text("@eco")
    button("bater", on_click = bater())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "eco.component.gv", as = Eco)
    script(src = "tela.luau")
  }
  column { Eco(rotulo = "nginx", total = 7) }
}
"#,
    );
    let mut m = motor(&d, "props_do_vm");
    clica(&mut m, "props_do_vm", "bater", 0);
    assert_eq!(
        textos(&mut m, "props_do_vm"),
        ["nginx/7"],
        "vm.props não leu o que a view passou, com o tipo dela"
    );
}

#[test]
fn reordenar_a_leva_o_estado_com_a_linha() {
    // A identidade é a do item (`key = …`), não a posição: inverter a lista tem de
    // levar junto o que aquela linha gravava.
    let d = pasta("reordena");
    escreve(
        &d,
        "linha.vm.luau",
        r#"return viewmodel {
    state = { texto = "" },
    commands = {
        bater = function(vm) vm.texto = "cheio" end,
    },
}
"#,
    );
    escreve(
        &d,
        "linha.component.gv",
        r#"component {
  resources {
    viewmodel(src = "linha.vm.luau")
  }
  props {
    prop(name = nome, type = string)
  }
  column {
    text("@nome")
    text("[@texto]")
    button("bater", on_click = bater())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "linha.component.gv", as = Linha)
    script(src = "tela.luau")
  }
  column {
    each @nomes as n (key = n) {
      Linha(nome = "@n")
    }
  }
}
"#,
    );
    let mut m = motor(&d, "reordena");
    m.define_data("nomes", r#"["a","b","c"]"#);
    clica(&mut m, "reordena", "bater", 1);
    assert_eq!(
        textos(&mut m, "reordena"),
        ["a", "[]", "b", "[cheio]", "c", "[]"],
        "o comando não escreveu na linha certa"
    );
    m.define_data("nomes", r#"["c","b","a"]"#);
    assert_eq!(
        textos(&mut m, "reordena"),
        ["c", "[]", "b", "[cheio]", "a", "[]"],
        "reordenar deixou o estado na posição, e não no item"
    );
}

#[test]
fn o_estado_do_vm_nao_vaza_para_uma_chave_global() {
    let mut m = dois_contadores("sem_global");
    clica(&mut m, "sem_global", "subir", 0);
    assert!(
        !m.context().contains_key("valor"),
        "o estado virou chave global do ctx"
    );
    let por_instancia = m.context().keys().filter(|k| k.ends_with(".valor")).count();
    assert_eq!(
        por_instancia, 1,
        "esperava exatamente uma chave __estado.<inst>.valor"
    );
}

#[test]
fn state_do_gv_junto_de_viewmodel_e_erro() {
    let d = pasta("dois_estados");
    escreve(&d, "peca.vm.luau", CONTADOR_VM);
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    viewmodel(src = "peca.vm.luau")
  }
  state { outro = 1 }
  column { text("@outro") }
}
"#,
    );
    let mut m = GlacierUI::new();
    let e = m
        .register_component("dois_estados", d.join("tela.gv").to_str().unwrap())
        .expect_err("state { } + viewmodel passou sem erro");
    assert!(
        e.to_string().contains("state"),
        "a mensagem não explica: {e}"
    );
}

#[test]
fn viewmodel_de_arquivo_inexistente_e_erro() {
    let d = pasta("ausente");
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    viewmodel(src = "nao-existe.vm.luau")
  }
  column { text("x") }
}
"#,
    );
    let mut m = GlacierUI::new();
    assert!(
        m.register_component("ausente", d.join("tela.gv").to_str().unwrap())
            .is_err(),
        "viewmodel de arquivo ausente passou"
    );
}

#[test]
fn chave_desconhecida_no_viewmodel_e_erro_com_a_linha() {
    let d = pasta("chave_velha");
    // `stae` em vez de `state`: quem valida é o `viewmodel{}` do prelúdio, e a
    // posição reportada tem de ser a linha do autor no `.vm.luau`.
    escreve(
        &d,
        "peca.vm.luau",
        r#"return viewmodel {
    stae = { valor = 0 },
    commands = {
        subir = function(vm) vm.valor = 1 end,
    },
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    viewmodel(src = "peca.vm.luau")
  }
  column { text("x") }
}
"#,
    );
    let mut m = GlacierUI::new();
    let e = m
        .register_component("chave_velha", d.join("tela.gv").to_str().unwrap())
        .expect_err("campo desconhecido passou");
    let msg = e.to_string();
    assert!(msg.contains("stae"), "{msg}");
    assert!(
        msg.contains("peca.vm.luau:1"),
        "o erro não aponta o arquivo e a linha da chamada: {msg}"
    );
}

#[test]
fn forma_longa_do_comando_roda() {
    // `{ run = … }` é a forma do `can`/`validate` da G3; G1 já a chama.
    let d = pasta("forma_longa");
    escreve(
        &d,
        "peca.vm.luau",
        r#"return viewmodel {
    state = { valor = 0 },
    commands = {
        subir = { run = function(vm) vm.valor = vm.valor + 3 end },
    },
}
"#,
    );
    escreve(
        &d,
        "peca.component.gv",
        r#"component {
  resources {
    viewmodel(src = "peca.vm.luau")
  }
  column {
    text("valor: @valor")
    button("subir", on_click = subir())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "peca.component.gv", as = Peça)
    script(src = "tela.luau")
  }
  column { Peça() }
}
"#,
    );
    let mut m = motor(&d, "forma_longa");
    clica(&mut m, "forma_longa", "subir", 0);
    assert_eq!(textos(&mut m, "forma_longa"), ["valor: 3"]);
}

#[test]
fn vm_reset_volta_ao_padrao() {
    let d = pasta("reset");
    escreve(
        &d,
        "form.vm.luau",
        r#"return viewmodel {
    state = { dominio = "", porta = "" },
    commands = {
        encher = function(vm) vm.dominio = "a.br" vm.porta = "8080" end,
        limpar = function(vm) vm:reset() end,
    },
}
"#,
    );
    escreve(
        &d,
        "form.component.gv",
        r#"component {
  resources {
    viewmodel(src = "form.vm.luau")
  }
  column {
    text("[@dominio]:[@porta]")
    button("encher", on_click = encher())
    button("limpar", on_click = limpar())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "form.component.gv", as = Form)
    script(src = "tela.luau")
  }
  column { Form() }
}
"#,
    );
    let mut m = motor(&d, "reset");
    clica(&mut m, "reset", "encher", 0);
    assert_eq!(textos(&mut m, "reset"), ["[a.br]:[8080]"]);
    clica(&mut m, "reset", "limpar", 0);
    assert_eq!(
        textos(&mut m, "reset"),
        ["[]:[]"],
        "vm:reset() não devolveu o estado ao padrão"
    );
}

#[test]
fn tela_sem_viewmodel_comporta_como_antes() {
    // Regra do plano: sem ViewModel o custo tem de ser zero. A prova aqui é
    // comportamental — um `state { }` comum continua se comportando como sempre
    // (instância, vínculo por chave de instância), sem que nada do ViewModel o toque.
    let d = pasta("sem_vm");
    escreve(
        &d,
        "velho.component.gv",
        r#"component {
  state { aberto = false }
  column {
    text("aberto: @aberto")
    toggle(::checked = @aberto)
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        r#"component {
  resources {
    link(rel = import, href = "velho.component.gv", as = Velho)
  }
  column { Velho() Velho() }
}
"#,
    );
    let mut m = motor(&d, "sem_vm");
    assert_eq!(
        textos(&mut m, "sem_vm"),
        ["aberto: false", "aberto: false"],
        "o estado comum do .gv mudou de comportamento"
    );
}
