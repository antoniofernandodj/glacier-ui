//! Rolagem suave da roda do mouse.
//!
//! O `scrollable` do iced converte cada "linha" da roda em 60 px fixos e soma
//! o resultado no deslocamento **na hora** (há até um `TODO: Configurable
//! speed/friction`). Cada clique da bolinha vira um salto de 60 px: a rolagem
//! anda em degraus. O touchpad chega como `ScrollDelta::Pixels` e já é fluido.
//!
//! Este widget envolve o `scrollable` e, em vez de deixar o salto passar,
//! **guarda** a distância pedida pela roda e a entrega ao filho aos poucos, um
//! pedaço por quadro (decaimento exponencial). O filho recebe um
//! `ScrollDelta::Pixels` sintético, então toda a lógica de limites, barra e
//! `on_scroll` do iced continua valendo.
//!
//! Só a roda com `Lines` é suavizada. `Pixels` (touchpad) passa direto.
//!
//! É daqui também que sai o `on_end` do `scrollable` (ver [`Fim`]): o `on_scroll` do iced se
//! cala quando o conteúdo cabe na janela, que é quando uma lista mais precisa pedir o resto.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::time::Instant;
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse, window};

/// Pixels por "linha" da roda — o mesmo valor do `scrollable` do iced, para a
/// distância total por clique não mudar, só ficar fluida.
const PIXELS_POR_LINHA: f32 = 60.0;

/// Constante de tempo do decaimento, em segundos: em ~3τ (~0,1 s) já foi
/// entregue 95% do clique.
const TAU: f32 = 0.035;

/// Abaixo disto (px) o resto é entregue de uma vez e a animação termina.
const RESTO_MINIMO: f32 = 0.5;

/// O `end_margin` de quem não o declara: perto de uma tela, para o resto chegar antes da mão.
pub(crate) const MARGEM_DO_FIM: f32 = 600.0;

/// O aviso de "chegou perto do fim", para carregar mais.
///
/// Sai **uma vez** por chegada. Arma de novo quando a rolagem se afasta, quando o conteúdo muda
/// de tamanho (a página nova entrou e ainda não basta) ou quando o app retira o `Fim` e o põe de
/// volta (`has_more`, enquanto carrega).
pub(crate) struct Fim<Message> {
    /// Distância do fim, em px, a partir da qual o aviso sai.
    pub margem: f32,
    pub horizontal: bool,
    pub mensagem: Message,
}

/// Quanto falta rolar e o tamanho do conteúdo, lidos do `scrollable` de dentro. A posição mora no
/// estado privado dele, e uma operação é o único jeito de lê-la.
struct Medir {
    horizontal: bool,
    /// `(falta, conteudo)`.
    lido: Option<(f32, f32)>,
}

impl Operation for Medir {
    /// Não desce: um `scrollable` aninhado responde pelo próprio fim.
    fn traverse(&mut self, _: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        area: Rectangle,
        conteudo: Rectangle,
        rolado: Vector,
        _state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        // Sem área, está escondido: não há fim a que chegar.
        if self.lido.is_none() && area.width > 0.0 && area.height > 0.0 {
            self.lido = Some(if self.horizontal {
                (conteudo.width - area.width - rolado.x, conteudo.width)
            } else {
                (conteudo.height - area.height - rolado.y, conteudo.height)
            });
        }
    }
}

/// Ver o [módulo](self). Criado por [`smooth_scroll`].
pub struct SmoothScroll<'a, Message> {
    content: Element<'a, Message, iced::Theme, iced::Renderer>,
    fim: Option<Fim<Message>>,
}

impl<Message> SmoothScroll<'_, Message> {
    pub(crate) fn ao_fim(mut self, fim: Option<Fim<Message>>) -> Self {
        self.fim = fim;
        self
    }
}

/// Envolve `content` (um `scrollable`) com a rolagem suave da roda.
pub fn smooth_scroll<'a, Message>(
    content: impl Into<Element<'a, Message, iced::Theme, iced::Renderer>>,
) -> SmoothScroll<'a, Message> {
    SmoothScroll {
        content: content.into(),
        fim: None,
    }
}

#[derive(Default)]
struct State {
    /// Distância ainda por entregar ao filho, nos dois eixos (px, no sinal de
    /// `ScrollDelta::Pixels`).
    resto: Vector,
    /// Instante do último quadro processado, para medir o `dt`.
    ultimo: Option<Instant>,
    /// Shift está segurado (visto por `ModifiersChanged`).
    shift: bool,
    /// O tamanho do conteúdo quando o [`Fim`] avisou; `None` é armado.
    avisado: Option<f32>,
}

