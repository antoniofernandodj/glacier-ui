//! O que o `glacier check` confere olhando a árvore do `.gv`: nomes para o leitor de
//! tela e listas longas sem `virtualize`.

use super::{Diagnostic, Node, Parser, attr_de, leitura_de_arquivo};

/// O que cada regra acusa. O texto é [`Problema::msg`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Problema {
    BotaoSemNome,
    ImagemSemNome,
    CampoSemNome,
    ListaSemVirtualize,
}

impl Problema {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::BotaoSemNome => "botao-sem-nome",
            Self::ImagemSemNome => "imagem-sem-nome",
            Self::CampoSemNome => "campo-sem-nome",
            Self::ListaSemVirtualize => "lista-sem-virtualize",
        }
    }

    pub fn msg(self) -> &'static str {
        match self {
            Self::BotaoSemNome => {
                "botão sem nome para o leitor de tela: só ícone ou símbolo não diz o que ele faz — acrescente `aria_label = \"…\"` (ou `tooltip`)"
            }
            Self::ImagemSemNome => {
                "imagem clicável sem nome para o leitor de tela — acrescente `aria_label = \"…\"` (ou `tooltip`)"
            }
            Self::CampoSemNome => {
                "campo sem nome para o leitor de tela — acrescente `aria_label` ou `placeholder`, ou ponha-o num `field(label = …)`"
            }
            Self::ListaSemVirtualize => {
                "`each` numa coluna de `scrollable` sem `virtualize`: todos os itens são desenhados, inclusive os de fora da tela. Se a lista pode crescer, declare a altura do item (`virtualize = 40`)"
            }
        }
    }
}

/// Os problemas de `src`, com a linha de cada um, na ordem do arquivo.
#[allow(clippy::result_large_err)] // ver `desugar`
pub(crate) fn conferir(
    src: &str,
    caminho: &std::path::Path,
) -> std::result::Result<Vec<(u32, Problema)>, Diagnostic> {
    let nodes = Parser::new(src)
        .com_leitura(leitura_de_arquivo(caminho))
        .file()
        .map_err(|e| e.into_diagnostic())?;
    let mut out = Vec::new();
    anda(&nodes, None, false, &mut out);
    Ok(out)
}

fn anda(nodes: &[Node], pai: Option<&Node>, em_field: bool, out: &mut Vec<(u32, Problema)>) {
    for n in nodes {
        // Decorativo: sai da árvore de acessibilidade com os filhos.
        let oculto = attr_de(n, "aria_hidden").is_some_and(|v| v.trim() == "true");
        if !oculto {
            let clicavel = ["on_click", "on_press", "navigate_to"]
                .iter()
                .any(|a| attr_de(n, a).is_some());
            let problema = match n.tag.as_str() {
                "button" if !(tem_nome(n) || filhos_dao_nome(&n.children)) => {
                    Some(Problema::BotaoSemNome)
                }
                "image" | "svg" if clicavel && !tem_nome(n) => Some(Problema::ImagemSemNome),
                "textinput" | "input" | "textarea" if !em_field && !tem_nome(n) => {
                    Some(Problema::CampoSemNome)
                }
                "foreach"
                    if pai.is_some_and(|p| {
                        p.tag == "column" && attr_de(p, "virtualize").is_none()
                    }) =>
                {
                    Some(Problema::ListaSemVirtualize)
                }
                _ => None,
            };
            // A lista só pesa quando a coluna rola: quem chama com `pai` já garantiu.
            out.extend(problema.map(|p| (n.line, p)));
            // `virtualize` só vale na coluna que é filha direta do `scrollable`.
            for f in &n.children {
                let rola = n.tag == "scrollable" && f.tag == "column";
                let em_field = em_field || n.tag == "field";
                if rola {
                    anda_filho(f, em_field, out);
                } else {
                    anda(std::slice::from_ref(f), None, em_field, out);
                }
            }
        }
    }
}

