//! `flow(virtualize = altura, item_width = largura)`: uma grade que quebra linha e só monta
//! os itens que aparecem.
//!
//! O `virtualize` de uma `column` decide o que montar **antes** do layout, a partir da
//! rolagem que o `scrollable` avisou. Num `flow` isso não basta: quantos itens cabem numa
//! linha depende da largura, e a largura só existe no layout. Então este widget monta os
//! itens **dentro** do layout, como o `responsive` do iced:
//!
//! 1. o layout sabe a largura, logo as colunas, logo a altura total e a posição de cada item;
//! 2. todo evento traz a área visível já nas coordenadas do conteúdo. Se ela mostra uma linha
//!    que não está montada, o widget invalida o layout;
//! 3. o iced refaz o layout antes de desenhar, no mesmo quadro: nem um salto da barra de
//!    rolagem mostra uma faixa em branco.
//!
//! Rolar não manda mensagem ao motor nem refaz a `view`. E, como a posição do `flow` sai do
//! próprio layout, ele não precisa ser filho direto do `scrollable`.

use std::collections::HashMap;
use std::ops::Range;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::{Element, Event, Length, Padding, Point, Rectangle, Size, Vector};

use crate::widget::EngineMessage;

/// Linhas montadas fora da tela, de cada lado. Não é o que evita a faixa em branco (ver o
/// módulo): é o que evita refazer o layout a cada linha rolada.
const MARGEM: usize = 2;

/// As medidas declaradas, de onde sai a posição de qualquer item sem montá-lo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Medidas {
    /// Largura e altura de cada item.
    pub item: Size,
    pub vao: f32,
    pub vao_linha: f32,
    pub padding: Padding,
}

impl Medidas {
    fn colunas(&self, largura: f32) -> usize {
        let util = largura - self.padding.left - self.padding.right + self.vao;
        // Meio pixel de folga: o arredondamento do layout não pode custar uma coluna.
        let cabem = ((util + 0.5) / (self.item.width + self.vao)).floor();
        // Largura infinita (um pai que encolhe): tudo numa linha, como o `flow` comum.
        if cabem.is_finite() {
            (cabem as usize).max(1)
        } else {
            usize::MAX
        }
    }

    fn passo(&self) -> f32 {
        self.item.height + self.vao_linha
    }

    fn altura(&self, linhas: usize) -> f32 {
        let corpo = (linhas as f32 * self.passo() - self.vao_linha).max(0.0);
        self.padding.top + corpo + self.padding.bottom
    }

    fn posicao(&self, i: usize, colunas: usize) -> Point {
        Point::new(
            self.padding.left + (i % colunas) as f32 * (self.item.width + self.vao),
            self.padding.top + (i / colunas) as f32 * self.passo(),
        )
    }

    /// As linhas que a faixa `(topo, altura)`, relativa ao `flow`, toca.
    fn linhas_em(&self, (topo, altura): (f32, f32), linhas: usize) -> Range<usize> {
        let linha = |y: f32| ((y - self.padding.top) / self.passo()).max(0.0);
        let fim = (linha(topo + altura).ceil() as usize).min(linhas);
        // Uma lista que encolheu deixa a rolagem além do fim: sobra a última linha.
        let inicio = (linha(topo).floor() as usize).min(linhas.saturating_sub(1));
        inicio..fim.max(inicio)
    }
}

fn com_margem(r: &Range<usize>, linhas: usize) -> Range<usize> {
    r.start.saturating_sub(MARGEM)..(r.end + MARGEM).min(linhas)
}

type Montar<'a> = Box<dyn Fn(usize) -> Element<'a, EngineMessage> + 'a>;

pub(crate) struct Fluxo<'a> {
    medidas: Medidas,
    largura: Length,
    /// A chave de cada item: o estado (foco, texto, hover) segue o item, não a posição.
    chaves: Vec<u64>,
    montar: Montar<'a>,
    /// Quanto montar antes do primeiro evento, quando a área visível ainda não é conhecida.
    altura_janela: f32,
    /// Os itens montados, a partir de `de`.
    montados: Vec<Element<'a, EngineMessage>>,
    de: usize,
    colunas: usize,
}

#[derive(Default)]
struct State {
    /// A faixa visível, relativa ao topo do `flow`: `(topo, altura)`.
    visivel: Option<(f32, f32)>,
    /// As chaves de `tree.children`, na mesma ordem.
    chaves: Vec<u64>,
}

