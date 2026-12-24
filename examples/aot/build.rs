fn main() {
    // No release (ou com `GLACIER_AOT=1`), os textos e as expressões de `views/` viram código Rust.
    glacier_build::compile_views(&["views"]);
}
