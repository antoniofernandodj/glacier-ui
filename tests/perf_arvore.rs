//! Medida do custo da abstração: quanto a árvore de [`UiNode`] custa em memória
//! e em tempo, comparada com o mesmo layout escrito à mão em `iced`.
//!
//! Não roda no `cargo test` comum (é `#[ignore]`, porque mede tempo e mediria
//! ruído numa máquina carregada). Para rodar:
//!
//! ```sh
//! cargo test --release --test perf_arvore -- --ignored --nocapture
//! ```
//!
//! Os números de cada release, com o que cada coluna significa, estão no
//! `CHANGELOG.md` — a 0.74 (o nó menor e o cache sem cópia) e a 0.75 (a camada
//! preguiçosa de item), contra a 0.73 como linha de base.

use glacier_ui::{Component, Context, EngineMessage, GlacierUI, NodeType, Template, UiNode};
use std::time::{Duration, Instant};

/// Uma tela realista: lista de pedidos, 7 nós por linha.
struct Tela;
impl Component for Tela {
    fn name(&self) -> &str {
        "Tela"
    }
    fn template(&self) -> Template {
        Template::Inline(
            r##"
component {
  column(spacing = 6, padding = 12) {
    text(content = "Pedidos ({total})", size = 22, bold = true)
    scrollable(height = fill) {
      column(spacing = 4) {
        each @linhas as l {
          row(spacing = 8, padding = 6, background = #1b1f27, border_radius = 6) {
            text(content = @l.id, size = 13)
            text(content = @l.cliente, size = 13, width = fill)
            badge(content = @l.status)
            text(content = @l.valor, size = 13)
            button(text = abrir, on_click = abrir)
          }
        }
      }
    }
  }
}
"##
            .to_string(),
        )
    }
    fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
}

fn linhas(n: usize, marca: &str) -> String {
    let mut s = String::from("[");
    for i in 0..n {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"id\":\"#{i}\",\"cliente\":\"Cliente {i} {marca}\",\"status\":\"pago\",\"valor\":\"R$ {i},00\"}}"
        ));
    }
    s.push(']');
    s
}

/// Bytes que a árvore ocupa: o `size_of` de cada nó, a capacidade das strings
/// que ele guarda e **só a folga** do vetor de filhos (os filhos em si já são
/// contados na recursão — contá-los de novo pela capacidade inflaria tudo).
fn pesa(n: &UiNode, nos: &mut usize, bytes: &mut usize) {
    *nos += 1;
    *bytes += std::mem::size_of::<UiNode>();
    for s in [
        n.width.as_deref(),
        n.height.as_deref(),
        n.padding.as_deref(),
        n.background.as_deref(),
        n.class.as_deref(),
        n.id.as_deref(),
        n.border_color(),
        n.gradient(),
        n.font(),
    ]
    .into_iter()
    .flatten()
    {
        *bytes += s.len();
    }
    if let NodeType::Text { content, .. } = &n.kind {
        *bytes += content.capacity();
    }
    let folga = n.children.capacity().saturating_sub(n.children.len());
    *bytes += folga * std::mem::size_of::<UiNode>();
    for c in n.children.iter() {
        pesa(c, nos, bytes);
    }
}

/// Memória residente do processo em KB (o `VmRSS` do `/proc`), que é o número
/// que se vê num monitor de sistema — a soma da árvore, do cache e de tudo
/// mais que o motor segura.
fn memoria_do_processo_kb() -> usize {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1)?.parse().ok())
        .unwrap_or(0)
}

/// A mediana de `voltas` execuções de `f`: uma pausa da máquina no meio não a muda.
fn mediana(voltas: usize, mut f: impl FnMut(usize)) -> Duration {
    let mut t: Vec<Duration> = (0..voltas)
        .map(|i| {
            let t = Instant::now();
            f(i);
            t.elapsed()
        })
        .collect();
    t.sort();
    t[voltas / 2]
}

/// `(toda linha muda, nada da lista muda)`, por mudança. O texto novo da lista é montado
/// fora do relógio.
fn reavalia(m: &mut GlacierUI, n: usize) -> (Duration, Duration) {
    const MUD: usize = 21;
    let textos: Vec<String> = (0..MUD).map(|i| linhas(n, &format!("v{i}"))).collect();
    let tudo = mediana(MUD, |i| {
        m.define_data("linhas", &textos[i]);
        m.reevaluate_all().unwrap();
    });
    let cache = mediana(MUD, |i| {
        m.define_data("total", &format!("{i}"));
        m.reevaluate_all().unwrap();
    });
    (tudo, cache)
}

