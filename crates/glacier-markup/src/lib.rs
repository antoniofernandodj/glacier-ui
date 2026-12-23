//! A linguagem `.gv` do glacier-ui: do texto ao XML interno ([`gv`]), as expressões
//! ([`expr`]) e o compilador das telas ([`aot`]).
//!
//! Separado do motor para o `build.rs` de um app ler um `.gv` sem compilar o `iced` nem o
//! Luau. **É um crate interno**: o que é público aqui é público para o motor e para o
//! `glacier-build`, e muda sem aviso entre versões. Quem escreve um app usa `glacier_ui`.
#![allow(clippy::result_large_err)]

pub mod aot;
pub mod bindings;
pub mod error;
pub mod expr;
pub mod gv;
pub mod texto;
pub mod tipos;
pub mod viewmodel;
