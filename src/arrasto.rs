//! `draggable` e `dropzone`: o arrasto com **significado** — levar um dado de um
//! lugar da tela para outro que o aceita. Não confundir com a `surface`, que só
//! rearranja os itens dela.
//!
//! Quem arrasta e quem recebe podem estar em ramos distantes da árvore (a árvore
//! de pastas e a área principal). O arrasto em curso mora numa célula da thread da
//! interface: assim nenhum movimento do mouse reavalia a tela.

use std::cell::RefCell;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::keyboard::{self, key::Named};
use iced::{Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Size, Vector, mouse};
use serde_json::Value;

use crate::surface::{LIMIAR, com_argumento, moldura};
use crate::widget::EngineMessage;

#[derive(Debug, Clone)]
struct Carga {
    tipo: String,
    dado: String,
    /// Algum `dropzone` que aceita esta carga está sob o ponteiro.
    aceita: bool,
}

thread_local! {
    static CARGA: RefCell<Option<Carga>> = const { RefCell::new(None) };
}

/// `tipos` (separados por espaço ou vírgula) inclui `tipo`? Vazio aceita tudo.
fn aceita(tipos: &str, tipo: &str) -> bool {
    let mut lista = tipos.split([' ', ',']).filter(|t| !t.is_empty()).peekable();
    lista.peek().is_none() || lista.any(|t| t == tipo)
}

type Filho<'a> = Element<'a, EngineMessage>;

// ─── draggable ──────────────────────────────────────────────────────────────

pub struct Draggable<'a> {
    pub filho: Filho<'a>,
    pub tipo: String,
    pub dado: String,
    /// O texto que segue o ponteiro.
    pub rotulo: String,
}

#[derive(Debug, Default)]
struct EstadoArrasto {
    apertou_em: Option<Point>,
    /// O ponteiro em coordenadas da janela, com o arrasto em curso.
    arrastando: Option<Point>,
    /// Soltou: a carga fica até o próximo evento, para um `dropzone` que o
    /// receba depois deste widget ainda a encontrar.
    soltou: bool,
}

impl Drop for EstadoArrasto {
    fn drop(&mut self) {
        if self.arrastando.is_some() || self.soltou {
            CARGA.with_borrow_mut(|c| *c = None);
        }
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Draggable<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<EstadoArrasto>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(EstadoArrasto::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.filho)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.filho));
    }
    fn size(&self) -> Size<Length> {
        self.filho.as_widget().size()
    }
    fn size_hint(&self) -> Size<Length> {
        self.filho.as_widget().size_hint()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.filho
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.filho
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        let Tree {
            state, children, ..
        } = tree;
        let estado = state.downcast_mut::<EstadoArrasto>();
        if estado.soltou {
            estado.soltou = false;
            CARGA.with_borrow_mut(|c| *c = None);
        }
        let ja_capturado = shell.is_event_captured();
        // Com o arrasto em curso, o filho não pode tomar o soltar por um clique.
        let do_filho = if estado.arrastando.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        self.filho.as_widget_mut().update(
            &mut children[0],
            event,
            layout,
            do_filho,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(botao)) => {
                if estado.arrastando.take().is_some() {
                    CARGA.with_borrow_mut(|c| *c = None);
                    shell.request_redraw();
                } else if *botao == mouse::Button::Left && !ja_capturado {
                    estado.apertou_em = cursor.position_over(layout.bounds());
                }
            }
            // O ponto do evento é o da janela; o do cursor anda com a rolagem.
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if estado.arrastando.is_some() {
                    estado.arrastando = Some(*position);
                    shell.request_redraw();
                } else if let (Some(de), Some(p)) = (estado.apertou_em, cursor.land().position())
                    && de.distance(p) >= LIMIAR
                {
                    estado.apertou_em = None;
                    estado.arrastando = Some(*position);
                    CARGA.with_borrow_mut(|c| {
                        *c = Some(Carga {
                            tipo: self.tipo.clone(),
                            dado: self.dado.clone(),
                            aceita: false,
                        });
                    });
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                estado.apertou_em = None;
                if estado.arrastando.take().is_some() {
                    estado.soltou = true;
                    shell.request_redraw();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            }) if estado.arrastando.take().is_some() => {
                CARGA.with_borrow_mut(|c| *c = None);
                shell.capture_event();
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if tree
            .state
            .downcast_ref::<EstadoArrasto>()
            .arrastando
            .is_some()
        {
            return if CARGA.with_borrow(|c| c.as_ref().is_some_and(|c| c.aceita)) {
                mouse::Interaction::Copy
            } else {
                mouse::Interaction::NoDrop
            };
        }
        self.filho.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.filho.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        if let Some(em) = tree.state.downcast_ref::<EstadoArrasto>().arrastando {
            return Some(overlay::Element::new(Box::new(Etiqueta {
                texto: &self.rotulo,
                em,
            })));
        }
        self.filho.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// O que segue o ponteiro: o nome da carga, e se dá para soltar aqui.
struct Etiqueta<'a> {
    texto: &'a str,
    em: Point,
}

impl overlay::Overlay<EngineMessage, iced::Theme, iced::Renderer> for Etiqueta<'_> {
    // Sem `mouse_interaction`: uma camada que a responde tira o cursor do que está
    // embaixo, e o `dropzone` deixaria de ver o ponteiro.
    fn layout(&mut self, _: &iced::Renderer, janela: Size) -> layout::Node {
        layout::Node::new(janela)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        let vale = CARGA.with_borrow(|c| c.as_ref().is_some_and(|c| c.aceita));
        let paleta = theme.extended_palette();
        let caixa = Rectangle {
            x: self.em.x + 14.0,
            y: self.em.y + 10.0,
            width: 28.0 + self.texto.chars().count() as f32 * 7.5,
            height: 26.0,
        };
        renderer.with_layer(layout.bounds(), |renderer| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: caixa,
                    border: Border {
                        color: if vale {
                            paleta.success.base.color
                        } else {
                            paleta.background.strong.color
                        },
                        width: 1.5,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                },
                paleta.background.weak.color,
            );
            renderer.fill_text(
                text::Text {
                    content: self.texto.to_string(),
                    bounds: Size::new(caixa.width, caixa.height),
                    size: Pixels(13.0),
                    line_height: text::LineHeight::default(),
                    font: renderer.default_font(),
                    align_x: text::Alignment::Left,
                    align_y: iced::alignment::Vertical::Center,
                    shaping: text::Shaping::Advanced,
                    wrapping: text::Wrapping::None,
                },
                Point::new(caixa.x + 12.0, caixa.center_y()),
                paleta.background.weak.text,
                caixa,
            );
        });
    }
}

