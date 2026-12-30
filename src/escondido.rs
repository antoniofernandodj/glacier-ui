//! `visibility: hidden`: o nó está na árvore e guarda o lugar, mas não é pintado, não recebe o
//! mouse nem o teclado. Ao voltar, está como ficou: a rolagem, o texto de um campo, um menu.
//! É a diferença para o `display: none` e o `if`, que o tiram da árvore.
//!
//! Para o `iced` ele é invisível (`tag`, `state` e `children` são os do filho): ligar e desligar
//! não troca o que está guardado.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{mouse, renderer};
use iced::{Element, Length, Rectangle, Renderer, Size, Theme};

use crate::widget::EngineMessage;

pub(crate) struct Escondido<'a> {
    filho: Element<'a, EngineMessage>,
}

impl<'a> Escondido<'a> {
    pub(crate) fn new(filho: Element<'a, EngineMessage>) -> Self {
        Self { filho }
    }
}

impl Widget<EngineMessage, Theme, Renderer> for Escondido<'_> {
    fn tag(&self) -> tree::Tag {
        self.filho.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.filho.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.filho.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.filho.as_widget().diff(tree);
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
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Quem enche os dois eixos ocupa o mesmo com ou sem o conteúdo medido: uma tela inteira
        // escondida atrás de um filme não custa nada.
        let max = limits.max();
        let s = self.filho.as_widget().size();
        if s.width.is_fill()
            && s.height.is_fill()
            && max.width.is_finite()
            && max.height.is_finite()
        {
            return layout::Node::new(max);
        }
        self.filho.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }
}

impl<'a> From<Escondido<'a>> for Element<'a, EngineMessage> {
    fn from(e: Escondido<'a>) -> Self {
        Element::new(e)
    }
}
