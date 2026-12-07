//! Identidade por `key`, `match` e `computed` numa tela só, em MVVM (`lista.component.gv`, `linha.component.gv`,
//! `models/servicos.luau`).
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --example derivados`
//!
//! Abra os detalhes de um serviço, use "Inverter" e "Adicionar no topo": o que
//! estava aberto acompanha o serviço, não a posição.

fn main() {
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/derivados/app.gv")
        .run();
}
