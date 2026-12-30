//! `subtitlesample`: uma frase desenhada com o estilo da legenda, para o painel que o ajusta. O
//! filme usa outro desenhista (a libass): as proporções são as mesmas, e as letras, parecidas.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget};
use iced::advanced::{Renderer as _, mouse, renderer, text};
use iced::{Color, Element, Font, Length, Pixels, Point, Rectangle, Size, Vector};

use super::EstiloDaLegenda;
use crate::widget::EngineMessage;

pub(crate) struct Amostra {
    pub frase: String,
    pub estilo: EstiloDaLegenda,
    pub fonte: Font,
    pub fundo: Color,
    pub largura: Length,
    pub altura: Length,
}

/// O tamanho da letra em `size = 1`.
const LETRA: f32 = 20.0;
/// A letra do filme tem 44 pontos: o contorno encolhe na mesma proporção.
const ESCALA: f32 = LETRA / 44.0;
const MARGEM: f32 = 8.0;

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Amostra {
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

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::text::{Paragraph as _, Renderer as _};
        let area = layout.bounds();
        let Some(visivel) = area.intersection(viewport) else {
            return;
        };
        let cor = |[r, g, b, a]: [u8; 4]| Color::from_rgba8(r, g, b, f32::from(a) / 255.0);
        let e = &self.estilo;
        let quad = |renderer: &mut iced::Renderer, bounds, cor: Color| {
            let q = renderer::Quad {
                bounds,
                ..Default::default()
            };
            renderer.fill_quad(q, cor);
        };
        let fala = || text::Text {
            content: self.frase.clone(),
            bounds: Size::new((area.width - 2.0 * MARGEM).max(1.0), area.height),
            size: Pixels(LETRA * e.tamanho as f32),
            line_height: text::LineHeight::default(),
            font: self.fonte,
            align_x: text::Alignment::Center,
            align_y: iced::alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::Word,
        };
        let medida = {
            let t = fala();
            <iced::Renderer as text::Renderer>::Paragraph::with_text(text::Text {
                content: t.content.as_str(),
                bounds: t.bounds,
                size: t.size,
                line_height: t.line_height,
                font: t.font,
                align_x: t.align_x,
                align_y: t.align_y,
                shaping: t.shaping,
                wrapping: t.wrapping,
            })
            .min_bounds()
        };
        let livre = (area.height - medida.height - 2.0 * MARGEM).max(0.0);
        let alto = area.y + MARGEM + livre * (e.posicao as f32 / 100.0);
        let centro = area.center_x();
        renderer.with_layer(visivel, |renderer| {
            quad(renderer, area, self.fundo);
            if e.fundo[3] > 0 {
                let caixa = Rectangle {
                    x: centro - medida.width / 2.0 - 4.0,
                    y: alto,
                    width: medida.width + 8.0,
                    height: medida.height,
                };
                quad(renderer, caixa, cor(e.fundo));
            }
        });
        // O contorno é a mesma fala, deslocada para os lados, e as letras vêm por cima.
        renderer.with_layer(visivel, |renderer| {
            let raio = e.contorno as f32 * ESCALA * e.tamanho as f32;
            if raio > 0.0 {
                for i in 0..12u8 {
                    let v = f32::from(i) * std::f32::consts::TAU / 12.0;
                    let ponto = Point::new(centro, alto) + Vector::new(v.cos(), v.sin()) * raio;
                    renderer.fill_text(fala(), ponto, cor(e.cor_do_contorno), visivel);
                }
            }
        });
        renderer.with_layer(visivel, |renderer| {
            renderer.fill_text(fala(), Point::new(centro, alto), cor(e.cor), visivel);
        });
    }
}

impl<'a> From<Amostra> for Element<'a, EngineMessage> {
    fn from(w: Amostra) -> Self {
        Element::new(w)
    }
}
