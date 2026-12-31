//! O pedaço da ABI da libmpv que se usa, carregado em execução.

use std::ffi::{CStr, c_char, c_int, c_ulong, c_void};
use std::ptr::null_mut;
use std::sync::Mutex;

use libloading::Library;

use crate::quadro::trancar;
use crate::{Erro, TipoDeErro};

pub type Alca = *mut c_void;

#[repr(C)]
pub struct EventoCru {
    pub id: c_int,
    pub erro: c_int,
    pub dono: u64,
    pub dado: *mut c_void,
}

#[repr(C)]
pub struct Propriedade {
    pub nome: *const c_char,
    pub formato: c_int,
    pub dado: *mut c_void,
}

#[repr(C)]
pub struct Gancho {
    pub nome: *const c_char,
    pub id: u64,
}

/// O começo de `mpv_event_end_file`; o resto mudou entre as versões.
#[repr(C)]
pub struct FimDoArquivo {
    pub motivo: c_int,
    pub erro: c_int,
}

#[repr(C)]
pub struct Param {
    pub tipo: c_int,
    pub dado: *mut c_void,
}

impl Param {
    pub const FIM: Self = Self {
        tipo: 0,
        dado: null_mut(),
    };

    pub fn new<T>(tipo: c_int, dado: *const T) -> Self {
        Self {
            tipo,
            dado: dado as *mut c_void,
        }
    }
}

#[repr(C)]
pub struct Fluxo {
    pub cookie: *mut c_void,
    pub ler: Option<unsafe extern "C" fn(*mut c_void, *mut c_char, u64) -> i64>,
    pub ir_para: Option<unsafe extern "C" fn(*mut c_void, i64) -> i64>,
    pub tamanho: Option<unsafe extern "C" fn(*mut c_void) -> i64>,
    pub fechar: Option<unsafe extern "C" fn(*mut c_void)>,
    pub cancelar: Option<unsafe extern "C" fn(*mut c_void)>,
}

pub mod evento {
    pub const NADA: i32 = 0;
    pub const FIM_DO_ARQUIVO: i32 = 7;
    pub const ABRIU: i32 = 8;
    pub const RECOMECOU: i32 = 21;
    pub const PROPRIEDADE: i32 = 22;
    pub const GANCHO: i32 = 25;
}

pub mod formato {
    pub const NENHUM: i32 = 0;
    pub const LOGICO: i32 = 3;
    pub const REAL: i32 = 5;
}

/// `mpv_render_frame_info`.
#[repr(C)]
#[derive(Default)]
pub struct Proximo {
    pub sinais: u64,
    /// No relógio de `mpv_get_time_us`. Zero é "sem hora".
    pub hora: i64,
}

/// `mpv_opengl_init_params`. O último campo saiu na API 2.0, e antes dela era obrigatório.
#[repr(C)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct InicioDoGl {
    pub achar: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    pub dono: *mut c_void,
    pub extensoes: *const c_char,
}

/// `mpv_opengl_fbo`.
#[repr(C)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct QuadroDoGl {
    pub alvo: c_int,
    pub largura: c_int,
    pub altura: c_int,
    pub formato: c_int,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub mod param {
    pub const API: i32 = 1;
    pub const GL_INICIO: i32 = 2;
    pub const GL_QUADRO: i32 = 3;
    pub const PROXIMO: i32 = 11;
    pub const ESPERAR_A_HORA: i32 = 12;
    pub const SO_PULAR: i32 = 13;
    pub const TAMANHO: i32 = 17;
    pub const FORMATO: i32 = 18;
    pub const PASSO: i32 = 19;
    pub const DESTINO: i32 = 20;
}

pub mod erro {
    pub const LEITURA: i32 = -13;
    pub const NADA_A_TOCAR: i32 = -16;
    pub const FORMATO: i32 = -17;
    pub const SEM_SUPORTE: i32 = -18;
    pub const GERAL: i32 = -20;
}

pub const MOTIVO_ERRO: i32 = 4;

type AbrirFluxo = unsafe extern "C" fn(*mut c_void, *mut c_char, *mut Fluxo) -> c_int;

