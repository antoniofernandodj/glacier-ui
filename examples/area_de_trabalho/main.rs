//! Uma área de trabalho: ícones e um bloco na mesma grade (`surface`), seleção
//! por laço e teclado, um arrasto com destino (`draggable`/`dropzone`), renomear
//! que confirma ao clicar fora e um painel com `lazy_import`.
//!
//! Rode com: `cargo run --example area_de_trabalho`

use glacier_ui::GlacierDaemon;

fn main() -> iced::Result {
    GlacierDaemon::new()
        .main_template("examples/area_de_trabalho/app.gv")
        .run()
}
