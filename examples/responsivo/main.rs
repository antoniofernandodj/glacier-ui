//! Layout responsivo no Glacier: rearranjo pelo `.gss`, estrutura pelo `.gv`,
//! breakpoints com nome, plataforma, área segura e evento de app.
//!
//! Rode com: `cargo run --example responsivo --features glacier-ui/android`
//! (num celular, o `safearea` usa os insets nativos; no desktop eles são zero).

use glacier_ui::GlacierDaemon;

fn main() -> iced::Result {
    GlacierDaemon::new()
        .main_template("examples/responsivo/app.gv")
        .run()
}