impl<Message: Clone> Widget<Message, iced::Theme, iced::Renderer> for SmoothScroll<'_, Message> {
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
        if self.fim.is_none() {
            tree.state.downcast_mut::<State>().avisado = None;
        }
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let child = self
            .content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(child.size(), vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(
            &mut tree.children[0],
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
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
        let filho = layout.children().next().unwrap();

        match event {
            // Roda com passos: não passa para o filho; vira distância pendente.
            // Só quando o cursor está em cima e ninguém (um scrollable mais
            // interno) já tratou o evento.
            Event::Mouse(mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x, y },
            }) if cursor.is_over(layout.bounds()) && !shell.is_event_captured() => {
                let state = tree.state.downcast_mut::<State>();
                // Shift troca os eixos, como no scrollable do iced.
                let (dx, dy) = (*x * PIXELS_POR_LINHA, *y * PIXELS_POR_LINHA);
                state.resto = if state.shift {
                    Vector::new(state.resto.x + dy, state.resto.y + dx)
                } else {
                    Vector::new(state.resto.x + dx, state.resto.y + dy)
                };
                if state.ultimo.is_none() {
                    state.ultimo = Some(Instant::now());
                }
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let state = tree.state.downcast_mut::<State>();
                let pendente = state.resto.x != 0.0 || state.resto.y != 0.0;
                if pendente {
                    let dt = state
                        .ultimo
                        .map(|t| now.saturating_duration_since(t).as_secs_f32())
                        .unwrap_or(0.0)
                        // Quadro perdido (janela parada): não entrega tudo de uma vez.
                        .clamp(0.0, 0.05);
                    state.ultimo = Some(*now);

                    let fracao = 1.0 - (-dt / TAU).exp();
                    let mut passo = Vector::new(state.resto.x * fracao, state.resto.y * fracao);
                    if state.resto.x.abs() < RESTO_MINIMO {
                        passo.x = state.resto.x;
                    }
                    if state.resto.y.abs() < RESTO_MINIMO {
                        passo.y = state.resto.y;
                    }
                    state.resto = Vector::new(state.resto.x - passo.x, state.resto.y - passo.y);
                    if state.resto.x.abs() < RESTO_MINIMO && state.resto.y.abs() < RESTO_MINIMO {
                        state.resto = Vector::ZERO;
                    }
                    let continua = state.resto != Vector::ZERO;
                    if !continua {
                        state.ultimo = None;
                    }

                    // Entrega ao `scrollable` como se fosse touchpad. O cursor
                    // real vale: o filho só rola se o mouse ainda está em cima.
                    let sintetico = Event::Mouse(mouse::Event::WheelScrolled {
                        delta: mouse::ScrollDelta::Pixels {
                            x: passo.x,
                            y: passo.y,
                        },
                    });
                    // Num `Shell` à parte: o `scrollable` captura a roda, e a captura não pode
                    // valer para o `RedrawRequested` que segue. O `button` do iced ignora um
                    // evento capturado e, recém-montado, ficaria desenhado como desabilitado.
                    let mut mensagens = Vec::new();
                    let mut da_roda = Shell::new(&mut mensagens);
                    self.content.as_widget_mut().update(
                        &mut tree.children[0],
                        &sintetico,
                        filho,
                        cursor,
                        renderer,
                        clipboard,
                        &mut da_roda,
                        viewport,
                    );
                    if da_roda.is_layout_invalid() {
                        shell.invalidate_layout();
                    }
                    if da_roda.are_widgets_invalid() {
                        shell.invalidate_widgets();
                    }
                    shell.request_redraw_at(da_roda.redraw_request());
                    for m in mensagens {
                        shell.publish(m);
                    }
                    if continua {
                        shell.request_redraw();
                    }
                }
            }
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(m)) => {
                tree.state.downcast_mut::<State>().shift = m.shift();
            }
            _ => {}
        }

        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            filho,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        // Depois do filho, e só no quadro: a rolagem deste evento já valeu.
        if let (Some(fim), Event::Window(window::Event::RedrawRequested(_))) = (&self.fim, event) {
            let mut medir = Medir {
                horizontal: fim.horizontal,
                lido: None,
            };
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                filho,
                renderer,
                &mut medir,
            );
            if let Some((falta, conteudo)) = medir.lido {
                let state = tree.state.downcast_mut::<State>();
                if falta > fim.margem {
                    state.avisado = None;
                } else if state.avisado != Some(conteudo) {
                    state.avisado = Some(conteudo);
                    shell.publish(fim.mensagem.clone());
                }
            }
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
            layout.children().next().unwrap(),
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
            layout.children().next().unwrap(),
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
            layout.children().next().unwrap(),
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: Clone + 'a> From<SmoothScroll<'a, Message>>
    for Element<'a, Message, iced::Theme, iced::Renderer>
{
    fn from(w: SmoothScroll<'a, Message>) -> Self {
        Element::new(w)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use iced::Point;
    use iced::widget::scrollable;
    use iced_runtime::user_interface::{Cache, UserInterface};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Anota se cada quadro chegou capturado, que é o que faz um `button` ignorá-lo.
    struct Espia(Rc<RefCell<Vec<bool>>>);

    impl Widget<(), iced::Theme, iced::Renderer> for Espia {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(100.0), Length::Fixed(5000.0))
        }

        fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, _: &layout::Limits) -> layout::Node {
            layout::Node::new(Size::new(100.0, 5000.0))
        }

        fn update(
            &mut self,
            _: &mut Tree,
            event: &Event,
            _: Layout<'_>,
            _: mouse::Cursor,
            _: &iced::Renderer,
            _: &mut dyn Clipboard,
            shell: &mut Shell<'_, ()>,
            _: &Rectangle,
        ) {
            if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                self.0.borrow_mut().push(shell.is_event_captured());
            }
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
    fn rolar_nao_captura_o_quadro() {
        let mut renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
            iced::Font::DEFAULT,
            iced::Pixels(16.0),
        ));
        let vistos = Rc::new(RefCell::new(Vec::new()));
        let rolagem = Rc::new(RefCell::new(0.0));
        let anota = rolagem.clone();
        let espia: Element<'_, (), iced::Theme, iced::Renderer> =
            Element::new(Espia(vistos.clone()));
        let conteudo = scrollable(espia)
            .height(Length::Fill)
            .on_scroll(move |v| *anota.borrow_mut() = v.absolute_offset().y);
        let mut ui = UserInterface::build(
            Element::new(smooth_scroll(conteudo)),
            Size::new(200.0, 200.0),
            Cache::default(),
            &mut renderer,
        );
        let quadro = |ms| {
            let agora = Instant::now() + iced::time::Duration::from_millis(ms);
            Event::Window(window::Event::RedrawRequested(agora))
        };
        let roda = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: -3.0 },
        });
        let mut mensagens = Vec::new();
        let _ = ui.update(
            &[roda, quadro(20), quadro(40)],
            mouse::Cursor::Available(Point::new(50.0, 100.0)),
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            &mut mensagens,
        );
        assert_eq!(*vistos.borrow(), [false, false]);
        assert!(*rolagem.borrow() > 0.0, "a roda precisa ter rolado");
        assert!(!mensagens.is_empty(), "o `on_scroll` precisa chegar");
    }

    /// Um bloco de altura fixa, para o conteúdo ter o tamanho que o teste quer.
    fn bloco(altura: f32) -> Element<'static, &'static str, iced::Theme, iced::Renderer> {
        iced::widget::Space::new().width(100).height(altura).into()
    }

    /// Desenha um quadro de uma lista de `altura` numa janela de 200 px, depois de rolar `roda`
    /// px, e devolve o que o `on_end` publicou.
    fn quadro(cache: Cache, altura: f32, ha_mais: bool, roda: f32) -> (Cache, Vec<&'static str>) {
        let mut renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
            iced::Font::DEFAULT,
            iced::Pixels(16.0),
        ));
        let lista = smooth_scroll(scrollable(bloco(altura)).height(Length::Fill)).ao_fim(
            ha_mais.then_some(Fim {
                margem: 100.0,
                horizontal: false,
                mensagem: "mais",
            }),
        );
        let mut ui = UserInterface::build(
            Element::new(lista),
            Size::new(200.0, 200.0),
            cache,
            &mut renderer,
        );
        let mut mensagens = Vec::new();
        let _ = ui.update(
            &[
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -roda },
                }),
                Event::Window(window::Event::RedrawRequested(Instant::now())),
            ],
            mouse::Cursor::Available(Point::new(50.0, 100.0)),
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            &mut mensagens,
        );
        (ui.into_cache(), mensagens)
    }

    #[test]
    fn o_fim_avisa_uma_vez_por_chegada() {
        let (c, m) = quadro(Cache::default(), 1000.0, true, 0.0);
        assert!(m.is_empty(), "no topo, faltam 800 px");
        let (c, m) = quadro(c, 1000.0, true, 750.0);
        assert_eq!(m, ["mais"]);
        let (c, m) = quadro(c, 1000.0, true, 10.0);
        assert!(m.is_empty(), "continua no fim: já avisou");
        let (c, m) = quadro(c, 1000.0, true, -500.0);
        assert!(m.is_empty(), "afastou-se");
        let (_, m) = quadro(c, 1000.0, true, 500.0);
        assert_eq!(m, ["mais"], "voltou ao fim");
    }

    /// O caso que o `on_scroll` do iced não cobre.
    #[test]
    fn o_fim_avisa_quando_o_conteudo_nem_enche_a_janela() {
        let (c, m) = quadro(Cache::default(), 50.0, true, 0.0);
        assert_eq!(m, ["mais"]);
        let (c, m) = quadro(c, 50.0, true, 0.0);
        assert!(m.is_empty());
        let (c, m) = quadro(c, 120.0, true, 0.0);
        assert_eq!(m, ["mais"], "cresceu e ainda não basta");
        let (_, m) = quadro(c, 1000.0, true, 0.0);
        assert!(m.is_empty(), "agora sobra lista");
    }

    /// A página nova pode ocupar exatamente o lugar dos esqueletos: o tamanho não muda, e quem
    /// arma de novo é o `has_more`.
    #[test]
    fn o_fim_cala_sem_has_more_e_arma_de_novo_quando_ele_volta() {
        let (c, m) = quadro(Cache::default(), 1000.0, true, 800.0);
        assert_eq!(m, ["mais"]);
        let (c, m) = quadro(c, 1000.0, false, 0.0);
        assert!(m.is_empty());
        let (_, m) = quadro(c, 1000.0, true, 0.0);
        assert_eq!(m, ["mais"]);
    }
}
