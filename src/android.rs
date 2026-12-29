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

/// `filesDir` do app (`/data/data/<pacote>/files`), privado dele. O diretório de
/// trabalho do processo é `/`, somente leitura, então o caminho relativo que o desktop
/// usa (`~/.local/share/<id>`) não serve — o `storage`, a sessão e o `__data_dir` do
/// Luau ficavam sem onde gravar.
static DADOS: OnceLock<PathBuf> = OnceLock::new();
/// `getExternalFilesDir(null)`. Ver [`diretorio_externo`].
static EXTERNO: OnceLock<PathBuf> = OnceLock::new();
/// O `AndroidApp` para ler `content_rect()`/janela na hora de avaliar `safearea`.
static APP: OnceLock<AndroidApp> = OnceLock::new();

/// O diretório de dados do app, se o `AndroidApp` já foi registrado.
pub fn diretorio_de_dados() -> Option<PathBuf> {
    DADOS.get().cloned()
}

/// A pasta do app no armazenamento compartilhado
/// (`/storage/emulated/0/Android/data/<pacote>/files`), para arquivos grandes: vídeos,
/// downloads. Não pede permissão, e o Android a apaga ao desinstalar o app.
///
/// `None` se o `AndroidApp` ainda não foi registrado ou se o armazenamento não estava
/// montado quando o app abriu. O valor é o da abertura: um cartão removido depois não o
/// muda, então quem grava trata o erro. Não guarde segredos aqui: em Androids antigos,
/// outros apps podem ler. Para isso há o [`diretorio_de_dados`].
pub fn diretorio_externo() -> Option<PathBuf> {
    EXTERNO.get().cloned()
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
    match app.external_data_path() {
        Some(dir) => {
            log::info!("diretório externo: {}", dir.display());
            let _ = EXTERNO.set(dir);
        }
        None => log::warn!("sem external_data_path: armazenamento externo indisponível"),
    }
    let _ = APP.set(app.clone());
    iced_winit::android::set_android_app(app);
}

/// Insets reais em px lógicos, lidos do `NativeActivity` na hora da avaliação.
/// `content_rect()` muda em rotação e com o teclado, e o fork do `iced_winit` avisa com um
/// `Resized`. `None` enquanto o sistema não informou a área: ela começa vazia, e contada como
/// está daria um recuo do tamanho da janela.
pub fn insets_reais() -> Option<crate::safearea::Insets> {
    let app = APP.get()?;
    let janela = app.native_window()?;
    let rect = app.content_rect();
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return None;
    }
    let densidade = app.config().density().unwrap_or(160).max(1) as f32 / 160.0;
    let f = |v: i32| v.max(0) as f32 / densidade;
    let w = janela.width().max(0) as f32;
    let h = janela.height().max(0) as f32;
    Some(crate::safearea::Insets {
        left: f(rect.left),
        top: f(rect.top),
        right: ((w - rect.right.max(rect.left) as f32) / densidade).max(0.0),
        bottom: ((h - rect.bottom.max(rect.top) as f32) / densidade).max(0.0),
    })
}

/// Leva o app ao segundo plano, como o botão Início: `Activity.moveTaskToBack(true)`. A tela e o
/// processo ficam, então ele volta onde estava.
pub fn para_o_segundo_plano() {
    let Some(app) = APP.get().cloned() else {
        return;
    };
    app.clone().run_on_java_main_thread(Box::new(move || {
        // SAFETY: o ponteiro é o da VM deste processo.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
        let pedido = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
            let bruta = app.activity_as_ptr() as jni::sys::jobject;
            // SAFETY: a referência global é do `AndroidApp`, vivo aqui; o cast não a libera.
            let activity =
                unsafe { env.as_cast_raw::<jni::refs::Global<jni::objects::JObject>>(&bruta)? };
            env.call_method(
                activity.as_ref(),
                jni::jni_str!("moveTaskToBack"),
                jni::jni_sig!("(Z)Z"),
                &[jni::JValue::Bool(true)],
            )?;
            Ok(())
        });
        if let Err(e) = pedido {
            log::error!("não foi possível ir para o segundo plano: {e}");
        }
    }));
}

/// O `run()` do app terminou com erro: no Android não há terminal, então o
/// único lugar onde ele aparece é o `logcat`.
pub fn reportar_erro(erro: &dyn std::fmt::Display) {
    log::error!("o app terminou com erro: {erro}");
}
