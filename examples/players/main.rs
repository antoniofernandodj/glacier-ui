//! O player pronto (`videoplayer`) e três com outra personalidade, feitos com as mesmas peças
//! públicas: `video`, `seekbar`, `idlearea`, `flash`, os ícones `glacier:…` e as ações `video.*`.
//!
//! Rodar: `cargo run --release --example players --features video -- filme.mkv`
//! (sem arquivo, há um botão para escolher). Precisa da libmpv na máquina. Um endereço da
//! internet só toca com `--rede` na frente.
//!
//! Testar: `GLACIER_TEST=examples/players/tests cargo run --example players --features video`

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let rede = args.next_if(|a| a == "--rede").is_some();
    let arquivo = args.next().unwrap_or_default();
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/players/app.gv")
        .lua_extension(move |lua: &glacier_ui::mlua::Lua| {
            lua.globals().set("REDE", rede)?;
            lua.globals().set("ARQUIVO", arquivo.as_str())
        })
        .run();
}
