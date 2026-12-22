//! `link(rel = stylesheet, …, scoped = true)`: a folha vale só para quem a declarou.
//!
//! Dois componentes usam a mesma classe `titulo`, cada um com a sua folha ao lado
//! do próprio `.gv`; o título da tela usa a do `app.gss`, que é global.
//!
//! Rode com: `cargo run --example estilos_escopados`

use glacier_ui::GlacierDaemon;

fn main() -> iced::Result {
    GlacierDaemon::new()
        .main_template("examples/estilos_escopados/app.gv")
        .run()
}
