//! `seekbar`: uma barra de posição **sem aparência própria**. Ela sabe onde cada parte fica e o
//! que o ponteiro quer dizer; como cada parte se parece é dos filhos, que são nós comuns com
//! classes do `.gss`:
//!
//! ```gv
//! seekbar(position = @tocando.position, duration = @tocando.duration, on_seek = video.seek("f")) {
//!   container(slot = track, class = trilho)
//!   container(slot = played, class = tocado)
//!   container(slot = thumb, class = bolinha)
//! }
//! ```
//!
//! Durante o arrasto só a barra anda: a mídia muda uma vez, ao soltar. Pular a cada pixel faria um
//! filme em torrent pedir dezenas de trechos.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, mouse, overlay, renderer};
use iced::time::{Duration, Instant};
use iced::{
    Background, Color, Element, Event, Length, Pixels, Point, Rectangle, Size, Vector, touch,
    window,
};

use crate::widget::{EngineMessage, InputKind};

/// O que cada filho é, pelo `slot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Parte {
    /// A largura toda.
    Trilho,
    /// O que já baixou: a parte se repete, uma vez por trecho.
    Baixado,
    /// Até onde já tocou.
    Tocado,
    /// Em cima da posição.
    Pino,
    /// Acima do ponteiro, só enquanto ele está na barra.
    Dica,
}

impl Parte {
    pub fn ler(slot: Option<&str>) -> Self {
        match slot.map(str::trim) {
            Some("buffered") => Self::Baixado,
            Some("played") => Self::Tocado,
            Some("thumb") => Self::Pino,
            Some("tip") => Self::Dica,
            _ => Self::Trilho,
        }
    }

    /// Onde o filho aparece: uma vez, ou nenhuma, uma ou várias se é o que já baixou.
    fn lugares(self, l: Layout<'_>) -> impl Iterator<Item = Layout<'_>> {
        let varios = self == Self::Baixado;
        let um = (!varios).then_some(l);
        um.into_iter().chain(l.children().filter(move |_| varios))
    }
}

pub(crate) struct Seekbar<'a> {
    pub posicao: f64,
    pub duracao: f64,
    /// Os trechos, em ordem.
    pub baixado: Vec<(f64, f64)>,
    /// A chave do tempo sob o ponteiro.
    pub sob_o_ponteiro: String,
    pub ao_pular: String,
    /// Publica também durante o arrasto.
    pub ao_vivo: bool,
    pub largura: Length,
    pub altura: Option<Length>,
    /// Só para a barra sem filhos.
    pub cor: Option<Color>,
    pub fundo: Option<Background>,
    pub partes: Vec<(Parte, Element<'a, EngineMessage>)>,
}

#[derive(Default)]
struct State {
    /// O tempo escolhido e ainda não solto; e o dedo, se foi um.
    arrasto: Option<(f64, Option<touch::Finger>)>,
    /// Aonde se pulou, até a mídia chegar lá: sem isto a barra voltaria por um instante.
    destino: Option<(f64, Instant)>,
    /// O `x` do ponteiro dentro da barra.
    ponteiro: Option<f32>,
    /// O último tempo publicado em `::hover`, e quando.
    contado: Option<(f64, Instant)>,
}

/// O menor alvo de clique, em px: uma barra de 4 px não se acerta.
const ALVO: f32 = 16.0;
/// O dedo é menos preciso.
const FOLGA_DO_DEDO: f32 = 12.0;
/// Quanto esperar a mídia chegar ao destino.
const ESPERA: Duration = Duration::from_secs(3);
/// O `::hover` reavalia a tela: no máximo dezesseis vezes por segundo.
const ENTRE_AVISOS: Duration = Duration::from_millis(60);

impl Seekbar<'_> {
    fn pulavel(&self) -> bool {
        self.duracao > 0.0
    }

