//! `@container`: o mesmo cartão em dois painéis da mesma janela, cada um respondendo ao
//! espaço que tem.
//!
//! Rodar: `WGPU_BACKEND=gl cargo run --example container`
//!
//! Os botões mudam a largura do painel lateral. Ao passar de 420, os cartões dele se
//! deitam; os da direita empilham quando sobra pouco.

fn main() {
    let _ = glacier_ui::GlacierDaemon::new()
        .main_template("examples/container/app.gv")
        .run();
}
