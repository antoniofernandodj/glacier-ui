/// `SubtitleStyle`: o painel que ajusta a aparência da legenda, com uma amostra.
///
/// ```gv
/// subtitlestyle(::value = @legenda)
/// videoplayer(name = filme, src = @arquivo, ::subtitle_style = @legenda)
/// ```
///
/// Edita um registro (`size`, `color`, `font`, `bold`, `outline`, `outline_color`, `background`,
/// `position`, `override`) na chave que o app nomeou, e não sabe o que é um vídeo: serve à tela
/// de configurações, sem filme nenhum aberto, e é o mesmo que o `videoplayer` abre na barra. Quem
/// guarda o registro é o app, no `on_change`.
///
/// # Props
///
/// - `value`  — **obrigatória**: a chave do registro. Pode começar vazia.
/// - `sample` — a frase da amostra; `false` a esconde.
/// - `on_change` — ação disparada depois de cada mudança: é onde o app guarda o registro.
/// - `fonts`  — nomes de fonte a oferecer, além da padrão, da com serifa e da monoespaçada.
///
/// As classes são `.subtitlestyle-*`, e as cores, as mesmas `--player-*` do player quando ele a
/// embrulha; fora dele, as do tema.
use serde_json::{Map, Value, json};

use crate::component::{Component, Context, Template};
use crate::video::estilo::completar;

pub struct SubtitleStyle;

/// `− 100% +`, com os três juntos.
fn passo(campo: &str, quanto: &str, valor: &str) -> String {
    format!(
        r#"
      row(class = subtitlestyle-row, width = fill, align_y = center) {{
        text(t("glacier.player.style.{campo}"), class = subtitlestyle-label)
        space(width = fill)
        button("−", class = subtitlestyle-step, on_click = "soma:{{value}}|{{on_change}}|{campo}|-{quanto}", :aria_label = t("glacier.player.style.less", name = t("glacier.player.style.{campo}")))
        container(class = subtitlestyle-number, align_x = center) {{ text({valor}, class = subtitlestyle-label) }}
        button("+", class = subtitlestyle-step, on_click = "soma:{{value}}|{{on_change}}|{campo}|{quanto}", :aria_label = t("glacier.player.style.more", name = t("glacier.player.style.{campo}")))
      }}"#
    )
}

