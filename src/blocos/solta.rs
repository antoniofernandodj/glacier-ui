//! `filedrop`: recebe um arquivo arrastado de fora do app.
//!
//! O sistema não diz ONDE da janela o arquivo está enquanto ele é arrastado, e por isso a área é
//! sempre a janela inteira: com dois `filedrop` na tela, recebe o que está por cima e aceita a
//! extensão. No Linux só vale no X11: o `winit` não entrega o arquivo solto numa janela Wayland.

use std::path::Path;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, window};

use crate::widget::{EngineMessage, InputKind};

pub(crate) struct FileDrop<'a> {
    pub conteudo: Element<'a, EngineMessage>,
    /// Em minúsculas, sem o ponto; vazia aceita qualquer arquivo.
    pub aceita: Vec<String>,
    /// O NOME da chave que diz se há um arquivo sobre a janela.
    pub chave: String,
    pub ao_soltar: String,
}

#[derive(Default)]
struct State {
    sobre: bool,
}

impl FileDrop<'_> {
    fn serve(&self, arquivo: &Path) -> bool {
        self.aceita.is_empty()
            || arquivo
                .extension()
                .is_some_and(|e| self.aceita.contains(&e.to_string_lossy().to_lowercase()))
    }

    fn marcar(&self, s: &mut State, sobre: bool, shell: &mut Shell<'_, EngineMessage>) {
        if std::mem::replace(&mut s.sobre, sobre) != sobre && !self.chave.is_empty() {
            shell.publish(EngineMessage::ContextPatchTyped(vec![(
                self.chave.clone(),
                sobre.to_string(),
                Some(InputKind::Bool),
            )]));
        }
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for FileDrop<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&self, tree: &mut Tree) {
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
        // O de dentro primeiro: ele está por cima.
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
        match evento {
            Event::Window(window::Event::FileHovered(arquivo))
                if !shell.is_event_captured() && self.serve(arquivo) =>
            {
                self.marcar(s, true, shell);
                shell.capture_event();
            }
            Event::Window(window::Event::FilesHoveredLeft) => self.marcar(s, false, shell),
            Event::Window(window::Event::FileDropped(arquivo)) => {
                self.marcar(s, false, shell);
                if !shell.is_event_captured() && self.serve(arquivo) {
                    if !self.ao_soltar.is_empty() {
                        shell.publish(EngineMessage::UiInputChanged {
                            action: self.ao_soltar.clone(),
                            value: arquivo.to_string_lossy().into_owned(),
                        });
                    }
                    shell.capture_event();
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

impl<'a> From<FileDrop<'a>> for Element<'a, EngineMessage> {
    fn from(w: FileDrop<'a>) -> Self {
        Element::new(w)
    }
}
