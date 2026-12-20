//! O campo que confirma ao perder o foco e o menu que troca no segundo clique
//! direito, com eventos de verdade (ver `comum`).

mod comum;
use comum::Janela;
use iced::keyboard::key::Named;

const CAMPO: &str = r#"
component {
  resources {
    script """
      function init() ctx.nome = "antigo" ctx.editando = true ctx.diario = "" end
      function grava() ctx.editando = false ctx.diario = ctx.diario .. "grava:" .. ctx.nome .. ";" end
      function escolhe(qual) ctx.diario = ctx.diario .. "escolhe:" .. qual .. ";" end
    """
  }
  column(width = fill, height = fill) {
    button("antes", width = 200, height = 50, on_click = escolhe("antes"))
    container(width = 200, height = 50, on_press = escolhe("fundo")) { text("fundo") }
    if @editando {
      form(on_submit = grava()) {
        textinput(::value = @nome, autofocus = true, width = 200, ATRIBUTO)
      }
    }
  }
}
"#;

fn campo(nome: &str, atributo: &str) -> Janela {
    Janela::nova(nome, &[("tela.gv", &CAMPO.replace("ATRIBUTO", atributo))])
}

#[test]
fn clicar_fora_confirma_antes_do_clique() {
    for (nome, atributo) in [
        ("blur_acao", "on_blur = grava()"),
        ("blur_envio", "commit_on_blur = true"),
    ] {
        let mut j = campo(nome, atributo);
        j.digita("novo");
        // O fundo publica no APERTAR e vem antes do campo na árvore.
        j.clica(100.0, 75.0);
        assert_eq!(j.ctx("diario"), "grava:novo;escolhe:fundo;", "{atributo}");
    }
}

#[test]
fn clicar_num_botao_confirma_uma_vez_e_o_botao_vale() {
    let mut j = campo("blur_botao", "on_blur = grava()");
    j.clica(100.0, 25.0);
    j.clica(100.0, 25.0);
    assert_eq!(j.ctx("diario"), "grava:antigo;escolhe:antes;escolhe:antes;");
}

#[test]
fn enter_e_depois_clique_fora_nao_confirma_de_novo() {
    // O `grava` fecha o campo; aqui ele fica aberto para o blur ter a chance.
    let markup = CAMPO
        .replace("ATRIBUTO", "on_blur = grava()")
        .replace("ctx.editando = false ", "");
    let mut j = Janela::nova("blur_enter", &[("tela.gv", &markup)]);
    j.tecla(Named::Enter);
    j.clica(100.0, 75.0);
    assert_eq!(j.ctx("diario"), "grava:antigo;escolhe:fundo;");
}

#[test]
fn esc_desiste_sem_confirmar() {
    let mut j = campo("blur_esc", "on_blur = grava()");
    j.tecla(Named::Escape);
    j.clica(100.0, 75.0);
    assert_eq!(j.ctx("diario"), "escolhe:fundo;");
}

#[test]
fn botao_direito_fora_tambem_confirma() {
    let mut j = campo("blur_direito", "on_blur = grava()");
    j.clica_direito(300.0, 300.0);
    assert_eq!(j.ctx("diario"), "grava:antigo;");
}

#[test]
fn sem_o_atributo_clicar_fora_nao_confirma() {
    let mut j = campo("blur_sem", "placeholder = \"x\"");
    j.clica(100.0, 75.0);
    assert_eq!(j.ctx("diario"), "escolhe:fundo;");
}

const MENUS: &str = r#"
component {
  resources {
    script """
      function init() ctx.diario = "" end
      function marca(qual) ctx.diario = ctx.diario .. qual .. ";" end
    """
  }
  column {
    contextmenu {
      container(width = 600, height = 50) { text("a") }
      menuitem(label = "A", on_click = marca("a"))
    }
    container(width = 600, height = 250) { text("nada") }
    contextmenu {
      container(width = 600, height = 100) { text("b") }
      menuitem(label = "B", on_click = marca("b"))
    }
  }
}
"#;

#[test]
fn segundo_clique_direito_troca_o_menu() {
    let mut j = Janela::nova("menu_troca", &[("tela.gv", MENUS)]);
    j.clica_direito(20.0, 20.0);
    j.clica_direito(300.0, 350.0);
    // O item de B nasce no ponto do segundo clique (a janela tem 400 de altura).
    j.clica(320.0, 377.0);
    assert_eq!(j.ctx("diario"), "b;");
}

#[test]
fn clique_direito_onde_nao_ha_menu_so_fecha() {
    let mut j = Janela::nova("menu_fecha", &[("tela.gv", MENUS)]);
    j.clica_direito(20.0, 20.0);
    j.clica_direito(400.0, 200.0);
    j.clica(40.0, 45.0);
    assert_eq!(j.ctx("diario"), "");
}

#[test]
fn clique_direito_dentro_do_menu_mantem_o_menu() {
    let mut j = Janela::nova("menu_dentro", &[("tela.gv", MENUS)]);
    j.clica_direito(20.0, 20.0);
    j.clica_direito(40.0, 43.0);
    j.clica(40.0, 45.0);
    assert_eq!(j.ctx("diario"), "a;");
}

// Um diálogo feito no template: a camada de cima prende o clique (`on_press`).
// O botão direito por cima dela não pode abrir o menu do que ficou embaixo.
const DIALOGO: &str = r#"
component {
  resources {
    script """
      function init() ctx.diario = "" ctx.aberto = true end
      function marca(qual) ctx.diario = ctx.diario .. qual .. ";" end
    """
  }
  stack(width = fill, height = fill) {
    contextmenu {
      container(width = fill, height = fill) { text("tela") }
      menuitem(label = "Tela", on_click = marca("tela"))
    }
    if @aberto {
      container(width = fill, height = fill, on_press = marca("fora")) {
        container(width = 200, height = 100, on_press = marca("cartao")) {
          text("diálogo")
        }
      }
    }
  }
}
"#;

#[test]
fn com_dialogo_aberto_o_botao_direito_nao_abre_o_menu_de_baixo() {
    let mut j = Janela::nova("menu_sob_dialogo", &[("tela.gv", DIALOGO)]);
    // Fora do cartão e no cartão: nenhum menu nasce.
    j.clica_direito(400.0, 300.0);
    j.clica(420.0, 325.0);
    j.clica_direito(50.0, 50.0);
    j.clica(70.0, 75.0);
    assert_eq!(j.ctx("diario"), "fora;cartao;");
}

#[test]
fn sem_dialogo_o_menu_de_baixo_abre() {
    let mut j = Janela::nova(
        "menu_sem_dialogo",
        &[(
            "tela.gv",
            &DIALOGO.replace("ctx.aberto = true", "ctx.aberto = false"),
        )],
    );
    j.clica_direito(400.0, 300.0);
    j.clica(420.0, 325.0);
    assert_eq!(j.ctx("diario"), "tela;");
}
