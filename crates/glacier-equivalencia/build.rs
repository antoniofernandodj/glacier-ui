//! Compila todo `.gv` do repositório, mais expressões geradas ao acaso (semente fixa).

use glacier_markup::aot::Coleta;
use std::path::{Path, PathBuf};

#[path = "src/gerador.rs"]
mod gerador;

fn gvs(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            gvs(&p, out);
        } else if p.extension().is_some_and(|e| e == "gv") {
            out.push(p);
        }
    }
}

fn main() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut c = Coleta::default();
    let mut arquivos = Vec::new();
    for d in ["examples", "crates/glacier-cli/templates"] {
        println!("cargo:rerun-if-changed={}", raiz.join(d).display());
        gvs(&raiz.join(d), &mut arquivos);
    }
    println!("cargo:rerun-if-changed=src/gerador.rs");
    println!("cargo:rerun-if-changed=src/tela.gv");
    arquivos.push(PathBuf::from("src/tela.gv"));
    arquivos.sort();
    for a in &arquivos {
        let src = gerador::sem_marcadores(&std::fs::read_to_string(a).unwrap());
        if let Err(e) = c.gv(&src) {
            panic!("{}: {e}", a.display());
        }
    }
    let ao_acaso = gerador::textos();
    for t in &ao_acaso {
        c.texto(t);
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    std::fs::write(out.join("telas.rs"), c.gera("glacier_ui")).unwrap();
}