impl<'a> From<Draggable<'a>> for Filho<'a> {
    fn from(d: Draggable<'a>) -> Self {
        Element::new(d)
    }
}

// ─── dropzone ───────────────────────────────────────────────────────────────

pub struct Dropzone<'a> {
    pub filho: Filho<'a>,
    pub tipos: String,
    pub on_drop: String,
    pub cor: Color,
}

#[derive(Debug, Default)]
struct EstadoAlvo {
    sob_o_mouse: bool,
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Dropzone<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<EstadoAlvo>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(EstadoAlvo::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.filho)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.filho));
    }
    fn size(&self) -> Size<Length> {
        self.filho.as_widget().size()
    }
    fn size_hint(&self) -> Size<Length> {
        self.filho.as_widget().size_hint()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.filho
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.filho
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        let Tree {
            state, children, ..
        } = tree;
        // O filho primeiro: num alvo dentro de outro, o de dentro leva a carga.
        self.filho.as_widget_mut().update(
            &mut children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let estado = state.downcast_mut::<EstadoAlvo>();
        // `land`: a etiqueta do arrasto é uma camada por cima da tela inteira. O
        // `viewport` corta o que a rolagem escondeu.
        let sobre = || {
            cursor
                .land()
                .position()
                .is_some_and(|p| layout.bounds().contains(p) && viewport.contains(p))
        };
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                let antes = estado.sob_o_mouse;
                CARGA.with_borrow_mut(|c| match c {
                    Some(c) if aceita(&self.tipos, &c.tipo) => {
                        let agora = sobre();
                        if agora {
                            c.aceita = true;
                        } else if antes {
                            c.aceita = false;
                        }
                        estado.sob_o_mouse = agora;
                    }
                    _ => estado.sob_o_mouse = false,
                });
                if antes != estado.sob_o_mouse {
                    shell.request_redraw();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                estado.sob_o_mouse = false;
                let carga = CARGA.with_borrow_mut(|c| {
                    if c.as_ref().is_some_and(|c| aceita(&self.tipos, &c.tipo)) && sobre() {
                        c.take()
                    } else {
                        None
                    }
                });
                if let Some(c) = carga {
                    // Uma tabela chega como tabela; qualquer outro texto, como texto.
                    let dado = serde_json::from_str::<Value>(&c.dado)
                        .ok()
                        .filter(|v| v.is_object() || v.is_array())
                        .unwrap_or(Value::String(c.dado));
                    shell.publish(EngineMessage::UiClick(com_argumento(&self.on_drop, &dado)));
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
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.filho.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.filho.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let em_curso = CARGA.with_borrow(|c| c.is_some());
        if em_curso && tree.state.downcast_ref::<EstadoAlvo>().sob_o_mouse {
            renderer.with_layer(*viewport, |renderer| {
                moldura(renderer, layout.bounds(), self.cor, 6.0);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        self.filho.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<Dropzone<'a>> for Filho<'a> {
    fn from(d: Dropzone<'a>) -> Self {
        Element::new(d)
    }
}
