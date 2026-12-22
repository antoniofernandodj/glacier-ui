//! Uma **biblioteca de UI** só de markup, importada por `@ui-kit/…`.
//!
//! A biblioteca fica em `libs/ui-kit/` (num app, `.glacier/libs/`, onde o
//! `glacier add usuario/repo` a põe). O app e ela usam os mesmos nomes de classe
//! (`titulo`) e de componente (`Selo`), e nenhum alcança o do outro.
//!
//! Rode com: `cargo run --example biblioteca`. Apague `libs/ui-kit` e rode de novo
//! para ver o aviso que entra no lugar de um componente não baixado.

use glacier_ui::GlacierDaemon;

fn main() -> iced::Result {
    GlacierDaemon::new()
        .libs("examples/biblioteca/libs")
        .main_template("examples/biblioteca/app.gv")
        .run()
}
