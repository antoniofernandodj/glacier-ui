//! O filho de uma coluna ou linha com `key`.
//!
//! O `keyed::Column` do iced confia na chave: mesma chave, chama o `diff` do filho direto, sem
//! conferir se ele ainda é o mesmo tipo de widget. Um `if`/`match` dentro do item troca o tipo sob
//! a mesma chave, e o estado de um caía no `downcast` do outro: "Downcast on stateless state".
//!
//! Este invólucro tem sempre o mesmo tipo e guarda o estado do filho um nível abaixo, onde o
//! `Tree::diff` confere o tipo e recomeça se ele mudou. No mais, é transparente.
//!
//! O iced não tem linha com chave: numa `row`, o filho leva a chave aqui dentro, e uma chave nova
//! na mesma posição recomeça o estado em vez de herdar o texto e a rolagem do vizinho.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

pub(crate) struct Chaveado<'a, Message> {
    chave: u64,
    content: Element<'a, Message, iced::Theme, iced::Renderer>,
}

struct State {
    chave: u64,
}

pub(crate) fn chaveado<'a, Message: 'a>(
    chave: u64,
    content: impl Into<Element<'a, Message, iced::Theme, iced::Renderer>>,
) -> Element<'a, Message, iced::Theme, iced::Renderer> {
    Element::new(Chaveado {
        chave,
        content: content.into(),
    })
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Chaveado<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { chave: self.chave })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.chave == self.chave {
            tree.diff_children(std::slice::from_ref(&self.content));
        } else {
            state.chave = self.chave;
            tree.children = self.children();
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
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
        self.content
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
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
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
        self.content.as_widget().draw(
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
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::{button, keyed, row, text};

    type El = Element<'static, (), iced::Theme, iced::Renderer>;

    #[test]
    fn trocar_o_widget_sob_a_mesma_chave_nao_derruba() {
        // Sem o invólucro, o segundo `diff` entra em pânico.
        let coluna =
            |filho: El| -> El { keyed::Column::with_children([(1u64, chaveado(1, filho))]).into() };
        let com_chave: El = keyed::Column::with_children([(7u64, El::from(text("a")))]).into();
        let mut tree = Tree::new(&coluna(text("a").into()));
        tree.diff(&coluna(com_chave));
        tree.diff(&coluna(button("b").into()));
    }

    /// Só guarda um número no estado, para o teste ver se ele sobreviveu.
    struct Conta;

    impl Widget<(), iced::Theme, iced::Renderer> for Conta {
        fn tag(&self) -> tree::Tag {
            tree::Tag::of::<u32>()
        }
        fn state(&self) -> tree::State {
            tree::State::new(0u32)
        }
        fn size(&self) -> Size<Length> {
            Size::new(Length::Shrink, Length::Shrink)
        }
        fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, _: &layout::Limits) -> layout::Node {
            layout::Node::new(Size::ZERO)
        }
        fn draw(
            &self,
            _: &Tree,
            _: &mut iced::Renderer,
            _: &iced::Theme,
            _: &renderer::Style,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &Rectangle,
        ) {
        }
    }

    #[test]
    fn na_linha_a_chave_nova_recomeca_o_estado() {
        fn conta(tree: &mut Tree) -> &mut u32 {
            tree.children[0].children[0].state.downcast_mut::<u32>()
        }
        let linha = |k: u64| -> El { row![chaveado(k, Element::new(Conta))].into() };
        let mut tree = Tree::new(&linha(1));
        *conta(&mut tree) = 5;
        tree.diff(&linha(1));
        assert_eq!(*conta(&mut tree), 5, "mesma chave, mesmo estado");
        tree.diff(&linha(2));
        assert_eq!(*conta(&mut tree), 0, "outro item, estado novo");
    }
}
