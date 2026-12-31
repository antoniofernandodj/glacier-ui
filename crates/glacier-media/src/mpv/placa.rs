//! Um OpenGL sem janela, para a mpv converter e reduzir o quadro na placa. O que volta para a
//! memória já é o quadro pequeno: num filme em 4K, isso tira da CPU a parte que não cabia nela.

use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::ptr::{null, null_mut};

use libloading::Library;

use super::ffi::{InicioDoGl, QuadroDoGl};
use crate::{Erro, Tamanho, TipoDeErro};

type Ponteiro = *mut c_void;
type Buscar = unsafe extern "C" fn(*const c_char) -> Ponteiro;

const RGBA: c_uint = 0x1908;
const RGBA8: c_int = 0x8058;
const BYTE: c_uint = 0x1401;
const TEXTURA: c_uint = 0x0DE1;
const ALVO: c_uint = 0x8D40;
const COR: c_uint = 0x8CE0;
const COMPLETO: c_uint = 0x8CD5;
const RENDERIZADOR: c_uint = 0x1F01;
const PASSO_DA_LINHA: c_uint = 0x0D02;
const ALINHAMENTO: c_uint = 0x0D05;

macro_rules! funcoes {
    ($nome:ident { $($campo:ident = $c:literal: fn($($arg:ty),*) $(-> $ret:ty)?;)* }) => {
        #[derive(Clone, Copy)]
        struct $nome { $($campo: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        impl $nome {
            /// SAFETY: `achar` devolve a função daquele nome, ou nulo.
            unsafe fn ler(achar: impl Fn(&CStr) -> Ponteiro) -> Option<Self> {
                Some(Self { $($campo: {
                    let p = achar($c);
                    if p.is_null() { return None; }
                    unsafe { std::mem::transmute::<Ponteiro, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(p) }
                },)* })
            }
        }
    };
}

funcoes!(Egl {
    tela_da_plataforma = c"eglGetPlatformDisplay": fn(c_uint, Ponteiro, *const isize) -> Ponteiro;
    iniciar = c"eglInitialize": fn(Ponteiro, *mut c_int, *mut c_int) -> c_uint;
    api = c"eglBindAPI": fn(c_uint) -> c_uint;
    escolher = c"eglChooseConfig": fn(Ponteiro, *const c_int, *mut Ponteiro, c_int, *mut c_int) -> c_uint;
    criar = c"eglCreateContext": fn(Ponteiro, Ponteiro, Ponteiro, *const c_int) -> Ponteiro;
    usar = c"eglMakeCurrent": fn(Ponteiro, Ponteiro, Ponteiro, Ponteiro) -> c_uint;
    destruir = c"eglDestroyContext": fn(Ponteiro, Ponteiro) -> c_uint;
});

funcoes!(Gl {
    texto = c"glGetString": fn(c_uint) -> *const c_char;
    novas_texturas = c"glGenTextures": fn(c_int, *mut c_uint);
    largar_texturas = c"glDeleteTextures": fn(c_int, *const c_uint);
    prender_textura = c"glBindTexture": fn(c_uint, c_uint);
    encher_textura = c"glTexImage2D": fn(c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const c_void);
    novos_alvos = c"glGenFramebuffers": fn(c_int, *mut c_uint);
    largar_alvos = c"glDeleteFramebuffers": fn(c_int, *const c_uint);
    prender_alvo = c"glBindFramebuffer": fn(c_uint, c_uint);
    por_no_alvo = c"glFramebufferTexture2D": fn(c_uint, c_uint, c_uint, c_uint, c_int);
    conferir_alvo = c"glCheckFramebufferStatus": fn(c_uint) -> c_uint;
    ajustar_leitura = c"glPixelStorei": fn(c_uint, c_int);
    ler = c"glReadPixels": fn(c_int, c_int, c_int, c_int, c_uint, c_uint, *mut c_void);
});

/// O contexto, e a textura em que a mpv desenha. Só funciona na thread em que está em uso.
pub struct Placa {
    egl: Egl,
    gl: Gl,
    buscar: Buscar,
    tela: Ponteiro,
    contexto: Ponteiro,
    textura: c_uint,
    alvo: c_uint,
    tamanho: Tamanho,
    pub nome: String,
}

fn ruim(m: impl Into<String>) -> Erro {
    Erro::new(TipoDeErro::Biblioteca, m)
}

impl Placa {
    /// Deixa o contexto em uso nesta thread. Falha se não há placa, ou se quem faria o trabalho
    /// dela é a CPU: aí o caminho comum é mais rápido.
    pub fn nova(aceita_cpu: bool) -> Result<Self, Erro> {
        // SAFETY: a biblioteca é a do sistema, e fica carregada para sempre.
        let lib = unsafe { Library::new("libEGL.so.1") }.map_err(|e| ruim(e.to_string()))?;
        let lib: &'static Library = Box::leak(Box::new(lib));
        let buscar: Buscar =
            *unsafe { lib.get(b"eglGetProcAddress") }.map_err(|e| ruim(e.to_string()))?;
        let egl = unsafe {
            Egl::ler(|nome| match lib.get::<Ponteiro>(nome.to_bytes_with_nul()) {
                Ok(f) => f.try_as_raw_ptr().unwrap_or(null_mut()),
                Err(_) => buscar(nome.as_ptr()),
            })
        }
        .ok_or_else(|| ruim("a EGL é velha demais"))?;
        // A tela sem janela da Mesa. Ela é do processo, e outros podem usá-la: não se encerra.
        const SEM_JANELA: c_uint = 0x31DD;
        let tela = unsafe { (egl.tela_da_plataforma)(SEM_JANELA, null_mut(), null()) };
        if tela.is_null() || unsafe { (egl.iniciar)(tela, null_mut(), null_mut()) } == 0 {
            return Err(ruim("a EGL não abre sem janela"));
        }
        const OPENGL: c_uint = 0x30A2;
        const OPENGL_ES: c_uint = 0x30A0;
        // Versão 3.2 do OpenGL, perfil moderno; senão, a ES 3.
        let tentativas: [(c_uint, c_int, &[c_int]); 2] = [
            (OPENGL, 0x0008, &[0x3098, 3, 0x30FB, 2, 0x30FD, 1, 0x3038]),
            (OPENGL_ES, 0x0040, &[0x3098, 3, 0x30FB, 0, 0x3038]),
        ];
        let contexto = tentativas.iter().find_map(|(api, tipo, versao)| unsafe {
            if (egl.api)(*api) == 0 {
                return None;
            }
            // `EGL_SURFACE_TYPE` zero: nenhuma superfície é usada.
            let pede = [0x3040, *tipo, 0x3033, 0, 0x3038];
            let (mut config, mut quantos) = (null_mut(), 0);
            if (egl.escolher)(tela, pede.as_ptr(), &mut config, 1, &mut quantos) == 0
                || quantos == 0
            {
                return None;
            }
            let c = (egl.criar)(tela, config, null_mut(), versao.as_ptr());
            if c.is_null() {
                return None;
            }
            if (egl.usar)(tela, null_mut(), null_mut(), c) == 0 {
                (egl.destruir)(tela, c);
                return None;
            }
            Some(c)
        });
        let contexto = contexto.ok_or_else(|| ruim("a placa não deu um OpenGL sem janela"))?;
        let gl = unsafe { Gl::ler(|nome| buscar(nome.as_ptr())) };
        let Some(gl) = gl else {
            unsafe {
                (egl.usar)(tela, null_mut(), null_mut(), null_mut());
                (egl.destruir)(tela, contexto);
            }
            return Err(ruim("falta uma função do OpenGL"));
        };
        let mut placa = Self {
            egl,
            gl,
            buscar,
            tela,
            contexto,
            textura: 0,
            alvo: 0,
            tamanho: Tamanho::default(),
            nome: String::new(),
        };
        unsafe {
            let nome = (gl.texto)(RENDERIZADOR);
            if !nome.is_null() {
                placa.nome = CStr::from_ptr(nome).to_string_lossy().into_owned();
            }
            (gl.novas_texturas)(1, &mut placa.textura);
            (gl.novos_alvos)(1, &mut placa.alvo);
        }
        let na_cpu = ["llvmpipe", "softpipe", "swrast", "SWR"];
        if !aceita_cpu && na_cpu.iter().any(|n| placa.nome.contains(n)) {
            return Err(ruim(format!("quem desenha é a CPU ({})", placa.nome)));
        }
        Ok(placa)
    }

    /// O que a mpv pede para achar o OpenGL. Vale enquanto a `Placa` não mudar de lugar.
    pub fn inicio(&self) -> InicioDoGl {
        unsafe extern "C" fn achar(buscar: *mut c_void, nome: *const c_char) -> *mut c_void {
            // SAFETY: `buscar` é o endereço do campo, vivo durante a criação.
            unsafe { (*(buscar as *const Buscar))(nome) }
        }
        InicioDoGl {
            achar,
            dono: (&raw const self.buscar) as *mut c_void,
            extensoes: null(),
        }
    }

    pub fn em_uso(&self, sim: bool) {
        let contexto = if sim { self.contexto } else { null_mut() };
        unsafe { (self.egl.usar)(self.tela, null_mut(), null_mut(), contexto) };
    }

    /// Onde a mpv desenha.
    pub fn quadro(&mut self, tamanho: Tamanho) -> Result<QuadroDoGl, Erro> {
        let (largura, altura) = (tamanho.largura as c_int, tamanho.altura as c_int);
        if self.tamanho != tamanho {
            let gl = &self.gl;
            let pronto = unsafe {
                (gl.prender_textura)(TEXTURA, self.textura);
                (gl.encher_textura)(TEXTURA, 0, RGBA8, largura, altura, 0, RGBA, BYTE, null());
                (gl.prender_textura)(TEXTURA, 0);
                (gl.prender_alvo)(ALVO, self.alvo);
                (gl.por_no_alvo)(ALVO, COR, TEXTURA, self.textura, 0);
                let pronto = (gl.conferir_alvo)(ALVO) == COMPLETO;
                (gl.prender_alvo)(ALVO, 0);
                pronto
            };
            if !pronto {
                return Err(ruim("a placa recusou o tamanho do quadro"));
            }
            self.tamanho = tamanho;
        }
        Ok(QuadroDoGl {
            alvo: self.alvo as c_int,
            largura,
            altura,
            formato: RGBA8,
        })
    }

    /// Traz o quadro para a memória. `destino` tem `passo * altura` bytes.
    pub fn ler(&self, passo: usize, destino: &mut [u8]) {
        let t = self.tamanho;
        assert!(passo >= t.largura as usize * 4 && destino.len() >= passo * t.altura as usize);
        let gl = &self.gl;
        unsafe {
            (gl.prender_alvo)(ALVO, self.alvo);
            (gl.ajustar_leitura)(ALINHAMENTO, 4);
            (gl.ajustar_leitura)(PASSO_DA_LINHA, (passo / 4) as c_int);
            (gl.ler)(
                0,
                0,
                t.largura as c_int,
                t.altura as c_int,
                RGBA,
                BYTE,
                destino.as_mut_ptr().cast(),
            );
            (gl.ajustar_leitura)(PASSO_DA_LINHA, 0);
            (gl.prender_alvo)(ALVO, 0);
        }
    }
}

impl Drop for Placa {
    fn drop(&mut self) {
        self.em_uso(true);
        unsafe {
            (self.gl.largar_alvos)(1, &self.alvo);
            (self.gl.largar_texturas)(1, &self.textura);
        }
        self.em_uso(false);
        unsafe { (self.egl.destruir)(self.tela, self.contexto) };
    }
}
