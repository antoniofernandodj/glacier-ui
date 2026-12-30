//! O widget do `video`: abre a sessão quando aparece, a larga quando some e desenha o quadro.

use std::sync::Arc;

use iced::advanced::image::Handle;
use iced::advanced::layout::{self, Layout};
use iced::advanced::text::Renderer as _;
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, mouse, renderer};
use iced::time::{Duration, Instant};
use iced::{
    Color, ContentFit, Element, Event, Length, Pixels, Point, Rectangle, Size, touch, window,
};

use super::{Encaixe, Gestos, Montagem, Presenca};
use crate::widget::EngineMessage;

pub(crate) struct Video {
    pub montagem: Arc<Montagem>,
    pub poster: Option<Handle>,
    /// O teto de linhas do quadro.
    #[cfg_attr(any(not(feature = "video"), target_arch = "wasm32"), allow(dead_code))]
    pub teto: u32,
    pub largura: Length,
    pub altura: Length,
    pub gestos: Gestos,
    /// O `id` que ocupa a janela na tela cheia; vazio é a janela toda.
    pub palco: String,
}

/// Quanto se espera por um segundo clique antes de valer como um só.
const DUPLO: Duration = Duration::from_millis(250);

#[derive(Default)]
struct State {
    /// Um clique que ainda pode virar dois.
    clique: Option<Instant>,
    dedo: Option<(touch::Finger, Point)>,
    /// O toque anterior, e em que terço do vídeo foi.
    toque: Option<(Instant, u8)>,
    presenca: Option<Presenca>,
    /// A última montagem publicada.
    enviada: Option<Arc<Montagem>>,
    /// O quadro que o renderizador de software mostra: `(sessão, número)` e a imagem.
    #[cfg(all(feature = "video", not(target_arch = "wasm32")))]
    copia: std::cell::RefCell<Option<((u64, u64), Handle)>>,
}

/// Sem placa de vídeo, o quadro é copiado e escalado na CPU.
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
const TETO_SEM_PLACA: u32 = 480;

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Video {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            presenca: Some(Presenca::nova(&self.montagem.nome)),
            ..State::default()
        })
    }

    fn diff(&self, tree: &mut Tree) {
        let s = tree.state.downcast_mut::<State>();
        if s.presenca
            .as_ref()
            .is_none_or(|p| p.nome() != self.montagem.nome)
        {
            s.presenca = Some(Presenca::nova(&self.montagem.nome));
            s.enviada = None;
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.largura, self.altura)
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limites: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limites, self.largura, self.altura)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        evento: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        self.gesto(
            tree.state.downcast_mut(),
            evento,
            layout.bounds(),
            cursor,
            shell,
        );
        let Event::Window(window::Event::RedrawRequested(_agora)) = evento else {
            return;
        };
        let s = tree.state.downcast_mut::<State>();
        if s.enviada.as_ref() != Some(&self.montagem) {
            s.enviada = Some(self.montagem.clone());
            shell.publish(EngineMessage::VideoMontado(self.montagem.clone()));
        }
        let _visivel = layout.bounds().intersects(viewport);
        #[cfg(all(feature = "video", not(target_arch = "wasm32")))]
        if _visivel
            && let Some(v) = super::servico::vista(&self.montagem.nome)
            && v.tocando
        {
            shell.request_redraw_at(quando_voltar(*_agora, v.tela.atual().pronto, v.periodo));
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        tema: &iced::Theme,
        estilo: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let area = layout.bounds();
        let Some(visivel) = area.intersection(viewport) else {
            return;
        };
        #[cfg(all(feature = "video", not(target_arch = "wasm32")))]
        let erro = {
            let vista = super::servico::vista(&self.montagem.nome);
            let erro = vista.as_ref().and_then(|v| v.erro.clone());
            if let Some(v) = vista.filter(|v| v.erro.is_none())
                && self.quadro(_tree.state.downcast_ref(), renderer, v, layout, visivel)
            {
                return;
            }
            erro
        };
        #[cfg(not(all(feature = "video", not(target_arch = "wasm32"))))]
        let erro = Some(super::servico::ERRO.to_string());

        // Sem quadro ainda: o preto que o vídeo teria, o `poster`, e o erro, se houve.
        renderer.fill_quad(
            renderer::Quad {
                bounds: visivel,
                ..Default::default()
            },
            Color::BLACK,
        );
        if let Some(p) = &self.poster {
            let imagem = iced::widget::image(p.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(match self.montagem.encaixe {
                    Encaixe::Contain => ContentFit::Contain,
                    Encaixe::Cover => ContentFit::Cover,
                    Encaixe::Fill => ContentFit::Fill,
                    Encaixe::None => ContentFit::None,
                });
            renderer.with_layer(visivel, |renderer| {
                Widget::<EngineMessage, iced::Theme, iced::Renderer>::draw(
                    &imagem,
                    &Tree::empty(),
                    renderer,
                    tema,
                    estilo,
                    layout,
                    cursor,
                    viewport,
                );
            });
        }
        if let Some(erro) = erro {
            renderer.with_layer(visivel, |renderer| mensagem(renderer, &erro, area, visivel));
        }
    }
}

