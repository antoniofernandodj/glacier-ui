//! O `subtitle_style`: a aparência da legenda, num registro que o app guarda.
//!
//! ```json
//! { "size": 1, "color": "#FFFFFF", "font": "", "bold": false, "outline": 2.5,
//!   "outline_color": "#000000", "background": "#00000000", "position": 100, "override": false }
//! ```
//!
//! Um campo que falta vale o padrão: um registro guardado por uma versão antiga segue servindo.

use serde_json::{Map, Value, json};

#[derive(Debug, Clone, PartialEq)]
pub struct EstiloDaLegenda {
    /// `1.0` é o normal.
    pub tamanho: f64,
    /// Vermelho, verde, azul e opacidade.
    pub cor: [u8; 4],
    pub fonte: String,
    pub negrito: bool,
    pub contorno: f64,
    pub cor_do_contorno: [u8; 4],
    pub fundo: [u8; 4],
    /// `100` é o pé da imagem, `0` é o alto.
    pub posicao: f64,
    pub sobre_o_autor: bool,
}

impl Default for EstiloDaLegenda {
    fn default() -> Self {
        Self::do_registro(&padrao())
    }
}

/// O registro com todos os campos, no valor de fábrica.
pub(crate) fn padrao() -> Map<String, Value> {
    let Value::Object(o) = json!({
        "size": 1, "color": "#FFFFFF", "font": "", "bold": false, "outline": 2.5,
        "outline_color": "#000000", "background": "#00000000", "position": 100, "override": false,
    }) else {
        unreachable!()
    };
    o
}

/// O registro escrito em `texto`, completado com o padrão. O que não é um registro é o padrão.
pub(crate) fn completar(texto: &str) -> Map<String, Value> {
    let mut o = padrao();
    if let Ok(Value::Object(dado)) = serde_json::from_str(texto) {
        for (k, v) in dado {
            if o.contains_key(&k) {
                o.insert(k, v);
            } else {
                super::avisar_uma_vez(&format!(
                    "subtitle_style não conhece o campo {k:?}; os aceitos: size, color, font, bold, outline, outline_color, background, position, override"
                ));
            }
        }
    }
    o
}

impl EstiloDaLegenda {
    pub fn ler(texto: &str) -> Self {
        Self::do_registro(&completar(texto))
    }

    fn do_registro(o: &Map<String, Value>) -> Self {
        // Um campo de texto entrega `"1.5"`, e um `slider`, `1.5`.
        let texto = |k: &str| match &o[k] {
            Value::String(s) => s.trim().to_string(),
            v => v.to_string(),
        };
        let numero = |k: &str, padrao: f64| {
            let n = texto(k).parse::<f64>().ok();
            n.filter(|n| n.is_finite()).unwrap_or(padrao)
        };
        let cor = |k: &str, padrao: [u8; 4]| {
            let c = crate::widget::parse_hex_color(&texto(k));
            c.map_or(padrao, |c| c.into_rgba8())
        };
        Self {
            tamanho: numero("size", 1.0).clamp(0.25, 4.0),
            cor: cor("color", [255; 4]),
            fonte: texto("font"),
            negrito: texto("bold") == "true",
            contorno: numero("outline", 2.5).clamp(0.0, 10.0),
            cor_do_contorno: cor("outline_color", [0, 0, 0, 255]),
            fundo: cor("background", [0; 4]),
            posicao: numero("position", 100.0).clamp(0.0, 100.0),
            sobre_o_autor: texto("override") == "true",
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn o_que_falta_vale_o_padrao() {
        assert_eq!(EstiloDaLegenda::ler(""), EstiloDaLegenda::default());
        assert_eq!(EstiloDaLegenda::ler("[1]"), EstiloDaLegenda::default());
        let e = EstiloDaLegenda::ler(
            r##"{"size": "1.5", "color": "#FFFF00", "bold": true, "outline": 99, "x": 1}"##,
        );
        assert_eq!(
            (e.tamanho, e.cor, e.negrito, e.contorno, e.posicao),
            (1.5, [255, 255, 0, 255], true, 10.0, 100.0)
        );
    }
}
