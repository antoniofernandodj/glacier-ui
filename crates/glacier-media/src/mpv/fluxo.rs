//! Uma [`Fonte`] do app vista pela libmpv, no endereço `glacier://`.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use super::ffi::{Fluxo, erro};
use crate::quadro::trancar;
use crate::{Cancelador, Fonte, Origem};

/// A fonte da mídia atual, e o endereço que a abre.
pub type Balcao = Mutex<Option<(String, Origem)>>;

struct Aberta {
    /// Só a thread que lê a toca.
    fonte: Mutex<Box<dyn Fonte>>,
    /// Fora do cadeado, porque serve para soltar quem o segura.
    cancelar: Option<Cancelador>,
}

/// Um pânico do código do app não pode atravessar o C.
fn protegido(padrao: i64, f: impl FnOnce() -> io::Result<i64>) -> i64 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(n)) => n,
        _ => padrao,
    }
}

/// # Safety
/// `balcao` é o [`Balcao`] registrado, e os outros são os da libmpv.
pub unsafe extern "C" fn abrir(balcao: *mut c_void, uri: *mut c_char, fluxo: *mut Fluxo) -> c_int {
    let falhou = i64::from(erro::LEITURA);
    protegido(falhou, || {
        let (balcao, uri) = unsafe { (&*(balcao as *const Balcao), CStr::from_ptr(uri)) };
        let abrir = match &*trancar(balcao) {
            Some((endereco, Origem::Fonte(abrir))) if endereco.as_bytes() == uri.to_bytes() => {
                abrir.clone()
            }
            _ => return Ok(falhou),
        };
        let fonte = abrir()?;
        let cancelar = fonte.cancelador();
        let aberta = Box::new(Aberta {
            fonte: Mutex::new(fonte),
            cancelar,
        });
        unsafe {
            fluxo.write(Fluxo {
                cancelar: aberta.cancelar.is_some().then_some(parar as _),
                cookie: Box::into_raw(aberta).cast(),
                ler: Some(ler),
                ir_para: Some(ir_para),
                tamanho: Some(tamanho),
                fechar: Some(fechar),
            });
        }
        Ok(0)
    }) as c_int
}

unsafe extern "C" fn ler(cookie: *mut c_void, destino: *mut c_char, bytes: u64) -> i64 {
    protegido(-1, || {
        let aberta = unsafe { &*(cookie as *const Aberta) };
        // A libmpv não promete um buffer já escrito, e a `Fonte` recebe um `&mut [u8]`.
        let destino = unsafe {
            destino.write_bytes(0, bytes as usize);
            std::slice::from_raw_parts_mut(destino.cast::<u8>(), bytes as usize)
        };
        let teto = destino.len();
        Ok(trancar(&aberta.fonte).ler(destino)?.min(teto) as i64)
    })
}

unsafe extern "C" fn ir_para(cookie: *mut c_void, posicao: i64) -> i64 {
    protegido(erro::GERAL.into(), || {
        let aberta = unsafe { &*(cookie as *const Aberta) };
        let destino = u64::try_from(posicao).map_err(io::Error::other)?;
        trancar(&aberta.fonte).ir_para(destino)?;
        Ok(posicao)
    })
}

unsafe extern "C" fn tamanho(cookie: *mut c_void) -> i64 {
    protegido(erro::SEM_SUPORTE.into(), || {
        let aberta = unsafe { &*(cookie as *const Aberta) };
        let tamanho = trancar(&aberta.fonte).tamanho();
        Ok(tamanho
            .and_then(|t| i64::try_from(t).ok())
            .unwrap_or(erro::SEM_SUPORTE.into()))
    })
}

unsafe extern "C" fn parar(cookie: *mut c_void) {
    protegido(0, || {
        if let Some(cancelar) = unsafe { &(*(cookie as *const Aberta)).cancelar } {
            cancelar();
        }
        Ok(0)
    });
}

unsafe extern "C" fn fechar(cookie: *mut c_void) {
    protegido(0, || {
        drop(unsafe { Box::from_raw(cookie as *mut Aberta) });
        Ok(0)
    });
}
