//! As consultas de um ViewModel (`queries`) contra o motor, com a resposta de cada pedido
//! entregue à mão: é o que permite fazer a primeira chegar depois da segunda.
//!
//! `dispatch_interno`, e não `dispatch`: o segundo transforma os pedidos em `Task` na hora, e
//! o teste precisa deles.

use crate::component::{Context, FetchResult, PendingFetch};
use crate::ctx_types::Tag;
use crate::{EngineMessage, GlacierUI, NodeType, UiNode};

const VM: &str = r#"return {
  state = { termo = "a", outro = "" },
  queries = {
    produtos = {
      keys = { "termo", "loja" },
      run = function(vm, signal)
        return fetch("http://x/" .. vm.props.loja .. "/" .. vm.termo, { signal = signal })
      end,
    },
  },
  commands = {
    buscar = function(vm, termo) vm.termo = termo end,
    mexer = function(vm) vm.outro = "x" end,
    salvar = function(vm) vm:reload("produtos") end,
  },
}
"#;

const CORPO: &str = r#"
    button("b", on_click = buscar("b"))
    button("a", on_click = buscar("a"))
    button("mexer", on_click = mexer())
    button("salvar", on_click = salvar())
    if @produtos.refreshing { text("atualizando") }
    match @produtos.status {
      "loading" { text("carregando") }
      "error" { button("de novo", on_click = produtos.reload())
        text("erro: {@produtos.error}") }
      "ready" { each @produtos.data as p (key = id) { text(@p.nome) } }
    }"#;

struct Tela {
    m: GlacierUI,
    /// O que os ViewModels pediram e ainda não foi respondido, do mais antigo para o mais novo.
    pedidos: Vec<(String, PendingFetch)>,
    timers: Vec<(String, u64, u64)>,
    pasta: std::path::PathBuf,
}

impl Drop for Tela {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.pasta).ok();
    }
}

