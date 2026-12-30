//! O `video` dentro da janela: tocar um arquivo, controlar pelo markup e pelo Luau, tela cheia,
//! e a sessão que fecha quando a tela sai.
//!
//! Rodar: `cargo run --release --example video --features video -- filme.mkv`
//! (sem arquivo, há um botão para escolher). Precisa da libmpv na máquina; sem ela o app abre e
//! diz o que instalar.
//!
//! Um endereço da internet só toca com `--rede` na frente. Quantas vezes a `view` roda enquanto
//! toca: `GLACIER_PERF=1`.
//!
//! Testar: `GLACIER_TEST=examples/video/tests cargo run --example video --features video`

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    let rede = args.next_if(|a| a == "--rede").is_some();
    let arquivo = args.next().unwrap_or_default();
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/video/app.gv")
        .lua_extension(move |lua: &glacier_ui::mlua::Lua| {
            lua.globals().set("REDE", rede)?;
            lua.globals().set("ARQUIVO", arquivo.as_str())
        })
        .run();
}
