//! `image(zoom = …)`: a imagem que se amplia e se arrasta.
//!
//! O `scrollable` do `iced` não serve aqui: os gestos que se esperam de um
//! visualizador mexem no zoom e na rolagem **juntos** — o ponto sob o mouse
//! tem de continuar sob o mouse depois de ampliar —, então o deslocamento mora
//! neste widget.
//!
//! - uma lupa segue o mouse sobre a imagem, desenhada aqui: o cursor `zoom-in`
//!   do sistema falta em vários temas e cai na seta sem avisar;
//! - clique amplia e clique secundário reduz;
//! - `Ctrl` + rolagem amplia e reduz;
//! - `Espaço` + arrasto move a imagem; a rolagem sozinha também.
//!
//! O fator é do app: o widget só o **pede**, por `on_zoom`, com o valor novo
//! como último argumento. Sem `on_zoom`, restam o arrasto e a rolagem.

use iced::advanced::image::{self as core_image, Renderer as _};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::keyboard::{self, key::Named};
use iced::widget::{image, svg};
use iced::{Border, Color, Element, Event, Length, Point, Rectangle, Size, Vector, mouse, window};

use std::sync::LazyLock;

use crate::EngineMessage;

/// Quanto um clique, ou um dente da roda, multiplica o zoom.
const PASSO: f32 = 1.25;
const MINIMO: f32 = 0.1;
const MAXIMO: f32 = 20.0;
/// Um clique que andou mais que isto era um arrasto.
const FOLGA: f32 = 5.0;
/// Pixels por linha de rolagem.
const LINHA: f32 = 60.0;

/// Lado da lupa, e onde fica nela o centro da lente, que é o ponto do mouse.
const LUPA: f32 = 30.0;
const LENTE: f32 = 12.0 * LUPA / 32.0;

/// A lupa com `+` ou `−`: traço claro sobre contorno escuro, para aparecer em
/// qualquer imagem.
fn lupa(menos: bool) -> svg::Handle {
    static MAIS: LazyLock<svg::Handle> = LazyLock::new(|| desenho("M8 12h8M12 8v8"));
    static MENOS: LazyLock<svg::Handle> = LazyLock::new(|| desenho("M8 12h8"));
    if menos { MENOS.clone() } else { MAIS.clone() }
}

fn desenho(sinal: &str) -> svg::Handle {
    let traco = format!("M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18M18.5 18.5L28 28{sinal}");
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32' fill='none' \
         stroke-linecap='round'><path d='{traco}' stroke='#000' stroke-width='5'/>\
         <path d='{traco}' stroke='#fff' stroke-width='2'/></svg>"
    );
    svg::Handle::from_memory(svg.into_bytes())
}

/// O tamanho da imagem na tela: o que cabe em `area`, vezes o zoom.
pub(crate) fn zoomed_size(natural: (u32, u32), area: Size, fator: f32) -> Size {
    let (w, h) = (natural.0.max(1) as f32, natural.1.max(1) as f32);
    let cabe = (area.width / w).min(area.height / h);
    let escala = cabe * fator.clamp(MINIMO, MAXIMO);
    Size::new(w * escala, h * escala)
}

/// Canto da imagem em relação à área: centrada no eixo em que cabe.
fn origem(imagem: Size, area: Size, desloc: Vector) -> Point {
    let eixo = |i: f32, a: f32, d: f32| if i <= a { (a - i) / 2.0 } else { -d };
    Point::new(
        eixo(imagem.width, area.width, desloc.x),
        eixo(imagem.height, area.height, desloc.y),
    )
}

/// O deslocamento dentro do que há para rolar.
fn limitado(desloc: Vector, imagem: Size, area: Size) -> Vector {
    Vector::new(
        desloc.x.clamp(0.0, (imagem.width - area.width).max(0.0)),
        desloc.y.clamp(0.0, (imagem.height - area.height).max(0.0)),
    )
}

