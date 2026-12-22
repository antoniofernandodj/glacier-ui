//! `surface`, `draggable` e `dropzone` com eventos de mouse de verdade.

mod comum;
use comum::Janela;
use iced::keyboard::{Modifiers, key::Named};
use iced::mouse::Button;

// Células de 100×100 sem vão: `a` na (1,1), `b` na (2,1), `w` 2×2 na (3,1).
const GRADE: &str = r#"
component {
  resources {
    script """
      function init()
        ctx.itens = json.encode({
          { key = "a", column = 1, row = 1 },
          { key = "b", column = 2, row = 1 },
          { key = "w", column = 3, row = 1, width = 2, height = 2, handle = 20 },
        })
        ctx.diario = "" ctx.cliques = 0 ctx.mudou = ""
      end
      function moveu(prefixo, m)
        ctx.mudou = prefixo .. m.key .. "@" .. m.column .. "," .. m.row .. "/" .. m.columns
          .. " b=" .. m.positions.b.column
      end
      function grupo(m)
        ctx.mudou = m.key .. "@" .. m.column .. "," .. m.row .. " " .. table.concat(m.keys, "+")
      end
      function escolheu(s)
        ctx.diario = ctx.diario .. s.source .. ":" .. table.concat(s.keys, "+")
          .. (s.ctrl and "^" or "") .. (s.shift and "!" or "") .. ";"
        ctx.ordem = table.concat(s.order, "")
        local itens = json.decode(ctx.itens)
        for _, i in itens do
          i.selected = false
          for _, k in s.keys do if k == i.key then i.selected = true end end
        end
        ctx.itens = json.encode(itens)
      end
      function clicou() ctx.cliques = ctx.cliques + 1 end
    """
  }
  ROLAGEM {
    surface(::items = @itens, cell_width = 100, cell_height = 100,
      on_move = moveu("m:"), on_select = escolheu()) {
      button("a", width = fill, height = fill, on_click = clicou())
      button("b", width = fill, height = fill, on_click = clicou())
      column(width = fill, height = fill) {
        button("corpo", width = fill, height = fill, on_click = clicou())
      }
    }
  }
}
"#;

fn grade(nome: &str, rolagem: &str) -> Janela {
    Janela::nova(nome, &[("tela.gv", &GRADE.replace("ROLAGEM", rolagem))])
}

#[test]
fn arrastar_encaixa_na_celula_mais_proxima_e_nao_clica() {
    for rolagem in ["column", "scrollable(width = fill, height = fill)"] {
        let mut j = grade("sf_arrasta", rolagem);
        j.arrasta((50.0, 50.0), (140.0, 270.0));
        assert_eq!(j.ctx("mudou"), "m:a@2,3/6 b=2", "{rolagem}");
        assert_eq!(j.ctx("cliques"), "0");
    }
}

#[test]
fn clique_sem_andar_continua_clicando() {
    let mut j = grade("sf_clica", "column");
    j.clica(50.0, 50.0);
    assert_eq!(j.ctx("cliques"), "1");
    assert_eq!(j.ctx("diario"), "click:a;");
    assert_eq!(j.ctx("mudou"), "");
    assert_eq!(j.ctx("ordem"), "abw");
}

#[test]
fn bloco_so_arrasta_pela_alca() {
    let mut j = grade("sf_alca", "column");
    j.arrasta((250.0, 100.0), (250.0, 250.0));
    assert_eq!(j.ctx("mudou"), "");
    j.arrasta((250.0, 10.0), (250.0, 110.0));
    assert_eq!(j.ctx("mudou"), "m:w@3,2/6 b=2");
    // Preso às colunas: largura 2 numa grade de 6 só vai até a 5ª.
    j.arrasta((250.0, 10.0), (590.0, 10.0));
    assert_eq!(j.ctx("mudou"), "m:w@5,1/6 b=2");
}

#[test]
fn esc_e_soltar_fora_desistem() {
    let mut j = grade("sf_esc", "column");
    j.move_para(50.0, 50.0);
    j.aperta(Button::Left);
    j.move_para(150.0, 250.0);
    j.tecla(Named::Escape);
    j.solta(Button::Left);
    assert_eq!(j.ctx("mudou"), "");
    j.arrasta((50.0, 50.0), (700.0, 50.0));
    assert_eq!(j.ctx("mudou"), "");
    assert_eq!(j.ctx("cliques"), "0");
}

#[test]
fn laco_comeca_no_fundo_e_pega_o_que_toca() {
    // Na rolagem, o fundo é também o vazio abaixo do último item.
    let mut j = grade("sf_laco", "scrollable(width = fill, height = fill)");
    j.arrasta((20.0, 300.0), (150.0, 90.0));
    assert_eq!(j.ctx("diario"), "rect:a+b;");
    j.clica(50.0, 350.0);
    assert_eq!(j.ctx("diario"), "rect:a+b;background:;");
}

#[test]
fn ctrl_e_shift_vao_para_a_selecao_e_nao_para_o_botao() {
    let mut j = grade("sf_teclas", "column");
    j.modificadores(Modifiers::CTRL);
    j.clica(50.0, 50.0);
    j.modificadores(Modifiers::SHIFT);
    j.clica(150.0, 50.0);
    assert_eq!(j.ctx("diario"), "click:a^;click:b!;");
    assert_eq!(j.ctx("cliques"), "0");
}

