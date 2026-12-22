//! O exemplo `biblioteca` com a pasta das libs em disco: `definir_raiz` e hot-reload.
//! Um teste só, num binário só dele: a raiz é configuração do processo.

use glacier_ui::parser::NodeType;
use glacier_ui::{EngineMessage, GlacierUI, UiNode};
use std::path::Path;

fn copia(de: &Path, para: &Path) {
    std::fs::create_dir_all(para).unwrap();
    for e in std::fs::read_dir(de).unwrap().flatten() {
        let alvo = para.join(e.file_name());
        if e.path().is_dir() {
            copia(&e.path(), &alvo);
        } else {
            std::fs::copy(e.path(), alvo).unwrap();
        }
    }
}

/// Grava com data no futuro: a resolução do relógio do disco pode ser grossa.
fn grava(p: &Path, texto: &str) {
    std::fs::write(p, texto).unwrap();
    let quando = std::time::SystemTime::now() + std::time::Duration::from_secs(5);
    let f = std::fs::File::options().append(true).open(p).unwrap();
    f.set_modified(quando).unwrap();
}

fn textos(m: &mut GlacierUI) -> Vec<(String, Option<String>)> {
    fn anda(n: &UiNode, out: &mut Vec<(String, Option<String>)>) {
        if let NodeType::Text { content, color, .. } = &n.kind {
            out.push((content.clone(), color.clone()));
        }
        n.children.iter().for_each(|c| anda(c, out));
    }
    let mut out = Vec::new();
    anda(m.evaluated("tela").unwrap(), &mut out);
    out
}

#[test]
fn exemplo_biblioteca_abre_e_recarrega_sem_vazar() {
    let raiz = Path::new(env!("CARGO_TARGET_TMPDIR")).join("libs");
    copia(Path::new("examples/biblioteca/libs"), &raiz);
    glacier_ui::bibliotecas::definir_raiz(raiz.to_str().unwrap());

    // O que o `main.rs` do exemplo faz no builder do daemon.
    glacier_ui::i18n::load_dir(Path::new("examples/biblioteca/locales")).unwrap();
    glacier_ui::i18n::set_active("pt-BR").unwrap();
    let mut m = GlacierUI::new();
    m.register_app("examples/biblioteca/app.gv").unwrap();
    let t = |s: &str, c: Option<&str>| (s.to_string(), c.map(str::to_string));
    let mut marca = "#A6E3A1";
    let esperado = |cor: &str, selo: &str, marca: &str| {
        vec![
            t("O título do app", Some("#CDD6F4")),
            t("o Selo do app", Some("#CDD6F4")),
            t("Requisições", Some(cor)),
            t("1.234.567", None),
            t("últimos 7 dias", None),
            // A frase que o app trocou no catálogo dele.
            t("fonte: servidor de produção", None),
            t(selo, Some(marca)),
        ]
    };
    assert_eq!(
        textos(&mut m),
        esperado("#89B4FA", "o Selo da biblioteca", marca)
    );

    // Trocar o idioma: a biblioteca tem o dela em inglês, e a troca do app era só em pt.
    let _ = m.dispatch(&EngineMessage::LocaleChanged("en".into()));
    let em_ingles: Vec<String> = textos(&mut m).into_iter().map(|(s, _)| s).collect();
    assert_eq!(em_ingles[4..6], ["last 7 days", "source: library"]);
    let _ = m.dispatch(&EngineMessage::LocaleChanged("pt-br".into()));

    let comp = raiz.join("ui-kit/components");
    grava(&comp.join("stat_card.gss"), ".titulo { color: #ABCDEF; }");
    let selo = std::fs::read_to_string(comp.join("selo.gv")).unwrap();
    grava(
        &comp.join("selo.gv"),
        &selo.replace("o Selo da", "outro Selo da"),
    );
    m.check_reload();
    assert_eq!(
        textos(&mut m),
        esperado("#ABCDEF", "outro Selo da biblioteca", marca)
    );

    // A folha comum recarrega em quem a usa.
    marca = "#FEDCBA";
    grava(
        &raiz.join("ui-kit/styles/tokens.gss"),
        ":root { --marca: #FEDCBA; } .marca { color: var(--marca); }",
    );
    m.check_reload();
    assert_eq!(
        textos(&mut m),
        esperado("#ABCDEF", "outro Selo da biblioteca", marca)
    );

    // Um arquivo que passou a querer o app inteiro: fica a versão anterior.
    grava(
        &comp.join("selo.gv"),
        "component { resources { style(global = true) { .titulo { color: #FF0000; } } } text(\"x\") }",
    );
    m.check_reload();
    assert_eq!(
        textos(&mut m),
        esperado("#ABCDEF", "outro Selo da biblioteca", marca)
    );
}
