//! Uma janela sem janela: monta a tela com o renderizador de software e entrega
//! eventos de mouse e teclado de verdade, despachando o que os widgets publicam.
//! O estado dos widgets (foco, arrasto) atravessa os quadros, como no app.
#![allow(dead_code)]

use glacier_ui::GlacierUI;
use iced::advanced::clipboard;
use iced::advanced::mouse::{self, Button, Cursor};
use iced::keyboard::{self, Key, key::Named};
use iced::{Event, Point, Size};
use iced_runtime::{UserInterface, user_interface::Cache};

pub struct Janela {
    pub motor: GlacierUI,
    cache: Option<Cache>,
    renderer: iced::Renderer,
    tamanho: Size,
    cursor: Point,
}

impl Janela {
    /// Registra `(arquivo, conteúdo)` numa pasta só deste teste; o primeiro é a tela.
    pub fn nova(nome: &str, arquivos: &[(&str, &str)]) -> Self {
        let pasta =
            std::env::temp_dir().join(format!("glacier-janela-{}-{nome}", std::process::id()));
        for (arquivo, conteudo) in arquivos {
            let caminho = pasta.join(arquivo);
            std::fs::create_dir_all(caminho.parent().unwrap()).unwrap();
            std::fs::write(caminho, conteudo).unwrap();
        }
        let mut motor = GlacierUI::new();
        motor
            .register_component("tela", pasta.join(arquivos[0].0).to_str().unwrap())
            .unwrap();
        motor.set_initial_screen("tela");
        Self::de(motor)
    }

    pub fn de(mut motor: GlacierUI) -> Self {
        let tamanho = Size::new(600.0, 400.0);
        let _ = motor.dispatch(&glacier_ui::EngineMessage::Viewport {
            width: tamanho.width,
            height: tamanho.height,
        });
        let mut j = Self {
            motor,
            cache: Some(Cache::default()),
            renderer: iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
                iced::Font::DEFAULT,
                iced::Pixels(16.0),
            )),
            tamanho,
            cursor: Point::ORIGIN,
        };
        j.quadro();
        j
    }

    fn quadro(&mut self) {
        self.evento(Event::Window(iced::window::Event::RedrawRequested(
            iced::time::Instant::now(),
        )));
    }

    /// Entrega um evento e despacha, em ordem, tudo o que ele publicou.
    pub fn evento(&mut self, evento: Event) -> Vec<String> {
        let mut mensagens = Vec::new();
        let elemento = self.motor.render_current().unwrap();
        let mut ui = UserInterface::build(
            elemento,
            self.tamanho,
            self.cache.take().unwrap(),
            &mut self.renderer,
        );
        let _ = ui.update(
            &[evento],
            Cursor::Available(self.cursor),
            &mut self.renderer,
            &mut clipboard::Null,
            &mut mensagens,
        );
        self.cache = Some(ui.into_cache());
        let mut nomes = Vec::new();
        for m in &mensagens {
            nomes.push(format!("{m:?}"));
            let _ = self.motor.dispatch(m);
        }
        nomes
    }

    pub fn move_para(&mut self, x: f32, y: f32) -> Vec<String> {
        self.cursor = Point::new(x, y);
        // O listener global do motor, que aqui não existe.
        let _ = self
            .motor
            .dispatch(&glacier_ui::EngineMessage::CursorMoved(self.cursor));
        self.evento(Event::Mouse(mouse::Event::CursorMoved {
            position: self.cursor,
        }))
    }

    pub fn aperta(&mut self, botao: Button) -> Vec<String> {
        self.evento(Event::Mouse(mouse::Event::ButtonPressed(botao)))
    }

    pub fn solta(&mut self, botao: Button) -> Vec<String> {
        self.evento(Event::Mouse(mouse::Event::ButtonReleased(botao)))
    }

    pub fn clica(&mut self, x: f32, y: f32) {
        self.move_para(x, y);
        self.aperta(Button::Left);
        self.solta(Button::Left);
        self.quadro();
    }

    pub fn clica_direito(&mut self, x: f32, y: f32) {
        self.move_para(x, y);
        self.aperta(Button::Right);
        self.solta(Button::Right);
        self.quadro();
    }

    pub fn tecla(&mut self, tecla: Named) {
        let texto = (tecla == Named::Enter).then(|| "\r".into());
        self.evento_de_tecla(Key::Named(tecla), texto);
    }

    pub fn digita(&mut self, texto: &str) {
        for c in texto.chars() {
            let s: iced::advanced::graphics::core::SmolStr = c.to_string().into();
            self.evento_de_tecla(Key::Character(s.clone()), Some(s));
        }
    }

    fn evento_de_tecla(&mut self, key: Key, text: Option<iced::advanced::graphics::core::SmolStr>) {
        self.evento(Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text,
            repeat: false,
        }));
    }

    pub fn arrasta(&mut self, de: (f32, f32), ate: (f32, f32)) {
        self.move_para(de.0, de.1);
        self.aperta(Button::Left);
        self.move_para((de.0 + ate.0) / 2.0, (de.1 + ate.1) / 2.0);
        self.move_para(ate.0, ate.1);
        self.solta(Button::Left);
        self.quadro();
    }

    pub fn modificadores(&mut self, m: keyboard::Modifiers) {
        self.evento(Event::Keyboard(keyboard::Event::ModifiersChanged(m)));
    }

    pub fn ctx(&self, chave: &str) -> String {
        self.motor.get_data(chave).cloned().unwrap_or_default()
    }
}
