//! Bibliotecas de UI (`@nome/…`): o que o app importa delas, e o que elas não
//! alcançam nele. Ver `docs/PLANO_EXTENSIBILIDADE.md`.

use glacier_ui::parser::NodeType;
use glacier_ui::{AssetSource, EmbeddedAssets, GlacierUI, UiNode};
use std::sync::Arc;

type Arquivos = &'static [(&'static str, &'static [u8])];

/// Os assets embutidos provam de uma vez o caminho do release: nada vem do disco.
fn motor(arquivos: Arquivos) -> GlacierUI {
    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(arquivos));
    GlacierUI::new().with_asset_source(assets)
}

fn textos(motor: &mut GlacierUI, tela: &str) -> Vec<(String, Option<String>)> {
    fn anda(n: &UiNode, out: &mut Vec<(String, Option<String>)>) {
        if let NodeType::Text { content, color, .. } = &n.kind {
            out.push((content.clone(), color.clone()));
        }
        n.children.iter().for_each(|c| anda(c, out));
    }
    let mut out = Vec::new();
    anda(motor.evaluated(tela).unwrap(), &mut out);
    out
}

const MANIFESTO: (&str, &[u8]) = (
    ".glacier/libs/kit/glacier-lib.toml",
    b"name = \"kit\"\ncomponents = \"components\"\nluau = \"luau\"\n",
);