/// A coluna que rola: os `each` diretos dela são os que o `virtualize` alcançaria.
fn anda_filho(coluna: &Node, em_field: bool, out: &mut Vec<(u32, Problema)>) {
    if attr_de(coluna, "aria_hidden").is_some_and(|v| v.trim() == "true") {
        return;
    }
    anda(&coluna.children, Some(coluna), em_field, out);
}

/// O nó se dá um nome. Um valor que vem do estado conta: o texto só existe em execução.
fn tem_nome(n: &Node) -> bool {
    [
        "aria_label",
        "text",
        "content",
        "label",
        "placeholder",
        "tooltip",
    ]
    .iter()
    .filter_map(|a| attr_de(n, a))
    .any(diz_algo)
        || n.text.as_ref().is_some_and(|t| diz_algo(&t.value))
}

/// "✕" e "+" são desenho, não nome.
fn diz_algo(v: &str) -> bool {
    v.contains('{') || v.chars().any(char::is_alphanumeric)
}

fn filhos_dao_nome(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| {
        // De um componente do app ou de um `slot` não se sabe o que sai daqui.
        let desconhecido = n.tag == "slot" || n.tag.starts_with(|c: char| c.is_uppercase());
        desconhecido || tem_nome(n) || filhos_dao_nome(&n.children)
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn acha(corpo: &str) -> Vec<(u32, &'static str)> {
        let src = format!("component {{\n{corpo}\n}}");
        conferir(&src, std::path::Path::new("x.gv"))
            .unwrap_or_else(|e| panic!("{}: {src}", e.message))
            .into_iter()
            .map(|(l, p)| (l, p.codigo()))
            .collect()
    }

    #[test]
    fn botao_precisa_de_um_nome() {
        assert_eq!(acha("button(on_click = a())"), [(2, "botao-sem-nome")]);
        assert_eq!(
            acha("button(\"✕\", on_click = a())"),
            [(2, "botao-sem-nome")]
        );
        assert_eq!(
            acha("button(on_click = a()) { svg(src = \"x.svg\") }"),
            [(2, "botao-sem-nome")]
        );
        for certo in [
            "button(\"Fechar\", on_click = a())",
            "button(@rotulo, on_click = a())",
            "button(t(\"k\"), on_click = a())",
            "button(\"✕\", aria_label = \"Fechar\", on_click = a())",
            "button(\"✕\", tooltip = \"Fechar\", on_click = a())",
            "button(\"✕\", aria_hidden = true, on_click = a())",
            "button(on_click = a()) { row { svg(src = \"x.svg\") text(\"Abrir\") } }",
            "button(on_click = a()) { MeuRotulo }",
        ] {
            assert_eq!(acha(certo), [], "{certo}");
        }
    }

    #[test]
    fn imagem_so_quando_e_clicavel() {
        assert_eq!(acha("svg(src = \"x.svg\")"), []);
        assert_eq!(
            acha("svg(src = \"x.svg\", on_click = a())"),
            [(2, "imagem-sem-nome")]
        );
    }

    #[test]
    fn campo_ganha_o_nome_do_field() {
        assert_eq!(acha("textinput(::value = @x)"), [(2, "campo-sem-nome")]);
        assert_eq!(
            acha("field(label = \"Nome\") { textinput(::value = @x) }"),
            []
        );
        assert_eq!(acha("textinput(::value = @x, placeholder = \"Nome\")"), []);
    }

    #[test]
    fn lista_longa_so_na_coluna_que_rola() {
        let lista = |col: &str| {
            format!("scrollable {{\n column{col} {{\n  each @l as i {{ text(@i.a) }}\n }}\n}}")
        };
        assert_eq!(acha(&lista("")), [(4, "lista-sem-virtualize")]);
        assert_eq!(acha(&lista("(virtualize = 30)")), []);
        assert_eq!(acha("column { each @l as i { text(@i.a) } }"), []);
    }
}
