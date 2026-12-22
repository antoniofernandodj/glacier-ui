//! `glacier add` e `glacier deps`: as bibliotecas de UI do projeto. O trabalho está
//! no crate `glacier-deps`, que o `build.rs` do app também usa; aqui ficam os
//! argumentos e o que se diz a quem chamou.

use std::io;
use std::path::Path;
use std::time::Duration;

use glacier_deps::{Baixada, Projeto};

use crate::prompt::Estilo;
use crate::serve::raiz_do_projeto;

fn erro(m: impl Into<String>) -> io::Error {
    io::Error::other(m.into())
}

pub fn adicionar(e: &Estilo, argv: Vec<String>) -> io::Result<()> {
    let [pedido] = argv.as_slice() else {
        return Err(erro(
            "uso: `glacier add dono/repo` (ou `dono/repo.git@v1.2.0`)",
        ));
    };
    let projeto = Projeto::new(raiz_do_projeto()?);
    let b = projeto.adicionar(pedido).map_err(erro)?;
    contar(e, &b);

    let componentes = projeto.componentes(&b.nome);
    if !componentes.is_empty() {
        println!("\n  Importe no `resources` da tela:\n");
        for c in componentes.iter().take(8) {
            println!(
                "    link(rel = import, href = \"{c}\", as = {})",
                nome_de_tag(c)
            );
        }
        if componentes.len() > 8 {
            println!("    … e mais {}", componentes.len() - 8);
        }
    }
    println!(
        "\n  {}",
        e.fraco("commite `.glacier/` e o `glacier.jsonc`: com a cópia no repositório, o build não usa a rede")
    );
    Ok(())
}

pub fn deps(e: &Estilo, argv: Vec<String>) -> io::Result<()> {
    let projeto = Projeto::new(raiz_do_projeto()?);
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    match args.as_slice() {
        [] => {
            let deps = projeto.deps().map_err(erro)?;
            if deps.is_empty() {
                println!("  nenhuma biblioteca. Traga uma com `glacier add dono/repo`");
                return Ok(());
            }
            let pendentes = projeto.pendentes().map_err(erro)?;
            for d in deps {
                let estado = if !pendentes.contains(&d) {
                    e.verde("ok")
                } else if projeto.presente(&d.nome) {
                    e.vermelho("outra versão — rode `glacier deps sync`")
                } else {
                    e.vermelho("não baixada — rode `glacier deps sync`")
                };
                println!("  {}  {}  {estado}", d.nome, e.fraco(&d.origem.canonica()));
            }
            Ok(())
        }
        ["sync"] => {
            let (feitas, erros) = projeto.sincronizar().map_err(erro)?;
            for b in &feitas {
                contar(e, b);
            }
            if !erros.is_empty() {
                return Err(erro(erros.join("\n  ")));
            }
            if feitas.is_empty() {
                println!("  {} tudo em dia", e.verde("▸"));
            }
            Ok(())
        }
        _ => Err(erro("uso: `glacier deps` ou `glacier deps sync`")),
    }
}

/// O sync antes de um `cargo run` da CLI, com a regra do `glacier_build::sync_deps`:
/// fora do release, uma falha é aviso.
pub fn antes_do_build(e: &Estilo, raiz: &Path, release: bool) -> io::Result<()> {
    let projeto = Projeto::new(raiz).prazo(Duration::from_secs(15));
    let marca = raiz.join("target/.glacier-deps-falhou");
    for aviso in projeto.no_build(release, false, &marca).map_err(erro)? {
        eprintln!("{} {aviso}", e.vermelho("aviso:"));
    }
    Ok(())
}

fn contar(e: &Estilo, b: &Baixada) {
    println!(
        "{} {} {}",
        e.verde("▸"),
        e.negrito(&b.nome),
        e.fraco(&format!(
            "{} ({}) → .glacier/libs/{}",
            b.origem.canonica(),
            &b.commit[..b.commit.len().min(7)],
            b.nome
        ))
    );
}

/// `@ui-kit/cards/stat-card.component.gv` → `StatCard`.
fn nome_de_tag(href: &str) -> String {
    let arquivo = href.rsplit('/').next().unwrap_or(href);
    let stem = arquivo.strip_suffix(".gv").unwrap_or(arquivo);
    let stem = stem.strip_suffix(".component").unwrap_or(stem);
    stem.split(['-', '_', '.'])
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|i| i.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::nome_de_tag;

    #[test]
    fn o_nome_da_tag_sai_do_arquivo() {
        for (href, tag) in [
            ("@ui-kit/stat_card.gv", "StatCard"),
            ("@ui-kit/cards/stat-card.component.gv", "StatCard"),
            ("@ui-kit/Selo.gv", "Selo"),
        ] {
            assert_eq!(nome_de_tag(href), tag);
        }
    }
}
