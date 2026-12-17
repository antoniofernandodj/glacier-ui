//! Traz de volta uma janela minimizada no Wayland.
//!
//! O protocolo não tem "desminimizar" (o `set_minimized(false)` do winit é um
//! no-op lá). O caminho oficial é o `xdg_activation_v1`: a janela **em foco** pede
//! um token e a outra é ativada com ele, o que a restaura e a põe na frente. O
//! winit só sabe usar o token ao CRIAR uma janela, então a conversa é feita aqui,
//! numa fila própria sobre a mesma conexão.
//!
//! O KWin só honra o token que traz o número de série do clique que o motivou, e o
//! winit não o expõe. Por isso, enquanto houver janela minimizada, um segundo
//! `wl_pointer` escuta os cliques ([`watch_clicks`]).

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use iced::window::Window;
use iced::window::raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{
    wl_pointer::{self, WlPointer},
    wl_registry,
    wl_seat::{self, WlSeat},
    wl_surface::WlSurface,
};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum};
use wayland_protocols::xdg::activation::v1::client::{
    xdg_activation_token_v1::{self, XdgActivationTokenV1},
    xdg_activation_v1::{self, XdgActivationV1},
};

/// O que o compositor respondeu.
#[derive(Default)]
struct State {
    token: Option<String>,
    has_pointer: bool,
    /// Número de série do último clique em qualquer janela do app.
    click: Option<u32>,
}

struct Link {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    activation: XdgActivationV1,
    seat: Option<WlSeat>,
    pointer: Option<WlPointer>,
}

/// Uma ligação por display (`None`: o compositor não tem o protocolo). Nunca é
/// destruída: soltar a fila com o registro ainda vivo, ou depois de o display
/// fechar, é uso após liberação — e um `static` não roda `drop`.
static LINKS: LazyLock<Mutex<HashMap<usize, Option<Link>>>> = LazyLock::new(Default::default);

impl Link {
    fn open(display: *mut std::ffi::c_void) -> Option<Self> {
        // SAFETY: o ponteiro vem do winit, e o display vive até o app encerrar.
        let backend = unsafe { Backend::from_foreign_display(display.cast()) };
        let connection = Connection::from_backend(backend);
        let (globals, mut queue) = registry_queue_init::<State>(&connection).ok()?;
        let activation = globals.bind(&queue.handle(), 1..=1, ()).ok()?;
        let seat = globals.bind(&queue.handle(), 5..=5, ()).ok();
        let mut state = State::default();
        // As capacidades do seat chegam aqui: pedir um ponteiro sem ter um é erro
        // de protocolo, que derruba o app.
        queue.roundtrip(&mut state).ok()?;
        Some(Self {
            connection,
            queue,
            state,
            activation,
            seat,
            pointer: None,
        })
    }

    /// Lê os eventos que o winit já tirou do soquete e deixou na nossa fila.
    fn drain(&mut self) {
        let _ = self.queue.dispatch_pending(&mut self.state);
    }
}

/// A ligação e a superfície da janela, ou `None` fora do Wayland.
fn with_link<T>(window: &dyn Window, f: impl FnOnce(&mut Link, WlSurface) -> T) -> Option<T> {
    let RawDisplayHandle::Wayland(display) = window.display_handle().ok()?.as_raw() else {
        return None;
    };
    let RawWindowHandle::Wayland(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let pointer = display.display.as_ptr();
    let mut links = LINKS.lock().ok()?;
    let link = links
        .entry(pointer as usize)
        .or_insert_with(|| Link::open(pointer))
        .as_mut()?;
    // SAFETY: a superfície é da janela emprestada, viva durante a chamada.
    let id = unsafe { ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()) }
        .ok()?;
    let surface = WlSurface::from_id(&link.connection, id).ok()?;
    Some(f(link, surface))
}

/// Começa a anotar os cliques. Chamado ao minimizar, bem antes do clique que vai
/// pedir a janela de volta.
pub(crate) fn watch_clicks(window: &dyn Window) {
    with_link(window, |link, _| {
        link.drain();
        if link.pointer.is_none() && link.state.has_pointer {
            link.pointer = link
                .seat
                .as_ref()
                .map(|seat| seat.get_pointer(&link.queue.handle(), ()));
            let _ = link.connection.flush();
        }
    });
}

/// Esvazia a fila, para os movimentos do mouse não se acumularem nela. Com
/// `keep` falso, para de escutar.
pub(crate) fn drain_clicks(keep: bool) {
    let Ok(mut links) = LINKS.lock() else {
        return;
    };
    for link in links.values_mut().flatten() {
        link.drain();
        if !keep && let Some(pointer) = link.pointer.take() {
            pointer.release();
            let _ = link.connection.flush();
        }
    }
}

/// Pede um token em nome de `window`, que deve ser a janela em foco.
pub(crate) fn request_token(window: &dyn Window) -> Option<String> {
    with_link(window, |link, surface| {
        link.drain();
        let token = link
            .activation
            .get_activation_token(&link.queue.handle(), ());
        if let (Some(serial), Some(seat)) = (link.state.click, &link.seat) {
            token.set_serial(serial, seat);
        }
        token.set_surface(&surface);
        token.commit();
        link.state.token = None;
        link.queue.roundtrip(&mut link.state).ok()?;
        token.destroy();
        link.state.token.take()
    })?
}

/// Ativa `window` com um token de [`request_token`]: o compositor a restaura.
pub(crate) fn activate(window: &dyn Window, token: String) {
    with_link(window, |link, surface| {
        link.activation.activate(token, &surface);
        let _ = link.connection.flush();
    });
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlSeat,
        event: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(capabilities),
        } = event
        {
            state.has_pointer = capabilities.contains(wl_seat::Capability::Pointer);
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Button { serial, .. } = event {
            state.click = Some(serial);
        }
    }
}

impl Dispatch<XdgActivationTokenV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &XdgActivationTokenV1,
        event: xdg_activation_token_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_activation_token_v1::Event::Done { token } = event {
            state.token = Some(token);
        }
    }
}

impl Dispatch<XdgActivationV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &XdgActivationV1,
        _: xdg_activation_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
