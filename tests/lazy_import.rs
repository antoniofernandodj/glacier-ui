//! `lazy_import` + `import_component`: nada do componente existe antes do pedido.

mod comum;
use comum::Janela;

const TELA: &str = r#"
component {
  resources {
    lazy_import(href = "painel.component.gv", as = Painel)
    lazy_import(href = "quebrado.component.gv", as = Quebrado)
    script """
      function init() ctx.pronto = false ctx.cargas = 0 ctx.qual = "Painel" end
      function carrega(nome)
        local ok, message = import_component(nome)
        ctx.ok = ok
        ctx.erro = message or ""
        if ok then ctx.pronto = true ctx.cargas = ctx.cargas + 1 end
      end
      function por_caminho()
        local ok, message = import_component("outro.component.gv", "Outro")
        ctx.ok = ok
        ctx.erro = message or ""
      end
      function solta() ctx.pronto = false unload_component("Painel") end
    """
  }
  column {
    button("carrega", width = 100, height = 30, on_click = carrega("Painel"))
    button("quebrado", width = 100, height = 30, on_click = carrega("Quebrado"))
    button("fantasma", width = 100, height = 30, on_click = carrega("Fantasma"))
    button("solta", width = 100, height = 30, on_click = solta())
    button("caminho", width = 100, height = 30, on_click = por_caminho())
    if @pronto {
      render(component = @qual, titulo = "oi")
    }
  }
}
"#;
const PAINEL: &str = r#"
component {
  props { prop(name = titulo, type = string) }
  resources {
    link(rel = import, href = "folha.component.gv", as = Folha)
    script """
      function init() ctx.painel_vivo = "sim" end
      function bate() ctx.batidas = (ctx.batidas or 0) + 1 end
    """
  }
  column {
    button("bate", width = 100, height = 30, on_click = bate())
    text("@titulo")
    Folha
  }
}
"#;

fn janela(nome: &str) -> Janela {
    Janela::nova(
        nome,
        &[
            ("tela.gv", TELA),
            ("painel.component.gv", PAINEL),
            ("folha.component.gv", "component { text(\"folha\") }"),
            ("outro.component.gv", "component { text(\"outro\") }"),
            ("quebrado.component.gv", "component { column { text( }"),
        ],
    )
}

#[test]
fn declarar_nao_carrega_nada() {
    let j = janela("lazy_boot");
    assert!(!j.motor.is_registered("Painel"));
    assert!(!j.motor.is_registered("Folha"));
    // Nem a VM: o `init` do script dele não rodou.
    assert_eq!(j.ctx("painel_vivo"), "");
}

#[test]
fn import_component_registra_desenha_e_o_script_responde() {
    let mut j = janela("lazy_carrega");
    j.clica(50.0, 15.0);
    assert_eq!((j.ctx("ok").as_str(), j.ctx("erro").as_str()), ("true", ""));
    assert!(j.motor.is_registered("Painel"));
    assert!(j.motor.is_registered("Folha"));
    assert_eq!(j.ctx("painel_vivo"), "sim");
    j.clica(50.0, 165.0); // o botão de dentro do painel
    assert_eq!(j.ctx("batidas"), "1");
    // De novo: idempotente.
    j.clica(50.0, 15.0);
    assert_eq!(j.ctx("cargas"), "2");
    assert_eq!(j.ctx("ok"), "true");
}

#[test]
fn erro_volta_ao_luau_e_a_tela_continua() {
    let mut j = janela("lazy_erro");
    j.clica(50.0, 45.0);
    assert_eq!(j.ctx("ok"), "false");
    assert!(
        j.ctx("erro").contains("quebrado.component.gv"),
        "{}",
        j.ctx("erro")
    );
    assert!(!j.motor.is_registered("Quebrado"));
    j.clica(50.0, 75.0);
    assert!(j.ctx("erro").contains("lazy_import"), "{}", j.ctx("erro"));
    j.clica(50.0, 15.0);
    assert_eq!(j.ctx("ok"), "true");
}

#[test]
fn unload_solta_e_da_para_carregar_de_novo() {
    let mut j = janela("lazy_solta");
    j.clica(50.0, 15.0);
    j.clica(50.0, 105.0);
    assert!(!j.motor.is_registered("Painel"));
    j.clica(50.0, 15.0);
    assert!(j.motor.is_registered("Painel"));
}