macro_rules! api {
    ($($campo:ident = $nome:literal: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[derive(Clone, Copy)]
        pub struct Api { $(pub $campo: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        impl Api {
            /// As funções apontam para dentro de `lib`, que por isso nunca é descarregada.
            fn ler(lib: &'static Library) -> Result<Self, libloading::Error> {
                // SAFETY: as assinaturas são as de `client.h`, `render.h` e `stream_cb.h`.
                unsafe { Ok(Self { $($campo: *lib.get($nome.as_bytes())?,)* }) }
            }
        }
    };
}

api! {
    versao = "mpv_client_api_version": fn() -> c_ulong;
    criar = "mpv_create": fn() -> Alca;
    iniciar = "mpv_initialize": fn(Alca) -> c_int;
    destruir = "mpv_terminate_destroy": fn(Alca);
    opcao = "mpv_set_option_string": fn(Alca, *const c_char, *const c_char) -> c_int;
    comando = "mpv_command": fn(Alca, *const *const c_char) -> c_int;
    mudar = "mpv_set_property_string": fn(Alca, *const c_char, *const c_char) -> c_int;
    ler = "mpv_get_property_string": fn(Alca, *const c_char) -> *mut c_char;
    soltar = "mpv_free": fn(*mut c_void);
    erro = "mpv_error_string": fn(c_int) -> *const c_char;
    observar = "mpv_observe_property": fn(Alca, u64, *const c_char, c_int) -> c_int;
    evento = "mpv_wait_event": fn(Alca, f64) -> *const EventoCru;
    ao_acordar = "mpv_set_wakeup_callback": fn(Alca, unsafe extern "C" fn(*mut c_void), *mut c_void);
    gancho = "mpv_hook_add": fn(Alca, u64, *const c_char, c_int) -> c_int;
    seguir = "mpv_hook_continue": fn(Alca, u64) -> c_int;
    fluxo = "mpv_stream_cb_add_ro": fn(Alca, *const c_char, *mut c_void, AbrirFluxo) -> c_int;
    render_criar = "mpv_render_context_create": fn(*mut Alca, Alca, *mut Param) -> c_int;
    render_ao_mudar =
        "mpv_render_context_set_update_callback": fn(Alca, unsafe extern "C" fn(*mut c_void), *mut c_void);
    render_novidade = "mpv_render_context_update": fn(Alca) -> u64;
    render_saber = "mpv_render_context_get_info": fn(Alca, Param) -> c_int;
    relogio = "mpv_get_time_us": fn(Alca) -> i64;
    render_desenhar = "mpv_render_context_render": fn(Alca, *mut Param) -> c_int;
    render_largar = "mpv_render_context_free": fn(Alca);
}

impl Api {
    pub fn texto_do_erro(&self, codigo: c_int) -> String {
        // SAFETY: a libmpv devolve sempre um texto fixo.
        unsafe { CStr::from_ptr((self.erro)(codigo)) }
            .to_string_lossy()
            .into_owned()
    }
}

/// A 1.109 é a da mpv 0.34, a mais velha testada.
const MINIMA: (u64, u64) = (1, 109);

fn nomes() -> &'static [&'static str] {
    if cfg!(windows) {
        &["libmpv-2.dll", "mpv-2.dll"]
    } else if cfg!(target_os = "macos") {
        &[
            "libmpv.2.dylib",
            "/opt/homebrew/lib/libmpv.2.dylib",
            "/usr/local/lib/libmpv.2.dylib",
        ]
    } else if cfg!(target_os = "android") {
        &["libmpv.so"]
    } else {
        &["libmpv.so.2", "libmpv.so.1"]
    }
}

fn como_instalar() -> &'static str {
    if cfg!(windows) {
        "ponha a libmpv-2.dll ao lado do executável"
    } else if cfg!(target_os = "macos") {
        "instale com `brew install mpv`"
    } else {
        "instale a biblioteca da mpv: `libmpv2` no Debian e no Ubuntu, `mpv-libs` no Fedora, `mpv` no Arch"
    }
}

/// Carrega uma vez. Uma falha não fica guardada: a pessoa pode instalar e tentar de novo.
pub fn carregar() -> Result<Api, Erro> {
    static CARREGADA: Mutex<Option<Api>> = Mutex::new(None);
    let mut carregada = trancar(&CARREGADA);
    if let Some(api) = *carregada {
        return Ok(api);
    }
    let dada = std::env::var("GLACIER_LIBMPV").ok();
    let nomes = dada
        .as_deref()
        .map_or_else(|| nomes().to_vec(), |n| vec![n]);
    let mut motivos = vec![];
    let achada = nomes.iter().find_map(|nome| {
        // SAFETY: carregar roda os inicializadores da biblioteca, que é a do sistema ou a que a
        // pessoa apontou.
        unsafe { Library::new(nome) }
            .map_err(|e| motivos.push(format!("{nome}: {e}")))
            .ok()
    });
    let Some(lib) = achada else {
        return Err(Erro::new(
            TipoDeErro::SemBiblioteca,
            format!(
                "não achei a libmpv; {} ({})",
                como_instalar(),
                motivos.join("; ")
            ),
        ));
    };
    let ruim = |m: String| Erro::new(TipoDeErro::Biblioteca, m);
    let api = Api::ler(Box::leak(Box::new(lib)))
        .map_err(|e| ruim(format!("esta libmpv não serve: {e}")))?;
    // SAFETY: não pede estado nenhum.
    #[allow(clippy::unnecessary_cast)] // `c_ulong` tem 32 bits no Windows
    let versao = unsafe { (api.versao)() } as u64;
    let versao = (versao >> 16, versao & 0xffff);
    if versao < MINIMA {
        return Err(ruim(format!(
            "a libmpv é velha demais (API {}.{}); preciso da mpv 0.34",
            versao.0, versao.1
        )));
    }
    *carregada = Some(api);
    Ok(api)
}
