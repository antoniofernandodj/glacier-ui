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
//! # O dedo
//!
//! O `scrollable` do iced só rola se ninguém dentro dele capturou o aperto, e um botão ou um
//! cartão clicável sempre captura: numa lista deles, arrastar abria o item em vez de rolar.
//! Aqui o aperto fica retido até se saber o que o gesto é (ver [`Dedo`]): se o dedo anda no
//! sentido da rolagem, a lista rola e o filho nem sabe do toque; se solta sem andar, o filho
//! recebe o aperto e o soltar de uma vez. Quem arrasta de verdade (um `slider`, uma alça) ganha
//! o gesto no outro sentido, ou depois de segurar por [`SEGURAR`].
//!
//! É daqui também que sai o `on_end` do `scrollable` (ver [`Fim`]): o `on_scroll` do iced se
//! cala quando o conteúdo cabe na janela, que é quando uma lista mais precisa pedir o resto.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::Operation;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay};
use iced::time::{Duration, Instant};
use iced::widget::scrollable;
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse, touch, window};
use std::collections::VecDeque;

use crate::toque::{FOLGA, cede_a_rolagem, cedeu};

/// Pixels por "linha" da roda — o mesmo valor do `scrollable` do iced, para a
/// distância total por clique não mudar, só ficar fluida.
const PIXELS_POR_LINHA: f32 = 60.0;

/// Constante de tempo do decaimento, em segundos: em ~3τ (~0,1 s) já foi
/// entregue 95% do clique.
const TAU: f32 = 0.035;

/// O decaimento do embalo do dedo, em segundos: bem mais longo que o da roda.
const TAU_DO_EMBALO: f32 = 0.325;

/// Quanto o dedo fica parado até o aperto ser entregue ao filho, para uma alça de arrasto
/// poder ser pega dentro de uma lista.
const SEGURAR: Duration = Duration::from_millis(400);

/// A velocidade do embalo vem do que o dedo andou nesta janela de tempo.
const JANELA_DA_VELOCIDADE: Duration = Duration::from_millis(100);

/// Em px/s: abaixo do mínimo, soltar não embala.
const VELOCIDADE_MINIMA: f32 = 50.0;
const VELOCIDADE_MAXIMA: f32 = 8000.0;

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
    /// Em que eixos (x, y) o dedo rola.
    eixos: (bool, bool),
    /// O `follow_end`: enquanto a rolagem está no fim, ela acompanha o conteúdo que cresce.
    segue: bool,
}

/// A menos disto do fim (px), a rolagem conta como no fim. É menor que um passo da roda, para um
/// clique para cima já soltar.
const COLADO: f32 = 8.0;

/// Leva o `scrollable` de dentro ao fim, sem descer aos aninhados.
struct IrAoFim {
    horizontal: bool,
    feito: bool,
}

impl Operation for IrAoFim {
    fn traverse(&mut self, _: &mut dyn FnMut(&mut dyn Operation)) {}

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        _area: Rectangle,
        _conteudo: Rectangle,
        _rolado: Vector,
        state: &mut dyn iced::advanced::widget::operation::Scrollable,
    ) {
        if !self.feito {
            self.feito = true;
            state.snap_to(scrollable::RelativeOffset {
                x: self.horizontal.then_some(1.0),
                y: (!self.horizontal).then_some(1.0),
            });
        }
    }
}

impl<Message> SmoothScroll<'_, Message> {
    pub(crate) fn no_sentido(mut self, dir: scrollable::Direction) -> Self {
        self.eixos = match dir {
            scrollable::Direction::Vertical(_) => (false, true),
            scrollable::Direction::Horizontal(_) => (true, false),
            scrollable::Direction::Both { .. } => (true, true),
        };
        self
    }

    /// Ver [`SmoothScroll::segue`]. Chame depois de [`Self::no_sentido`].
    pub(crate) fn segue_o_fim(mut self, segue: bool) -> Self {
        self.segue = segue;
        self
    }

    /// O eixo que o `follow_end` olha: o vertical, a não ser que só o horizontal role.
    fn horizontal(&self) -> bool {
        self.eixos == (true, false)
    }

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
        eixos: (false, true),
        segue: false,
    }
}

