//! `app_store`: gravação explícita (0.184.0). `Store.set { … }`, `Store.set("campo", v)`,
//! `Store.reset()` / `Store.reset("campo")`; a atribuição `Store.campo = v` é erro e
//! `set`/`reset` são nomes reservados. A view, que lê o store pelo `viewmodel { store }`,
//! acompanha cada gravação.

use glacier_ui::{EngineMessage, GlacierUI, NodeType, UiNode};

fn pasta(nome: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join("glacier_app_store").join(nome);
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

fn clica(m: &mut GlacierUI, tela: &str, rotulo: &str) {
    fn anda(no: &UiNode, rotulo: &str, out: &mut Option<String>) {
        if let NodeType::Button { text, on_click, .. } = &no.kind
            && text == rotulo
            && out.is_none()
        {
            *out = on_click.clone();
        }
        for c in &no.children {
            anda(c, rotulo, out);
        }
    }
    let mut acao = None;
    anda(m.evaluated(tela).unwrap(), rotulo, &mut acao);
    let acao = acao.unwrap_or_else(|| panic!("botão '{rotulo}'"));
    let _ = m.dispatch(&EngineMessage::UiClick(acao));
}

/// Uma tela cujo ViewModel expõe o store `painel` (`titulo`, `ocupado`) e tem um botão por
/// trecho de código em `comandos` (rótulo → corpo do comando). O `on_error` da tela guarda a
/// última mensagem de erro em `ctx.__erro`, que aparece como último texto.
fn tela(nome: &str, comandos: &[(&str, &str)]) -> GlacierUI {
    let d = pasta(nome);
    escreve(
        &d,
        "lojas.luau",
        "return { painel = app_store(\"painel\", { titulo = \"padrão\", ocupado = false }) }\n",
    );
    let mut cmds = String::new();
    let mut botoes = String::new();
    for (rotulo, corpo) in comandos {
        cmds.push_str(&format!(
            "        {rotulo} = function(_vm)\n            {corpo}\n        end,\n"
        ));
        botoes.push_str(&format!(
            "    button(\"{rotulo}\", on_click = {rotulo}())\n"
        ));
    }
    escreve(
        &d,
        "peca.vm.luau",
        &format!(
            "local Lojas = require(\"./lojas\")\nreturn viewmodel {{\n    store = Lojas.painel,\n    commands = {{\n{cmds}    }},\n}}\n"
        ),
    );
    escreve(
        &d,
        "peca.component.gv",
        &format!(
            "component {{\n  viewmodel(src = \"peca.vm.luau\")\n  column {{\n    text(\"[@titulo|@ocupado]\")\n{botoes}  }}\n}}\n"
        ),
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources {\n    link(rel = import, href = \"peca.component.gv\", as = Peça)\n    script(src = \"tela.luau\")\n  }\n  column { Peça() text(\"erro=@__erro\") }\n}\n",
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

fn erro(m: &mut GlacierUI, nome: &str) -> String {
    textos(m, nome).last().cloned().unwrap_or_default()
}

#[test]
fn set_de_tabela_e_de_um_campo_e_reset() {
    let n = "set_reset";
    let mut m = tela(
        n,
        &[
            (
                "varios",
                "require(\"./lojas\").painel.set { titulo = \"x\", ocupado = true }",
            ),
            ("um", "require(\"./lojas\").painel.set(\"titulo\", \"y\")"),
            ("nulo", "require(\"./lojas\").painel.set(\"titulo\", nil)"),
            ("zera_um", "require(\"./lojas\").painel.reset(\"ocupado\")"),
            ("zera", "require(\"./lojas\").painel.reset()"),
        ],
    );
    assert_eq!(textos(&mut m, n)[0], "[padrão|false]");
    clica(&mut m, n, "varios");
    assert_eq!(textos(&mut m, n)[0], "[x|true]", "set {{ … }} não gravou");
    clica(&mut m, n, "um");
    assert_eq!(textos(&mut m, n)[0], "[y|true]", "set(campo, v) não gravou");
    clica(&mut m, n, "nulo");
    assert_eq!(
        textos(&mut m, n)[0],
        "[padrão|true]",
        "set(campo, nil) não voltou ao padrão"
    );
    clica(&mut m, n, "varios");
    clica(&mut m, n, "zera_um");
    assert_eq!(
        textos(&mut m, n)[0],
        "[x|false]",
        "reset(campo) não voltou ao padrão"
    );
    clica(&mut m, n, "zera");
    assert_eq!(
        textos(&mut m, n)[0],
        "[padrão|false]",
        "reset() não voltou tudo ao padrão"
    );
    assert_eq!(erro(&mut m, n), "erro=");
}

#[test]
fn atribuicao_direta_e_erro() {
    let n = "atribuicao";
    let mut m = tela(
        n,
        &[("atribui", "require(\"./lojas\").painel.titulo = \"z\"")],
    );
    clica(&mut m, n, "atribui");
    assert_eq!(
        textos(&mut m, n)[0],
        "[padrão|false]",
        "a atribuição gravou"
    );
    let e = erro(&mut m, n);
    assert!(
        e.contains(".set(\"titulo\""),
        "mensagem sem a forma certa: {e}"
    );
}

#[test]
fn set_de_campo_inexistente_e_erro_e_nao_grava_nada() {
    let n = "inexistente";
    let mut m = tela(
        n,
        &[(
            "errado",
            "require(\"./lojas\").painel.set { titulo = \"z\", sobra = 1 }",
        )],
    );
    clica(&mut m, n, "errado");
    // A conferência vem antes de gravar: nem o campo certo do lote entra.
    assert_eq!(textos(&mut m, n)[0], "[padrão|false]");
    let e = erro(&mut m, n);
    assert!(e.contains("não tem o campo 'sobra'"), "{e}");
}

#[test]
fn set_e_reset_sao_nomes_reservados() {
    let n = "reservado";
    let mut m = tela(n, &[("declara", "app_store(\"outro\", { set = 1 })")]);
    clica(&mut m, n, "declara");
    let e = erro(&mut m, n);
    assert!(e.contains("'set' é nome reservado"), "{e}");
}

#[test]
fn set_com_dois_pontos_e_erro() {
    let n = "dois_pontos";
    let mut m = tela(
        n,
        &[(
            "colon",
            "require(\"./lojas\").painel:set { titulo = \"z\" }",
        )],
    );
    clica(&mut m, n, "colon");
    assert_eq!(textos(&mut m, n)[0], "[padrão|false]");
    let e = erro(&mut m, n);
    assert!(e.contains("com ponto"), "{e}");
}

/// Uma chave que só a tela lê muda (no app real, `glacier_window_maximized` na barra de
/// título) e o resto da árvore vem do cache. O ViewModel que mora lá dentro continua
/// montado: a gravação seguinte no store tem de aparecer nele.
#[test]
fn view_model_em_subarvore_do_cache_continua_acompanhando_o_store() {
    let n = "subarvore_do_cache";
    let d = pasta(n);
    escreve(
        &d,
        "lojas.luau",
        "return { painel = app_store(\"painel\", { titulo = \"padrão\" }) }\n",
    );
    escreve(
        &d,
        "peca.component.gv",
        "component {\n  viewmodel { return { store = require(\"./lojas\").painel } }\n  column { text(\"[@titulo]\") }\n}\n",
    );
    escreve(
        &d,
        "meio.component.gv",
        "component {\n  resources { link(rel = import, href = \"peca.component.gv\", as = Peça) }\n  column { Peça }\n}\n",
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources { link(rel = import, href = \"meio.component.gv\", as = Meio) }\n  column { if @max { text(\"max\") } else { text(\"normal\") } Meio }\n}\n",
    );
    let mut m = GlacierUI::new();
    m.register_component(n, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(n);
    m.reevaluate_all().unwrap();
    let grava = |m: &mut GlacierUI, chave: &str, valor: &str| {
        let _ = m.dispatch(&EngineMessage::ContextPatch(vec![(
            chave.to_string(),
            valor.to_string(),
        )]));
    };
    grava(&mut m, "store.painel.titulo", "a");
    assert_eq!(textos(&mut m, n), ["normal", "[a]"]);
    // Duas vezes: a segunda reaproveita uma entrada que já foi reaproveitada.
    for (max, titulo) in [("true", "b"), ("", "c")] {
        grava(&mut m, "max", max);
        grava(&mut m, "store.painel.titulo", titulo);
        assert_eq!(textos(&mut m, n)[1], format!("[{titulo}]"), "max = {max:?}");
    }
}

/// O `init` de uma instância não pode deixar as outras, montadas na mesma passada, sem uma
/// lista que a VM ainda não leu (aqui, publicada pelo Rust): elas a leriam como `""`, e a
/// lista se perderia. A ordem das instâncias não é a da tela, daí as várias de cada lado.
#[test]
fn o_init_de_uma_instancia_nao_apaga_a_lista_que_outra_vai_ler() {
    let n = "init_e_lista";
    let d = pasta(n);
    escreve(
        &d,
        "lojas.luau",
        "return { lista = app_store(\"lista\", { itens = {} }) }\n",
    );
    let mut links = String::new();
    let mut corpo = String::new();
    for i in 0..6 {
        escreve(
            &d,
            &format!("a{i}.gv"),
            "component {\n  viewmodel { return { state = { n = 0 }, init = function(vm) vm.n = 1 end } }\n  text(\"[@n]\")\n}\n",
        );
        escreve(
            &d,
            &format!("b{i}.gv"),
            "component {\n  viewmodel { return { store = require(\"./lojas\").lista } }\n  column { each @itens as item { text(\"@item.p\") } }\n}\n",
        );
        for (tag, arquivo) in [(format!("Ca{i}"), 'a'), (format!("Cb{i}"), 'b')] {
            links.push_str(&format!(
                "    link(rel = import, href = \"{arquivo}{i}.gv\", as = {tag})\n"
            ));
            corpo.push_str(&format!("    {tag}()\n"));
        }
    }
    escreve(
        &d,
        "tela.gv",
        &format!("component {{\n  resources {{\n{links}  }}\n  column {{\n{corpo}  }}\n}}\n"),
    );
    // A ordem das instâncias na passada muda de um motor para o outro, e nem toda ordem
    // mostra o defeito: com dez, alguma mostra.
    for _ in 0..10 {
        let mut m = GlacierUI::new();
        m.define_value(
            "store.lista.itens",
            glacier_ui::Value::List(vec![serde_json::json!({ "p": 7 })]),
        );
        m.register_component(n, d.join("tela.gv").to_str().unwrap())
            .unwrap();
        m.navigate_to(n);
        m.reevaluate_all().unwrap();
        assert_eq!(textos(&mut m, n), ["[1]", "7"].repeat(6));
    }
}

/// Uma lista ou um objeto de store é o tipo dele para a tela (`is empty`, `if`, `len`), inclusive
/// passado por prop, e segue sendo o JSON em texto no `vm`, no `computed` e no comando.
#[test]
fn a_lista_de_store_tem_tipo_na_tela_e_e_texto_no_vm() {
    let n = "lista_com_tipo";
    let d = pasta(n);
    escreve(
        &d,
        "lojas.luau",
        "return { l = app_store(\"l\", { itens = json.array({}), obj = json.object({}), nome = \"\", lido = \"\" }) }\n",
    );
    escreve(
        &d,
        "filho.gv",
        "component {\n  props { prop(name = xs) }\n  viewmodel { return { state = { n = 0 }, computed = { t = function(vm) return type(vm.props.xs) end } } }\n  text(\"filho {t}\", if = @xs is not empty)\n}\n",
    );
    escreve(
        &d,
        "lista.gv",
        r#"component {
  viewmodel {
    local L = require("./lojas").l
    return {
      store = L,
      computed = { tipo = function(vm) return type(vm.itens) .. vm.itens end },
      commands = {
        poe = function(vm) L.set({ itens = { "a" }, obj = { k = 1 }, nome = "[x" }) end,
        tira = function(vm) L.set({ lido = type(vm.itens) .. vm.itens, itens = json.array({}), nome = "" }) end,
      },
    }
  }
  resources { link(rel = import, href = "filho.gv", as = Filho) }
  column {
    text("vazia", if = @itens is empty)
    text("cheia", if = @itens is not empty)
    text("sim", if = @itens)
    text("obj", if = @obj is not empty)
    text("nome {nome}", if = @nome is not empty)
    Filho(xs = @itens)
    text("{tipo} {lido}")
    button("+", on_click = poe())
    button("-", on_click = tira())
  }
}
"#,
    );
    escreve(
        &d,
        "tela.gv",
        "component {\n  resources { link(rel = import, href = \"lista.gv\", as = Lista) }\n  Lista()\n}\n",
    );
    let mut m = GlacierUI::new();
    m.register_component(n, d.join("tela.gv").to_str().unwrap())
        .unwrap();
    m.navigate_to(n);
    m.reevaluate_all().unwrap();
    let vazia = |m: &mut GlacierUI, lido: &str| {
        assert_eq!(
            textos(m, n),
            ["vazia".to_string(), format!("string[] {lido}")]
        );
    };
    vazia(&mut m, "");
    clica(&mut m, n, "+");
    assert_eq!(
        textos(&mut m, n),
        [
            "cheia",
            "sim",
            "obj",
            "nome [x",
            "filho table",
            "string[\"a\"] "
        ]
    );
    clica(&mut m, n, "-");
    assert_eq!(
        textos(&mut m, n),
        ["vazia", "obj", "string[] string[\"a\"]"]
    );
}
