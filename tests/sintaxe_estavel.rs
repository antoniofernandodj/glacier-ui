//! A política de estabilidade da sintaxe (`docs/LINGUAGEM.md`, "Estabilidade"):
//! os `.gv` de `tests/sintaxe_estavel/` estão na escrita atual e têm de continuar
//! parseando sem aviso e sem nada que o `glacier fmt --migrate` reescreva. Uma
//! mudança que quebre um deles é quebra de sintaxe: só com uma versão menor
//! inteira de aviso, o `fmt --migrate` pronto e nota no CHANGELOG.

use glacier_ui::UiNode;

fn fixos() -> Vec<(std::path::PathBuf, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sintaxe_estavel");
    let mut out: Vec<_> = std::fs::read_dir(&dir)
        .expect("tests/sintaxe_estavel")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "gv"))
        .map(|p| {
            let src = std::fs::read_to_string(&p).expect("ler");
            (p, src)
        })
        .collect();
    out.sort();
    assert!(out.len() >= 3, "faltam os .gv fixos: {out:?}");
    out
}

#[test]
fn os_gv_fixos_parseiam() {
    for (p, src) in fixos() {
        let nome = p.display().to_string();
        if let Err(e) = UiNode::parse_gv_in(&src, Some(&nome)) {
            panic!("{nome}: a sintaxe estável deixou de parsear: {e}");
        }
    }
}

#[test]
fn os_gv_fixos_nao_tem_forma_a_migrar() {
    for (p, src) in fixos() {
        let (novo, trocas) = glacier_ui::ferramentas::migrar_gv(&src);
        assert_eq!(
            trocas,
            0,
            "{}: o fmt --migrate reescreveria:\n{novo}",
            p.display()
        );
        let props: std::collections::HashSet<String> = ["abrir".to_string()].into();
        let (_, trocas) = glacier_ui::ferramentas::migrar_props_de_acao(&src, &props);
        assert_eq!(trocas, 0, "{}: ação solta numa prop", p.display());
    }
}
