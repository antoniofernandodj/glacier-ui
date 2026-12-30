//! Enquanto um vídeo toca na tela, o computador não apaga a tela nem dorme.
//!
//! Vale para o processo: guarda-se o nome de quem está tocando, e o pedido ao sistema existe
//! enquanto houver algum. Falar com ele pode demorar, então é uma thread que o faz.

use std::collections::HashSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{LazyLock, Mutex};

static TOCANDO: Mutex<Option<HashSet<String>>> = Mutex::new(None);

static PEDIDOS: LazyLock<Option<Sender<bool>>> = LazyLock::new(|| {
    let (envia, recebe) = channel();
    std::thread::Builder::new()
        .name("glacier-video-acordado".into())
        .spawn(move || sistema::atender(recebe))
        .ok()
        .map(|_| envia)
});

/// `nome` passou a precisar da tela acesa, ou deixou de precisar.
pub(super) fn manter(nome: &str, sim: bool) {
    let mut t = super::trancar(&TOCANDO);
    let t = t.get_or_insert_default();
    let antes = !t.is_empty();
    if sim {
        t.insert(nome.to_string());
    } else {
        t.remove(nome);
    }
    // Nos testes não há sistema com quem falar.
    if antes != !t.is_empty()
        && !cfg!(test)
        && let Some(p) = &*PEDIDOS
    {
        let _ = p.send(!t.is_empty());
    }
}

#[cfg(target_os = "linux")]
mod sistema {
    use super::Receiver;
    use zbus::blocking::Connection;

    const DESTINO: &str = "org.freedesktop.ScreenSaver";
    const CAMINHO: &str = "/org/freedesktop/ScreenSaver";

    pub fn atender(pedidos: Receiver<bool>) {
        // O pedido vale enquanto a conexão existir.
        let mut ativo: Option<(Connection, u32)> = None;
        for ligar in pedidos {
            if let Some((c, recibo)) = ativo.take() {
                let _ = c.call_method(
                    Some(DESTINO),
                    CAMINHO,
                    Some(DESTINO),
                    "UnInhibit",
                    &(recibo,),
                );
            }
            if ligar {
                ativo = pedir()
                    .inspect_err(|e| {
                        crate::video::avisar_uma_vez(&format!(
                            "video: a tela pode apagar durante o vídeo, porque a área de trabalho não aceitou o pedido ({e})"
                        ));
                    })
                    .ok();
            }
        }
    }

    fn pedir() -> zbus::Result<(Connection, u32)> {
        let c = Connection::session()?;
        let app = std::env::current_exe()
            .ok()
            .and_then(|p| Some(p.file_stem()?.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "glacier-ui".into());
        let r = c.call_method(
            Some(DESTINO),
            CAMINHO,
            Some(DESTINO),
            "Inhibit",
            &(app, "video"),
        )?;
        let recibo = r.body().deserialize()?;
        Ok((c, recibo))
    }
}

#[cfg(target_os = "windows")]
mod sistema {
    use super::Receiver;
    use windows_sys::Win32::System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    };

    pub fn atender(pedidos: Receiver<bool>) {
        // O estado é da thread que o pede: esta, que vive tanto quanto o app.
        for ligar in pedidos {
            let estado = if ligar {
                ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED
            } else {
                ES_CONTINUOUS
            };
            // SAFETY: não recebe ponteiros.
            unsafe { SetThreadExecutionState(estado) };
        }
    }
}

#[cfg(target_os = "macos")]
mod sistema {
    use super::Receiver;
    use std::process::{Child, Command};

    pub fn atender(pedidos: Receiver<bool>) {
        let mut ativo: Option<Child> = None;
        for ligar in pedidos {
            if let Some(mut c) = ativo.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            if ligar {
                // `-w`: se o app morrer, o `caffeinate` sai junto.
                ativo = Command::new("/usr/bin/caffeinate")
                    .args(["-d", "-i", "-w", &std::process::id().to_string()])
                    .spawn()
                    .ok();
            }
        }
    }
}

/// No Android quem mantém a tela acesa é a janela (fase F9 do plano).
#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
mod sistema {
    pub fn atender(pedidos: super::Receiver<bool>) {
        pedidos.into_iter().for_each(drop);
    }
}
