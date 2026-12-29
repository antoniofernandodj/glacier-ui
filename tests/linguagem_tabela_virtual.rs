//! `tableview(row_height = …)`: só as linhas visíveis são montadas, e a tabela continua do
//! tamanho de antes. Os textos e as posições saem do layout do iced, não da árvore avaliada,
//! que tem sempre todas as linhas.

use glacier_ui::parser::NodeType;
use glacier_ui::{AssetSource, EmbeddedAssets, EngineMessage, GlacierUI, UiNode};
use iced::advanced::widget::{Id, Operation};
use iced::{Event, Point, Rectangle, Size, mouse, window};
use iced_runtime::user_interface::{Cache, UserInterface};
use std::sync::Arc;

static ARQUIVOS: &[(&str, &[u8])] = &[
    (
        "decorada.gv",
        b"component {
  tableview(::items = @linhas, var = l, row_height = 30, height = 200) {
    tablecolumn(key = nome, label = NOME) { text(@l.nome) }
    tablecolumn(key = fim, label = FIM, width = 80)
  }
}",
    ),
    (
        "simples.gv",
        b"component {
  tableview(::items = @linhas, ::columns = @colunas, row_height = 30, height = 200)
}",
    ),
    (
        "medida.gv",
        b"component {
  tableview(::items = @linhas, var = l, height = 200) {
    tablecolumn(key = nome, label = NOME) { text(@l.nome) }
    tablecolumn(key = fim, label = FIM, width = 80)
  }
}",
    ),
    (
        "sem_altura.gv",
        b"component {
  tableview(::items = @linhas, var = l, row_height = 30) {
    tablecolumn(key = nome, label = NOME) { text(@l.nome) }
    tablecolumn(key = fim, label = FIM, width = 80)
  }
}",
    ),
];

const JANELA: Size = Size::new(400.0, 300.0);

fn linhas(total: usize) -> String {
    let linhas: Vec<_> = (0..total)
        // A primeira linha é a mais larga: some da janela ao rolar.
        .map(|i| {
            let nome = if i == 0 {
                "um nome bem comprido".into()
            } else {
                format!("n{i}")
            };
            serde_json::json!({ "id": i, "nome": nome, "fim": format!("f{i}") })
        })
        .collect();
    serde_json::Value::from(linhas).to_string()
}

fn motor(tela: &str, total: usize) -> GlacierUI {
    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(ARQUIVOS));
    let mut motor = GlacierUI::new().with_asset_source(assets);
    motor.define_data("linhas", &linhas(total));
    motor.define_data(
        "colunas",
        r#"[{"key":"nome","label":"NOME"},{"key":"fim","label":"FIM","width":"80"}]"#,
    );
    motor
        .register_component(tela, &format!("{tela}.gv"))
        .unwrap();
    motor.navigate_to(tela);
    motor
}

fn no_da_tabela(motor: &mut GlacierUI, tela: &str) -> u64 {
    fn anda(no: &UiNode) -> Option<u64> {
        if matches!(no.kind, NodeType::TableView { .. }) {
            return Some(no.node_id);
        }
        no.children.iter().find_map(anda)
    }
    anda(motor.evaluated(tela).unwrap()).unwrap()
}

/// Cada texto montado, com a caixa dele, e a altura do conteúdo que rola.
#[derive(Default)]
struct Montado {
    textos: Vec<(String, Rectangle)>,
    conteudo: f32,
}

impl Montado {
    fn y(&self, texto: &str) -> f32 {
        self.caixa(texto).center_y()
    }

    fn caixa(&self, texto: &str) -> Rectangle {
        let achado = self.textos.iter().find(|(t, _)| t == texto);
        achado
            .unwrap_or_else(|| panic!("{texto:?} não foi montado"))
            .1
    }

    /// Os índices das linhas montadas, pela coluna FIM.
    fn linhas(&self) -> Vec<usize> {
        let de = |t: &str| t.strip_prefix('f').and_then(|n| n.parse().ok());
        self.textos.iter().filter_map(|(t, _)| de(t)).collect()
    }
}

impl Operation for Montado {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&Id>, bounds: Rectangle, text: &str) {
        self.textos.push((text.to_string(), bounds));
    }

    fn scrollable(
        &mut self,
        _id: Option<&Id>,
        _bounds: Rectangle,
        content_bounds: Rectangle,
        _translation: iced::Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        self.conteudo = content_bounds.height;
    }
}

fn renderizador() -> iced::Renderer {
    iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::DEFAULT,
        iced::Pixels(16.0),
    ))
}

