//! Blocos de construção que nasceram com o player, e servem a qualquer tela: a barra de posição
//! ([`seekbar`]), a área que percebe o ponteiro parado ([`idle`]), o aviso que some sozinho
//! ([`flash`]), a que recebe um arquivo solto ([`solta`]) e os ícones do motor ([`icones`]).
//!
//! Nenhum deles sabe o que é um vídeo. O `videoplayer` é uma montagem destas peças em markup, e um
//! app monta a dele com as mesmas.

pub(crate) mod flash;
pub mod icones;
pub(crate) mod idle;
pub(crate) mod seekbar;
pub(crate) mod solta;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod testes;

/// O nó `seekbar` como o `.gv` o escreveu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeekbarNode {
    /// Segundos, em texto: todo atributo aceita um dado.
    pub position: String,
    pub duration: String,
    /// Um número, ou a lista de trechos `[[de, até], …]`.
    pub buffered: String,
    /// O NOME da chave que recebe o tempo sob o ponteiro.
    pub hover: String,
    pub on_seek: String,
    /// O `on_seek` também durante o arrasto: um volume, e não a posição de um filme.
    pub live: String,
    pub color: Option<String>,
}

/// O nó `idlearea` como o `.gv` o escreveu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct IdleNode {
    /// O NOME da chave que diz se está parado.
    pub idle: String,
    /// Milissegundos.
    pub after: String,
    /// Enquanto for verdade, nunca fica parado.
    pub hold: String,
    pub hide_cursor: String,
    pub on_idle: String,
    pub on_active: String,
}

/// O nó `filedrop` como o `.gv` o escreveu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileDropNode {
    /// As extensões; vazio aceita qualquer arquivo.
    pub accepts: String,
    /// O NOME da chave que diz se há um arquivo sobre a janela.
    pub over: String,
    pub on_drop: String,
}

/// Um número escrito como texto; o que não é número vale zero.
pub(crate) fn numero(s: &str) -> f64 {
    s.trim()
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
        .unwrap_or(0.0)
}

/// O `buffered` de uma `seekbar`: até onde (um número), ou os trechos (`[[0, 30], [50, 80]]`), que
/// saem em ordem e sem os vazios.
pub(crate) fn trechos(s: &str) -> Vec<(f64, f64)> {
    let mut v = match s.trim_start().starts_with('[') {
        true => serde_json::from_str::<Vec<(f64, f64)>>(s).unwrap_or_default(),
        false => vec![(0.0, numero(s))],
    };
    v.retain(|(de, ate)| ate > de);
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Segundos como um relógio: `2:03`, ou `1:02:03` a partir de uma hora. É o `duration(…)` da
/// linguagem.
pub fn relogio(segundos: f64) -> String {
    let s = if segundos.is_finite() {
        segundos.abs() as u64
    } else {
        0
    };
    let sinal = if segundos < 0.0 && s > 0 { "-" } else { "" };
    let (h, m, s) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{sinal}{h}:{m:02}:{s:02}")
    } else {
        format!("{sinal}{m}:{s:02}")
    }
}