/// Em que pé está o gesto do dedo.
#[derive(Clone, Copy, PartialEq)]
enum Fase {
    /// Ainda pode ser um toque ou uma rolagem. `entregue`: o filho já recebeu o aperto.
    Espera { entregue: bool },
    /// A lista acompanha o dedo; o filho não o vê.
    Rolando,
    /// O filho ficou com o gesto.
    DoFilho,
    /// O toque só parou o embalo.
    Parou,
}

struct Dedo {
    id: touch::Finger,
    fase: Fase,
    /// Onde encostou, na posição do evento, que não desconta a rolagem de um ancestral.
    inicio: Point,
    ultima: Point,
    desde: Instant,
    /// As últimas posições, para a velocidade ao soltar.
    rastro: VecDeque<(Instant, Point)>,
}

impl Dedo {
    fn anota(&mut self, agora: Instant, onde: Point) {
        self.ultima = onde;
        self.rastro.push_back((agora, onde));
        // Fica uma posição de antes da janela: num aparelho lento, o quadro anterior já é velho.
        while self
            .rastro
            .get(1)
            .is_some_and(|(t, _)| agora.duration_since(*t) > JANELA_DA_VELOCIDADE)
        {
            self.rastro.pop_front();
        }
    }

    /// Em px/s, na janela que acaba em `agora`. Um dedo que parou antes de soltar não embala.
    fn velocidade(&mut self, agora: Instant) -> Vector {
        let ultima = self.ultima;
        self.anota(agora, ultima);
        let Some((t, onde)) = self.rastro.front() else {
            return Vector::ZERO;
        };
        let dt = agora.duration_since(*t).as_secs_f32();
        if dt < 0.008 {
            return Vector::ZERO;
        }
        let eixo = |andou: f32| {
            let v = andou / dt;
            if v.abs() < VELOCIDADE_MINIMA {
                0.0
            } else {
                v.clamp(-VELOCIDADE_MAXIMA, VELOCIDADE_MAXIMA)
            }
        };
        Vector::new(eixo(ultima.x - onde.x), eixo(ultima.y - onde.y))
    }
}

#[derive(Default)]
struct State {
    /// Distância ainda por entregar ao filho, nos dois eixos (px, no sinal de
    /// `ScrollDelta::Pixels`).
    resto: Vector,
    /// Instante do último quadro processado, para medir o `dt`.
    ultimo: Option<Instant>,
    /// O que falta é o embalo do dedo, e não a roda: decai mais devagar.
    embalo: bool,
    dedo: Option<Dedo>,
    /// Onde o dedo encostou. As entregas ao filho usam este ponto: ao rolar, o dedo pode sair
    /// da lista, e depois de soltar não há cursor.
    ponto: Point,
    /// O último gesto foi uma rolagem: o ponteiro que sobrou dela não acende `:hover` nenhum.
    sem_ponteiro: bool,
    /// Shift está segurado (visto por `ModifiersChanged`).
    shift: bool,
    /// O tamanho do conteúdo quando o [`Fim`] avisou; `None` é armado.
    avisado: Option<f32>,
    /// O usuário se afastou do fim: o `follow_end` espera ele voltar.
    solto: bool,
}

impl State {
    fn ponteiro(&self, cursor: mouse::Cursor) -> mouse::Cursor {
        if self.sem_ponteiro {
            mouse::Cursor::Unavailable
        } else {
            cursor
        }
    }
}

