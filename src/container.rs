//! `@container`: o componente responde ao **espaço que tem**, e não à janela.
//!
//! ```gss
//! .painel { container: true; width: 320; }
//! @container (max-width: 480) { .cartao { direction: column; } }
//! ```
//!
//! # A ordem
//!
//! A árvore é avaliada **antes** do layout, e o tamanho de um container só existe
//! **depois**. O ciclo fecha assim:
//!
//! 1. a avaliação acha o container pela propriedade `container: true` e dá a ele uma chave
//!    de contexto (`__cq.<instância>`). O nó de dentro cujo estilo depende de `@container`,
//!    ou que lê `@container.width`, **lê essa chave** — uma leitura rastreada como outra
//!    qualquer. Sem valor ainda, vale o tamanho da janela;
//! 2. o desenho embrulha o container num [`Sensor`], que mede no layout e só fala quando o
//!    tamanho cruza uma condição que alguma folha ou tela usa ([`Regras::cruzou`]);
//! 3. o motor grava a chave e reavalia. Como ela é uma dependência comum, só refaz a
//!    subárvore que a leu.
//!
//! # Oscilação
//!
//! Se é o conteúdo que define o tamanho do container, trocar o conteúdo troca o tamanho, que
//! troca o conteúdo. [`Containers::medido`] reconhece a volta (os mesmos dois tamanhos,
//! alternados, em menos de [`JANELA_DE_VOLTA`]) e para na segunda, com aviso.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, overlay, renderer};
use iced::time::{Duration, Instant};
use iced::{Element, Event, Length, Rectangle, Size, Vector};

use crate::stylesheet::{Breakpoint, MediaCondition};
use crate::widget::EngineMessage;

/// A chave com o tamanho que a **avaliação** usa, `"<largura> <altura>"`.
pub(crate) const PREFIXO: &str = "__cq.";
/// A chave com o último tamanho **medido**. Só difere da outra quando o motor parou uma
/// oscilação: é ela que o sensor compara, para não repetir um aviso já dado.
const PREFIXO_MEDIDO: &str = "__cq_medido.";

/// Duas voltas mais longas que isto são gente abrindo e fechando um painel.
const JANELA_DE_VOLTA: Duration = Duration::from_secs(1);

/// Quantos containers o motor lembra antes de esquecer os que saíram da tela.
const MAX_LEMBRADOS: usize = 1024;

pub(crate) type Tamanho = (f32, f32);

/// As condições de `@container` em uso (das folhas e das telas): o que faz um tamanho
/// importar. Uma só por motor, dividida entre os nós.
#[derive(Debug, Clone, Default)]
pub struct Regras {
    condicoes: Vec<MediaCondition>,
    breakpoints: Vec<Breakpoint>,
    /// Alguma tela lê `@container.width` sem comparar: qualquer mudança importa.
    crua: bool,
    /// Por onde os sensores deste motor entregam o que mediram.
    fila: Arc<Fila>,
}

type Fila = Mutex<Vec<(Arc<str>, Tamanho)>>;

impl PartialEq for Regras {
    fn eq(&self, o: &Self) -> bool {
        self.condicoes == o.condicoes && self.breakpoints == o.breakpoints && self.crua == o.crua
    }
}

impl Regras {
    /// Outras condições, entregando pela mesma fila.
    pub(crate) fn com(
        &self,
        condicoes: Vec<MediaCondition>,
        breakpoints: Vec<Breakpoint>,
        crua: bool,
    ) -> Self {
        Self {
            condicoes,
            breakpoints,
            crua,
            fila: Arc::clone(&self.fila),
        }
    }

    /// Ninguém usa `@container`: não há sensor, leitura nem custo.
    pub fn vazias(&self) -> bool {
        self.condicoes.is_empty() && !self.crua
    }

    /// Ir de `de` para `para` muda o resultado de alguma condição?
    fn cruzou(&self, de: Tamanho, para: Tamanho) -> bool {
        (self.crua && de != para)
            || self.condicoes.iter().any(|c| {
                c.matches_com_breakpoints(de.0, de.1, &self.breakpoints)
                    != c.matches_com_breakpoints(para.0, para.1, &self.breakpoints)
            })
    }

