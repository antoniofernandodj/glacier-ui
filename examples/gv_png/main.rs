//! Desenha um template num PNG, sem abrir janela.
//!
//!     cargo run --example gv_png -- <arquivo.gv> <saida.png> \
//!         [--tamanho 400x200] [--escala 2] [--cursor 30,20] [--libs <pasta>]
//!
//! `--cursor` põe o mouse num ponto, para ver um `:hover`. `--libs` é a pasta das
//! bibliotecas `@nome/…` (o padrão é `.glacier/libs`).
use glacier_ui::{GlacierUI, Point, Size};

const USO: &str = "uso: gv_png <arquivo.gv> <saida.png> [--tamanho LxA] [--escala N] [--cursor X,Y] [--libs PASTA]";

fn par(texto: &str, separador: char) -> Option<(f32, f32)> {
    let (a, b) = texto.split_once(separador)?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut posicionais = Vec::new();
    let mut tamanho = Size::new(400.0, 200.0);
    let mut escala = 1.0_f32;
    let mut cursor = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") {
            posicionais.push(arg);
            continue;
        }
        let valor = args.next().ok_or(USO)?;
        match arg.as_str() {
            "--tamanho" => {
                let (l, a) = par(&valor, 'x').ok_or(USO)?;
                tamanho = Size::new(l, a);
            }
            "--escala" => escala = valor.parse()?,
            "--cursor" => {
                let (x, y) = par(&valor, ',').ok_or(USO)?;
                cursor = Some(Point::new(x, y));
            }
            "--libs" => glacier_ui::bibliotecas::definir_raiz(&valor),
            _ => return Err(USO.into()),
        }
    }
    let [arquivo, saida] = posicionais.as_slice() else {
        return Err(USO.into());
    };

    let mut motor = GlacierUI::new();
    motor.register_component("previa", arquivo)?;
    let captura = motor.screenshot("previa", tamanho, escala, cursor)?;
    std::fs::write(saida, captura.png()?)?;
    println!("{saida}: {}x{}", captura.largura, captura.altura);
    Ok(())
}
