//! A tela desenhada sem janela (`GlacierUI::screenshot`): as cores do `.gss` chegam
//! aos pixels, e cada estado do botão com a sua.

use glacier_ui::captura::Captura;
use glacier_ui::{AssetSource, EmbeddedAssets, GlacierUI, Point, Size};
use std::sync::Arc;

static ARQUIVOS: &[(&str, &[u8])] = &[(
    "botao.gv",
    b"component {
  resources {
    style {
      .b { background: #1F6FEB; width: 100; height: 40; transition: all 150ms ease-out; }
      .b:hover { background: #238636; }
      .b:disabled { background: #F85149; }
    }
  }
  column {
    button(\"ok\", class = b, on_click = salvar())
    button(\"ok\", class = b, on_click = salvar(), disabled = true)
  }
}",
)];

const JANELA: Size = Size::new(200.0, 100.0);

fn captura(escala: f32, cursor: Option<Point>) -> Captura {
    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(ARQUIVOS));
    let mut motor = GlacierUI::new().with_asset_source(assets);
    motor.register_component("botao", "botao.gv").unwrap();
    motor.screenshot("botao", JANELA, escala, cursor).unwrap()
}

/// Compara com folga de 2 por canal, pelo arredondamento do renderizador.
#[track_caller]
fn confere(c: &Captura, (x, y): (u32, u32), cor: [u8; 3]) {
    let p = c.pixel(x, y).expect("ponto fora da imagem");
    assert!(
        p.iter().zip(cor).all(|(a, b)| a.abs_diff(b) <= 2),
        "pixel ({x}, {y}): {p:?}, esperava {cor:?}"
    );
}

// Longe do rótulo, que fica no meio do botão.
const NO_ATIVO: (u32, u32) = (6, 20);
const NO_DESABILITADO: (u32, u32) = (6, 60);

#[test]
fn cada_estado_do_botao_sai_com_a_cor_do_gss() {
    let parado = captura(1.0, None);
    confere(&parado, NO_ATIVO, [0x1F, 0x6F, 0xEB]);
    confere(&parado, NO_DESABILITADO, [0xF8, 0x51, 0x49]);

    let com_mouse = captura(1.0, Some(Point::new(50.0, 20.0)));
    confere(&com_mouse, NO_ATIVO, [0x23, 0x86, 0x36]);
}

#[test]
fn a_escala_amplia_a_imagem_e_o_png_guarda_o_tamanho() {
    let c = captura(2.0, None);
    assert_eq!((c.largura, c.altura), (400, 200));
    confere(&c, (12, 40), [0x1F, 0x6F, 0xEB]);

    let lida = image::load_from_memory(&c.png().unwrap()).unwrap();
    assert_eq!((lida.width(), lida.height()), (400, 200));
    assert_eq!(lida.to_rgba8().into_raw(), c.rgba);
}

/// A imagem de tamanho fixo é decodificada em segundo plano na janela, mas uma captura não
/// tem um segundo quadro: ela já sai desenhada.
#[test]
fn a_imagem_de_tamanho_fixo_sai_na_captura() {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(8, 8, image::Rgb([0x23, 0x86, 0x36]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let png: &'static [u8] = png.into_inner().leak();
    let tela: &[u8] = b"component { image(src = \"verde.png\", width = 90, height = 90) }";
    let arquivos: &'static [(&str, &[u8])] = vec![("tela.gv", tela), ("verde.png", png)].leak();

    let assets: Arc<dyn AssetSource> = Arc::new(EmbeddedAssets::new(arquivos));
    let mut motor = GlacierUI::new().with_asset_source(assets);
    motor.register_component("tela", "tela.gv").unwrap();
    let c = motor.screenshot("tela", JANELA, 1.0, None).unwrap();
    confere(&c, (45, 45), [0x23, 0x86, 0x36]);
}