impl Tela {
    fn nova(nome: &str, vm: &str, corpo: &str) -> Tela {
        let d =
            std::env::temp_dir().join(format!("glacier_consulta_{nome}_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let escreve =
            |arquivo: &str, texto: String| std::fs::write(d.join(arquivo), texto).unwrap();
        escreve("lista.vm.luau", vm.to_string());
        escreve(
            "lista.component.gv",
            format!(
                "component {{\n  viewmodel(src = \"lista.vm.luau\")\n  props {{ loja: string }}\n  column {{{corpo}\n  }}\n}}\n"
            ),
        );
        let link = "link(rel = import, href = \"lista.component.gv\", as = Lista)";
        escreve(
            "tela.gv",
            format!(
                "component {{\n  resources {{ {link} }}\n  column {{ if @fechada != true {{ Lista(loja = @loja) }} }}\n}}\n"
            ),
        );
        escreve(
            "outra.gv",
            "component {\n  column { text(\"outra\") }\n}\n".into(),
        );
        let mut m = GlacierUI::new();
        for tela in ["tela", "outra"] {
            let arquivo = d.join(format!("{tela}.gv"));
            m.register_component(tela, arquivo.to_str().unwrap())
                .unwrap();
        }
        m.context_data.insert("loja".into(), "l1".into());
        m.navigate_to("tela");
        let mut t = Tela {
            m,
            pedidos: Vec::new(),
            timers: Vec::new(),
            pasta: d,
        };
        t.avalia();
        t
    }

    fn avalia(&mut self) {
        self.m.reevaluate_all().unwrap();
        self.colhe();
    }

    fn colhe(&mut self) {
        for (dono, fetches, timers, _) in std::mem::take(&mut self.m.init_pendente) {
            self.pedidos
                .extend(fetches.into_iter().map(|f| (dono.clone(), f)));
            self.timers
                .extend(timers.into_iter().map(|t| (dono.clone(), t.id, t.delay_ms)));
        }
    }

    fn manda(&mut self, msg: EngineMessage) {
        let _ = self.m.dispatch_interno(&msg);
        self.colhe();
    }

    /// Vence os temporizadores. Direto no componente: pelo despacho, o `fetch` que um deles
    /// faz já viraria `Task`.
    fn vence_timers(&mut self) {
        for (dono, id, _) in std::mem::take(&mut self.timers) {
            let comp = self.m.components.get_mut(&dono).unwrap();
            let mut ctx = Context::new(&mut self.m.context_data);
            comp.resume_timer(id, &mut ctx);
            let fetches = std::mem::take(&mut ctx.fetches);
            self.pedidos
                .extend(fetches.into_iter().map(|f| (dono.clone(), f)));
        }
        self.avalia();
    }

    fn arvore(&mut self) -> UiNode {
        let atual = self.m.current_screen_name().unwrap().to_string();
        self.m.evaluated(&atual).unwrap().clone()
    }

    fn textos(&mut self) -> Vec<String> {
        fn anda(n: &UiNode, out: &mut Vec<String>) {
            if let NodeType::Text { content, .. } = &n.kind {
                out.push(content.clone());
            }
            n.children.iter().for_each(|c| anda(c, out));
        }
        let mut out = Vec::new();
        anda(&self.arvore(), &mut out);
        out
    }

    fn clica(&mut self, rotulo: &str) {
        fn acha(n: &UiNode, rotulo: &str) -> Option<String> {
            if let NodeType::Button { text, on_click, .. } = &n.kind
                && text == rotulo
            {
                return on_click.clone();
            }
            n.children.iter().find_map(|c| acha(c, rotulo))
        }
        let acao = acha(&self.arvore(), rotulo).unwrap_or_else(|| panic!("botão '{rotulo}'"));
        self.manda(EngineMessage::UiClick(acao));
    }

    fn urls(&self) -> Vec<&str> {
        self.pedidos.iter().map(|(_, p)| p.url.as_str()).collect()
    }

    /// Responde o pedido `i` com uma lista de um produto, de nome `nome`.
    fn responde(&mut self, i: usize, nome: &str) {
        let corpo = format!(r#"[{{"id":1,"nome":"{nome}"}}]"#);
        self.entrega(i, true, 200, corpo);
    }

    fn entrega(&mut self, i: usize, ok: bool, status: u16, body: String) {
        let (owner, p) = &self.pedidos[i];
        let msg = EngineMessage::LuauResume {
            owner: owner.clone(),
            id: p.id,
            result: FetchResult {
                ok,
                status,
                body,
                error: String::new(),
            },
        };
        self.manda(msg);
    }

    fn cancelado(&self, i: usize) -> bool {
        self.pedidos[i].1.abort.as_ref().unwrap().is_aborted()
    }
}

#[test]
fn a_primeira_resposta_que_chega_por_ultimo_e_descartada() {
    let mut t = Tela::nova("ordem", VM, CORPO);
    assert_eq!(t.urls(), ["http://x/l1/a"]);
    assert_eq!(t.textos(), ["carregando"]);

    t.clica("b");
    assert_eq!(t.urls(), ["http://x/l1/a", "http://x/l1/b"]);
    assert!(t.cancelado(0) && !t.cancelado(1));

    t.responde(1, "do b");
    assert_eq!(t.textos(), ["do b"]);
    t.responde(0, "do a");
    assert_eq!(t.textos(), ["do b"], "a resposta velha sobrescreveu a nova");
}

#[test]
fn a_resposta_velha_que_chega_primeiro_tambem_nao_vale() {
    let mut t = Tela::nova("ordem2", VM, CORPO);
    t.clica("b");
    t.responde(0, "do a");
    assert_eq!(t.textos(), ["carregando"]);
    t.responde(1, "do b");
    assert_eq!(t.textos(), ["do b"]);
}

#[test]
fn recarregar_mantem_o_dado_na_tela() {
    let mut t = Tela::nova("refresh", VM, CORPO);
    t.responde(0, "um");
    t.clica("b");
    assert_eq!(t.textos(), ["atualizando", "um"]);
    t.responde(1, "dois");
    assert_eq!(t.textos(), ["dois"]);
    // `vm:reload` de um comando: as chaves são as mesmas, e o pedido sai.
    t.clica("salvar");
    assert_eq!(t.urls().len(), 3);
    assert_eq!(t.textos(), ["atualizando", "dois"]);
    t.responde(2, "três");
    assert_eq!(t.textos(), ["três"]);
}

#[test]
fn so_o_valor_de_uma_chave_refaz() {
    let mut t = Tela::nova("chaves", VM, CORPO);
    t.clica("mexer");
    t.clica("a");
    assert_eq!(t.urls().len(), 1, "nada que está em `keys` mudou");
    // Uma prop também é chave.
    t.m.context_data.insert("loja".into(), "l2".into());
    t.avalia();
    assert_eq!(t.urls(), ["http://x/l1/a", "http://x/l2/a"]);
}

#[test]
fn erro_aparece_e_o_reload_da_view_tenta_de_novo() {
    let mut t = Tela::nova("erro", VM, CORPO);
    t.entrega(0, false, 500, String::new());
    assert_eq!(t.textos(), ["erro: HTTP 500"]);
    t.clica("de novo");
    assert_eq!(t.textos(), ["carregando"]);
    t.responde(1, "ok");
    assert_eq!(t.textos(), ["ok"]);
}

#[test]
fn erro_lancado_pelo_run_vira_estado_de_erro() {
    let vm =
        r#"return { queries = { produtos = { run = function() error("sem sessão", 0) end } } }"#;
    let corpo = r#"text("{@produtos.status}: {@produtos.error}")"#;
    let mut t = Tela::nova("lanca", vm, corpo);
    assert_eq!(t.textos(), ["error: sem sessão"]);
}

#[test]
fn desmontar_cancela_e_a_resposta_nao_grava() {
    let mut t = Tela::nova("desmonta", VM, CORPO);
    t.m.context_data
        .insert_tagged("fechada".into(), "true".into(), Some(Tag::Bool));
    t.avalia();
    assert!(t.cancelado(0));
    let antes = t.m.context_data.clone();
    t.responde(0, "tarde");
    let gravou = |t: &Tela, trecho: &str| t.m.context_data.values().any(|v| v.contains(trecho));
    assert!(!gravou(&t, "tarde"), "gravou depois de desmontado");
    assert_eq!(antes.len(), t.m.context_data.len());

    // De volta, a consulta recomeça.
    t.m.context_data
        .insert_tagged("fechada".into(), "false".into(), Some(Tag::Bool));
    t.avalia();
    assert_eq!(t.urls().len(), 2);
    t.responde(1, "voltou");
    assert_eq!(t.textos(), ["voltou"]);
}

#[test]
fn trocar_de_tela_cancela_e_voltar_refaz() {
    let mut t = Tela::nova("navega", VM, CORPO);
    t.m.navigate_to("outra");
    t.avalia();
    assert!(t.cancelado(0));
    t.avalia();
    assert_eq!(
        t.urls().len(),
        1,
        "a tela de trás não pode continuar pedindo"
    );
    t.m.navigate_to("tela");
    t.avalia();
    assert_eq!(t.urls().len(), 2);
    t.responde(1, "voltou");
    assert_eq!(t.textos(), ["voltou"]);
}

#[test]
fn debounce_so_vale_para_a_chave_que_mudou() {
    let vm = VM.replace("keys =", "debounce = 200,\n      keys =");
    let mut t = Tela::nova("debounce", &vm, CORPO);
    assert_eq!(t.urls().len(), 1, "a montagem não espera");
    t.responde(0, "um");

    t.clica("b");
    t.clica("a");
    assert_eq!(t.urls().len(), 1);
    assert_eq!(t.textos(), ["atualizando", "um"]);
    assert_eq!(t.timers.iter().map(|t| t.2).collect::<Vec<_>>(), [200, 200]);
    t.vence_timers();
    assert_eq!(
        t.urls(),
        ["http://x/l1/a", "http://x/l1/a"],
        "só o último dispara"
    );
    // `reload` não espera.
    t.clica("salvar");
    assert_eq!(t.urls().len(), 3);
    assert!(t.cancelado(1));
}

#[test]
fn computed_e_consulta_se_leem() {
    let vm = r#"return {
      state = { termo = " A " },
      computed = {
        limpo = function(vm) return string.lower(string.match(vm.termo, "%S+") or "") end,
        total = function(vm) return if vm.produtos.status == "ready" then #vm.produtos.data else -1 end,
      },
      queries = { produtos = {
        keys = { "limpo" },
        run = function(vm, signal) return fetch("http://x/" .. vm.limpo, { signal = signal }) end,
      } },
    }"#;
    let mut t = Tela::nova("computed", vm, r#"text("total {@total}")"#);
    assert_eq!(t.urls(), ["http://x/a"]);
    assert_eq!(t.textos(), ["total -1"]);
    t.responde(0, "x");
    assert_eq!(t.textos(), ["total 1"]);
}

#[test]
fn o_run_nao_escreve_no_estado() {
    let vm = r#"return {
      state = { a = "" },
      queries = { produtos = { run = function(vm) vm.a = "x" end } },
    }"#;
    let mut t = Tela::nova("escreve", vm, r#"text(@produtos.error)"#);
    let textos = t.textos();
    assert!(textos[0].contains("não escreve no estado"), "{textos:?}");
}

fn erro_de(nome: &str, vm: &str) -> String {
    let d = std::env::temp_dir().join(format!("glacier_consulta_{nome}_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("a.vm.luau"), vm).unwrap();
    let gv = d.join("a.gv");
    std::fs::write(
        &gv,
        "component {\n  viewmodel(src = \"a.vm.luau\")\n  column {}\n}\n",
    )
    .unwrap();
    let e = GlacierUI::new()
        .register_component("a", gv.to_str().unwrap())
        .unwrap_err()
        .to_string();
    std::fs::remove_dir_all(&d).ok();
    e
}

#[test]
fn declaracao_errada_e_erro_com_o_nome() {
    let f = "run = function() end";
    for (nome, consultas, trecho) in [
        (
            "chave",
            format!("{{ p = {{ keys = {{ \"nada\" }}, {f} }} }}"),
            "depende de 'nada'",
        ),
        ("sem_run", "{ p = { keys = {} } }".into(), "run = function"),
        (
            "campo",
            format!("{{ p = {{ debounse = 1, {f} }} }}"),
            "debounse",
        ),
        (
            "motor",
            format!("{{ window = {{ {f} }} }}"),
            "ação do motor",
        ),
        (
            "igual",
            format!("{{ termo = {{ {f} }} }}"),
            "campo do state",
        ),
    ] {
        let vm = format!("return {{ state = {{ termo = \"\" }}, queries = {consultas} }}");
        let e = erro_de(nome, &vm);
        assert!(e.contains(trecho), "{nome}: {e}");
    }
}

#[test]
fn check_confere_a_acao_com_ponto() {
    let d = std::env::temp_dir().join(format!("glacier_consulta_check_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("lista.vm.luau"), VM).unwrap();
    let acusa = |acao: &str| {
        let gv = format!(
            "component {{\n  viewmodel(src = \"lista.vm.luau\")\n  props {{ loja: string }}\n  button(\"x\", on_click = {acao})\n}}\n"
        );
        std::fs::write(d.join("lista.component.gv"), gv).unwrap();
        crate::ferramentas::check(&d, false)
            .unwrap()
            .into_iter()
            .filter(|a| a.codigo == "handler")
            .map(|a| a.msg)
            .collect::<Vec<_>>()
    };
    assert_eq!(acusa("produtos.reload()"), Vec::<String>::new());
    assert_eq!(acusa("window.minimize()"), Vec::<String>::new());
    assert!(acusa("produto.reload()")[0].contains("não é uma consulta"));
    assert!(acusa("produtos.refaz()")[0].contains("só se chama `produtos.reload()`"));
    assert!(acusa("produtos.reload(1)")[0].contains("só se chama `produtos.reload()`"));
    std::fs::remove_dir_all(&d).ok();
}