/// Botões em que um está escolhido. `opcoes`: o valor, e o texto ou nada (uma cor).
fn escolha(campo: &str, padrao: &str, opcoes: &[(&str, &str)]) -> String {
    let botoes: String = opcoes
        .iter()
        .map(|(valor, frase)| {
            let ligado = format!(r#"(value_of(@value, "{campo}") ?? "{padrao}") == "{valor}""#);
            let acao = format!(r#"on_click = "poe:{{value}}|{{on_change}}|{campo}|{valor}""#);
            if frase.is_empty() {
                format!(
                    "\nbutton(\"\", class = subtitlestyle-color, :class.subtitlestyle-color--on = {ligado}, background = \"{valor}\", {acao}, aria_label = \"{valor}\")"
                )
            } else {
                format!(
                    "\nbutton(t(\"glacier.player.style.{frase}\"), class = subtitlestyle-choice, :class.subtitlestyle-choice--on = {ligado}, {acao})"
                )
            }
        })
        .collect();
    format!(
        r#"
      row(class = subtitlestyle-row, width = fill, align_y = center) {{
        text(t("glacier.player.style.{campo}"), class = subtitlestyle-label)
        space(width = fill)
        row(class = subtitlestyle-group, align_y = center) {{ {botoes} }}
      }}"#
    )
}

fn liga(campo: &str) -> String {
    format!(
        r#"
      row(class = subtitlestyle-row, width = fill, align_y = center) {{
        text(t("glacier.player.style.{campo}"), class = subtitlestyle-label)
        space(width = fill)
        toggle(:checked = "{{value}}.{campo}", on_toggle = "liga:{{value}}|{{on_change}}|{campo}", :aria_label = t("glacier.player.style.{campo}"))
      }}"#
    )
}

const TEMPLATE: &str = r##"
component {
  props {
    value: string = "glacier_subtitle_style"
    sample: any = true
    fonts: any = ""
    on_change: action = ""
  }
  column(width = fill, class = subtitlestyle) {
    style(global = true) {
      .subtitlestyle { spacing: 6; }
      .subtitlestyle-sample { height: 92; }
      .subtitlestyle-row { height: 30; spacing: 0; }
      .subtitlestyle-group { spacing: 4; }
      .subtitlestyle-label { size: 13; }
      .subtitlestyle-number { width: 52; }
      .subtitlestyle-step { width: 28; text_align: center; padding: 3 0; size: 14; border_width: 0; border_radius: 4; background: #8080803D; }
      .subtitlestyle-step:hover { background: #80808066; }
      .subtitlestyle-choice { padding: 4 8; size: 12; border_width: 0; border_radius: 4; background: #8080803D; }
      .subtitlestyle-choice:hover { background: #80808066; }
      .subtitlestyle-choice--on { background: #80808066; color: var(--player-accent, var(--primary, #4C9AFF)); }
      .subtitlestyle-color { width: 22; height: 22; padding: 0; border_radius: 11; border_width: 2; border_color: #80808080; }
      .subtitlestyle-color--on { border_color: var(--player-accent, var(--primary, #4C9AFF)); border_width: 3; }
    }
    if @sample {
      subtitlesample(
        :text = @sample == true ? t("glacier.player.style.sample") : @sample,
        :subtitle_style = value_of(@value),
        class = subtitlestyle-sample,
      )
    }
    %TAMANHO%
    %COR%
    %FONTE%
    if @fonts {
      flow(spacing = 4) {
        each @fonts as nome {
          button(
            @nome,
            class = subtitlestyle-choice,
            :class.subtitlestyle-choice--on = value_of(@value, "font") == @nome,
            on_click = "poe:{value}|{on_change}|font|{nome}",
          )
        }
      }
    }
    %NEGRITO%
    %CONTORNO%
    %FUNDO%
    %POSICAO%
    %AUTOR%
    row(width = fill) {
      space(width = fill)
      button(t("glacier.player.style.reset"), class = subtitlestyle-choice, on_click = "zera:{value}|{on_change}")
    }
  }
}
"##;

fn template() -> String {
    let valor = |campo: &str, padrao: &str| format!(r#"value_of(@value, "{campo}") ?? {padrao}"#);
    let tamanho = format!("percent({})", valor("size", "1"));
    TEMPLATE
        .replace("%TAMANHO%", &passo("size", "0.1", &tamanho))
        .replace(
            "%COR%",
            &escolha(
                "color",
                "#FFFFFF",
                &[
                    ("#FFFFFF", ""),
                    ("#FFE55C", ""),
                    ("#8FE388", ""),
                    ("#7FD8FF", ""),
                    ("#FFB08A", ""),
                    ("#BFBFBF", ""),
                ],
            ),
        )
        .replace(
            "%FONTE%",
            &escolha(
                "font",
                "",
                &[
                    ("", "font_default"),
                    ("serif", "font_serif"),
                    ("mono", "font_mono"),
                ],
            ),
        )
        .replace("%NEGRITO%", &liga("bold"))
        .replace(
            "%CONTORNO%",
            &passo("outline", "0.5", &valor("outline", "2.5")),
        )
        .replace(
            "%FUNDO%",
            &escolha(
                "background",
                "#00000000",
                &[
                    ("#00000000", "none"),
                    ("#00000080", "half"),
                    ("#000000", "full"),
                ],
            ),
        )
        .replace(
            "%POSICAO%",
            &passo("position", "5", &valor("position", "100")),
        )
        .replace("%AUTOR%", &liga("override"))
}

impl Component for SubtitleStyle {
    fn name(&self) -> &str {
        "SubtitleStyle"
    }

    fn template(&self) -> Template {
        Template::Inline(template())
    }

    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
        // `soma:estilo|salvar|size|0.1`: a chave e o `on_change` viajam na ação, porque o
        // `update` não vê as props.
        let Some((verbo, resto)) = action.split_once(':') else {
            return;
        };
        let mut partes = resto.splitn(4, '|');
        let chave = partes.next().unwrap_or_default().trim();
        let avisa = partes.next().unwrap_or_default();
        if chave.is_empty() {
            return;
        }
        let mut registro = completar(ctx.get(chave).map_or("", String::as_str));
        if verbo == "zera" {
            registro = completar("");
            return gravar(ctx, chave, registro, avisa);
        }
        let (Some(campo), dado) = (partes.next(), partes.next().unwrap_or_default()) else {
            return;
        };
        let (de, ate) = match campo {
            "size" => (0.5, 3.0),
            "outline" => (0.0, 8.0),
            _ => (0.0, 100.0),
        };
        let novo = match verbo {
            "poe" => json!(dado),
            "liga" => json!(match value {
                Some(v) => v == "true",
                None => registro[campo] != json!(true),
            }),
            "soma" => {
                let atual = match &registro[campo] {
                    Value::String(s) => s.parse().unwrap_or(de),
                    v => v.as_f64().unwrap_or(de),
                };
                let n = (atual + dado.parse::<f64>().unwrap_or(0.0)).clamp(de, ate);
                let n = (n * 100.0).round() / 100.0;
                if n.fract() == 0.0 {
                    json!(n as i64)
                } else {
                    json!(n)
                }
            }
            _ => return,
        };
        registro.insert(campo.to_string(), novo);
        gravar(ctx, chave, registro, avisa);
    }
}

fn gravar(ctx: &mut Context, chave: &str, registro: Map<String, Value>, avisa: &str) {
    let texto = Value::Object(registro).to_string();
    ctx.set_tagged(chave, texto.clone(), Some(crate::ctx_types::Tag::Json));
    ctx.run_action(avisa, texto);
}