    /// O que os sensores mediram desde a última vez.
    pub(crate) fn recolhe(&self) -> Vec<(Arc<str>, Tamanho)> {
        std::mem::take(&mut *self.fila.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Entrega uma medida. `true` se a fila estava vazia, e cabe avisar o motor.
    fn entrega(&self, id: &Arc<str>, tamanho: Tamanho) -> bool {
        let mut fila = self.fila.lock().unwrap_or_else(|e| e.into_inner());
        fila.push((Arc::clone(id), tamanho));
        fila.len() == 1
    }
}

/// O que a avaliação deixa num nó `container: true` para o desenho pôr o [`Sensor`].
#[derive(Debug, Clone, PartialEq)]
pub struct Marca {
    /// A instância: o nó do template mais o item de cada `each` e o uso de cada componente.
    pub(crate) id: Arc<str>,
    pub(crate) regras: Arc<Regras>,
}

pub(crate) fn le_tamanho(texto: &str) -> Option<Tamanho> {
    let (l, a) = texto.split_once(' ')?;
    Some((l.parse().ok()?, a.parse().ok()?))
}

fn escreve_tamanho((l, a): Tamanho) -> String {
    format!("{l} {a}")
}

/// O último tamanho medido do container `id`.
fn medido_antes(ctx: &crate::ContextMap, id: &str) -> Option<Tamanho> {
    le_tamanho(ctx.get(&format!("{PREFIXO_MEDIDO}{id}"))?)
}

/// O que o motor sabe de cada container: as últimas medidas, para reconhecer a oscilação.
#[derive(Default)]
pub(crate) struct Containers {
    historico: HashMap<Arc<str>, Historico>,
}

#[derive(Default)]
struct Historico {
    medidas: Vec<(Instant, Tamanho)>,
    parado: bool,
    avisado: bool,
}

impl Containers {
    /// Grava em `ctx` o tamanho medido do container `id`. `true` se a avaliação precisa
    /// dele: `false` só quando ele está oscilando e a volta foi cortada.
    pub(crate) fn medido(
        &mut self,
        ctx: &mut crate::ContextMap,
        id: &Arc<str>,
        tamanho: Tamanho,
        agora: Instant,
    ) -> bool {
        let h = self.historico.entry(Arc::clone(id)).or_default();
        ctx.insert(format!("{PREFIXO_MEDIDO}{id}"), escreve_tamanho(tamanho));
        let recente = |de: Instant| agora.duration_since(de) < JANELA_DE_VOLTA;
        if h.parado {
            // Um tamanho novo, ou o mesmo muito depois: a causa é outra.
            let repetido = h.medidas.iter().any(|(t, m)| recente(*t) && *m == tamanho);
            if repetido {
                return false;
            }
            h.parado = false;
            h.medidas.clear();
        }
        h.medidas.push((agora, tamanho));
        if h.medidas.len() > 4 {
            h.medidas.remove(0);
        }
        if let [(inicio, a), (_, b), (_, c), (_, d)] = h.medidas[..]
            && a == c
            && b == d
            && a != b
            && recente(inicio)
        {
            h.parado = true;
            if !std::mem::replace(&mut h.avisado, true) {
                eprintln!(
                    "glacier-ui: um `container: true` está oscilando entre {}×{} e {}×{}: o \
                     tamanho dele depende do conteúdo, e o conteúdo muda com o tamanho. Dê a ele \
                     `width: fill` ou uma largura fixa. O motor parou na segunda volta",
                    a.0, a.1, b.0, b.1
                );
            }
            return false;
        }
        ctx.insert(format!("{PREFIXO}{id}"), escreve_tamanho(tamanho));
        true
    }

    /// Esquece os containers que não estão em `vivos`, se já há muitos.
    pub(crate) fn varre(
        &mut self,
        ctx: &mut crate::ContextMap,
        vivos: impl FnOnce() -> std::collections::HashSet<Arc<str>>,
    ) {
        if self.historico.len() <= MAX_LEMBRADOS {
            return;
        }
        let vivos = vivos();
        self.historico.retain(|id, _| {
            let vivo = vivos.contains(id);
            if !vivo {
                ctx.remove(&format!("{PREFIXO}{id}"));
                ctx.remove(&format!("{PREFIXO_MEDIDO}{id}"));
            }
            vivo
        });
    }
}

/// Repassa tudo ao filho; mede o tamanho dele e avisa o motor quando uma condição de
/// `@container` muda de resultado. Não tem estado próprio na árvore de widgets: o que já
/// foi dito está no contexto, e o widget é refeito a cada `view`.
pub(crate) struct Sensor<'a> {
    filho: Element<'a, EngineMessage>,
    marca: Marca,
    /// O tamanho que o motor já conhece.
    conhecido: Option<Tamanho>,
    avisou: bool,
}

impl<'a> Sensor<'a> {
    pub(crate) fn new(
        filho: Element<'a, EngineMessage>,
        marca: &Marca,
        ctx: &crate::ContextMap,
    ) -> Self {
        Self {
            filho,
            marca: marca.clone(),
            conhecido: medido_antes(ctx, &marca.id),
            avisou: false,
        }
    }