impl Video {
    fn pedir(&self, verbo: &str, arg: &str, shell: &mut Shell<'_, EngineMessage>) {
        let nome = &self.montagem.nome;
        shell.publish(EngineMessage::UiClick(if arg.is_empty() {
            format!("video:{verbo}:{nome}")
        } else {
            format!("video:{verbo}:{nome}:{arg}")
        }));
    }

    fn gesto(
        &self,
        s: &mut State,
        evento: &Event,
        area: Rectangle,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, EngineMessage>,
    ) {
        let g = self.gestos;
        match evento {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if (g.clique || g.duplo) && cursor.is_over(area) =>
            {
                let agora = Instant::now();
                let segundo = s.clique.take().is_some_and(|c| agora - c < DUPLO);
                if segundo && g.duplo {
                    let palco = &self.palco;
                    shell.publish(EngineMessage::UiClick(if palco.is_empty() {
                        "window:toggle_fullscreen".into()
                    } else {
                        format!("window:toggle_fullscreen:{palco}")
                    }));
                } else if g.duplo {
                    s.clique = Some(agora);
                    shell.request_redraw_at(agora + DUPLO);
                } else {
                    self.pedir("toggle", "", shell);
                }
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta })
                if g.roda && cursor.is_over(area) =>
            {
                let linhas = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y / 40.0,
                };
                if linhas != 0.0 {
                    let quanto = (linhas * 0.05).clamp(-0.2, 0.2);
                    self.pedir("volume_by", &format!("{quanto:.3}"), shell);
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerPressed { id, position })
                if g.toque && area.contains(*position) && !shell.is_event_captured() =>
            {
                s.dedo = Some((*id, *position));
            }
            Event::Touch(touch::Event::FingerLifted { id, position }) => {
                let Some((_, de)) = s.dedo.take_if(|(d, _)| d == id) else {
                    return;
                };
                if de.distance(*position) > crate::toque::FOLGA || shell.is_event_captured() {
                    return;
                }
                let terco = (((position.x - area.x) / area.width.max(1.0)) * 3.0) as u8;
                let agora = Instant::now();
                let segundo = s
                    .toque
                    .replace((agora, terco))
                    .is_some_and(|(q, t)| t == terco && agora - q < DUPLO * 2);
                if segundo {
                    match terco {
                        0 => self.pedir("skip", "-10", shell),
                        1 => {
                            self.pedir("toggle", "", shell);
                            s.toque = None;
                        }
                        _ => self.pedir("skip", "10", shell),
                    }
                }
            }
            Event::Window(window::Event::RedrawRequested(agora)) => {
                if let Some(c) = s.clique {
                    if *agora >= c + DUPLO {
                        s.clique = None;
                        if g.clique {
                            self.pedir("toggle", "", shell);
                        }
                    } else {
                        shell.request_redraw_at(c + DUPLO);
                    }
                }
            }
            _ => {}
        }
    }
}

/// O erro, no meio do vídeo, sobre uma tarja: pode haver um `poster` claro por baixo.
fn mensagem(renderer: &mut iced::Renderer, erro: &str, area: Rectangle, visivel: Rectangle) {
    use iced::advanced::text;
    let altura = 84.0f32.min(area.height);
    let tarja = Rectangle {
        y: area.center_y() - altura / 2.0,
        height: altura,
        ..area
    };
    renderer.fill_quad(
        renderer::Quad {
            bounds: tarja,
            ..Default::default()
        },
        Color::from_rgba(0.0, 0.0, 0.0, 0.75),
    );
    renderer.fill_text(
        text::Text {
            content: erro.to_string(),
            bounds: Size::new((area.width - 32.0).max(1.0), altura),
            size: Pixels(14.0),
            line_height: text::LineHeight::default(),
            font: renderer.default_font(),
            align_x: text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::Word,
        },
        area.center(),
        Color::from_rgb8(0xF0, 0xF0, 0xF0),
        visivel,
    );
}

