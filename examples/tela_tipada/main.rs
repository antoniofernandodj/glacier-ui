//! Tipos na tela: `type`, `props` e `state` com `nome: T`, e um tipo que vem do Luau.
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --example tela_tipada`
//!
//! Para ver a conferência, troque `@servico.nome` por `@servico.nmoe` em
//! `cartao.component.gv` e rode `glacier check` nesta pasta: o erro aponta a linha e diz o
//! nome certo.

fn main() {
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/tela_tipada/app.gv")
        .run();
}
