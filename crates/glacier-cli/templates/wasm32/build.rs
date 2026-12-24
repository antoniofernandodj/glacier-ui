fn main() {
    // No release, os textos e as expressões de `views/` viram código Rust. Em
    // desenvolvimento a tela segue interpretada, que é o que dá o hot-reload.
    glacier_build::compile_views(&["views"]);
}