#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
impl Video {
    /// `false` se ainda não há quadro.
    fn quadro(
        &self,
        s: &State,
        renderer: &mut iced::Renderer,
        v: super::servico::Vista,
        layout: Layout<'_>,
        visivel: Rectangle,
    ) -> bool {
        let area = layout.bounds();
        use iced::advanced::image::{self, Renderer as _};
        use iced::widget::shader;

        let quadro = v.tela.atual();
        let tem = quadro.numero != 0;
        if matches!(renderer, iced::Renderer::Primary(_)) {
            // Mesmo sem quadro: é o `prepare` que diz à sessão o tamanho de verdade, e sem ele
            // nenhum quadro viria.
            let imagem = super::placa::Imagem {
                nome: self.montagem.nome.clone(),
                id: v.id,
                quadro,
                teto: self.teto,
            };
            // O `iced` só dá acesso ao `draw_primitive` por dentro do `shader`.
            let tree = Tree {
                state: tree::State::new(()),
                ..Tree::empty()
            };
            Widget::<EngineMessage, iced::Theme, iced::Renderer>::draw(
                &shader::Shader::new(UmQuadro(Some(imagem).into())),
                &tree,
                renderer,
                &iced::Theme::Dark,
                &renderer::Style {
                    text_color: Color::WHITE,
                },
                layout,
                mouse::Cursor::Unavailable,
                &visivel,
            );
            return tem;
        }
        // O renderizador de software ignora shaders.
        super::servico::olhar(
            &self.montagem.nome,
            area.width.round() as u32,
            area.height.round() as u32,
            self.teto.min(TETO_SEM_PLACA),
            area.height,
        );
        if !tem {
            return false;
        }
        let chave = (v.id, quadro.numero);
        let mut copia = s.copia.borrow_mut();
        let handle = match &*copia {
            Some((c, h)) if *c == chave => h.clone(),
            _ => {
                let h = Handle::from_rgba(
                    quadro.tamanho.largura,
                    quadro.tamanho.altura,
                    opaco(&quadro),
                );
                *copia = Some((chave, h.clone()));
                h
            }
        };
        renderer.draw_image(image::Image::new(handle), area, visivel);
        true
    }
}

/// Um [`shader::Program`] que desenha uma vez só.
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
struct UmQuadro(std::cell::Cell<Option<super::placa::Imagem>>);

#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
impl iced::widget::shader::Program<EngineMessage> for UmQuadro {
    type State = ();
    type Primitive = super::placa::Imagem;

    fn draw(&self, _: &(), _: mouse::Cursor, _: Rectangle) -> super::placa::Imagem {
        self.0.take().unwrap_or_default()
    }
}

/// O quadro sem a sobra de cada linha, e com o quarto byte valendo opaco.
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
fn opaco(q: &glacier_media::Quadro) -> Vec<u8> {
    let linha = q.tamanho.largura as usize * 4;
    let mut v = Vec::with_capacity(linha * q.tamanho.altura as usize);
    for l in q.pixels.chunks_exact(q.passo) {
        v.extend_from_slice(&l[..linha]);
    }
    v.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
    v
}

/// Cada pedido redesenha a janela inteira: mira logo depois da hora em que o próximo quadro deve
/// chegar, em vez de olhar toda hora. Se ele não veio (o arquivo só tem som, ou a máquina
/// engasgou), olha com calma.
#[cfg(all(feature = "video", not(target_arch = "wasm32")))]
fn quando_voltar(
    agora: iced::time::Instant,
    pronto: Option<std::time::Instant>,
    periodo: Duration,
) -> iced::time::Instant {
    let cedo = agora + Duration::from_millis(4);
    let previsto = match pronto {
        Some(p) => p + periodo + Duration::from_millis(2),
        None => return agora + Duration::from_millis(30),
    };
    if previsto + Duration::from_millis(250) < agora {
        return agora + Duration::from_millis(100);
    }
    previsto.max(cedo)
}

impl<'a> From<Video> for Element<'a, EngineMessage> {
    fn from(w: Video) -> Self {
        Element::new(w)
    }
}