impl<Message> SmoothScroll<'_, Message> {
    /// Entrega um evento ao filho num `Shell` à parte e devolve se ele o capturou. A captura não
    /// passa para `shell`: quem chama decide.
    #[allow(clippy::too_many_arguments)]
    fn entrega(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> bool {
        let mut mensagens = Vec::new();
        let mut parte = Shell::new(&mut mensagens);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut parte,
            viewport,
        );
        let capturado = parte.is_event_captured();
        if parte.is_layout_invalid() {
            shell.invalidate_layout();
        }
        if parte.are_widgets_invalid() {
            shell.invalidate_widgets();
        }
        shell.request_redraw_at(parte.redraw_request());
        for m in mensagens {
            shell.publish(m);
        }
        capturado
    }

    /// O gesto do dedo. Devolve `false` se o evento não é dele e segue o caminho comum.
    #[allow(clippy::too_many_arguments)]
    fn do_dedo(
        &mut self,
        tree: &mut Tree,
        event: &touch::Event,
        layout: Layout<'_>,
        filho: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> bool {
        let agora = Instant::now();
        let state = tree.state.downcast_mut::<State>();

        if let touch::Event::FingerPressed { id, position } = *event {
            if state.dedo.is_some() {
                // Um segundo dedo não muda o gesto do primeiro.
                return true;
            }
            state.sem_ponteiro = false;
            let Some(ponto) = cursor
                .position_over(layout.bounds())
                .filter(|_| !shell.is_event_captured())
            else {
                return false;
            };
            // Encostar no meio do embalo só o para, sem tocar no que passava.
            let andava = state.embalo && state.resto != Vector::ZERO;
            state.resto = Vector::ZERO;
            state.ultimo = None;
            state.embalo = false;
            state.ponto = ponto;
            let mut dedo = Dedo {
                id,
                fase: if andava {
                    Fase::Parou
                } else {
                    Fase::Espera { entregue: false }
                },
                inicio: position,
                ultima: position,
                desde: agora,
                rastro: VecDeque::new(),
            };
            dedo.anota(agora, position);
            state.dedo = Some(dedo);
            // Um `scrollable` em volta pode ficar com o gesto.
            cede_a_rolagem();
            shell.capture_event();
            shell.request_redraw_at(window::RedrawRequest::At(agora + SEGURAR));
            return true;
        }

        let (touch::Event::FingerMoved { id, position }
        | touch::Event::FingerLifted { id, position }
        | touch::Event::FingerLost { id, position }) = *event
        else {
            return false;
        };
        let Some(dedo) = state.dedo.as_mut().filter(|d| d.id == id) else {
            return false;
        };
        let ponto = mouse::Cursor::Available(state.ponto);
        let aperto = Event::Touch(touch::Event::FingerPressed {
            id,
            position: dedo.inicio,
        });
        let evento = Event::Touch(*event);

        // O chamador entrega o evento ao filho, com a captura dele.
        if dedo.fase == Fase::DoFilho {
            if !matches!(event, touch::Event::FingerMoved { .. }) {
                state.dedo = None;
            }
            return false;
        }

        match event {
            touch::Event::FingerMoved { .. } => {
                let anterior = dedo.ultima;
                dedo.anota(agora, position);
                let andou = position - dedo.inicio;
                let no_eixo = (self.eixos.0 && andou.x.abs() > FOLGA)
                    || (self.eixos.1 && andou.y.abs() > FOLGA);

                match dedo.fase {
                    Fase::Espera { .. } | Fase::Parou if no_eixo => {
                        let entregue = dedo.fase == Fase::Espera { entregue: true };
                        dedo.fase = Fase::Rolando;
                        state.sem_ponteiro = true;
                        if entregue {
                            let perdido = Event::Touch(touch::Event::FingerLost { id, position });
                            self.entrega(
                                tree, &perdido, filho, ponto, renderer, clipboard, shell, viewport,
                            );
                        }
                        // Num quadro lento, o primeiro movimento já vem grande: só a folga fica.
                        let sem_folga = |v: f32| v - v.clamp(-FOLGA, FOLGA);
                        let passo = Vector::new(sem_folga(andou.x), sem_folga(andou.y));
                        self.rola(
                            tree, passo, filho, ponto, renderer, clipboard, shell, viewport,
                        );
                    }
                    Fase::Espera { entregue }
                        if entregue || andou.x.abs().max(andou.y.abs()) > FOLGA =>
                    {
                        // Andou no sentido em que a lista não rola: pode ser de um `slider`.
                        let mut e_do_filho = false;
                        if !entregue {
                            dedo.fase = Fase::Espera { entregue: true };
                            cedeu();
                            e_do_filho = self.entrega(
                                tree, &aperto, filho, ponto, renderer, clipboard, shell, viewport,
                            ) && !cedeu();
                        }
                        cedeu();
                        e_do_filho |= self.entrega(
                            tree, &evento, filho, cursor, renderer, clipboard, shell, viewport,
                        ) && !cedeu();
                        if e_do_filho {
                            let state = tree.state.downcast_mut::<State>();
                            if let Some(dedo) = state.dedo.as_mut() {
                                dedo.fase = Fase::DoFilho;
                            }
                        } else {
                            // Para o `scrollable` em volta: este gesto ainda não é de ninguém.
                            cede_a_rolagem();
                        }
                    }
                    Fase::Rolando => {
                        let passo = position - anterior;
                        self.rola(
                            tree, passo, filho, ponto, renderer, clipboard, shell, viewport,
                        );
                    }
                    _ => cede_a_rolagem(),
                }
            }
            touch::Event::FingerLifted { .. } => {
                // O último trecho pode chegar só com o soltar.
                let passo = position - dedo.ultima;
                dedo.ultima = position;
                let velocidade = dedo.velocidade(agora);
                let fase = dedo.fase;
                state.dedo = None;
                match fase {
                    Fase::Espera { entregue } => {
                        if !entregue {
                            self.entrega(
                                tree, &aperto, filho, ponto, renderer, clipboard, shell, viewport,
                            );
                        }
                        self.entrega(
                            tree, &evento, filho, cursor, renderer, clipboard, shell, viewport,
                        );
                        cedeu();
                    }
                    Fase::Rolando => {
                        let eixo = |on: bool, v: f32| if on { v * TAU_DO_EMBALO } else { 0.0 };
                        state.resto = Vector::new(
                            eixo(self.eixos.0, velocidade.x),
                            eixo(self.eixos.1, velocidade.y),
                        );
                        if state.resto != Vector::ZERO {
                            state.embalo = true;
                            state.ultimo = Some(agora);
                            shell.request_redraw();
                        }
                        if passo != Vector::ZERO {
                            self.rola(
                                tree, passo, filho, ponto, renderer, clipboard, shell, viewport,
                            );
                        }
                    }
                    Fase::Parou | Fase::DoFilho => {}
                }
            }
            _ => {
                let entregue = dedo.fase == Fase::Espera { entregue: true };
                state.dedo = None;
                if entregue {
                    self.entrega(
                        tree, &evento, filho, cursor, renderer, clipboard, shell, viewport,
                    );
                }
            }
        }
        shell.capture_event();
        true
    }

    /// Rola o filho `passo` px, no sentido do dedo, como se fosse um touchpad.
    #[allow(clippy::too_many_arguments)]
    fn rola(
        &mut self,
        tree: &mut Tree,
        passo: Vector,
        filho: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let eixo = |on: bool, v: f32| if on { v } else { 0.0 };
        let sintetico = Event::Mouse(mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels {
                x: eixo(self.eixos.0, passo.x),
                y: eixo(self.eixos.1, passo.y),
            },
        });
        self.entrega(
            tree, &sintetico, filho, cursor, renderer, clipboard, shell, viewport,
        );
    }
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
        if !self.segue {
            tree.state.downcast_mut::<State>().solto = false;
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
        // No layout, e não no quadro seguinte: o texto novo já é desenhado no lugar.
        if self.segue && !tree.state.downcast_ref::<State>().solto {
            let mut ir = IrAoFim {
                horizontal: self.horizontal(),
                feito: false,
            };
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                Layout::new(&child),
                renderer,
                &mut ir,
            );
        }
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

        // O mouse voltou: o ponteiro é dele.
        if let Event::Mouse(m) = event
            && !matches!(m, mouse::Event::WheelScrolled { .. })
        {
            tree.state.downcast_mut::<State>().sem_ponteiro = false;
        }

        match event {
            Event::Touch(toque) => {
                if self.do_dedo(
                    tree, toque, layout, filho, cursor, renderer, clipboard, shell, viewport,
                ) {
                    return;
                }
            }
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
                if state.ultimo.is_none() || state.embalo {
                    state.ultimo = Some(Instant::now());
                }
                state.embalo = false;
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let state = tree.state.downcast_mut::<State>();
                // Segurou sem andar: o filho recebe o aperto, e uma alça de arrasto o pega.
                if let Some(dedo) = &mut state.dedo
                    && dedo.fase == (Fase::Espera { entregue: false })
                {
                    if now.saturating_duration_since(dedo.desde) >= SEGURAR {
                        dedo.fase = Fase::Espera { entregue: true };
                        let ponto = mouse::Cursor::Available(state.ponto);
                        let aperto = Event::Touch(touch::Event::FingerPressed {
                            id: dedo.id,
                            position: dedo.inicio,
                        });
                        cedeu();
                        let e_do_filho = self.entrega(
                            tree, &aperto, filho, ponto, renderer, clipboard, shell, viewport,
                        ) && !cedeu();
                        let state = tree.state.downcast_mut::<State>();
                        if e_do_filho && let Some(dedo) = &mut state.dedo {
                            dedo.fase = Fase::DoFilho;
                        }
                    } else {
                        shell.request_redraw_at(window::RedrawRequest::At(dedo.desde + SEGURAR));
                    }
                }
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

                    let tau = if state.embalo { TAU_DO_EMBALO } else { TAU };
                    let fracao = 1.0 - (-dt / tau).exp();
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
                    // O embalo segue sem o dedo na tela.
                    let onde = if state.embalo {
                        mouse::Cursor::Available(state.ponto)
                    } else {
                        cursor
                    };
                    if !continua {
                        state.ultimo = None;
                        state.embalo = false;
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
                    self.entrega(
                        tree, &sintetico, filho, onde, renderer, clipboard, shell, viewport,
                    );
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

        let ponteiro = tree.state.downcast_ref::<State>().ponteiro(cursor);
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            filho,
            ponteiro,
            renderer,
            clipboard,
            shell,
            viewport,
        );

        // Depois do filho: o que este evento rolou já conta.
        if self.segue {
            let mut medir = Medir {
                horizontal: self.horizontal(),
                lido: None,
            };
            self.content.as_widget_mut().operate(
                &mut tree.children[0],
                filho,
                renderer,
                &mut medir,
            );
            if let Some((falta, _)) = medir.lido {
                tree.state.downcast_mut::<State>().solto = falta > COLADO;
            }
        }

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
            tree.state.downcast_ref::<State>().ponteiro(cursor),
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
            tree.state.downcast_ref::<State>().ponteiro(cursor),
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

    /// O `follow_end`: acompanha o que cresce, solta quando o usuário sobe e volta a acompanhar
    /// quando ele desce de novo.
    #[test]
    fn o_follow_end_acompanha_ate_o_usuario_subir() {
        // Um quadro: devolve quanto falta para o fim depois de rolar `roda` px.
        fn passo(cache: Cache, altura: f32, roda: f32) -> (Cache, f32) {
            let mut renderer = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
                iced::Font::DEFAULT,
                iced::Pixels(16.0),
            ));
            let lista =
                smooth_scroll(scrollable(bloco(altura)).height(Length::Fill)).segue_o_fim(true);
            let mut ui = UserInterface::build(
                Element::new(lista),
                Size::new(200.0, 200.0),
                cache,
                &mut renderer,
            );
            let mut mensagens = Vec::new();
            let _ = ui.update(
                &[Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Pixels { x: 0.0, y: -roda },
                })],
                mouse::Cursor::Available(Point::new(50.0, 100.0)),
                &mut renderer,
                &mut iced::advanced::clipboard::Null,
                &mut mensagens,
            );
            let mut medir = Medir {
                horizontal: false,
                lido: None,
            };
            ui.operate(&renderer, &mut medir);
            (ui.into_cache(), medir.lido.unwrap().0)
        }
        let (c, falta) = passo(Cache::default(), 1000.0, 0.0);
        assert_eq!(falta, 0.0, "abre no fim");
        let (c, falta) = passo(c, 1400.0, 0.0);
        assert_eq!(falta, 0.0, "cresceu e acompanhou");
        let (c, falta) = passo(c, 1400.0, -300.0);
        assert_eq!(falta, 300.0, "o usuário subiu");
        let (c, falta) = passo(c, 1600.0, 0.0);
        assert_eq!(falta, 500.0, "cresceu sem mexer em quem lê acima");
        let (c, falta) = passo(c, 1600.0, 500.0);
        assert_eq!(falta, 0.0, "voltou ao fim");
        let (_, falta) = passo(c, 2000.0, 0.0);
        assert_eq!(falta, 0.0, "e volta a acompanhar");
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

