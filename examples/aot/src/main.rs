//! Telas interpretadas no debug, compiladas no release. O selo no alto da janela diz qual dos
//! dois está valendo; o resto da tela tem de ser igual nos dois.
//!
//! ```sh
//! cargo run -p exemplo-aot                  # interpretado, com hot-reload
//! cargo run -p exemplo-aot --release        # compilado, com as telas dentro do binário
//! GLACIER_AOT=1 cargo run -p exemplo-aot    # compilado no debug
//! GLACIER_AOT=0 cargo run -p exemplo-aot --release   # interpretado no release
//! ```
//!
//! - `GLACIER_PERF=1` imprime o custo de cada quadro. Ligue o "Ao vivo" e compare o
//!   `dispatch` dos dois modos, os dois em `--release`.
//! - `cargo build -p exemplo-aot --release -vv` lista os textos compilados por arquivo.
//! - Com `GLACIER_AOT=1` no debug, edite um texto de `views/pedidos.component.gv` com a janela
//!   aberta: o texto novo não foi compilado, então o interpretador assume só ele.

use glacier_ui::GlacierDaemon;

fn main() -> glacier_ui::iced::Result {
    // Os caminhos de `views/` valem de qualquer pasta de onde o `cargo run` seja chamado.
    if let Err(e) = std::env::set_current_dir(env!("CARGO_MANIFEST_DIR")) {
        eprintln!("{}: {e}", env!("CARGO_MANIFEST_DIR"));
    }

    let telas = glacier_ui::compiled_views!();
    let textos = telas.len() as i64;
    let compilado = textos > 0 && std::env::var("GLACIER_AOT").as_deref() != Ok("0");

    let daemon = GlacierDaemon::new().compiled_views(telas);

    // No release as telas vão no binário; no debug ficam no disco, que é o que dá o hot-reload.
    #[cfg(not(debug_assertions))]
    let daemon = daemon.assets(std::sync::Arc::new(glacier_ui::embed_dirs! {
        "views/" => "$CARGO_MANIFEST_DIR/views",
    }));

    daemon
        .main_template("views/app.gv")
        .main(move |motor| {
            motor.define_value("compilado", compilado);
            motor.define_value("textos", textos);
        })
        .run()
}
