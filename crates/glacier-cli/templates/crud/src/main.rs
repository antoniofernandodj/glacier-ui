//! Lista editável (model/view) — uma `tableview` ligada a um array do
//! contexto, com Novo/Editar/Excluir via `prompt{}` e `confirm{}` da camada
//! Luau. Os dados vivem em memória (`views/scripts/state.luau`).
//! `src/main.rs` é só a casca: registra `views/app.gv` automaticamente e
//! abre a janela.

use glacier_ui::GlacierDaemon;

fn main() -> glacier_ui::iced::Result {
    GlacierDaemon::new()
        .compiled_views(glacier_ui::compiled_views!())
        .run()
}
