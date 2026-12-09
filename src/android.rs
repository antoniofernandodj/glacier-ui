//! A inicialização do Android, escondida do app.
//!
//! O `NativeActivity` carrega a `cdylib` do app e chama `android_main(app)`. O
//! winit só cria o `EventLoop` no Android com esse `AndroidApp` na mão, e o
//! `iced_winit` publicado não tem por onde recebê-lo — o fork
//! `antoniofernandodj/iced_winit` tem (`iced_winit::android::set_android_app`).
//!
//! O app não escreve nada disto: a macro [`android_main!`](crate::android_main)
//! gera o `android_main` e chama [`init`] e [`reportar_erro`]. O mesmo `run()`
//! serve ao desktop e ao celular.
//!
//! Só existe com a feature `android`, no alvo `android`.

pub use iced_winit::android::AndroidApp;

use std::path::PathBuf;
use std::sync::OnceLock;

/// `filesDir` do app (`/data/data/<pacote>/files`): o único lugar onde ele pode gravar.
/// O diretório de trabalho do processo é `/`, somente leitura, então o caminho relativo
/// que o desktop usa (`~/.local/share/<id>`) não serve — o `storage`, a sessão e o
/// `__data_dir` do Luau ficavam sem onde gravar.
static DADOS: OnceLock<PathBuf> = OnceLock::new();

/// O diretório de dados do app, se o `AndroidApp` já foi registrado.
pub fn diretorio_de_dados() -> Option<PathBuf> {
    DADOS.get().cloned()
}

/// Registra o `AndroidApp` no `iced_winit` e liga o logger do `logcat`.
/// Chamada pela macro, antes de qualquer janela; `tag` é o filtro do
/// `adb logcat -s tag`.
pub fn init(app: AndroidApp, tag: &str) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag(tag),
    );
    log::info!("android_main: iniciando");
    match app.internal_data_path() {
        Some(dir) => {
            log::info!("diretório de dados: {}", dir.display());
            let _ = DADOS.set(dir);
        }
        None => log::warn!("sem internal_data_path: o app não terá onde gravar arquivos"),
    }
    iced_winit::android::set_android_app(app);
}

/// O `run()` do app terminou com erro: no Android não há terminal, então o
/// único lugar onde ele aparece é o `logcat`.
pub fn reportar_erro(erro: &dyn std::fmt::Display) {
    log::error!("o app terminou com erro: {erro}");
}