static APP: Arquivos = &[
    MANIFESTO,
    (
        ".glacier/libs/kit/components/cartao.gv",
        b"component {
  resources {
    link(rel = stylesheet, href = \"cartao.gss\")
    link(rel = import, href = \"selo.gv\", as = Selo)
    component(name = Linha) { text(\"linha da lib\") }
  }
  column { text(\"cartao\", class = t) Selo() Linha() }
}",
    ),
    (
        ".glacier/libs/kit/components/cartao.gss",
        b".t { color: #111111; }",
    ),
    (
        ".glacier/libs/kit/components/selo.gv",
        b"component { text(\"selo da lib\", class = t) }",
    ),
    (
        ".glacier/libs/kit/luau/soma.luau",
        b"local base = require(\"@kit/base\")\nreturn { mais = function(n) return n + base end }",
    ),
    (".glacier/libs/kit/luau/base.luau", b"return 40"),
    ("selo.gv", b"component { text(\"selo do app\", class = t) }"),
    ("app.gss", b".t { color: #222222; }"),
    (
        "tela.gv",
        b"screen {
  resources {
    link(rel = stylesheet, href = \"app.gss\")
    link(rel = import, href = \"@kit/cartao.gv\", as = Cartao)
    link(rel = import, href = \"selo.gv\", as = Selo)
    component(name = Linha) { text(\"linha do app\") }
    script \"\"\"
      local soma = require(\"@kit/soma\")
      function init()
        ctx.n = soma.mais(2)
      end
    \"\"\"
  }
  column { Cartao() Selo() Linha() text(\"n = {n}\") }
}",
    ),
];

/// O caso que quebra um registro global: a biblioteca e o app têm `Selo`, `Linha` e
/// `.t`, e a tela nem está em `imports = local`.
#[test]
fn a_biblioteca_e_o_app_nao_disputam_nome_nem_classe() {
    let mut m = motor(APP);
    m.register_component("tela", "tela.gv").unwrap();
    let t = |s: &str, c: Option<&str>| (s.to_string(), c.map(str::to_string));
    assert_eq!(
        textos(&mut m, "tela"),
        [
            t("cartao", Some("#111111")),
            // O selo da lib não declara folha: pega a global do app, não a do cartão.
            t("selo da lib", Some("#222222")),
            t("linha da lib", None),
            t("selo do app", Some("#222222")),
            t("linha do app", None),
            t("n = 42", None),
        ]
    );
}

static SEM_LIB: Arquivos = &[(
    "tela.gv",
    b"screen {
  resources {
    link(rel = import, href = \"@kit/cartao.gv\", as = Cartao)
    link(rel = stylesheet, href = \"@kit/tema.gss\")
  }
  column { Cartao(titulo = \"x\") text(\"o resto da tela\") }
}",
)];

static FOLHA_COMUM: Arquivos = &[
    (
        ".glacier/libs/kit/glacier-lib.toml",
        b"name = \"kit\"\ncomponents = \"components\"\nstyles = \"styles\"\n",
    ),
    (
        ".glacier/libs/kit/styles/a.gss",
        b":root { --tinta: #AAAAAA; --so-da-lib: #BBBBBB; }
          .t { color: var(--tinta); }
          .u { color: var(--so-da-lib); }
          .v { color: #111111; }
          column > .w { color: #CCCCCC; }
          @media (min-width: 1) { .x { color: #DDDDDD; } }",
    ),
    // Depois na ordem alfabética: vence a de cima.
    (".glacier/libs/kit/styles/b.gss", b".v { color: #222222; }"),
    (
        ".glacier/libs/kit/components/cartao.gv",
        b"component {
  resources {
    style { .proprio { color: #333333; } .u { size: 9; } }
    component(name = Linha) { text(\"linha\", class = v) }
    link(rel = import, href = \"selo.gv\", as = Selo)
  }
  column {
    text(\"t\", class = t)
    text(\"u\", class = u)
    text(\"w\", class = w)
    text(\"x\", class = x)
    text(\"proprio\", class = [v, proprio])
    Linha()
    Selo()
    slot
  }
}",
    ),
    (
        ".glacier/libs/kit/components/selo.gv",
        b"component { text(\"selo\", class = v) }",
    ),
    (
        "app.gss",
        b":root { --tinta: #EEEEEE; } .v { color: #000000; }",
    ),
    (
        "tela.gv",
        b"screen {
  resources {
    link(rel = stylesheet, href = \"app.gss\")
    link(rel = import, href = \"@kit/cartao.gv\", as = Cartao)
  }
  column {
    Cartao() { text(\"conteudo do app\", class = v) }
    text(\"app\", class = v)
    text(\"app u\", class = u)
  }
}",
    ),
];

/// A pasta `styles` vale para todo componente da biblioteca, e para mais ninguém. O
/// `:root` dela é só o padrão: o token que o app declara manda.
#[test]
fn a_folha_comum_vale_na_biblioteca_inteira_e_nao_no_app() {
    let mut m = motor(FOLHA_COMUM);
    m.register_component("tela", "tela.gv").unwrap();
    let t = |s: &str, c: Option<&str>| (s.to_string(), c.map(str::to_string));
    assert_eq!(
        textos(&mut m, "tela"),
        [
            t("t", Some("#EEEEEE")),
            t("u", Some("#BBBBBB")),
            t("w", Some("#CCCCCC")),
            t("x", Some("#DDDDDD")),
            t("proprio", Some("#333333")),
            t("linha", Some("#222222")),
            t("selo", Some("#222222")),
            t("conteudo do app", Some("#000000")),
            t("app", Some("#000000")),
            t("app u", None),
        ]
    );
}

/// Os testes rodam em debug. O outro lado (erro no release) está no `lib.rs`.
#[test]
#[cfg(debug_assertions)]
fn biblioteca_nao_baixada_vira_aviso_no_lugar_da_tag() {
    let mut m = motor(SEM_LIB);
    m.register_component("tela", "tela.gv").unwrap();
    let vistos = textos(&mut m, "tela");
    assert_eq!(vistos.len(), 2, "{vistos:?}");
    assert!(vistos[0].0.contains("Cartao") && vistos[0].0.contains("biblioteca kit"));
    assert_eq!(vistos[1].0, "o resto da tela");
}

fn erro_ao_importar(arquivos: Vec<(&'static str, &'static [u8])>) -> String {
    let mut todos = vec![(
        "tela.gv",
        b"screen { resources { link(rel = import, href = \"@kit/c.gv\", as = C) } C() }" as &[u8],
    )];
    todos.extend(arquivos);
    motor(Vec::leak(todos))
        .register_component("tela", "tela.gv")
        .unwrap_err()
        .to_string()
}

#[test]
fn biblioteca_que_alcancaria_o_app_e_recusada() {
    let casos: [(&'static [u8], &str); 4] = [
        (b"component { resources { style(global = true) { .t { size: 1; } } } text(\"x\") }", "global = true"),
        (b"component { resources { link(rel = stylesheet, href = \"a.gss\", global = true) } text(\"x\") }", "global = true"),
        (b"component { resources { link(rel = theme, href = \"t.json\") } text(\"x\") }", "rel = theme"),
        (b"component { resources { link(rel = data, href = \"d.json\", as = d) } text(\"x\") }", "rel = data"),
    ];
    for (gv, trecho) in casos {
        let e = erro_ao_importar(vec![MANIFESTO, (".glacier/libs/kit/c.gv", gv)]);
        assert!(e.contains(trecho) && e.contains("biblioteca"), "{e}");
    }
}

#[test]
fn erro_de_digitacao_e_motor_velho_nao_passam_por_biblioteca_ausente() {
    let e = erro_ao_importar(vec![MANIFESTO]);
    assert!(e.contains("libs/kit/components/c.gv"), "{e}");
    let e = erro_ao_importar(vec![(
        ".glacier/libs/kit/glacier-lib.toml",
        b"name = \"kit\"\nglacier = \">=99.0\"\n",
    )]);
    assert!(e.contains(">=99.0"), "{e}");
}

/// O script carrega (senão a tela inteira não abriria) e o erro vem de quem chama.
#[test]
#[cfg(debug_assertions)]
fn require_de_biblioteca_ausente_so_falha_na_chamada() {
    let mut m = motor(&[(
        "tela.gv",
        b"screen { resources { script \"\"\"
local kit = require(\"@kit/soma\")
local mais = kit.mais
function init()
  local _, e = pcall(mais, 1)
  ctx.erro = tostring(e)
end
\"\"\" } text(@erro) }",
    )]);
    m.register_component("tela", "tela.gv").unwrap();
    let _ = m.take_init_tasks();
    let vistos = textos(&mut m, "tela");
    assert!(vistos[0].0.contains("glacier deps sync"), "{vistos:?}");
}
