//! O avaliador reaproveita três coisas de uma avaliação para a outra: a subárvore, o estilo
//! resolvido de cada nó e a lista já interpretada. Nenhuma pode aparecer na tela: depois de
//! cada mudança, a árvore tem de ser **igual** à que sai com os caches vazios.

use glacier_ui::{EngineMessage, GlacierUI, UiNode};
use serde_json::json;

const CONTADOR: &str = r##"
component {
  props { titulo: string = "" }
  state { marcas = [] }
  resources {
    script """
      function marcar(t) ctx.marcas = { t, "x" } end
    """
  }
  row(class = contador) {
    text("{titulo}: {len(@marcas)}")
    each @marcas as m { text(@m, class = marca) }
    text("sem marcas", if = @marcas is empty)
    button("marcar", on_click = marcar(@titulo), class = acao)
  }
}
"##;

const TELA: &str = r##"
component {
  resources {
    link(rel = import, href = "contador.gv", as = Contador)
    style {
      :root { --fundo: #1b1f27; --borda: #30363d; }
      .linha { spacing: 8; background: var(--fundo); }
      .linha:hover { background: var(--borda); }
      .linha:nth-child(2n) { background: #222222; }
      .linha .estado { size: 11; }
      .linha.pago .estado { color: #3fb950; }
      .linha > text { size: 13; }
      .acao { padding: 4 10; }
      .acao:disabled { background: var(--borda); }
      #total { bold: true; }
      @media (max-width: 720) { .linha { spacing: 2; } .acao:hover { color: #ffffff; } }
    }
    script """
      function muda(i, valor) ctx.pedidos.itens[i].status = valor end
      function acrescenta() table.insert(ctx.pedidos.itens, { id = "n", status = "novo", tags = {} }) end
      function so_le() ctx.lido = #ctx.pedidos.itens end
      function esvazia() ctx.pedidos.itens = {} end
      function apaga() ctx.pedidos = nil end
    """
  }
  column {
    text("{len(@pedidos.itens)} de {total}", id = total)
    text(@pedidos.itens.0.status, class = primeiro)
    text("vazio", if = @pedidos.itens is empty)
    each @pedidos.itens as p {
      row(class = [linha, @p.status]) {
        text(@p.id)
        text(@p.status, class = estado)
        each @p.tags as t { text(@t, class = tag) }
        textinput(::value = @p.status, aria_label = "status")
      }
    }
    each @crua as c { text(@c.nome) }
    text("tem crua", if = @crua)
    Contador(titulo = "um")
    Contador(titulo = "dois")
  }
}
"##;

struct Par {
    _dir: pasta::Pasta,
    vivo: GlacierUI,
    viewport: (f32, f32),
}

/// Uma pasta que some no fim do teste.
mod pasta {
    pub struct Pasta(pub std::path::PathBuf);
    impl Pasta {
        pub fn nova(nome: &str) -> Self {
            let d = std::env::temp_dir().join(format!("{nome}_{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            Pasta(d)
        }
    }
    impl Drop for Pasta {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }
}

fn abre(dir: &std::path::Path) -> GlacierUI {
    let mut m = GlacierUI::new();
    m.register_component("Tela", dir.join("tela.gv").to_str().unwrap())
        .unwrap();
    m
}

impl Par {
    fn novo(nome: &str) -> Self {
        let dir = pasta::Pasta::nova(nome);
        std::fs::write(dir.0.join("contador.gv"), CONTADOR).unwrap();
        std::fs::write(dir.0.join("tela.gv"), TELA).unwrap();
        let mut vivo = abre(&dir.0);
        vivo.set_viewport(1000.0, 700.0);
        vivo.navigate_to("Tela");
        vivo.reevaluate_all().unwrap();
        Par {
            _dir: dir,
            vivo,
            viewport: (1000.0, 700.0),
        }
    }

    /// A árvore com tudo o que se reaproveita, conferida contra a refeita do zero.
    fn confere(&mut self, passo: &str) -> UiNode {
        self.vivo.reevaluate_all().unwrap();
        let obtida = self.vivo.evaluated("Tela").unwrap().clone();
        // A ida a outra largura cruza o `@media`, o que joga os caches fora.
        let (w, h) = self.viewport;
        self.vivo.set_viewport(1100.0 - w / 2.0, h);
        self.vivo.set_viewport(w, h);
        self.vivo.reevaluate_all().unwrap();
        let esperada = self.vivo.evaluated("Tela").unwrap().clone();
        let (a, b) = (retrato(&obtida), retrato(&esperada));
        let difere = a.iter().zip(&b).find(|(x, y)| x != y);
        assert!(
            difere.is_none() && a.len() == b.len(),
            "{passo}: a árvore reaproveitada difere em {difere:?}\n{:?}\n{:?}",
            textos(&obtida),
            textos(&esperada)
        );
        obtida
    }

    fn acao(&mut self, a: &str) {
        let _ = self.vivo.dispatch(&EngineMessage::UiClick(a.into()));
    }

    fn grava(&mut self, chave: &str, valor: &str) {
        let par = (chave.to_string(), valor.to_string());
        let _ = self.vivo.dispatch(&EngineMessage::ContextPatch(vec![par]));
    }
}

fn retrato(n: &UiNode) -> Vec<String> {
    format!("{n:#?}").lines().map(str::to_string).collect()
}

fn textos(n: &UiNode) -> Vec<String> {
    let mut v = Vec::new();
    fn anda(n: &UiNode, v: &mut Vec<String>) {
        if let glacier_ui::NodeType::Text { content, .. } = &n.kind {
            v.push(content.clone());
        }
        n.children.iter().for_each(|c| anda(c, v));
    }
    anda(n, &mut v);
    v
}

fn tem(n: &UiNode, t: &str) -> bool {
    textos(n).iter().any(|x| x == t)
}

fn pedidos() -> serde_json::Value {
    json!({ "itens": [
        { "id": "a", "status": "pago", "tags": ["x", "y"] },
        { "id": "b", "status": "aberto", "tags": [] },
        { "id": "c", "status": "pago", "tags": ["z"] },
    ]})
}

#[test]
fn a_arvore_reaproveitada_e_a_refeita_do_zero() {
    let mut p = Par::novo("glacier_incremental");
    let t = p.confere("sem dados");
    assert!(tem(&t, "vazio") && !tem(&t, "tem crua"));

    p.vivo.define_value("pedidos", pedidos());
    p.vivo.define_data("total", "3");
    let t = p.confere("lista com tipo");
    assert!(tem(&t, "3 de 3") && tem(&t, "aberto") && tem(&t, "z"));

    p.grava("pedidos.itens.1.status", "pago");
    let t = p.confere("vínculo num item");
    assert!(!tem(&t, "aberto"));

    p.grava("pedidos.itens.0.status", "primeiro");
    let t = p.confere("vínculo no item lido por caminho");
    assert_eq!(textos(&t).iter().filter(|x| *x == "primeiro").count(), 2);

    p.acao("muda([3,\"cancelado\"])");
    let t = p.confere("um campo pelo script");
    assert!(
        tem(&t, "cancelado") && tem(&t, "primeiro"),
        "o script leu o que o vínculo gravou"
    );

    p.acao("acrescenta");
    let t = p.confere("um item a mais pelo script");
    assert!(tem(&t, "4 de 3") && tem(&t, "novo"));

    p.acao("so_le");
    p.confere("o script só leu");

    p.vivo.define_data("crua", r#"[{"nome":"lista em texto"}]"#);
    let t = p.confere("lista gravada como texto");
    assert!(tem(&t, "lista em texto") && tem(&t, "tem crua"));

    p.vivo.define_data("crua", "[quase json");
    let t = p.confere("texto que só parece lista");
    assert!(!tem(&t, "lista em texto") && tem(&t, "tem crua"));

    p.viewport = (600.0, 700.0);
    p.vivo.set_viewport(600.0, 700.0);
    p.confere("cruzou o @media");
    p.viewport = (1000.0, 700.0);
    p.vivo.set_viewport(1000.0, 700.0);
    p.confere("voltou do @media");

    p.acao("esvazia");
    let t = p.confere("lista esvaziada");
    assert!(tem(&t, "vazio") && !tem(&t, "novo"));

    p.vivo.define_value("pedidos", pedidos());
    p.confere("a lista de volta");
    p.acao("apaga");
    let t = p.confere("chave apagada");
    assert!(tem(&t, "vazio") && !tem(&t, "a"));
}

/// A lista que mora no estado de uma instância chega à view por uma camada, e não pela
/// chave do contexto: a mudança dela tem de invalidar só a instância certa.
#[test]
fn a_lista_no_estado_de_uma_instancia_invalida_a_instancia() {
    let mut p = Par::novo("glacier_incremental_estado");
    let t = p.confere("estado inicial");
    assert_eq!(textos(&t).iter().filter(|x| *x == "sem marcas").count(), 2);

    let marcar = retrato(&t)
        .iter()
        .find_map(|l| Some(l[l.find("Contador@@")?..l.rfind('"')?].replace('\\', "")))
        .unwrap();
    p.acao(&marcar);
    let t = p.confere("marcas numa instância");
    assert_eq!(textos(&t).iter().filter(|x| *x == "sem marcas").count(), 1);
    assert!(tem(&t, "um: 2") && tem(&t, "dois: 0") && tem(&t, "x"));

    let ctx = p.vivo.context();
    let chave = ctx.keys().find(|k| k.ends_with(".marcas")).cloned();
    let chave = chave.unwrap();
    p.grava(&format!("{}.1", chave), "r");
    let t = p.confere("um item do estado");
    assert!(tem(&t, "r") && !tem(&t, "x"));
}

/// Regravar o mesmo conteúdo não muda a versão da lista, em qualquer das duas formas.
#[test]
fn regravar_o_mesmo_nao_refaz_a_tela() {
    let mut p = Par::novo("glacier_incremental_igual");
    p.vivo.define_value("pedidos", pedidos());
    let antes = p.confere("com dados");
    p.vivo.define_value("pedidos", pedidos());
    p.acao("so_le");
    let depois = p.confere("os mesmos dados de novo");
    assert_eq!(retrato(&antes), retrato(&depois));
}