/// A mesma lista como um app a escreve: classe em todo nó, cores em `:root`, estados e um
/// `@media`. É onde se vê o custo de resolver estilo.
const COM_GSS: &str = r##"
component {
  resources {
    style {
      :root { --fundo: #1b1f27; --borda: #30363d; --fraco: #8b949e; --ok: #3fb950; --vao: 8; }
      .tela { spacing: 6; padding: 12; }
      .titulo { size: 22; bold: true; }
      .lista { spacing: 4; width: fill; }
      .linha { spacing: var(--vao); padding: 6; background: var(--fundo); border_radius: 6; }
      .linha:hover { background: var(--borda); }
      .celula { size: 13; }
      .celula--larga { width: fill; }
      .fraco { color: var(--fraco); }
      .estado { size: 11; color: var(--ok); }
      .acao { padding: 4 10; border_radius: 4; background: var(--borda); size: 12; }
      .acao:hover { background: var(--fraco); }
      .acao:disabled { background: var(--fundo); }
      .a1 { size: 1; } .a2 { size: 2; } .a3 { size: 3; } .a4 { size: 4; } .a5 { size: 5; }
      @media (max-width: 720) { .linha { padding: 4; } .celula { size: 12; } }
    }
    script """
      function abrir() end
      function muda_uma()
        ctx.volta = (ctx.volta or 0) + 1
        ctx.linhas[1].status = "v" .. ctx.volta
      end
    """
  }
  column(class = tela) {
    text("Pedidos ({total})", class = titulo)
    scrollable(height = fill) {
      column(class = lista) {
        each @linhas as l (key = id) {
          row(class = linha) {
            text(@l.id, class = [celula, fraco])
            text(@l.cliente, class = [celula, celula--larga])
            text(@l.status, class = estado)
            text(@l.valor, class = celula)
            button("abrir", on_click = abrir(), class = acao)
          }
        }
      }
    }
  }
}
"##;

#[test]
#[ignore = "mede tempo; rodar sob demanda com --release --ignored"]
fn com_folha_de_estilo() {
    println!(
        "\n{:>5} {:>11} {:>11} {:>12} {:>12} {:>12}",
        "N", "reaval.", "c/ cache", "1 linha", "1 (Luau)", "1 (vínculo)"
    );
    let d = std::env::temp_dir().join(format!("glacier_perf_gss_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let arquivo = d.join("tela.gv");
    std::fs::write(&arquivo, COM_GSS).unwrap();
    for n in [25usize, 100, 500, 2000] {
        let mut m = GlacierUI::new();
        m.register_component("Tela", arquivo.to_str().unwrap())
            .unwrap();
        m.define_data("total", &n.to_string());
        m.define_data("linhas", &linhas(n, "a"));
        m.navigate_to("Tela");
        m.reevaluate_all().unwrap();
        let (tudo, cache) = reavalia(&mut m, n);

        // Só a primeira linha muda; as outras saem do cache.
        let base = linhas(n, "z");
        let textos: Vec<String> = (0..21)
            .map(|i| base.replacen("pago", &format!("v{i}"), 1))
            .collect();
        let uma = mediana(21, |i| {
            m.define_data("linhas", &textos[i]);
            m.reevaluate_all().unwrap();
        });
        // A mesma mudança feita por um vínculo `::value = @l.status` dentro do `each`.
        let vinculo = mediana(21, |i| {
            let par = ("linhas.0.status".to_string(), format!("w{i}"));
            let _ = m.dispatch(&EngineMessage::ContextPatch(vec![par]));
        });
        // E pelo script, com a lista gravada por ele (JSON com tipo).
        m.define_value(
            "linhas",
            serde_json::from_str::<serde_json::Value>(&base).unwrap(),
        );
        let luau = mediana(21, |_| {
            let _ = m.dispatch(&EngineMessage::UiClick("muda_uma".into()));
        });
        println!(
            "{n:>5} {:>11} {:>11} {:>12} {:>12} {:>12}",
            format!("{tudo:.1?}"),
            format!("{cache:.1?}"),
            format!("{uma:.1?}"),
            format!("{luau:.1?}"),
            format!("{vinculo:.1?}"),
        );
        assert!(format!("{:?}", m.evaluated("Tela").unwrap()).contains("\"v21"));
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
#[ignore = "mede tempo; rodar sob demanda com --release --ignored"]
fn custo_da_arvore() {
    println!("\nsize_of::<UiNode>()   = {} B", size_of::<UiNode>());
    println!("size_of::<NodeType>() = {} B\n", size_of::<NodeType>());
    println!(
        "{:>5} {:>7} {:>9} {:>9} {:>11} {:>11} {:>11} {:>11}",
        "N", "nós", "árvore", "processo", "render", "reaval.", "c/ cache", "iced"
    );
    for n in [25usize, 100, 500, 2000] {
        rodada(n);
    }
    println!();
}

fn rodada(n: usize) {
    let mem0 = memoria_do_processo_kb();
    let mut m = GlacierUI::new();
    m.register(Box::new(Tela)).unwrap();
    m.define_data("total", &n.to_string());
    m.define_data("linhas", &linhas(n, "a"));
    m.navigate_to("Tela");
    m.reevaluate_all().unwrap();
    let mem1 = memoria_do_processo_kb();

    let (mut nos, mut bytes) = (0, 0);
    pesa(m.evaluated("Tela").unwrap(), &mut nos, &mut bytes);

    // Custo por frame: caminhar a árvore e montar os `Element` do iced.
    const FRAMES: u32 = 200;
    let t = Instant::now();
    for _ in 0..FRAMES {
        std::hint::black_box(m.render("Tela").unwrap());
    }
    let render = t.elapsed() / FRAMES;

    let (reaval, com_cache) = reavalia(&mut m, n);

    // Referência: o mesmo layout montado à mão em iced.
    let t = Instant::now();
    for _ in 0..FRAMES {
        let mut col = iced::widget::Column::new().spacing(4);
        for i in 0..n {
            col = col.push(
                iced::widget::row![
                    iced::widget::text(format!("#{i}")).size(13),
                    iced::widget::text(format!("Cliente {i}")).size(13),
                    iced::widget::text("pago").size(13),
                    iced::widget::text(format!("R$ {i},00")).size(13),
                    iced::widget::button("abrir"),
                ]
                .spacing(8),
            );
        }
        let el: iced::Element<'_, ()> = col.into();
        std::hint::black_box(el);
    }
    let manual = t.elapsed() / FRAMES;

    println!(
        "{n:>5} {nos:>7} {:>7} KB {:>6} KB {:>11} {:>11} {:>11} {:>11}",
        bytes / 1024,
        mem1.saturating_sub(mem0),
        format!("{render:?}"),
        format!("{reaval:?}"),
        format!("{com_cache:?}"),
        format!("{manual:?}"),
    );
}

/// O que a passada de montagem de ViewModel acrescenta por reavaliação, com 20
/// instâncias na tela. Duas versões do MESMO layout: uma com `state` só (a passada
/// existe, não tem derivado a calcular) e outra com três derivados por linha. A
/// diferença entre as duas é o custo do que a G2 acrescentou; a primeira, contra a
/// linha de base do `roda` acima com um `state { }` comum, é o que "sem ViewModel,
/// custo zero" queria dizer.
#[test]
#[ignore = "mede tempo; rode `cargo test --release --test perf_arvore -- --ignored --nocapture`"]
fn passada_de_viewmodel() {
    const LINHAS: usize = 20;
    for derivados in [0usize, 3] {
        let d = std::env::temp_dir().join(format!("glacier_perf_vm_{derivados}"));
        std::fs::remove_dir_all(&d).ok();
        std::fs::create_dir_all(&d).unwrap();
        let calc = (0..derivados)
            .map(|i| {
                format!(
                    "        c{i} = function(vm) return tostring(vm.qtd * {i} + vm.preco) end,\n"
                )
            })
            .collect::<String>();
        let lidos = (0..derivados)
            .map(|i| format!("    text(\"@c{i}\")\n"))
            .collect::<String>();
        std::fs::write(
            d.join("linha.vm.luau"),
            format!(
                "return viewmodel {{\n    state = {{ qtd = 2, preco = 3 }},\n{}\n}}\n",
                if derivados == 0 {
                    "    commands = {{}}".to_string()
                } else {
                    format!("    computed = {{\n{calc}    }},")
                }
            ),
        )
        .unwrap();
        std::fs::write(
            d.join("linha.component.gv"),
            format!(
                "component {{\n  viewmodel(src = \"linha.vm.luau\")\n  props {{\n    prop(name = id, type = string)\n  }}\n  row {{\n    text(\"@id\")\n    text(\"[@qtd]\")\n{lidos}  }}\n}}\n"
            ),
        )
        .unwrap();
        std::fs::write(
            d.join("tela.luau"),
            "-- só a VM da tela, que é onde o módulo carrega\n",
        )
        .unwrap();
        std::fs::write(
            d.join("tela.gv"),
            r#"component {
  resources {
    link(rel = import, href = "linha.component.gv", as = Linha)
    script(src = "tela.luau")
  }
  column {
    each @linhas as l (key = l.id) {
      Linha(id = "@l.id")
    }
  }
}
"#,
        )
        .unwrap();

        let mut m = GlacierUI::new();
        m.register_component("TelaVm", d.join("tela.gv").to_str().unwrap())
            .unwrap();
        m.define_data("linhas", &linhas(LINHAS, "a"));
        m.navigate_to("TelaVm");
        m.reevaluate_all().unwrap();

        // Mudança que NÃO toca a lista: é a passada de montagem que roda a cada
        // reavaliação, e é o tempo dela que se quer aqui.
        const MUD: u32 = 50;
        let t = Instant::now();
        for i in 0..MUD {
            m.define_data("gira", &i.to_string());
            m.reevaluate_all().unwrap();
        }
        let por_mudanca = t.elapsed() / MUD;
        println!(
            "  {LINHAS} instâncias, {derivados} derivados por linha: {por_mudanca:?} por mudança"
        );
    }
}