/// O deslocamento que mantém sob `ancora` o mesmo ponto da imagem.
fn ancorado(antes: Size, depois: Size, area: Size, desloc: Vector, ancora: Point) -> Vector {
    let o = origem(antes, area, desloc);
    let fx = ((ancora.x - o.x) / antes.width.max(1.0)).clamp(0.0, 1.0);
    let fy = ((ancora.y - o.y) / antes.height.max(1.0)).clamp(0.0, 1.0);
    let novo = Vector::new(fx * depois.width - ancora.x, fy * depois.height - ancora.y);
    limitado(novo, depois, area)
}

#[derive(Default)]
struct Estado {
    fonte: String,
    /// O fator e a área do último layout.
    visto: Option<(f32, Size)>,
    desloc: Vector,
    /// Onde o mouse pediu o zoom; sem ele, ancora no centro.
    ancora: Option<Point>,
    /// Já pedido e ainda não devolvido pelo app: dois dentes da roda no mesmo
    /// quadro somam.
    pedido: Option<f32>,
    espaco: bool,
    ctrl: bool,
    /// Onde o botão desceu, à espera de soltar sem arrastar.
    clique: Option<(mouse::Button, Point)>,
    /// Ponto e deslocamento no começo do arrasto.
    arrasto: Option<(Point, Vector)>,
    /// A lupa está na tela e precisa sumir quando o mouse sair.
    lupa_visivel: bool,
}

pub(crate) struct Zoomable {
    pub source: String,
    pub handle: image::Handle,
    pub natural: (u32, u32),
    pub fator: f32,
    pub on_zoom: String,
    pub width: Length,
    pub height: Length,
}

impl Zoomable {
    /// Onde desenhar a lupa: sobre a imagem, quando um clique daria zoom.
    fn mira(&self, estado: &Estado, area: Rectangle, cursor: mouse::Cursor) -> Option<Point> {
        if self.on_zoom.is_empty() || estado.espaco || estado.arrasto.is_some() {
            return None;
        }
        cursor.position_over(area)
    }

