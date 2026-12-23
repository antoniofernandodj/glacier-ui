//! `@container` (F7 do `docs/PLANO_TELA_TIPADA_E_AOT.md`): o mesmo componente em duas
//! larguras, na mesma janela, sai de dois jeitos. Tudo aqui olha a árvore avaliada depois
//! do layout sem janela, que é onde o tamanho do container existe.

use glacier_ui::{Component, Context, GlacierUI, NodeType, Template, UiNode};
use iced::Size;

/// Um componente só de markup, com a folha no próprio template.
struct Fonte(&'static str, String);

impl Component for Fonte {
    fn name(&self) -> &str {
        self.0
    }
    fn template(&self) -> Template {
        Template::Inline(self.1.clone())
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _ctx: &mut Context<'_>) {}
}

const GSS: &str = r##"
.painel { container: true; }
.larga { width: 700; }
.estreita { width: 300; }
.toda { width: fill; }
.cartao { direction: row; }
.titulo { size: 20; }
@container (max-width: 480) {
  .cartao { direction: column; }
  .cartao > .titulo { size: 12; }
}
"##;

fn motor(tela: &str, outros: &[(&'static str, &str)], gss: &str) -> GlacierUI {
    let mut ui = GlacierUI::new();
    ui.set_viewport(1280.0, 800.0);
    for (nome, src) in outros {
        ui.register(Box::new(Fonte(nome, src.to_string()))).unwrap();
    }
    ui.register(Box::new(Fonte(
        "tela",
        format!("screen {{\nresources {{\n  style(global = true) {{\n{gss}\n  }}\n}}\n{tela}\n}}"),
    )))
    .unwrap();
    ui.keep_evaluated("tela");
    ui
}

fn assenta(ui: &mut GlacierUI) -> &UiNode {
    ui.settle_containers("tela", Size::new(1280.0, 800.0))
        .unwrap();
    ui.evaluated("tela").unwrap()
}

/// `eixo do cartão / tamanho do título`, na ordem da tela.
fn cartoes(n: &UiNode) -> Vec<String> {
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let Some(filho) = n.children.iter().next()
            && let NodeType::Text { content, size, .. } = &filho.kind
            && content.starts_with("cartao")
        {
            let eixo = match n.kind {
                NodeType::Row => "row",
                NodeType::Column => "column",
                _ => "?",
            };
            out.push(format!("{eixo}/{}", size.unwrap_or(0.0)));
        }
        n.children.iter().for_each(|c| anda(c, out));
    }
    let mut out = Vec::new();
    anda(n, &mut out);
    out
}

fn textos(n: &UiNode) -> Vec<String> {
    let mut out = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        n.children.iter().for_each(|c| anda(c, out));
    }
    anda(n, &mut out);
    out
}

const CARTAO: &str = "component {\n  row(class = cartao) {\n    text(\"cartao\", class = titulo)\n    text(\"corpo\")\n  }\n}\n";

/// O aceite da fase.
#[test]
fn o_mesmo_componente_em_duas_larguras_sai_de_dois_jeitos() {
    let mut ui = motor(
        "row {\n  column(class = \"painel larga\") { Cartao() }\n  column(class = \"painel estreita\") { Cartao() }\n  Cartao()\n}",
        &[("Cartao", CARTAO)],
        GSS,
    );
    // Antes do primeiro layout vale a janela, que é larga.
    assert_eq!(cartoes(ui.evaluated("tela").unwrap()), ["row/20"; 3]);
    assert_eq!(cartoes(assenta(&mut ui)), ["row/20", "column/12", "row/20"]);
}

/// O container é a raiz do componente, e o cartão chega pelo `slot`: a posição na tela é
/// que conta, e não o arquivo em que foi escrito.
#[test]
fn o_conteudo_de_um_slot_responde_ao_container_do_template() {
    let painel = "component {\n  props { classe: string }\n  column(class = @classe) {\n    slot()\n  }\n}\n";
    let mut ui = motor(
        "row {\n  Painel(classe = \"painel estreita\") { Cartao() }\n  Painel(classe = \"painel larga\") { Cartao()\n    row(class = cartao) { text(\"cartao\", class = titulo) } }\n}",
        &[("Cartao", CARTAO), ("Painel", painel)],
        GSS,
    );
    assert_eq!(cartoes(assenta(&mut ui)), ["column/12", "row/20", "row/20"]);
}

/// Cada item de um `each` é um container com o tamanho dele, e uma linha nova chega sem
/// arrastar as medidas das outras.
#[test]
fn cada_item_de_uma_lista_tem_o_seu_container() {
    let mut ui = motor(
        "row {\n  each @itens as i (key = id) {\n    column(class = painel, width = @i.l) { Cartao() }\n  }\n}",
        &[("Cartao", CARTAO)],
        GSS,
    );
    ui.define_data("itens", r#"[{"id":"a","l":"200"},{"id":"b","l":"600"}]"#);
    assert_eq!(cartoes(assenta(&mut ui)), ["column/12", "row/20"]);
    ui.define_data(
        "itens",
        r#"[{"id":"c","l":"500"},{"id":"a","l":"200"},{"id":"b","l":"300"}]"#,
    );
    ui.reevaluate_all().unwrap();
    assert_eq!(
        cartoes(assenta(&mut ui)),
        ["row/20", "column/12", "column/12"]
    );
}

/// Container dentro de container: o de dentro responde ao de fora, e o conteúdo, ao de
/// dentro. Uma volta por nível.
#[test]
fn o_container_responde_ao_de_fora_e_nao_a_si_mesmo() {
    let gss = r##"
.fora { container: true; width: 500; }
.dentro { container: true; width: 400; }
.folha { size: 10; }
@container (max-width: 600) { .dentro { width: 200; } }
@container (max-width: 300) { .folha { size: 30; } }
"##;
    let mut ui = motor(
        "column(class = fora) {\n  column(class = dentro) {\n    text(\"x\", class = folha)\n  }\n}",
        &[],
        gss,
    );
    let arvore = format!("{:?}", assenta(&mut ui));
    assert!(arvore.contains("size: Some(30.0)"), "{arvore}");
}

/// `@container.*` no `.gv`, para quando a estrutura muda.
#[test]
fn a_estrutura_muda_com_o_container_no_gv() {
    let corpo = "text(\"curto\", if = @container.between(0, 480))\n text(\"longo\", else = true)\n text(\"fino\", if = @container.width < 350)\n text(\"largura {container.width}\")\n text(\"em pe\", if = @container.is(\"mobile\"))";
    let mut ui = motor(
        &format!(
            "row {{\n  column(class = \"painel larga\") {{ {corpo} }}\n  column(class = \"painel estreita\") {{ {corpo} }}\n}}"
        ),
        &[],
        GSS,
    );
    assert_eq!(
        textos(assenta(&mut ui)),
        [
            "longo",
            "largura 700",
            "curto",
            "fino",
            "largura 300",
            "em pe"
        ]
    );
}

/// `container` é um nome comum: a variável do app vence o prefixo.
#[test]
fn uma_variavel_chamada_container_continua_do_app() {
    let mut ui = motor(
        "column(class = \"painel estreita\") {\n  each @docker as container {\n    text(\"{container.width} {container.nome}\")\n  }\n  text(\"{container.width}\")\n}",
        &[],
        GSS,
    );
    ui.define_data("docker", r#"[{"nome":"db","width":"7"}]"#);
    assert_eq!(textos(assenta(&mut ui)), ["7 db", "300"]);
}

/// O tamanho do container depende do conteúdo, e o conteúdo muda com ele: o motor para.
#[test]
fn o_container_que_oscila_e_parado() {
    let gss = r##"
.solto { container: true; }
.caixa { width: 200; }
@container (max-width: 400) { .caixa { width: 800; } }
"##;
    let mut ui = motor(
        "row {\n  column(class = solto) {\n    container(class = caixa) { text(\"x\") }\n  }\n}",
        &[],
        gss,
    );
    let arvore = format!("{:?}", assenta(&mut ui));
    assert!(arvore.contains("Some(\"200\")") || arvore.contains("Some(\"800\")"));
}

/// Quem não depende do container não reavalia quando ele muda: só as chaves dele são
/// dependência, e só de quem casa uma regra.
#[test]
fn sem_container_nada_muda() {
    let mut ui = motor(
        "row {\n  Cartao()\n}",
        &[("Cartao", CARTAO)],
        ".cartao { direction: row; }",
    );
    assert_eq!(cartoes(assenta(&mut ui)), ["row/0"]);
    assert!(!format!("{:?}", assenta(&mut ui)).contains("container: Some"));
}

#[test]
fn a_folha_recusa_o_que_nao_faz_sentido() {
    use glacier_ui::stylesheet::StyleSheet;
    for (gss, parte) in [
        ("@container { .a { size: 1; } }", "precisa de uma condição"),
        (
            "@container (platform: android) { .a { size: 1; } }",
            "platform",
        ),
        (
            "@container (max_width: 3) { .a { size: 1; } }",
            "@container feature",
        ),
        (
            "@media (max-width: 9) { @container (max-width: 3) { .a { size: 1; } } }",
            "não se aninham",
        ),
        (
            ".a { @container (max-width: 3) { size: 1; } }",
            "dentro de uma regra",
        ),
        (".a { container: sim; }", "não vale"),
    ] {
        let e = StyleSheet::parse(gss).expect_err(gss).to_string();
        assert!(e.contains(parte), "{gss}: {e}");
    }
}

/// Reaproveitar o que estava avaliado dá a mesma árvore que avaliar do zero, com o
/// container indo e voltando pelos limites.
#[test]
fn o_cache_da_a_mesma_arvore_que_a_avaliacao_do_zero() {
    let tela = "column {\n  each @itens as i (key = id) {\n    column(class = painel, width = @i.l) { Cartao()\n      text(\"{i.id} curto\", if = @container.width < 480) }\n  }\n  column(class = painel, width = @l) { Painel() { Cartao() } }\n}";
    let painel = "component {\n  column(class = \"painel toda\") {\n    slot()\n  }\n}\n";
    let monta = || motor(tela, &[("Cartao", CARTAO), ("Painel", painel)], GSS);
    let mut vivo = monta();
    for (n, l) in [900, 300, 480, 481, 200, 700, 479, 480]
        .into_iter()
        .enumerate()
    {
        let itens = format!(
            r#"[{{"id":"a","l":"{l}"}},{{"id":"b","l":"{}"}}]"#,
            1000 - l
        );
        let mut novo = monta();
        for ui in [&mut vivo, &mut novo] {
            ui.define_data("itens", &itens);
            ui.define_data("l", &l.to_string());
        }
        let (a, b) = (assenta(&mut vivo), assenta(&mut novo));
        assert_eq!(cartoes(a), cartoes(b), "passo {n} ({l})");
        assert_eq!(textos(a), textos(b), "passo {n} ({l})");
        let eixo = if l <= 480 { "column/12" } else { "row/20" };
        assert_eq!(cartoes(a).last().unwrap(), eixo, "passo {n} ({l})");
    }
}
