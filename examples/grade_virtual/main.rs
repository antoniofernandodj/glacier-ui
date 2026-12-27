//! `flow(virtualize = …, item_width = …)`: cinco mil cartões numa grade que quebra linha, e só
//! os que aparecem são montados.
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --release --example grade_virtual`
//! Medir: `GLACIER_PERF=1` na frente, e role a lista. Use `--release`: sem GPU e sem otimização,
//! só o desenho já toma centenas de milissegundos por quadro.
//!
//! Mude a largura da janela: as colunas se refazem. Clique num cartão para marcá-lo; a marca
//! segue o cartão quando ele sai da tela e volta.

fn main() {
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/grade_virtual/app.gv")
        .run();
}
