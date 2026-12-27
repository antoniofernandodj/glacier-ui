//! A `image` de largura e altura fixas: não abre o arquivo no layout e, fora do navegador,
//! decodifica em segundo plano.
//!
//! O `image` do iced custa caro numa grade longa, de dois jeitos:
//!
//! - o layout abre cada arquivo para saber o tamanho natural, que com as duas medidas fixas
//!   não muda nada. O renderizador de software só guarda as imagens do último quadro, então
//!   decodificava de novo, a cada layout, todas as de fora da tela;
//! - na GPU, quem decodifica é **uma** thread, em fila, com uma textura por imagem. Numa
//!   rolagem rápida entram centenas de imagens que já passaram, e as que ficaram na tela
//!   esperam em branco pelo fim da fila.
//!
//! Uma imagem já decodificada (RGBA) o iced sobe na hora. Então a decodificação é feita aqui,
//! e por quem está **à vista**: um pedido vale enquanto a imagem continua na tela, o mais
//! recente passa na frente, e o que saiu dela é descartado sem custo.

use iced::advanced::image::Handle;
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell, mouse, renderer};
use iced::time::{Duration, Instant};
use iced::{Element, Event, Length, Rectangle, Size, window};

use crate::asset_source::AssetSource;
use crate::widget::EngineMessage;

/// Até este tamanho na tela (64×64), decodifica na hora: um ícone que aparece um quadro
/// depois do resto pisca, e custa pouco.
const AREA_NA_HORA: f32 = 64.0 * 64.0;

/// De quanto em quanto tempo olhar se a imagem ficou pronta.
const ESPIA: Duration = Duration::from_millis(16);

/// O que se sabe de uma imagem.
enum Estado {
    Pronta(Handle),
    Esperando,
    /// O arquivo não existe ou não é uma imagem: não desenha nada, como o `image`.
    Falhou,
}

/// Ver o [módulo](self).
pub(crate) struct Imagem<'a> {
    fonte: &'a str,
    assets: &'a dyn AssetSource,
    tamanho: Size,
}

/// A imagem fica presa ao widget enquanto ele existe: sair do cache não a apaga da tela.
#[derive(Default)]
struct State {
    fonte: String,
    pronta: Option<Handle>,
    falhou: bool,
}

impl<'a> Imagem<'a> {
    pub(crate) fn new(fonte: &'a str, assets: &'a dyn AssetSource, tamanho: Size) -> Self {
        Self {
            fonte,
            assets,
            tamanho,
        }
    }
}

impl Widget<EngineMessage, iced::Theme, iced::Renderer> for Imagem<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(self.tamanho.width.into(), self.tamanho.height.into())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // A mesma conta do `image` quando as duas medidas são fixas.
        let Size { width, height } = self.size();
        layout::Node::new(limits.resolve(width, height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, EngineMessage>,
        viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(agora)) = event else {
            return;
        };
        let state = tree.state.downcast_mut::<State>();
        if state.fonte != self.fonte {
            *state = State {
                fonte: self.fonte.to_string(),
                ..State::default()
            };
        }
        if state.pronta.is_some() || state.falhou || !layout.bounds().intersects(viewport) {
            return;
        }
        let na_hora = self.tamanho.width * self.tamanho.height <= AREA_NA_HORA;
        match oficina::pede(self.fonte, self.assets, *agora, na_hora) {
            Estado::Pronta(h) => state.pronta = Some(h),
            Estado::Falhou => state.falhou = true,
            Estado::Esperando => shell.request_redraw_at(*agora + ESPIA),
        }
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
        let state = tree.state.downcast_ref::<State>();
        let presa = (state.fonte == self.fonte).then(|| state.pronta.clone());
        // Um widget montado neste quadro ainda não passou pelo `update`.
        let Some(handle) = presa.flatten().or_else(|| oficina::guardada(self.fonte)) else {
            return;
        };
        let img = iced::widget::image(handle)
            .width(self.tamanho.width)
            .height(self.tamanho.height);
        Widget::<EngineMessage, iced::Theme, iced::Renderer>::draw(
            &img,
            &Tree::empty(),
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
}

impl<'a> From<Imagem<'a>> for Element<'a, EngineMessage> {
    fn from(w: Imagem<'a>) -> Self {
        Element::new(w)
    }
}

