//! `flash`: mostra o conteúdo por um instante quando um valor **muda**, e depois some sem ocupar
//! espaço. É o "Volume 80%" de um player, sem temporizador nem estado no app.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::time::{Duration, Instant};
use iced::{Element, Event, Length, Rectangle, Size, Vector, window};

use crate::widget::EngineMessage;

pub(crate) struct Flash<'a> {
    pub conteudo: Element<'a, EngineMessage>,
    /// Vazio é "ainda não sei": passar a existir não é mudar.
    pub valor: String,
    pub duracao: Duration,
}

#[derive(Default)]
struct State {
    visto: String,
    ate: Option<Instant>,
}

impl State {
    fn visivel(&self) -> bool {
        self.ate.is_some()
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Flash<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            visto: self.valor.clone(),
            ate: None,
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let s = tree.state.downcast_mut::<State>();
        if !self.valor.is_empty() && s.visto != self.valor {
            if !s.visto.is_empty() {
                s.ate = Some(Instant::now() + self.duracao);
            }
            s.visto.clone_from(&self.valor);
        }
        tree.diff_children(std::slice::from_ref(&self.conteudo));
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.conteudo)]
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operacao: &mut dyn Operation,
    ) {
        if !tree.state.downcast_ref::<State>().visivel() {
            return;
        }
        let Some(dentro) = layout.children().next() else {
            return;
        };
        self.conteudo
            .as_widget_mut()
            .operate(&mut tree.children[0], dentro, renderer, operacao);
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limites: &layout::Limits,
    ) -> layout::Node {
        let no =
            self.conteudo
                .as_widget_mut()
                .layout(&mut tree.children[0], renderer, &limites.loose());
        let tamanho = if tree.state.downcast_ref::<State>().visivel() {
            no.size()
        } else {
            Size::ZERO
        };
        layout::Node::with_children(tamanho, vec![no])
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
        let s = tree.state.downcast_mut::<State>();
        if let (Some(ate), Event::Window(window::Event::RedrawRequested(agora))) = (s.ate, evento) {
            if *agora >= ate {
                s.ate = None;
                shell.invalidate_layout();
                shell.request_redraw();
            } else {
                shell.request_redraw_at(ate);
            }
        }
        if let Some(dentro) = layout.children().next()
            && tree.state.downcast_ref::<State>().visivel()
        {
            self.conteudo.as_widget_mut().update(
                &mut tree.children[0],
                evento,
                dentro,
                cursor,
                renderer,
                area_de_transferencia,
                shell,
                viewport,
            );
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
        match layout.children().next() {
            Some(dentro) if tree.state.downcast_ref::<State>().visivel() => self
                .conteudo
                .as_widget()
                .mouse_interaction(&tree.children[0], dentro, cursor, viewport, renderer),
            _ => mouse::Interaction::None,
        }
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
        if let Some(dentro) = layout.children().next()
            && tree.state.downcast_ref::<State>().visivel()
        {
            self.conteudo.as_widget().draw(
                &tree.children[0],
                renderer,
                tema,
                estilo,
                dentro,
                cursor,
                viewport,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translacao: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        if !tree.state.downcast_ref::<State>().visivel() {
            return None;
        }
        let dentro = layout.children().next()?;
        self.conteudo.as_widget_mut().overlay(
            &mut tree.children[0],
            dentro,
            renderer,
            viewport,
            translacao,
        )
    }
}

impl<'a> From<Flash<'a>> for Element<'a, EngineMessage> {
    fn from(w: Flash<'a>) -> Self {
        Element::new(w)
    }
}
