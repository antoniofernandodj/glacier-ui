//! Os blocos com eventos de verdade: a tela avaliada vira widgets, os eventos passam por eles e as
//! mensagens voltam ao motor.

use iced::advanced::clipboard;
use iced::time::{Duration, Instant};
use iced::{Event, Point, Size, keyboard, mouse, touch, window};
use iced_runtime::UserInterface;
use iced_runtime::user_interface::Cache;

use crate::{EngineMessage, GlacierUI, NodeType, UiNode};

pub(crate) struct Banco {
    pub motor: GlacierUI,
    cache: Option<Cache>,
    desenhista: iced::Renderer,
    pub cursor: mouse::Cursor,
    pub tamanho: Size,
    /// As ações que saíram e não são do contexto.
    pub acoes: Vec<String>,
    /// Quanto o relógio dos quadros anda à frente.
    adiante: Duration,
}

impl Banco {
    pub fn novo(nome: &str, markup: &str) -> Self {
        let d = std::env::temp_dir().join(format!("glacier_blocos_{nome}"));
        std::fs::create_dir_all(&d).unwrap();
        let arquivo = d.join("tela.gv");
        std::fs::write(
            &arquivo,
            format!("component {{\n  resources {{ script(src = \"tela.luau\") }}\n{markup}\n}}\n"),
        )
        .unwrap();
        std::fs::write(d.join("tela.luau"), "function nada() end\n").unwrap();
        let mut motor = GlacierUI::new();
        motor
            .register_component("tela", arquivo.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{e}"));
        motor.navigate_to("tela");
        motor.reevaluate_all().unwrap();
        Self {
            motor,
            cache: Some(Cache::default()),
            desenhista: iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
                iced::Font::DEFAULT,
                iced::Pixels(16.0),
            )),
            cursor: mouse::Cursor::Unavailable,
            tamanho: Size::new(400.0, 200.0),
            acoes: vec![],
            adiante: Duration::ZERO,
        }
    }

    pub fn com(mut self, chave: &str, valor: &str) -> Self {
        self.dado(chave, valor);
        self
    }

    pub fn dado(&mut self, chave: &str, valor: &str) {
        self.motor.define_data(chave, valor);
        self.motor.reevaluate_all().unwrap();
    }

    pub fn ler(&self, chave: &str) -> String {
        self.motor.context().get(chave).cloned().unwrap_or_default()
    }

    /// Um evento, e o quadro que vem depois dele.
    pub fn evento(&mut self, e: Event) {
        for e in [Some(e), None] {
            let e = e.unwrap_or_else(|| {
                Event::Window(window::Event::RedrawRequested(
                    Instant::now() + self.adiante,
                ))
            });
            let mut ui = UserInterface::build(
                self.motor.render("tela").unwrap(),
                self.tamanho,
                self.cache.take().unwrap(),
                &mut self.desenhista,
            );
            let mut saiu = vec![];
            let _ = ui.update(
                &[e],
                self.cursor,
                &mut self.desenhista,
                &mut clipboard::Null,
                &mut saiu,
            );
            self.cache = Some(ui.into_cache());
            for m in saiu {
                match &m {
                    EngineMessage::UiClick(a) => self.acoes.push(a.clone()),
                    EngineMessage::UiInputTyped { action, value, .. } => {
                        self.acoes.push(format!("{action} {value}"));
                    }
                    EngineMessage::UiInputChanged { action, value }
                        if action.starts_with("video:") =>
                    {
                        self.acoes.push(format!("{action} {value}"));
                    }
                    // Abriria uma sessão de verdade, e o estado seria o dela.
                    EngineMessage::VideoMontado(_) => {}
                    _ => {
                        let _ = self.motor.dispatch(&m);
                    }
                }
            }
        }
    }

    pub fn quadro(&mut self) {
        self.evento(Event::Window(window::Event::RedrawRequested(
            Instant::now() + self.adiante,
        )));
    }

    pub fn passa(&mut self, ms: u64) {
        self.adiante += Duration::from_millis(ms);
        self.quadro();
    }

    pub fn move_para(&mut self, x: f32, y: f32) {
        let position = Point::new(x, y);
        self.cursor = mouse::Cursor::Available(position);
        self.evento(Event::Mouse(mouse::Event::CursorMoved { position }));
    }

    pub fn aperta(&mut self) {
        self.evento(Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        )));
    }

    pub fn solta(&mut self) {
        self.evento(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        )));
    }

    pub fn toca(&mut self, x: f32, y: f32) {
        let (id, position) = (touch::Finger(1), Point::new(x, y));
        self.evento(Event::Touch(touch::Event::FingerPressed { id, position }));
        self.evento(Event::Touch(touch::Event::FingerLifted { id, position }));
    }

    /// Um ponto que não é preto, na imagem da tela.
    pub fn pinta_em(&self, x: u32, y: u32) -> [u8; 4] {
        crate::captura::desenhar(
            self.motor.render("tela").unwrap(),
            &iced::Theme::Dark,
            self.tamanho,
            1.0,
            None,
        )
        .pixel(x, y)
        .unwrap()
    }

    pub fn nos(&mut self) -> Vec<&UiNode> {
        fn anda<'a>(n: &'a UiNode, out: &mut Vec<&'a UiNode>) {
            out.push(n);
            n.children.iter().for_each(|c| anda(c, out));
        }
        let mut v = vec![];
        anda(self.motor.evaluated("tela").unwrap(), &mut v);
        v
    }
}

