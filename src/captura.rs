//! Desenha uma tela **sem janela**, com o renderizador de software, e devolve os
//! pixels. Irmão do [`crate::medida`], que para no layout.
//!
//! As cores vêm do mesmo caminho do app (`.gss`, tema, `var(--x)`). As fontes são
//! as do sistema e as que o daemon registrou.

use iced::advanced::renderer::{self, Headless};
use iced::advanced::{clipboard, mouse};
use iced::theme::Base;
use iced::{Element, Event, Point, Size, window};

/// Os pixels de uma tela desenhada, em RGBA, da esquerda para a direita e de cima
/// para baixo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captura {
    pub largura: u32,
    pub altura: u32,
    pub rgba: Vec<u8>,
}

impl Captura {
    /// O pixel em `(x, y)`, ou `None` fora da imagem.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.largura || y >= self.altura {
            return None;
        }
        let i = (y as usize * self.largura as usize + x as usize) * 4;
        self.rgba.get(i..i + 4)?.try_into().ok()
    }

    /// A imagem codificada em PNG.
    pub fn png(&self) -> std::io::Result<Vec<u8>> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::write_buffer_with_format(
            &mut out,
            &self.rgba,
            self.largura,
            self.altura,
            image::ExtendedColorType::Rgba8,
            image::ImageFormat::Png,
        )
        .map_err(std::io::Error::other)?;
        Ok(out.into_inner())
    }
}

/// Desenha `elemento` numa janela de `tamanho` (pixels lógicos), ampliada por
/// `escala`. `cursor` é onde o mouse está, para ver um `:hover`.
pub(crate) fn desenhar<M>(
    elemento: Element<'_, M>,
    tema: &iced::Theme,
    tamanho: Size,
    escala: f32,
    cursor: Option<Point>,
) -> Captura {
    let cursor = cursor.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
    let mut desenhista = iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        crate::fonts::default_font(),
        iced::Pixels(16.0),
    ));
    let mut ui = iced_runtime::UserInterface::build(
        elemento,
        tamanho,
        iced_runtime::user_interface::Cache::default(),
        &mut desenhista,
    );

    // O `button` do iced só descobre o próprio estado neste evento; sem ele, é
    // desenhado como desabilitado.
    let quadro = Event::Window(window::Event::RedrawRequested(iced::time::Instant::now()));
    // Não há outro quadro para a imagem que chegasse depois.
    crate::imagem::oficina::sem_janela(|| {
        let _ = ui.update(
            &[quadro],
            cursor,
            &mut desenhista,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
    });

    let base = tema.base();
    ui.draw(
        &mut desenhista,
        tema,
        &renderer::Style {
            text_color: base.text_color,
        },
        cursor,
    );

    // Zero pixels faria o renderizador entrar em pânico.
    let fisico = Size::new(
        ((tamanho.width * escala).round() as u32).max(1),
        ((tamanho.height * escala).round() as u32).max(1),
    );
    let rgba = desenhista.screenshot(fisico, escala, base.background_color);
    Captura {
        largura: fisico.width,
        altura: fisico.height,
        rgba,
    }
}
