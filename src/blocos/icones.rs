//! Os ícones que o motor traz: `svg(source = "glacier:play")`, em qualquer tela. São brancos, e o
//! `color` do nó os pinta.

/// O prefixo do `source` de um ícone do motor.
pub const PREFIXO: &str = "glacier:";

macro_rules! icones {
    ($($nome:literal),* $(,)?) => {
        /// Os nomes que existem, em ordem.
        pub const NOMES: &[&str] = &[$($nome),*];

        fn svg(nome: &str) -> Option<&'static [u8]> {
            match nome {
                $($nome => Some(include_bytes!(concat!("icones/", $nome, ".svg")).as_slice()),)*
                _ => None,
            }
        }
    };
}

icones!(
    "audio",
    "check",
    "close",
    "exit-fullscreen",
    "forward",
    "fullscreen",
    "muted",
    "next",
    "pause",
    "pip",
    "play",
    "previous",
    "replay",
    "rewind",
    "settings",
    "speed",
    "stop",
    "subtitles",
    "volume",
    "volume-low",
);

/// O SVG de `glacier:<nome>`. `None` se `source` é um arquivo do app; um nome que não existe é um
/// aviso, e um desenho vazio.
pub(crate) fn embutido(source: &str) -> Option<&'static [u8]> {
    let nome = source.trim().strip_prefix(PREFIXO)?;
    Some(svg(nome).unwrap_or_else(|| {
        eprintln!(
            "[glacier-ui] não há o ícone `{source}`; os que existem: {}",
            NOMES.join(", ")
        );
        b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\"/>"
    }))
}
