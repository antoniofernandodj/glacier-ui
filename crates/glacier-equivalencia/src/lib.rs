//! O teste de equivalência das telas compiladas (F6.2 do
//! `docs/PLANO_TELA_TIPADA_E_AOT.md`). Tudo está em `tests/`; aqui fica o que o `build.rs`
//! gerou.

pub mod gerador;

/// Todo texto de todo `.gv` do repositório, compilado.
pub static TELAS: fn() -> &'static [glacier_ui::aot::Texto] =
    || include!(concat!(env!("OUT_DIR"), "/telas.rs"));