/// Um quadro: monta, entrega os eventos, e devolve o que foi montado e as mensagens.
fn quadro(
    motor: &GlacierUI,
    tela: &str,
    cache: Cache,
    eventos: &[Event],
) -> (Montado, Vec<EngineMessage>, Cache) {
    let mut renderer = renderizador();
    let mut ui = UserInterface::build(motor.render(tela).unwrap(), JANELA, cache, &mut renderer);
    let mut mensagens = Vec::new();
    let _ = ui.update(
        eventos,
        mouse::Cursor::Available(Point::new(100.0, 100.0)),
        &mut renderer,
        &mut iced::advanced::clipboard::Null,
        &mut mensagens,
    );
    let mut m = Montado::default();
    ui.operate(&renderer, &mut m);
    (m, mensagens, ui.into_cache())
}

fn monta(motor: &GlacierUI, tela: &str) -> Montado {
    quadro(motor, tela, Cache::default(), &[]).0
}

fn rola(motor: &mut GlacierUI, tela: &str, offset: f32) {
    let key = no_da_tabela(motor, tela);
    let _ = motor.dispatch(&EngineMessage::Scrolled { key, offset });
}

#[test]
fn so_as_linhas_visiveis_sao_montadas() {
    for tela in ["decorada", "simples"] {
        let mut motor = motor(tela, 1000);
        let topo = monta(&motor, tela);
        // 200 px são 7 linhas de 30, mais uma de borda e a margem de três de cada lado.
        assert_eq!(topo.linhas(), (0..14).collect::<Vec<_>>(), "{tela}");

        rola(&mut motor, tela, 15_000.0);
        let meio = monta(&motor, tela);
        assert_eq!(meio.linhas(), (497..511).collect::<Vec<_>>(), "{tela}");
        // O cabeçalho segue montado, e cada linha está onde estaria com todas montadas.
        meio.caixa("NOME");
        let passo = (meio.y("f500") - topo.y("f0")) / 500.0;
        assert!((passo - 30.0).abs() < 0.01, "{tela}: passo {passo}");

        rola(&mut motor, tela, 1e9);
        let fim = monta(&motor, tela);
        assert_eq!(fim.linhas(), (986..1000).collect::<Vec<_>>(), "{tela}");
        assert_eq!(topo.conteudo, meio.conteudo, "{tela}");
        assert_eq!(topo.conteudo, fim.conteudo, "{tela}");
        assert!(
            topo.conteudo > 30_000.0 && topo.conteudo < 30_060.0,
            "{tela}"
        );
    }
}

#[test]
fn sem_row_height_ou_sem_height_todas_sao_montadas() {
    for tela in ["medida", "sem_altura"] {
        assert_eq!(monta(&motor(tela, 200), tela).linhas().len(), 200, "{tela}");
    }
    // A altura declarada vale mesmo onde não há rolagem.
    let m = monta(&motor("sem_altura", 200), "sem_altura");
    assert!((m.y("f10") - m.y("f0") - 300.0).abs() < 0.01);
}

/// Uma lista rolada que um filtro encolhe: o `scrollable` não avisa a rolagem nova quando
/// tudo passa a caber, e as linhas de cima não podem ficar em branco.
#[test]
fn encolher_a_lista_rolada_mostra_todas_as_linhas() {
    let mut motor = motor("decorada", 1000);
    rola(&mut motor, "decorada", 15_000.0);
    motor.define_data("linhas", &linhas(5));
    motor.reevaluate_all().unwrap();
    assert_eq!(monta(&motor, "decorada").linhas(), [0, 1, 2, 3, 4]);
}

/// As colunas ficam onde estavam quando a linha mais larga sai da janela.
#[test]
fn as_colunas_nao_dancam_ao_rolar() {
    for tela in ["decorada", "simples"] {
        let mut motor = motor(tela, 1000);
        let antes = monta(&motor, tela);
        rola(&mut motor, tela, 15_000.0);
        let depois = monta(&motor, tela);
        assert_eq!(antes.caixa("FIM").x, depois.caixa("FIM").x, "{tela}");
    }
}

/// A roda do mouse chega ao motor como a rolagem do nó da tabela, que é de onde o render lê.
#[test]
fn a_roda_avisa_a_rolagem_da_tabela() {
    let mut motor = motor("decorada", 1000);
    let key = no_da_tabela(&mut motor, "decorada");
    let agora = iced::time::Instant::now();
    let mut cache = quadro(&motor, "decorada", Cache::default(), &[]).2;
    let mut vistos = Vec::new();
    for i in 0..60u64 {
        let mut eventos = vec![Event::Window(window::Event::RedrawRequested(
            agora + std::time::Duration::from_millis(16 * i),
        ))];
        if i == 0 {
            eventos.push(Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: -5.0 },
            }));
        }
        let (_, mensagens, c) = quadro(&motor, "decorada", cache, &eventos);
        cache = c;
        vistos.extend(mensagens.into_iter().filter_map(|m| match m {
            EngineMessage::Scrolled { key, offset } => Some((key, offset)),
            _ => None,
        }));
    }
    let ultimo = vistos.last().expect("nenhum aviso de rolagem");
    assert_eq!(ultimo.0, key);
    assert!(ultimo.1 > 50.0, "{vistos:?}");
}
