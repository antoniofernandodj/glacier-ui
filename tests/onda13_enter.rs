//! Enter num campo sem `form_control`, dentro de um `form(on_submit)`, envia o
//! formulário. É o caso dos campos ligados por `::value` (ViewModel): antes o
//! motor só ligava o Enter em quem tinha `form_control`.

use glacier_ui::{GlacierUI, NodeType, UiNode};

fn acoes(node: &UiNode, saida: &mut Vec<Option<String>>) {
    if matches!(node.kind, NodeType::TextInput { .. }) {
        saida.push(node.form_submit_action().map(str::to_string));
    }
    node.children.iter().for_each(|c| acoes(c, saida));
}

fn campos(nome: &str, markup: &str) -> Vec<Option<String>> {
    std::fs::create_dir_all("templates").ok();
    let caminho = format!("templates/{nome}.xml");
    std::fs::write(&caminho, format!("<screen>{markup}</screen>")).unwrap();
    let mut motor = GlacierUI::new();
    motor.register_component("tela", &caminho).unwrap();
    motor.set_initial_screen("tela");
    let mut saida = Vec::new();
    acoes(motor.evaluated("tela").unwrap(), &mut saida);
    saida
}

#[test]
fn campo_sem_form_control_envia_o_formulario() {
    let saida = campos(
        "enter_com_submit",
        r#"<form name="f" on_submit="enviar"><column><input value="{a}" on_change="x"/></column></form>"#,
    );
    assert_eq!(saida, vec![Some("enviar".to_string())]);
}

#[test]
fn formulario_sem_on_submit_deixa_o_campo_como_estava() {
    let saida = campos(
        "enter_sem_submit",
        r#"<form name="f"><column><input value="{a}" on_change="x"/></column></form>"#,
    );
    assert_eq!(saida, vec![None]);
}