/// No navegador não há threads: vale a imagem codificada, que o iced decodifica.
#[cfg(target_arch = "wasm32")]
mod oficina {
    use super::*;

    pub(super) fn pede(fonte: &str, assets: &dyn AssetSource, _: Instant, _: bool) -> Estado {
        Estado::Pronta(crate::widget::cached_image_handle(fonte, assets))
    }

    pub(super) fn guardada(_: &str) -> Option<Handle> {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod oficina {
    use super::*;
    use std::borrow::Cow;
    use std::cell::Cell;
    use std::collections::{HashMap, HashSet};
    use std::path::PathBuf;
    use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};

    /// Quanto as imagens decodificadas podem ocupar depois de sair da tela.
    const TETO: usize = 128 * 1024 * 1024;

    /// Um pedido que não se repete por este tempo é de uma imagem que saiu da tela.
    const VALIDADE: Duration = Duration::from_millis(250);

    enum Origem {
        Arquivo(PathBuf),
        Bytes(Cow<'static, [u8]>),
    }

    impl Origem {
        fn de(fonte: &str, assets: &dyn AssetSource) -> Option<Self> {
            // No disco, quem lê é a thread; o resto (embutido) já está na memória.
            match assets.disk_path(fonte) {
                Some(p) => Some(Self::Arquivo(p)),
                None => assets.read_bytes(fonte).ok().map(Self::Bytes),
            }
        }

        fn decodifica(self) -> Option<Decodificada> {
            let bytes = match self {
                Self::Arquivo(p) => Cow::Owned(std::fs::read(p).ok()?),
                Self::Bytes(b) => b,
            };
            let codificada = match bytes {
                Cow::Borrowed(b) => Handle::from_bytes(b),
                Cow::Owned(v) => Handle::from_bytes(v),
            };
            // Um arquivo torto pode derrubar o decodificador; a thread precisa sobreviver.
            let img = std::panic::catch_unwind(|| {
                iced_tiny_skia::graphics::image::load(&codificada).ok()
            })
            .ok()??;
            let (l, a) = (img.width(), img.height());
            let pixels = img.into_raw();
            Some(Decodificada {
                peso: pixels.len(),
                handle: Handle::from_rgba(l, a, pixels),
            })
        }
    }

    struct Decodificada {
        handle: Handle,
        peso: usize,
    }

    struct Guardada {
        /// `None` é a que falhou.
        img: Option<Decodificada>,
        uso: Instant,
    }

    struct Pedido {
        origem: Origem,
        /// O quadro em que ela foi vista pela última vez.
        visto: Instant,
        /// Empate no mesmo quadro: na ordem da tela.
        ordem: u64,
    }

    #[derive(Default)]
    struct Interno {
        guardadas: HashMap<String, Guardada>,
        peso: usize,
        fila: HashMap<String, Pedido>,
        fazendo: HashSet<String>,
        ordem: u64,
    }

    impl Interno {
        /// O próximo a fazer: o visto por último. Descarta os que já saíram da tela.
        fn proximo(&mut self, agora: Instant) -> Option<(String, Origem)> {
            self.fila
                .retain(|_, p| agora.saturating_duration_since(p.visto) <= VALIDADE);
            let fonte = self
                .fila
                .iter()
                .max_by_key(|(_, p)| (p.visto, std::cmp::Reverse(p.ordem)))?
                .0
                .clone();
            let origem = self.fila.remove(&fonte)?.origem;
            self.fazendo.insert(fonte.clone());
            Some((fonte, origem))
        }

        fn guarda(&mut self, fonte: String, img: Option<Decodificada>, uso: Instant) {
            self.fazendo.remove(&fonte);
            self.peso += img.as_ref().map_or(0, |i| i.peso);
            if let Some(velha) = self.guardadas.insert(fonte.clone(), Guardada { img, uso }) {
                self.peso -= velha.img.map_or(0, |i| i.peso);
            }
            while self.peso > TETO {
                let menos_usada = self
                    .guardadas
                    .iter()
                    .filter(|(f, g)| g.img.is_some() && **f != fonte)
                    .min_by_key(|(_, g)| g.uso)
                    .map(|(f, _)| f.clone());
                let Some(g) = menos_usada.and_then(|f| self.guardadas.remove(&f)) else {
                    break;
                };
                self.peso -= g.img.map_or(0, |i| i.peso);
            }
        }

        fn estado(&mut self, fonte: &str, agora: Instant) -> Option<Estado> {
            let g = self.guardadas.get_mut(fonte)?;
            g.uso = agora;
            Some(match &g.img {
                Some(i) => Estado::Pronta(i.handle.clone()),
                None => Estado::Falhou,
            })
        }
    }

    #[derive(Default)]
    struct Oficina {
        interno: Mutex<Interno>,
        chegou: Condvar,
    }

    impl Oficina {
        fn tranca(&self) -> MutexGuard<'_, Interno> {
            self.interno.lock().unwrap_or_else(|e| e.into_inner())
        }

        fn trabalha(&self) {
            let mut interno = self.tranca();
            loop {
                let Some((fonte, origem)) = interno.proximo(Instant::now()) else {
                    interno = self.chegou.wait(interno).unwrap_or_else(|e| e.into_inner());
                    continue;
                };
                drop(interno);
                let img = origem.decodifica();
                interno = self.tranca();
                interno.guarda(fonte, img, Instant::now());
            }
        }
    }

    /// A oficina, com as threads de pé. `None` se o sistema não deu nenhuma.
    fn oficina() -> (&'static Oficina, bool) {
        static OFICINA: OnceLock<(Oficina, OnceLock<bool>)> = OnceLock::new();
        let (oficina, de_pe) = OFICINA.get_or_init(Default::default);
        let de_pe = *de_pe.get_or_init(|| {
            // Sobra um núcleo para a thread da tela.
            let n = std::thread::available_parallelism().map_or(1, |n| n.get());
            (0..n.saturating_sub(1).clamp(1, 4))
                .map(|_| {
                    std::thread::Builder::new()
                        .name("glacier-imagem".into())
                        .spawn(|| oficina.trabalha())
                        .is_ok()
                })
                // `any` pararia na primeira.
                .filter(|ok| *ok)
                .count()
                > 0
        });
        (oficina, de_pe)
    }

    thread_local! {
        /// Ligado enquanto se desenha sem janela: não haverá um próximo quadro.
        static SEM_JANELA: Cell<bool> = const { Cell::new(false) };
    }

    /// Roda `f` com toda imagem decodificada na hora (ver [`crate::captura`]).
    pub(crate) fn sem_janela<T>(f: impl FnOnce() -> T) -> T {
        SEM_JANELA.with(|s| s.set(true));
        let r = f();
        SEM_JANELA.with(|s| s.set(false));
        r
    }

    /// A imagem, ou um pedido dela em nome do quadro `agora`.
    pub(super) fn pede(
        fonte: &str,
        assets: &dyn AssetSource,
        agora: Instant,
        na_hora: bool,
    ) -> Estado {
        let (oficina, de_pe) = oficina();
        let na_hora = na_hora || !de_pe || SEM_JANELA.with(Cell::get);
        let mut interno = oficina.tranca();
        if let Some(e) = interno.estado(fonte, agora) {
            return e;
        }
        if !na_hora {
            if interno.fazendo.contains(fonte) {
                return Estado::Esperando;
            }
            if let Some(p) = interno.fila.get_mut(fonte) {
                p.visto = agora;
                return Estado::Esperando;
            }
        }
        drop(interno);

        let origem = Origem::de(fonte, assets);
        let falhou = origem.is_none();
        if na_hora || falhou {
            let img = origem.and_then(Origem::decodifica);
            let mut interno = oficina.tranca();
            interno.guarda(fonte.to_string(), img, agora);
            return interno.estado(fonte, agora).unwrap_or(Estado::Falhou);
        }
        let mut interno = oficina.tranca();
        interno.ordem += 1;
        let ordem = interno.ordem;
        if let Some(origem) = origem {
            let pedido = Pedido {
                origem,
                visto: agora,
                ordem,
            };
            interno.fila.insert(fonte.to_string(), pedido);
        }
        drop(interno);
        oficina.chegou.notify_one();
        Estado::Esperando
    }

    /// A imagem, se já foi decodificada. Não a pede.
    pub(super) fn guardada(fonte: &str) -> Option<Handle> {
        let interno = oficina().0.tranca();
        let img = interno.guardadas.get(fonte)?.img.as_ref()?;
        Some(img.handle.clone())
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        fn pedido(visto: Instant, ordem: u64) -> Pedido {
            Pedido {
                origem: Origem::Bytes(Cow::Borrowed(b"")),
                visto,
                ordem,
            }
        }

        fn imagem(peso: usize) -> Option<Decodificada> {
            Some(Decodificada {
                handle: Handle::from_rgba(1, 1, vec![0; 4]),
                peso,
            })
        }

        /// O último quadro primeiro, na ordem da tela; o que saiu dela não é feito.
        #[test]
        fn quem_esta_na_tela_passa_na_frente() {
            let agora = Instant::now();
            let antes = |ms| agora.checked_sub(Duration::from_millis(ms)).unwrap();
            let mut i = Interno::default();
            i.fila.insert("passou".into(), pedido(antes(900), 1));
            i.fila.insert("quadro_antes".into(), pedido(antes(16), 2));
            i.fila.insert("segunda".into(), pedido(agora, 4));
            i.fila.insert("primeira".into(), pedido(agora, 3));
            let ordem: Vec<_> = std::iter::from_fn(|| i.proximo(agora))
                .map(|(f, _)| f)
                .collect();
            assert_eq!(ordem, ["primeira", "segunda", "quadro_antes"]);
        }

        #[test]
        fn o_cache_solta_a_menos_usada() {
            let t0 = Instant::now();
            let t = |s| t0 + Duration::from_secs(s);
            let mut i = Interno::default();
            i.guarda("a".into(), imagem(TETO / 2), t(0));
            i.guarda("b".into(), imagem(TETO / 2), t(1));
            assert!(i.estado("a", t(2)).is_some());
            i.guarda("c".into(), imagem(TETO / 2), t(3));
            assert!(i.guardadas.contains_key("a") && i.guardadas.contains_key("c"));
            assert!(!i.guardadas.contains_key("b"));
            assert_eq!(i.peso, TETO);
            // Uma só maior que o teto fica: ela está na tela.
            i.guarda("enorme".into(), imagem(TETO * 2), t(4));
            assert_eq!(i.guardadas.len(), 1);
            // Guardar de novo não conta duas vezes.
            i.guarda("enorme".into(), imagem(10), t(5));
            assert_eq!(i.peso, 10);
        }

        #[test]
        fn arquivo_que_nao_e_imagem_falha_sem_derrubar() {
            assert!(Origem::Bytes(Cow::Borrowed(b"nada")).decodifica().is_none());
            assert!(
                Origem::Arquivo("nao/existe.png".into())
                    .decodifica()
                    .is_none()
            );
        }
    }
}
