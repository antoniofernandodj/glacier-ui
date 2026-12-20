//! Uma camada do `Stack` da raiz (a tela ou o diálogo), com as duas regras de
//! clique que o `iced` não tem:
//!
//! 1. **O blur confirma antes do clique.** Um campo com `on_blur` publica a
//!    mensagem no mesmo evento em que outro widget publica a dele, e a ordem seria
//!    a da árvore: um item desenhado antes do campo trocaria a seleção primeiro. A
//!    camada junta as mensagens do evento e põe as de blur na frente.
//! 2. **Um segundo clique direito troca o menu.** Com um menu aberto, o botão
//!    direito fora dele chega à tela como se o menu não existisse: abre o menu do
//!    que está embaixo ou, se não há nenhum, só fecha o atual.
//!
//! Para o `iced` ela é invisível: `tag`, `state` e `children` são os do filho.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use crate::widget::EngineMessage;

pub(crate) struct Camada<'a> {
    filho: Element<'a, EngineMessage>,
    /// Há um menu aberto e esta é a camada logo abaixo dele.
    menu_aberto: bool,
}

impl<'a> Camada<'a> {
    pub(crate) fn new(filho: Element<'a, EngineMessage>, menu_aberto: bool) -> Self {
        Self { filho, menu_aberto }
    }
}

impl Widget<EngineMessage, Theme, Renderer> for Camada<'_> {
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
        self.filho.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.filho
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        op: &mut dyn Operation,
    ) {
        self.filho
            .as_widget_mut()
            .operate(tree, layout, renderer, op);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        let botao_direito = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
        );
        // O `Stack` do iced tira o cursor das camadas de baixo enquanto há algo em
        // cima. Aqui ele volta: o fundo do menu não consumiu o botão direito, então
        // quem está embaixo pode abrir o próprio menu.
        let reabre = self.menu_aberto && botao_direito;
        let cursor = if reabre { cursor.land() } else { cursor };

        let mut mensagens = Vec::new();
        let mut local = Shell::new(&mut mensagens);
        self.filho.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, &mut local, viewport,
        );
        let capturado = local.is_event_captured();
        let quadro = local.redraw_request();
        let layout_invalido = local.is_layout_invalid();
        let widgets_invalidos = local.are_widgets_invalid();
        let ime = local.input_method().clone();

        // O campo que perde o foco confirma antes de o clique valer. A ordenação é
        // estável: as demais mensagens ficam como saíram.
        mensagens.sort_by_key(|m| !matches!(m, EngineMessage::Blur(_)));
        let abriu_outro = mensagens.iter().any(|m| {
            matches!(
                m,
                EngineMessage::OpenContextMenu { .. } | EngineMessage::OpenInputContextMenu { .. }
            )
        });
        if reabre && !abriu_outro {
            mensagens.push(EngineMessage::MenuDismiss);
        }
        for m in mensagens {
            shell.publish(m);
        }
        if capturado || reabre {
            shell.capture_event();
        }
        shell.request_redraw_at(quadro);
        if layout_invalido {
            shell.invalidate_layout();
        }
        if widgets_invalidos {
            shell.invalidate_widgets();
        }
        shell.request_input_method(&ime);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.filho
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, Theme, Renderer>> {
        self.filho
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a> From<Camada<'a>> for Element<'a, EngineMessage> {
    fn from(c: Camada<'a>) -> Self {
        Element::new(c)
    }
}