    fn pedir(&self, estado: &mut Estado, shell: &mut Shell<'_, EngineMessage>, fator: f32) {
        if self.on_zoom.is_empty() {
            return;
        }
        let base = estado.pedido.unwrap_or(self.fator);
        let novo = (base * fator).clamp(MINIMO, MAXIMO);
        estado.pedido = Some(novo);
        // Quatro casas, arredondadas em `f64`: o script lê `0.8`, e não
        // `0.800000011920929`.
        let novo = (f64::from(novo) * 10_000.0).round() / 10_000.0;
        shell.publish(EngineMessage::UiClick(crate::surface::com_argumento(
            &self.on_zoom,
            &serde_json::json!(novo),
        )));
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Zoomable {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Estado>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Estado::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let area = layout::atomic(limits, self.width, self.height).size();
        let estado = tree.state.downcast_mut::<Estado>();
        if estado.fonte != self.source {
            // Outra imagem: começa do canto. As teclas seguem como estão.
            estado.fonte.clone_from(&self.source);
            estado.visto = None;
            estado.desloc = Vector::ZERO;
            estado.ancora = None;
        }
        let depois = zoomed_size(self.natural, area, self.fator);
        if let Some((fator, area_antes)) = estado.visto
            && fator != self.fator
        {
            let antes = zoomed_size(self.natural, area_antes, fator);
            let centro = Point::new(area.width / 2.0, area.height / 2.0);
            let ancora = estado.ancora.take().unwrap_or(centro);
            estado.desloc = ancorado(antes, depois, area, estado.desloc, ancora);
        }
        estado.desloc = limitado(estado.desloc, depois, area);
        estado.visto = Some((self.fator, area));
        estado.pedido = None;
        layout::Node::new(area)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        _viewport: &Rectangle,
    ) {
        let estado = tree.state.downcast_mut::<Estado>();
        let area = layout.bounds();
        let sobre = cursor.position_in(area);
        let imagem = zoomed_size(self.natural, area.size(), self.fator);

        // A lupa anda com o mouse, e o motor só redesenha quando pedem.
        if matches!(event, Event::Mouse(_)) {
            let visivel = self.mira(estado, area, cursor).is_some();
            if visivel || estado.lupa_visivel {
                shell.request_redraw();
            }
            estado.lupa_visivel = visivel;
        }

        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => estado.ctrl = m.command(),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Space),
                ..
            }) => {
                estado.espaco = true;
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: keyboard::Key::Named(Named::Space),
                ..
            }) => {
                estado.espaco = false;
                shell.request_redraw();
            }
            // A tecla solta fora da janela não chega.
            Event::Window(window::Event::Unfocused) => {
                estado.espaco = false;
                estado.ctrl = false;
                estado.arrasto = None;
                estado.clique = None;
            }
            Event::Mouse(mouse::Event::ButtonPressed(botao)) => {
                let Some(p) = sobre else { return };
                if *botao == mouse::Button::Left && estado.espaco {
                    estado.arrasto = Some((p, estado.desloc));
                } else if matches!(botao, mouse::Button::Left | mouse::Button::Right) {
                    estado.clique = Some((*botao, p));
                } else {
                    return;
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                let Some((de, desloc)) = estado.arrasto else {
                    return;
                };
                let p = Point::new(position.x - area.x, position.y - area.y);
                let novo = desloc - (p - de);
                estado.desloc = limitado(novo, imagem, area.size());
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(botao)) => {
                if *botao == mouse::Button::Left && estado.arrasto.take().is_some() {
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                let Some((apertado, de)) = estado.clique else {
                    return;
                };
                if apertado != *botao {
                    return;
                }
                estado.clique = None;
                let Some(p) = sobre else { return };
                if p.distance(de) > FOLGA {
                    return;
                }
                estado.ancora = Some(p);
                let fator = if apertado == mouse::Button::Left {
                    PASSO
                } else {
                    1.0 / PASSO
                };
                self.pedir(estado, shell, fator);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let Some(p) = sobre else { return };
                let (x, y) = match *delta {
                    mouse::ScrollDelta::Lines { x, y } => (x, y),
                    mouse::ScrollDelta::Pixels { x, y } => (x / LINHA, y / LINHA),
                };
                if estado.ctrl {
                    if y != 0.0 {
                        estado.ancora = Some(p);
                        self.pedir(estado, shell, PASSO.powf(y));
                        shell.capture_event();
                    }
                    return;
                }
                let novo = limitado(
                    estado.desloc - Vector::new(x, y) * LINHA,
                    imagem,
                    area.size(),
                );
                if novo != estado.desloc {
                    estado.desloc = novo;
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let estado = tree.state.downcast_ref::<Estado>();
        if estado.arrasto.is_some() {
            mouse::Interaction::Grabbing
        } else if !cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
        } else if estado.espaco {
            mouse::Interaction::Grab
        } else if self.on_zoom.is_empty() {
            mouse::Interaction::None
        } else {
            // A lupa desenhada faz as vezes do cursor.
            mouse::Interaction::Hidden
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        use iced::advanced::svg::Renderer as _;

        let area = layout.bounds();
        let Some(visivel) = area.intersection(viewport) else {
            return;
        };
        let estado = tree.state.downcast_ref::<Estado>();
        let tamanho = zoomed_size(self.natural, area.size(), self.fator);
        let o = origem(tamanho, area.size(), estado.desloc);
        let quadro = Rectangle::new(Point::new(area.x + o.x, area.y + o.y), tamanho);

        renderer.with_layer(visivel, |renderer| {
            renderer.draw_image(core_image::Image::new(self.handle.clone()), quadro, visivel);
        });

        // Indicadores de rolagem: só mostram onde se está.
        let mut barra = |x: f32, y: f32, width: f32, height: f32| {
            renderer.with_layer(visivel, |renderer| {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x,
                            y,
                            width,
                            height,
                        },
                        border: Border {
                            radius: 2.0.into(),
                            ..Border::default()
                        },
                        ..renderer::Quad::default()
                    },
                    Color::from_rgba(0.6, 0.6, 0.65, 0.8),
                );
            });
        };
        if tamanho.width > area.width {
            let w = area.width * area.width / tamanho.width;
            let x = area.x + estado.desloc.x * area.width / tamanho.width;
            barra(x, area.y + area.height - 4.0, w, 4.0);
        }
        if tamanho.height > area.height {
            let h = area.height * area.height / tamanho.height;
            let y = area.y + estado.desloc.y * area.height / tamanho.height;
            barra(area.x + area.width - 4.0, y, 4.0, h);
        }

        if let Some(p) = self.mira(estado, area, cursor) {
            let reduzindo = matches!(estado.clique, Some((mouse::Button::Right, _)));
            let quadro =
                Rectangle::new(Point::new(p.x - LENTE, p.y - LENTE), Size::new(LUPA, LUPA));
            renderer.with_layer(visivel, |renderer| {
                renderer.draw_svg(
                    iced::advanced::svg::Svg::new(lupa(reduzindo)),
                    quadro,
                    visivel,
                );
            });
        }
    }
}