const BARRA: &str = r#"
  column {
    space(height = 50)
    seekbar(position = @pos, duration = 100, buffered = 80, ::hover = @sob, on_seek = video.seek("f")) {
      container(slot = track, height = 4, background = #0000FF) { }
      container(slot = buffered, height = 4, background = #00FF00) { }
      container(slot = played, height = 4, background = #FF0000) { }
    }
  }"#;

#[test]
fn a_seekbar_poe_cada_parte_no_lugar_dela() {
    let b = Banco::novo("partes", BARRA).com("pos", "25");
    // A barra tem 16 px de altura; as faixas, 4 no meio.
    let cor = |x| b.pinta_em(x, 58);
    assert_eq!(cor(50), [255, 0, 0, 255]);
    assert_eq!(cor(200), [0, 255, 0, 255]);
    assert_eq!(cor(380), [0, 0, 255, 255]);
    assert_ne!(b.pinta_em(50, 53), [255, 0, 0, 255]);
}

/// Um torrent baixa fora de ordem: a mesma parte aparece em cada trecho.
#[test]
fn a_seekbar_mostra_varios_trechos() {
    let varios = BARRA.replace("buffered = 80", "buffered = @trechos");
    let mut b = Banco::novo("trechos", &varios).com("pos", "0");
    b.motor.define_value(
        "trechos",
        serde_json::json!([[75, 100], [10, 25], [40, 40]]),
    );
    b.motor.reevaluate_all().unwrap();
    let (azul, verde) = ([0, 0, 255, 255], [0, 255, 0, 255]);
    for (x, cor) in [
        (20, azul),
        (60, verde),
        (160, azul),
        (320, verde),
        (390, verde),
    ] {
        assert_eq!(b.pinta_em(x, 58), cor, "{x}");
    }
    // Nada baixado ainda: a barra segue inteira.
    b.motor.define_value("trechos", serde_json::json!([]));
    b.motor.reevaluate_all().unwrap();
    assert_eq!(b.pinta_em(60, 58), azul);
}

#[test]
fn a_seekbar_so_pula_ao_soltar() {
    let mut b = Banco::novo("pular", BARRA).com("pos", "25");
    b.move_para(100.0, 58.0);
    assert_eq!(b.ler("sob"), "25");
    b.aperta();
    b.move_para(300.0, 58.0);
    assert!(b.acoes.is_empty(), "{:?}", b.acoes);
    // Fora da barra, o arrasto continua.
    b.move_para(360.0, 190.0);
    b.solta();
    assert_eq!(b.acoes, ["video:seek:f 90.00"]);
    // Sem duração não há aonde ir.
    let mut b = Banco::novo("vivo", &BARRA.replace("duration = 100", "duration = 0"));
    b.move_para(100.0, 58.0);
    b.aperta();
    b.solta();
    assert!(b.acoes.is_empty(), "{:?}", b.acoes);
}

#[test]
fn a_seekbar_aceita_o_dedo() {
    let mut b = Banco::novo("dedo", BARRA).com("pos", "0");
    let id = touch::Finger(7);
    let em = |x| Point::new(x, 58.0);
    b.evento(Event::Touch(touch::Event::FingerPressed {
        id,
        position: em(40.0),
    }));
    b.evento(Event::Touch(touch::Event::FingerMoved {
        id,
        position: em(200.0),
    }));
    b.evento(Event::Touch(touch::Event::FingerLifted {
        id,
        position: em(200.0),
    }));
    assert_eq!(b.acoes, ["video:seek:f 50.00"]);
}

const PARADA: &str = r#"
  idlearea(::idle = @parado, after = 1000, hold = @menu, on_idle = sumiu(), on_active = voltou()) {
    column(width = fill, height = fill) {
      text("controles", if = !@parado)
    }
  }"#;

fn textos(b: &mut Banco) -> Vec<String> {
    b.nos()
        .iter()
        .filter_map(|n| match &n.kind {
            NodeType::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_idlearea_para_e_volta() {
    let mut b = Banco::novo("parada", PARADA);
    b.move_para(10.0, 10.0);
    assert_eq!(textos(&mut b), ["controles"]);
    b.passa(1100);
    assert_eq!(b.ler("parado"), "true");
    assert!(textos(&mut b).is_empty());
    // O mesmo lugar não é um movimento.
    b.adiante = Duration::ZERO;
    b.move_para(10.0, 10.0);
    assert_eq!(b.ler("parado"), "true");
    b.move_para(12.0, 10.0);
    assert_eq!(b.ler("parado"), "false");
    assert_eq!(textos(&mut b), ["controles"]);
    assert_eq!(b.acoes, ["sumiu", "voltou"]);
}

#[test]
fn a_idlearea_espera_enquanto_segura() {
    let mut b = Banco::novo("segura", PARADA).com("menu", "audio");
    b.passa(5000);
    assert_ne!(b.ler("parado"), "true");
    b.dado("menu", "");
    b.passa(1100);
    assert_eq!(b.ler("parado"), "true");
    // Uma tecla também acorda.
    b.adiante = Duration::ZERO;
    b.evento(Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(keyboard::key::Named::Space),
        modified_key: keyboard::Key::Named(keyboard::key::Named::Space),
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    }));
    assert_eq!(b.ler("parado"), "false");
}

#[test]
fn um_toque_mostra_e_outro_esconde() {
    let mut b = Banco::novo("toque", PARADA);
    b.passa(1100);
    b.adiante = Duration::ZERO;
    b.toca(50.0, 50.0);
    assert_eq!(b.ler("parado"), "false");
    b.toca(50.0, 50.0);
    assert_eq!(b.ler("parado"), "true");
}

#[test]
fn o_flash_so_aparece_quando_muda() {
    let mut b = Banco::novo(
        "flash",
        r#"
  column {
    flash(value = @volume, duration = 1000) { container(width = 40, height = 20, background = #FF0000) { } }
    container(width = 40, height = 20, background = #0000FF) { }
  }"#,
    );
    // Escondido, não ocupa espaço: o azul está no topo. A imagem começa de um estado novo, então o
    // teste do que se vê é o do tamanho, por um clique que cairia no de baixo.
    assert_eq!(b.pinta_em(10, 5), [0, 0, 255, 255]);
    let altura = |b: &mut Banco| {
        let mut ui = UserInterface::build(
            b.motor.render("tela").unwrap(),
            b.tamanho,
            b.cache.take().unwrap(),
            &mut b.desenhista,
        );
        let tema = iced::Theme::Dark;
        ui.draw(
            &mut b.desenhista,
            &tema,
            &iced::advanced::renderer::Style {
                text_color: iced::Color::WHITE,
            },
            mouse::Cursor::Unavailable,
        );
        b.cache = Some(ui.into_cache());
        use iced::advanced::renderer::Headless;
        let px = b
            .desenhista
            .screenshot(Size::new(400, 200), 1.0, iced::Color::BLACK);
        px[(5 * 400 + 10) * 4] == 255
    };
    b.quadro();
    b.dado("volume", "50");
    b.quadro();
    assert!(!altura(&mut b), "o primeiro valor não é uma mudança");
    b.dado("volume", "55");
    b.quadro();
    assert!(altura(&mut b), "mudou e não apareceu");
    b.passa(1100);
    assert!(!altura(&mut b), "não sumiu");
}

const VIDEO: &str = r#"
  stack(width = fill, height = fill) {
    video(name = f, src = "a.mkv", gestures = true, fullscreen_target = palco, width = fill, height = fill)
    container(width = 100, height = 40, cursor = default) { }
  }"#;

#[test]
fn os_gestos_do_video() {
    let mut b = Banco::novo("gestos", VIDEO);
    b.move_para(200.0, 100.0);
    b.aperta();
    b.solta();
    assert!(b.acoes.is_empty(), "ainda pode ser duplo: {:?}", b.acoes);
    b.passa(300);
    assert_eq!(b.acoes, ["video:toggle:f"]);
    b.acoes.clear();
    b.adiante = Duration::ZERO;
    b.aperta();
    b.solta();
    b.aperta();
    b.solta();
    b.passa(300);
    assert_eq!(b.acoes, ["window:toggle_fullscreen:palco"]);
    b.acoes.clear();
    b.evento(Event::Mouse(mouse::Event::WheelScrolled {
        delta: mouse::ScrollDelta::Lines { x: 0.0, y: -1.0 },
    }));
    assert_eq!(b.acoes, ["video:volume_by:f:-0.050"]);
    b.acoes.clear();
    // Uma barra com `cursor` por cima fica com o clique.
    b.move_para(20.0, 20.0);
    b.aperta();
    b.passa(300);
    assert!(b.acoes.is_empty(), "{:?}", b.acoes);
}

#[test]
fn os_toques_do_video() {
    let mut b = Banco::novo("toques", VIDEO);
    b.toca(380.0, 100.0);
    assert!(b.acoes.is_empty());
    b.toca(380.0, 100.0);
    b.toca(380.0, 100.0);
    b.toca(20.0, 100.0);
    b.toca(20.0, 100.0);
    b.toca(200.0, 100.0);
    b.toca(200.0, 100.0);
    assert_eq!(
        b.acoes,
        [
            "video:skip:f:10",
            "video:skip:f:10",
            "video:skip:f:-10",
            "video:toggle:f"
        ]
    );
}

#[test]
fn a_tela_cheia_pode_ser_de_um_no_so() {
    let mut b = Banco::novo(
        "palco",
        r#"
  column(width = fill, height = fill) {
    container(width = fill, height = 100, background = #0000FF) { }
    container(id = palco, width = 100, height = 50, background = #FF0000) { }
    container(id = outro, width = 100, height = 50, background = #00FF00) { }
  }"#,
    );
    let azul = [0, 0, 255, 255];
    let vermelho = [255, 0, 0, 255];
    assert_eq!(b.pinta_em(300, 50), azul);
    b.motor.mira_a_tela_cheia("palco");
    assert_eq!(b.pinta_em(300, 50), azul, "a janela ainda não mudou");
    b.dado(crate::daemon::WINDOW_FULLSCREEN_KEY, "true");
    assert_eq!(b.pinta_em(300, 50), vermelho);
    // Já cheia, um alvo novo troca o nó, e sair não muda nada até a janela mudar.
    b.motor.mira_a_tela_cheia("outro");
    b.motor.mira_a_tela_cheia("");
    assert_eq!(b.pinta_em(300, 50), [0, 255, 0, 255]);
    b.dado(crate::daemon::WINDOW_FULLSCREEN_KEY, "false");
    assert_eq!(b.pinta_em(300, 50), azul);
    // Sem alvo, é a tela inteira.
    b.motor.mira_a_tela_cheia("");
    b.dado(crate::daemon::WINDOW_FULLSCREEN_KEY, "true");
    assert_eq!(b.pinta_em(300, 50), azul);
}

/// Uma lista que rola, com uma peça ao lado: a lista some por `visibility: hidden` ou por outra
/// coisa ir à tela cheia.
const LISTA: &str = r#"
  stack(width = fill, height = fill) {
    style { .fora { visibility: hidden; } }
    column(width = fill, height = fill, :class.fora = @filme != "") {
      shortcut(key = q, on_press = video.pause("x"))
      scrollable(width = fill, height = fill) {
        column(width = fill) {
          button("a", width = fill, height = 300, on_click = video.play("a"))
          button("b", width = fill, height = 900, on_click = video.play("b"))
        }
      }
    }
    container(id = palco, width = 10, height = 10, background = #FF0000) { }
  }"#;

impl Banco {
    fn clica(&mut self) -> Vec<String> {
        self.acoes.clear();
        self.move_para(200.0, 100.0);
        self.aperta();
        self.solta();
        std::mem::take(&mut self.acoes)
    }

    fn rola(&mut self) {
        self.move_para(200.0, 100.0);
        self.evento(Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -400.0 },
        }));
        (0..20).for_each(|_| self.passa(50));
    }
}

#[test]
fn o_escondido_volta_com_a_rolagem() {
    let mut b = Banco::novo("escondido", LISTA).com("filme", "");
    assert_eq!(b.clica(), ["video:play:a"]);
    b.rola();
    assert_eq!(b.clica(), ["video:play:b"]);

    let vista = b.pinta_em(200, 100);
    b.dado("filme", "x");
    assert_ne!(b.pinta_em(200, 100), vista);
    assert!(b.clica().is_empty(), "o escondido não recebe o clique");
    b.rola();
    assert_eq!(b.motor.atalho_para("q"), None);

    b.dado("filme", "");
    assert_eq!(b.pinta_em(200, 100), vista);
    assert_eq!(b.clica(), ["video:play:b"]);
}

#[test]
fn a_tela_cheia_de_um_no_devolve_a_tela_como_estava() {
    let mut b = Banco::novo("palco_rolagem", LISTA).com("filme", "");
    b.rola();
    b.motor.mira_a_tela_cheia("palco");
    b.dado(crate::daemon::WINDOW_FULLSCREEN_KEY, "true");
    assert_eq!(b.pinta_em(200, 100), [255, 0, 0, 255]);
    assert!(b.clica().is_empty());
    b.dado(crate::daemon::WINDOW_FULLSCREEN_KEY, "false");
    assert_eq!(b.clica(), ["video:play:b"]);
}

#[test]
fn todo_icone_e_um_svg() {
    for nome in super::icones::NOMES {
        let svg = super::icones::embutido(&format!("glacier:{nome}")).unwrap();
        let texto = std::str::from_utf8(svg).unwrap();
        roxmltree::Document::parse(texto).unwrap_or_else(|e| panic!("{nome}: {e}"));
    }
    assert!(super::icones::embutido("icones/play.svg").is_none());
    let b = Banco::novo(
        "icone",
        r#"
  svg(source = "glacier:stop", color = #FF0000, width = 100, height = 100)"#,
    );
    assert_eq!(b.pinta_em(50, 50), [255, 0, 0, 255]);
}

/// Em debug, cada nível da árvore gasta uns 170 KB de pilha, e a thread de um teste tem 2 MB. A
/// principal de um app tem 8 MB no Linux; em release o player cabe em 512 KB.
fn com_pilha(f: fn()) {
    let r = std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(f)
        .unwrap()
        .join();
    if let Err(e) = r {
        std::panic::resume_unwind(e);
    }
}

/// O `videoplayer` com o estado que o motor de vídeo gravaria.
fn player(nome: &str, uso: &str, estado: &str) -> Banco {
    let mut b = Banco::novo(
        nome,
        &format!("  column(width = fill, height = fill) {{ {uso} }}"),
    );
    b.tamanho = Size::new(900.0, 500.0);
    let chaves: Vec<(Vec<String>, Vec<String>)> = b
        .nos()
        .iter()
        .filter_map(|n| match &n.kind {
            NodeType::Video(v) => {
                let m = crate::video::Montagem::from(&**v);
                Some((m.estado, m.faixas))
            }
            _ => None,
        })
        .collect();
    let [(estados, faixas)] = chaves.as_slice() else {
        panic!("um `video`: {chaves:?}");
    };
    let base = serde_json::json!({
        "status": "playing", "position": 65, "duration": 3700, "buffered": 900, "seekable": true,
        "volume": 0.8, "muted": false, "speed": 1, "error": "",
    });
    let mut e = base;
    let troca: serde_json::Value = serde_json::from_str(estado).unwrap();
    for (k, v) in troca.as_object().unwrap() {
        e[k] = v.clone();
    }
    for c in estados {
        b.motor.define_value(c, e.clone());
    }
    let t = serde_json::json!({
        "audio": [
            { "id": 1, "title": "", "lang": "pt", "selected": true },
            { "id": 2, "title": "Comentários", "lang": "en", "selected": false },
        ],
        "subtitles": [{ "id": 3, "title": "", "lang": "", "selected": false }],
        "video": [], "chapters": [],
    });
    for c in faixas {
        b.motor.define_value(c, t.clone());
    }
    b.motor.reevaluate_all().unwrap();
    b
}

fn botoes(b: &mut Banco) -> Vec<String> {
    b.nos()
        .iter()
        .filter_map(|n| match &n.kind {
            NodeType::Button { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn acoes_dos_botoes(b: &mut Banco) -> Vec<String> {
    b.nos()
        .iter()
        .filter_map(|n| match &n.kind {
            NodeType::Button { on_click, .. } => on_click.clone(),
            _ => None,
        })
        .collect()
}

#[test]
fn o_videoplayer_monta_a_barra_e_os_menus() {
    com_pilha(|| {
        let mut b = player(
            "player",
            r#"videoplayer(name = f, src = "a.mkv", title = "Um filme", ::state = @meu, on_ended = acabou())"#,
            "{}",
        );
        let mut textos = textos(&mut b);
        textos.extend(botoes(&mut b));
        for t in ["Um filme", "1:05 / 1:01:40", "Comentários en", "pt"] {
            assert!(textos.iter().any(|x| x == t), "{t}: {textos:?}");
        }
        let acoes = acoes_dos_botoes(&mut b);
        for a in [
            "video:pause:f",
            "video:toggle_mute:f",
            "video:speed:f:1.5",
            "video:select:f:audio:2",
            "video:select:f:subtitles:3",
            "video:select:f:subtitles",
            "window:toggle_fullscreen:player-f",
        ] {
            assert!(acoes.iter().any(|x| x == a), "{a}: {acoes:?}");
        }
        // O estado que o app pediu também é gravado.
        assert!(b.ler("meu").contains("3700"), "{}", b.ler("meu"));
        let video = b
            .nos()
            .iter()
            .find_map(|n| match &n.kind {
                NodeType::Video(v) => Some((**v).clone()),
                _ => None,
            })
            .unwrap();
        assert!(video.on_ended.ends_with("acabou"), "{}", video.on_ended);
        assert_eq!(video.on_error, "");
        assert!(b.nos().iter().any(|n| n.id.as_deref() == Some("player-f")));
    });
}

#[test]
fn os_controles_do_videoplayer_somem_e_voltam() {
    com_pilha(|| {
        let mut b = player("some", r#"videoplayer(name = f, src = "a.mkv")"#, "{}");
        let tem = |b: &mut Banco| {
            b.nos()
                .iter()
                .any(|n| matches!(n.kind, NodeType::Seekbar(_)))
        };
        b.move_para(300.0, 200.0);
        assert!(tem(&mut b));
        b.passa(2600);
        assert!(!tem(&mut b));
        b.adiante = Duration::ZERO;
        b.move_para(320.0, 200.0);
        assert!(tem(&mut b));
        // Pausado, ficam.
        let mut b = player(
            "fica",
            r#"videoplayer(name = f, src = "a.mkv")"#,
            r#"{ "status": "paused" }"#,
        );
        b.passa(9000);
        assert!(tem(&mut b));
        // Com um menu do app aberto, também; e a barra mostra os trechos que ele diz.
        let mut b = player(
            "segura",
            r#"videoplayer(name = f, src = "a.mkv", hold = @menu, buffered = @trechos)"#,
            "{}",
        );
        b.motor.define_value("menu", serde_json::json!(true));
        b.motor
            .define_value("trechos", serde_json::json!([[5, 10], [20, 30]]));
        b.motor.reevaluate_all().unwrap();
        b.passa(9000);
        let trechos = b.nos().into_iter().find_map(|n| match &n.kind {
            NodeType::Seekbar(s) => Some(crate::blocos::trechos(&s.buffered)),
            _ => None,
        });
        assert_eq!(trechos, Some(vec![(5.0, 10.0), (20.0, 30.0)]));
    });
}

#[test]
fn dois_videoplayers_tem_cada_um_o_seu_estado() {
    com_pilha(|| {
        let mut b = Banco::novo(
            "dois",
            r#"  column {
    videoplayer(name = a, src = "a.mkv", shortcuts = false)
    videoplayer(name = b, src = "b.mkv", features = "play fullscreen")
  }"#,
        );
        let chaves: Vec<_> = b
            .nos()
            .iter()
            .filter_map(|n| match &n.kind {
                NodeType::Video(v) => Some(v.state.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(chaves.len(), 2);
        assert_ne!(chaves[0], chaves[1]);
        let atalhos = b
            .nos()
            .iter()
            .filter(|n| matches!(n.kind, NodeType::Shortcut { .. }))
            .count();
        assert_eq!(atalhos, 23);
    });
}

#[test]
fn o_filedrop_so_aceita_o_que_pediu() {
    let mut b = Banco::novo(
        "solta",
        r#"
  filedrop(accepts = [srt, ".ASS"], ::over = @sobre, on_drop = video.add_subtitle("f")) {
    container(width = 40, height = 20) { }
  }"#,
    );
    let janela = |b: &mut Banco, e| b.evento(Event::Window(e));
    janela(&mut b, window::Event::FileHovered("/a/foto.png".into()));
    assert_ne!(b.ler("sobre"), "true");
    janela(&mut b, window::Event::FileDropped("/a/foto.png".into()));
    assert!(b.acoes.is_empty(), "{:?}", b.acoes);

    janela(&mut b, window::Event::FileHovered("/a/b:c.SRT".into()));
    assert_eq!(b.ler("sobre"), "true");
    janela(&mut b, window::Event::FilesHoveredLeft);
    assert_eq!(b.ler("sobre"), "false");
    janela(&mut b, window::Event::FileHovered("/a/b:c.SRT".into()));
    janela(&mut b, window::Event::FileDropped("/a/b:c.SRT".into()));
    assert_eq!(b.ler("sobre"), "false");
    assert_eq!(b.acoes, ["video:add_subtitle:f /a/b:c.SRT"]);
}

/// Com dois, o de dentro recebe o que aceita, e o de fora, o resto.
#[test]
fn filedrop_dentro_de_filedrop() {
    let mut b = Banco::novo(
        "solta_dois",
        r#"
  filedrop(on_drop = video.add_subtitle("fora")) {
    filedrop(accepts = [srt], on_drop = video.add_subtitle("dentro")) {
      container(width = 40, height = 20) { }
    }
  }"#,
    );
    for a in ["/a.srt", "/a.mkv"] {
        b.evento(Event::Window(window::Event::FileDropped(a.into())));
    }
    assert_eq!(
        b.acoes,
        [
            "video:add_subtitle:dentro /a.srt",
            "video:add_subtitle:fora /a.mkv"
        ]
    );
}

#[test]
fn value_of_le_a_chave_que_tem_o_nome_num_dado() {
    let mut b = Banco::novo(
        "value_of",
        r#"
  column {
    if value_of(@qual) { text("ligado") } else { text("desligado") }
    text(:text = value_of(@reg, "n") > 1 ? "mais" : "menos")
    text(value_of("nada") ?? "sem")
  }"#,
    );
    b.motor.define_value("ligado", serde_json::json!(false));
    b.motor.define_value("r", serde_json::json!({ "n": 2 }));
    b.dado("qual", "ligado");
    b.dado("reg", "r");
    assert_eq!(textos(&mut b), ["desligado", "mais", "sem"]);
    // Quem depende é a chave lida, e não só a que tem o nome.
    b.motor.define_value("ligado", serde_json::json!(true));
    b.motor.reevaluate_all().unwrap();
    assert_eq!(textos(&mut b), ["ligado", "mais", "sem"]);
}

fn clica(b: &mut Banco, quais: impl Fn(&str) -> bool) {
    let acao = acoes_dos_botoes(b).into_iter().find(|a| quais(a)).unwrap();
    let tarefa = b.motor.dispatch(&EngineMessage::UiClick(acao));
    // O que o componente disparou de volta.
    if let Some(mut saida) = iced_runtime::task::into_stream(tarefa) {
        use iced::futures::{StreamExt, executor::block_on};
        while let Some(a) = block_on(saida.next()) {
            if let iced_runtime::Action::Output(EngineMessage::UiInputChanged { action, value }) = a
            {
                b.acoes.push(format!("{action} {value}"));
            }
        }
    }
    b.motor.reevaluate_all().unwrap();
}

#[test]
fn o_painel_de_estilo_grava_o_registro_inteiro() {
    com_pilha(|| {
        let mut b = Banco::novo(
            "estilo",
            "  column { subtitlestyle(::value = @legenda, on_change = salvar()) }",
        );
        assert!(textos(&mut b).contains(&"100%".to_string()));
        let amostra = |b: &mut Banco| {
            let v = b.nos().into_iter().find_map(|n| match &n.kind {
                NodeType::SubtitleSample {
                    subtitle_style: s, ..
                } => Some(s.clone()),
                _ => None,
            });
            crate::video::EstiloDaLegenda::ler(&v.unwrap())
        };
        assert_eq!(amostra(&mut b), Default::default());
        clica(&mut b, |a| a.ends_with("|size|0.1"));
        clica(&mut b, |a| a.ends_with("|size|0.1"));
        clica(&mut b, |a| a.ends_with("|color|#FFE55C"));
        clica(&mut b, |a| a.ends_with("|position|-5"));
        clica(&mut b, |a| a.ends_with("|background|#00000080"));
        let liga = b
            .nos()
            .into_iter()
            .filter_map(|n| match &n.kind {
                NodeType::Toggle { on_toggle, .. } => Some(on_toggle.clone()),
                _ => None,
            })
            .find(|a| a.ends_with("|bold"))
            .unwrap();
        let _ = b.motor.dispatch(&EngineMessage::UiInputTyped {
            action: liga,
            value: "true".into(),
            kind: crate::widget::InputKind::Bool,
        });
        b.motor.reevaluate_all().unwrap();
        assert!(
            textos(&mut b).contains(&"120%".to_string()),
            "{:?}",
            textos(&mut b)
        );
        let e = amostra(&mut b);
        assert_eq!(
            (e.tamanho, e.cor, e.posicao),
            (1.2, [255, 229, 92, 255], 95.0)
        );
        assert!(e.negrito && e.fundo == [0, 0, 0, 128] && !e.sobre_o_autor);
        clica(&mut b, |a| a.contains("zera:"));
        let avisos = &b.acoes;
        assert!(
            avisos.len() == 6 && avisos.iter().all(|a| a.starts_with("salvar {")),
            "{avisos:?}"
        );
        assert!(
            avisos[4].contains("#00000080") && avisos[5].contains(r#""size":1}"#),
            "{avisos:?}"
        );
        assert_eq!(amostra(&mut b), Default::default());
    });
}

/// O que o app põe no menu das legendas vale dentro dele, com a ação da tela.
#[test]
fn o_app_entra_no_menu_das_legendas() {
    com_pilha(|| {
        let mut b = player(
            "slot_legendas",
            r#"videoplayer(name = f, src = "a.mkv") {
                column(slot = subtitles) {
                    each @achadas as a { button(@a.nome, on_click = baixar(@a.id)) }
                }
            }"#,
            "{}",
        );
        b.motor
            .define_value("achadas", serde_json::json!([{ "id": 7, "nome": "pt-BR" }]));
        b.motor.reevaluate_all().unwrap();
        let acoes = acoes_dos_botoes(&mut b);
        let i = |nome: &str| acoes.iter().position(|a| a.contains(nome));
        assert!(i("open_subtitle") < i("baixar"), "{acoes:?}");
        assert!(i("baixar").is_some(), "{acoes:?}");
    });
}

#[test]
fn as_legendas_no_videoplayer() {
    com_pilha(|| {
        let mut b = player(
            "legendas",
            r#"videoplayer(name = f, src = "a.mkv", ::subtitle_style = @jeito, subtitle_inset = 90)"#,
            r#"{ "subtitle_delay": -0.5, "notice": "não deu" }"#,
        );
        let video = |b: &mut Banco| {
            b.nos()
                .into_iter()
                .find_map(|n| match &n.kind {
                    NodeType::Video(v) => Some(crate::video::Montagem::from(&**v)),
                    _ => None,
                })
                .unwrap()
        };
        let m = video(&mut b);
        assert_eq!((m.recuo, m.ao_lado, m.atraso), (90.0, true, 0.0));
        assert!(
            textos(&mut b).contains(&"-0.5 s".to_string()),
            "{:?}",
            textos(&mut b)
        );
        assert!(textos(&mut b).contains(&"não deu".to_string()));
        let acoes = acoes_dos_botoes(&mut b);
        for a in ["video:open_subtitle:f", "video:subtitle_delay_by:f:-0.1"] {
            assert!(acoes.iter().any(|x| x == a), "{a}: {acoes:?}");
        }
        // A de dentro do vídeo não tem codificação a trocar.
        assert!(!acoes.iter().any(|a| a.contains("subtitle_encoding")));
        let faixas = b.nos().into_iter().find_map(|n| match &n.kind {
            NodeType::Video(v) => Some(crate::video::Montagem::from(&**v).faixas[0].clone()),
            _ => None,
        });
        b.motor.define_value(
            &faixas.unwrap(),
            serde_json::json!({ "audio": [], "video": [], "chapters": [], "subtitles": [
                { "id": 1, "title": "", "lang": "pt", "selected": true, "forced": true, "encoding": "windows-1252" },
            ] }),
        );
        b.motor.reevaluate_all().unwrap();
        let acoes = acoes_dos_botoes(&mut b);
        assert!(
            acoes
                .iter()
                .any(|a| a == "video:subtitle_encoding:f:windows-1251"),
            "{acoes:?}"
        );

        // O painel da barra escreve na chave do app, e o vídeo lê dela.
        clica(&mut b, |a| a.ends_with("|size|0.1"));
        assert!(b.ler("jeito").contains("1.1"), "{}", b.ler("jeito"));
        assert_eq!(video(&mut b).estilo.tamanho, 1.1);

        // Sem os controles, a legenda desce.
        b.move_para(300.0, 200.0);
        b.passa(2600);
        assert_eq!(video(&mut b).recuo, 0.0);
    });
}