    /// Entrega `tamanho` se ele diz algo novo. `true` se cabe avisar o motor.
    fn mede(&mut self, tamanho: Size) -> bool {
        let t = (tamanho.width, tamanho.height);
        let novo = !self.avisou
            && self
                .conhecido
                .is_none_or(|c| self.marca.regras.cruzou(c, t));
        if !novo {
            return false;
        }
        self.avisou = true;
        self.marca.regras.entrega(&self.marca.id, t)
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Sensor<'_> {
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
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let no = self.filho.as_widget_mut().layout(tree, renderer, limits);
        // Sem janela não há evento para levar a mensagem: quem pediu o layout recolhe a fila.
        #[cfg(not(target_arch = "wasm32"))]
        if crate::medida::ativo() {
            self.mede(no.size());
        }
        no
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
        self.filho
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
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
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        // Todo quadro passa por aqui (`RedrawRequested`), já com o layout novo.
        if self.mede(layout.bounds().size()) {
            shell.publish(EngineMessage::Containers);
        }
        self.filho.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        self.filho
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, EngineMessage, iced::Theme, iced::Renderer>> {
        self.filho
            .as_widget_mut()
            .overlay(tree, layout, renderer, viewport, translation)
    }
}

impl<'a> From<Sensor<'a>> for Element<'a, EngineMessage> {
    fn from(w: Sensor<'a>) -> Self {
        Element::new(w)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ctx() -> crate::ContextMap {
        crate::ContextMap::default()
    }

    /// Os mesmos dois tamanhos, alternados e depressa: na quarta medida o motor para, e
    /// não volta a andar enquanto a causa for a mesma.
    #[test]
    fn a_oscilacao_para_na_segunda_volta() {
        let (mut c, mut ctx, id) = (Containers::default(), ctx(), Arc::<str>::from("a"));
        let t0 = Instant::now();
        let passo = |n: u64| t0 + Duration::from_millis(16 * n);
        let (a, b) = ((300.0, 40.0), (600.0, 40.0));
        assert!(c.medido(&mut ctx, &id, a, passo(0)));
        assert!(c.medido(&mut ctx, &id, b, passo(1)));
        assert!(c.medido(&mut ctx, &id, a, passo(2)));
        assert!(!c.medido(&mut ctx, &id, b, passo(3)));
        assert!(!c.medido(&mut ctx, &id, a, passo(4)));
        assert_eq!(ctx.get("__cq.a").map(String::as_str), Some("300 40"));
        // Um tamanho que não é nenhum dos dois é outra história.
        assert!(c.medido(&mut ctx, &id, (900.0, 40.0), passo(5)));
        assert_eq!(ctx.get("__cq.a").map(String::as_str), Some("900 40"));
    }

    /// Abrir e fechar um painel devagar repete os mesmos dois tamanhos e não é oscilação.
    #[test]
    fn abrir_e_fechar_devagar_nao_e_oscilacao() {
        let (mut c, mut ctx, id) = (Containers::default(), ctx(), Arc::<str>::from("a"));
        let t0 = Instant::now();
        for n in 0..8 {
            let t = if n % 2 == 0 {
                (300.0, 40.0)
            } else {
                (600.0, 40.0)
            };
            assert!(c.medido(&mut ctx, &id, t, t0 + Duration::from_millis(600 * n)));
        }
    }
}