impl<'a> From<Zoomable> for Element<'a, EngineMessage> {
    fn from(z: Zoomable) -> Self {
        Element::new(z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::clipboard;

    #[test]
    fn zoom_um_cabe_no_espaco_e_os_outros_partem_dele() {
        let area = Size::new(400.0, 600.0);
        assert_eq!(zoomed_size((800, 400), area, 1.0), Size::new(400.0, 200.0));
        assert_eq!(zoomed_size((800, 400), area, 2.0), Size::new(800.0, 400.0));
        assert_eq!(zoomed_size((100, 300), area, 1.0), Size::new(200.0, 600.0));
    }

    /// Imagem quadrada numa área de 400×400, com o estado que sobrevive entre
    /// um gesto e outro.
    struct Bancada {
        widget: Zoomable,
        tree: Tree,
        node: layout::Node,
        renderer: iced::Renderer,
    }

    impl Bancada {
        fn nova(fator: f32) -> Self {
            let widget = Zoomable {
                source: "a".into(),
                handle: image::Handle::from_rgba(1, 1, vec![0; 4]),
                natural: (100, 100),
                fator,
                on_zoom: "mudar()".into(),
                width: Length::Fill,
                height: Length::Fill,
            };
            let renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
                iced::Font::DEFAULT,
                iced::Pixels(16.0),
            ));
            let tree = Tree {
                tag: widget.tag(),
                state: widget.state(),
                children: Vec::new(),
            };
            let mut b = Self {
                widget,
                tree,
                node: layout::Node::new(Size::ZERO),
                renderer,
            };
            b.medir();
            b
        }

        fn medir(&mut self) {
            let limits = layout::Limits::new(Size::ZERO, Size::new(400.0, 400.0));
            self.node = self.widget.layout(&mut self.tree, &self.renderer, &limits);
        }

        fn evento(&mut self, evento: Event, p: Point) -> Vec<String> {
            let mut saida = Vec::new();
            let mut shell = Shell::new(&mut saida);
            self.widget.update(
                &mut self.tree,
                &evento,
                Layout::new(&self.node),
                mouse::Cursor::Available(p),
                &self.renderer,
                &mut clipboard::Null,
                &mut shell,
                &Rectangle::with_size(Size::new(400.0, 400.0)),
            );
            saida
                .into_iter()
                .map(|m| match m {
                    EngineMessage::UiClick(a) => a,
                    _ => panic!("mensagem inesperada"),
                })
                .collect()
        }

        fn cursor(&self, p: Point) -> mouse::Interaction {
            self.widget.mouse_interaction(
                &self.tree,
                Layout::new(&self.node),
                mouse::Cursor::Available(p),
                &Rectangle::with_size(Size::new(400.0, 400.0)),
                &self.renderer,
            )
        }

        fn desloc(&self) -> Vector {
            self.tree.state.downcast_ref::<Estado>().desloc
        }
    }

    fn apertar(b: mouse::Button) -> Event {
        Event::Mouse(mouse::Event::ButtonPressed(b))
    }

