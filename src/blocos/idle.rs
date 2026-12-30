//! `idlearea`: percebe que ninguém mexe no ponteiro nem no teclado. É o que faz os controles de um
//! vídeo sumirem, e serve igual a um protetor de tela ou a um quiosque.
//!
//! Só a passagem entre parado e ativo reavalia a tela; o movimento em si não custa nada.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::time::{Duration, Instant};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, keyboard, touch, window};

use crate::widget::{EngineMessage, InputKind};

pub(crate) struct IdleArea<'a> {
    pub conteudo: Element<'a, EngineMessage>,
    /// O que a chave diz agora.
    pub parado: bool,
    pub chave: String,
    pub espera: Duration,
    pub segura: bool,
    pub esconde_o_cursor: bool,
    pub ao_parar: String,
    pub ao_voltar: String,
}

struct State {
    ultimo: Instant,
    onde: Option<Point>,
    /// O que já foi pedido, até a tela ser refeita.
    pedido: Option<bool>,
    /// O dedo que encostou com a área já ativa: um toque simples a deixa parada.
    dedo: Option<(touch::Finger, Point)>,
}

impl IdleArea<'_> {
    fn pedir(&self, s: &mut State, parado: bool, shell: &mut Shell<'_, EngineMessage>) {
        if s.pedido.unwrap_or(self.parado) == parado {
            return;
        }
        s.pedido = Some(parado);
        if !self.chave.is_empty() {
            shell.publish(EngineMessage::ContextPatchTyped(vec![(
                self.chave.clone(),
                parado.to_string(),
                Some(InputKind::Bool),
            )]));
        }
        let acao = if parado {
            &self.ao_parar
        } else {
            &self.ao_voltar
        };
        if !acao.is_empty() {
            shell.publish(EngineMessage::UiClick(acao.clone()));
        }
    }

    fn acordar(&self, s: &mut State, shell: &mut Shell<'_, EngineMessage>) {
        s.ultimo = Instant::now();
        self.pedir(s, false, shell);
        // Sem outro evento, nada mais traria a hora de parar.
        shell.request_redraw();
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for IdleArea<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            ultimo: Instant::now(),
            onde: None,
            pedido: None,
            dedo: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        tree.state.downcast_mut::<State>().pedido = None;
        tree.diff_children(std::slice::from_ref(&self.conteudo));
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.conteudo)]
    }

    fn size(&self) -> Size<Length> {
        self.conteudo.as_widget().size()
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operacao: &mut dyn Operation,
    ) {
        self.conteudo
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operacao);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limites: &layout::Limits,
    ) -> layout::Node {
        self.conteudo
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limites)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        evento: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        area_de_transferencia: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        self.conteudo.as_widget_mut().update(
            &mut tree.children[0],
            evento,
            layout,
            cursor,
            renderer,
            area_de_transferencia,
            shell,
            viewport,
        );
        let s = tree.state.downcast_mut::<State>();
        let area = layout.bounds();
        match evento {
            // Um controle aberto por cima dá o ponteiro por ausente: a posição do evento vale.
            Event::Mouse(mouse::Event::CursorMoved { position }) if area.contains(*position) => {
                // Mostrar ou esconder o que está sob o ponteiro repete o evento, sem movimento.
                if s.onde.replace(*position) != Some(*position) {
                    self.acordar(s, shell);
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. })
                if s.onde.is_some_and(|p| area.contains(p)) =>
            {
                self.acordar(s, shell);
            }
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) => self.acordar(s, shell),
            Event::Touch(touch::Event::FingerPressed { id, position })
                if area.contains(*position) =>
            {
                let ativa = !s.pedido.unwrap_or(self.parado);
                s.dedo = (ativa && !shell.is_event_captured()).then_some((*id, *position));
                self.acordar(s, shell);
            }
            Event::Touch(touch::Event::FingerMoved { position, .. })
                if area.contains(*position) =>
            {
                self.acordar(s, shell);
            }
            Event::Touch(touch::Event::FingerLifted { id, position }) => {
                if let Some((d, de)) = s.dedo.take()
                    && d == *id
                    && de.distance(*position) <= crate::toque::FOLGA
                    && !shell.is_event_captured()
                    && !self.segura
                {
                    self.pedir(s, true, shell);
                }
            }
            Event::Window(window::Event::RedrawRequested(agora)) => {
                if self.segura {
                    self.pedir(s, false, shell);
                    s.ultimo = *agora;
                } else if !s.pedido.unwrap_or(self.parado) {
                    let hora = s.ultimo + self.espera;
                    if *agora >= hora {
                        self.pedir(s, true, shell);
                    } else {
                        shell.request_redraw_at(hora);
                    }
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
        if self.parado && self.esconde_o_cursor && cursor.is_over(layout.bounds()) {
            return mouse::Interaction::Hidden;
        }
        self.conteudo.as_widget().mouse_interaction(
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
        tema: &iced::Theme,
        estilo: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.conteudo.as_widget().draw(
            &tree.children[0],
            renderer,
            tema,
            estilo,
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
        translacao: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        self.conteudo.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translacao,
        )
    }
}

impl<'a> From<IdleArea<'a>> for Element<'a, EngineMessage> {
    fn from(w: IdleArea<'a>) -> Self {
        Element::new(w)
    }
}
