//! A verdade vem do tipo (0.172): falso é `false`, `0`, nulo/ausente, lista ou
//! objeto vazio e o texto `""`. Digite no campo `0` ou `false` e veja a tela
//! continuar "ligada" — é um texto não vazio. Ver docs/LINGUAGEM.md.
//!
//!   WGPU_BACKEND=gl cargo run --example verdade_pelo_tipo

use glacier_ui::GlacierDaemon;

fn main() -> iced::Result {
    GlacierDaemon::new()
        .main_template("examples/verdade_pelo_tipo/app.gv")
        .run()
}