#[test]
fn clique_direito_seleciona_quem_nao_estava_e_preserva_o_grupo() {
    let mut j = grade("sf_direito", "scrollable(width = fill, height = fill)");
    j.clica_direito(50.0, 50.0);
    j.clica_direito(50.0, 50.0);
    assert_eq!(j.ctx("diario"), "context:a;");
    // Num grupo, o clique simples reduz a ele só ao soltar.
    j.arrasta((20.0, 300.0), (150.0, 90.0));
    j.clica(150.0, 50.0);
    assert_eq!(j.ctx("diario"), "context:a;rect:a+b;click:b;");
}

#[test]
fn arrastar_um_selecionado_leva_os_outros() {
    let tela = GRADE
        .replace("ROLAGEM", "scrollable(width = fill, height = fill)")
        .replace(r#"moveu("m:")"#, "grupo()");
    let mut j = Janela::nova("sf_grupo", &[("tela.gv", &tela)]);
    // O laço escolhe `a` e `b`.
    j.arrasta((20.0, 300.0), (150.0, 90.0));
    j.arrasta((150.0, 50.0), (150.0, 250.0));
    assert_eq!(j.ctx("mudou"), "b@2,3 a+b");
    // Na borda o grupo para junto: `a` não passa da coluna 1.
    j.arrasta((150.0, 50.0), (10.0, 150.0));
    assert_eq!(j.ctx("mudou"), "b@2,2 a+b");
    // Quem não estava no grupo vai sozinho.
    j.arrasta((250.0, 10.0), (250.0, 110.0));
    assert_eq!(j.ctx("mudou"), "w@3,2 w");
}

#[test]
fn o_clique_tratado_pela_surface_nao_chega_ao_fundo_de_fora() {
    // Um `on_press` em volta (o "clicar fora limpa a seleção") desfaria a
    // seleção que a `surface` acabou de fazer, e o grupo do arrasto.
    let tela = GRADE
        .replace(
            "ROLAGEM",
            "column(on_press = clicou(), width = fill, height = fill)",
        )
        // `b` sem botão: o corpo de um item, como o de um ícone numa pasta.
        .replace(
            r#"button("b", width = fill, height = fill, on_click = clicou())"#,
            r#"text("b", width = fill, height = fill)"#,
        );
    let mut j = Janela::nova("sf_fora", &[("tela.gv", &tela)]);
    j.clica(150.0, 50.0);
    j.arrasta((20.0, 150.0), (150.0, 90.0));
    assert_eq!(j.ctx("cliques"), "0");
}

const SOLTAR: &str = r#"
component {
  resources {
    script """
      function init() ctx.carga = json.encode({ ref = "pg" }) ctx.recebeu = "" ctx.cliques = 0 end
      function soltou(onde, dado) ctx.recebeu = ctx.recebeu .. onde .. "=" .. dado.ref .. ";" end
      function clicou() ctx.cliques = ctx.cliques + 1 end
    """
  }
  column {
    ORDEM
  }
}
"#;
const ORIGEM: &str = r#"draggable(kind = infra, data = @carga, label = "pg") {
      button("pg", width = 100, height = 40, on_click = clicou())
    }"#;
const DESTINOS: &str = r#"dropzone(accepts = "infra", on_drop = soltou("fora")) {
      column {
        button("x", width = 100, height = 40, on_click = clicou())
        dropzone(accepts = "outro infra", on_drop = soltou("dentro")) {
          button("y", width = 100, height = 40, on_click = clicou())
        }
        dropzone(accepts = servico, on_drop = soltou("servico")) {
          button("z", width = 100, height = 40, on_click = clicou())
        }
      }
    }"#;

#[test]
fn solta_no_destino_que_aceita_venha_ele_antes_ou_depois() {
    for (nome, ordem, origem, destinos) in [
        ("dz_depois", format!("{ORIGEM}\n{DESTINOS}"), 20.0, 40.0),
        ("dz_antes", format!("{DESTINOS}\n{ORIGEM}"), 140.0, 0.0),
    ] {
        let mut j = Janela::nova(nome, &[("tela.gv", &SOLTAR.replace("ORDEM", &ordem))]);
        j.arrasta((50.0, origem), (50.0, destinos + 20.0));
        assert_eq!(j.ctx("recebeu"), "fora=pg;", "{nome}");
        j.arrasta((50.0, origem), (50.0, destinos + 60.0));
        assert_eq!(j.ctx("recebeu"), "fora=pg;dentro=pg;");
        // O de dentro recusa; o de fora aceita.
        j.arrasta((50.0, origem), (50.0, destinos + 100.0));
        assert_eq!(j.ctx("recebeu"), "fora=pg;dentro=pg;fora=pg;");
        // Fora de todos, e depois um clique comum: nada fica preso.
        j.arrasta((50.0, origem), (400.0, 300.0));
        j.clica(50.0, destinos + 20.0);
        assert_eq!(j.ctx("recebeu"), "fora=pg;dentro=pg;fora=pg;");
        assert_eq!(j.ctx("cliques"), "1");
    }
}

#[test]
fn esc_larga_a_carga() {
    let ordem = format!("{ORIGEM}\n{DESTINOS}");
    let mut j = Janela::nova("dz_esc", &[("tela.gv", &SOLTAR.replace("ORDEM", &ordem))]);
    j.move_para(50.0, 20.0);
    j.aperta(Button::Left);
    j.move_para(50.0, 60.0);
    j.tecla(Named::Escape);
    j.solta(Button::Left);
    assert_eq!(j.ctx("recebeu"), "");
}