impl<'a> Fluxo<'a> {
    pub(crate) fn new(
        medidas: Medidas,
        largura: Length,
        chaves: Vec<u64>,
        altura_janela: f32,
        montar: impl Fn(usize) -> Element<'a, EngineMessage> + 'a,
    ) -> Self {
        Self {
            medidas,
            largura,
            chaves,
            montar: Box::new(montar),
            altura_janela,
            montados: Vec::new(),
            de: 0,
            colunas: 1,
        }
    }

    fn linhas(&self) -> usize {
        self.chaves.len().div_ceil(self.colunas)
    }

    /// Monta `itens` e casa cada um com o estado que ele já tinha.
    fn monta(&mut self, tree: &mut Tree, itens: Range<usize>) {
        let ja = !self.montados.is_empty()
            && self.de == itens.start
            && self.montados.len() == itens.len();
        if ja {
            return;
        }
        let state = tree.state.downcast_mut::<State>();
        let antigas = std::mem::take(&mut state.chaves);
        let mut antes: HashMap<u64, Tree> =
            antigas.into_iter().zip(tree.children.drain(..)).collect();

        self.de = itens.start;
        self.montados = itens.clone().map(|i| (self.montar)(i)).collect();
        state.chaves = self.chaves[itens].to_vec();
        for (el, chave) in self.montados.iter().zip(&state.chaves) {
            let filho = match antes.remove(chave) {
                Some(mut t) => {
                    t.diff(el);
                    t
                }
                None => Tree::new(el),
            };
            tree.children.push(filho);
        }
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Fluxo<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&self, _tree: &mut Tree) {
        // Fica para o layout, que é quando os filhos existem.
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.largura, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let total = self.chaves.len();
        let limits = limits.width(self.largura);
        self.colunas = self.medidas.colunas(limits.max().width).min(total.max(1));
        let linhas = self.linhas();

        let visivel = tree
            .state
            .downcast_ref::<State>()
            .visivel
            .unwrap_or((0.0, self.altura_janela));
        let r = com_margem(&self.medidas.linhas_em(visivel, linhas), linhas);
        let itens = r.start * self.colunas..(r.end * self.colunas).min(total);
        self.monta(tree, itens);

        let celula = layout::Limits::new(Size::ZERO, self.medidas.item);
        let nos = self
            .montados
            .iter_mut()
            .zip(&mut tree.children)
            .enumerate()
            .map(|(n, (el, t))| {
                el.as_widget_mut()
                    .layout(t, renderer, &celula)
                    .move_to(self.medidas.posicao(self.de + n, self.colunas))
            })
            .collect();

        let usadas = self.colunas as f32;
        let conteudo = self.medidas.padding.left
            + self.medidas.padding.right
            + (usadas * (self.medidas.item.width + self.medidas.vao) - self.medidas.vao).max(0.0);
        let tamanho = Size::new(conteudo, self.medidas.altura(linhas));
        layout::Node::with_children(limits.resolve(self.largura, Length::Shrink, tamanho), nos)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        op: &mut dyn Operation,
    ) {
        op.container(None, layout.bounds());
        op.traverse(&mut |op| {
            for ((el, t), l) in self
                .montados
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                el.as_widget_mut().operate(t, l, renderer, op);
            }
        });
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
        for ((el, t), l) in self
            .montados
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            el.as_widget_mut()
                .update(t, event, l, cursor, renderer, clipboard, shell, viewport);
        }

        let faixa = (viewport.y - layout.bounds().y, viewport.height);
        tree.state.downcast_mut::<State>().visivel = Some(faixa);
        let linhas = self.linhas();
        let quer = self.medidas.linhas_em(faixa, linhas);
        let fim = self.de + self.montados.len();
        let falta = quer.start * self.colunas < self.de
            || (quer.end * self.colunas).min(self.chaves.len()) > fim;
        if falta && !quer.is_empty() {
            shell.invalidate_layout();
            // Os itens montados agora ainda não viram este evento; o próximo quadro leva.
            shell.request_redraw();
        }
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
        for ((el, t), l) in self
            .montados
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .filter(|(_, l)| l.bounds().intersects(viewport))
        {
            el.as_widget()
                .draw(t, renderer, theme, style, l, cursor, viewport);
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
        self.montados
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((el, t), l)| {
                el.as_widget()
                    .mouse_interaction(t, l, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.montados,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a> From<Fluxo<'a>> for Element<'a, EngineMessage> {
    fn from(w: Fluxo<'a>) -> Self {
        Element::new(w)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use iced::widget::{Space, column, scrollable};
    use iced::{Event, window};
    use iced_runtime::user_interface::{Cache, UserInterface};
    use std::cell::RefCell;
    use std::rc::Rc;

    const MEDIDAS: Medidas = Medidas {
        item: Size::new(100.0, 90.0),
        vao: 10.0,
        vao_linha: 10.0,
        padding: Padding::ZERO,
    };

    #[test]
    fn as_colunas_saem_da_largura() {
        let c = |l: f32| MEDIDAS.colunas(l);
        assert_eq!((c(50.0), c(100.0), c(209.0), c(210.0)), (1, 1, 1, 2));
        assert_eq!((c(320.0), c(429.0), c(430.0)), (3, 3, 4));
        assert_eq!(c(f32::INFINITY), usize::MAX);
    }

    #[test]
    fn a_altura_e_a_posicao_batem() {
        assert_eq!(MEDIDAS.altura(0), 0.0);
        assert_eq!(MEDIDAS.altura(3), 290.0);
        assert_eq!(MEDIDAS.posicao(5, 3), Point::new(220.0, 100.0));
    }

    /// Uma lista que encolheu, uma rolagem absurda ou um `flow` fora da tela não estouram.
    #[test]
    fn faixas_estranhas_saem_pelo_lado_seguro() {
        let em = |topo, linhas| MEDIDAS.linhas_em((topo, 200.0), linhas);
        assert_eq!(em(0.0, 100), 0..2);
        assert_eq!(em(150.0, 100), 1..4);
        assert_eq!(em(1e9, 5), 4..5);
        assert_eq!(em(-900.0, 5), 0..0);
        assert_eq!(em(0.0, 0), 0..0);
    }

    type Montados = Rc<RefCell<Vec<usize>>>;

    /// 300 itens numa janela de 320×200: três colunas, cem linhas. Há um cabeçalho de 40 px
    /// acima, então o `flow` não é filho direto do `scrollable`.
    fn tela(montados: &Montados) -> Element<'static, EngineMessage> {
        let montados = montados.clone();
        let fluxo = Fluxo::new(MEDIDAS, Length::Fill, (0..300).collect(), 200.0, move |i| {
            montados.borrow_mut().push(i);
            Space::new().width(100).height(90).into()
        });
        scrollable(column![Space::new().height(40), fluxo])
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Rola `passos` com a roda e devolve o que ficou montado ao fim de cada quadro.
    fn rola(passos: &[f32]) -> Vec<Vec<usize>> {
        let mut renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
            iced::Font::DEFAULT,
            iced::Pixels(16.0),
        ));
        let montados = Montados::default();
        let mut ui = UserInterface::build(
            tela(&montados),
            Size::new(320.0, 200.0),
            Cache::default(),
            &mut renderer,
        );
        let mut vistos = vec![montados.borrow().clone()];
        let cursor = mouse::Cursor::Available(Point::new(100.0, 100.0));
        for y in passos {
            let eventos = [
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y: *y },
                }),
                Event::Window(window::Event::RedrawRequested(iced::time::Instant::now())),
            ];
            let mut mensagens = Vec::new();
            montados.borrow_mut().clear();
            let _ = ui.update(
                &eventos,
                cursor,
                &mut renderer,
                &mut iced::advanced::clipboard::Null,
                &mut mensagens,
            );
            assert!(mensagens.is_empty(), "rolar não manda mensagem ao motor");
            vistos.push(montados.borrow().clone());
        }
        vistos
    }

    #[test]
    fn so_monta_o_que_aparece() {
        let v = rola(&[]);
        // Duas linhas visíveis e as duas da margem, de três colunas.
        assert_eq!(v[0], (0..12).collect::<Vec<_>>());
    }

    /// No mesmo `update` em que a rolagem salta, os itens de lá já estão montados: o
    /// desenho vem depois, e não há quadro em branco.
    #[test]
    fn um_salto_monta_o_destino_no_mesmo_quadro() {
        let v = rola(&[-5040.0]);
        let depois = &v[1];
        assert!(depois.contains(&150) && depois.contains(&155), "{depois:?}");
        assert!(depois.len() <= 21, "{} itens montados", depois.len());
        assert!(!depois.contains(&0));
    }

    /// Dentro da margem não se refaz nada.
    #[test]
    fn rolar_pouco_nao_remonta() {
        let v = rola(&[-60.0]);
        assert!(v[1].is_empty(), "{:?}", v[1]);
    }
}
