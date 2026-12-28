//! O toque na tela: a diferença entre tocar e arrastar.
//!
//! Com o mouse, apertar é decidir: o `mouse_area` do iced publica o `on_press` no aperto. Com o
//! dedo, o mesmo gesto começa a rolagem, e só ao soltar se sabe qual dos dois era. No iced, o
//! `mouse_area` e o `button` ainda capturam o aperto, e o `scrollable` em volta nem o vê: uma
//! lista de cartões clicáveis não rola pelo dedo.
//!
//! Este módulo tem a metade de quem é tocado, o [`Toque`]: com o dedo, a ação sai ao soltar, se
//! ele não andou. A metade de quem rola está no [`crate::smooth_scroll`].

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, touch};
use std::cell::Cell;

/// Até quanto o dedo pode andar, em px lógicos, e ainda ser um toque. É o `touchSlop` do Android.
pub(crate) const FOLGA: f32 = 8.0;

thread_local! {
    /// Ver [`cede_a_rolagem`].
    static CEDE: Cell<bool> = const { Cell::new(false) };
}

/// Quem capturou o aperto do dedo só espera um toque: se ele andar, a rolagem em volta pode
/// tomar o gesto. Quem captura sem dizer isto (um `slider`, uma alça de arrasto) fica com ele.
pub(crate) fn cede_a_rolagem() {
    CEDE.with(|c| c.set(true));
}

/// Lê e zera a marca de [`cede_a_rolagem`].
pub(crate) fn cedeu() -> bool {
    CEDE.with(|c| c.replace(false))
}

/// O `on_press` e o `on_double_click` de um nó. Com o mouse, saem no aperto, como no
/// `mouse_area`; com o dedo, ao soltar.
pub(crate) struct Toque<'a, Message> {
    pub content: Element<'a, Message, iced::Theme, iced::Renderer>,
    pub ao_apertar: Message,
    pub ao_apertar_duas_vezes: Option<Message>,
}

#[derive(Default)]
struct State {
    /// O dedo que está em cima, e onde ele encostou.
    dedo: Option<(touch::Finger, Point)>,
    ultimo_clique: Option<mouse::Click>,
}

impl<Message: Clone> Toque<'_, Message> {
    fn publica(&self, state: &mut State, cursor: mouse::Cursor, shell: &mut Shell<'_, Message>) {
        shell.publish(self.ao_apertar.clone());
        if let (Some(duplo), Some(onde)) = (&self.ao_apertar_duas_vezes, cursor.position()) {
            let clique = mouse::Click::new(onde, mouse::Button::Left, state.ultimo_clique);
            if clique.kind() == mouse::click::Kind::Double {
                shell.publish(duplo.clone());
            }
            state.ultimo_clique = Some(clique);
        }
    }
}

impl<Message: Clone> Widget<Message, iced::Theme, iced::Renderer> for Toque<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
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
        // Um botão dentro do cartão ficou com o aperto.
        if shell.is_event_captured() {
            return;
        }

        let em_cima = cursor.is_over(layout.bounds());
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if em_cima => {
                self.publica(state, cursor, shell);
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) if em_cima => {
                state.dedo = Some((*id, *position));
                cede_a_rolagem();
                shell.capture_event();
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if state
                    .dedo
                    .is_some_and(|(dedo, onde)| dedo == *id && onde.distance(*position) > FOLGA)
                {
                    state.dedo = None;
                }
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                if state.dedo.take_if(|(dedo, _)| dedo == id).is_some() && em_cima {
                    self.publica(state, cursor, shell);
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                state.dedo.take_if(|(dedo, _)| dedo == id);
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
        defaults: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            defaults,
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

impl<'a, Message: Clone + 'a> From<Toque<'a, Message>>
    for Element<'a, Message, iced::Theme, iced::Renderer>
{
    fn from(w: Toque<'a, Message>) -> Self {
        Element::new(w)
    }
}