    fn fracao(&self, tempo: f64) -> f32 {
        if self.pulavel() {
            (tempo / self.duracao).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    fn tempo_em(&self, x: f32, largura: f32) -> f64 {
        (x / largura.max(1.0)).clamp(0.0, 1.0) as f64 * self.duracao
    }

    /// A posição que a barra mostra: a do arrasto, a do destino, ou a da mídia.
    fn mostrada(&self, s: &State) -> f64 {
        if let Some((t, _)) = s.arrasto {
            return t;
        }
        match s.destino {
            Some((t, _)) => t,
            None => self.posicao,
        }
    }

    fn pular(&self, s: &mut State, agora: Instant, shell: &mut Shell<'_, EngineMessage>) {
        let Some((t, _)) = s.arrasto.take() else {
            return;
        };
        s.destino = Some((t, agora));
        self.publicar(t, shell);
        shell.invalidate_layout();
        shell.request_redraw();
    }

    fn publicar(&self, t: f64, shell: &mut Shell<'_, EngineMessage>) {
        if !self.ao_pular.is_empty() {
            shell.publish(EngineMessage::UiInputTyped {
                action: self.ao_pular.clone(),
                value: format!("{t:.2}"),
                kind: InputKind::Number,
            });
        }
    }

    /// Conta em `::hover` o tempo sob o ponteiro, se já é hora.
    fn contar(&self, s: &mut State, largura: f32, shell: &mut Shell<'_, EngineMessage>) {
        let Some(x) = s.ponteiro.filter(|_| !self.sob_o_ponteiro.is_empty()) else {
            return;
        };
        let t = self.tempo_em(x, largura).floor();
        if let Some((antes, quando)) = s.contado {
            if antes == t {
                return;
            }
            if quando.elapsed() < ENTRE_AVISOS {
                shell.request_redraw_at(quando + ENTRE_AVISOS);
                return;
            }
        }
        s.contado = Some((t, Instant::now()));
        shell.publish(EngineMessage::ContextPatchTyped(vec![(
            self.sob_o_ponteiro.clone(),
            format!("{t}"),
            Some(InputKind::Number),
        )]));
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Seekbar<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.partes.iter().map(|(_, e)| Tree::new(e)).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let s = tree.state.downcast_mut::<State>();
        // Uma vez lá, a mídia manda de novo.
        let perto = (self.duracao * 0.02).min(1.5);
        s.destino = s
            .destino
            .filter(|(t, quando)| quando.elapsed() < ESPERA && (self.posicao - t).abs() > perto);
        let filhos: Vec<_> = self.partes.iter().map(|(_, e)| e.as_widget()).collect();
        tree.diff_children(&filhos);
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.largura, self.altura.unwrap_or(Length::Shrink))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limites: &layout::Limits,
    ) -> layout::Node {
        let s = tree.state.downcast_ref::<State>();
        let mostrada = self.fracao(self.mostrada(s));
        let baixado: Vec<(f32, f32)> = self
            .baixado
            .iter()
            .map(|(de, ate)| (self.fracao(*de), self.fracao(*ate)))
            .collect();
        let ponteiro = s.ponteiro.unwrap_or(0.0);

        let largura = limites
            .resolve(self.largura, Length::Shrink, Size::ZERO)
            .width;
        let teto = limites.max().height;
        let mut nos: Vec<layout::Node> = Vec::with_capacity(self.partes.len());
        for ((parte, filho), t) in self.partes.iter_mut().zip(&mut tree.children) {
            if *parte == Parte::Baixado {
                let feitos: Vec<_> = baixado
                    .iter()
                    .map(|(de, ate)| {
                        let l = largura * (ate - de);
                        let l = layout::Limits::new(Size::new(l, 0.0), Size::new(l, teto));
                        let no = filho.as_widget_mut().layout(t, renderer, &l);
                        no.move_to(Point::new(largura * de, 0.0))
                    })
                    .collect();
                let altura = feitos.iter().map(|n| n.size().height).fold(0.0, f32::max);
                nos.push(layout::Node::with_children(
                    Size::new(largura, altura),
                    feitos,
                ));
                continue;
            }
            // As faixas têm a largura imposta; o pino e a dica, a deles.
            let faixa = match parte {
                Parte::Trilho => Some(largura),
                Parte::Tocado => Some(largura * mostrada),
                Parte::Baixado | Parte::Pino | Parte::Dica => None,
            };
            let l = match faixa {
                Some(l) => layout::Limits::new(Size::new(l, 0.0), Size::new(l, teto)),
                None => layout::Limits::new(Size::ZERO, Size::new(largura, teto)),
            };
            nos.push(filho.as_widget_mut().layout(t, renderer, &l));
        }
        let natural = self
            .partes
            .iter()
            .zip(&nos)
            .filter(|((p, _), _)| *p != Parte::Dica)
            .map(|(_, n)| n.size().height)
            .fold(ALVO, f32::max);
        let altura = limites
            .resolve(
                Length::Shrink,
                self.altura.unwrap_or(Length::Shrink),
                Size::new(0.0, natural),
            )
            .height;
        let nos = self
            .partes
            .iter()
            .zip(nos)
            .map(|((parte, _), n)| {
                let t = n.size();
                let centrado =
                    |x: f32| (x - t.width / 2.0).clamp(0.0, (largura - t.width).max(0.0));
                let meio = (altura - t.height) / 2.0;
                let onde = match parte {
                    Parte::Pino => Point::new(centrado(largura * mostrada), meio),
                    Parte::Dica => Point::new(centrado(ponteiro), -t.height - 6.0),
                    _ => Point::new(0.0, meio),
                };
                n.move_to(onde)
            })
            .collect();
        layout::Node::with_children(Size::new(largura, altura), nos)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operacao: &mut dyn Operation,
    ) {
        operacao.traverse(&mut |operacao| {
            for (((p, f), t), l) in self
                .partes
                .iter_mut()
                .zip(&mut tree.children)
                .zip(layout.children())
            {
                let Some(l) = p.lugares(l).next() else {
                    continue;
                };
                f.as_widget_mut().operate(t, l, renderer, operacao);
            }
        });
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
        // Os filhos são só aparência: o ponteiro é da barra.
        for (((p, f), t), l) in self
            .partes
            .iter_mut()
            .zip(&mut tree.children)
            .zip(layout.children())
        {
            let Some(l) = p.lugares(l).next() else {
                continue;
            };
            f.as_widget_mut().update(
                t,
                evento,
                l,
                mouse::Cursor::Unavailable,
                renderer,
                area_de_transferencia,
                shell,
                viewport,
            );
        }
        if !self.pulavel() {
            return;
        }
        let area = layout.bounds();
        let s = tree.state.downcast_mut::<State>();
        let mover = |s: &mut State, x: f32, shell: &mut Shell<'_, EngineMessage>| {
            let x = x - area.x;
            s.ponteiro = Some(x.clamp(0.0, area.width));
            if let Some((t, _)) = &mut s.arrasto {
                *t = self.tempo_em(x, area.width);
                if self.ao_vivo {
                    self.publicar(*t, shell);
                }
            }
            self.contar(s, area.width, shell);
            shell.invalidate_layout();
            shell.request_redraw();
        };
        match evento {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(p) = cursor.position_over(area) {
                    s.arrasto = Some((0.0, None));
                    mover(s, p.x, shell);
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if matches!(s.arrasto, Some((_, None))) {
                    mover(s, position.x, shell);
                } else if s.arrasto.is_none() {
                    if cursor.is_over(area) {
                        mover(s, position.x, shell);
                    } else if s.ponteiro.take().is_some() {
                        shell.request_redraw();
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if matches!(s.arrasto, Some((_, None))) =>
            {
                self.pular(s, Instant::now(), shell);
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::CursorLeft)
                if s.arrasto.is_none() && s.ponteiro.take().is_some() =>
            {
                shell.request_redraw();
            }
            Event::Touch(touch::Event::FingerPressed { id, position }) => {
                if area.expand(FOLGA_DO_DEDO).contains(*position) && s.arrasto.is_none() {
                    s.arrasto = Some((0.0, Some(*id)));
                    mover(s, position.x, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerMoved { id, position }) => {
                if matches!(s.arrasto, Some((_, Some(d))) if d == *id) {
                    mover(s, position.x, shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLifted { id, .. }) => {
                if matches!(s.arrasto, Some((_, Some(d))) if d == *id) {
                    self.pular(s, Instant::now(), shell);
                    s.ponteiro = None;
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { id, .. }) => {
                if matches!(s.arrasto, Some((_, Some(d))) if d == *id) {
                    s.arrasto = None;
                    s.ponteiro = None;
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(_)) => {
                self.contar(s, area.width, shell);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &iced::Renderer,
    ) -> mouse::Interaction {
        let s = tree.state.downcast_ref::<State>();
        if self.pulavel() && (s.arrasto.is_some() || cursor.is_over(layout.bounds())) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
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
        let s = tree.state.downcast_ref::<State>();
        if self.partes.iter().all(|(p, _)| *p == Parte::Dica) {
            self.desenha_a_padrao(s, renderer, tema, layout.bounds());
        }
        for (((parte, f), t), l) in self
            .partes
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
        {
            if *parte != Parte::Dica {
                // Uma faixa de largura zero ainda desenharia a borda e os cantos.
                for l in parte.lugares(l).filter(|l| l.bounds().width >= 0.5) {
                    f.as_widget()
                        .draw(t, renderer, tema, estilo, l, cursor, viewport);
                }
            } else if s.ponteiro.is_some() && self.pulavel() {
                renderer.with_layer(*viewport, |renderer| {
                    f.as_widget()
                        .draw(t, renderer, tema, estilo, l, cursor, viewport);
                });
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        _: &'b mut Tree,
        _: Layout<'b>,
        _: &iced::Renderer,
        _: &Rectangle,
        _: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        None
    }
}

impl Seekbar<'_> {
    /// A barra de quem não escreveu nenhuma parte.
    fn desenha_a_padrao(
        &self,
        s: &State,
        renderer: &mut iced::Renderer,
        tema: &iced::Theme,
        area: Rectangle,
    ) {
        let viva = s.ponteiro.is_some() && self.pulavel();
        let grossura = if viva { 6.0 } else { 4.0 };
        let cor = self.cor.unwrap_or_else(|| tema.palette().primary);
        let trilho = self
            .fundo
            .unwrap_or(Background::Color(Color::from_rgba8(128, 128, 128, 0.35)));
        let mut faixa = |de: f32, ate: f32, fundo: Background| {
            if ate <= de {
                return;
            }
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: area.x + area.width * de,
                        y: area.center_y() - grossura / 2.0,
                        width: area.width * (ate - de),
                        height: grossura,
                    },
                    border: iced::border::rounded(grossura / 2.0),
                    ..Default::default()
                },
                fundo,
            );
        };
        let ate = self.fracao(self.mostrada(s));
        faixa(0.0, 1.0, trilho);
        for (de, ate) in &self.baixado {
            let cinza = Color::from_rgba8(160, 160, 160, 0.45);
            faixa(self.fracao(*de), self.fracao(*ate), cinza.into());
        }
        faixa(0.0, ate, cor.into());
        if viva {
            let r = Pixels(6.0).0;
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x: (area.x + area.width * ate - r).clamp(area.x, area.x + area.width - r),
                        y: area.center_y() - r,
                        width: r * 2.0,
                        height: r * 2.0,
                    },
                    border: iced::border::rounded(r),
                    ..Default::default()
                },
                cor,
            );
        }
    }
}

impl<'a> From<Seekbar<'a>> for Element<'a, EngineMessage> {
    fn from(w: Seekbar<'a>) -> Self {
        Element::new(w)
    }
}
