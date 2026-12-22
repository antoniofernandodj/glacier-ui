//! `glacier check` e `--tipos` com bibliotecas de UI. Um teste só por binário: a pasta das
//! bibliotecas é configuração do processo.

use glacier_ui::ferramentas::{check, fmt, tipos};
use std::path::{Path, PathBuf};

const VM: &str = "component {
  viewmodel {
    return { state = { aberto = false } }
  }
  text(\"x\", if = @aberto)
}
";

fn monta(base: &Path, arquivos: &[(&str, &str)]) {
    for (p, t) in arquivos {
        let p = base.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
}

/// `(arquivo relativo a base, linha, mensagem)`.
fn achados(base: &Path, raiz: &str) -> Vec<(String, u32, String)> {
    let mut v: Vec<_> = check(&base.join(raiz), true)
        .unwrap()
        .into_iter()
        .map(|a| {
            let arquivo = Path::new(&a.arquivo).strip_prefix(base).unwrap();
            (arquivo.to_string_lossy().into_owned(), a.linha, a.msg)
        })
        .collect();
    v.sort();
    v
}

fn confere(achados: &[(String, u32, String)], esperado: &[(&str, u32, &str)]) {
    let ok = achados.len() == esperado.len()
        && achados
            .iter()
            .zip(esperado)
            .all(|(a, e)| a.0 == e.0 && a.1 == e.1 && a.2.contains(e.2));
    assert!(ok, "achados:\n{achados:#?}\nesperado:\n{esperado:#?}");
}

#[test]
fn check_de_um_app_aponta_o_arquivo_da_biblioteca_ruim() {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("check_libs");
    let _ = std::fs::remove_dir_all(&base);
    glacier_ui::bibliotecas::definir_raiz(base.join("libs").to_str().unwrap());
    monta(
        &base,
        &[
            (
                "views/tela.gv",
                "screen(name = tela) {
  resources {
    link(rel = stylesheet, href = \"app.gss\")
    link(rel = import, href = \"@boa/cartao.gv\", as = Cartao)
    // link(rel = import, href = \"@comentada/x.gv\", as = X)
    script \"\"\"
      local f = require(\"@boa/soma\")
      function abrir_detalhe() f(1) end
    \"\"\"
  }
  Cartao(titulo = \"x\", abrir = abrir_detalhe())
}
",
            ),
            // Quem usa a classe é a biblioteca.
            ("views/app.gss", ".do-app { size: 12; }\n"),
            ("views/scripts/x.vm.luau", "return {}\n"),
            (
                "libs/boa/glacier-lib.toml",
                "name = \"boa\"\nglacier = \">=0.192\"\ncomponents = \"components\"\nluau = \"luau\"\nlocales = \"locales\"\n",
            ),
            (
                "libs/boa/locales/en.json",
                "{\"ok\": \"Ok\", \"menu\": {\"a\": \"A\"}}",
            ),
            (
                "libs/boa/luau/soma.luau",
                "-- ctx só no comentário\nreturn function(n) return n end\n",
            ),
            (
                "libs/boa/components/a.luau",
                "function init()\n  ctx.aberto = true\nend\n",
            ),
            ("libs/boa/components/painel.gv", VM),
            (
                "libs/boa/components/cartao.gv",
                "component {
  props {
    prop(name = titulo, type = string, default = \"\")
    prop(name = abrir, type = action, default = \"\")
  }
  state {
    aberto = false
  }
  resources {
    link(rel = import, href = \"painel.gv\", as = Painel)
    link(rel = stylesheet, href = \"cartao.gss\")
    script(src = \"a.luau\")
  }
  column {
    text(@titulo, class = do-app)
    text(t(\"boa.menu.a\"))
    button(t(\"boa.ok\"), on_click = @abrir)
    Painel(if = @aberto)
  }
}
",
            ),
            // Classe que ninguém usa: assunto do autor dela, não do app.
            ("libs/boa/components/cartao.gss", ".sobrando { size: 1; }\n"),
        ],
    );
    confere(&achados(&base, "views"), &[]);

    // No repositório da biblioteca, o autor vê também o que é só estilo.
    let da_boa = achados(&base, "libs/boa");
    assert!(
        da_boa.iter().any(|a| a.2.contains("`sobrando`")),
        "{da_boa:#?}"
    );

    // Os tipos: os ViewModels da biblioteca com o nome que têm no repositório dela, e
    // nada do contexto dela.
    let t = tipos(&base.join("views")).unwrap();
    assert!(
        t.contains("-- @boa/components/painel.gv\nexport type ComponentsPainelVm = {"),
        "{t}"
    );
    assert!(!t.contains("titulo:"), "{t}");
    let da_lib = tipos(&base.join("libs/boa")).unwrap();
    assert!(
        da_lib.contains("export type ComponentsPainelVm = {"),
        "{da_lib}"
    );

    // O `fmt` da pasta de cima não reescreve a cópia de terceiro.
    monta(
        &base,
        &[(
            "libs/boa/components/torto.gv",
            "component {\n      text(\"x\")\n}\n",
        )],
    );
    let mudados = fmt(&base, false, false, true).unwrap();
    assert!(
        mudados
            .iter()
            .all(|(p, _)| !p.starts_with(base.join("libs"))),
        "{mudados:?}"
    );

    monta(
        &base,
        &[
            (
                "libs/ma/glacier-lib.toml",
                "name = \"ma\"\nglacier = \">=99.0\"\nluau = \"nada\"\n",
            ),
            (
                "libs/ma/a.gv",
                "component {
  resources {
    // style(global = true) { }
    style(global = true) {
      .titulo { color: #FF0000; }
    }
    link(rel = theme, href = \"t.json\")
    link(rel = import, href = \"sumiu.gv\", as = Sumiu)
    link(rel = import, href = \"../../views/tela.gv\", as = Fora)
    link(rel = import, href = \"@boa/cartao.gv\", as = Outra)
    script \"\"\"
      function init()
        ctx.contador = 1
      end
    \"\"\"
  }
  text(@usuario)
  text(t(\"ok\"))
  text(t(\"ma.nada\"))
}
",
            ),
            ("libs/ma/b.luau", "return ctx\n"),
            ("libs/ma/c.gv", "component {\n  text(\"x\"\n}\n"),
            // O app de demonstração, no repositório dela, segue as regras de um app.
            ("libs/ma/demo/Cargo.toml", ""),
            (
                "libs/ma/demo/views/d.gv",
                "screen(name = d) {\n  text(@livre)\n}\n",
            ),
            (
                "views/outra.gv",
                "screen(name = outra) {
  resources {
    link(rel = import, href = \"@sumida/x.gv\", as = X)
    link(rel = import, href = \"@boa/nao_tem.gv\", as = Y)
  }
  text(\"x\")
}
",
            ),
        ],
    );
    let vistos = achados(&base, "views");
    confere(
        &vistos,
        &[
            ("libs/ma/a.gv", 4, "`global = true` alcançaria"),
            ("libs/ma/a.gv", 7, "`link(rel = theme)` alcançaria"),
            ("libs/ma/a.gv", 8, "`sumiu.gv` não existe"),
            ("libs/ma/a.gv", 9, "sai da pasta da biblioteca"),
            ("libs/ma/a.gv", 10, "não pode depender de outra"),
            ("libs/ma/a.gv", 13, "`ctx.contador` é o `ctx` global"),
            ("libs/ma/a.gv", 17, "`usuario` não tem dono"),
            ("libs/ma/a.gv", 18, "escreva `t(\"ma.ok\")`"),
            ("libs/ma/a.gv", 19, "a chave `nada`"),
            ("libs/ma/b.luau", 1, "`ctx` é o `ctx` global"),
            ("libs/ma/c.gv", 3, ""),
            ("libs/ma/glacier-lib.toml", 1, "`luau = \"nada\"`"),
            ("libs/ma/glacier-lib.toml", 1, ">=99.0"),
            ("views/outra.gv", 3, "a biblioteca `sumida` não está"),
            ("views/outra.gv", 4, "não tem esse arquivo"),
        ],
    );
    confere(
        &achados(&base, "libs/ma/demo/views")
            .into_iter()
            .filter(|a| a.0.contains("demo"))
            .collect::<Vec<_>>(),
        &[],
    );
}
