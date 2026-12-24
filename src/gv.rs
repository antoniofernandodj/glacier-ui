//! `.gv` — o markup de blocos do Glacier, do lado do motor.
//!
//! A gramática e o dessugar moram no `glacier-markup` ([`glacier_markup::gv`]), que o
//! `build.rs` de um app usa sem compilar o motor. Aqui fica o que lê arquivo e o que
//! entrega o resultado ao parser de [`UiNode`].

use crate::error::{Diagnostic, GlacierError, Result};
use crate::eval;
use crate::parser::UiNode;
use std::sync::Arc;

pub(crate) use glacier_markup::gv::*;
pub use glacier_markup::gv::{
    ACOES_EMBUTIDAS_COM_PREFIXO, EXTENSAO, NomeDeclarado, TipoDeNome, desugar, desugar_em,
    desugar_literal, desugar_with, eh_gv, formas_antigas_erro, formas_depreciadas,
    nomes_declarados, script_do_gv, set_formas_antigas_erro,
};

pub(crate) mod conferencia;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod tipagem;

/// O markup de um template em `UiNode`, mais o `script` que ele carregava.
///
/// `content` já é o XML interno: a leitura (ver
/// [`crate::asset_source::read_markup`]) dessugarou o `.gv` antes de chegar
/// aqui. Tira o `script`, normaliza as diretivas nuas (`else`) e parseia.
pub(crate) fn parse_markup(path: Option<&str>, content: &str) -> Result<(UiNode, Option<String>)> {
    let (markup, script) = eval::strip_script(content);
    let markup = eval::normalize_bare_directives(&markup);
    // `content` (e não `markup`) como fonte dos trechos: o erro deve mostrar a
    // linha que o autor escreveu, não a que o pré-processamento produziu.
    Ok((
        UiNode::parse_xml_with_source(&markup, content, path)?,
        script,
    ))
}

/// [`desugar`] de um arquivo do disco, como o motor o carrega: um
/// `viewmodel(src = …)` é lido ao lado dele. O [`desugar`] recebe só o texto, e
/// por isso recusa um template com ViewModel.
pub fn desugar_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    let assets: std::sync::Arc<dyn crate::asset_source::AssetSource> =
        std::sync::Arc::new(crate::asset_source::DiskAssets);
    let path = path.as_ref().to_string_lossy();
    crate::asset_source::read_markup(&assets, &path).map(std::borrow::Cow::into_owned)
}

fn leitura_de_arquivo(caminho: &std::path::Path) -> Arc<dyn crate::viewmodel::Leitura> {
    Arc::new(crate::viewmodel::ComAssets {
        assets: crate::asset_source::arc_disk(),
        caminho: caminho.to_path_buf(),
    })
}

impl UiNode {
    /// O mesmo que [`UiNode::parse_xml_in`], para um `.gv`: dessugara e
    /// entrega ao parser de XML, citando o `.gv` (não o XML gerado) nos erros.
    pub fn parse_gv_in(src: &str, file: Option<&str>) -> Result<Self> {
        let xml = match match file {
            Some(f) => desugar_em(src, f),
            None => desugar(src),
        } {
            Ok(x) => x,
            Err(d) => {
                let d = match file {
                    Some(f) => d.in_file(f, src),
                    None => d.with_source(src),
                };
                return Err(GlacierError::Xml(Box::new(d)));
            }
        };
        Self::parse_xml_with_source(&xml, src, file)
    }
}

/// [`nomes_declarados`] de um `.gv` em `caminho`: o `state` e os `computed` do ViewModel
/// dele entram como nomes do componente.
#[allow(clippy::result_large_err)] // ver `desugar`
pub(crate) fn nomes_declarados_em(
    src: &str,
    caminho: &std::path::Path,
) -> std::result::Result<Vec<NomeDeclarado>, Diagnostic> {
    nomes_declarados_com(src, leitura_de_arquivo(caminho))
}

/// [`leituras_sem_dono_com`] de um `.gv` em `caminho`.
#[allow(clippy::result_large_err)] // ver `desugar`
pub(crate) fn leituras_sem_dono_em(
    src: &str,
    caminho: &std::path::Path,
) -> std::result::Result<Vec<(u32, String)>, Diagnostic> {
    leituras_sem_dono_com(src, leitura_de_arquivo(caminho))
}

/// [`formas_depreciadas`] de um `.gv` em `caminho`, com o `.vm.luau` lido.
#[allow(clippy::result_large_err)] // ver `desugar`
pub(crate) fn formas_depreciadas_em(
    src: &str,
    caminho: &std::path::Path,
) -> std::result::Result<Vec<(u32, &'static str)>, Diagnostic> {
    formas_depreciadas_com(src, leitura_de_arquivo(caminho))
}
