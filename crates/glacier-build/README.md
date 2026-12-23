# glacier-build

Helpers para o `build.rs` de um app glacier-ui. Use como `[build-dependencies]`. Só com
`compile_views` e `sync_deps`, `default-features = false` dispensa a biblioteca de imagens.

```rust
fn main() {
    // Bibliotecas de UI (`deps` do glacier.jsonc): baixa as que faltam em `.glacier/libs/`.
    // Falha é aviso em desenvolvimento e erro em release; com tudo em dia, não usa a rede.
    glacier_build::sync_deps();
    // No release, os textos e as expressões dos `.gv` viram código Rust; em desenvolvimento
    // a tela segue interpretada, com hot-reload. O `main` entrega o resultado:
    // `GlacierDaemon::new().compiled_views(glacier_ui::compiled_views!())`.
    glacier_build::compile_views(&["views"]);
    // Logos: copia `assets/logos/**` para `$OUT_DIR/logos/**`, reduzindo os raster a 96 px.
    glacier_build::stage_images("assets/logos", "logos", 96);
    // `cargo install` grava o .desktop e os ícones de `packaging/` em ~/.local/share.
    glacier_build::desktop_on_cargo_install("meuapp", "packaging", "MEUAPP_INSTALL_DESKTOP");
    // Windows: ícone e versão do .exe a partir de um .rc que usa MEUAPP_VER_COMMA / MEUAPP_VER_STR.
    glacier_build::windows_resource("assets/meuapp.rc", "MEUAPP", &["assets/meuapp.ico"]);
}
```

O embutir em si continua sendo `glacier_ui::embed_dirs!` (por exemplo
`"logos/" => "$OUT_DIR/logos"`).