/// O gesto do dedo, de ponta a ponta: a lista, o cartão clicável e o que arrasta.
#[cfg(test)]
mod testes_do_dedo {
    use super::*;
    use crate::toque::Toque;
    use iced::widget::{Space, button, column, container, slider};
    use iced_runtime::user_interface::{Cache, UserInterface};
    use std::cell::RefCell;
    use std::rc::Rc;

    type El = Element<'static, String, iced::Theme, iced::Renderer>;

    fn cartao(nome: &'static str) -> El {
        Toque {
            content: container(Space::new().width(100).height(100)).into(),
            ao_apertar: nome.to_string(),
            ao_apertar_duas_vezes: None,
        }
        .into()
    }

    /// Uma janela de 200x200 com uma lista de 1000 px, e quanto ela rolou.
    struct Tela {
        topo: fn() -> El,
        cache: Option<Cache>,
        rolou: Rc<RefCell<f32>>,
        renderer: iced::Renderer,
    }

    impl Tela {
        fn nova(topo: fn() -> El) -> Self {
            Self {
                topo,
                cache: Some(Cache::default()),
                rolou: Rc::new(RefCell::new(0.0)),
                renderer: iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
                    iced::Font::DEFAULT,
                    iced::Pixels(16.0),
                )),
            }
        }

        /// Entrega um evento, com o ponteiro onde o dedo está, e devolve as mensagens.
        fn evento(&mut self, evento: Event, x: f32, y: f32) -> Vec<String> {
            let anota = self.rolou.clone();
            let lista = scrollable(column![
                (self.topo)(),
                cartao("segundo"),
                Space::new().height(800)
            ])
            .height(Length::Fill)
            .on_scroll(move |v| {
                *anota.borrow_mut() = v.absolute_offset().y;
                String::new()
            });
            let mut ui = UserInterface::build(
                Element::new(smooth_scroll(lista)),
                Size::new(200.0, 200.0),
                self.cache.take().unwrap(),
                &mut self.renderer,
            );
            let mut mensagens = Vec::new();
            let _ = ui.update(
                &[evento],
                mouse::Cursor::Available(Point::new(x, y)),
                &mut self.renderer,
                &mut iced::advanced::clipboard::Null,
                &mut mensagens,
            );
            self.cache = Some(ui.into_cache());
            mensagens.retain(|m| !m.is_empty());
            mensagens
        }

        fn aperta(&mut self, x: f32, y: f32) -> Vec<String> {
            let (id, position) = (touch::Finger(1), Point::new(x, y));
            self.evento(
                Event::Touch(touch::Event::FingerPressed { id, position }),
                x,
                y,
            )
        }

        fn move_para(&mut self, x: f32, y: f32) -> Vec<String> {
            let (id, position) = (touch::Finger(1), Point::new(x, y));
            self.evento(
                Event::Touch(touch::Event::FingerMoved { id, position }),
                x,
                y,
            )
        }

        fn solta(&mut self, x: f32, y: f32) -> Vec<String> {
            let (id, position) = (touch::Finger(1), Point::new(x, y));
            self.evento(
                Event::Touch(touch::Event::FingerLifted { id, position }),
                x,
                y,
            )
        }

        fn quadro(&mut self, daqui_a: u64, x: f32, y: f32) -> Vec<String> {
            let agora = Instant::now() + Duration::from_millis(daqui_a);
            self.evento(Event::Window(window::Event::RedrawRequested(agora)), x, y)
        }

        fn rolou(&self) -> f32 {
            *self.rolou.borrow()
        }
    }

    #[test]
    fn tocar_abre_ao_soltar() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        assert!(t.aperta(50.0, 50.0).is_empty(), "encostar não abre");
        assert!(t.move_para(53.0, 52.0).is_empty(), "o tremor do dedo");
        assert_eq!(t.solta(53.0, 52.0), ["primeiro"]);
        assert_eq!(t.rolou(), 0.0);
    }

    #[test]
    fn arrastar_rola_e_nao_abre() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        t.aperta(50.0, 150.0);
        t.move_para(50.0, 135.0);
        assert_eq!(t.rolou(), 7.0, "só a folga se perde");
        t.move_para(50.0, 95.0);
        assert_eq!(t.rolou(), 47.0, "a lista acompanha o dedo");
        assert!(t.move_para(50.0, 75.0).is_empty());
        assert_eq!(t.rolou(), 67.0);
        assert!(t.solta(50.0, 70.0).is_empty(), "rolar não abre o cartão");
        assert_eq!(t.rolou(), 72.0, "nem o trecho que veio com o soltar");
    }

    #[test]
    fn segurar_e_depois_arrastar_tambem_rola() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        t.aperta(50.0, 150.0);
        assert!(t.quadro(500, 50.0, 150.0).is_empty(), "segurar não abre");
        t.move_para(50.0, 135.0);
        t.move_para(50.0, 95.0);
        assert_eq!(t.rolou(), 47.0);
        assert!(t.solta(50.0, 95.0).is_empty());
    }

    #[test]
    fn segurar_e_soltar_abre() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        t.aperta(50.0, 50.0);
        t.quadro(500, 50.0, 50.0);
        assert_eq!(t.solta(50.0, 50.0), ["primeiro"]);
    }

    #[test]
    fn o_botao_segue_a_mesma_regra() {
        fn botao() -> El {
            crate::focus_button::FocusButton::new(
                button(Space::new().width(80).height(80))
                    .on_press("botao".to_string())
                    .into(),
                Some("botao".to_string()),
            )
            .into()
        }
        let mut t = Tela::nova(botao);
        t.aperta(50.0, 50.0);
        assert_eq!(t.solta(50.0, 50.0), ["botao"]);
        // Com e sem segurar antes.
        for espera in [0, 500] {
            let mut t = Tela::nova(botao);
            t.aperta(50.0, 80.0);
            t.quadro(espera, 50.0, 80.0);
            t.move_para(50.0, 65.0);
            t.move_para(50.0, 45.0);
            assert_eq!(t.rolou(), 27.0, "espera de {espera} ms");
            assert!(t.solta(50.0, 45.0).is_empty());
        }
    }

    #[test]
    fn o_slider_fica_com_o_arrasto_horizontal() {
        fn barra() -> El {
            container(slider(0.0..=100.0, 0.0, |v: f32| format!("{v:.0}")).width(200))
                .height(100)
                .into()
        }
        let mut t = Tela::nova(barra);
        t.aperta(20.0, 8.0);
        let m = t.move_para(100.0, 8.0);
        assert!(!m.is_empty(), "o slider acompanha o dedo");
        assert!(!t.move_para(150.0, 60.0).is_empty(), "e não o perde mais");
        assert_eq!(t.rolou(), 0.0);
    }

    #[test]
    fn soltar_em_movimento_embala_e_encostar_para() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        t.aperta(50.0, 190.0);
        for y in [175.0, 150.0, 125.0, 100.0] {
            std::thread::sleep(Duration::from_millis(12));
            t.move_para(50.0, y);
        }
        t.solta(50.0, 100.0);
        let ao_soltar = t.rolou();
        t.quadro(30, 50.0, 100.0);
        t.quadro(60, 50.0, 100.0);
        let no_embalo = t.rolou();
        assert!(no_embalo > ao_soltar, "{no_embalo} > {ao_soltar}");
        t.aperta(50.0, 20.0);
        assert!(t.solta(50.0, 20.0).is_empty(), "encostar só para o embalo");
        t.quadro(90, 50.0, 20.0);
        assert_eq!(t.rolou(), no_embalo);
    }

    #[test]
    fn embala_mesmo_com_quadros_lentos_e_nao_se_o_dedo_parou() {
        for (parado, embala) in [(0, true), (250, false)] {
            let mut t = Tela::nova(|| cartao("primeiro"));
            t.aperta(50.0, 190.0);
            for y in [150.0, 100.0, 50.0] {
                std::thread::sleep(Duration::from_millis(120));
                t.move_para(50.0, y);
            }
            // O último quadro do dedo é o do soltar, no mesmo lugar.
            std::thread::sleep(Duration::from_millis(parado));
            t.solta(50.0, 50.0);
            let ao_soltar = t.rolou();
            t.quadro(40, 50.0, 50.0);
            t.quadro(80, 50.0, 50.0);
            assert_eq!(t.rolou() > ao_soltar, embala, "parado por {parado} ms");
        }
    }

    #[test]
    fn o_dedo_perdido_nao_abre_nada() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        t.aperta(50.0, 50.0);
        let (id, position) = (touch::Finger(1), Point::new(50.0, 50.0));
        let perdido = Event::Touch(touch::Event::FingerLost { id, position });
        assert!(t.evento(perdido, 50.0, 50.0).is_empty());
        assert!(t.solta(50.0, 50.0).is_empty());
    }

    #[test]
    fn com_o_mouse_nada_muda() {
        let mut t = Tela::nova(|| cartao("primeiro"));
        let aperto = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        assert_eq!(t.evento(aperto, 50.0, 50.0), ["primeiro"]);
    }
}