    fn soltar(b: mouse::Button) -> Event {
        Event::Mouse(mouse::Event::ButtonReleased(b))
    }

    fn mover(p: Point) -> Event {
        Event::Mouse(mouse::Event::CursorMoved { position: p })
    }

    fn roda(y: f32) -> Event {
        Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y },
        })
    }

    fn tecla_ctrl(apertada: bool) -> Event {
        let m = if apertada {
            keyboard::Modifiers::COMMAND
        } else {
            keyboard::Modifiers::empty()
        };
        Event::Keyboard(keyboard::Event::ModifiersChanged(m))
    }

    fn espaco() -> Event {
        let key = keyboard::Key::Named(Named::Space);
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        })
    }

    const MEIO: Point = Point::new(200.0, 200.0);

    #[test]
    fn clique_amplia_e_o_secundario_reduz() {
        let mut b = Bancada::nova(1.0);
        assert_eq!(b.cursor(MEIO), mouse::Interaction::Hidden);
        let area = Layout::new(&b.node).bounds();
        let estado = b.tree.state.downcast_ref::<Estado>();
        let em = mouse::Cursor::Available(MEIO);
        assert_eq!(b.widget.mira(estado, area, em), Some(MEIO));
        let fora = mouse::Cursor::Available(Point::new(900.0, 900.0));
        assert_eq!(b.widget.mira(estado, area, fora), None);
        assert!(b.evento(apertar(mouse::Button::Left), MEIO).is_empty());
        let pedido = b.evento(soltar(mouse::Button::Left), MEIO);
        assert_eq!(pedido, vec!["mudar([1.25])".to_string()]);
        b.medir();
        b.evento(apertar(mouse::Button::Right), MEIO);
        let pedido = b.evento(soltar(mouse::Button::Right), MEIO);
        assert_eq!(pedido, vec!["mudar([0.8])".to_string()]);
    }

    #[test]
    fn ctrl_e_rolagem_pedem_zoom_e_a_rolagem_sozinha_move() {
        let mut b = Bancada::nova(2.0);
        b.evento(tecla_ctrl(true), MEIO);
        assert_eq!(b.evento(roda(1.0), MEIO), vec!["mudar([2.5])".to_string()]);
        // Outro dente antes de o app responder parte do que já foi pedido.
        assert_eq!(
            b.evento(roda(1.0), MEIO),
            vec!["mudar([3.125])".to_string()]
        );
        b.medir();
        assert_eq!(b.evento(roda(-1.0), MEIO), vec!["mudar([1.6])".to_string()]);
        b.evento(tecla_ctrl(false), MEIO);
        assert!(b.evento(roda(-1.0), MEIO).is_empty());
        assert_eq!(b.desloc(), Vector::new(0.0, 60.0));
    }

    #[test]
    fn espaco_e_arrasto_movem_sem_pedir_zoom() {
        let mut b = Bancada::nova(2.0);
        b.evento(espaco(), MEIO);
        assert_eq!(b.cursor(MEIO), mouse::Interaction::Grab);
        b.evento(apertar(mouse::Button::Left), MEIO);
        assert_eq!(b.cursor(MEIO), mouse::Interaction::Grabbing);
        let ate = Point::new(150.0, 120.0);
        b.evento(mover(ate), ate);
        assert_eq!(b.desloc(), Vector::new(50.0, 80.0));
        assert!(b.evento(soltar(mouse::Button::Left), ate).is_empty());
    }

    #[test]
    fn o_ponto_sob_o_mouse_continua_sob_o_mouse() {
        let mut b = Bancada::nova(1.0);
        let canto = Point::new(300.0, 100.0);
        b.evento(apertar(mouse::Button::Left), canto);
        b.evento(soltar(mouse::Button::Left), canto);
        b.widget.fator = 2.0;
        b.medir();
        // 3/4 e 1/4 da imagem, agora com 800 de lado.
        assert_eq!(b.desloc(), Vector::new(300.0, 100.0));
    }
}