#[test]
fn import_component_aceita_o_caminho() {
    let mut j = janela("lazy_caminho");
    j.clica(50.0, 135.0);
    assert_eq!(j.ctx("ok"), "true", "{}", j.ctx("erro"));
    assert!(j.motor.is_registered("Outro"));
}

#[test]
fn alias_de_lazy_nao_toma_nome_existente() {
    let pasta = std::env::temp_dir().join(format!("glacier-lazy-alias-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let tela = pasta.join("tela.gv");
    std::fs::write(
        &tela,
        "component { resources { lazy_import(href = \"x.gv\", as = badge) } text(\"a\") }",
    )
    .unwrap();
    let mut motor = glacier_ui::GlacierUI::new();
    let e = motor
        .register_component("tela", tela.to_str().unwrap())
        .unwrap_err()
        .to_string();
    assert!(e.contains("badge"), "{e}");
}

#[test]
fn hot_reload_recarrega_so_o_que_ja_foi_carregado() {
    let mut j = janela("lazy_reload");
    let pasta =
        std::env::temp_dir().join(format!("glacier-janela-{}-lazy_reload", std::process::id()));
    let painel = pasta.join("painel.component.gv");
    let depois = |p: &std::path::Path| {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5))
            .unwrap();
    };
    depois(&painel);
    assert!(j.motor.check_reload().is_empty());
    j.clica(50.0, 15.0);
    std::fs::write(
        &painel,
        PAINEL
            .replace("bate()", "bate_mais()")
            .replace("\"bate\"", "\"mais\""),
    )
    .unwrap();
    let f = std::fs::File::options().write(true).open(&painel).unwrap();
    f.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(20))
        .unwrap();
    assert_eq!(j.motor.check_reload(), vec!["Painel".to_string()]);
}

#[test]
fn check_acusa_caminho_e_nome_errados() {
    let pasta = std::env::temp_dir().join(format!("glacier-lazy-check-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(
        pasta.join("tela.gv"),
        "component {\n  resources {\n    lazy_import(href = \"certo.gv\", as = Certo)\n    lazy_import(href = \"sumiu.gv\", as = Sumiu)\n    script \"\"\"\n      function a() import_component(\"Certo\") import_component(\"Nada\") import_component(\"x.gv\", \"X\") end\n    \"\"\"\n  }\n  column {\n    button(\"a\", on_click = a())\n    render(component = \"Certo\")\n  }\n}\n",
    )
    .unwrap();
    std::fs::write(pasta.join("certo.gv"), "component { text(\"ok\") }\n").unwrap();
    let achados: Vec<String> = glacier_ui::ferramentas::check(&pasta, false)
        .unwrap()
        .iter()
        .map(|a| a.msg.clone())
        .filter(|m| m.contains("import"))
        .collect();
    assert_eq!(achados.len(), 2, "{achados:#?}");
    assert!(achados.iter().any(|m| m.contains("sumiu.gv")));
    assert!(achados.iter().any(|m| m.contains("Nada")));
}

#[test]
fn glacier_test_carrega_e_retoma() {
    let pasta = std::env::temp_dir().join(format!("glacier-lazy-luau-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(
        pasta.join("tela.gv"),
        "component { resources { lazy_import(href = \"a.gv\", as = Alfa) script \"\"\"\nfunction vai(n) local ok, m = import_component(n) ctx.ok = ok ctx.m = m or \"\" end\n\"\"\" } column { if @ok { render(component = \"Alfa\") } } }",
    )
    .unwrap();
    std::fs::write(pasta.join("a.gv"), "component { text(\"carregou\") }").unwrap();
    let arquivo = pasta.join("t.test.luau");
    std::fs::write(
        &arquivo,
        format!(
            "function test_lazy()\n local c = component({:?}, {{ ok = false }})\n c:call('vai', 'Nada')\n assert_eq(c:get('ok'), 'false')\n c:call('vai', 'Alfa')\n assert_eq(c:get('ok'), 'true')\n assert(table.find(c:texts(), 'carregou'))\nend",
            pasta.join("tela.gv").to_str().unwrap()
        ),
    )
    .unwrap();
    let s = glacier_ui::luau::testing::run_file(&arquivo, None, Default::default());
    assert_eq!((s.passed, s.failed, s.broken_files), (1, 0, 0), "{s:?}");
}
