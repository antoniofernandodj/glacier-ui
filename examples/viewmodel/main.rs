//! ViewModel com escopo: estado, derivados, validação e comandos por instância
//! (ver `dominios.vm.luau`).
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --example viewmodel`
//! Testar: `GLACIER_TEST=examples/viewmodel/tests cargo run --example viewmodel`

fn main() {
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/viewmodel/app.gv")
        .run();
}
