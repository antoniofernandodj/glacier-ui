// No alvo web a camada Luau não existe (ver `src/luau_web.rs`), e vários itens
// do motor só têm ela como consumidor — os pedidos pendentes de diálogo, os
// `new` de fetch/stream/timer. Eles continuam vivos no nativo; o aviso de código
// morto no wasm seria só ruído.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]
// A documentação aponta para o mecanismo interno de propósito (o "porquê" de um
// item público mora, muitas vezes, num privado): o link para privado é aceito.
#![allow(rustdoc::private_intra_doc_links)]

// No navegador o `std` não tem para onde escrever: `eprintln!`/`println!`
// compilam e a mensagem some. O motor reporta quase todo erro de template por
// `eprintln!`, então na web isso seria uma tela quebrada sem motivo nenhum. Estas
// macros sombreiam as do `std` em todo módulo declarado abaixo delas e mandam o
// texto para o console do navegador.
#[cfg(target_arch = "wasm32")]
macro_rules! eprintln {
    () => {};
    ($($arg:tt)*) => { $crate::web_console(true, &format!($($arg)*)) };
}
#[cfg(target_arch = "wasm32")]
#[allow(unused_macros)]
macro_rules! println {
    () => {};
    ($($arg:tt)*) => { $crate::web_console(false, &format!($($arg)*)) };
}

// Sem a feature, um app que compila para Android falharia mais adiante, num erro
// de linker sobre `android_main`. Melhor dizer o que fazer.
#[cfg(all(target_os = "android", not(feature = "android")))]
compile_error!(
    "para compilar o glacier-ui no Android ligue a feature `android`: \
     glacier-ui = { version = \"…\", features = [\"android\"] } (e veja `glacier_ui::android_main!`)"
);

#[cfg(all(target_os = "android", feature = "android"))]
pub mod android;

/// Gera o ponto de entrada do Android (`android_main`) a partir da função que já
/// roda o app no desktop — o mesmo `run()` serve aos dois alvos.
///
/// ```ignore
/// pub fn run() -> glacier_ui::iced::Result {
///     GlacierDaemon::new().main_template("views/app.gv").run()
/// }
///
/// glacier_ui::android_main!(run);
/// ```
///
/// No Android a macro registra o `AndroidApp` ANTES de qualquer janela (é com
/// ele que o winit cria o `EventLoop`), liga o logger do `logcat` (tag = nome do
/// crate) e chama `run`; um `Err` vai para o log. Em qualquer outro alvo ela não
/// gera nada — pode ficar no `lib.rs` sem `cfg`. Exige a feature `android` e o
/// fork do `iced_winit` no `[patch.crates-io]` do app (ver `src/android.rs`).
#[macro_export]
macro_rules! android_main {
    ($run:path) => {
        #[cfg(target_os = "android")]
        #[unsafe(no_mangle)]
        fn android_main(app: $crate::android::AndroidApp) {
            $crate::android::init(app, env!("CARGO_CRATE_NAME"));
            if let Err(erro) = $run() {
                $crate::android::reportar_erro(&erro);
            }
        }
    };
}

pub mod a11y;
pub mod anchored;
pub mod animated_toggler;
#[doc(hidden)]
pub mod aot;
pub mod app;
mod arrasto;
pub mod asset_source;
pub mod audio;
pub mod bibliotecas;
pub mod blocos;
pub mod builtins;
mod camada;
pub mod canvas;
#[cfg(not(target_arch = "wasm32"))]
pub mod captura;
pub mod charts;
pub mod color_picker;
pub mod component;
pub mod container;
mod ctx_path;
mod ctx_types;
pub mod daemon;
#[cfg(not(target_arch = "wasm32"))]
pub mod desktop_entry;
pub mod dialogs;
mod escondido;
pub mod eval;
pub mod expr;
pub mod external;
#[cfg(not(target_arch = "wasm32"))]
pub mod ferramentas;
pub mod file_dialog;
mod fluxo;
pub mod focus_button;
pub mod fonts;
pub mod forms;
pub mod gauges;
pub mod grid;
pub mod grip;
pub mod gv;
/// Handlers de script e ações de `.gv`, conferidos pelo `glacier check`
/// (Frente 6 do `TODO.md`).
pub mod handlers;
#[cfg(not(target_arch = "wasm32"))]
mod http_client;
pub mod i18n;
mod imagem;
pub mod keys;
mod link_focus;
#[cfg(not(target_arch = "wasm32"))]
pub mod luau;
#[cfg(target_arch = "wasm32")]
#[path = "luau_web.rs"]
pub mod luau;
mod markdown;
#[cfg(not(target_arch = "wasm32"))]
pub mod medida;
pub mod menu;
#[cfg(not(target_arch = "wasm32"))]
pub mod net;
#[cfg(target_arch = "wasm32")]
#[path = "net_web.rs"]
pub mod net;
pub mod otp;
mod overflow;
pub mod panes;
pub mod parser;
mod perf;
pub mod pointer;
#[cfg(not(target_arch = "wasm32"))]
pub mod previa;
pub mod prose;
pub mod render_inputs;
pub mod reveal;
pub mod safearea;
pub mod shapes;
mod single_instance;
mod smooth_scroll;
pub mod spinner;
pub mod style;
pub mod stylesheet;
mod surface;
pub mod textarea;
mod timer;
pub mod toasts;
mod toque;
mod transition;
pub mod tray;
pub mod video;
mod viewmodel;
#[cfg(target_os = "linux")]
mod wayland_activation;
pub mod widget;
pub mod wizard;
mod zoom;

/// Re-exported so a host app can depend on `glacier-ui` alone: `iced` types
/// (`Task`, `Element`, `Theme`, `Font`, ...) and `iced::application` itself
/// are reachable as `glacier_ui::iced::*` without adding `iced` as a
/// separate dependency.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use glacier_markup::tipos;
pub use glacier_markup::{bindings, error};
pub use iced;

/// Re-export of the [`mlua`] crate the engine runs `script` blocks on, so a
/// host app writing a [`luau::LuaExtension`] (bridging Rust functions into the
/// Lua layer) reaches `mlua::Lua`, `mlua::Table`, `mlua::UserData`, … as
/// `glacier_ui::mlua::*` without pinning a matching `mlua` version itself.
#[cfg(not(target_arch = "wasm32"))]
pub use mlua;

pub use external::ExternalSender;
/// Flattened re-exports of the `iced` items a host app's `main`/`App` reach
/// for most often (window setup, layout, messaging), so they can come from
/// `glacier_ui::{..}` directly instead of a separate `use iced::{..}`.
pub use iced::{Element, Font, Point, Size, Subscription, Task, window};

pub use app::GlacierApp;
pub use asset_source::{
    AssetSource, DiskAssets, EmbeddedAssets, EmbeddedDirs, locate_assets_and_chdir,
};
pub use component::{
    BroadcastMessage, Component, Context, ContextVar, DialogAction, Effect, EffectOutcome,
    FetchResult, Nav, Template, WindowSource, WindowSpec,
};
pub use daemon::{DaemonMessage, GlacierDaemon, WindowGeometry};
pub use dialogs::{ButtonRole, DIALOG_CLOSE, DialogButton, DialogIcon, DialogSpec};
pub use error::{Diagnostic, GlacierError, Result};
pub use eval::{
    DIALOG_ACTION_PREFIX, EvalCache, StyleContext, evaluate_node, evaluate_template,
    normalize_bare_directives, process_template, strip_script,
};
pub use forms::{Form, FormBuilder, FormControl, Validator};
/// Reexportado para o `embed_dirs!` expandir no crate do app sem ele depender de `include_dir`.
#[doc(hidden)]
pub use include_dir;
pub use luau::LuauComponent;
#[cfg(not(target_arch = "wasm32"))]
pub use luau::{LuaExtension, register_lua_extension};
pub use parser::{
    AppManifest, AppMeta, ButtonType, DialogMeta, FontDecl, NodeType, ScreenDecl, ScreenMeta,
    ScreenSource, TrayMeta, UiNode,
};
pub use style::Style;
pub use stylesheet::{StyleRule, StyleSheet};
pub use toasts::{ToastKind, ToastSpec};
pub use tray::{
    TrayActions, TrayConfig, TrayHandle, TrayItem, TrayMsg, TrayRequest, notifications_enabled,
    set_notifications_enabled,
};
pub use widget::{EngineMessage, TimeEditKey, render_node};

use gv::parse_markup;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
// `iced::time` e não `std::time`: no nativo são os MESMOS tipos (reexport do
// `web-time`), e no navegador o `Instant::now()`/`SystemTime::now()` do `std`
// panica.
use iced::time::SystemTime;
use std::time::Duration;

/// The XML-to-UI rendering engine.
///
/// **Estado interno encapsulado**: os campos são privados e o acesso passa por
/// métodos ([`GlacierUI::context`], [`GlacierUI::evaluated`],
/// [`GlacierUI::current_screen`], …). Não é cerimônia: metade deles são caches
/// com invariantes acopladas (a árvore avaliada precisa ser jogada fora quando o
/// contexto muda; `stylesheets` e `stylesheet_paths` são paralelos e têm de
/// andar juntos), e um `pub` em cada um convida a quebrá-las de fora sem que o
/// compilador diga nada.
/// A corrotina que está esperando a resposta do diálogo em exibição, e o que
/// devolver a ela — ver [`GlacierUI::dialog_resume`].
#[derive(Debug, Clone)]
struct PendingDialogResume {
    /// O componente cuja corrotina suspendeu (quem recebe o `resume_dialog`).
    owner: String,
    /// O id da corrotina suspensa, alocado pelo `drive` da camada Luau.
    id: u64,
    /// A chave de contexto cujo valor é a resposta, quando o diálogo tem um
    /// campo (`prompt{}`). `None` é o `confirm{}`: a resposta é o booleano do
    /// botão, e não há chave para ler.
    ///
    /// Ler a resposta **no aceite**, e não guardá-la aqui, é o que faz o
    /// diálogo com campo dispensar estado por instância: o valor mora no
    /// contexto o tempo todo, como o de qualquer `textinput`, e este campo
    /// só guarda o endereço dele.
    resume_key: Option<String>,
    /// `true` para o `open_dialog("nome")` do Luau: a resposta é o `value` do
    /// `choice` clicado (`Value`) ou `nil` (`Cancelled`) — nunca um booleano —, e
    /// o rascunho `__dialog.*` só é apagado **depois** de o handler retomado rodar.
    nomeado: bool,
}

pub struct GlacierUI {
    /// Maps a component name (e.g. "perfil") to its XML file path
    registered_components: ContextMap,
    /// Tudo de que a avaliação depende e que o rastreamento por chave de contexto
    /// NÃO enxerga: folhas de estilo, templates parseados e viewport. Atrás de um
    /// portão que conta as mudanças, para o cache de avaliação se invalidar
    /// sozinho — ver [`render_inputs`], que explica por que isto não pode ser um
    /// punhado de campos soltos.
    inputs: render_inputs::RenderInputs,
    /// Árvores **avaliadas** (placeholders substituídos, componentes inlinados),
    /// por nome. Ao contrário de `parsed_templates`, este cache **não** guarda
    /// todos os templates registrados: guarda os que estão de fato em uso — a
    /// tela atual e os fixados por [`GlacierUI::keep_evaluated`]. Ver
    /// [`GlacierUI::reevaluate_all`] para o porquê.
    evaluated_templates: HashMap<String, UiNode>,
    /// Deslocamento de rolagem de cada `scrollable`, pelo `node_id` dele.
    /// Lido pelo render para decidir a janela visível de um `virtualize=`
    /// (ver [`crate::parser::UiNode::virtualize`]); escrito por
    /// [`EngineMessage::Scrolled`], que não dispara reavaliação.
    scroll_offsets: crate::eval::FxMapPub<u64, f32>,
    /// Os widgets **com buffer próprio** encontrados em cada árvore avaliada:
    /// os `value_var` dos `TextArea` e as quatro pontas de cada `ComboEdit`.
    ///
    /// Existe para não varrer a árvore inteira atrás deles a cada reavaliação.
    /// Eram duas varreduras completas — uma por tipo de widget —, ~5% de todo o
    /// trabalho de uma mudança de estado numa lista grande, e quase sempre para
    /// não achar nada: a tela típica não tem `TextArea` nenhum. Agora a coleta
    /// acontece uma vez só, junto da avaliação que produziu a árvore, e uma
    /// árvore reaproveitada não é varrida de novo.
    tree_bindings: HashMap<String, TreeBindings>,
    /// Templates que o app quer manter avaliados além da tela atual (ver
    /// [`GlacierUI::keep_evaluated`]). Vazio no caso comum.
    pinned: std::collections::HashSet<String>,
    /// As chaves de contexto que cada árvore avaliada **lê**, com o valor que
    /// tinham na avaliação. É o que deixa [`GlacierUI::reevaluate_all`] responder
    /// "o que mudou é lido por esta tela?" e não fazer nada quando a resposta é
    /// não — o caso comum quando um snapshot do servidor mexe em dados de uma
    /// view que não está aberta.
    eval_deps: HashMap<String, eval::Deps>,
    /// Subárvores já avaliadas, reaproveitadas entre reavaliações quando nada de
    /// que dependem mudou (ver [`eval::EvalCache`]). É o que faz uma linha de log
    /// nova não reconstruir a sidebar nem as 45 linhas da tabela ao lado.
    eval_cache: eval::EvalCache,
    /// Os containers medidos (`container: true` no `.gss`). Ver [`container`].
    containers: container::Containers,
    /// In-memory context data for state binding
    context_data: ContextMap,
    /// O tipo do valor do widget cuja mensagem está sendo roteada agora (ver
    /// [`widget::EngineMessage::UiInputTyped`]); consumido ao montar o `Context`.
    input_hint: Option<ctx_types::Tag>,
    /// File modification times to support hot reloading
    file_mod_times: HashMap<String, SystemTime>,
    /// O que o `screen` de cada template registrado declarou sobre a janela
    /// (título, tamanho, …), por nome de componente. Só entra quem declarou
    /// alguma coisa — um template sem cabeçalho não ocupa espaço aqui. Quem lê é
    /// o daemon, ao abrir a janela e a cada troca de tela; ver
    /// [`GlacierUI::current_screen_meta`].
    screen_meta: HashMap<String, parser::ScreenMeta>,
    /// Os atributos da **janela principal** declarados no `app(...)` raiz, quando
    /// o motor carregou um manifesto (ver [`GlacierUI::register_app`]). A janela
    /// é do app; o `title` continua sendo da tela.
    app_window: Option<parser::ScreenMeta>,
    /// O `title` que o manifesto deu a uma tela com `src`: ele vence o do
    /// arquivo da tela, inclusive depois do hot-reload dele.
    screen_titles: HashMap<String, String>,
    /// O manifesto carregado por [`GlacierUI::register_app`], para o hot-reload e
    /// para o daemon saber quais nomes são telas do app.
    app_source: Option<AppSource>,
    /// Name of the component currently shown as the active screen
    current_screen: Option<String>,
    /// Navigation history (stack of previous screens) used by `navigate_back`
    history: Vec<String>,
    /// Backspace / `Alt+←` / botão "voltar" do mouse voltam uma tela. Ligado
    /// por padrão; ver [`GlacierUI::back_shortcuts`].
    back_shortcuts: bool,
    /// Registered components (UI + behavior), keyed by component name.
    components: HashMap<String, Box<dyn component::Component>>,
    /// The custom `iced::Theme` loaded via `link(rel = theme)` / `set_style`,
    /// if any. Apps read it through [`GlacierUI::theme`]. When `None`, the
    /// engine falls back to the OS light/dark preference (`system_appearance`).
    custom_theme: Option<iced::Theme>,
    /// A preferência clara/escura do SO (via `iced::system::theme_changes`),
    /// usada por [`GlacierUI::theme`] só quando o app **não** fixou um estilo.
    /// `Unknown` até a primeira consulta / num SO que não informa — aí vale o
    /// default histórico (`Theme::Dark`).
    system_appearance: widget::SystemAppearance,
    /// Path of the loaded theme file, kept for hot-reload.
    theme_path: Option<String>,
    /// O `.gss` cujo `@theme` deu o tema, se algum deu: ele vence um
    /// `link(rel = theme)`, carregado antes ou depois.
    theme_from_gss: Option<String>,
    /// O erro da última avaliação de cada tela que falhou — para o `render`
    /// mostrar a causa em vez de "não avaliado". Ver `reevaluate_all`.
    erros_de_avaliacao: HashMap<String, String>,
    /// Estilos declarados pelo app com `<link rel="style" as="nome"
    /// href="x.gss">`, por nome. A ação `style:<nome>` e o `set_style(nome)` do
    /// Luau procuram aqui antes dos builtin (ver [`style`]).
    app_styles: HashMap<String, AppStyle>,
    /// As folhas de `link(rel = stylesheet, scoped = true)`, por componente dono
    /// — o que o hot-reload vigia. O conteúdo vive em `inputs`, junto dos `style`
    /// do mesmo componente. Ver [`FolhasLocais`].
    folhas_locais: HashMap<String, FolhasLocais>,
    /// Data files loaded via `link(rel = data)`, as `(context key, path)`,
    /// kept for hot-reload.
    data_sources: Vec<(String, String)>,
    /// Stateful `text_editor` buffers for `TextArea` widgets, keyed by binding.
    editors: widget::EditorMap,
    /// Last text each editor pushed into the context, to tell an external context
    /// change (reload editor) from the editor's own edit (leave it alone).
    editor_synced: ContextMap,
    /// Pilha de desfazer/refazer por binding de editor (`TextArea` e
    /// `TextInput` não-`secure`), alimentada em `UiEditorAction` e consumida
    /// pelos itens "Desfazer"/"Refazer" do menu de contexto embutido. Limpa
    /// junto com `editor_synced` quando o binding some da árvore.
    edit_history: HashMap<String, EditHistory>,
    /// Stateful `combo_box::State` buffers for `ComboEdit` widgets, keyed by
    /// `value` binding — same role as `editors` above.
    combos: widget::ComboMap,
    /// Last `ctx[value_var]` each combo itself pushed (own keystroke/selection),
    /// to tell an external context change (rebuild the `State`) from the
    /// combo's own edit (leave the in-progress `State` alone) — same idea as
    /// `editor_synced`.
    combo_synced: ContextMap,
    /// Version of the `options` list (`ContextMap::versao`) synced into each combo's `State`, keyed by the
    /// same `value` binding. A `ComboEdit`'s option list changing (e.g. a
    /// new saved server added) needs a rebuild even when `value` didn't.
    combo_options_synced: HashMap<String, Option<u64>>,
    /// The reorderable list drag in progress, if any — outside the Context
    /// (like `editors` above) because it's transient render/interaction state,
    /// not something a host app's `Component::update` should see or persist.
    drag: Option<DragState>,
    /// The modal dialog currently in exhibition (see [`dialogs`]), if any.
    /// [`GlacierUI::render_current`] overlays it on top of the active
    /// screen; [`GlacierUI::dispatch`] clears it on a button click or a
    /// dismissible backdrop click.
    dialog: Option<dialogs::DialogSpec>,
    /// Quando o diálogo em exibição é **suspensivo** (um `confirm{}`/`prompt{}`
    /// da camada Lua — ver [`component::DialogAction::ShowResumable`]), guarda
    /// quem retomar e com o quê. Um clique num botão (ou dismiss) retoma essa
    /// corrotina em vez de despachar a `action` do botão como ação normal.
    /// `None` quando o diálogo veio de um `Component::update` Rust ou de um
    /// `dialog` declarativo — os dois roteiam por `action`.
    dialog_resume: Option<PendingDialogResume>,
    /// O nome do corpo que o diálogo em exibição mantém **avaliado** (ver
    /// [`GlacierUI::fixa_corpo_do_dialogo`]).
    ///
    /// Guardado à parte do `dialog` porque o fechamento zera o `dialog`
    /// **antes** de ler a resposta, e a soltura precisa acontecer depois — sem
    /// este campo não haveria de onde tirar o nome nessa hora.
    dialog_body_fixado: Option<String>,
    /// O menu bar dropdown / menu de contexto atualmente aberto (ver
    /// [`menu`]), se houver — singleton, como `dialog`: abrir qualquer menu
    /// (ou outro diferente) substitui este. Nenhum pré-requisito de "estado
    /// por instância" (`PLANO_WIDGETS.md` §3) se aplica aqui — só um
    /// menu/cascata pode estar aberto por vez no app inteiro, como diálogos
    /// reais de SO desktop. [`GlacierUI::render_current`] o sobrepõe por
    /// cima de tudo (inclusive diálogo e toasts); [`GlacierUI::dispatch`] o
    /// fecha num clique-fora, Escape, ou ao clicar um `MenuItem` folha.
    active_menu: Option<menu::ActiveMenuState>,
    /// Os `lazy_import` declarados, por alias (ver [`GlacierUI::importa_lazy`]).
    lazy_imports: HashMap<String, LazyImport>,
    /// `import_component` pedido num `init`: atendido com os outros efeitos dele.
    imports_pendentes: Vec<(String, component::PendingImport)>,
    /// Liga o menu de contexto embutido dos campos de texto (botão direito).
    /// `true` por default; um app o desliga chamando
    /// [`GlacierUI::set_input_context_menu`] no seu `setup` — o que também
    /// dispensa o rastreio de cursor que a âncora do menu exige.
    input_context_menu: bool,
    /// Última posição de cursor conhecida (espaço da janela), atualizada por
    /// um listener global de movimento do mouse (ver `cursor_from_event`).
    /// Serve só de âncora para o próximo `OpenMenuBarDropdown`/
    /// `OpenContextMenu` — ver o comentário em
    /// [`widget::EngineMessage::CursorMoved`].
    last_cursor_pos: iced::Point,
    /// Toasts currently in exhibition (see [`toasts`]), oldest first.
    /// [`GlacierUI::render_current`] overlays them on top of the active
    /// screen (and the dialog, if any); each expires on its own once
    /// [`GlacierUI::toast_subscription`]'s tick notices its `duration` has
    /// elapsed since `shown_at`, or earlier if its "×" is clicked
    /// ([`widget::EngineMessage::ToastDismiss`]).
    toasts: Vec<ActiveToast>,
    /// Monotonically increasing id handed to the next [`GlacierUI::show_toast`]
    /// call, so two toasts with identical content still have distinct
    /// identities to dismiss/expire independently.
    next_toast_id: u64,
    /// Long-lived streams (`sse`/`websocket`) a component's Lua asked to open,
    /// keyed by `(owner, id)`. [`GlacierUI::subscription`] turns each into an
    /// `iced::Subscription`, so inserting/removing here starts/stops the actual
    /// connection on the next runtime re-evaluation.
    active_streams: HashMap<(String, u64), component::StreamRequest>,
    /// `fetch` e `after`/`every` que um `init` pediu: o `init` roda ao registrar o
    /// componente, antes de existir um loop de tarefas, então eles esperam aqui até o
    /// daemon abrir a janela e chamar [`GlacierUI::take_init_tasks`].
    #[allow(clippy::type_complexity)]
    init_pendente: Vec<(
        String,
        Vec<component::PendingFetch>,
        Vec<component::PendingTimer>,
        Vec<component::Effect>,
    )>,
    /// Outbound command channels for live WebSocket streams, keyed the same way.
    /// Populated when a stream signals [`net::StreamEvent::Ready`]; used to
    /// deliver `conn:send`/`conn:close` to the connection task.
    stream_senders: HashMap<(String, u64), net::WsSender>,
    /// Names of the components the lib registers itself in [`GlacierUI::new`]
    /// (see [`crate::builtins`]). They live in the same name space as app
    /// components, so this set lets an explicit app `import` of the same name
    /// override the builtin instead of being skipped by the "already loaded"
    /// guard in [`GlacierUI::load_imports`]. A name is dropped from the set once
    /// the app overrides it.
    builtin_component_names: std::collections::HashSet<String>,
    /// `app(imports = local)` (Frente 11 do `TODO.md`): o nome dado por um import
    /// vale só no arquivo que importou. O componente é registrado pela chave
    /// interna `Nome@arquivo` ([`chave_de_import`]) e as tags do arquivo são
    /// reescritas para ela; quem usa `Nome` sem importar não acha nada.
    imports_locais: bool,
    /// Os imports **não globais** do `resources` do `app.gv`: valem para as telas
    /// escritas dentro dele (o mesmo arquivo), não para as de outro arquivo.
    aliases_do_app: HashMap<String, String>,
    /// Nomes de componentes 100%-script — instalados via
    /// [`luau::LuauComponent::from_file_with`]
    /// em [`GlacierUI::register_component_inner`] (registro inicial) ou em
    /// [`GlacierUI::check_reload`] (quando um `script` é acrescentado a um
    /// componente que nasceu sem ele), sem nenhum `Component` Rust por baixo
    /// (`inner: None`). É o marcador que [`GlacierUI::check_reload`] usa —
    /// junto com a ausência de entrada em `self.components` — para saber
    /// quando é seguro (re)instalar o `script` do zero: um componente Lua
    /// criado via [`luau::LuauComponent::wrap`] (Rust + `script` por cima,
    /// via [`GlacierUI::register`]) guarda um `inner` que o motor não tem como
    /// reconstruir aqui fora, então fica de fora deste conjunto e o
    /// hot-reload dele continua só no markup, como já era.
    script_only_components: std::collections::HashSet<String>,
    /// Os ViewModels por componente: `nome → declaração lida do `.vm.luau`` que o
    /// arquivo declarou em `viewmodel(src = …)` (no nível do component). É o que
    /// [`GlacierUI::route_to_owner`] consulta para decidir se uma ação
    /// `Comp@@<inst>::adicionar` é um COMANDO do ViewModel (e então o `Context` leva
    /// a componente e a instância, para a VM da tela montar o `vm` daquela instância)
    /// ou um handler global da tela, como sempre foi. Ver `docs/PLANO_VIEWMODEL.md`.
    viewmodels: HashMap<String, std::sync::Arc<crate::viewmodel::Declaracao>>,
    /// As instâncias montadas pela última avaliação, por dono (`Comp@@<inst>`): as
    /// props resolvidas com tipo de cada uma. É o que dá `vm.props.x` o valor e o tipo
    /// que a view passou — e, na G2, o que `reset_on` compara e o que decide quem
    /// ainda está montado para receber `init` e os derivados.
    instancias_montadas: HashMap<String, component::PropsMontadas>,
    /// Os donos que cada template reportou na última vez em que foi AVALIADO — o que
    /// permite trocar as instâncias de um deles sem tocar nas dos outros (um template
    /// pulado pelo cache de dependências conserva as suas). Ver
    /// [`GlacierUI::instancias_montadas`].
    instancias_por_template: HashMap<String, Vec<String>>,
    /// O `mtime` visto por [`GlacierUI::check_reload`] em cada `.vm.luau` em uso. É o
    /// que faz editar o módulo de um ViewModel recarregar a componente dele — o
    /// arquivo `.gv` em si não mudou, e sem esta tabela nada perceberia.
    vm_mod_times: HashMap<String, SystemTime>,
    /// O estado da montagem de cada instância de ViewModel: as props da última passada (é
    /// o que `reset_on` compara) e se o `init` dela já rodou. Uma por dono (`Comp@@inst`).
    /// Desmontar não apaga daqui — o id de instância é um hash do nó, e a memória de mais
    /// de mil reordenações de lista é o preço de não ter de varrer a árvore para limpar.
    vm_montagem: HashMap<String, VmMontagem>,
    /// As instâncias com `queries` que estão na tela, e o componente cuja VM as roda: é
    /// quem tem de cancelar o pedido em voo quando a instância sai.
    consultas_vivas: HashMap<String, String>,
    /// Ligado durante a passada: a própria passada reavalia (para os efeitos do `init`
    /// terem para onde ir), e sem isto a reavaliação recursaria na estabilização.
    vm_estabilizando: std::cell::Cell<bool>,
    /// Nenhum código do app roda: nem `script`, nem `init`, nem comando de ViewModel. É
    /// o modo da prévia (ver [`crate::previa`]).
    sem_codigo: bool,
    /// Nomes registrados por uma **declaração local** — o
    /// `component(name = X)` de um `resources` (ver
    /// [`crate::parser::NodeType::Define`]).
    ///
    /// Existe por causa do hot-reload. A regra de instalação é a mesma do
    /// `import` ("o nome está livre?"), e no *reload* o nome nunca está: ele
    /// foi tomado pela versão anterior da própria declaração, e editar o corpo
    /// não teria efeito nenhum. Este conjunto responde a pergunta que falta —
    /// *este nome é meu?* — e é o que separa "reescrever a minha declaração"
    /// de "atropelar o componente de verdade que o app registrou".
    defined_components: std::collections::HashSet<String>,
    /// As molduras dos `dialog(name = "…")` declarados no markup (Onda 8),
    /// prontas para virar o `self.dialog` quando a ação `dialog:nome` chegar.
    ///
    /// O **corpo** de cada um não está aqui: ele foi instalado como um template
    /// comum, sob o mesmo nome, por [`GlacierUI::load_defines`] — que é o que
    /// permite `render(nome)` montá-lo sem saber que aquilo é um diálogo. Este
    /// mapa guarda só o que emoldura: título, ícone, mensagem e botões.
    dialog_defs: HashMap<String, dialogs::DialogSpec>,
    /// Identidade única deste motor entre todos os motores do processo (um por
    /// janela no modelo daemon). Dobrada na [`net::StreamKey`] para que streams
    /// de janelas distintas não colidam como o mesmo recipe do iced. Ver
    /// [`GlacierUI::subscription`].
    engine_id: u64,
    /// Janelas novas pedidas por componentes deste motor (via
    /// [`component::Context::open_window`]), já resolvidas de
    /// [`component::WindowSource::Named`] para `File`. O daemon as consome com
    /// [`GlacierUI::take_pending_windows`] após cada `dispatch` e as abre.
    pending_windows: Vec<component::WindowSpec>,
    /// Broadcasts pedidos por componentes deste motor (via
    /// [`component::Context::broadcast`]). O daemon os consome com
    /// [`GlacierUI::take_pending_broadcasts`] após cada `dispatch` e os entrega
    /// às outras janelas.
    pending_broadcasts: Vec<component::BroadcastMessage>,
    /// `app.emit(...)` desta janela, entregue antes da reavaliação.
    pending_app_events: Vec<component::BroadcastMessage>,
    /// `true` quando um componente deste motor pediu para fechar a própria
    /// janela (via [`component::Context::close_window`]). O daemon o consome com
    /// [`GlacierUI::take_close_requested`] após cada `dispatch` e fecha a janela.
    pending_close_self: bool,
    /// Pedido de minimizar ou restaurar a própria janela, consumido pelo daemon.
    pending_minimize_self: Option<component::MinimizeRequest>,
    /// Pedido de entrar ou sair da tela cheia, consumido pelo daemon.
    pending_fullscreen_self: Option<component::FullscreenRequest>,
    /// O `id` do nó que ocupa a janela na tela cheia (`window.fullscreen("palco")`), e a cópia
    /// dele que se desenha enquanto ela dura.
    palco: Option<String>,
    no_palco: Option<UiNode>,
    /// Os `video` desta janela, por nome (ver [`video`]).
    videos: HashMap<String, video::Ligado>,
    /// Dentro de `on_enter`/`on_leave`: pedidos de navegação são ignorados.
    in_lifecycle: bool,
    /// Coalescência de reavaliação para eventos de stream de alta frequência
    /// (`sse`/`websocket`). Reavaliar TODOS os templates a cada mensagem de
    /// stream é O(templates) por mensagem e, sob um stream verborrágico (ex.:
    /// logs de container a centenas de linhas/s), satura a thread da UI. Em vez
    /// disso, a cada mensagem de stream o contexto é aplicado (barato) mas a
    /// reavaliação é limitada a ~[`STREAM_REEVAL_INTERVAL`]: se o intervalo já
    /// passou, reavalia na hora; senão só marca `pending_reeval` e o resíduo é
    /// escoado no próximo tick de `ToastTick` (ver `prune_expired_toasts`
    /// call-site) ou na próxima mensagem elegível. Ações do usuário (clique,
    /// submit, navegação) NÃO passam por aqui — reavaliam sempre na hora.
    pending_reeval: bool,
    /// Instante da última reavaliação disparada por mensagem de stream, base do
    /// throttle acima. `None` = nunca (primeira mensagem reavalia na hora).
    last_stream_reeval: Option<iced::time::Instant>,
    /// De onde os assets (templates, estilos, tema/dados, scripts Luau e
    /// binários SVG/imagem) são lidos. O default [`DiskAssets`] lê do disco
    /// (comportamento histórico, com hot-reload); um consumidor pode injetar
    /// uma fonte embutida via [`GlacierUI::with_asset_source`] /
    /// [`GlacierDaemon::assets`] para um binário standalone. Ver
    /// [`asset_source`].
    assets: Arc<dyn AssetSource>,
}

/// A marca que o `app_reset()` do prelúdio deixa no contexto: a próxima passada de
/// montagem esquece as instâncias de ViewModel, e o `init` de cada uma roda de novo.
pub(crate) const APP_RESET: &str = "__glacier_app_reset";

/// As chaves de estado de uma instância que ainda não existem, com o valor declarado e o tipo.
pub(crate) fn padroes_que_faltam(
    declaracao: &viewmodel::Declaracao,
    inst: &str,
    contexto: &ContextMap,
) -> Vec<(String, String, Option<ctx_types::Tag>)> {
    let mut faltam = Vec::new();
    for campo in &declaracao.estado {
        let chave = format!("{}{inst}.{}", gv::PREFIXO_ESTADO, campo.nome);
        if !contexto.contains_key(&chave) {
            // O mesmo tipo com que o estado é declarado: uma lista padrão semeada como
            // texto faria `#vm.itens` contar caracteres.
            let tag = match campo.tipo.as_str() {
                "bool" => Some(ctx_types::Tag::Bool),
                "number" => Some(ctx_types::Tag::Number),
                "list" | "object" => Some(ctx_types::Tag::Json),
                _ => None,
            };
            let valor = if tag.is_some() {
                campo.default.trim()
            } else {
                &campo.default
            };
            faltam.push((chave, valor.to_string(), tag));
        }
    }
    for c in &declaracao.consultas {
        let chave = format!("{}{inst}.{}", gv::PREFIXO_ESTADO, c.nome);
        if !contexto.contains_key(&chave) {
            let inicial = viewmodel::CONSULTA_INICIAL.to_string();
            faltam.push((chave, inicial, Some(ctx_types::Tag::Json)));
        }
    }
    faltam
}

/// O que o motor lembra de cada instância de ViewModel montada: as props da última
/// passada — é o que `reset_on` compara, e a presença da chave já diz que o `init` dela
/// rodou. Ver [`GlacierUI::vm_montagem`].
#[derive(Debug, Clone)]
struct VmMontagem {
    props: component::PropsMontadas,
    /// O que o último cálculo desta instância leu. `None` = não se sabe (primeira
    /// passada, erro, recarga do módulo): a passada seguinte roda sem pular.
    deps: Option<component::DepsDaInstancia>,
}

impl VmMontagem {
    /// Nada que o último cálculo leu mudou desde então: rodar a passada de novo daria
    /// o mesmo resultado, e o espelho do contexto inteiro com Lua ao redor não precisa
    /// existir. `false` na dúvida.
    fn em_dia(&self, props: &component::PropsMontadas, dados: &ctx_types::ContextMap) -> bool {
        let Some(deps) = &self.deps else {
            return false;
        };
        if deps.le_props && self.props != *props {
            return false;
        }
        deps.chaves
            .iter()
            .all(|(chave, valor)| dados.get(chave) == valor.as_ref())
    }
}

/// Intervalo mínimo entre reavaliações disparadas por mensagens de stream
/// (`sse`/`websocket`). ~30fps: rápido o bastante para logs vivos parecerem
/// contínuos, lento o bastante para o custo de reavaliar os templates não
/// saturar a UI sob rajada. Ver [`GlacierUI::pending_reeval`].
const STREAM_REEVAL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(33);

/// Contador global que dá a cada [`GlacierUI::new`] um `engine_id` único no
/// processo (ver [`GlacierUI::engine_id`]).
static NEXT_ENGINE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A [`toasts::ToastSpec`] actually in exhibition: the spec plus the
/// engine-assigned identity and the instant it was shown, needed to dismiss
/// it individually and to tell when it has expired.
struct ActiveToast {
    id: u64,
    spec: toasts::ToastSpec,
    shown_at: iced::time::Instant,
}

/// Reserved context key holding the reorder-key of the item currently being
/// dragged (set on `DragStart`, cleared on `DragEnd`). A reorderable list's
/// for-each expansion compares each item's key against it and injects a
/// per-item `{var}.__dragging` = `"true"`/`"false"` flag, so templates can
/// visually distinguish the grabbed row without any cursor tracking.
pub(crate) const DRAG_KEY_CONTEXT: &str = "__drag_key";

/// One `form_control` inside a `Form` with declarative validation, as
/// gathered from the evaluated tree by [`GlacierUI::collect_form_rules`] when
/// the form is submitted.
struct FormFieldRules {
    /// The control name — also its context key.
    name: String,
    /// The raw `rules="..."` string (`""` for a rule-less control that only
    /// rides along because a sibling has rules).
    rules: String,
    /// The raw `pattern="..."` regex, kept separate from `rules`.
    pattern: Option<String>,
    /// The `msg="..."` override shown for whichever rule fails first.
    msg: Option<String>,
}

/// A single `form_control` with `rules`, indexed by [`collect_tree_bindings`]
/// so the on-change path can clear its error (`validate_on="submit"`) or
/// re-check it (`validate_on="change"`) without re-walking the tree.
#[derive(Clone)]
struct FormFieldLive {
    name: String,
    error_key: String,
    validate_on: String,
    rules: String,
    pattern: Option<String>,
    msg: Option<String>,
}

/// Runs one field's `rules` (+ `pattern`, + `fn:` rules via the component)
/// against `value` and returns the message to show — `""` when it passes, the
/// field's `msg` override otherwise (falling back to the built-in text). Used
/// by the on-change path in `validate_on="change"` mode.
fn validate_field_once(
    ff: &FormFieldLive,
    value: &str,
    comp: &mut dyn component::Component,
    ctx: &mut component::Context,
) -> String {
    let mut builtin = Vec::new();
    let mut scripts = Vec::new();
    for v in forms::Validator::parse_rules(&ff.rules).unwrap_or_default() {
        match v {
            forms::Validator::Script(n) => scripts.push(n),
            other => builtin.push(other),
        }
    }
    if let Some(p) = &ff.pattern {
        builtin.push(forms::Validator::Pattern(p.clone()));
    }
    let mut control = forms::FormControl::with_validators(&ff.name, "", builtin);
    control.set_value(value);
    let mut first = control.errors().first().cloned();
    if first.is_none() {
        for rn in &scripts {
            if let Some(m) = comp.validate_field(rn, value, ctx) {
                first = Some(m);
                break;
            }
        }
    }
    match first {
        Some(builtin_msg) => ff.msg.clone().unwrap_or(builtin_msg),
        None => String::new(),
    }
}

/// Recursive worker for [`GlacierUI::collect_form_rules`]. Sets `any_rules` the
/// first time it sees a control carrying `rules`/`pattern`.
fn collect_form_rules_walk(
    node: &UiNode,
    scope: &str,
    out: &mut Vec<FormFieldRules>,
    any_rules: &mut bool,
) {
    if node.form_scope() == Some(scope)
        && let Some(name) = node.form_control()
    {
        let rules = node.rules().unwrap_or("").to_string();
        let pattern = node.form_pattern().map(str::to_string);
        if !rules.is_empty() || pattern.is_some() {
            *any_rules = true;
        }
        out.push(FormFieldRules {
            name: name.to_string(),
            rules,
            pattern,
            msg: node.form_msg().map(str::to_string),
        });
    }
    for child in &node.children {
        collect_form_rules_walk(child, scope, out, any_rules);
    }
}

/// State of an in-progress drag-and-drop reorder (see `UiNode::drag_*` /
/// `EngineMessage::DragStart|DragHover|DragEnd`). `order` is mutated live as
/// the cursor moves over other items, so the list visually reflows as you
/// drag; `dragging` (the grabbed item's identity) stays fixed throughout.
struct DragState {
    list: String,
    reorder_key: String,
    on_reorder: String,
    order: Vec<String>,
    dragging: String,
}

/// Histórico de desfazer/refazer de **um** campo de texto apoiado num
/// `text_editor` (`TextArea` e `TextInput` não-`secure`).
///
/// Nenhum dos dois widgets do iced 0.14 tem pilha de undo; esta é a do motor.
/// `undo` guarda estados anteriores (o mais recente no fim); `redo` os que
/// foram desfeitos. `record` coalesce: digitação corrida entra num snapshot
/// só, e um snapshot novo abre a cada pausa (`COALESCE`) ou a cada edição que
/// não seja inserção simples (paste/backspace/delete/clear).
#[derive(Default)]
struct EditHistory {
    undo: Vec<String>,
    redo: Vec<String>,
    last_edit_at: Option<iced::time::Instant>,
}

impl EditHistory {
    /// Janela de coalescência: teclas dentro dela agrupam no mesmo passo de undo.
    const COALESCE: std::time::Duration = std::time::Duration::from_millis(400);
    /// Teto da pilha — um editor muito editado não pode crescer sem limite.
    const CAP: usize = 100;

    /// Registra `prev` (o valor ANTES da edição atual) como um ponto de
    /// desfazer, se a coalescência não o absorver. `structural` força um
    /// snapshot novo (paste/backspace/delete/limpar). Toda edição zera o `redo`.
    fn record(&mut self, prev: &str, structural: bool) {
        let now = iced::time::Instant::now();
        let coalesce = !structural
            && self
                .last_edit_at
                .is_some_and(|t| now.duration_since(t) < Self::COALESCE);
        self.last_edit_at = Some(now);
        if !coalesce && self.undo.last().map(String::as_str) != Some(prev) {
            self.undo.push(prev.to_string());
            if self.undo.len() > Self::CAP {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }

    /// Move `current` para o `redo` e devolve o estado anterior a restaurar.
    fn undo(&mut self, current: &str) -> Option<String> {
        let prev = self.undo.pop()?;
        self.redo.push(current.to_string());
        self.last_edit_at = None;
        Some(prev)
    }

    /// Inverso de [`EditHistory::undo`].
    fn redo(&mut self, current: &str) -> Option<String> {
        let next = self.redo.pop()?;
        self.undo.push(current.to_string());
        self.last_edit_at = None;
        Some(next)
    }
}

impl Default for GlacierUI {
    fn default() -> Self {
        Self::new()
    }
}

/// O contexto do motor: as chaves que o markup interpola e que o app escreve,
/// cada uma com o seu tipo (Frente 1 do `TODO.md`). Ver [`ctx_types`].
///
/// Para quem usa: `get`, `insert`, `contains_key`, `iter` e companhia são os de
/// um mapa de texto; o tipo é `value`/`insert_value`. Desde a 0.171 deixou de
/// ser um `HashMap<String, String>`: quem anotava o tipo assim passa a escrever
/// `ContextMap` (ou `ContextMap::from(hashmap)`).
pub use ctx_types::{ContextMap, Value};

impl GlacierUI {
    /// Creates a new, empty GlacierUI instance
    pub fn new() -> Self {
        let mut ui = Self {
            registered_components: ContextMap::default(),
            screen_meta: HashMap::default(),
            app_window: None,
            screen_titles: HashMap::default(),
            app_source: None,
            folhas_locais: HashMap::default(),
            inputs: render_inputs::RenderInputs::default(),
            evaluated_templates: HashMap::default(),
            scroll_offsets: Default::default(),
            tree_bindings: HashMap::default(),
            pinned: std::collections::HashSet::new(),
            eval_deps: HashMap::default(),
            eval_cache: eval::EvalCache::default(),
            containers: Default::default(),
            context_data: ContextMap::default(),
            input_hint: None,
            file_mod_times: HashMap::default(),
            current_screen: None,
            history: Vec::new(),
            back_shortcuts: true,
            components: HashMap::default(),
            custom_theme: None,
            system_appearance: widget::SystemAppearance::Unknown,
            theme_path: None,
            theme_from_gss: None,
            erros_de_avaliacao: HashMap::new(),
            app_styles: HashMap::default(),
            data_sources: Vec::new(),
            editors: HashMap::default(),
            editor_synced: ContextMap::default(),
            edit_history: HashMap::default(),
            combos: HashMap::default(),
            combo_synced: ContextMap::default(),
            combo_options_synced: HashMap::default(),
            drag: None,
            dialog: None,
            dialog_resume: None,
            dialog_body_fixado: None,
            active_menu: None,
            lazy_imports: HashMap::new(),
            imports_pendentes: Vec::new(),
            input_context_menu: true,
            last_cursor_pos: iced::Point::ORIGIN,
            toasts: Vec::new(),
            next_toast_id: 0,
            active_streams: HashMap::default(),
            init_pendente: Vec::new(),
            stream_senders: HashMap::default(),
            builtin_component_names: std::collections::HashSet::new(),
            imports_locais: false,
            aliases_do_app: HashMap::new(),
            script_only_components: std::collections::HashSet::new(),
            viewmodels: HashMap::default(),
            instancias_montadas: HashMap::default(),
            instancias_por_template: HashMap::default(),
            vm_mod_times: HashMap::default(),
            vm_montagem: HashMap::default(),
            consultas_vivas: HashMap::default(),
            vm_estabilizando: const { std::cell::Cell::new(false) },
            sem_codigo: false,
            defined_components: std::collections::HashSet::new(),
            dialog_defs: HashMap::new(),
            engine_id: NEXT_ENGINE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            pending_windows: Vec::new(),
            pending_broadcasts: Vec::new(),
            pending_app_events: Vec::new(),
            pending_close_self: false,
            pending_minimize_self: None,
            pending_fullscreen_self: None,
            palco: None,
            no_palco: None,
            videos: HashMap::new(),
            in_lifecycle: false,
            pending_reeval: false,
            last_stream_reeval: None,
            assets: Arc::new(asset_source::DiskAssets),
        };
        // `__data_dir`: o diretório de dados do app (o `app(id)` ou o
        // `.storage_dir(...)`), para o script gravar arquivos seus — cache de
        // imagem, downloads — no mesmo lugar que a geometria e o `storage`.
        // Semeado aqui, antes de qualquer `init`, porque o script roda já no
        // registro do componente.
        if let Some(dir) = crate::luau::storage_root() {
            ui.context_data
                .insert("__data_dir".to_string(), dir.to_string_lossy().into_owned());
        }
        perf::fase(perf::Fase::Embutidos, || ui.register_builtins());
        ui
    }

    /// Swaps the [`AssetSource`] this engine reads templates, stylesheets,
    /// theme/data JSON, Luau scripts and binary (SVG/image) assets from.
    ///
    /// The default is [`DiskAssets`] (filesystem, with hot-reload). Inject an
    /// embedded source here — typically only in release builds — to make a
    /// standalone binary that carries its assets and reads nothing from disk.
    /// [`GlacierDaemon::assets`] calls this on every per-window engine.
    pub fn with_asset_source(mut self, assets: Arc<dyn AssetSource>) -> Self {
        self.assets = assets;
        self
    }

    /// Semeia o viewport desta janela **antes** da primeira renderização.
    ///
    /// O motor só fica sabendo do tamanho pelo evento `Resized` (o listener
    /// `viewport_from_event`, ligado pelo daemon), que o iced não emite para a
    /// janela recém-criada. Sem isto, a primeira tela de um app responsivo é
    /// avaliada no default do `RenderInputs` (1280×800) seja qual for o tamanho
    /// declarado no `app`/`screen` ou lembrado da sessão anterior: a faixa errada
    /// fica visível até o primeiro resize, e quem abre uma janela de 500 px
    /// recebe o layout de desktop. Quem conhece o tamanho de abertura é o daemon
    /// — ele monta as `window::Settings` antes de o motor renderizar.
    ///
    /// Um `Resized` posterior ainda manda: aqui só se elimina o frame errado.
    pub fn set_viewport(&mut self, width: f32, height: f32) {
        if self.inputs.set_viewport((width, height)) {
            let _ = self.reevaluate_all();
        }
    }

    /// Registra os componentes que a lib traz embutidos (ver [`crate::builtins`])
    /// para que fiquem disponíveis por tag em qualquer template, sem o app
    /// precisar `register`á-los — é o que torna `Badge` "sempre disponível",
    /// como uma primitiva.
    ///
    /// Roda dentro de [`GlacierUI::new`], antes de `self` retornar. Usa
    /// [`GlacierUI::install_component`]. O template só é parseado quando alguém o usa, e
    /// uma vez por processo ([`builtins::template`]).
    fn register_builtins(&mut self) {
        // Cada builtin responde só pelo nome em minúsculas (`groupbox`), como
        // toda primitiva — ver `builtins::builtin_aliases`.
        for (chave, folha) in builtins::folhas() {
            self.inputs.install_stylesheet(chave.clone(), folha.clone());
        }
        let todos = builtins::builtin_aliases();
        for comp in todos {
            let name = comp.name().to_string();
            // O template não passa pelo registro: é parseado quando alguém o usa.
            self.install_component(&name, comp);
            self.builtin_component_names.insert(name);
        }
    }

    /// The current `iced::Theme`: the one loaded via `link(rel = theme)` /
    /// `set_style` if present; otherwise the OS light/dark preference
    /// (`Theme::Light`/`Theme::Dark`), falling back to `Theme::Dark` while that
    /// preference is unknown. Wire it into your app with
    /// `iced::application(...).theme(|app| app.motor.theme())` — and feed
    /// `GlacierUI::subscription` so `iced::system::theme_changes` keeps it live.
    pub fn theme(&self) -> iced::Theme {
        if let Some(t) = &self.custom_theme {
            return t.clone();
        }
        match self.system_appearance {
            widget::SystemAppearance::Light => iced::Theme::Light,
            widget::SystemAppearance::Dark | widget::SystemAppearance::Unknown => iced::Theme::Dark,
        }
    }

    /// Liga/desliga o menu de contexto embutido dos campos de texto (botão
    /// direito com desfazer/refazer/recortar/copiar/apagar/selecionar tudo/
    /// limpar tudo). Ligado por default. Desligar também dispensa o rastreio de
    /// cursor que a âncora do menu exige — útil num app que prefira o seu
    /// próprio `ContextMenu`. Chame no `setup` da janela (o hook recebe
    /// `&mut GlacierUI`); vale a partir da próxima reavaliação.
    pub fn set_input_context_menu(&mut self, on: bool) {
        self.input_context_menu = on;
    }

    /// `true` se o menu de contexto embutido dos campos está ligado (o default).
    pub fn input_context_menu_enabled(&self) -> bool {
        self.input_context_menu
    }

    /// Registra a preferência clara/escura do SO (chamado pelo daemon a partir
    /// de `iced::system::theme` / `theme_changes`). Só afeta o tema efetivo
    /// quando o app não fixou um estilo — ver [`GlacierUI::theme`].
    pub fn set_system_appearance(&mut self, appearance: widget::SystemAppearance) {
        self.system_appearance = appearance;
    }

    // ── Acesso ao estado (os campos são privados; ver o doc do struct) ───────

    /// Todo o contexto, só leitura. Para uma chave só, [`GlacierUI::get_data`].
    pub fn context(&self) -> &ContextMap {
        &self.context_data
    }

    /// Nome da tela ativa, se houver.
    pub fn current_screen(&self) -> Option<&str> {
        self.current_screen.as_deref()
    }

    /// Liga ou desliga os atalhos de "voltar uma tela" (Backspace, `Alt+←` e o
    /// botão "voltar" do mouse). Ligados por padrão; um app em que o Backspace
    /// não deve navegar (um wizard, por exemplo) os desliga. O botão Voltar do Android, então,
    /// só fecha menu e diálogo, e fora deles leva o app ao segundo plano.
    pub fn back_shortcuts(&mut self, enabled: bool) {
        self.back_shortcuts = enabled;
    }

    /// Pilha de navegação (telas anteriores), da mais antiga para a mais recente.
    pub fn history(&self) -> &[String] {
        &self.history
    }

    /// O diálogo modal em exibição, se houver.
    pub fn dialog(&self) -> Option<&dialogs::DialogSpec> {
        self.dialog.as_ref()
    }

    /// O tema carregado por `link(rel = theme)`, se houver. Para o tema
    /// *efetivo* (com o default), use [`GlacierUI::theme`].
    pub fn custom_theme(&self) -> Option<&iced::Theme> {
        self.custom_theme.as_ref()
    }

    /// Os `.gss` globais carregados, em ordem de prioridade crescente.
    pub fn stylesheets(&self) -> &[stylesheet::StyleSheet] {
        self.inputs.stylesheets()
    }

    /// As chaves que a última avaliação de `name` leu (para o teste de [`aot`]).
    #[doc(hidden)]
    pub fn dependencias(&self, name: &str) -> Option<&eval::Deps> {
        self.eval_deps.get(name)
    }

    /// `true` se `name` está registrado (tem template parseado).
    pub fn is_registered(&self, name: &str) -> bool {
        self.inputs.has_template(name)
    }

    /// A árvore **parseada** (não avaliada) de um componente registrado.
    pub fn parsed(&self, name: &str) -> Option<&UiNode> {
        self.inputs.template(name)
    }

    /// A árvore **avaliada** de `name` — placeholders resolvidos contra o
    /// contexto atual e componentes inlinados —, avaliando-a agora se ainda não
    /// estiver em cache (daí o `&mut self`: ver [`GlacierUI::reevaluate_all`],
    /// que só mantém avaliada a tela em uso).
    pub fn evaluated(&mut self, name: &str) -> Result<&UiNode> {
        if !self.evaluated_templates.contains_key(name) {
            self.evaluate_into_cache(name)?;
        }
        self.evaluated_templates
            .get(name)
            .ok_or_else(|| GlacierError::UnknownComponent(name.to_string()))
    }

    /// Grava no contexto o que os sensores mediram. `true` se algum tamanho novo vale.
    fn recolhe_containers(&mut self) -> bool {
        let agora = iced::time::Instant::now();
        let mut mudou = false;
        for (id, tamanho) in self.inputs.regras_de_container().recolhe() {
            mudou |= self
                .containers
                .medido(&mut self.context_data, &id, tamanho, agora);
        }
        let arvores = &self.evaluated_templates;
        self.containers.varre(&mut self.context_data, || {
            fn anda(no: &UiNode, out: &mut std::collections::HashSet<std::sync::Arc<str>>) {
                out.extend(no.container().map(|m| std::sync::Arc::clone(&m.id)));
                no.children.iter().for_each(|c| anda(c, out));
            }
            let mut vivos = Default::default();
            arvores.values().for_each(|a| anda(a, &mut vivos));
            vivos
        });
        mudou
    }

    /// Avalia `name` e, se alguém usa `@container`, repete layout e avaliação até os
    /// containers assentarem numa janela de `tamanho`, **sem abrir janela**. É o que o app
    /// faz ao longo dos primeiros quadros.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn settle_containers(&mut self, name: &str, tamanho: iced::Size) -> Result<()> {
        // Cada volta assenta um nível de container dentro de container. Quem oscila é
        // parado antes disto por [`container::Containers`].
        const MAX_VOLTAS: usize = 16;
        self.evaluated(name)?;
        if self.inputs.regras_de_container().vazias() {
            return Ok(());
        }
        // Sem janela o tempo não passa: duas chamadas seguidas em tamanhos diferentes não
        // são uma oscilação.
        self.containers = Default::default();
        for _ in 0..MAX_VOLTAS {
            let mut erro = None;
            medida::faz_layout(tamanho, || {
                self.render(name).unwrap_or_else(|e| {
                    erro = Some(e);
                    iced::widget::Space::new().into()
                })
            });
            if let Some(e) = erro {
                return Err(e);
            }
            if !self.recolhe_containers() {
                break;
            }
            self.evaluate_into_cache(name)?;
        }
        Ok(())
    }

    /// Faz o layout de `name` numa janela de `tamanho`, **sem abrir janela**, e
    /// devolve os nós que ficaram com largura ou altura zero tendo conteúdo — o
    /// defeito que avaliar a árvore não mostra (um `column` que some da tela).
    /// É o que o `glacier test --layout` chama. Ver [`crate::medida`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn layout_collapses(
        &mut self,
        name: &str,
        tamanho: iced::Size,
    ) -> Result<Vec<crate::medida::Colapso>> {
        self.settle_containers(name, tamanho)?;
        // Reavalia com a identidade (classe e id) no nó avaliado, para o
        // relatório dizer `column.form` e não só `column`. O cache guarda nós já
        // avaliados sem ela.
        self.eval_cache = eval::EvalCache::default();
        crate::eval::manter_identidade(|| self.evaluate_into_cache(name))?;
        let arvore = self
            .evaluated_templates
            .get(name)
            .ok_or_else(|| GlacierError::UnknownComponent(name.to_string()))?;
        let mut erro = None;
        let colapsos = crate::medida::colapsos(arvore, tamanho, || match self.render(name) {
            Ok(e) => e,
            Err(e) => {
                erro = Some(e);
                iced::widget::Space::new().into()
            }
        });
        match erro {
            Some(e) => Err(e),
            None => Ok(colapsos),
        }
    }

    /// Desenha `name` numa janela de `tamanho`, **sem abrir janela**, e devolve os
    /// pixels. `escala` amplia (2.0 para telas de alta densidade) e `cursor` é onde
    /// o mouse está, para ver um `:hover`. Muda o viewport deste motor para
    /// `tamanho`, para o `@media` valer. Ver [`crate::captura`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn screenshot(
        &mut self,
        name: &str,
        tamanho: iced::Size,
        escala: f32,
        cursor: Option<iced::Point>,
    ) -> Result<crate::captura::Captura> {
        self.set_viewport(tamanho.width, tamanho.height);
        self.evaluate_into_cache(name)?;
        self.settle_containers(name, tamanho)?;
        let elemento = self.render(name)?;
        Ok(crate::captura::desenhar(
            elemento,
            &self.theme(),
            tamanho,
            escala,
            cursor,
        ))
    }

    /// Mantém `name` avaliado a cada reavaliação, mesmo não sendo a tela atual —
    /// para o app raro que renderiza mais de um template ao mesmo tempo (ex.: um
    /// painel lateral que vive fora da tela). Sem isto, só a tela ativa é
    /// avaliada, e é assim que deve ser: ver [`GlacierUI::reevaluate_all`].
    pub fn keep_evaluated(&mut self, name: &str) {
        self.pinned.insert(name.to_string());
    }

    /// Loads (or reloads) an `.gss` stylesheet from disk and re-evaluates all
    /// templates so the new classes take effect.
    ///
    /// Stylesheets are layered in load order: a class defined in a file loaded
    /// later overrides the same class from an earlier file. Loading a path that
    /// is already loaded replaces it in place (used by hot-reload).
    pub fn load_stylesheet(&mut self, path: &str) -> Result<()> {
        self.load_global_stylesheet_file(path)?;
        self.reevaluate_all()
    }

    /// Aplica um estilo builtin (ver [`crate::style`]): a paleta vira o tema do
    /// app (mesmo slot de um `link(rel = theme)`, que portanto o sobrescreve se
    /// vier depois) e o GSS do estilo entra como **underlay** — abaixo de todo
    /// `.gss` do app, então classes/ids/atributos inline continuam vencendo.
    /// Trocar de estilo substitui o anterior no lugar; o nome do ativo é
    /// publicado no contexto sob [`style::CONTEXT_KEY`].
    ///
    /// Num app de daemon, prefira [`GlacierDaemon::style`], que aplica isto a
    /// todas as janelas. Em runtime, as ações builtin `style:<nome>` (botão) e
    /// `style:set` (`onChange` de um `Select`) chamam este método por baixo.
    pub fn set_style(&mut self, style: &style::Style) -> Result<()> {
        self.custom_theme = Some(style.theme()?);
        let sheet = style.sheet()?;
        self.inputs
            .install_underlay_stylesheet(style::UNDERLAY_KEY.to_string(), sheet);
        self.context_data
            .insert(style::CONTEXT_KEY.to_string(), style.name.to_string());
        self.reevaluate_all()
    }

    /// Resolve `name` num estilo builtin e o aplica — o caminho das ações
    /// `style:<nome>`/`style:set`. Nome desconhecido ou falha de aplicação são
    /// logados e ignorados (uma ação de UI não tem para onde propagar `Err`).
    fn apply_style_by_name(&mut self, name: &str) {
        if self.install_style_by_name(name) {
            let _ = self.reevaluate_all();
        }
    }

    /// Instala o estilo `name` sem reavaliar — um `link(rel = style)` do app
    /// primeiro, depois os builtin. Devolve se instalou. É o que o `init` usa
    /// (a primeira avaliação vem logo depois, de qualquer jeito); o resto passa
    /// por [`GlacierUI::apply_style_by_name`].
    fn install_style_by_name(&mut self, name: &str) -> bool {
        let wanted = name.trim();
        if let Some(s) = self.app_styles.get(wanted) {
            self.custom_theme = Some(s.theme.clone());
            self.inputs
                .install_underlay_stylesheet(style::UNDERLAY_KEY.to_string(), s.sheet.clone());
            self.context_data
                .insert(style::CONTEXT_KEY.to_string(), wanted.to_string());
            return true;
        }
        match style::by_name(wanted) {
            Some(s) => match (s.theme(), s.sheet()) {
                (Ok(theme), Ok(sheet)) => {
                    self.custom_theme = Some(theme);
                    self.inputs
                        .install_underlay_stylesheet(style::UNDERLAY_KEY.to_string(), sheet);
                    self.context_data
                        .insert(style::CONTEXT_KEY.to_string(), s.name.to_string());
                    true
                }
                (Err(e), _) | (_, Err(e)) => {
                    eprintln!("[glacier-ui] style:{name}: falha ao aplicar: {e}");
                    false
                }
            },
            None => {
                let mut known: Vec<&str> = self.app_styles.keys().map(String::as_str).collect();
                known.sort_unstable();
                known.extend(style::all().iter().map(|s| s.name));
                eprintln!(
                    "[glacier-ui] style:{name}: estilo desconhecido (conhecidos: {})",
                    known.join(", ")
                );
                false
            }
        }
    }

    /// Lê um `link(rel = style, as = nome, href = "x.gss")`: um `.gss` cujo `:root`
    /// traz a paleta (`--background`, `--text`, `--primary`, `--success`,
    /// `--danger` e, opcional, `--warning` — os campos do `theme.json`) e
    /// quaisquer outras regras e tokens. Registra o estilo pelo nome; se ele é
    /// o ativo (hot-reload), reinstala.
    fn load_style_file(&mut self, name: &str, path: &str) -> Result<()> {
        let content = self
            .assets
            .read_to_string(path)
            .map_err(|e| GlacierError::io("estilo", path, e))?;
        let sheet = stylesheet::StyleSheet::parse_in(&content, Some(path), 1)?;
        let theme = theme_from_tokens(name, &sheet.variables, path)?;
        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);
        self.file_mod_times.insert(style_key(path), mod_time);
        self.app_styles.insert(
            name.to_string(),
            AppStyle {
                path: path.to_string(),
                theme,
                sheet,
            },
        );
        if self
            .context_data
            .get(style::CONTEXT_KEY)
            .map(String::as_str)
            == Some(name)
        {
            self.install_style_by_name(name);
        }
        Ok(())
    }

    /// Reads, parses and installs (or replaces in place) an external `.gss`
    /// file into the global sheet set, keyed by its own path — shared by the
    /// public [`GlacierUI::load_stylesheet`] and by `link(rel = stylesheet)`
    /// encountered while processing a template's `link`s. Does not
    /// re-evaluate; callers batch that themselves.
    fn load_global_stylesheet_file(&mut self, path: &str) -> Result<()> {
        let content = self
            .assets
            .read_to_string(path)
            .map_err(|e| GlacierError::io("stylesheet", path, e))?;
        // `parse_in`: o arquivo é a fonte, então a linha do erro é a linha dele
        // (offset 1) e o caminho vai no diagnóstico.
        let sheet = stylesheet::StyleSheet::parse_in(&content, Some(path), 1)?;

        // `@theme { … }`: a paleta sai dos tokens deste `.gss` — um lugar só.
        if let Some(pares) = &sheet.theme {
            let tokens: HashMap<String, String> = pares
                .iter()
                .map(|(k, v)| {
                    (
                        format!("--{k}"),
                        stylesheet::substitute_vars(v, &sheet.variables),
                    )
                })
                .collect();
            let theme = theme_from_tokens("app", &tokens, path)?;
            if let Some(json) = &self.theme_path {
                eprintln!(
                    "glacier-ui: {path}: o @theme substitui o tema de {json} — declare a paleta num lugar só"
                );
            }
            self.custom_theme = Some(theme);
            self.theme_from_gss = Some(path.to_string());
        }

        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);

        self.install_global_stylesheet(path.to_string(), sheet);
        self.file_mod_times.insert(stylesheet_key(path), mod_time);
        Ok(())
    }

    /// Installs (or replaces in place, keyed by `key`) a parsed sheet into the
    /// global sheet set. `key` is a real file path for linked sheets, or a
    /// synthetic per-component key for a global inline `style` block (see
    /// [`inline_style_key`]) — either way it is what makes reloading replace
    /// the same slot instead of accumulating duplicates.
    fn install_global_stylesheet(&mut self, key: String, sheet: stylesheet::StyleSheet) {
        // O portão avança a época sozinho, e o cache de avaliação se descarta ao
        // percebê-la — não há o que lembrar de invalidar aqui. Ver `render_inputs`.
        self.inputs.install_stylesheet(key, sheet);
    }

    /// Guarda (ou esquece) o que o `screen` deste template declara sobre a
    /// janela. Reescrito a cada registro, que é o mesmo caminho do hot-reload —
    /// então apagar o `title=` do arquivo e salvar realmente o apaga daqui, em
    /// vez de deixar o valor velho pendurado.
    ///
    /// Só olha os filhos **diretos** da raiz: é lá que o parse deposita as
    /// declarações. Um `screen` perdido no meio do layout não é cabeçalho de
    /// nada e não vale — some na avaliação como qualquer declaração fora de lugar.
    fn record_screen_meta(&mut self, name: &str, ast: &UiNode) {
        let mut meta = ast.children.iter().find_map(|c| match &c.kind {
            NodeType::Screen(meta) if !meta.is_empty() => Some(meta.clone()),
            _ => None,
        });
        if let Some(titulo) = self.screen_titles.get(name) {
            meta.get_or_insert_with(Default::default).title = Some(titulo.clone());
        }
        match meta {
            Some(meta) => {
                self.screen_meta.insert(name.to_string(), meta);
            }
            None => {
                self.screen_meta.remove(name);
            }
        }
    }

    /// O que o `screen` do template `name` declarou sobre a janela, se algo.
    pub fn screen_meta(&self, name: &str) -> Option<&parser::ScreenMeta> {
        self.screen_meta.get(name)
    }

    /// Idem, para a tela **ativa** — o que o daemon consulta ao abrir a janela e
    /// a cada troca de tela para acertar o título.
    pub fn current_screen_meta(&self) -> Option<&parser::ScreenMeta> {
        self.screen_meta.get(self.current_screen.as_deref()?)
    }

    /// Nome da tela ativa, se já houver uma.
    pub fn current_screen_name(&self) -> Option<&str> {
        self.current_screen.as_deref()
    }

    /// Sets the initial active screen, clearing any navigation history.
    ///
    /// Já avalia a tela: como só a tela ativa fica avaliada (ver
    /// [`GlacierUI::reevaluate_all`]), definir qual é ela é o gatilho natural
    /// para construí-la — e assim um `render_current()` logo depois funciona,
    /// sem o app precisar saber que existe uma reavaliação a chamar.
    pub fn set_initial_screen(&mut self, name: &str) {
        self.current_screen = Some(name.to_string());
        self.history.clear();
        // Onda 10: a lista de famílias de fonte na chave do motor `__fonts`,
        // para um `combo(items = __fonts)`/`fontselect` consumi-la sem API
        // nova (a convenção do `menu(:items = chave)`). Semeada aqui e não em
        // `new()` porque o app registra as fontes no *builder* do daemon, que
        // roda antes de qualquer tela existir; `set_initial_screen` é o
        // primeiro ponto em que o registro já está completo.
        self.context_data
            .insert("__fonts".to_string(), fonts::families_json());
        // i18n: com algum catálogo carregado, a locale ativa nasce na chave
        // `__locale` (a do sistema, se houver catálogo para ela; senão a padrão)
        // e as disponíveis em `__locales` (para um `combo(items = __locales)`).
        // Um app que já escreveu `__locale` antes (restaurou a preferência) vence.
        if i18n::default_locale().is_some() {
            if !self.context_data.contains_key(i18n::CHAVE_LOCALE) {
                let escolhida = i18n::active()
                    .or_else(|| i18n::system_locale().and_then(|l| i18n::best_match(&l)))
                    .or_else(i18n::default_locale)
                    .unwrap_or_default();
                self.context_data
                    .insert(i18n::CHAVE_LOCALE.to_string(), escolhida);
            }
            self.context_data.insert(
                "__locales".to_string(),
                serde_json::to_string(&i18n::available()).unwrap_or_else(|_| "[]".into()),
            );
        }
        let _ = self.reevaluate_all();
    }

    /// Navigates to a new screen, pushing the current one onto the history stack.
    /// Navigating to the screen already shown is a no-op (avoids duplicate history).
    pub fn navigate_to(&mut self, name: &str) {
        if let Some(current) = &self.current_screen {
            if current == name {
                return;
            }
            self.history.push(current.clone());
        }
        self.current_screen = Some(name.to_string());
        let _ = self.reevaluate_all();
    }

    /// Returns to the previous screen in the history, if any.
    pub fn navigate_back(&mut self) {
        if let Some(previous) = self.history.pop() {
            self.current_screen = Some(previous);
            let _ = self.reevaluate_all();
        }
    }

    /// Shows a modal dialog (see [`dialogs`]) on top of the active screen,
    /// from host app code rather than a [`component::Component`]'s `update`
    /// (which should use [`component::Context::show_dialog`] instead).
    /// Replaces any dialog already shown.
    pub fn show_dialog(&mut self, spec: dialogs::DialogSpec) {
        self.fixa_corpo_do_dialogo(&spec);
        self.dialog = Some(spec);
    }

    /// Closes the dialog in exhibition, if any. Host app equivalent of
    /// [`component::Context::close_dialog`].
    pub fn close_dialog(&mut self) {
        self.dialog = None;
        self.limpa_rascunho_de_dialogo();
    }

    /// Shows a toast (see [`toasts`]) on top of the active screen, from host
    /// app code rather than a [`component::Component`]'s `update` (which
    /// should use [`component::Context::show_toast`] instead). Cumulative —
    /// does not replace any toast already shown. Returns the id, which can be
    /// passed to [`GlacierUI::dismiss_toast`] to close it early.
    pub fn show_toast(&mut self, spec: toasts::ToastSpec) -> u64 {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toasts.push(ActiveToast {
            id,
            spec,
            shown_at: iced::time::Instant::now(),
        });
        id
    }

    /// Closes a specific toast before its natural expiration. A no-op if
    /// `id` is not (or no longer) in exhibition.
    pub fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    /// Drops every toast whose `duration` has elapsed since it was shown.
    /// Called on [`widget::EngineMessage::ToastTick`] (see
    /// [`GlacierUI::toast_subscription`]).
    fn prune_expired_toasts(&mut self) {
        let now = iced::time::Instant::now();
        self.toasts
            // `EXIT`: depois do tempo de exibição o cartão ainda desliza para fora.
            .retain(|t| now.duration_since(t.shown_at) < t.spec.duration + toasts::EXIT);
    }

    /// Renders the current active screen, with the active dialog (if any),
    /// any active toasts, and the open menu/context-menu (if any) overlaid
    /// on top, in that order — via [`dialogs::overlay`], [`toasts::overlay`]
    /// and [`menu::overlay`]. Toasts sit above the dialog so they stay
    /// visible (and dismissible) even while a modal is up; the menu sits
    /// above BOTH — it's the layer currently being interacted with, and
    /// shouldn't be obscured by a toast popping in mid-click, matching real
    /// desktop-OS z-ordering (menus float above notification popups too).
    pub fn render_current(&self) -> Result<iced::Element<'_, EngineMessage>> {
        let name = self
            .current_screen
            .as_ref()
            .ok_or(GlacierError::NoActiveScreen)?;

        // A tela é SEMPRE o filho 0 de um `Stack`, mesmo sem nenhum overlay —
        // e é só por isso que o `Stack` está aqui. Antes a raiz alternava entre
        // `screen` cru (nada ativo) e `stack![screen, …]` (um diálogo/toast/menu
        // ativo); o `iced` diferencia `Element` pelo tipo do widget, então
        // trocar a raiz de `Container` para `Stack` (e de volta) descartava o
        // `tree::State` da subárvore inteira — o deslocamento de cada
        // `scrollable`, o foco e a seleção do campo de texto. O menu de
        // contexto embutido dos inputs (botão direito) tornava isso visível a
        // cada clique: a tela saltava para o topo. Um `Stack` de um filho só
        // mede e desenha idêntico a esse filho — o que importa é o nó da raiz
        // não mudar de tipo quando um overlay entra ou sai.
        //
        // Ordem = z: a tela embaixo, depois diálogo, toasts e, por cima de
        // tudo, o menu (o `QMenu` do SO fica acima até de um diálogo modal).
        let mut camadas: Vec<iced::Element<'_, EngineMessage>> = vec![
            camada::Camada::new(
                self.render(name)?,
                self.active_menu.is_some() && self.dialog.is_none(),
            )
            .into(),
        ];

        if let Some(spec) = &self.dialog {
            // O corpo em markup (Onda 8): o `DialogSpec` guarda o **nome** de um
            // template, montado pelo mesmo `render` de qualquer tela. Um nome
            // que não resolve cai para o corpo vazio (o `QMessageBox` de
            // sempre), em vez de tirar a tela do ar por um `dialog` mal
            // escrito — o erro aparece na validação do template.
            let body = spec.body.as_deref().and_then(|nome| self.render(nome).ok());
            camadas.push(
                camada::Camada::new(
                    dialogs::overlay(spec, &self.theme(), &self.resolve_dialog_style(), body),
                    self.active_menu.is_some(),
                )
                .into(),
            );
        }
        if !self.toasts.is_empty() {
            let agora = iced::time::Instant::now();
            let active = self
                .toasts
                .iter()
                .map(|t| (t.id, &t.spec, agora.duration_since(t.shown_at)));
            camadas.push(toasts::overlay(active, &self.theme()));
        }
        if let Some(state) = &self.active_menu {
            camadas.push(menu::overlay(state, self.inputs.viewport()));
        }

        // `with_children` (não `from_vec`): o primeiro `push` faz o `Stack`
        // herdar o `size_hint` da tela — sem isso ele nasceria `Shrink` nos
        // dois eixos e a tela colapsaria.
        Ok(iced::widget::Stack::with_children(camadas).into())
    }

    /// Registers a component from its XML file, recursively loading any
    /// components it declares via `import(name = "...", from = "...")`.
    ///
    /// The single entry point for file-based components: if the template carries
    /// a `script` block (inline or an external `src`/`from` pointing at a
    /// `.luau` file), its **Luau** behavior is wired automatically — the Luau
    /// functions read/write the context via the global `ctx` table and each one
    /// answers the action of the same name (see [`crate::luau`]). A template
    /// without a `script` is UI-only. Either way there is no separate
    /// registration call for scripted vs. plain components.
    pub fn register_component(&mut self, name: &str, path: &str) -> Result<()> {
        self.register_component_inner(name, path)?;
        // Evaluate once, after the whole import graph has been loaded.
        let _ = self.reevaluate_all();
        Ok(())
    }

    /// Registra um **app**: um arquivo cuja raiz é `app(...)` e cujas telas são
    /// filhos dele (ver `docs/PLANO_APP_TELAS.md`). Cada tela vira um
    /// componente com o nome dela — inline, por `src` ou (sem corpo) à espera de
    /// um `impl Component` registrado em Rust —, as declarações globais do
    /// `resources` do app são carregadas uma vez, e a tela `initial` (ou a
    /// primeira) passa a ser a ativa.
    pub fn register_app(&mut self, path: &str) -> Result<()> {
        self.load_app(path, true, None)?;
        let _ = self.reevaluate_all();
        Ok(())
    }

    /// Como [`GlacierUI::register_app`], mas só para **uma** tela: carrega as
    /// declarações globais e a tela `nome` — as outras (e o `script` delas) ficam
    /// de fora — e a torna a ativa. É o que uma janela aberta por
    /// `open_window("nome", …)` faz: ela é isolada, e não pode rodar o `init` da
    /// tela principal (conectar um stream, ler o `storage`…) de novo.
    ///
    /// Devolve `true` quando a tela é servida por um `impl Component` em Rust
    /// (declarada sem corpo e sem `src`): aí quem chama precisa rodar o `.main`.
    pub fn register_app_screen(&mut self, path: &str, nome: &str) -> Result<bool> {
        let sem_corpo = self.load_app(path, true, Some(nome))?;
        let _ = self.reevaluate_all();
        Ok(sem_corpo)
    }

    /// Lê o manifesto e (re)registra tudo. `primeira` é falsa no hot-reload:
    /// a tela ativa e o histórico de navegação sobrevivem. `so` restringe o
    /// registro a uma tela (ver [`GlacierUI::register_app_screen`]); devolve se
    /// ela é uma tela sem corpo.
    fn load_app(&mut self, path: &str, primeira: bool, so: Option<&str>) -> Result<bool> {
        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);

        let manifest = self.carrega_globais(path, primeira)?;

        let mut telas = Vec::new();
        let mut so_sem_corpo = false;
        if let Some(nome) = so
            && !manifest.screens.iter().any(|t| t.name == nome)
        {
            return Err(GlacierError::Link {
                component: path.to_string(),
                message: format!("o app não tem uma tela chamada '{nome}'"),
            });
        }
        let inicial = so.map(str::to_string).or_else(|| {
            manifest
                .screens
                .iter()
                .find(|s| s.initial)
                .or_else(|| manifest.screens.first())
                .map(|s| s.name.clone())
        });
        // Quem já estava registrado antes deste (re)carregamento (hot-reload).
        let ja_registradas: Vec<String> = match &self.app_source {
            Some(app) if !primeira => app
                .screens
                .iter()
                .map(|(n, _)| n.clone())
                .filter(|n| !app.pending.contains_key(n))
                .collect(),
            _ => Vec::new(),
        };
        let mut pendentes = HashMap::new();
        for tela in &manifest.screens {
            telas.push((
                tela.name.clone(),
                matches!(tela.source, parser::ScreenSource::Rust),
            ));
            if so.is_some_and(|nome| nome != tela.name) {
                continue;
            }
            so_sem_corpo = matches!(tela.source, parser::ScreenSource::Rust);
            // Só a inicial (e a pedida, numa janela filha) entram já; as outras
            // esperam virar a tela ativa. Num reload, ficam registradas as que já
            // estavam.
            let agora = so.is_some()
                || (primeira && inicial.as_deref() == Some(tela.name.as_str()))
                || ja_registradas.contains(&tela.name);
            if agora {
                self.register_screen_decl(tela, path, primeira)?;
            } else {
                pendentes.insert(tela.name.clone(), tela.clone());
            }
        }
        self.file_mod_times.insert(app_key(path), mod_time);
        self.app_source = Some(AppSource {
            path: path.to_string(),
            pending: pendentes,
            so: so.map(str::to_string),
            screens: telas,
            script: manifest.script.clone(),
        });

        if primeira && let Some(nome) = inicial {
            self.set_initial_screen(&nome);
        }
        Ok(so_sem_corpo)
    }

    /// Lê o manifesto e carrega o que ele declara para o app inteiro, sem tela nenhuma.
    fn carrega_globais(&mut self, path: &str, primeira: bool) -> Result<parser::AppManifest> {
        let content = asset_source::read_markup(&self.assets, path)
            .map_err(|e| GlacierError::io("template", path, e))?;
        let manifest = parser::UiNode::parse_app_xml(&content, Some(path))?.ok_or_else(|| {
            GlacierError::Link {
                component: path.to_string(),
                message: "o arquivo não tem raiz app(...): registre-o com register_component"
                    .to_string(),
            }
        })?;
        self.app_window = Some(manifest.app.window.clone());
        // Antes das declarações globais: os `.gss` delas já são lidos no modo
        // pedido pelo `app`.
        stylesheet::set_estrito(manifest.app.gss_strict);
        eval::set_busy_buttons(manifest.app.busy_buttons);
        eval::set_cor_css(manifest.app.gss_color_css);
        if !manifest.app.gss_color_css && primeira {
            eprintln!(
                "glacier-ui: {path}: `app(gss_color = legacy)` está depreciado e sai numa versão \
                 seguinte — `glacier fmt --migrate-color` passa o `.gss` para a semântica do CSS \
                 (`background` é o fundo, `color` é o conteúdo)"
            );
        }
        eval::set_busy_release_toast(manifest.app.busy_release_toast);
        self.imports_locais = manifest.app.imports_local;

        // As declarações globais (links, estilos, componentes, diálogos): o
        // mesmo caminho de um template, com o arquivo do manifesto de âncora.
        let globais = parser::empty_node(NodeType::Fragment, manifest.decls.clone());
        self.aliases_do_app = self.aliases_locais(&globais, Some(path), true);
        self.load_defines(&globais);
        self.load_imports(&globais, Some(path))?;
        self.process_links_from(APP_SCOPE, &globais, Some(path.to_string()))?;

        self.install_app_script(manifest.script.as_deref(), path)?;
        Ok(manifest)
    }

    /// Instala (ou troca, ou tira) o componente do `script` do app. Roda **antes**
    /// das telas, então o `init` do app antecede o de qualquer uma. Num reload,
    /// só recria a VM — e roda o `init` de novo — quando o bloco mudou.
    fn install_app_script(&mut self, block: Option<&str>, path: &str) -> Result<()> {
        let anterior = self.app_source.as_ref().and_then(|a| a.script.as_deref());
        match block.filter(|_| !self.sem_codigo) {
            Some(b) if anterior != Some(b) || !self.components.contains_key(APP_SCRIPT) => {
                let comp = luau::LuauComponent::from_markup_with(
                    b,
                    path,
                    APP_SCRIPT,
                    self.assets.clone(),
                )?;
                self.active_streams
                    .retain(|(owner, _), _| owner != APP_SCRIPT);
                self.install_component(APP_SCRIPT, Box::new(comp));
            }
            Some(_) => {}
            None => {
                if self.components.remove(APP_SCRIPT).is_some() {
                    self.active_streams
                        .retain(|(owner, _), _| owner != APP_SCRIPT);
                }
            }
        }
        Ok(())
    }

    /// Registra uma tela do manifesto, qualquer que seja a origem do corpo.
    fn register_screen_decl(
        &mut self,
        tela: &parser::ScreenDecl,
        path: &str,
        primeira: bool,
    ) -> Result<()> {
        match &tela.source {
            parser::ScreenSource::Inline { tree, script } => {
                self.register_inline_screen(&tela.name, path, tree, script.as_deref())?;
            }
            parser::ScreenSource::File(src) => {
                // Num reload, o arquivo da tela tem o hot-reload dele.
                match &tela.title {
                    Some(t) => {
                        self.screen_titles.insert(tela.name.clone(), t.clone());
                    }
                    None => {
                        self.screen_titles.remove(&tela.name);
                    }
                }
                if primeira || !self.registered_components.contains_key(&tela.name) {
                    let resolved = self.resolve_import_href(src, Some(path));
                    self.register_component_inner(&tela.name, &resolved)?;
                } else if let Some(t) = &tela.title {
                    // Já registrada: só o título do manifesto mudou.
                    let mut meta = self
                        .screen_meta
                        .get(&tela.name)
                        .cloned()
                        .unwrap_or_default();
                    meta.title = Some(t.clone());
                    self.screen_meta.insert(tela.name.clone(), meta);
                }
            }
            parser::ScreenSource::Rust => {
                // Sem corpo nem `src`: o `title` do manifesto é o da tela.
                if let Some(t) = &tela.title {
                    let mut meta = self
                        .screen_meta
                        .get(&tela.name)
                        .cloned()
                        .unwrap_or_default();
                    meta.title = Some(t.clone());
                    self.screen_meta.insert(tela.name.clone(), meta);
                    self.screen_titles.insert(tela.name.clone(), t.clone());
                }
            }
        }
        Ok(())
    }

    /// Registra a tela `name` do app se ela ainda estava pendente. Chamado quando
    /// ela vira a tela ativa (ver [`GlacierUI::reevaluate_all`]).
    fn ensure_app_screen(&mut self, name: &str) {
        let Some(app) = self.app_source.as_mut() else {
            return;
        };
        let Some(decl) = app.pending.remove(name) else {
            return;
        };
        let path = app.path.clone();
        if let Err(e) = self.register_screen_decl(&decl, &path, true) {
            eprintln!("app: não consegui carregar a tela '{name}': {e}");
        }
    }

    /// Registra uma tela escrita **dentro** do manifesto: a árvore já vem
    /// montada, e o `script` (Luau) vira um [`luau::LuauComponent`] ancorado no
    /// arquivo do manifesto.
    fn register_inline_screen(
        &mut self,
        name: &str,
        app_path: &str,
        ast: &UiNode,
        script: Option<&str>,
    ) -> Result<()> {
        // Uma tela escrita no `app.gv` é do mesmo arquivo: enxerga os imports do
        // `resources` do app, além dos dela.
        let mut ast = ast.clone();
        let do_app = self.aliases_do_app.clone();
        self.localiza(&mut ast, Some(app_path), &do_app);
        let ast = &ast;
        self.inputs.insert_template(name.to_string(), ast.clone());
        self.builtin_component_names.remove(name);
        self.load_defines(ast);
        self.load_imports(ast, Some(app_path))?;
        self.process_links_from(name, ast, Some(app_path.to_string()))?;
        self.record_screen_meta(name, ast);

        match script.filter(|_| !self.sem_codigo) {
            Some(block) => {
                let comp = luau::LuauComponent::from_markup_with(
                    block,
                    app_path,
                    name,
                    self.assets.clone(),
                )?;
                self.active_streams.retain(|(owner, _), _| owner != name);
                self.install_component(name, Box::new(comp));
                self.script_only_components.insert(name.to_string());
            }
            None => {
                // O script saiu da tela (hot-reload): a VM antiga vai embora.
                if self.script_only_components.remove(name) {
                    self.components.remove(name);
                    self.active_streams.retain(|(owner, _), _| owner != name);
                }
            }
        }
        Ok(())
    }

    /// Confere que toda tela do app **sem corpo e sem `src`** tem um componente
    /// registrado em Rust com o nome dela. Devolve a mensagem do primeiro erro.
    /// O daemon chama depois do `.main(…)`, que é quem registra.
    pub fn check_app_screens(&self) -> std::result::Result<(), String> {
        let Some(app) = &self.app_source else {
            return Ok(());
        };
        for (name, sem_corpo) in &app.screens {
            if *sem_corpo && !self.components.contains_key(name) {
                return Err(format!(
                    "a tela '{name}' do app não tem corpo nem src, e nenhum componente \
                     registrado em Rust se chama '{name}' (motor.register(Box::new(…)) no .main)"
                ));
            }
        }
        Ok(())
    }

    /// Se o arquivo `path` tem raiz `app(...)` (é um manifesto, não uma tela).
    pub fn is_app_file(&self, path: &str) -> bool {
        asset_source::read_markup(&self.assets, path).is_ok_and(|c| parser::first_tag_is_app(&c))
    }

    /// Se `name` é uma tela declarada pelo manifesto do app.
    pub fn is_app_screen(&self, name: &str) -> bool {
        self.app_source
            .as_ref()
            .is_some_and(|a| a.screens.iter().any(|(n, _)| n == name))
    }

    /// Os atributos de janela do `app(...)`, se o motor carregou um manifesto.
    pub fn app_window(&self) -> Option<&parser::ScreenMeta> {
        self.app_window.as_ref()
    }

    /// O que a janela **principal** deve ser agora: os atributos do `app(...)`
    /// (ou, sem manifesto, os do `screen` ativo) com o `title` da tela ativa.
    pub fn main_window_meta(&self) -> Option<parser::ScreenMeta> {
        match &self.app_window {
            Some(janela) => {
                let mut meta = janela.clone();
                meta.title = self.current_screen_meta().and_then(|m| m.title.clone());
                Some(meta)
            }
            None => self.current_screen_meta().cloned(),
        }
    }

    /// Registers a [`Component`] that bundles its UI (template) and behavior.
    ///
    /// The engine resolves and parses the template, seeds the context with the
    /// component's initial state via [`Component::init`], and stores the
    /// component so that [`GlacierUI::dispatch`] can later route actions to it.
    pub fn register(&mut self, comp: Box<dyn component::Component>) -> Result<()> {
        self.register_one(comp)?;
        // Evaluate once, after the whole component tree has been registered.
        self.reevaluate_all()
    }

    /// Registers a single component and its `children()` recursively, without
    /// re-evaluating. Used by [`GlacierUI::register`].
    fn register_one(&mut self, comp: Box<dyn component::Component>) -> Result<()> {
        use component::Template;

        let name = comp.name().to_string();

        // (a) UI: resolve the template and feed it through the XML parse
        //     pipeline. `File` templates keep hot-reload support.
        let (markup, path) = match comp.template() {
            Template::File(path) => {
                let content = asset_source::read_markup(&self.assets, &path)
                    .map_err(|e| GlacierError::io("template", &path, e))?
                    .into_owned();
                let mod_time = self.assets.modified(&path).unwrap_or_else(SystemTime::now);
                self.registered_components
                    .insert(name.clone(), path.clone());
                self.file_mod_times.insert(name.clone(), mod_time);
                (content, Some(path))
            }
            Template::Inline(s) => (
                gv::desugar_inline(&s).map_err(|e| e.in_component(&name))?,
                None,
            ),
        };

        // Parse the XML markup. A `script` block is stripped from the AST
        // here either way — its Lua body doesn't drive the template — but is
        // no longer discarded: see the `has_script` check below.
        let (ast, _script) =
            parse_markup(path.as_deref(), &markup).map_err(|e| e.in_component(&name))?;
        self.inputs.insert_template(name.clone(), ast.clone());
        // An explicit registration of this name means it's no longer a lib
        // builtin (register_builtins re-adds its own names *after* this call, so
        // this stays a no-op for the builtins themselves).
        self.builtin_component_names.remove(&name);
        self.load_defines(&ast);
        self.load_imports(&ast, path.as_deref())?;
        self.process_links(&name, &ast)?;
        self.record_screen_meta(&name, &ast);

        // (b) Behavior + (c) children: grab `children()` from the Rust struct
        //     *before* any wrapping below (once wrapped there's no more direct
        //     access to it), then seed initial state (see `install_component`)
        //     and register each child recursively.
        let children = comp.children();

        // A `Template::File` component whose markup carries a `script` gets
        // Lua wired as a per-action layer over its own hooks (`update`,
        // `init`, `on_form_submit`, `on_broadcast`): the Lua function of the
        // same name wins if defined, otherwise the Rust hook runs — see
        // `luau::LuauComponent::wrap`. `Template::Inline` components can't
        // carry a `script` (no path to resolve `src`/`require` against),
        // same limitation `LuauComponent` always had.
        let comp: Box<dyn component::Component> = match &path {
            Some(p) if luau::has_script(&markup) => Box::new(luau::LuauComponent::wrap(
                &name,
                p,
                comp,
                self.assets.clone(),
            )?),
            _ => comp,
        };

        self.install_component(&name, comp);
        for child in children {
            self.register_one(child)?;
        }
        Ok(())
    }

    /// Runs `comp.init` — recording any streams it opens so the first
    /// `subscription()` call brings them live (other async requests from `init`
    /// aren't wired here) — and stores the component under `name` so
    /// [`GlacierUI::dispatch`] can route actions to it. Shared by the
    /// `Box<dyn Component>` path ([`GlacierUI::register_one`]) and the file-based
    /// path ([`GlacierUI::register_component_inner`], which wires a
    /// [`luau::LuauComponent`] when the template carries a `script`).
    fn install_component(&mut self, name: &str, mut comp: Box<dyn component::Component>) {
        let init_streams = {
            let mut ctx = component::Context::new(&mut self.context_data);
            ctx.set_viewport(self.inputs.viewport());
            comp.init(&mut ctx);
            self.imports_pendentes
                .extend(ctx.imports.into_iter().map(|i| (name.to_string(), i)));
            (ctx.streams, ctx.style, ctx.fetches, ctx.timers, ctx.effects)
        };
        let (init_streams, init_style, init_fetches, init_timers, init_efeitos) = init_streams;
        // `fetch`, `after` e `every` pedidos pelo `init`: sem isto o `init` suspendia no
        // `fetch` e a resposta nunca era entregue (o `AGENTS.md` manda carregar dados
        // ao abrir a tela, pelo `init`). Viram tarefas em `take_init_tasks`.
        if !init_fetches.is_empty() || !init_timers.is_empty() || !init_efeitos.is_empty() {
            self.init_pendente
                .push((name.to_string(), init_fetches, init_timers, init_efeitos));
        }
        // `set_style` no `init`: instala já, sem reavaliar — a primeira
        // avaliação da tela vem depois e nasce com o estilo certo.
        if let Some(name) = init_style {
            self.install_style_by_name(&name);
        }
        for req in init_streams {
            self.active_streams.insert((name.to_string(), req.id), req);
        }
        self.components.insert(name.to_string(), comp);
    }

    /// As tarefas que o `init` dos componentes pediu — `fetch`, `after`, `every` — e que
    /// só podem começar agora, com um loop de tarefas rodando. O daemon chama isto
    /// quando a janela do motor abre; quem usa o motor sem daemon deve chamá-lo uma vez
    /// depois de registrar as telas.
    pub fn take_init_tasks(&mut self) -> iced::Task<EngineMessage> {
        // A tela inicial entra por `set_initial_screen`, que não avalia: sem esta passada, os
        // ViewModels dela (estado padrão e `init`) só montavam no primeiro evento — um app sem
        // `script` de tela nem stream abria vazio.
        if let Err(e) = self.reevaluate_all() {
            eprintln!("glacier-ui: {e}");
        }
        self.tarefas_do_init()
    }

    /// Transforma em tarefa o que os `init` pediram (`fetch`, `after`, `every`). Também
    /// roda depois de cada mensagem despachada: um ViewModel montado depois da abertura
    /// (a aba que o usuário abriu agora) pede o `fetch` no `init`, e sem isto ele ficava
    /// na fila para sempre.
    fn tarefas_do_init(&mut self) -> iced::Task<EngineMessage> {
        let mut tasks = Vec::new();
        for (owner, pedido) in std::mem::take(&mut self.imports_pendentes) {
            tasks.push(self.atende_import(&owner, pedido));
        }
        for (owner, fetches, timers, efeitos) in std::mem::take(&mut self.init_pendente) {
            // `ctx.perform(…)` no `init` de um componente Rust.
            for efeito in efeitos {
                match efeito {
                    component::Effect::Perform(futuro) => {
                        tasks.push(iced::Task::perform(futuro, EngineMessage::EffectOutcome));
                    }
                    component::Effect::Action { action, value } => {
                        tasks.push(iced::Task::done(EngineMessage::UiInputChanged {
                            action,
                            value,
                        }));
                    }
                }
            }
            for req in fetches {
                let id = req.id;
                let dono = owner.clone();
                tasks.push(fetch_task(req, id, dono));
            }
            for t in timers {
                let id = t.id;
                let dono = owner.clone();
                let dur = std::time::Duration::from_millis(t.delay_ms);
                tasks.push(iced::Task::perform(crate::timer::sleep(dur), move |()| {
                    EngineMessage::LuauTimer {
                        owner: dono.clone(),
                        id,
                    }
                }));
            }
        }
        iced::Task::batch(tasks)
    }

    /// Routes an [`EngineMessage`] to the owning component (the one backing the
    /// active screen) and applies any navigation it requested, then
    /// re-evaluates the templates.
    ///
    /// Apps that use [`GlacierUI::register`] just forward every message here from
    /// their `update()` instead of matching on actions themselves.
    pub fn dispatch(&mut self, msg: &EngineMessage) -> iced::Task<EngineMessage> {
        // Com `GLACIER_PERF`, o custo de tratar a mensagem entra no relatório
        // como parcela própria — sem isto ele se esconderia no "resto" e seria
        // lido como custo do `iced` (ver `crate::perf`).
        if perf::ligado() {
            let t0 = iced::time::Instant::now();
            let tarefa = self.dispatch_interno(msg);
            perf::anota_dispatch(t0.elapsed(), msg.nome());
            return self.com_tarefas_do_init(tarefa);
        }
        let tarefa = self.dispatch_interno(msg);
        self.com_tarefas_do_init(tarefa)
    }

    fn com_tarefas_do_init(
        &mut self,
        tarefa: iced::Task<EngineMessage>,
    ) -> iced::Task<EngineMessage> {
        if self.init_pendente.is_empty() {
            return tarefa;
        }
        iced::Task::batch([tarefa, self.tarefas_do_init()])
    }

    fn dispatch_interno(&mut self, msg: &EngineMessage) -> iced::Task<EngineMessage> {
        if let EngineMessage::Escape = msg {
            let alvo = self.alvo_do_escape();
            return self.dispatch_interno(&alvo);
        }
        // A dica de tipo de um widget vale só para ESTA mensagem: um retorno
        // antecipado abaixo não pode deixá-la para o próximo evento.
        self.input_hint = None;
        // Built-in: `clipboard:<key>` copies a context value to the system
        // clipboard without involving a component.
        if let EngineMessage::UiClick(a) = msg {
            // Built-in: `audio:<toggle|play|pause|stop>:<nome>` controla um `audio`.
            if a.starts_with("audio:") {
                audio::aplica_acao(a, None);
                return iced::Task::none();
            }
            // Built-in: `video:<verbo>:<nome>[:<arg>]` controla um `video`.
            if let Some(nome) = a.strip_prefix("video:open_subtitle:") {
                return self.escolhe_legenda(nome);
            }
            if a.starts_with("video:") {
                video::aplica_acao(a, None);
                return iced::Task::none();
            }
            if let Some(key) = a.strip_prefix("clipboard:") {
                let value = self.context_data.get(key).cloned().unwrap_or_default();
                return iced::clipboard::write(value);
            }
            // Built-in: `whatsthis:on|off|toggle` liga/desliga o modo pegajoso
            // do `QWhatsThis` (Onda 13), sem envolver um componente. Com o modo
            // ligado (`__whatsthis`), pairar sobre um nó com `whats_this=`
            // mostra essa ajuda em vez do `tooltip=`.
            if let Some(cmd) = a.strip_prefix("whatsthis:") {
                let ligado = self.context_data.is_truthy("__whatsthis");
                let novo = match cmd {
                    "on" => true,
                    "off" => false,
                    _ => !ligado, // toggle
                };
                if novo {
                    self.context_data
                        .insert_value("__whatsthis".to_string(), true);
                } else {
                    self.context_data.remove("__whatsthis");
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // Built-in: `open:<alvo>` abre uma URL no navegador padrão do SO, sem
            // envolver um componente. `alvo` é uma chave de contexto (abre o
            // valor guardado, como o `clipboard:`) ou, se não existir tal chave,
            // a própria string literal (`open:https://exemplo`). Útil para
            // fluxos OAuth: o script guarda a URL no contexto e a markup faz
            // `on_click="open:minha_url"`.
            if let Some(target) = a.strip_prefix("open:") {
                let url = self
                    .context_data
                    .get(target)
                    .cloned()
                    .unwrap_or_else(|| target.to_string());
                open_url(&url);
                return iced::Task::none();
            }
            // Built-in: `textarea_end:<binding>` rola o textarea de `binding`
            // até o FIM (e leva o cursor pro fim), sem envolver um componente.
            // Útil para um botão "ir ao fim" num log longo. Faz Scroll por
            // line_count (clampa no fundo) + Move(DocumentEnd).
            if let Some(binding) = a.strip_prefix("textarea_end:") {
                use iced::widget::text_editor::{Action, Motion};
                if let Some(content) = self.editors.get_mut(binding) {
                    let lines = content.line_count() as i32;
                    content.perform(Action::Scroll { lines });
                    content.perform(Action::Move(Motion::DocumentEnd));
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // Built-in: `textarea_top:<binding>` rola o textarea até o TOPO (e
            // leva o cursor pro começo) — o par de `textarea_end`, para um botão
            // "ao topo". Faz Scroll por -line_count (clampa no topo) +
            // Move(DocumentStart). Útil quando não há barra de rolagem visível.
            if let Some(binding) = a.strip_prefix("textarea_top:") {
                use iced::widget::text_editor::{Action, Motion};
                if let Some(content) = self.editors.get_mut(binding) {
                    let lines = content.line_count() as i32;
                    content.perform(Action::Scroll { lines: -lines });
                    content.perform(Action::Move(Motion::DocumentStart));
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // Built-in: `style:<nome>` troca o estilo builtin ativo (ver
            // `crate::style`) sem envolver um componente — o par de botão do
            // combo "Style:" do Widget Gallery do Qt. (`style:set` é reservado
            // para a forma `UiInputChanged` abaixo.)
            if let Some(name) = a.strip_prefix("style:")
                && name != "set"
            {
                self.apply_style_by_name(name);
                return iced::Task::none();
            }
            // Built-in window controls: drive the host window without any
            // component code, so a borderless app can wire its custom titlebar
            // straight from markup — `on_click="window:close"` for the buttons,
            // `onPress="window:drag"` for the draggable region and
            // `onPress="window:resize:se"` for the edge/corner resize handles.
            // The window `Id` is resolved lazily via `latest`, keeping this
            // independent of how the app opened its window.
            if let Some(action) = a.strip_prefix("window:") {
                use iced::window;
                if let Some(dir) = action.strip_prefix("resize:") {
                    return match resize_direction(dir) {
                        Some(d) => window::latest().and_then(move |id| window::drag_resize(id, d)),
                        None => iced::Task::none(),
                    };
                }
                let (action, alvo) = action.split_once(':').unwrap_or((action, ""));
                return match action {
                    "minimize" => window::latest().and_then(|id| window::minimize(id, true)),
                    "maximize" | "toggle_maximize" => {
                        window::latest().and_then(window::toggle_maximize)
                    }
                    "close" => window::latest().and_then(window::close),
                    "drag" => window::latest().and_then(window::drag),
                    // Um atalho de teclado chega aqui, e não ao daemon: ele recolhe o pedido.
                    "fullscreen" | "exit_fullscreen" | "toggle_fullscreen" => {
                        self.mira_a_tela_cheia(alvo);
                        self.pending_fullscreen_self = Some(match action {
                            "fullscreen" => component::FullscreenRequest::Enter,
                            "exit_fullscreen" => component::FullscreenRequest::Exit,
                            _ => component::FullscreenRequest::Toggle,
                        });
                        iced::Task::none()
                    }
                    _ => iced::Task::none(),
                };
            }
        }
        // Clicar em QUALQUER outra coisa abandona a seção de `datetimeedit`
        // que estivesse selecionada. Sem isto, a seleção sobrevive à saída do
        // widget e as setas ▲▼ continuariam mexendo nela de longe — o clique
        // numa seção usa `ContextPatch`, não `UiClick`, então ele não se
        // auto-limpa aqui.
        if matches!(msg, EngineMessage::UiClick(_))
            && self
                .context_data
                .get(crate::widget::TIMEEDIT_SEL_CONTEXT)
                .is_some_and(|v| !v.is_empty())
        {
            self.context_data.insert(
                crate::widget::TIMEEDIT_SEL_CONTEXT.to_string(),
                String::new(),
            );
        }
        let (action, value) = match msg {
            EngineMessage::UiClick(a) => (a.as_str(), None),
            // Dialog buttons and backdrop dismissal (see `dialogs`) always
            // close the dialog first; a button click then routes its
            // `action` to the owning component exactly like a plain
            // `UiClick`.
            EngineMessage::DialogDismiss => {
                if self.dialog.as_ref().is_some_and(|d| d.dismissible) {
                    self.dialog = None;
                    self.limpa_rascunho_de_dialogo();
                    // Um diálogo suspensivo dispensável resolve como desistência,
                    // retomando a corrotina em vez de deixá-la presa: `false`
                    // para o `confirm{}`, `nil` para o `prompt{}`.
                    if let Some(p) = self.dialog_resume.take() {
                        let saida = match p.resume_key {
                            Some(_) => component::DialogOutcome::Cancelled,
                            None if p.nomeado => component::DialogOutcome::Cancelled,
                            None => component::DialogOutcome::Confirmed(false),
                        };
                        let id = p.id;
                        return self.run_on_owner(&p.owner, false, move |comp, ctx| {
                            comp.resume_dialog(id, saida, ctx);
                        });
                    }
                }
                return iced::Task::none();
            }
            EngineMessage::DialogButton(action) => {
                self.dialog = None;
                // Diálogo suspensivo (ver `dialog_resume`): o botão não roteia
                // uma `action`, retoma a corrotina com a resposta.
                //
                // A resposta de um `prompt{}` é lida do contexto AQUI, no
                // instante do aceite — não foi guardada em lugar nenhum
                // enquanto o usuário digitava. É todo o mecanismo do diálogo
                // com campo, e é por isso que ele não precisa de estado por
                // instância: o valor mora no contexto como o de qualquer
                // `textinput`, e `resume_key` é só o endereço dele.
                if let Some(p) = self.dialog_resume.take() {
                    // `open_dialog("nome")`: um `choice` devolve o valor dele; qualquer
                    // outro botão (o que só fecha, um `button(on_click)`) devolve `nil`.
                    // O rascunho é lido pelo handler retomado, e só então apagado —
                    // a menos que ele tenha aberto OUTRO diálogo, cujo rascunho vale.
                    if p.nomeado {
                        let saida = match action.strip_prefix(dialogs::CHOICE_PREFIX) {
                            Some(v) => component::DialogOutcome::Value(v.to_string()),
                            None => component::DialogOutcome::Cancelled,
                        };
                        let id = p.id;
                        let tarefa = self.run_on_owner(&p.owner, false, move |comp, ctx| {
                            comp.resume_dialog(id, saida, ctx);
                        });
                        if self.dialog.is_none() && self.dialog_resume.is_none() {
                            self.limpa_rascunho_de_dialogo();
                        }
                        return tarefa;
                    }
                    let aceitou = action.as_str() == dialogs::CONFIRM_YES;
                    let saida = match (&p.resume_key, aceitou) {
                        (None, _) => component::DialogOutcome::Confirmed(aceitou),
                        (Some(chave), true) => component::DialogOutcome::Value(
                            self.context_data.get(chave).cloned().unwrap_or_default(),
                        ),
                        (Some(_), false) => component::DialogOutcome::Cancelled,
                    };
                    // A limpeza vem DEPOIS da leitura, nunca antes: `saida`
                    // acabou de copiar o valor da chave que ela apaga.
                    self.limpa_rascunho_de_dialogo();
                    let id = p.id;
                    return self.run_on_owner(&p.owner, false, move |comp, ctx| {
                        comp.resume_dialog(id, saida, ctx);
                    });
                }
                // O botão que só fecha (ver `dialogs::DIALOG_CLOSE`): o
                // diálogo já saiu na linha de cima, e não há ação para rotear.
                if action.as_str() == dialogs::DIALOG_CLOSE {
                    self.limpa_rascunho_de_dialogo();
                    return iced::Task::none();
                }
                // Um botão de diálogo pode abrir outro diálogo — o
                // encadeamento que um wizard em modal precisa. O rascunho deste
                // é apagado antes: o próximo diálogo semeia o seu.
                if let Some(alvo) = action.strip_prefix(DIALOG_ACTION_PREFIX) {
                    let alvo = alvo.to_string();
                    self.limpa_rascunho_de_dialogo();
                    return self.abre_dialogo_nomeado(&alvo);
                }
                // O rascunho `__dialog.*` é apagado **depois** de rotear, nunca
                // antes: `route_to_owner` roda o `update` do componente dono de
                // forma síncrona, e é lá que um handler lê `ctx["__dialog.nome"]`
                // no aceite. Apagar em cima da leitura entregava string vazia —
                // latente desde a Onda 8 (o `salvar_servico` do exemplo lê e o
                // comentário dele já dizia "as chaves ainda estão no contexto").
                let tarefa = self.route_to_owner(action, |comp, bare_action, ctx| {
                    let acao = component::acao_para(&*comp, bare_action).into_owned();
                    comp.update(&acao, None, ctx);
                });
                // ...a menos que o handler tenha aberto OUTRO diálogo (comum num
                // fluxo em etapas): aí o `__dialog.*` já é o rascunho do novo, e
                // o corpo fixado é o dele. Quem fecha aquele apaga aquele.
                if self.dialog.is_none() && self.dialog_resume.is_none() {
                    self.limpa_rascunho_de_dialogo();
                }
                return tarefa;
            }
            // Rastreamento global de cursor (ver `cursor_from_event` e o
            // comentário em `EngineMessage::CursorMoved`) — só guarda a
            // posição, nunca reavalia nem envolve um componente.
            EngineMessage::CursorMoved(p) => {
                let anterior = self.last_cursor_pos;
                self.last_cursor_pos = *p;
                // Com uma alça de coluna presa (`tableheader`, Onda 6), o
                // movimento deixa de ser só rastreio e vira a largura nova. É o
                // ÚNICO caso em que esta mensagem reavalia — e é por isso que o
                // motor só escuta o mouse enquanto o arrasto existe (ver
                // `precisa_do_cursor`): um listener sempre ligado redesenharia
                // o app cem vezes por segundo por nada.
                if (anterior.x != p.x || anterior.y != p.y) && self.arrasta(*p) {
                    let _ = self.reevaluate_all();
                }
                return iced::Task::none();
            }
            // Rolagem: guarda e volta. Reavaliar aqui seria refazer a árvore a
            // cada pixel rolado — e a árvore não mudou, só a janela sobre ela.
            EngineMessage::Scrolled { key, offset } => {
                self.scroll_offsets.insert(*key, *offset);
                return iced::Task::none();
            }
            EngineMessage::OpenMenuBarDropdown { tree }
            | EngineMessage::OpenContextMenu { tree } => {
                let style = menu::MenuStyle::from_palette(self.theme().extended_palette());
                self.active_menu = Some(menu::ActiveMenuState {
                    tree: tree.clone(),
                    anchor: self.last_cursor_pos,
                    open_path: Vec::new(),
                    style,
                    input_target: None,
                });
                return iced::Task::none();
            }
            EngineMessage::SystemAppearanceChanged(appearance) => {
                if self.system_appearance != *appearance {
                    self.system_appearance = *appearance;
                    // O tema é lido no render; reavaliar reconstrói as árvores
                    // com o estilo novo (as `@media`/`var()` não mudam, mas as
                    // cores de tema que os widgets herdam sim).
                    let _ = self.reevaluate_all();
                }
                return iced::Task::none();
            }
            EngineMessage::OpenInputContextMenu {
                binding,
                on_change,
                flavor,
                menu_class,
                widget_id,
            } => {
                if !self.input_context_menu {
                    return iced::Task::none();
                }
                let tree = self.build_input_context_menu(binding, *flavor);
                let style = self.resolve_menu_style(menu_class.as_deref());
                self.active_menu = Some(menu::ActiveMenuState {
                    tree: std::sync::Arc::new(tree),
                    anchor: self.last_cursor_pos,
                    open_path: Vec::new(),
                    style,
                    input_target: Some(menu::InputMenuTarget {
                        binding: binding.clone(),
                        on_change: on_change.clone(),
                        flavor: *flavor,
                        widget_id: widget_id.clone(),
                    }),
                });
                // Refoca o campo: empilhar o overlay do menu troca a raiz da
                // árvore de widgets (vira um `stack!`), e o iced descarta o
                // estado da subárvore antiga — inclusive o foco do
                // `text_editor`/`text_input`, e com ele o realce da seleção que
                // o usuário acabou de fazer. Reestabelecer o foco na árvore
                // nova mantém "Selecionar tudo → recortar" visível o tempo todo.
                return iced::widget::operation::focus::<EngineMessage>(widget_id.clone());
            }
            EngineMessage::InputContextPasteResult {
                binding,
                on_change,
                flavor,
                widget_id,
                text,
            } => {
                return self.apply_input_paste(binding, on_change, *flavor, widget_id, text);
            }
            EngineMessage::Blur(inner) => return self.dispatch_interno(inner),
            EngineMessage::MenuHoverSubmenu { path } => {
                if let Some(m) = &mut self.active_menu {
                    m.open_path = path.clone();
                }
                return iced::Task::none();
            }
            // Resolvido no começo de `dispatch_interno` (`alvo_do_escape`).
            EngineMessage::Escape => return iced::Task::none(),
            EngineMessage::MenuDismiss => {
                // Fechar o overlay troca a raiz da árvore de volta e o iced
                // descarta o estado da subárvore — se o menu fechado era o de
                // um campo de texto, refoca o campo para o cursor/seleção não
                // sumirem ao dispensar (Esc / clique-fora).
                let refocus = self
                    .active_menu
                    .as_ref()
                    .and_then(|m| m.input_target.as_ref())
                    .map(|t| t.widget_id.clone());
                self.active_menu = None;
                return match refocus {
                    Some(id) => iced::widget::operation::focus::<EngineMessage>(id),
                    None => iced::Task::none(),
                };
            }
            // Clique num `MenuItem` folha: fecha o menu/cascata inteiro e
            // roteia `action` exatamente como um `UiClick` comum (mesma
            // chamada que `DialogButton` já faz) — a prova de que nenhum
            // código novo de dispatch/Luau é necessário para menus.
            EngineMessage::MenuItemClick(action) => {
                // O menu de contexto embutido dos campos codifica suas ações
                // como `__gv_edit:<op>` e carrega o alvo em `input_target` —
                // interceptadas aqui, antes do roteamento genérico (mesma ideia
                // do prefixo `clipboard:` lá em cima).
                let input_target = self
                    .active_menu
                    .as_ref()
                    .and_then(|m| m.input_target.clone());
                self.active_menu = None;
                if let Some(op) = action.strip_prefix("__gv_edit:") {
                    return match input_target {
                        Some(t) => self.run_input_edit(&t, op),
                        None => iced::Task::none(),
                    };
                }
                (action.as_str(), None)
            }
            // Toasts (see `toasts`) never route to a component: dismissing
            // one (button click or expiry tick) is purely engine-side state.
            EngineMessage::ToastDismiss(id) => {
                self.dismiss_toast(*id);
                return iced::Task::none();
            }
            // Enquanto um `audio` toca: o tick só existe para forçar o quadro (a barra anda)
            // e para entregar o fim/erro da reprodução como a ação que o markup declarou.
            EngineMessage::LocaleChanged(l) => {
                self.context_data
                    .insert(i18n::CHAVE_LOCALE.to_string(), l.clone());
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::AudioTick => {
                let tarefas: Vec<_> = audio::drena_eventos()
                    .iter()
                    .filter_map(audio::acao_do_evento)
                    .map(|a| iced::Task::done(EngineMessage::UiClick(a)))
                    .collect();
                return iced::Task::batch(tarefas);
            }
            EngineMessage::VideoMontado(m) => return self.video_montado(m),
            EngineMessage::VideoAviso { nome, aviso } => {
                return self.video_avisou(nome, aviso);
            }
            EngineMessage::ToastTick => {
                self.prune_expired_toasts();
                // Escoa o resíduo da coalescência de stream (ver `pending_reeval`):
                // as últimas mensagens de uma rajada aparecem no máx. um tick após
                // ela cessar, sem custo quando não há nada pendente.
                self.flush_pending_reeval();
                return iced::Task::none();
            }
            // Tab / Shift+Tab: move focus between focusable widgets. iced's text
            // inputs don't advance focus on Tab themselves, so a global keyboard
            // listener (`tab_focus_from_event`) turns the keypress into this.
            // A operação de foco roda DEPOIS do quadro que a mensagem provocou, então o
            // que ela muda no desenho (o destaque de um link do `prose`) só apareceria
            // no próximo evento. O `ToastTick` é um no-op que força um quadro.
            EngineMessage::FocusNext => {
                return iced::widget::operation::focus_next::<EngineMessage>()
                    .chain(iced::Task::done(EngineMessage::ToastTick));
            }
            EngineMessage::FocusPrev => {
                return iced::widget::operation::focus_previous::<EngineMessage>()
                    .chain(iced::Task::done(EngineMessage::ToastTick));
            }
            // Teclado do `datetimeedit`: setas ▲▼ mexem na seção selecionada,
            // ← → trocam de seção, e um algarismo digita nela. Quem trata é o
            // motor, e não o widget, porque a seleção é uma chave global
            // (`__timeedit`) e o listener de teclado é global também — o widget
            // não existe como nó focável para receber a tecla por conta própria.
            //
            // A chave carrega a configuração da instância (ver `TimeEditSel`),
            // que é o que permite serializar o valor e conhecer a ordem das
            // seções sem ter o nó em mãos.
            EngineMessage::TimeEditKey(tecla) => {
                let Some(mut sel) = crate::widget::TimeEditSel::parse(
                    self.context_data.get(crate::widget::TIMEEDIT_SEL_CONTEXT),
                ) else {
                    // Nenhuma seção selecionada: a tecla não é nossa.
                    return iced::Task::none();
                };
                let atual = crate::widget::Instante::parse(
                    self.context_data
                        .get(&sel.chave)
                        .map(String::as_str)
                        .unwrap_or(""),
                );
                let ordem = crate::widget::secoes_visiveis(
                    sel.data,
                    sel.hora,
                    sel.segundos,
                    sel.dia_primeiro,
                );

                // ← →: só move a seleção. Nada é gravado, e o `buf` zera —
                // entrar numa seção recomeça a digitação dela.
                if let crate::widget::TimeEditKey::Move(d) = tecla {
                    if let Some(i) = ordem.iter().position(|s| *s == sel.secao) {
                        let n = ordem.len() as i64;
                        let j = ((i as i64) + i64::from(*d)).rem_euclid(n) as usize;
                        sel.secao = ordem[j].to_string();
                        sel.buf.clear();
                        self.context_data.insert(
                            crate::widget::TIMEEDIT_SEL_CONTEXT.to_string(),
                            sel.serializa(),
                        );
                        let _ = self.reevaluate_all();
                    }
                    return iced::Task::none();
                }

                let (novo, avancar) = match tecla {
                    crate::widget::TimeEditKey::Passo(d) => {
                        // Uma seta recomeça a digitação: 09 + ▲ é 10, e o
                        // algarismo seguinte não deve compor "109".
                        sel.buf.clear();
                        (atual.passo(&sel.secao, i64::from(*d)), false)
                    }
                    crate::widget::TimeEditKey::Algarismo(a) => {
                        let (n, buf, cheio) = atual.digita(&sel.secao, *a, &sel.buf);
                        sel.buf = buf;
                        (n, cheio)
                    }
                    crate::widget::TimeEditKey::Move(_) => unreachable!("tratado acima"),
                };

                // Encheu a seção: pula para a seguinte, como o Qt. Na última,
                // fica onde está (não dá a volta) — voltar ao ano depois de
                // digitar os segundos nunca é o que alguém quis.
                if avancar
                    && let Some(i) = ordem.iter().position(|s| *s == sel.secao)
                    && i + 1 < ordem.len()
                {
                    sel.secao = ordem[i + 1].to_string();
                    sel.buf.clear();
                }

                let texto = novo.serializa(sel.data, sel.hora, sel.segundos);
                self.context_data.insert(
                    crate::widget::TIMEEDIT_SEL_CONTEXT.to_string(),
                    sel.serializa(),
                );

                // Mesmo contrato do render: sem `onChange` o widget grava a
                // chave sozinho; com ele, delega e quem grava é o handler.
                if sel.acao.is_empty() {
                    self.context_data.insert(sel.chave.clone(), texto);
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                // Delegar é exatamente o que os botões de seta já fazem —
                // mesma mensagem, mesmo caminho de roteamento.
                let delegada = EngineMessage::UiInputChanged {
                    action: sel.acao.clone(),
                    value: texto,
                };
                let _ = self.reevaluate_all();
                return self.dispatch_interno(&delegada);
            }
            EngineMessage::Viewport { width, height } => {
                let new = (*width, *height);
                // Só re-avalia se o novo tamanho ativa/desativa alguma `@media`
                // (senão um resize dispararia um re-eval por pixel à toa). Apps
                // sem `@media` nunca re-avaliam aqui.
                // `set_viewport` só avança a época se o novo tamanho ativa ou
                // desativa alguma `@media` — um resize de um pixel que não cruza
                // breakpoint nenhum não pode custar um cache inteiro. Apps sem
                // `@media` nunca reavaliam aqui.
                if self.inputs.set_viewport(new) {
                    let _ = self.reevaluate_all();
                }
                return iced::Task::none();
            }
            EngineMessage::Containers => {
                if self.recolhe_containers() {
                    let _ = self.reevaluate_all();
                }
                return iced::Task::none();
            }
            EngineMessage::UiInputTyped {
                action,
                value,
                kind,
            } => {
                // `audio:seek:<nome>` (a barra de posição do `audio`) é do serviço de
                // áudio, não de um componente: o valor é a posição em segundos.
                if action.starts_with("audio:") {
                    audio::aplica_acao(action, Some(value));
                    return iced::Task::none();
                }
                if action.starts_with("video:") {
                    video::aplica_acao(action, Some(value));
                    return iced::Task::none();
                }
                // O mesmo que `UiInputChanged`, mais a dica de tipo para a escrita.
                self.input_hint = kind.tag_para(value);
                (action.as_str(), Some(value.as_str()))
            }
            EngineMessage::ContextPatchTyped(pairs) => {
                for (k, v, kind) in pairs {
                    let tag = kind.and_then(|kd| kd.tag_para(v));
                    if !self.context_data.insert_no_caminho(k, v, tag) {
                        self.context_data.insert_tagged(k.clone(), v.clone(), tag);
                    }
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::UiInputChanged { action, value } => {
                // O arquivo de um `filedrop`, ou o item de um `select`.
                if action.starts_with("video:") {
                    video::aplica_acao(action, Some(value));
                    return iced::Task::none();
                }
                // Built-in: `onChange="style:set"` num `Select` troca o estilo
                // builtin para o valor escolhido (ver `crate::style`) — o
                // `set_style` por baixo republica o nome em `glacier_style`,
                // que é o `value` que o próprio Select exibe.
                if action == "style:set" {
                    self.apply_style_by_name(value);
                    return iced::Task::none();
                }
                (action.as_str(), Some(value.as_str()))
            }
            // `navigate_to=` / `navigate_back` do markup: passam pelos mesmos
            // ganchos (`on_leave`/`on_enter`, streams `scope = "screen"`) que o
            // `navigate()` do script.
            EngineMessage::Navigate(s) => {
                let task = self.navigate_with_hooks(component::Nav::To(s.clone()));
                let _ = self.reevaluate_all();
                return task;
            }
            EngineMessage::NavigateBack => {
                let task = self.navigate_with_hooks(component::Nav::Back);
                let _ = self.reevaluate_all();
                return task;
            }
            // Atalhos de teclado/mouse para voltar. Passam pelo mesmo caminho
            // do `navigate_back` do markup (ganchos `on_leave`/`on_enter`).
            // Com um diálogo modal aberto não navegamos por baixo dele.
            EngineMessage::BackKey => {
                if self.dialog.is_some() {
                    return iced::Task::none();
                }
                return self.volta().0;
            }
            EngineMessage::SystemBack => {
                if self.active_menu.is_some() || self.dialog.is_some() {
                    let alvo = self.alvo_do_escape();
                    return self.dispatch_interno(&alvo);
                }
                let (task, voltou) = self.volta();
                if !voltou && cfg!(target_os = "android") {
                    self.pending_minimize_self = Some(component::MinimizeRequest::Minimize);
                }
                return task;
            }
            EngineMessage::FileChanged(_) => {
                self.check_reload();
                return iced::Task::none();
            }
            EngineMessage::ContextPatch(pairs) => {
                for (k, v) in pairs {
                    if !self.context_data.insert_no_caminho(k, v, None) {
                        self.context_data.insert(k.clone(), v.clone());
                    }
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // An async effect finished: apply its data patch and, if it asked
            // for one, its toast — the same things a sync `update()` can request,
            // now reachable from a `ctx.perform` future's result.
            EngineMessage::EffectOutcome(outcome) => {
                for (k, v) in &outcome.patch {
                    self.context_data.insert(k.clone(), v.clone());
                }
                if let Some(spec) = &outcome.toast {
                    self.show_toast(spec.clone());
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // A `fetch` requested by a component's Lua finished: hand the result
            // to that component so it can resume the suspended coroutine. The
            // resumed coroutine may itself issue more `fetch`es (chained
            // requests), which `run_on_owner` turns into further tasks.
            EngineMessage::FetchProgress {
                owner,
                id,
                progress,
            } => {
                let owner = owner.clone();
                let (id, progress) = (*id, *progress);
                return self.run_on_owner(&owner, false, move |comp, ctx| {
                    comp.on_fetch_progress(id, progress, ctx);
                });
            }
            EngineMessage::LuauResume { owner, id, result } => {
                let owner = owner.clone();
                let id = *id;
                let result = result.clone();
                return self.run_on_owner(&owner, false, move |comp, ctx| {
                    comp.resume_fetch(id, &result, ctx);
                });
            }
            // A native file/folder dialog (`open_file`/`open_files`/
            // `save_file`/`pick_folder`) was closed by the user: hand the
            // result back to resume the suspended coroutine — same shape as
            // `LuauResume` above.
            EngineMessage::FileDialogResume { owner, id, result } => {
                let owner = owner.clone();
                let id = *id;
                let result = result.clone();
                return self.run_on_owner(&owner, false, move |comp, ctx| {
                    comp.resume_file_dialog(id, &result, ctx);
                });
            }
            // An event from a long-lived stream (`sse`/`websocket`). `Ready`
            // just stores the outbound channel (WebSocket sends); the others are
            // routed to the owning component to invoke the Lua handler. `Closed`
            // also tears down the engine-side bookkeeping.
            EngineMessage::LuauStream { owner, id, event } => {
                let owner = owner.clone();
                let id = *id;
                use component::StreamEventKind as K;
                let (kind, data) = match event {
                    net::StreamEvent::Ready(sender) => {
                        self.stream_senders.insert((owner, id), sender.clone());
                        return iced::Task::none();
                    }
                    net::StreamEvent::Open => (K::Open, String::new()),
                    net::StreamEvent::Message(d) => (K::Message, d.clone()),
                    net::StreamEvent::Error(e) => (K::Error, e.clone()),
                    net::StreamEvent::Closed => {
                        self.stream_senders.remove(&(owner.clone(), id));
                        self.active_streams.remove(&(owner.clone(), id));
                        (K::Closed, String::new())
                    }
                };
                // Só mensagens (`Message`, alta frequência) coalescem a
                // reavaliação; Open/Error/Closed são raras e refletem na hora.
                let coalesce = matches!(kind, K::Message);
                return self.run_on_owner(&owner, coalesce, move |comp, ctx| {
                    comp.on_stream_event(id, kind, &data, ctx);
                });
            }
            // A `after(ms, fn)` requested by a component's Lua came due: hand
            // the timer id to that component so it can call the registered
            // handler. Same shape as `LuauStream`, but one-shot.
            EngineMessage::LuauTimer { owner, id } => {
                let owner = owner.clone();
                let id = *id;
                return self.run_on_owner(&owner, false, move |comp, ctx| {
                    comp.resume_timer(id, ctx);
                });
            }
            // Drag-and-drop reordering of a `for-each`/`ForEach` list (see
            // `UiNode::drag_*`). `DragStart`/`DragHover` are purely internal —
            // no component ever sees them, same as `window:*` above; only
            // `DragEnd` reaches the owning `Component`, via a synthetic
            // `UiInputChanged` carrying the final order as JSON.
            EngineMessage::DragStart {
                list,
                reorder_key,
                on_reorder,
                order,
                key,
            } => {
                self.drag = Some(DragState {
                    list: list.clone(),
                    reorder_key: reorder_key.clone(),
                    on_reorder: on_reorder.clone(),
                    order: order.clone(),
                    dragging: key.clone(),
                });
                // Publish the grabbed item's key so the reorderable list's
                // items can style themselves (`{var}.__dragging`, injected per
                // item by the for-each expansion). Re-evaluate right away so
                // the highlight shows on grab, not only after the first hover.
                self.context_data
                    .insert(DRAG_KEY_CONTEXT.to_string(), key.clone());
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::DragHover { list, key } => {
                let moved = if let Some(drag) = &mut self.drag {
                    if &drag.list == list && &drag.dragging != key {
                        let from = drag.order.iter().position(|k| k == &drag.dragging);
                        let to = drag.order.iter().position(|k| k == key);
                        if let (Some(from), Some(to)) = (from, to) {
                            let item = drag.order.remove(from);
                            drag.order.insert(to, item);
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };
                if moved {
                    let drag = self.drag.as_ref().expect("checked above");
                    reorder_context_json(
                        &mut self.context_data,
                        &drag.list,
                        &drag.reorder_key,
                        &drag.order,
                    );
                    let _ = self.reevaluate_all();
                }
                return iced::Task::none();
            }
            EngineMessage::DragEnd => {
                // Clear the "what am I dragging" marker so the highlight drops
                // once the item is released (see `DragStart`).
                self.context_data.remove(DRAG_KEY_CONTEXT);
                // O mesmo soltar encerra o arrasto de uma alça de coluna
                // (`tableheader`, Onda 6). As duas coisas compartilham este
                // braço de propósito: só um arrasto existe por vez no app, e o
                // botão do mouse é um só.
                //
                // Onda 12: um [`crate::grip::Alvo::Zona`] (o `dock`) não
                // escreveu nada durante o gesto — é **aqui** que ele comete a
                // borda escolhida, do ponto de soltura (`last_cursor_pos`, que
                // esteve vivo o arrasto inteiro porque `precisa_do_cursor` o
                // manteve). A troca de `splitter`↔`stack` de pai acontece
                // no `reevaluate_all` seguinte, entre quadros.
                let mut modo_commitado: Option<String> = None;
                if let Some(bruto) = self.context_data.get(crate::grip::GRIP_CONTEXT)
                    && let Some(arrasto) = crate::grip::Arrasto::ler(bruto)
                    && let Some((chave, borda)) = arrasto.modo_no_release(self.last_cursor_pos)
                {
                    self.context_data.insert(chave.clone(), borda);
                    modo_commitado = Some(chave);
                }
                self.context_data.remove(crate::grip::GRIP_CONTEXT);
                if let Some(drag) = self.drag.take() {
                    let value =
                        serde_json::to_string(&drag.order).unwrap_or_else(|_| "[]".to_string());
                    return self.dispatch_interno(&EngineMessage::UiInputChanged {
                        action: drag.on_reorder.clone(),
                        value,
                    });
                }
                // Reancorou por arrasto e o `dock` tem `on_change`: reavalia
                // (a troca de pai) e dispara a persistência, como os botões do
                // cabeçalho fazem via `PatchThen`.
                if let Some(mk) = modo_commitado
                    && let Some(acao) = self.dock_on_change(&mk)
                {
                    return self.dispatch_interno(&EngineMessage::UiClick(acao));
                }
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            // ── Onda 9, o `delaybutton`: o arrasto em que anda o TEMPO ────
            //
            // As três mensagens são um relógio, e a chave `__hold` é o
            // interruptor dele: enquanto ela existir, o daemon registra o
            // ticker (ver `precisa_do_relogio`); quando some, o ticker some
            // junto. É a mesma economia do cursor, com o mesmo motivo — no
            // iced toda mensagem provoca um quadro.
            EngineMessage::HoldStart { action, duracao } => {
                self.context_data.insert(
                    crate::pointer::HOLD_CONTEXT.to_string(),
                    format!("{action}|{}|{duracao}", agora_ms()),
                );
                self.context_data
                    .insert(crate::pointer::HOLD_FRAC_CONTEXT.to_string(), "0".into());
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::HoldEnd => {
                // Soltar antes do fim **desiste**, sem disparar nada. O anel
                // volta a zero porque a fração vai embora com a chave.
                self.context_data.remove(crate::pointer::HOLD_CONTEXT);
                self.context_data.remove(crate::pointer::HOLD_FRAC_CONTEXT);
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::HoldTick => {
                let Some(hold) = self.context_data.get(crate::pointer::HOLD_CONTEXT).cloned()
                else {
                    return iced::Task::none();
                };
                let campos: Vec<&str> = hold.split('|').collect();
                let [action, inicio, duracao] = campos[..] else {
                    self.context_data.remove(crate::pointer::HOLD_CONTEXT);
                    return iced::Task::none();
                };
                let (Ok(inicio), Ok(duracao)) = (inicio.parse::<u128>(), duracao.parse::<f32>())
                else {
                    self.context_data.remove(crate::pointer::HOLD_CONTEXT);
                    return iced::Task::none();
                };
                // A fração sai do RELÓGIO, e não de um contador de ticks: um
                // tick perdido (a tela ocupada com outra coisa) atrasaria a
                // ação em vez de só pular um quadro do anel.
                let f = ((agora_ms().saturating_sub(inicio)) as f32 / duracao.max(1.0)).min(1.0);
                if f < 1.0 {
                    self.context_data
                        .insert(crate::pointer::HOLD_FRAC_CONTEXT.to_string(), f.to_string());
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                // O anel fechou: dispara **uma** vez e desarma antes de
                // despachar, senão o próximo tick dispararia de novo.
                let action = action.to_string();
                self.context_data.remove(crate::pointer::HOLD_CONTEXT);
                self.context_data.remove(crate::pointer::HOLD_FRAC_CONTEXT);
                return self.dispatch_interno(&EngineMessage::UiClick(action));
            }
            // ── Onda 9, o habilitador B: o teclado ───────────────────────────
            EngineMessage::ShortcutArm { value_var } => {
                // Clicar no campo já armado o desarma — senão não haveria como
                // desistir sem gravar uma combinação qualquer.
                let atual = self
                    .context_data
                    .get(crate::keys::CAPTURA_CONTEXT)
                    .cloned()
                    .unwrap_or_default();
                let novo = if atual == *value_var {
                    String::new()
                } else {
                    value_var.clone()
                };
                self.context_data
                    .insert(crate::keys::CAPTURA_CONTEXT.to_string(), novo);
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::ShortcutKey { combo, capturado } => {
                let armado = self
                    .context_data
                    .get(crate::keys::CAPTURA_CONTEXT)
                    .cloned()
                    .filter(|c| !c.is_empty());
                // Com um `shortcutinput` armado, a tecla é DADO e não comando
                // — inclusive uma que casaria com um `shortcut` da tela. É o
                // que deixa gravar `Ctrl+S` num campo de atalhos sem salvar o
                // arquivo no caminho.
                if let Some(chave) = armado {
                    self.context_data
                        .insert(crate::keys::CAPTURA_CONTEXT.to_string(), String::new());
                    // Escape desiste; Backspace limpa. As duas são as
                    // convenções do QKeySequenceEdit, e nenhuma das duas é uma
                    // combinação que alguém queira gravar.
                    match combo.as_str() {
                        "escape" => {}
                        "backspace" | "delete" => {
                            self.context_data.insert(chave, String::new());
                        }
                        _ => {
                            self.context_data.insert(chave, combo.clone());
                        }
                    }
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                // Sem campo armado: procura um `shortcut` que case. Um atalho
                // SEM modificador não passa por cima de um campo focado — ver a
                // nota em `crate::keys`.
                if *capturado && !combo.contains('+') {
                    return iced::Task::none();
                }
                // Um diálogo do motor é modal também para o teclado: os atalhos
                // da tela de baixo esperam ele fechar (como o "voltar"). O
                // Escape dele chega por `EngineMessage::Escape`.
                if self.dialog.is_some() {
                    return iced::Task::none();
                }
                let Some(acao) = self.atalho_para(combo) else {
                    return iced::Task::none();
                };
                return self.dispatch_interno(&EngineMessage::UiClick(acao));
            }
            EngineMessage::GripStart(arrasto) => {
                // O zero do arrasto fica **em aberto** (`origem: None`), e é o
                // primeiro movimento que o preenche.
                //
                // Não dá para usar `last_cursor_pos` aqui, e a razão é a
                // própria economia que estes widgets fazem: enquanto não há
                // alça presa, o motor NÃO escuta o mouse (ver
                // `precisa_do_cursor`), então a última posição conhecida é de um
                // menu aberto meia hora atrás — ou a origem, se nunca houve um.
                // O arrasto saía com centenas de pixels de erro no primeiro
                // quadro.
                //
                // Adiar o zero para o primeiro `CursorMoved` custa um quadro
                // sem arrastar, que ninguém vê, e é exato daí em diante.
                self.context_data
                    .insert(crate::grip::GRIP_CONTEXT.to_string(), arrasto.escrever());
                let _ = self.reevaluate_all();
                return iced::Task::none();
            }
            EngineMessage::PatchThen { patch, inner } => {
                // O patch primeiro (é estado do MOTOR: o realce de um
                // `autocomplete`, por exemplo), a ação do app depois — que é
                // a ordem que faz o `update` dele já enxergar o contexto novo.
                // Sem `reevaluate_all` aqui: quem despacha `inner` reavalia, e
                // reavaliar duas vezes por tecla é o dobro do trabalho para o
                // mesmo quadro.
                for (k, v) in patch {
                    self.context_data.insert(k.clone(), v.clone());
                }
                return self.dispatch_interno(inner);
            }
            EngineMessage::MaskedEdit { id, cursor, inner } => {
                // A gravação é a mensagem de sempre (`ContextPatch` ou
                // `UiInputChanged`): quem escuta um `MaskedInput` não vê esta
                // variante. O que ela acrescenta é recolocar o cursor depois da
                // remascaração — ver `widget::cursor_remascarado`. A ordem
                // importa: o `iced` reconstrói a view antes de rodar as ações,
                // então a operação já encontra o campo com o texto novo.
                let gravou = self.dispatch_interno(inner);
                return iced::Task::batch([
                    gravou,
                    iced::widget::operation::move_cursor_to::<EngineMessage>(id.clone(), *cursor),
                ]);
            }
            EngineMessage::UiSubmit {
                action,
                error_action,
                error_prefix,
                scope,
                next_focus,
            } => {
                // Routed to `on_form_submit` / `on_form_validation_error`, never
                // `update` — a form's field changes and its submission don't
                // compete for the same `match` arm. Enter can also advance focus.
                let focus_task = next_focus
                    .clone()
                    .map(iced::widget::operation::focus::<EngineMessage>);
                let fields = self.collect_form_rules(scope);

                // No `rules` anywhere in the form: keep the pre-validation
                // contract — `on_form_submit` always, component decides.
                if fields.is_empty() {
                    let t = self.route_to_owner(action, |comp, bare_action, ctx| {
                        comp.on_form_submit(bare_action, ctx);
                    });
                    return match focus_task {
                        Some(f) => iced::Task::batch([t, f]),
                        None => t,
                    };
                }

                // O dono do scope é o componente em cujo template o `form` foi
                // escrito. Um componente importado só de template (sem
                // comportamento registrado) não tem handlers: o submit cai na
                // tela dona, como `route_to_owner` faz para a ação sem regras.
                // Sem isso o `run_on_owner` não achava o dono e descartava o
                // envio em silêncio.
                let Some(owner) = scope
                    .split_once("::")
                    .map(|(o, _)| o.to_string())
                    .filter(|o| !o.is_empty() && self.components.contains_key(o))
                    .or_else(|| self.current_screen.clone())
                else {
                    return iced::Task::none();
                };
                let submit_action = action.clone();
                let error_action = error_action.clone();
                let prefix = if error_prefix.is_empty() {
                    "erro_".to_string()
                } else {
                    error_prefix.clone()
                };

                let task = self.run_on_owner(&owner, false, move |comp, ctx| {
                    let bare = |a: &str| {
                        a.rsplit_once("::")
                            .map(|x| x.1.to_string())
                            .unwrap_or_else(|| a.to_string())
                    };
                    // Build a `forms::Form` from the declared rules, seed it
                    // with the live context values, and validate.
                    let mut builder = forms::FormBuilder::new("form");
                    let mut script_rules: Vec<(String, Vec<String>)> = Vec::new();
                    for f in &fields {
                        let parsed = forms::Validator::parse_rules(&f.rules).unwrap_or_else(|e| {
                            eprintln!("[glacier-ui] form: regra inválida em '{}': {e}", f.name);
                            Vec::new()
                        });
                        let mut builtin = Vec::new();
                        let mut scripts = Vec::new();
                        for v in parsed {
                            match v {
                                forms::Validator::Script(n) => scripts.push(n),
                                other => builtin.push(other),
                            }
                        }
                        if let Some(p) = &f.pattern {
                            builtin.push(forms::Validator::Pattern(p.clone()));
                        }
                        if !scripts.is_empty() {
                            script_rules.push((f.name.clone(), scripts));
                        }
                        let cur = ctx.get(&f.name).cloned().unwrap_or_default();
                        builder = builder
                            .control(forms::FormControl::with_validators(&f.name, cur, builtin));
                    }
                    let mut form = builder.build();
                    form.validate();

                    // `fn:NOME` rules — resolved by the component itself.
                    for (name, rule_names) in &script_rules {
                        let cur = ctx.get(name).cloned().unwrap_or_default();
                        for rn in rule_names {
                            if let Some(msg) = comp.validate_field(rn, &cur, ctx)
                                && let Some(c) = form.get_mut(name)
                            {
                                c.push_error(msg);
                            }
                        }
                    }

                    // Publish `{prefix}{campo}` for every field (blank when ok)
                    // and collect the failures for the handler payload.
                    let mut invalid: Vec<(String, String)> = Vec::new();
                    for f in &fields {
                        let first = form.errors(&f.name).first().cloned();
                        let shown = if first.is_some() {
                            f.msg.clone().or(first).unwrap_or_default()
                        } else {
                            String::new()
                        };
                        ctx.set(&format!("{prefix}{}", f.name), shown.clone());
                        if !shown.is_empty() {
                            invalid.push((f.name.clone(), shown));
                        }
                    }

                    if invalid.is_empty() {
                        comp.on_form_submit(&bare(&submit_action), ctx);
                    } else if !error_action.is_empty() {
                        let payload: Vec<serde_json::Value> = invalid
                            .iter()
                            .map(|(c, m)| serde_json::json!({ "campo": c, "msg": m }))
                            .collect();
                        comp.on_form_validation_error(
                            &bare(&error_action),
                            &serde_json::Value::Array(payload).to_string(),
                            ctx,
                        );
                    }
                });
                return match focus_task {
                    Some(f) => iced::Task::batch([task, f]),
                    None => task,
                };
            }
            EngineMessage::UiFormReset {
                reset_action,
                error_prefix,
                scope,
            } => {
                // Clear every `{prefix}{campo}` key for the form (which drops
                // `:invalid` on the next frame), then route the reset button's
                // own `on_click` so the script can re-seed values.
                let prefix = if error_prefix.is_empty() {
                    "erro_".to_string()
                } else {
                    error_prefix.clone()
                };
                for f in self.collect_form_rules(scope) {
                    self.context_data
                        .insert(format!("{prefix}{}", f.name), String::new());
                }
                if reset_action.is_empty() {
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                return self.route_to_owner(reset_action, |comp, bare_action, ctx| {
                    let acao = component::acao_para(&*comp, bare_action).into_owned();
                    comp.update(&acao, None, ctx);
                });
            }
            EngineMessage::UiEditorAction {
                binding,
                on_change,
                action,
                readonly,
                single_line,
            } => {
                use iced::widget::text_editor::{Action, Edit};
                // Read-only (textarea(readonly)): ignora EDIÇÕES (digitar/apagar/
                // colar), mantendo navegação/seleção/scroll — o texto continua
                // selecionável, copiável e rolável, só não é alterável.
                if *readonly && matches!(action, Action::Edit(_)) {
                    return iced::Task::none();
                }
                // Linha única (`TextInput` comum, apoiado num `text_editor`):
                // `Enter` sem `Form` chega aqui e é engolido; um paste com
                // quebras é reescrito sem elas — o buffer nunca passa de 1 linha.
                let owned_action;
                let action: &Action = if *single_line {
                    match action {
                        Action::Edit(Edit::Enter) => return iced::Task::none(),
                        Action::Edit(Edit::Paste(s)) if s.contains('\n') || s.contains('\r') => {
                            let flat: String =
                                s.chars().filter(|c| *c != '\n' && *c != '\r').collect();
                            owned_action = Action::Edit(Edit::Paste(std::sync::Arc::new(flat)));
                            &owned_action
                        }
                        other => other,
                    }
                } else {
                    action
                };
                let prev = self
                    .editor_synced
                    .get(binding)
                    .or_else(|| self.context_data.get(binding))
                    .cloned()
                    .unwrap_or_default();
                // Antes de aplicar: se isto muda o texto, registra o estado
                // anterior para o "Desfazer" do menu de contexto. Inserção
                // corrida coalesce; paste/apagar abrem um passo novo.
                if matches!(action, Action::Edit(_)) {
                    let structural = !matches!(action, Action::Edit(Edit::Insert(_)));
                    self.edit_history
                        .entry(binding.clone())
                        .or_default()
                        .record(&prev, structural);
                }
                // Apply the edit to the kept editor buffer, then mirror its full
                // text into the context (and `editor_synced`, so the sync step
                // doesn't treat this as an external change).
                let seed = self.context_data.get(binding).cloned().unwrap_or_default();
                let content = self
                    .editors
                    .entry(binding.clone())
                    .or_insert_with(|| crate::textarea::Content::with_text(&seed));
                content.perform(action.clone());
                let text = content.text();
                // Só o texto mudou é que precisa refluir a árvore / avisar o
                // app. Mover o cursor, clicar, rolar ou selecionar (o comum
                // num `TextInput`, que antes era `text_input` e tratava isso
                // sem custo) não mexem no contexto — o iced já redesenha a
                // seleção sozinho depois desta mensagem.
                if text == prev {
                    return iced::Task::none();
                }
                self.grava_vinculo(binding, text.clone());
                self.editor_synced.insert(binding.clone(), text.clone());
                if on_change.is_empty() {
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                // Let the owning component react to the change as well.
                return self.dispatch_interno(&EngineMessage::UiInputChanged {
                    action: on_change.clone(),
                    value: text,
                });
            }
            EngineMessage::UiComboInput {
                binding,
                on_change,
                value,
            } => {
                // Same trick as `UiEditorAction`: write straight into the
                // context AND `combo_synced` together, so `sync_combos` sees
                // its own keystroke as already-synced and doesn't rebuild the
                // `State` (which would reset the in-progress typed text).
                self.context_data.insert(binding.clone(), value.clone());
                self.combo_synced.insert(binding.clone(), value.clone());
                if on_change.is_empty() {
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                return self.dispatch_interno(&EngineMessage::UiInputChanged {
                    action: on_change.clone(),
                    value: value.clone(),
                });
            }
            EngineMessage::UiComboSelected {
                binding,
                on_select,
                value,
            } => {
                self.context_data.insert(binding.clone(), value.clone());
                // Deliberately NOT marking `combo_synced` here, unlike
                // `UiComboInput` above: picking an option (click or Enter) is a
                // discrete, completed action, not an in-progress keystroke, and
                // iced's own `combo_box` overlay handler already zeroed the
                // widget's internal typed-text buffer as part of the pick (see
                // `combo_box::State`'s selection closure upstream) — without a
                // rebuild, that empty buffer sits there until the next value/
                // options change, so refocusing the field renders blank until
                // you click away and the unfocused fallback (which reads
                // `context_data` fresh) kicks back in. Leaving `combo_synced`
                // stale here makes the next `sync_combos()` see a "changed"
                // value and rebuild the `State` from the just-picked option,
                // which reseeds the internal buffer correctly.
                if on_select.is_empty() {
                    let _ = self.reevaluate_all();
                    return iced::Task::none();
                }
                return self.dispatch_interno(&EngineMessage::UiInputChanged {
                    action: on_select.clone(),
                    value: value.clone(),
                });
            }
        };

        // O prefixo `dialog:` (Onda 8, habilitador C) — a terceira família de
        // prefixos de ação, depois do `app:` (0.63) e do `::` de dono.
        //
        // É o que faz um `dialog` ser um widget do catálogo e não uma API de
        // Rust: até aqui, abrir um modal exigia `ctx.show_dialog` num `update`
        // em Rust ou um `confirm()` em Luau, e uma tela puramente declarativa
        // não conseguia. Fica DEPOIS do match de mensagem, e não dentro dele,
        // para valer em qualquer rota que produza uma ação — `<button
        // on_click>`, `menuitem`, um botão de outro diálogo.
        if let Some(alvo) = action.strip_prefix(DIALOG_ACTION_PREFIX) {
            return self.abre_dialogo_nomeado(alvo);
        }

        // A `form_control` inside a `Form` that declared `rules`: after the
        // value lands, keep its `{prefix}{name}` error key honest — cleared on
        // any edit (`validate_on="submit"`, the default: errors only show after
        // a submit and vanish as you fix the field), or re-checked live
        // (`validate_on="change"`).
        let form_field = self.current_screen.as_deref().and_then(|s| {
            let bare = action.rsplit_once("::").map(|x| x.1).unwrap_or(action);
            self.tree_bindings
                .get(s)?
                .form_fields
                .iter()
                .find(|f| f.name == bare)
                .cloned()
        });

        let hint = self.input_hint.take();
        self.route_to_owner(action, move |comp, bare_action, ctx| {
            ctx.input_hint = hint;
            ctx.input_value = hint.and(value).map(str::to_string);
            let acao = component::acao_para(&*comp, bare_action).into_owned();
            comp.update(&acao, value, ctx);
            if let Some(ff) = &form_field {
                let cur = ctx.get(&ff.name).cloned().unwrap_or_default();
                let shown = if ff.validate_on == "change" {
                    validate_field_once(ff, &cur, comp, ctx)
                } else {
                    String::new()
                };
                ctx.set(&ff.error_key, shown);
            }
        })
    }

    /// Mantém o corpo do diálogo **avaliado** enquanto ele estiver em exibição.
    ///
    /// # Por que isto é necessário
    ///
    /// O motor só mantém avaliada a **tela ativa** — é uma economia deliberada
    /// (ver [`GlacierUI::reevaluate_all`]), e o corpo de um diálogo não é a tela
    /// ativa. Sem fixá-lo, [`GlacierUI::render`] falha com "registrado mas não
    /// avaliado" e o cartão aparece **sem o conteúdo**: título, botões, e um
    /// buraco onde deveria estar o campo.
    ///
    /// O `render_current` engole esse erro de propósito (um `dialog` com nome
    /// errado não pode derrubar a tela), e é por isso que o sintoma era mudo.
    ///
    /// A avaliação imediata, além do `pinned`, cobre o caminho do host que
    /// chama `show_dialog` sem uma reavaliação em seguida: o `pinned` só age na
    /// **próxima** reavaliação, e o diálogo aparece já neste quadro.
    fn fixa_corpo_do_dialogo(&mut self, spec: &dialogs::DialogSpec) {
        self.solta_corpo_do_dialogo();
        if let Some(nome) = spec.body.clone() {
            self.pinned.insert(nome.clone());
            let _ = self.evaluate_into_cache(&nome);
            self.dialog_body_fixado = Some(nome);
        }
    }

    /// Solta o corpo fixado por [`GlacierUI::fixa_corpo_do_dialogo`] — sem
    /// isto, todo corpo já exibido continuaria sendo reavaliado a cada quadro
    /// pelo resto da vida do processo.
    fn solta_corpo_do_dialogo(&mut self) {
        if let Some(nome) = self.dialog_body_fixado.take() {
            self.pinned.remove(&nome);
        }
    }

    /// Apaga o rascunho do diálogo que acabou de fechar — toda chave de
    /// contexto que começa com [`dialogs::DIALOG_KEY_PREFIX`] — e solta o corpo
    /// que ele mantinha avaliado.
    ///
    /// # Por que isto existe
    ///
    /// O corpo de um diálogo é avaliado no contexto do app, e é isso que faz um
    /// diálogo com campo dispensar estado por instância: o que o usuário digita
    /// mora numa chave comum, como o de qualquer `textinput`. O preço é que a
    /// chave **sobrevive** ao diálogo, e a segunda abertura viria preenchida
    /// com a resposta da primeira — o bug que ninguém reporta e todo mundo
    /// estranha.
    ///
    /// Roda em todo fechamento (botão, dismiss, `dialog:close`, `close_dialog`)
    /// e **depois** de a resposta ter sido lida, nunca antes: quem lê é o
    /// `DialogButton`, e ele lê da chave que esta função apaga.
    /// Volta uma tela, ou entrega o pedido ao `on_back` da atual. Devolve `false` se não havia
    /// para onde voltar.
    fn volta(&mut self) -> (iced::Task<EngineMessage>, bool) {
        if !self.back_shortcuts {
            return (iced::Task::none(), false);
        }
        // Sem histórico o motor não tem para onde voltar: quem sabe é a tela (`on_back`), nos
        // apps que guardam o caminho em chaves.
        let (task, voltou) = if self.history.is_empty() {
            let Some(owner) = self.current_screen.clone() else {
                return (iced::Task::none(), false);
            };
            // Uma tela sem componente nem roda a closure: também não há o que fechar.
            let mut voltou = false;
            let task = self.run_on_owner(&owner, false, |comp, ctx| {
                comp.on_back(ctx);
                voltou = !ctx.sem_volta;
            });
            (task, voltou)
        } else {
            (self.navigate_with_hooks(component::Nav::Back), true)
        };
        let _ = self.reevaluate_all();
        (task, voltou)
    }

    /// O que o Escape faz agora: um menu aberto fecha primeiro (pode ser o de
    /// um campo dentro do diálogo); sem menu, o diálogo aberto desiste pelo
    /// seu botão neutro (Cancelar/Não), como o clique nele; sem botão neutro,
    /// vale o clique-fora (que só fecha se o diálogo for dispensável). Um
    /// progresso sem `on_cancel` não tem botão neutro nem é dispensável: o
    /// Escape não o fecha.
    fn alvo_do_escape(&self) -> EngineMessage {
        if self.active_menu.is_some() {
            return EngineMessage::MenuDismiss;
        }
        let Some(d) = &self.dialog else {
            return EngineMessage::MenuDismiss;
        };
        match d
            .buttons
            .iter()
            .find(|b| b.role == dialogs::ButtonRole::Neutral)
        {
            Some(b) => EngineMessage::DialogButton(b.action.clone()),
            None => EngineMessage::DialogDismiss,
        }
    }

    fn limpa_rascunho_de_dialogo(&mut self) {
        self.solta_corpo_do_dialogo();
        self.context_data
            .retain(|k, _| !k.starts_with(dialogs::DIALOG_KEY_PREFIX));
    }

    /// Abre o `dialog(name = "…")` declarado no markup, ou fecha o que estiver
    /// aberto quando o alvo é `close`/`fechar`.
    ///
    /// Um nome que não existe é **ignorado em silêncio**, e essa é uma escolha:
    /// a alternativa seria derrubar o app por causa de um `on_click` com erro de
    /// digitação. O lugar de apontar isso é a validação de template, que
    /// enxerga a linha e a coluna; aqui só existe a string.
    fn abre_dialogo_nomeado(&mut self, alvo: &str) -> iced::Task<EngineMessage> {
        let alvo = alvo.trim();
        if alvo.is_empty() || alvo == "close" || alvo == "fechar" {
            self.dialog = None;
            self.dialog_resume = None;
            self.limpa_rascunho_de_dialogo();
            return iced::Task::none();
        }
        if let Some(mut spec) = self.dialog_defs.get(alvo).cloned() {
            // Título, mensagem e rótulos dos botões aceitam `{chave}` e
            // `{t('…')}`: são resolvidos AQUI, contra o contexto do instante em
            // que o diálogo abre (um handler pode ter semeado as chaves antes).
            spec.title = self.interpolate(&spec.title);
            spec.message = self.interpolate(&spec.message);
            for b in &mut spec.buttons {
                b.label = self.interpolate(&b.label);
            }
            self.fixa_corpo_do_dialogo(&spec);
            self.dialog = Some(spec);
            // Um diálogo declarativo nunca retoma corrotina: se havia um
            // `confirm()` pendente, ele acabou de perder a janela dele. Zerar
            // aqui evita que o próximo clique retome a corrotina errada com a
            // resposta deste diálogo.
            self.dialog_resume = None;
        }
        iced::Task::none()
    }

    /// Every `form_control` node under the `Form` identified by `scope`
    /// (`"{owner}::{name}"`), paired with its declarative validation config, in
    /// document order. Returns **empty** when no control in that form carries a
    /// `rules` (or `pattern`) attribute — the signal for the caller to keep the
    /// legacy "always `on_form_submit`" contract. Otherwise it returns *every*
    /// control (rule-less ones included, so the built `forms::Form` is complete).
    ///
    /// The tree is evaluated **on demand** when it is not cached. Reading only
    /// the cache made an absent tree look like a form with no `rules`, and the
    /// caller then routed an *invalid* form to `on_form_submit` without a word —
    /// `reevaluate_all` keeps only the current screen (and pinned templates)
    /// evaluated, so "not cached" is a normal state, not an error.
    fn collect_form_rules(&mut self, scope: &str) -> Vec<FormFieldRules> {
        let owner = scope
            .split_once("::")
            .map(|(o, _)| o)
            .filter(|o| !o.is_empty());
        // Same precedence as before: the owner's own tree when it is cached, the
        // current screen otherwise (a child component's form lives inlined in
        // the screen's tree), and the owner itself as the last resort.
        let alvo = match owner {
            Some(o) if self.evaluated_templates.contains_key(o) => Some(o.to_string()),
            _ => self
                .current_screen
                .clone()
                .or_else(|| owner.map(str::to_string)),
        };
        let Some(alvo) = alvo else {
            return Vec::new();
        };
        let tree = match self.evaluated(&alvo) {
            Ok(tree) => tree,
            Err(erro) => {
                eprintln!(
                    "[glacier-ui] <form> '{scope}': não consegui avaliar '{alvo}' para ler as \
                     regras: {erro}"
                );
                return Vec::new();
            }
        };
        let mut out = Vec::new();
        let mut any_rules = false;
        collect_form_rules_walk(tree, scope, &mut out, &mut any_rules);
        if any_rules { out } else { Vec::new() }
    }

    /// Resolves which component owns `action` (an action namespaced as
    /// `Child::act`, produced when a `Component` subtree is inlined, routes
    /// to `Child` when it has registered behavior; otherwise — and for plain,
    /// un-namespaced actions — it falls back to the active screen), then
    /// calls `route` with that component and the de-namespaced action,
    /// applies any navigation it requested, re-evaluates, and turns its
    /// requested effects into `iced::Task`s. Shared by the generic `update()`
    /// dispatch path and `on_form_submit` ([`EngineMessage::UiSubmit`]), which
    /// route to different [`component::Component`] methods but need identical
    /// owner-resolution/nav/reevaluate/effects plumbing.
    fn route_to_owner(
        &mut self,
        action: &str,
        route: impl FnOnce(&mut dyn component::Component, &str, &mut component::Context),
    ) -> iced::Task<EngineMessage> {
        // `Cartao@@3f2a::bater`: o dono é o `Cartao`, e a ação é DESTA instância
        // (Frente 2) — o estado dela é o que o handler lê e escreve.
        let mut instancia: Option<String> = None;
        let action_sem_instancia;
        let action = match action.split_once("::") {
            Some((prefixo, rest)) if prefixo.contains("@@") => {
                let (comp, inst) = prefixo.split_once("@@").unwrap_or((prefixo, ""));
                instancia = Some(inst.to_string());
                action_sem_instancia = format!("{comp}::{rest}");
                action_sem_instancia.as_str()
            }
            _ => action,
        };
        let (owner, bare_action) = match action.split_once("::") {
            Some((prefix, rest)) if self.components.contains_key(prefix) => {
                (prefix.to_string(), rest.to_string())
            }
            // `app::nome`: o script do app. Uma tela chamada `app` tem
            // precedência (o braço acima).
            Some(("app", rest)) if self.components.contains_key(APP_SCRIPT) => {
                (APP_SCRIPT.to_string(), rest.to_string())
            }
            Some((prefixo, rest)) => {
                // Um dono sem script (componente só de UI) cai na tela, e é o
                // esperado. Um dono que não é NADA registrado é engano de escrita
                // — a ação ainda vai para a tela, mas não calada (Frente 6).
                if !prefixo.contains(':')
                    && !self
                        .inputs
                        .has_template(prefixo.split_once("@@").map_or(prefixo, |(c, _)| c))
                    && prefixo != "app"
                {
                    avisa_dono_desconhecido(prefixo, rest);
                }
                match &self.current_screen {
                    Some(screen) => (screen.clone(), rest.to_string()),
                    None => return iced::Task::none(),
                }
            }
            None => match &self.current_screen {
                Some(screen) => (screen.clone(), action.to_string()),
                None => return iced::Task::none(),
            },
        };

        // `salvar()` — a forma canônica de uma ação sem argumento (Frente 6) — chega
        // ao componente como `salvar`, o nome que um `update` Rust casa e que o
        // despacho Luau chama sem argumento nenhum (nem um `""`).
        let bare_action = sem_parenteses_vazios(&bare_action).to_string();
        // Um COMANDO de ViewModel: o prefixo da ação (`Cartao@@3f2a::bater`) é um
        // componente com `viewmodel` e o nome é um comando dele. Quem recebe é
        // decidido acima como sempre — com script, o próprio componente; sem, a tela
        // atual — e o que muda é que o `Context` leva também a componente: é o módulo
        // DELA que a VM tem de carregar, e o nome não é um handler global. Não sendo
        // comando, nada aqui: a ação cai no handler da tela, que é o que permite
        // migrar uma tela por vez. Ver `docs/PLANO_VIEWMODEL.md`.
        let vm_chamada = (|| {
            let (prefixo, _) = action.split_once("::")?;
            let comp = prefixo.split_once("@@").map_or(prefixo, |(c, _)| c);
            let inst = instancia.as_deref()?;
            let declaracao = self.viewmodels.get(comp)?.clone();
            let nome = crate::eval::nome_do_handler(&bare_action);
            let recarga = declaracao.recarga(&bare_action).is_some();
            if nome.is_empty() || !(recarga || declaracao.e_comando(nome)) {
                return None;
            }
            let props = self
                .instancias_montadas
                .get(&format!("{comp}@@{inst}"))
                .cloned()
                .unwrap_or_default();
            Some(component::VmChamada {
                componente: comp.to_string(),
                instancia: inst.to_string(),
                declaracao,
                props,
                // Um comando nunca reinicia a instância: reiniciar é da passada.
                reinicia: false,
            })
        })();
        // O comando é de um ViewModel, mas quem recebe precisa ter uma VM: o módulo é
        // carregado na VM da TELA dona (a mesma do `script`), para os `require` do
        // ViewModel serem os mesmos objetos que os handlers da tela já usam. Uma tela
        // sem `script` não tem VM nenhuma — e o clique não faria nada em silêncio.
        if vm_chamada.is_some() && !self.components.contains_key(&owner) {
            avisa_viewmodel_sem_maquina(&owner);
        }
        self.run_on_owner(&owner, false, move |comp, ctx| {
            ctx.instancia = instancia;
            ctx.vm = vm_chamada;
            route(comp, &bare_action, ctx)
        })
    }

    /// Borrows the component named `owner`, runs `run` against it and a fresh
    /// [`component::Context`], then applies everything the context accumulated —
    /// navigation, dialog, toasts, a re-evaluation — and turns its async
    /// requests into `iced::Task`s: each [`component::Effect`] into an
    /// `EffectOutcome` task, and each `fetch` ([`component::PendingFetch`]) into
    /// an HTTP task ([`crate::net::perform`]) whose completion comes back as
    /// [`EngineMessage::LuaResume`] to resume the suspended Lua coroutine.
    /// Shared by [`GlacierUI::route_to_owner`] and the `LuaResume` path.
    /// `coalesce_reeval`: quando `true` (mensagens de stream de alta frequência),
    /// a reavaliação final é limitada por [`STREAM_REEVAL_INTERVAL`] via
    /// [`GlacierUI::request_stream_reeval`] em vez de rodar a cada chamada — a
    /// menos que o handler tenha produzido uma mudança visual imediata (nav,
    /// dialog ou toast), caso em que reavalia na hora mesmo assim.
    fn run_on_owner<'a>(
        &mut self,
        owner: &str,
        coalesce_reeval: bool,
        run: impl FnOnce(&mut dyn component::Component, &mut component::Context) + 'a,
    ) -> iced::Task<EngineMessage> {
        self.run_on_owner_dyn(owner, coalesce_reeval, Box::new(run))
    }

    /// O corpo de [`GlacierUI::run_on_owner`], sem genéricos: ele se chama a si
    /// mesmo (retomar uma corrotina cujo diálogo nem chegou a abrir), e um
    /// genérico recursivo com closures diferentes estoura o limite de instanciação.
    #[allow(clippy::type_complexity)]
    fn run_on_owner_dyn<'a>(
        &mut self,
        owner: &str,
        coalesce_reeval: bool,
        run: Box<dyn FnOnce(&mut dyn component::Component, &mut component::Context) + 'a>,
    ) -> iced::Task<EngineMessage> {
        // Disjoint per-field borrows (`components` vs `context_data`) are
        // accepted by the borrow checker when done inline like this.
        let (
            nav,
            effects,
            dialog,
            toasts,
            fetches,
            file_dialogs,
            streams,
            stream_cmds,
            timers,
            windows,
            broadcasts,
            app_events,
            notifications,
            clipboard_writes,
            close_self,
            minimize_self,
            fullscreen_self,
            fullscreen_target,
            editor_appends,
            style_req,
            imports,
        ) = if let Some(comp) = self.components.get_mut(owner) {
            let mut ctx = component::Context::new(&mut self.context_data);
            ctx.set_viewport(self.inputs.viewport());
            run(comp.as_mut(), &mut ctx);
            (
                ctx.nav,
                ctx.effects,
                ctx.dialog,
                ctx.toasts,
                ctx.fetches,
                ctx.file_dialogs,
                ctx.streams,
                ctx.stream_cmds,
                ctx.timers,
                ctx.windows,
                ctx.broadcasts,
                ctx.app_events,
                ctx.notifications,
                ctx.clipboard_writes,
                ctx.close_self,
                ctx.minimize_self,
                ctx.fullscreen_self,
                ctx.fullscreen_target,
                ctx.editor_appends,
                ctx.style,
                ctx.imports,
            )
        } else {
            return iced::Task::none();
        };

        // `set_style(nome)` do handler: troca o estilo (paleta + underlay). A
        // reavaliação do fim deste método já pega o estilo novo.
        let style_changed = style_req.is_some_and(|name| self.install_style_by_name(&name));

        // Appends incrementais a textarea (append_textarea): insere `text` no
        // fim do Content mantido, sem recriar (preserva scroll; O(text)), e
        // sincroniza context_data + editor_synced para `clipboard:` copiar tudo e
        // sync_editors não reconstruir depois. Ver `Context::append_textarea`.
        self.apply_editor_appends(editor_appends);

        // Broadcasts para as outras janelas e o pedido de fechar a própria: só
        // acumulados aqui; o daemon/runtime os consome (`take_pending_broadcasts`
        // / `take_close_requested`) após o `dispatch`.
        self.pending_broadcasts.extend(broadcasts);
        self.pending_app_events.extend(app_events);
        let mut app_task = iced::Task::none();
        while let Some(event) = self.pending_app_events.pop() {
            app_task = self.deliver_app_event(&event.event, &event.payload);
        }
        self.pending_close_self |= close_self;
        self.pending_minimize_self = minimize_self.or(self.pending_minimize_self.take());
        if fullscreen_self.is_some() {
            self.mira_a_tela_cheia(&fullscreen_target);
        }
        self.pending_fullscreen_self = fullscreen_self.or(self.pending_fullscreen_self.take());

        // Notificações nativas do SO (ver Context::notify): entregues fora da
        // thread de UI — o backend é síncrono/bloqueante. São eventos raros e
        // fire-and-forget: um thread destacado por notificação, sem realimentar
        // nada ao componente; falha ao entregar só loga (ver emit_os_notification).
        // O interruptor global da bandeja ("Disable/Enable notifications") é
        // consultado aqui: desligado, o `notify()` do componente vira no-op
        // silencioso (nada de janela de UI a mudar — só não emitimos ao SO).
        for spec in notifications {
            if crate::tray::notifications_enabled() {
                #[cfg(not(target_arch = "wasm32"))]
                std::thread::spawn(move || emit_os_notification(spec));
                // Sem thread nem D-Bus no navegador: vai para o console, para não
                // sumir sem rastro.
                #[cfg(target_arch = "wasm32")]
                eprintln!(
                    "notify() não é suportado na web: {} — {}",
                    spec.title, spec.body
                );
            }
        }

        // Novas janelas pedidas pelo componente: resolve `Named` para o caminho
        // do arquivo (a nova janela sobe um motor independente que o carrega do
        // zero) e enfileira em `pending_windows` para o daemon abrir.
        for mut spec in windows {
            if let component::WindowSource::Named(name) = &spec.source {
                // Num app, o nome é o de uma TELA do manifesto: a janela nova
                // carrega o manifesto e abre nela (as telas inline não têm
                // arquivo próprio, e os componentes globais precisam vir junto).
                if self.is_app_screen(name) {
                    spec.source = component::WindowSource::AppScreen(name.clone());
                    self.pending_windows.push(spec);
                    continue;
                }
                match self.registered_components.get(name) {
                    Some(path) => spec.source = component::WindowSource::File(path.clone()),
                    None => {
                        eprintln!("open_window: componente '{name}' não registrado; ignorando");
                        continue;
                    }
                }
            }
            self.pending_windows.push(spec);
        }

        // Mudança visual imediata? Nav/dialog/toast/estilo precisam refletir na hora,
        // então cancelam a coalescência (senão um toast pedido por um handler de
        // stream poderia demorar até um tick para aparecer).
        let visual_change =
            nav.is_some() || dialog.is_some() || !toasts.is_empty() || style_changed;

        // Navegação com ganchos: `on_leave` na tela que sai (ainda atual) e
        // fecha seus streams `scope = "screen"`; troca; `on_enter` na que chega.
        // Dentro de um gancho (`in_lifecycle`) o pedido de navegação é ignorado,
        // para um `nav()` em `on_leave` não encadear ganchos sem fim.
        let mut nav_tasks: Vec<iced::Task<EngineMessage>> = Vec::new();
        for pedido in imports {
            nav_tasks.push(self.atende_import(owner, pedido));
        }
        if let Some(nav) = nav {
            nav_tasks.push(self.navigate_with_hooks(nav));
        }

        match dialog {
            Some(component::DialogAction::Show(spec)) => {
                self.fixa_corpo_do_dialogo(&spec);
                self.dialog = Some(spec);
                self.dialog_resume = None;
            }
            // `confirm()` suspensivo da camada Lua: além de exibir o diálogo,
            // registra quem retomar (`owner`, `id`) quando o usuário escolher.
            Some(component::DialogAction::ShowResumable(spec, id, resume_key)) => {
                self.fixa_corpo_do_dialogo(&spec);
                self.dialog = Some(spec);
                self.dialog_resume = Some(PendingDialogResume {
                    owner: owner.to_string(),
                    id,
                    resume_key,
                    nomeado: false,
                });
            }
            Some(component::DialogAction::OpenNamedResumable(nome, id)) => {
                if self.dialog_defs.contains_key(nome.trim()) {
                    let _ = self.abre_dialogo_nomeado(&nome);
                    self.dialog_resume = Some(PendingDialogResume {
                        owner: owner.to_string(),
                        id,
                        resume_key: None,
                        nomeado: true,
                    });
                } else {
                    // Nome inexistente: nada abre, e a corrotina não pode ficar
                    // presa — retoma já, com `nil`.
                    nav_tasks.push(self.run_on_owner(owner, false, move |comp, ctx| {
                        comp.resume_dialog(id, component::DialogOutcome::Cancelled, ctx);
                    }));
                }
            }
            Some(component::DialogAction::OpenNamed(nome)) => {
                // Sem limpar o rascunho: o handler acabou de semear `__dialog.*`.
                let _ = self.abre_dialogo_nomeado(&nome);
            }
            Some(component::DialogAction::Close) => {
                self.dialog = None;
                self.dialog_resume = None;
                self.limpa_rascunho_de_dialogo();
            }
            None => {}
        }

        for spec in toasts {
            self.show_toast(spec);
        }

        if coalesce_reeval && !visual_change {
            self.request_stream_reeval();
        } else {
            self.last_stream_reeval = Some(iced::time::Instant::now());
            self.pending_reeval = false;
            let _ = self.reevaluate_all();
        }

        // Turn each requested effect into an iced Task whose completion feeds an
        // EffectOutcome (data patch + optional toast) back through dispatch.
        let mut tasks: Vec<iced::Task<EngineMessage>> = effects
            .into_iter()
            .map(|effect| match effect {
                component::Effect::Perform(future) => {
                    iced::Task::perform(future, EngineMessage::EffectOutcome)
                }
                component::Effect::Action { action, value } => {
                    iced::Task::done(EngineMessage::UiInputChanged { action, value })
                }
            })
            .collect();

        // `copy(texto)` do Luau / `Context::copy_to_clipboard`.
        for text in clipboard_writes {
            tasks.push(iced::clipboard::write(text));
        }

        // Each `fetch` becomes an async HTTP task; its result is routed back to
        // this same component to resume the coroutine that awaited it.
        for req in fetches {
            let id = req.id;
            let owner_name = owner.to_string();
            tasks.push(fetch_task(req, id, owner_name));
        }

        // Each native file/folder dialog request becomes an async task (the
        // OS dialog runs off the UI thread); its result routes back to this
        // same component to resume the coroutine that awaited it — same
        // shape as `fetches` above.
        for req in file_dialogs {
            let id = req.id;
            let owner_name = owner.to_string();
            tasks.push(iced::Task::perform(
                crate::file_dialog::run(req.spec),
                move |result| EngineMessage::FileDialogResume {
                    owner: owner_name.clone(),
                    id,
                    result,
                },
            ));
        }

        // Each `after(ms, fn)` becomes a `tokio::time::sleep` task; on firing it
        // routes back to this same component's `resume_timer` (cancellation is
        // handled Lua-side, by dropping the handler — see `LuauComponent::timers`
        // — so a cancelled id's task still fires here but is a no-op).
        for t in timers {
            let id = t.id;
            let owner_name = owner.to_string();
            let dur = std::time::Duration::from_millis(t.delay_ms);
            tasks.push(iced::Task::perform(crate::timer::sleep(dur), move |()| {
                EngineMessage::LuauTimer {
                    owner: owner_name.clone(),
                    id,
                }
            }));
        }

        // Newly opened streams are just recorded; `subscription()` (re-evaluated
        // by the runtime after this update) turns them into live connections.
        for req in streams {
            self.active_streams.insert((owner.to_string(), req.id), req);
        }

        // Outbound `conn:send`/`conn:close`: for a live WebSocket, hand the
        // command to its channel. A `close` on a stream without a sender (SSE,
        // read-only) can't be signalled to the task, so we stop it by dropping
        // the subscription (removing it from `active_streams`).
        for cmd in stream_cmds {
            let key = (owner.to_string(), cmd.id);
            match cmd.kind {
                component::StreamCommandKind::Send => {
                    if let Some(sender) = self.stream_senders.get_mut(&key) {
                        let _ = sender.try_send(net::WsCommand::Send(cmd.text));
                    }
                }
                component::StreamCommandKind::Close => {
                    tasks.extend(self.close_stream(&key));
                }
            }
        }

        tasks.extend(nav_tasks);
        tasks.push(app_task);
        iced::Task::batch(tasks)
    }

    /// Fecha o stream `key`. WebSocket: pede o fechamento gracioso pelo canal e
    /// a própria task emite `Closed`. SSE (só leitura, sem canal): tira da lista
    /// — o que derruba a subscription sem a task emitir nada — e entrega o
    /// `Closed` por uma `Task`; sem isso o `on_close` do Lua nunca roda e o
    /// registro do stream (com as refs dos handlers) vazaria.
    fn close_stream(&mut self, key: &(String, u64)) -> Option<iced::Task<EngineMessage>> {
        if let Some(sender) = self.stream_senders.get_mut(key) {
            let _ = sender.try_send(net::WsCommand::Close);
            None
        } else if self.active_streams.remove(key).is_some() {
            Some(iced::Task::done(EngineMessage::LuauStream {
                owner: key.0.clone(),
                id: key.1,
                event: net::StreamEvent::Closed,
            }))
        } else {
            None
        }
    }

    /// Aplica uma navegação rodando os ganchos: `on_leave` na tela que sai (ainda
    /// atual) e o fechamento dos seus streams `scope = "screen"`; a troca;
    /// `on_enter` na que chega. É o caminho tanto da navegação pedida pelo
    /// script (`navigate()`) quanto da do markup (`navigate_to=`). Dentro de um
    /// gancho (`in_lifecycle`) o pedido é ignorado, para um `navigate()` em
    /// `on_leave` não encadear ganchos sem fim; navegar para a tela já ativa (ou
    /// voltar sem histórico) não dispara nada.
    fn navigate_with_hooks(&mut self, nav: component::Nav) -> iced::Task<EngineMessage> {
        if self.in_lifecycle {
            return iced::Task::none();
        }
        let target = match &nav {
            component::Nav::To(s) => Some(s.clone()),
            component::Nav::Back => self.history.last().cloned(),
        };
        let changes = target
            .as_ref()
            .is_some_and(|t| self.current_screen.as_deref() != Some(t.as_str()));
        let mut tasks = Vec::new();
        if changes {
            tasks.push(self.leave_current_screen());
        }
        match nav {
            component::Nav::To(s) => self.navigate_to(&s),
            component::Nav::Back => self.navigate_back(),
        }
        if changes && let Some(t) = target {
            tasks.push(self.enter_screen(&t));
        }
        iced::Task::batch(tasks)
    }

    /// Sai da tela atual: roda o `on_leave` dela e fecha os streams que ela
    /// abriu com `scope = "screen"`. Não troca a tela — quem chama troca depois.
    fn leave_current_screen(&mut self) -> iced::Task<EngineMessage> {
        let Some(owner) = self.current_screen.clone() else {
            return iced::Task::none();
        };
        self.in_lifecycle = true;
        let mut tasks = vec![self.run_on_owner(&owner, false, |comp, ctx| comp.on_leave(ctx))];
        self.in_lifecycle = false;
        let keys: Vec<(String, u64)> = self
            .active_streams
            .iter()
            .filter(|((o, _), req)| *o == owner && req.scope_screen)
            .map(|(k, _)| k.clone())
            .collect();
        for key in keys {
            tasks.extend(self.close_stream(&key));
        }
        iced::Task::batch(tasks)
    }

    /// Chega a `name` (já a tela atual): roda o `on_enter` dela.
    fn enter_screen(&mut self, name: &str) -> iced::Task<EngineMessage> {
        self.in_lifecycle = true;
        let task = self.run_on_owner(name, false, |comp, ctx| comp.on_enter(ctx));
        self.in_lifecycle = false;
        task
    }

    /// Retira e devolve as janelas que os componentes deste motor pediram para
    /// abrir desde a última chamada (ver [`component::Context::open_window`]). O
    /// runner [`daemon::GlacierDaemon`] chama isto após cada `dispatch` e
    /// transforma cada [`component::WindowSpec`] numa janela real do iced.
    pub fn take_pending_windows(&mut self) -> Vec<component::WindowSpec> {
        std::mem::take(&mut self.pending_windows)
    }

    /// Retira e devolve os broadcasts que os componentes deste motor pediram para
    /// enviar desde a última chamada (ver [`component::Context::broadcast`]). O
    /// runner [`daemon::GlacierDaemon`] chama isto após cada `dispatch` e entrega
    /// cada mensagem às **outras** janelas via [`GlacierUI::deliver_broadcast`].
    pub fn take_pending_broadcasts(&mut self) -> Vec<component::BroadcastMessage> {
        std::mem::take(&mut self.pending_broadcasts)
    }

    /// Retira e devolve se um componente deste motor pediu para fechar a própria
    /// janela desde a última chamada (ver [`component::Context::close_window`]).
    /// O runner [`daemon::GlacierDaemon`] chama isto após cada `dispatch`; quando
    /// `true`, fecha a janela dona deste motor.
    pub fn take_close_requested(&mut self) -> bool {
        std::mem::take(&mut self.pending_close_self)
    }

    /// Retira e devolve o pedido de minimizar ou restaurar a própria janela (ver
    /// [`component::Context::minimize_window`]). O runner o consome após cada
    /// `dispatch`.
    pub fn take_minimize_requested(&mut self) -> Option<component::MinimizeRequest> {
        self.pending_minimize_self.take()
    }

    /// Retira e devolve o pedido de tela cheia da própria janela (ver
    /// [`component::Context::fullscreen_window`]). O runner o consome após cada `dispatch`.
    pub fn take_fullscreen_requested(&mut self) -> Option<component::FullscreenRequest> {
        self.pending_fullscreen_self.take()
    }

    /// Entrega um broadcast (`event`, `payload`) ao componente da tela atual
    /// deste motor, chamando seu [`Component::on_broadcast`] (a
    /// [`crate::luau::LuauComponent`] roteia para a função Lua global
    /// `on_broadcast`). Chamado pelo runner nas janelas que **não** enviaram a
    /// mensagem. Sem tela atual, é no-op.
    pub fn deliver_broadcast(&mut self, event: &str, payload: &str) -> iced::Task<EngineMessage> {
        let Some(owner) = self.current_screen.clone() else {
            return iced::Task::none();
        };
        self.run_on_owner(&owner, false, |comp, ctx| {
            comp.on_broadcast(event, payload, ctx)
        })
    }

    /// Entrega `app.emit(...)` ao componente da tela atual (na própria janela).
    /// Markup `on_app_event = acao()` é processado na avaliação; Luau usa
    /// `on_app_event(event, payload)`.
    pub fn deliver_app_event(&mut self, event: &str, payload: &str) -> iced::Task<EngineMessage> {
        let Some(owner) = self.current_screen.clone() else {
            return iced::Task::none();
        };
        let mut tarefas = Vec::new();
        for action in self
            .evaluated_templates
            .get(&owner)
            .map(acoes_app_event)
            .unwrap_or_default()
        {
            tarefas.push(self.route_to_owner(&action, |comp, action, ctx| {
                comp.update(action, Some(payload), ctx);
            }));
        }
        tarefas.push(self.run_on_owner(&owner, false, |comp, ctx| {
            comp.on_app_event(event, payload, ctx)
        }));
        iced::Task::batch(tarefas)
    }

    /// Avisa o componente da tela atual que este motor está sendo descartado,
    /// chamando seu [`Component::on_destroy`] (a [`crate::luau::LuauComponent`]
    /// roteia para a função Lua global `on_destroy`). Chamado pelo runner
    /// [`daemon::GlacierDaemon`] ao fechar uma janela de verdade, **antes** de
    /// soltar o motor — soltá-lo derruba as subscriptions (e portanto os
    /// streams `sse`/`websocket`). A `Task` devolvida carrega os efeitos de
    /// rede que o gancho pediu (ex.: um `fetch` de despedida). Sem tela atual,
    /// é no-op.
    pub fn destroy(&mut self) -> iced::Task<EngineMessage> {
        let Some(owner) = self.current_screen.clone() else {
            return iced::Task::none();
        };
        self.run_on_owner(&owner, false, |comp, ctx| comp.on_destroy(ctx))
    }

    /// Aggregates the [`Component::subscription`] of every registered component
    /// into a single `iced::Subscription`. Wire it into your app's
    /// `subscription(&self)` so component-owned event sources (sockets, timers)
    /// stay live; their emitted [`EngineMessage::ContextPatch`] values are just
    /// forwarded to [`GlacierUI::dispatch`].
    pub fn subscription(&self) -> iced::Subscription<EngineMessage> {
        let mut subs: Vec<_> = self.components.values().map(|c| c.subscription()).collect();
        // Nota: os listeners globais de evento (drag-end, Tab, resize→viewport)
        // NÃO ficam aqui. No modelo daemon eles são registrados uma única vez no
        // nível do daemon (ver [`daemon`]), usando o `window::Id` que o callback
        // recebe para rotear ao motor certo — se cada motor os registrasse, o
        // iced fundiria os recipes idênticos num só.
        //
        // Long-lived streams opened by components' Lua (`sse`/`websocket`): one
        // subscription each, keyed by `StreamKey` so the runtime keeps it alive
        // while it's in `active_streams` and drops it once removed. `engine_id`
        // isola os streams desta janela dos de outra rodando o mesmo componente.
        for ((owner, id), req) in &self.active_streams {
            let key = net::StreamKey {
                engine_id: self.engine_id,
                owner: owner.clone(),
                id: *id,
                kind: req.kind,
                url: req.url.clone(),
                headers: req.headers.clone(),
            };
            subs.push(iced::Subscription::run_with(key, build_stream));
        }
        iced::Subscription::batch(subs)
    }

    /// Guarda um `lazy_import`: só o caminho. O alias vale no app inteiro (é o
    /// nome que `import_component` e `render` usam), então não pode ser o de um
    /// builtin, de um componente registrado ou de outro arquivo.
    fn declara_lazy(&mut self, component: &str, alias: &str, path: String) -> Result<()> {
        let erro = |message: String| GlacierError::Link {
            component: component.to_string(),
            message,
        };
        let carregado = match self.lazy_imports.get(alias) {
            Some(d) if d.path == path => return Ok(()),
            // Hot reload: o mesmo arquivo trocou o `href`.
            Some(d) if d.declarado_por == component => d.carregado,
            Some(d) => {
                return Err(erro(format!(
                    "lazy_import `{alias}` já aponta para '{}'; use outro `as` para '{path}'",
                    d.path
                )));
            }
            None if self.inputs.has_template(alias) => {
                return Err(erro(format!(
                    "lazy_import `{alias}`: já existe um componente com esse nome; use outro `as`"
                )));
            }
            None => false,
        };
        self.lazy_imports.insert(
            alias.to_string(),
            LazyImport {
                path: path.clone(),
                declarado_por: component.to_string(),
                carregado,
            },
        );
        if carregado {
            self.register_component_inner(alias, &path)?;
        }
        Ok(())
    }

    /// Carrega um componente pedido por `import_component` — o AST, os estilos, os
    /// imports dele e a VM do script só nascem aqui. Idempotente.
    fn importa_lazy(&mut self, owner: &str, target: &str, alias: Option<&str>) -> Result<()> {
        let alias = match alias {
            Some(alias) => {
                let importador = self.registered_components.get(owner).cloned();
                let path = self.resolve_import_href(target, importador.as_deref());
                self.declara_lazy(owner, alias, path)?;
                alias
            }
            None => target,
        };
        let Some(d) = self.lazy_imports.get(alias) else {
            return Err(GlacierError::Link {
                component: owner.to_string(),
                message: format!(
                    "import_component: `{alias}` não foi declarado com `lazy_import(href = …, as = {alias})`"
                ),
            });
        };
        if d.carregado {
            return Ok(());
        }
        let path = d.path.clone();
        if let Err(e) = self.register_component_inner(alias, &path) {
            // Meio registrado é pior que não registrado: a próxima tentativa parte do zero.
            self.descarrega(alias);
            return Err(e);
        }
        if let Some(d) = self.lazy_imports.get_mut(alias) {
            d.carregado = true;
        }
        Ok(())
    }

    /// `unload_component`: esquece o que o registro de um lazy import criou. Os
    /// componentes que ele importou ficam (outra tela pode usá-los).
    fn descarrega(&mut self, alias: &str) {
        let Some(d) = self.lazy_imports.get_mut(alias) else {
            return;
        };
        d.carregado = false;
        self.inputs.remove_template(alias);
        self.folhas_locais.remove(alias);
        self.registered_components.remove(alias);
        self.file_mod_times.remove(alias);
        self.viewmodels.remove(alias);
        self.components.remove(alias);
        self.script_only_components.remove(alias);
        self.evaluated_templates.remove(alias);
        self.active_streams.retain(|(dono, _), _| dono != alias);
    }

    fn atende_import(
        &mut self,
        owner: &str,
        pedido: component::PendingImport,
    ) -> iced::Task<EngineMessage> {
        match pedido {
            component::PendingImport::Unload(alias) => {
                self.descarrega(&alias);
                iced::Task::none()
            }
            component::PendingImport::Load { id, target, alias } => {
                let saida = match self.importa_lazy(owner, &target, alias.as_deref()) {
                    Ok(()) => component::DialogOutcome::Cancelled, // `nil`: sem erro
                    Err(e) => component::DialogOutcome::Value(e.to_string()),
                };
                self.run_on_owner(owner, false, move |comp, ctx| {
                    comp.resume_dialog(id, saida, ctx);
                })
            }
        }
    }

    /// Parses and stores a component plus its imports, without re-evaluating.
    fn register_component_inner(&mut self, name: &str, path: &str) -> Result<()> {
        if let Some(lib) = bibliotecas::dona(path)
            && !self.confere_biblioteca(name, &lib, !cfg!(debug_assertions))?
        {
            return self.registra_biblioteca_ausente(name, &lib);
        }
        let content = asset_source::read_markup(&self.assets, path)
            .map_err(|e| GlacierError::io("template", path, e))?;

        let (mut ast, _script) =
            parse_markup(Some(path), &content).map_err(|e| e.in_component(name))?;
        self.prepara_biblioteca(name, &mut ast, path)?;
        self.localiza(&mut ast, Some(path), &HashMap::new());

        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);

        self.registered_components
            .insert(name.to_string(), path.to_string());
        self.inputs.insert_template(name.to_string(), ast.clone());
        self.file_mod_times.insert(name.to_string(), mod_time);
        // An explicit registration overrides any lib builtin of this name.
        self.builtin_component_names.remove(name);

        // Componentes declarados no próprio arquivo (`component(name = "…")`),
        // depois os trazidos de fora (`import`).
        self.load_defines(&ast);
        // Recursively load components declared with `import`.
        self.load_imports(&ast, Some(path))?;
        // Process this component's `link` declarations.
        self.process_links(name, &ast)?;
        // Metadados de janela do `screen`, se o template tiver cabeçalho.
        self.record_screen_meta(name, &ast);
        // O ViewModel do arquivo, se ele declarou um. É a segunda leitura do
        // `.vm.luau` (a primeira foi do `desugar`, para materializar o estado), mas
        // sai do mesmo cache por `(arquivo, mtime)` — nenhuma VM se monta de novo.
        // Registrar SEMPRE (inclusive apagando) é o que faz o hot reload de um
        // `.gv` que deixou de ter `viewmodel` não deixar a declaração velha viva.
        match crate::viewmodel::do_ast(&ast) {
            Some(src) => match crate::viewmodel::ler_por_arquivo(&self.assets, &src) {
                Ok(d) => {
                    self.viewmodels.insert(name.to_string(), d);
                }
                Err(e) => {
                    return Err(GlacierError::Link {
                        component: name.to_string(),
                        message: e,
                    });
                }
            },
            None => {
                self.viewmodels.remove(name);
            }
        }

        // Um `script` é Luau (só existe essa linguagem; um `lang` desconhecido
        // é recusado na carga). Sem `script` nenhum, o componente fica UI-only
        // (ações caem pra tela dona, exatamente como antes). Isto é o que unifica
        // o registro por arquivo — não há `register_luau` separado, e
        // componentes importados também podem ser scriptados.
        if !self.sem_codigo && luau::has_script(&content) {
            let comp = luau::LuauComponent::from_file_with(path, name, self.assets.clone())?;
            comp.set_estado(estado_do_template(&ast));
            self.install_component(name, Box::new(comp));
            self.script_only_components.insert(name.to_string());
        }

        Ok(())
    }

    /// Confere a biblioteca `lib` antes de carregar algo dela. `Ok(false)`: não foi
    /// baixada, e quem chama segue sem ela.
    ///
    /// Em desenvolvimento a falta vira aviso (o sync do build pode ter falhado por
    /// rede, e o resto do app ainda serve); com `exigir`, que é o release, é erro:
    /// lá ela entregaria um app sem um pedaço.
    fn confere_biblioteca(&self, component: &str, lib: &str, exigir: bool) -> Result<bool> {
        let message = match bibliotecas::estado(lib, self.assets.as_ref()) {
            bibliotecas::Estado::Pronta => {
                bibliotecas::carrega_locales(lib, self.assets.as_ref());
                return Ok(true);
            }
            bibliotecas::Estado::Recusada(m) => m,
            bibliotecas::Estado::Ausente => {
                let m = format!(
                    "a biblioteca `{lib}` não está em {}/{lib}; rode `glacier deps sync`",
                    bibliotecas::raiz()
                );
                if !exigir {
                    eprintln!("glacier-ui: '{}': {m}", nome_visivel(component));
                    return Ok(false);
                }
                m
            }
        };
        Err(GlacierError::Link {
            component: component.to_string(),
            message,
        })
    }

    /// Põe um aviso visível no lugar de um componente de biblioteca não baixada:
    /// sem ele a tag seria `UnknownComponent` e a tela inteira não abriria.
    fn registra_biblioteca_ausente(&mut self, name: &str, lib: &str) -> Result<()> {
        let gv = format!(
            "component {{\n  text(\"{}: a biblioteca {lib} não foi baixada — rode glacier deps sync\", color = #E5484D)\n}}\n",
            nome_visivel(name)
        );
        let markup = gv::desugar_inline(&gv).map_err(|e| e.in_component(name))?;
        let (ast, _) = parse_markup(None, &markup).map_err(|e| e.in_component(name))?;
        self.inputs.insert_template(name.to_string(), ast);
        self.builtin_component_names.remove(name);
        Ok(())
    }

    /// Fecha o escopo de um arquivo de biblioteca (e não faz nada com os do app):
    ///
    /// - as folhas de `link` valem só para o componente que as declarou, mesmo sem
    ///   `scoped = true`;
    /// - um `component(name = X)` ganha uma chave interna, como a de um import
    ///   local, para não disputar `X` com o app nem com outra biblioteca;
    /// - o que só existe para mexer no app inteiro (`global = true`, tema, estilo
    ///   do app, JSON no contexto) é erro.
    fn prepara_biblioteca(&self, name: &str, ast: &mut UiNode, path: &str) -> Result<()> {
        let Some(lib) = bibliotecas::dona(path) else {
            return Ok(());
        };
        fn anda(
            n: &mut UiNode,
            arquivo: &str,
            nomes: &mut HashMap<String, String>,
        ) -> std::result::Result<(), String> {
            if let Some(motivo) = bibliotecas::alcanca_o_app(&n.kind) {
                return Err(motivo);
            }
            match &mut n.kind {
                NodeType::Link { rel, scoped, .. } if rel == "stylesheet" => *scoped = true,
                NodeType::Define { name } if !name.is_empty() => {
                    let chave = format!("{}#local", chave_de_import(name, arquivo));
                    nomes.insert(std::mem::replace(name, chave.clone()), chave);
                }
                _ => {}
            }
            if !n.children.is_empty() {
                for c in n.children.to_mut() {
                    anda(c, arquivo, nomes)?;
                }
            }
            Ok(())
        }
        let mut nomes = HashMap::new();
        anda(ast, path, &mut nomes).map_err(|motivo| GlacierError::Link {
            component: name.to_string(),
            message: format!("{path}: {motivo}, e um arquivo de biblioteca (`{lib}`) não pode"),
        })?;
        if !nomes.is_empty() {
            renomeia_componentes(ast, &nomes);
        }
        Ok(())
    }

    /// O arquivo importa em escopo local? O app escolhe pelos `imports` dele; o de
    /// uma biblioteca é **sempre** local, para os nomes dela não vazarem.
    fn importa_local(&self, importer: Option<&str>) -> bool {
        self.imports_locais || importer.is_some_and(|p| bibliotecas::dona(p).is_some())
    }

    /// Processes the `link` declarations in `ast`, dispatching on `rel`:
    /// `stylesheet` (global, or local to `component` with `scoped = true` — see
    /// [`Self::instala_folhas_locais`]), `import`/`component` (load another
    /// template), `data` (merge JSON into the context) and `theme` (set the
    /// app theme). Re-run on hot-reload of the template, so the scoped sheets
    /// are rebuilt for `component` (cleared when it declares none).
    fn process_links(&mut self, component: &str, ast: &UiNode) -> Result<()> {
        // `component`'s own file, if it has one — the anchor for resolving a
        // relative `href` (`link(rel = import, href = "…")`) against, same as
        // `load_imports`/`resolve_import_href` does for the `Import` tag
        // form.
        let importer_path = self.registered_components.get(component).cloned();
        self.process_links_from(component, ast, importer_path)
    }

    /// O miolo de [`GlacierUI::process_links`], com o arquivo âncora dado: as
    /// telas inline de um `app(...)` não são arquivos próprios, e o âncora delas
    /// é o do manifesto.
    fn process_links_from(
        &mut self,
        component: &str,
        ast: &UiNode,
        importer_path: Option<String>,
    ) -> Result<()> {
        let mut links = Vec::new();
        collect_links(ast, &mut links);

        for LinkLido {
            rel,
            href,
            name,
            global,
            scoped,
        } in &links
        {
            if *scoped {
                self.confere_link_local(component, rel, href, *global)?;
                // Instalada adiante, com os `style` do arquivo e na ordem dele.
                continue;
            }
            // Uma folha (ou tema, ou dados) de biblioteca que o app puxa pelo nome;
            // os `rel` de componente fazem isto em `resolve_import_href`.
            let mut href = href;
            let da_lib;
            if !matches!(rel.as_str(), "import" | "component" | "lazy_import")
                && let Some(lib) = bibliotecas::nome_no_href(href)
            {
                if !self.confere_biblioteca(component, lib, !cfg!(debug_assertions))? {
                    continue;
                }
                da_lib = self.resolve_import_href(href, None);
                href = &da_lib;
            }
            match rel.as_str() {
                // Always global — same slot a Rust-side `load_stylesheet` call
                // would use, keyed by `href` so re-processing (hot-reload)
                // replaces it in place instead of accumulating duplicates.
                "stylesheet" => self.load_global_stylesheet_file(href)?,
                "import" | "component" => {
                    let alias = name.clone().unwrap_or_else(|| file_stem(href));
                    // Mesma regra do `import` em `load_imports`: carrega se o
                    // nome está livre **ou** se ele hoje guarda um builtin da
                    // lib, que o app está deliberadamente sombreando.
                    //
                    // Faltava aqui, e ficou invisível enquanto os builtins se
                    // chamavam `Badge`/`SpinBox`/`TimePicker` — nomes que um app
                    // não disputa. A onda 2 trouxe `Card`, `Frame`, `Avatar`,
                    // `ToolBar`: aí um `link(rel = import, as = Card)` do app
                    // passou a ser engolido em silêncio, com o builtin
                    // renderizando no lugar do componente importado.
                    let resolved = self.resolve_import_href(href, importer_path.as_deref());
                    // `global = true` só vale no `app.gv` — é a regra que deixa o
                    // escopo de um nome legível num lugar só.
                    let escrito_global = *global;
                    let global = escrito_global && component == APP_SCOPE;
                    if self.imports_locais && escrito_global && !global {
                        eprintln!(
                            "glacier-ui: `link(rel = import, …, global = true)` de `{alias}` em '{component}' \
                             é ignorado — só o `resources` do app.gv declara nome global"
                        );
                    }
                    let comp_name =
                        self.nome_de_registro(&alias, &resolved, global, importer_path.as_deref());
                    if self.lazy_imports.contains_key(&comp_name) {
                        return Err(GlacierError::Link {
                            component: component.to_string(),
                            message: format!(
                                "`{alias}` já é o nome de um `lazy_import`; use outro `as`"
                            ),
                        });
                    }
                    let is_builtin = self.builtin_component_names.contains(&comp_name);
                    if !self.inputs.has_template(&comp_name) || is_builtin {
                        self.register_component_inner(&comp_name, &resolved)?;
                        self.builtin_component_names.remove(&comp_name);
                    }
                }
                "lazy_import" => {
                    let alias = name.clone().unwrap_or_else(|| file_stem(href));
                    let resolved = self.resolve_import_href(href, importer_path.as_deref());
                    self.declara_lazy(component, &alias, resolved)?;
                }
                "data" => {
                    let key = name.clone().ok_or_else(|| GlacierError::Link {
                        component: component.to_string(),
                        message: format!(
                            "<link rel=\"data\" href=\"{href}\"> precisa de um atributo `as`/`name` \
                             com a chave de contexto em que os dados serão guardados"
                        ),
                    })?;
                    self.load_data_file(&key, href)?;
                }
                "theme" => self.load_theme_file(href)?,
                "style" => {
                    let style_name = name.clone().ok_or_else(|| GlacierError::Link {
                        component: component.to_string(),
                        message: format!(
                            "<link rel=\"style\" href=\"{href}\"> precisa de um atributo `as`/`name` \
                             com o nome do estilo (o de `style:<nome>` e `set_style(nome)`)"
                        ),
                    })?;
                    self.load_style_file(&style_name, href)?;
                }
                other => {
                    return Err(GlacierError::Link {
                        component: component.to_string(),
                        message: format!(
                            "rel=\"{other}\" (href=\"{href}\") não existe; os suportados são \
                             stylesheet, import, component, lazy_import, data, theme e style"
                        ),
                    });
                }
            }
        }

        // The file's own sheets: inline `style` blocks (local by default) and
        // `link(…, scoped = true)` stay component-scoped, in document order,
        // later rules winning on a tie. A `style(global = true)` is promoted to
        // the global sheet set, keyed by its position among `component`'s own
        // global blocks so a template reload replaces it in place.
        // As folhas comuns de uma biblioteca vêm primeiro: a do componente as vence.
        let mut locais = importer_path
            .as_deref()
            .map(|p| self.folhas_da_biblioteca(p))
            .unwrap_or_default();
        let mut global_css = Vec::new();
        collect_styles(ast, &mut locais, &mut global_css);
        self.instala_folhas_locais(component, locais, importer_path.clone())?;

        for (idx, (css, line)) in global_css.iter().enumerate() {
            let sheet = parse_inline(component, importer_path.as_deref(), css, *line)?;
            self.install_global_stylesheet(inline_style_key(component, idx), sheet);
        }

        Ok(())
    }

    /// Recusa as combinações de `scoped = true` que não teriam efeito nenhum:
    /// folha local que não pega em ninguém é o defeito que falha em silêncio.
    fn confere_link_local(
        &self,
        component: &str,
        rel: &str,
        href: &str,
        global: bool,
    ) -> Result<()> {
        let motivo = if rel != "stylesheet" {
            format!("`scoped = true` só existe em `rel = stylesheet`, não em `rel = {rel}`")
        } else if global {
            "`scoped = true` e `global = true` se contradizem; fique com um".to_string()
        } else if component == APP_SCOPE {
            "`scoped = true` no `resources` do app não alcança tela nenhuma; declare o link no \
             `resources` da tela, ou tire o `scoped` para a folha valer no app inteiro"
                .to_string()
        } else {
            return Ok(());
        };
        Err(GlacierError::Link {
            component: component.to_string(),
            message: format!("link de \"{href}\": {motivo}"),
        })
    }

    /// As folhas comuns da biblioteca dona de `arquivo`; nenhuma num arquivo do app.
    fn folhas_da_biblioteca(&self, arquivo: &str) -> Vec<FolhaLocal> {
        bibliotecas::dona(arquivo)
            .map(|lib| bibliotecas::folhas_comuns(&lib, self.assets.as_ref()))
            .unwrap_or_default()
            .into_iter()
            .map(FolhaLocal::Comum)
            .collect()
    }

    /// Lê as folhas locais de `component` (na ordem do arquivo) e troca as que
    /// estavam lá. Nada é instalado se uma delas falhar — no hot-reload, a versão
    /// anterior continua valendo inteira.
    fn instala_folhas_locais(
        &mut self,
        component: &str,
        folhas: Vec<FolhaLocal>,
        importer_path: Option<String>,
    ) -> Result<()> {
        let mut sheets = Vec::with_capacity(folhas.len());
        let mut arquivos = Vec::new();
        for folha in &folhas {
            let path = match folha {
                FolhaLocal::Inline { css, line } => {
                    sheets.push(parse_inline(
                        component,
                        importer_path.as_deref(),
                        css,
                        *line,
                    )?);
                    continue;
                }
                FolhaLocal::Comum(path) => path.clone(),
                FolhaLocal::Arquivo(href) => {
                    if let Some(lib) = bibliotecas::nome_no_href(href)
                        && !self.confere_biblioteca(component, lib, !cfg!(debug_assertions))?
                    {
                        continue;
                    }
                    self.resolve_import_href(href, importer_path.as_deref())
                }
            };
            let content = self
                .assets
                .read_to_string(&path)
                .map_err(|e| GlacierError::io("stylesheet", &path, e))?;
            let sheet = stylesheet::StyleSheet::parse_in(&content, Some(&path), 1)?;
            if sheet.theme.is_some() {
                eprintln!(
                    "glacier-ui: {path}: o @theme é ignorado numa folha local — \
                     a paleta é do app, declare-a numa folha global"
                );
            }
            let modificado = self.assets.modified(&path).unwrap_or_else(SystemTime::now);
            sheets.push(sheet);
            arquivos.push((path, modificado));
        }
        // Os tokens de uma biblioteca são o padrão dela: os do app os trocam.
        let de_lib = folhas.iter().any(|f| matches!(f, FolhaLocal::Comum(_)))
            || importer_path
                .as_deref()
                .is_some_and(|p| bibliotecas::dona(p).is_some());
        for sheet in &mut sheets {
            sheet.variables_padrao = de_lib;
        }
        self.inputs.set_scoped_stylesheets(component, sheets);
        if arquivos.is_empty() {
            self.folhas_locais.remove(component);
        } else {
            self.folhas_locais.insert(
                component.to_string(),
                FolhasLocais {
                    folhas,
                    importer_path,
                    arquivos,
                },
            );
        }
        Ok(())
    }

    /// O hot-reload das folhas de `link(…, scoped = true)`: refaz as folhas
    /// locais de cada componente que usa um arquivo mudado. Devolve os caminhos
    /// recarregados.
    fn recarrega_folhas_locais(&mut self) -> Vec<String> {
        let mut recarregados = Vec::new();
        let donos: Vec<String> = self.folhas_locais.keys().cloned().collect();
        for dono in donos {
            let Some(reg) = self.folhas_locais.get_mut(&dono) else {
                continue;
            };
            let mut mudados = Vec::new();
            for (path, visto) in &mut reg.arquivos {
                if let Some(agora) = self.assets.modified(path)
                    && agora > *visto
                {
                    // Marcado já aqui: um arquivo com erro avisa uma vez, não a
                    // cada tique, e volta a ser lido quando for salvo de novo.
                    *visto = agora;
                    mudados.push(path.clone());
                }
            }
            if mudados.is_empty() {
                continue;
            }
            let (folhas, importer) = (reg.folhas.clone(), reg.importer_path.clone());
            match self.instala_folhas_locais(&dono, folhas, importer) {
                Ok(()) => {
                    for path in mudados {
                        if !recarregados.contains(&path) {
                            recarregados.push(path);
                        }
                    }
                }
                Err(e) => eprintln!(
                    "Scoped stylesheet of '{dono}' has an error, keeping the previous version: {e}"
                ),
            }
        }
        recarregados
    }

    /// Loads a JSON `data` file and merges it into the context under `key`:
    /// an object's top-level fields become `key.field`; an array or scalar is
    /// stored as `key`. Tracks the source for hot-reload.
    fn load_data_file(&mut self, key: &str, path: &str) -> Result<()> {
        let content = self
            .assets
            .read_to_string(path)
            .map_err(|e| GlacierError::io("arquivo de dados", path, e))?;
        let value: serde_json::Value =
            serde_json::from_str(&content).map_err(|e| GlacierError::Json {
                path: path.to_string(),
                source: e,
            })?;

        merge_json(&mut self.context_data, key, &value);

        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);
        self.file_mod_times.insert(data_key(path), mod_time);
        if !self.data_sources.iter().any(|(k, p)| k == key && p == path) {
            self.data_sources.push((key.to_string(), path.to_string()));
        }
        Ok(())
    }

    /// Loads a JSON palette `theme` file and sets it as the app theme. Tracks
    /// the source for hot-reload.
    fn load_theme_file(&mut self, path: &str) -> Result<()> {
        let content = self
            .assets
            .read_to_string(path)
            .map_err(|e| GlacierError::io("tema", path, e))?;
        let theme = parse_theme(&content, path)?;

        let mod_time = self.assets.modified(path).unwrap_or_else(SystemTime::now);
        self.file_mod_times.insert(theme_key(path), mod_time);
        self.theme_path = Some(path.to_string());
        // Um `@theme` num `.gss` já deu a paleta: ele vence (ver
        // `load_global_stylesheet_file`), e a duplicata é avisada.
        if let Some(gss) = &self.theme_from_gss {
            eprintln!(
                "glacier-ui: {path}: ignorado — o @theme de {gss} já define o tema; declare a paleta num lugar só"
            );
            return Ok(());
        }
        self.custom_theme = Some(theme);
        Ok(())
    }

    /// O nome com que um import é registrado: o próprio `as` num app de imports
    /// globais (ou num `global = true`); a chave interna `Nome@arquivo` num app
    /// `imports = local`.
    fn nome_de_registro(
        &self,
        alias: &str,
        resolved: &str,
        global: bool,
        importer: Option<&str>,
    ) -> String {
        if self.importa_local(importer) && !global {
            chave_de_import(alias, resolved)
        } else {
            alias.to_string()
        }
    }

    /// `alias → chave interna` dos imports não globais escritos em `ast` (em
    /// qualquer profundidade: `resources`, `component`…). Vazio fora do modo local.
    /// `do_app`: o `resources` do `app.gv`, o único lugar em que `global = true`
    /// vale (fora dele o import é local mesmo marcado).
    fn aliases_locais(
        &self,
        ast: &UiNode,
        importer: Option<&str>,
        do_app: bool,
    ) -> HashMap<String, String> {
        let mut out = HashMap::new();
        if !self.importa_local(importer) {
            return out;
        }
        fn anda(n: &UiNode, do_app: bool, out: &mut Vec<(String, String)>) {
            match &n.kind {
                NodeType::Import { name, from } if !name.is_empty() => {
                    out.push((name.clone(), from.clone()));
                }
                NodeType::Link {
                    rel,
                    href,
                    name,
                    global,
                    ..
                } if (!*global || !do_app)
                    && !href.is_empty()
                    && matches!(rel.as_str(), "import" | "component") =>
                {
                    out.push((
                        name.clone().unwrap_or_else(|| file_stem(href)),
                        href.clone(),
                    ));
                }
                _ => {}
            }
            for c in &n.children {
                anda(c, do_app, out);
            }
        }
        let mut pares = Vec::new();
        anda(ast, do_app, &mut pares);
        for (alias, href) in pares {
            let resolved = self.resolve_import_href(&href, importer);
            out.insert(alias.clone(), chave_de_import(&alias, &resolved));
        }
        out
    }

    /// No modo `imports = local`, reescreve as tags de componente de um arquivo
    /// para a chave interna dos imports DELE (mais `extra`, os do `app.gv` para
    /// uma tela escrita dentro dele). Um nome que o arquivo não importou fica como
    /// está — e só acha um componente se for builtin, declarado no arquivo ou
    /// `global = true`.
    fn localiza(&self, ast: &mut UiNode, importer: Option<&str>, extra: &HashMap<String, String>) {
        if !self.importa_local(importer) {
            return;
        }
        let mut mapa = extra.clone();
        mapa.extend(self.aliases_locais(ast, importer, false));
        if !mapa.is_empty() {
            renomeia_componentes(ast, &mapa);
        }
    }

    /// Walks a parsed tree and registers every `import`ed component not yet
    /// loaded. `importer_path` is the `.gv` file `node` itself came from
    /// (`None` for an inline template, which has no file to resolve a
    /// relative `href` against) — passed through so each `<link rel="import"
    /// href="…">` found can resolve `href` relative to it, mirroring Luau's
    /// `require` (see [`resolve_import_href`](Self::resolve_import_href)).
    fn load_imports(&mut self, node: &UiNode, importer_path: Option<&str>) -> Result<()> {
        if let NodeType::Import { name, from } = &node.kind {
            // Load if the name is free, or if it currently holds a builtin the
            // app is deliberately shadowing (an explicit `import` wins over a
            // lib builtin). Once overridden, the name is a normal component and
            // later imports of it are skipped as before.
            let resolved = self.resolve_import_href(from, importer_path);
            let name = self.nome_de_registro(name, &resolved, false, importer_path);
            let is_builtin = self.builtin_component_names.contains(&name);
            if !self.inputs.has_template(&name) || is_builtin {
                self.register_component_inner(&name, &resolved)?;
                self.builtin_component_names.remove(&name);
            }
        }
        for child in &node.children {
            self.load_imports(child, importer_path)?;
        }
        Ok(())
    }

    /// Registra cada componente **declarado no próprio template**
    /// (`component(name = X)…` dentro do `resources`), a
    /// terceira forma de ter um componente — ver [`crate::parser::NodeType::Define`].
    ///
    /// Roda **antes** do `load_imports` de propósito: assim um `import` do
    /// mesmo arquivo consegue sombrear uma declaração local, e não o contrário.
    /// A ordem importa pouco na prática (é raro alguém escrever as duas para o
    /// mesmo nome), mas escolher uma explicitamente é melhor do que depender de
    /// qual passada roda primeiro.
    ///
    /// A regra de nome é a mesma do `import`: declara se o nome está livre
    /// **ou** se hoje ele guarda um builtin da lib que o app está
    /// deliberadamente sombreando. Um nome já tomado por um componente de
    /// verdade não é redefinido — e não é erro: é o que permite um `.gv`
    /// incluído duas vezes não brigar consigo mesmo.
    fn load_defines(&mut self, node: &UiNode) {
        // Um `dialog(name = "…")` (Onda 8) é uma declaração de componente com
        // moldura: o corpo entra no mesmo `parsed_templates` de qualquer outro,
        // sob o mesmo nome, e é por isso que `render(nome)` o monta sem saber
        // que aquilo é um diálogo. A moldura fica ao lado, em `dialog_defs`.
        //
        // A regra de nome é a mesma dos outros dois casos, e de propósito: um
        // `dialog(name = Badge)` sombreia o builtin `Badge` exatamente como um
        // `component(name = Badge)` sombrearia — melhor uma regra só, mesmo
        // que ninguém vá escrever isso, do que duas regras que divergem no dia
        // em que alguém escrever.
        if let NodeType::DialogDef(meta) = &node.kind
            && !meta.name.is_empty()
        {
            // Um `<dialog … />` auto-fechado (ou de corpo vazio) é uma caixa de
            // MENSAGEM, não um QDialog: só título, texto e botões. Ele não
            // registra template nenhum, e a moldura dele não aponta para corpo
            // algum — senão o cartão ganharia um container vazio no meio, e o
            // motor manteria avaliado um template sem conteúdo o tempo todo em
            // que o diálogo estivesse aberto.
            let corpo = node
                .children
                .first()
                .filter(|c| !(c.kind == NodeType::Fragment && c.children.is_empty()));
            let mut spec = dialogs::DialogSpec::from_meta(meta);
            match corpo {
                Some(corpo) => {
                    let meu = self.defined_components.contains(&meta.name);
                    let is_builtin = self.builtin_component_names.contains(&meta.name);
                    if !self.inputs.has_template(&meta.name) || is_builtin || meu {
                        self.inputs
                            .insert_template(meta.name.clone(), corpo.clone());
                        self.builtin_component_names.remove(&meta.name);
                        self.defined_components.insert(meta.name.clone());
                    }
                }
                None => spec.body = None,
            }
            // A moldura é reinstalada sempre, inclusive quando o corpo não foi
            // (nome já tomado): editar só o `title=` de um `dialog` com
            // hot-reload tem de aparecer, e a moldura não disputa nome com
            // ninguém — ela vive num mapa só dela.
            self.dialog_defs.insert(meta.name.clone(), spec);
        }
        if let NodeType::Define { name } = &node.kind
            && !name.is_empty()
        {
            // Três casos em que a declaração vale: o nome está livre, o nome
            // hoje é um builtin da lib que o app sombreia de propósito, ou o
            // nome já é **desta mesma declaração** — que é o caso do
            // hot-reload, e o único motivo de `defined_components` existir.
            let meu = self.defined_components.contains(name);
            let is_builtin = self.builtin_component_names.contains(name);
            if !self.inputs.has_template(name) || is_builtin || meu {
                // O `Define` tem um filho só: o corpo já montado com a mesma
                // regra do arquivo (ver `parser::corpo_de_componente`).
                if let Some(corpo) = node.children.first() {
                    self.inputs.insert_template(name.clone(), corpo.clone());
                    self.builtin_component_names.remove(name);
                    self.defined_components.insert(name.clone());
                    // `Linha@arquivo#local`, a chave que `prepara_biblioteca` deu.
                    let comuns = name
                        .split_once('@')
                        .and_then(|(_, r)| r.strip_suffix("#local"))
                        .map(|arquivo| self.folhas_da_biblioteca(arquivo))
                        .unwrap_or_default();
                    // A mesma folha com erro já derrubou a carga do arquivo que a declara.
                    if !comuns.is_empty()
                        && let Err(e) = self.instala_folhas_locais(name, comuns, None)
                    {
                        eprintln!("glacier-ui: '{}': {e}", nome_visivel(name));
                    }
                }
            }
        }
        for child in &node.children {
            self.load_defines(child);
        }
    }

    /// Resolves the `href` of a `link(rel = import, href = "…")` **relative to
    /// the importing file's own directory** — the same idea as Luau's
    /// `require` since 0.22 (see `luau::module_roots`), just outside the Luau
    /// universe. Falls back to `href` exactly as written — the historical
    /// behavior, a path taken as-is relative to the process CWD (typically
    /// the workspace root) — when there's no importer file to anchor to, or
    /// when the file-relative candidate doesn't actually exist: every `.gv`
    /// written before this resolution existed already embeds a
    /// workspace-root path (e.g. `crates/app/views/components/nav_item.gv`),
    /// and those must keep loading unmodified.
    ///
    /// `@lib/arquivo.gv` é de uma biblioteca e ignora o importador — ver
    /// [`bibliotecas`].
    pub(crate) fn resolve_import_href(&self, href: &str, importer_path: Option<&str>) -> String {
        if let Some(path) = bibliotecas::resolve(href, self.assets.as_ref()) {
            return path;
        }
        if href.starts_with('/') {
            return href.to_string(); // filesystem-absolute: never relative.
        }
        if let Some(importer) = importer_path {
            let dir = Path::new(importer)
                .parent()
                .filter(|p| !p.as_os_str().is_empty());
            if let Some(dir) = dir {
                let candidate = asset_source::normalize_key(&dir.join(href));
                if self.assets.exists(&candidate) {
                    return candidate;
                }
            }
        }
        href.to_string()
    }

    /// Defines or updates a value in the state context and re-evaluates all templates
    pub fn define_data(&mut self, key: &str, value: &str) {
        self.context_data
            .insert_tagged(key.to_string(), value.to_string(), None);
        let _ = self.reevaluate_all();
    }

    /// Como [`GlacierUI::define_data`], gravando um valor **com tipo**
    /// (`engine.define_value("ligado", false)`). A verdade de um `if` vem do tipo:
    /// o texto `"false"` é um texto não vazio, portanto verdadeiro. Devolve
    /// `false` (nada gravado) para um número sem texto (`NaN`, `±inf`).
    pub fn define_value(&mut self, key: &str, value: impl Into<Value>) -> bool {
        let gravou = self.context_data.insert_value(key.to_string(), value);
        let _ = self.reevaluate_all();
        gravou
    }

    /// Gets a value from the state context
    pub fn get_data(&self, key: &str) -> Option<&String> {
        self.context_data.get(key)
    }

    /// Gets a mutable reference to a value in the state context.
    /// Note: if you modify values, you should call `reevaluate_all()` manually.
    pub fn get_data_mut(&mut self, key: &str) -> Option<&mut String> {
        self.context_data.get_mut(key)
    }

    /// Re-evaluates all templates with the current context and caches them
    /// Reavaliação coalescida para mensagens de stream de alta frequência:
    /// reavalia na hora se [`STREAM_REEVAL_INTERVAL`] já passou desde a última;
    /// senão só marca `pending_reeval`, para o próximo tick (ou a próxima
    /// mensagem elegível) escoar. Ver [`GlacierUI::pending_reeval`].
    fn request_stream_reeval(&mut self) {
        let now = iced::time::Instant::now();
        let due = self
            .last_stream_reeval
            .is_none_or(|t| now.duration_since(t) >= STREAM_REEVAL_INTERVAL);
        if due {
            self.last_stream_reeval = Some(now);
            self.pending_reeval = false;
            let _ = self.reevaluate_all();
        } else {
            self.pending_reeval = true;
        }
    }

    /// Escoa uma reavaliação coalescida pendente (ver [`GlacierUI::pending_reeval`]),
    /// para as últimas mensagens de uma rajada de stream aparecerem mesmo depois
    /// que ela cessa. Chamado nos ticks de `ToastTick`. Sem efeito (nem custo de
    /// reavaliação) quando não há nada pendente.
    fn flush_pending_reeval(&mut self) {
        if self.pending_reeval {
            self.last_stream_reeval = Some(iced::time::Instant::now());
            self.pending_reeval = false;
            let _ = self.reevaluate_all();
        }
    }

    /// Aplica os appends incrementais pedidos por `append_textarea` (ver
    /// [`crate::component::Context::append_textarea`]): insere `text` no fim do
    /// [`text_editor::Content`] do editor `binding` (criando-o se preciso), SEM
    /// recriar o buffer — preserva o scroll e custa O(text), não O(conteúdo).
    /// Sincroniza `context_data` + `editor_synced` com o texto resultante para
    /// `clipboard:<binding>` copiar tudo e [`GlacierUI::sync_editors`] não
    /// reconstruir (perdendo o insert) na próxima reavaliação.
    fn apply_editor_appends(&mut self, appends: Vec<(String, String)>) {
        use iced::widget::text_editor::{Action, Edit, Motion};
        for (binding, text) in appends {
            if text.is_empty() {
                continue;
            }
            let content = self.editors.entry(binding.clone()).or_default();
            content.perform(Action::Move(Motion::DocumentEnd));
            content.perform(Action::Edit(Edit::Paste(std::sync::Arc::new(text))));
            let full = content.text();
            self.editor_synced.insert(binding.clone(), full.clone());
            self.context_data.insert(binding, full);
        }
    }

    // ── Menu de contexto embutido dos campos de texto ───────────────────────

    /// Monta a árvore do menu de botão direito de um campo, já com os itens
    /// desabilitados conforme o estado atual (seleção presente? há o que
    /// desfazer? campo vazio?). As ações são strings `__gv_edit:<op>`,
    /// interceptadas em `MenuItemClick` (ver [`GlacierUI::run_input_edit`]).
    fn build_input_context_menu(
        &self,
        binding: &str,
        flavor: widget::InputFlavor,
    ) -> Vec<menu::MenuNode> {
        let hist = self.edit_history.get(binding);
        let can_undo = hist.is_some_and(|h| !h.undo.is_empty());
        let can_redo = hist.is_some_and(|h| !h.redo.is_empty());
        let (has_selection, is_empty) = if flavor.is_editor() {
            match self.editors.get(binding) {
                Some(c) => (c.selection().is_some(), c.text().is_empty()),
                None => (false, true),
            }
        } else {
            (
                false,
                self.context_data.get(binding).is_none_or(|v| v.is_empty()),
            )
        };

        fn leaf(label: &str, action: &str, disabled: bool) -> menu::MenuNode {
            menu::MenuNode::leaf(label, action, disabled)
        }
        if flavor.is_editor() {
            vec![
                leaf("Desfazer", "__gv_edit:undo", !can_undo),
                leaf("Refazer", "__gv_edit:redo", !can_redo),
                menu::MenuNode::separator(),
                leaf("Recortar", "__gv_edit:cut", !has_selection),
                leaf("Copiar", "__gv_edit:copy", !has_selection),
                leaf("Apagar", "__gv_edit:delete", !has_selection),
                leaf("Colar", "__gv_edit:paste", false),
                menu::MenuNode::separator(),
                leaf("Selecionar tudo", "__gv_edit:selectall", is_empty),
                leaf("Limpar tudo", "__gv_edit:clearall", is_empty),
            ]
        } else {
            // `secure`: o `text_input` do iced não expõe seleção nem `perform`,
            // então recortar/copiar/apagar-seleção e desfazer/refazer ficam de
            // fora (ver `InputFlavor`).
            vec![
                leaf("Colar", "__gv_edit:paste", false),
                menu::MenuNode::separator(),
                leaf("Selecionar tudo", "__gv_edit:selectall", is_empty),
                leaf("Limpar tudo", "__gv_edit:clearall", is_empty),
            ]
        }
    }

    /// O [`dialogs::DialogStyle`] dos diálogos do motor: parte do tema e troca o
    /// que as classes reservadas do `.gss` declaram (ver o tipo).
    fn resolve_dialog_style(&self) -> dialogs::DialogStyle {
        use crate::widget::{fonte_completa, parse_gradient, parse_hex_color, parse_padding};
        let mut style = dialogs::DialogStyle::from_palette(self.theme().extended_palette());
        let sheets: Vec<&stylesheet::StyleSheet> = self.inputs.stylesheets().iter().collect();
        let vp = Some(self.inputs.viewport());
        let rule = |class: &str| stylesheet::resolve_classes(None, class, None, &sheets, vp);
        let fundo = |r: &stylesheet::StyleRule| -> Option<iced::Background> {
            r.gradient
                .as_deref()
                .and_then(parse_gradient)
                .map(iced::Background::Gradient)
                .or_else(|| {
                    r.background
                        .as_deref()
                        .and_then(parse_hex_color)
                        .map(iced::Background::Color)
                })
        };
        let fonte = |r: &stylesheet::StyleRule| {
            if r.bold.is_none() && r.font_weight.is_none() && r.font.is_none() {
                return None;
            }
            fonte_completa(
                r.font.as_deref(),
                r.bold == Some(true),
                r.font_weight,
                r.font_style.as_deref() == Some("italic"),
            )
        };
        let cor = |r: &stylesheet::StyleRule| {
            r.text_color
                .as_deref()
                .or(r.color.as_deref())
                .and_then(parse_hex_color)
        };

        let backdrop = rule("dialog__backdrop");
        if let Some(c) = backdrop.background.as_deref().and_then(parse_hex_color) {
            style.backdrop = c;
        }
        if backdrop.padding.is_some() {
            style.backdrop_padding = parse_padding(&backdrop.padding);
        }
        match backdrop.align_y.as_deref() {
            Some("start" | "top") => style.align_y = iced::Alignment::Start,
            Some("end" | "bottom") => style.align_y = iced::Alignment::End,
            _ => {}
        }

        let card = rule("dialog");
        if let Some(b) = fundo(&card) {
            style.card_bg = b;
        }
        if let Some(c) = card.border_color.as_deref().and_then(parse_hex_color) {
            style.card_border_color = c;
        }
        if let Some(w) = card.border_width {
            style.card_border_width = w;
        }
        if let Some(r) = card.border_radius {
            style.card_radius = r;
        }
        if card.padding.is_some() {
            style.card_padding = parse_padding(&card.padding);
        }
        if let Some(w) = card
            .width
            .as_deref()
            .and_then(|w| w.trim().parse::<f32>().ok())
        {
            style.card_width = Some(w);
        }
        if let Some(sp) = card.spacing {
            style.spacing = sp;
        }

        if rule("dialog__icon").hidden == Some(true) {
            style.show_icon = false;
        }
        let title = rule("dialog__title");
        if let Some(sz) = title.size {
            style.title_size = sz;
        }
        style.title_color = cor(&title).or(style.title_color);
        style.title_font = fonte(&title).or(style.title_font);
        let message = rule("dialog__message");
        if let Some(sz) = message.size {
            style.message_size = sz;
        }
        style.message_color = cor(&message).or(style.message_color);
        style.message_font = fonte(&message).or(style.message_font);
        let detail = rule("dialog__detail");
        if let Some(c) = detail.background.as_deref().and_then(parse_hex_color) {
            style.detail_bg = c;
        }
        if let Some(c) = cor(&detail) {
            style.detail_text = c;
        }

        for (papel, pintura) in [
            ("accept", &mut style.accept),
            ("neutral", &mut style.neutral),
            ("destructive", &mut style.destructive),
        ] {
            let classes = format!("dialog__button dialog__button--{papel}");
            let r = rule(&classes);
            if let Some(b) = fundo(&r) {
                pintura.background = b;
            }
            if let Some(c) = cor(&r) {
                pintura.text = c;
            }
            if let Some(raio) = r.border_radius {
                pintura.radius = raio;
            }
            if r.padding.is_some() {
                pintura.padding = parse_padding(&r.padding);
            }
            if let Some(sz) = r.size {
                pintura.size = Some(sz);
            }
            pintura.font = fonte(&r).or(pintura.font);
            if let Some(c) = r.border_color.as_deref().and_then(parse_hex_color) {
                pintura.border_color = c;
            }
            if let Some(w) = r.border_width {
                pintura.border_width = w;
            }
            let estados = stylesheet::resolve_state_classes(None, &classes, None, &sheets, vp);
            if let Some(b) = fundo(&estados.hover) {
                pintura.hover = Some(b);
            }
        }
        style
    }

    /// Resolve o [`menu::MenuStyle`] de um menu de campo: parte do default do
    /// tema e, se o `input(menu_class = x)` apontou uma classe, sobrescreve o
    /// que a `.gss` declarou — `.x` no corpo, `.x-item` / `.x-item:hover` /
    /// `.x-item:active` nas linhas.
    fn resolve_menu_style(&self, menu_class: Option<&str>) -> menu::MenuStyle {
        let mut style = menu::MenuStyle::from_palette(self.theme().extended_palette());
        let Some(class) = menu_class.filter(|c| !c.trim().is_empty()) else {
            return style;
        };
        let sheets: Vec<&stylesheet::StyleSheet> = self.inputs.stylesheets().iter().collect();
        let vp = Some(self.inputs.viewport());
        let item_class = format!("{class}-item");

        let body = stylesheet::resolve_classes(None, class, None, &sheets, vp);
        let item = stylesheet::resolve_classes(None, &item_class, None, &sheets, vp);
        let states = stylesheet::resolve_state_classes(None, &item_class, None, &sheets, vp);

        let hex = crate::widget::parse_hex_color;
        if let Some(c) = body.background.as_deref().and_then(hex) {
            style.body_bg = c;
        }
        if let Some(c) = body.border_color.as_deref().and_then(hex) {
            style.body_border_color = c;
        }
        if let Some(w) = body.border_width {
            style.body_border_width = w;
        }
        if let Some(r) = body.border_radius {
            style.body_radius = r;
        }
        if let Some(c) = item
            .text_color
            .as_deref()
            .or(item.color.as_deref())
            .and_then(hex)
        {
            style.item_text = c;
        }
        if let Some(c) = states.hover.background.as_deref().and_then(hex) {
            style.item_hover_bg = c;
        }
        if let Some(c) = states.active.background.as_deref().and_then(hex) {
            style.item_active_bg = c;
        } else if let Some(c) = states.hover.background.as_deref().and_then(hex) {
            // Sem `:active` declarado, o hover serve de aproximação.
            style.item_active_bg = c;
        }
        style
    }

    /// Executa uma op (`undo`/`redo`/`cut`/`copy`/`delete`/`selectall`/
    /// `clearall`/`paste`) do menu de contexto embutido contra o campo alvo.
    ///
    /// Toda op que mexe em seleção/texto termina **refocando o campo**: o
    /// clique no item de menu tira o foco do `text_editor`/`text_input`, e
    /// **ambos só desenham o realce da seleção com foco** — sem o refoco,
    /// "Selecionar tudo" seleciona de fato mas não aparece nada na tela.
    fn run_input_edit(&mut self, t: &menu::InputMenuTarget, op: &str) -> iced::Task<EngineMessage> {
        use iced::widget::text_editor::{Action, Edit};
        let binding = t.binding.clone();
        let refocus = || iced::widget::operation::focus::<EngineMessage>(t.widget_id.clone());

        // "Colar" é igual para os dois sabores: lê o clipboard e volta por
        // `InputContextPasteResult`.
        if op == "paste" {
            let b = binding.clone();
            let oc = t.on_change.clone();
            let fl = t.flavor;
            let wid = t.widget_id.clone();
            return iced::clipboard::read().map(move |maybe: Option<String>| {
                EngineMessage::InputContextPasteResult {
                    binding: b.clone(),
                    on_change: oc.clone(),
                    flavor: fl,
                    widget_id: wid.clone(),
                    text: maybe.unwrap_or_default(),
                }
            });
        }

        if !t.flavor.is_editor() {
            // ── secure (`text_input` mascarado) ──
            return match op {
                "selectall" => iced::Task::batch([
                    refocus(),
                    iced::widget::operation::select_all::<EngineMessage>(t.widget_id.clone()),
                ]),
                "clearall" => iced::Task::batch([
                    self.set_field_value(&binding, &t.on_change, String::new()),
                    refocus(),
                ]),
                // undo/redo/cut/copy/delete: itens já vêm desabilitados.
                _ => iced::Task::none(),
            };
        }

        // ── editor (`TextArea` / `TextInput` comum) ──
        match op {
            "copy" => {
                let write = self
                    .editors
                    .get(&binding)
                    .and_then(|c| c.selection())
                    .map(iced::clipboard::write)
                    .unwrap_or_else(iced::Task::none);
                iced::Task::batch([write, refocus()])
            }
            "cut" => {
                let Some(sel) = self.editors.get(&binding).and_then(|c| c.selection()) else {
                    return iced::Task::none();
                };
                let after = self.editor_perform(&binding, Action::Edit(Edit::Backspace), true);
                iced::Task::batch([
                    iced::clipboard::write(sel),
                    self.after_field_change(&binding, &t.on_change, after),
                    refocus(),
                ])
            }
            "delete" => {
                if self
                    .editors
                    .get(&binding)
                    .and_then(|c| c.selection())
                    .is_none()
                {
                    return iced::Task::none();
                }
                let after = self.editor_perform(&binding, Action::Edit(Edit::Backspace), true);
                iced::Task::batch([
                    self.after_field_change(&binding, &t.on_change, after),
                    refocus(),
                ])
            }
            "selectall" => {
                if let Some(c) = self.editors.get_mut(&binding) {
                    c.perform(Action::SelectAll);
                }
                refocus()
            }
            "clearall" => {
                if let Some(c) = self.editors.get_mut(&binding) {
                    c.perform(Action::SelectAll);
                }
                let after = self.editor_perform(&binding, Action::Edit(Edit::Backspace), true);
                iced::Task::batch([
                    self.after_field_change(&binding, &t.on_change, after),
                    refocus(),
                ])
            }
            "undo" | "redo" => {
                let cur = self
                    .editors
                    .get(&binding)
                    .map(|c| c.text())
                    .unwrap_or_default();
                let restored = self.edit_history.get_mut(&binding).and_then(|h| {
                    if op == "undo" {
                        h.undo(&cur)
                    } else {
                        h.redo(&cur)
                    }
                });
                match restored {
                    Some(v) => {
                        self.editors
                            .insert(binding.clone(), crate::textarea::Content::with_text(&v));
                        iced::Task::batch([
                            self.after_field_change(&binding, &t.on_change, v),
                            refocus(),
                        ])
                    }
                    None => iced::Task::none(),
                }
            }
            _ => iced::Task::none(),
        }
    }

    /// Aplica uma ação de edição ao `Content` do editor `binding` e devolve o
    /// texto resultante. Não sincroniza contexto nem emite `on_change` — isso é
    /// [`GlacierUI::after_field_change`], chamado depois pelo call-site (que às
    /// vezes encadeia mais de uma ação antes de sincronizar).
    fn editor_perform(
        &mut self,
        binding: &str,
        action: iced::widget::text_editor::Action,
        structural: bool,
    ) -> String {
        let before = self
            .editor_synced
            .get(binding)
            .or_else(|| self.context_data.get(binding))
            .cloned()
            .unwrap_or_default();
        if structural {
            self.edit_history
                .entry(binding.to_string())
                .or_default()
                .record(&before, true);
        }
        let seed = self.context_data.get(binding).cloned().unwrap_or_default();
        let content = self
            .editors
            .entry(binding.to_string())
            .or_insert_with(|| crate::textarea::Content::with_text(&seed));
        content.perform(action);
        content.text()
    }

    /// O widget de um `video` apareceu nesta janela, ou os atributos dele mudaram.
    /// O diálogo de arquivo do sistema, e a legenda escolhida no `video` `nome`.
    fn escolhe_legenda(&self, nome: &str) -> iced::Task<EngineMessage> {
        use file_dialog::{FileDialogMode, FileDialogResult, FileDialogSpec, FileFilter};
        let locale = self.context_data.get(i18n::CHAVE_LOCALE);
        let locale = locale.cloned().or_else(i18n::active).unwrap_or_default();
        let frase = |chave: &str| i18n::translate(&locale, chave, &HashMap::new());
        let spec = FileDialogSpec {
            mode: FileDialogMode::Open,
            title: Some(frase("glacier.player.open_subtitle")),
            filters: vec![FileFilter {
                name: frase("glacier.player.subtitles"),
                extensions: video::EXTENSOES_DE_LEGENDA
                    .iter()
                    .map(|e| e.to_string())
                    .collect(),
            }],
            default_name: None,
            starting_dir: video::pasta_do_video(nome),
        };
        let action = format!("video:add_subtitle:{nome}");
        iced::Task::future(file_dialog::run(spec)).then(move |r| match r {
            FileDialogResult::Path(Some(value)) => {
                iced::Task::done(EngineMessage::UiInputChanged {
                    action: action.clone(),
                    value,
                })
            }
            _ => iced::Task::none(),
        })
    }

    fn video_montado(&mut self, m: &Arc<video::Montagem>) -> iced::Task<EngineMessage> {
        let avisada = self.videos.get(&m.nome).map_or(0, |v| v.avisada);
        self.videos.insert(
            m.nome.clone(),
            video::Ligado {
                montagem: m.clone(),
                avisada,
            },
        );
        let tarefas: Vec<_> = video::montar(m)
            .iter()
            .map(|a| self.video_avisou(&m.nome, a))
            .collect();
        iced::Task::batch(tarefas)
    }

    /// Algo aconteceu num `video`: grava o `::state` e o `::tracks`, e depois dispara as ações —
    /// nesta ordem, para o handler já ler o estado novo. Um `video` de outra janela é ignorado.
    fn video_avisou(
        &mut self,
        nome: &str,
        aviso: &video::Acontecimento,
    ) -> iced::Task<EngineMessage> {
        use video::Acontecimento as A;
        let Some(ligado) = self.videos.get(nome) else {
            return iced::Task::none();
        };
        let m = ligado.montagem.clone();
        if *aviso == A::Quadro {
            return iced::Task::none();
        }
        if *aviso == A::Fechou {
            self.videos.remove(nome);
        } else {
            video::conferir_quem_olha(nome);
        }
        let retrato = video::retrato(nome);
        let mut gravar = vec![];
        if !m.estado.is_empty() {
            let estado = retrato
                .as_ref()
                .map_or_else(|| video::estado_ocioso(""), |r| r.estado.clone());
            gravar.extend(m.estado.iter().map(|c| (c, estado.clone())));
        }
        if !m.faixas.is_empty() && matches!(aviso, A::Faixas | A::Fechou) {
            let faixas = video::tracks(nome);
            gravar.extend(m.faixas.iter().map(|c| (c, faixas.clone())));
        }
        let mut mudou = false;
        for (chave, valor) in gravar {
            // A tela que saiu levou o estado dela: não o recria.
            if *aviso == A::Fechou && !self.context_data.contains_key(chave) {
                continue;
            }
            let texto = valor.to_string();
            if self.context_data.get(chave) != Some(&texto) {
                self.context_data
                    .insert_tagged(chave.clone(), texto, Some(ctx_types::Tag::Json));
                mudou = true;
            }
        }
        if mudou {
            let _ = self.reevaluate_all();
        }
        let mut acoes = vec![];
        if let Some(r) = retrato
            && r.aberta
            && let Some(l) = self.videos.get_mut(nome)
            && l.avisada != r.abertura
        {
            l.avisada = r.abertura;
            acoes.push(&m.ao_abrir);
        }
        match aviso {
            A::Terminou => acoes.push(&m.ao_terminar),
            A::Falhou => acoes.push(&m.ao_errar),
            A::Faixas => acoes.push(&m.ao_mudar_faixas),
            _ => {}
        }
        let tarefas: Vec<_> = acoes
            .into_iter()
            .filter(|a| !a.is_empty())
            .map(|a| self.dispatch_interno(&EngineMessage::UiClick(a.clone())))
            .collect();
        iced::Task::batch(tarefas)
    }

    /// Grava o valor de um widget ligado: no campo do item da lista quando o
    /// vínculo foi feito dentro de um `each` (`lista.3.nome`, ver
    /// [`ContextMap::insert_no_caminho`]), senão na chave.
    fn grava_vinculo(&mut self, binding: &str, valor: String) {
        if !self.context_data.insert_no_caminho(binding, &valor, None) {
            self.context_data.insert(binding.to_string(), valor);
        }
    }

    /// Sincroniza `context_data` + `editor_synced` com `text` e propaga a
    /// mudança: reavalia (sem `on_change`) ou entrega ao componente dono.
    fn after_field_change(
        &mut self,
        binding: &str,
        on_change: &str,
        text: String,
    ) -> iced::Task<EngineMessage> {
        self.grava_vinculo(binding, text.clone());
        self.editor_synced.insert(binding.to_string(), text.clone());
        if on_change.is_empty() {
            let _ = self.reevaluate_all();
            return iced::Task::none();
        }
        self.dispatch_interno(&EngineMessage::UiInputChanged {
            action: on_change.to_string(),
            value: text,
        })
    }

    /// Grava um valor literal num campo `secure` (sem `Content`) e propaga.
    fn set_field_value(
        &mut self,
        binding: &str,
        on_change: &str,
        value: String,
    ) -> iced::Task<EngineMessage> {
        self.grava_vinculo(binding, value.clone());
        if on_change.is_empty() {
            let _ = self.reevaluate_all();
            return iced::Task::none();
        }
        self.dispatch_interno(&EngineMessage::UiInputChanged {
            action: on_change.to_string(),
            value,
        })
    }

    /// Aplica o texto vindo do clipboard (item "Colar" do menu de contexto) e
    /// refoca o campo, para o cursor voltar a ele.
    fn apply_input_paste(
        &mut self,
        binding: &str,
        on_change: &str,
        flavor: widget::InputFlavor,
        widget_id: &str,
        text: &str,
    ) -> iced::Task<EngineMessage> {
        if text.is_empty() {
            return iced::Task::none();
        }
        let refocus = iced::widget::operation::focus::<EngineMessage>(widget_id.to_string());
        let change = if flavor.is_editor() {
            let flat: String = if flavor == widget::InputFlavor::LineEditor {
                text.chars().filter(|c| *c != '\n' && *c != '\r').collect()
            } else {
                text.to_string()
            };
            let after = self.editor_perform(
                binding,
                iced::widget::text_editor::Action::Edit(iced::widget::text_editor::Edit::Paste(
                    std::sync::Arc::new(flat),
                )),
                true,
            );
            self.after_field_change(binding, on_change, after)
        } else {
            // secure: sem cursor conhecido, anexa no fim do valor atual.
            let flat: String = text.chars().filter(|c| *c != '\n' && *c != '\r').collect();
            let current = self.context_data.get(binding).cloned().unwrap_or_default();
            self.set_field_value(binding, on_change, current + &flat)
        };
        iced::Task::batch([change, refocus])
    }

    /// Reavalia o que está **em uso** contra o contexto atual: a tela ativa e os
    /// templates fixados com [`GlacierUI::keep_evaluated`]. Chamada depois de
    /// toda mudança de contexto, estilo, markup ou navegação.
    ///
    /// O nome ficou por compatibilidade, mas o "all" é enganoso e caro: a versão
    /// anterior avaliava **todos os templates registrados**, cada um como raiz.
    /// Como avaliar um template inlina recursivamente todos os componentes que
    /// ele usa, um app cuja tela importa 15 componentes reconstruía a árvore
    /// inteira 16 vezes a cada tecla digitada — 15 delas para árvores que
    /// ninguém renderiza, já que só a tela ativa vai para a tela. O custo era
    /// O(templates × tamanho da árvore) quando o necessário é O(tamanho da
    /// árvore).
    ///
    /// Os demais templates continuam disponíveis: [`GlacierUI::evaluated`] os
    /// avalia sob demanda e memoiza até a próxima reavaliação. O cache é
    /// **limpo** aqui (em vez de marcado como obsoleto) para que "estar no cache"
    /// signifique, sem ambiguidade, "avaliado contra o contexto de agora" — um
    /// cache que guarda árvores velhas é um render silenciosamente desatualizado
    /// esperando para acontecer.
    /// Estabiliza os ViewModels depois de avaliar: `init` das instâncias novas ou cujo
    /// `reset_on` mudou, e os derivados de todas. Algo mudou → reavalia → outra passada,
    /// com teto de 8. O laço é o que faz uma instância aninhada que só apareceu porque o
    /// `init` do pai escreveu poder ser montada na passada seguinte, e um derivado ler o
    /// estado que um comando do mesmo turno gravou. Ver `docs/PLANO_VIEWMODEL.md`, G2.
    fn estabiliza_viewmodels(&mut self) -> Result<()> {
        // A passada reavalia (os efeitos do `init` precisam de árvore nova para onde
        // ir), e sem esta trava a reavaliação recursaria aqui.
        if self.vm_estabilizando.get() || self.viewmodels.is_empty() {
            return Ok(());
        }
        self.vm_estabilizando.set(true);
        let r = self.estabiliza_interna();
        self.vm_estabilizando.set(false);
        r
    }

    fn estabiliza_interna(&mut self) -> Result<()> {
        // Não é um bug de dependência, é a forma curta de dizer que o ciclo não fecha:
        // o mais comum é um `init` escrevendo o estado de que um `computed` depende.
        const LIMITE: usize = 8;
        let mut passadas = 0usize;
        loop {
            let mudou = self.passada_de_montagem()?;
            if !mudou {
                return Ok(());
            }
            passadas += 1;
            if passadas >= LIMITE {
                eprintln!(
                    "glacier-ui: os ViewModels não estabilizaram em {LIMITE} passadas — \
                     um `init` provavelmente escreve no estado de que um computed depende"
                );
                return Ok(());
            }
            self.avalia_telas()?;
        }
    }

    /// Uma passada de montagem. Para cada instância de ViewModel que a última avaliação
    /// montou: reinicia (apaga o estado e roda o `init`) se ela é nova ou se uma prop de
    /// `reset_on` mudou de valor, e recalcula os derivados sempre. Roda na VM da tela
    /// dona — o mesmo lugar para onde um comando dela vai — e empurra os efeitos do
    /// `init` pela fila de [`GlacierUI::take_init_tasks`], o caminho que uma `init` de
    /// template já tem para um `fetch` virar tarefa.
    fn passada_de_montagem(&mut self) -> Result<bool> {
        if self.sem_codigo {
            return Ok(self.semeia_padroes_dos_viewmodels());
        }
        self.garante_vm_da_tela()?;
        // `app_reset()` (prelúdio): toda instância volta a ser nova — o `init` roda de
        // novo na montagem.
        if self.context_data.remove(APP_RESET).is_some() {
            self.vm_montagem.clear();
        }
        let na_tela = self.instancias_na_tela();
        self.cancela_consultas_desmontadas(&na_tela);
        let mut por_dono: HashMap<String, Vec<component::VmChamada>> = HashMap::new();
        let mut recados: Vec<(String, component::PropsMontadas)> = Vec::new();
        for (dono, props) in &self.instancias_montadas {
            let Some((comp, inst)) = dono.split_once("@@") else {
                continue;
            };
            let Some(declaracao) = self.viewmodels.get(comp).cloned() else {
                continue;
            };
            // Uma tela que deixou de ser a ativa conserva as instâncias dela até ser
            // avaliada de novo, e as consultas dessas instâncias não podem recomeçar.
            if !declaracao.consultas.is_empty() && !na_tela.contains(dono) {
                continue;
            }
            let anterior = self.vm_montagem.get(dono);
            let nova = anterior.is_none();
            // `reset_on`: prop que mudou de valor. Comparado como texto com tipo, que é
            // a forma canônica do valor no contexto — `true` e `"true"` são o mesmo.
            let reinicia_por_prop = anterior.is_some_and(|a| {
                declaracao.reset_on.iter().any(|nome| {
                    let antes = a.props.iter().find(|(k, _, _)| k == nome);
                    let agora = props.iter().find(|(k, _, _)| k == nome);
                    antes.map(|(_, v, _)| v.as_str()) != agora.map(|(_, v, _)| v.as_str())
                })
            });
            if !nova && !reinicia_por_prop && !declaracao.tem_calculo() {
                // Nada a fazer: sem cálculo e sem reinício, a instância já está certa.
                continue;
            }
            // Recalcular só o que mudou: o cálculo desta instância leu um conjunto de
            // chaves, e nenhuma delas mudou. Um módulo que lê o `ctx` global não é
            // rastreável pelo `vm`, então não entra aqui.
            if !nova
                && !reinicia_por_prop
                && !declaracao.le_global
                && anterior.is_some_and(|a| a.em_dia(props, &self.context_data))
            {
                continue;
            }
            let owner = match self.dono_de_viewmodel(comp) {
                Some(o) => o,
                None => continue,
            };
            if !declaracao.consultas.is_empty() {
                self.consultas_vivas.insert(dono.clone(), owner.clone());
            }
            por_dono
                .entry(owner)
                .or_default()
                .push(component::VmChamada {
                    componente: comp.to_string(),
                    instancia: inst.to_string(),
                    declaracao,
                    props: props.clone(),
                    reinicia: nova || reinicia_por_prop,
                });
            recados.push((dono.clone(), props.clone()));
        }
        let mut mudou = false;
        let mut deps_novas: HashMap<String, component::DepsDaInstancia> = HashMap::new();
        for (owner, chamadas) in por_dono {
            if let Some(comp) = self.components.get_mut(&owner) {
                let mut ctx = component::Context::new(&mut self.context_data);
                ctx.set_viewport(self.inputs.viewport());
                let r = comp.as_mut().roda_viewmodels(&chamadas, &mut ctx);
                mudou |= r.mudou;
                for dep in r.deps {
                    deps_novas.insert(dep.instancia.clone(), dep);
                }
                // Efeitos do `init`: mesma fila que a `init` de um template usa, para o
                // `fetch` de um ViewModel virar tarefa do mesmo jeito que o de um script.
                if !ctx.fetches.is_empty() || !ctx.timers.is_empty() || !ctx.effects.is_empty() {
                    self.init_pendente
                        .push((owner.clone(), ctx.fetches, ctx.timers, ctx.effects));
                }
                self.imports_pendentes
                    .extend(ctx.imports.drain(..).map(|i| (owner.clone(), i)));
                for req in ctx.streams.drain(..) {
                    self.active_streams.insert((owner.clone(), req.id), req);
                }
                if let Some(nome) = ctx.style.take() {
                    self.install_style_by_name(&nome);
                }
            }
        }
        for (dono, props) in recados {
            let deps = dono
                .split_once("@@")
                .and_then(|(_, inst)| deps_novas.remove(inst));
            self.vm_montagem.insert(dono, VmMontagem { props, deps });
        }
        mudou |= self.semeia_padroes_dos_viewmodels();
        Ok(mudou)
    }

    /// As instâncias de ViewModel das árvores que estão em uso agora: a tela ativa e os
    /// templates fixados.
    fn instancias_na_tela(&self) -> std::collections::HashSet<String> {
        self.current_screen
            .iter()
            .chain(self.pinned.iter())
            .filter_map(|nome| self.instancias_por_template.get(nome))
            .flatten()
            .cloned()
            .collect()
    }

    /// As consultas das instâncias que saíram da tela: cancela o que estiver em voo, na VM
    /// que o pediu. O dado fica, e quem volta à tela o vê enquanto a consulta é refeita.
    fn cancela_consultas_desmontadas(&mut self, na_tela: &std::collections::HashSet<String>) {
        if self.consultas_vivas.is_empty() {
            return;
        }
        let sairam: Vec<String> = self
            .consultas_vivas
            .keys()
            .filter(|dono| !na_tela.contains(*dono))
            .cloned()
            .collect();
        for dono in sairam {
            let owner = self.consultas_vivas.remove(&dono);
            if let Some(comp) = owner.and_then(|o| self.components.get_mut(&o))
                && let Some((_, inst)) = dono.split_once("@@")
            {
                comp.cancela_consultas(inst);
            }
            // Sem dependências conhecidas, a passada roda quando ela voltar.
            if let Some(m) = self.vm_montagem.get_mut(&dono) {
                m.deps = None;
            }
        }
    }

    /// Grava o valor padrão de cada campo do `state` ainda sem valor. O markup já lia o padrão
    /// (`@idade`), mas um widget ligado por nome (`::value`, `::items`, `columns`, gráficos) lê a
    /// CHAVE da instância — e abria vazio até um comando escrever nela. Roda a cada passada, então
    /// um `vm:reset()` volta ao padrão também nos widgets.
    fn semeia_padroes_dos_viewmodels(&mut self) -> bool {
        let mut faltam = Vec::new();
        for dono in self.instancias_montadas.keys() {
            let Some((comp, inst)) = dono.split_once("@@") else {
                continue;
            };
            let Some(declaracao) = self.viewmodels.get(comp) else {
                continue;
            };
            faltam.extend(padroes_que_faltam(declaracao, inst, &self.context_data));
        }
        let mudou = !faltam.is_empty();
        for (chave, valor, tag) in faltam {
            self.context_data.insert_tagged(chave, valor, tag);
        }
        mudou
    }

    /// Um ViewModel roda na VM Luau do componente ou, na falta, na da tela. Uma tela sem `script`
    /// (o caso comum em MVVM: ela só monta o componente) não tinha VM nenhuma, e o ViewModel nunca
    /// montava nem respondia a comandos — ganha aqui uma, vazia.
    fn garante_vm_da_tela(&mut self) -> Result<()> {
        let Some(tela) = self.current_screen.clone() else {
            return Ok(());
        };
        if self.components.contains_key(&tela) {
            return Ok(());
        }
        let comp = match self.registered_components.get(&tela) {
            Some(path) => luau::LuauComponent::from_file_with(path, &tela, self.assets.clone())?,
            // Tela escrita dentro do `app.gv`: não tem arquivo próprio, a VM se ancora no do app.
            None => match &self.app_source {
                Some(app) if self.inputs.has_template(&tela) => {
                    luau::LuauComponent::from_markup_with(
                        "",
                        &app.path,
                        &tela,
                        self.assets.clone(),
                    )?
                }
                _ => return Ok(()),
            },
        };
        self.install_component(&tela, Box::new(comp));
        self.script_only_components.insert(tela);
        Ok(())
    }

    /// A VM que carrega o módulo de um ViewModel: o próprio componente, quando ele tem
    /// script; senão a tela atual, que é a dona dele. Sem nenhuma das duas não há VM —
    /// é o caso de que `avisa_viewmodel_sem_maquina` trata.
    fn dono_de_viewmodel(&self, componente: &str) -> Option<String> {
        if self.components.contains_key(componente) {
            return Some(componente.to_string());
        }
        self.current_screen.clone()
    }

    /// Reavalia as telas em uso e depois **estabiliza os ViewModels** delas: `init` das
    /// instâncias novas, `reset_on` das props que mudaram e os derivados recalculados.
    /// Qualquer valor que a passada escrever reavalia a árvore outra vez, num laço curto —
    /// é o que faz um derivado ler o estado que o `init` do pai acabou de gravar. Ver
    /// [`GlacierUI::estabiliza_viewmodels`] e `docs/PLANO_VIEWMODEL.md`.
    pub fn reevaluate_all(&mut self) -> Result<()> {
        self.avalia_telas()?;
        if !self.viewmodels.is_empty() {
            self.estabiliza_viewmodels()?;
        }
        Ok(())
    }

    /// Reavalia as telas em uso, sem mexer nos ViewModels. É o corpo de
    /// [`GlacierUI::reevaluate_all`]; chamar isto direto é o que evita o laço de
    /// estabilizar recursar a si mesmo.
    fn avalia_telas(&mut self) -> Result<()> {
        let r = perf::fase(perf::Fase::Avaliacao, || self.avalia_as_telas());
        self.monta_o_palco();
        r
    }

    /// Diz qual nó da tela, pelo `id`, ocupa a janela quando ela está em tela cheia; vazio é a
    /// tela toda. É o alvo de `window.fullscreen("palco")`.
    pub fn mira_a_tela_cheia(&mut self, id: &str) {
        // Sair não tem alvo, e não muda o que se vê antes de a janela mudar. Um alvo novo com a
        // janela já cheia troca o nó: é o próximo vídeo de uma lista.
        if !id.is_empty() {
            self.palco = Some(id.to_string());
        } else if !self.em_tela_cheia() {
            self.palco = None;
        }
        self.monta_o_palco();
    }

    fn em_tela_cheia(&self) -> bool {
        self.context_data
            .get(daemon::WINDOW_FULLSCREEN_KEY)
            .is_some_and(|v| v == "true")
    }

    fn monta_o_palco(&mut self) {
        fn acha<'a>(no: &'a UiNode, id: &str) -> Option<&'a UiNode> {
            if no.id.as_deref() == Some(id) {
                return Some(no);
            }
            no.children.iter().find_map(|f| acha(f, id))
        }
        self.no_palco = None;
        let (Some(id), Some(tela), true) =
            (&self.palco, &self.current_screen, self.em_tela_cheia())
        else {
            return;
        };
        let achado = self
            .evaluated_templates
            .get(tela)
            .and_then(|raiz| acha(raiz, id));
        // O nó é dono da janela: nem a medida nem a moldura que ele tinha na tela valem aqui.
        self.no_palco = achado.map(|no| {
            let mut no = no.clone();
            no.width = Some("fill".into());
            no.height = Some("fill".into());
            no.max_width = None;
            no.max_height = None;
            no.border_radius = None;
            no.border_width = None;
            no.hidden = None;
            no
        });
    }

    fn avalia_as_telas(&mut self) -> Result<()> {
        // Uma tela do app só é registrada quando vira a ativa.
        if let Some(atual) = self.current_screen.clone() {
            self.ensure_app_screen(&atual);
        }
        self.inputs.sync_insets();
        self.sync_eval_cache();

        let names: Vec<String> = self
            .current_screen
            .iter()
            .chain(self.pinned.iter())
            .cloned()
            .collect();

        for name in &names {
            // Um nome fixado que ainda não foi registrado não é erro (o app pode
            // fixá-lo antes de carregá-lo); a tela ativa idem, durante o boot.
            if !self.inputs.has_template(name) {
                continue;
            }
            // **Nada que esta árvore lê mudou?** Então ela não pode ter mudado:
            // deixe-a exatamente como está, sem reconstruir nem clonar nada. É o
            // caso comum de um app conectado a um stream — o servidor manda um
            // snapshot mexendo em chaves de views que não estão abertas, e a tela
            // em uso não tem por que ser refeita.
            if self
                .eval_deps
                .get(name)
                .is_some_and(|deps| self.deps_hold(deps))
                && self.evaluated_templates.contains_key(name)
            {
                continue;
            }
            // Guarda o erro antes de propagá-lo: a maioria dos chamadores descarta
            // o `Result` (`let _ = self.reevaluate_all()`), e sem isto a janela só
            // dizia "registrado mas não avaliado" — sem a causa (uma prop com tipo
            // errado, uma prop obrigatória faltando…). O `render` o mostra.
            match self.evaluate_into_cache(name) {
                Ok(()) => {
                    self.erros_de_avaliacao.remove(name);
                }
                Err(e) => {
                    let msg = e.to_string();
                    if self.erros_de_avaliacao.get(name) != Some(&msg) {
                        eprintln!("glacier-ui: a tela '{name}' não pôde ser avaliada: {msg}");
                    }
                    self.erros_de_avaliacao.insert(name.clone(), msg);
                    return Err(e);
                }
            }
        }

        // Árvores de templates que saíram de uso (mudou a tela) não devem ficar
        // ocupando memória nem serem varridas pelo `sync_editors`.
        self.evaluated_templates.retain(|k, _| names.contains(k));
        self.tree_bindings.retain(|k, _| names.contains(k));

        self.sync_editors();
        self.sync_combos();
        // Acessibilidade: com a feature `a11y`, a árvore avaliada da tela ativa vai ao
        // leitor de tela. No-op sem a feature (e barato sem cliente AT-SPI conectado).
        if let Some(atual) = &self.current_screen
            && let Some(raiz) = self.evaluated_templates.get(atual)
        {
            let ctx = &self.context_data;
            a11y::arvore::publica(raiz, atual, &|k| ctx.get(k).cloned());
        }
        Ok(())
    }

    /// Resolve `{chave}` e `{t('…')}` de um texto contra o contexto desta janela (usado no
    /// título da janela, que o `screen(title = …)` declara).
    pub(crate) fn interpolate(&self, template: &str) -> String {
        eval::process_template(template, &self.context_data)
    }

    /// O motor precisa acompanhar a posição do mouse nesta janela?
    ///
    /// Só quando há um abridor de menu na tela (ou um menu já aberto): a âncora
    /// de um `ContextMenu`/`MenuBar` é a posição do cursor no instante do
    /// clique, e a única forma de sabê-la é escutar o movimento.
    ///
    /// **Por que isso é caro quando não precisa.** No `iced`, cada mensagem
    /// provoca um quadro. Um listener global de movimento do mouse emite uma
    /// centena de mensagens por segundo enquanto se arrasta o cursor — e o app
    /// redesenha uma centena de vezes, sem nada ter mudado na tela. Num
    /// hardware modesto, é isso que estrangula a rolagem: medido num app real,
    /// 70 movimentos por segundo davam 65 quadros por segundo, e 110 davam 10.
    pub fn precisa_do_cursor(&self) -> bool {
        self.active_menu.is_some()
            || self.tree_bindings.values().any(|b| b.usa_cursor)
            // E enquanto uma alça de coluna estiver presa. A leitura de uma
            // chave é barata; o listener que ela liga, não — daí ele existir só
            // entre o pressionar e o soltar.
            || self
                .context_data
                .get(crate::grip::GRIP_CONTEXT)
                .is_some_and(|v| !v.is_empty())
    }

    /// Aplica o movimento horizontal do cursor à coluna que está sendo
    /// arrastada, se houver uma. Devolve `true` quando escreveu algo.
    ///
    /// A chave de larguras guarda o mesmo formato de `columns` (`"160 fill 90"`),
    /// e o arrasto **converte** a trilha tocada em fixa: uma coluna que se
    /// redimensiona à mão deixa de ser flexível, que é o que a pessoa acabou de
    /// pedir ao arrastá-la.
    /// A ação de um `shortcut` que case com a combinação, se a tela avaliada
    /// declarar um.
    ///
    /// Varre **todas** as árvores avaliadas e não só a da tela ativa: um
    /// `shortcut` dentro de um componente vale enquanto o componente estiver
    /// montado, que é o que "pertence à tela" quer dizer aqui.
    fn atalho_para(&self, combo: &str) -> Option<String> {
        self.tree_bindings
            .values()
            .flat_map(|b| b.atalhos.iter())
            .find(|(c, _)| c == combo)
            .map(|(_, a)| a.clone())
    }

    /// O motor precisa de um tique de relógio nesta janela?
    ///
    /// Só enquanto um `delaybutton` estiver apertado. Mesma economia (e mesmo
    /// motivo) do [`Self::precisa_do_cursor`]: no `iced` toda mensagem provoca
    /// um quadro, e um ticker permanente redesenharia o app trinta vezes por
    /// segundo com a tela parada.
    pub fn precisa_do_relogio(&self) -> bool {
        self.context_data
            .get(crate::pointer::HOLD_CONTEXT)
            .is_some_and(|v| !v.is_empty())
    }

    /// O `on_change` de um `dock` cujo `mode=` é `mode_key`, buscado na
    /// árvore avaliada da tela ativa. `None` se não há tal dock ou ele não
    /// declarou `on_change`. Usado pelo `DragEnd` de um [`crate::grip::Alvo::Zona`]
    /// para disparar a persistência depois de reancorar por arrasto — os botões
    /// do cabeçalho já o fazem via `PatchThen`.
    fn dock_on_change(&self, mode_key: &str) -> Option<String> {
        fn busca(no: &UiNode, mode_key: &str) -> Option<String> {
            if let NodeType::Dock {
                mode_var,
                on_change,
                ..
            } = &no.kind
                && mode_var == mode_key
                && !on_change.is_empty()
            {
                return Some(on_change.clone());
            }
            no.children.iter().find_map(|c| busca(c, mode_key))
        }
        let nome = self.current_screen.as_deref()?;
        busca(self.evaluated_templates.get(nome)?, mode_key)
    }

    /// Aplica o movimento do cursor ao arrasto em curso, se houver um.
    /// Devolve `true` quando escreveu algo — e só então o chamador reavalia.
    ///
    /// Toda a conta mora em [`crate::grip::Arrasto::aplica`]; o que sobrou aqui
    /// é ler a chave, escrever a chave e nada mais. Era `arrasta_coluna`, com o
    /// mapeamento de pixel para largura embutido: a Onda 9 tirou a conta de
    /// dentro e ganhou o `splitter` e o `swipeview` com ela.
    fn arrasta(&mut self, p: iced::Point) -> bool {
        let Some(bruto) = self.context_data.get(crate::grip::GRIP_CONTEXT) else {
            return false;
        };
        let Some(mut arrasto) = crate::grip::Arrasto::ler(bruto) else {
            return false;
        };
        // Pode vir mais de um par — `Alvo::Ponto` (Onda 11) escreve `x` e `y`
        // juntos, os outros dois alvos escrevem no máximo um.
        let escritos = arrasto.aplica(p, &self.context_data);
        // A âncora do primeiro movimento muda o arrasto sem escrever nada — daí
        // o `insert` acontecer nos dois caminhos, e o `true` só quando houver
        // pelo menos um par.
        self.context_data
            .insert(crate::grip::GRIP_CONTEXT.to_string(), arrasto.escrever());
        if escritos.is_empty() {
            false
        } else {
            for (chave, valor) in escritos {
                self.context_data.insert(chave, valor);
            }
            true
        }
    }

    /// `true` se **todas** as dependências guardadas ainda têm o mesmo valor no
    /// contexto de agora — a pergunta "posso reaproveitar o que já está pronto?".
    fn deps_hold(&self, deps: &[(String, Option<String>)]) -> bool {
        deps.iter()
            .all(|(k, v)| eval::dependencia_vale(&self.context_data, k, v.as_deref()))
    }

    /// Alinha o cache de avaliação com a época dos [`render_inputs`]: se algo que
    /// o rastreamento por chave **não enxerga** mudou (folha de estilo, viewport
    /// cruzando `@media`, markup recarregado), descarta tudo o que estava pronto.
    ///
    /// Não há nada a "lembrar de chamar" aqui: quem muda esses inputs só consegue
    /// fazê-lo por um método que avança a época, e esta função confere a conta.
    /// Ver [`render_inputs`], que explica por que a versão anterior — oito
    /// lembretes espalhados pelos call-sites — era uma bomba-relógio.
    fn sync_eval_cache(&mut self) {
        if self.eval_cache.sync(self.inputs.epoch()) {
            self.eval_deps.clear();
            self.evaluated_templates.clear();
            self.tree_bindings.clear();
        }
    }

    /// Avalia o template `name` contra o contexto atual e o guarda no cache.
    /// Ponto único onde a avaliação acontece — [`GlacierUI::reevaluate_all`]
    /// (ansiosa, para a tela ativa) e [`GlacierUI::evaluated`] (preguiçosa, sob
    /// demanda) passam os dois por aqui.
    fn evaluate_into_cache(&mut self, name: &str) -> Result<()> {
        self.sync_eval_cache();
        let (resultado, montadas) = eval::coletando_instancias(|| {
            let ast = self
                .inputs
                .template(name)
                .ok_or_else(|| GlacierError::UnknownComponent(name.to_string()))?;
            let styles = StyleContext {
                global: self.inputs.stylesheets(),
                by_component: self.inputs.component_stylesheets(),
                viewport: Some(self.inputs.viewport()),
                // Qualquer sheet (global ou de escopo) com seletor de tag liga a
                // resolução de estilo para nós sem class/id — calculado uma vez
                // aqui para não pagar por nó no caso comum (nenhum seletor de tag).
                has_tag_rules: self.inputs.has_tag_rules(),
                has_complex_rules: self.inputs.has_complex_rules(),
                has_structural: self.inputs.has_structural(),
                hover_ancestral: self.inputs.compostos_de_hover(),
                posicao: Default::default(),
                posicao_fixa: Default::default(),
                ancestors: Default::default(),
                pending_root: Default::default(),
                arrasto: Default::default(),
                container: self.inputs.regras_de_container(),
            };
            // The template's own name is the style scope, so its `link`ed
            // sheets apply to its subtree.
            eval::evaluate_template(
                ast,
                &self.context_data,
                self.inputs.templates(),
                &styles,
                Some(name),
                &mut self.eval_cache,
            )
        });
        let (evaluated, deps) = resultado?;
        // As instâncias de ViewModel desta árvore: o que a rodada anterior reportou
        // para o MESMO template sai, e entra o que ele montou agora. Assim uma aba
        // que fechou não deixa um dono vivo, e um template pulado pelo cache de
        // dependências (`deps_hold` acima) conserva as suas.
        let donos: Vec<String> = montadas.iter().map(|m| m.dono.clone()).collect();
        for dono in self
            .instancias_por_template
            .insert(name.to_string(), donos)
            .unwrap_or_default()
        {
            self.instancias_montadas.remove(&dono);
        }
        for m in &montadas {
            self.instancias_montadas
                .insert(m.dono.clone(), m.props.clone());
        }
        let mut bindings = TreeBindings::default();
        collect_tree_bindings(&evaluated, &mut bindings, self.input_context_menu);
        self.tree_bindings.insert(name.to_string(), bindings);
        self.evaluated_templates.insert(name.to_string(), evaluated);
        self.eval_deps.insert(name.to_string(), deps);
        Ok(())
    }

    /// `true` se mover o viewport de `old` para `new` ativa ou desativa algum
    /// bloco `@media` (global ou com escopo) — usado por `dispatch` para só
    /// re-avaliar quando o resultado das media queries realmente muda.
    #[allow(dead_code)] // mantido: `set_viewport` já decide sozinho, mas a
    // pergunta "cruzou breakpoint?" segue útil a um app que queira antecipá-la.
    fn media_set_changes(&self, old: (f32, f32), new: (f32, f32)) -> bool {
        let sheets = self
            .inputs
            .stylesheets()
            .iter()
            .chain(self.inputs.component_stylesheets().values().flatten());
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.condition.matches(old.0, old.1) != mq.condition.matches(new.0, new.1) {
                    return true;
                }
            }
        }
        false
    }

    /// Keeps the stateful `TextArea` / plain `TextInput` buffers in step
    /// with the context: creates a buffer the first time a binding appears, and
    /// reloads it when the context value changed from outside the editor (e.g.
    /// a fetch). The editor's own edits set `editor_synced`, so they are not
    /// mistaken for external changes. Also drops the undo history of a binding
    /// that left the tree.
    fn sync_editors(&mut self) {
        let bindings: Vec<String> = self
            .tree_bindings
            .values()
            .flat_map(|b| b.textareas.iter().cloned())
            .collect();
        let fixos: HashMap<&str, &str> = self
            .tree_bindings
            .values()
            .flat_map(|b| b.fixos.iter().map(|(k, t)| (k.as_str(), t.as_str())))
            .collect();
        for b in &bindings {
            let ctx_val = match fixos.get(b.as_str()) {
                Some(texto) => (*texto).to_string(),
                // Por caminho: o vínculo feito dentro de um `each` é o campo do
                // item (`lista.3.nome`), que não existe como chave plana.
                None => crate::ctx_path::get(&self.context_data, b)
                    .map(|v| v.into_owned())
                    .unwrap_or_default(),
            };
            let last = self.editor_synced.get(b);
            if !self.editors.contains_key(b) || last != Some(&ctx_val) {
                // Mudança vinda de fora (máscara, fetch): o cursor fica onde estava.
                let novo = match self.editors.get(b) {
                    Some(antigo) => antigo.with_text_keeping_cursor(&ctx_val),
                    None => crate::textarea::Content::with_text(&ctx_val),
                };
                self.editors.insert(b.clone(), novo);
                self.editor_synced.insert(b.clone(), ctx_val);
            }
        }
        self.edit_history.retain(|k, _| bindings.contains(k));
        // Um texto selecionável que mudou ganhou outra chave; o buffer da antiga
        // não serve a mais ninguém.
        let prefixo = crate::eval::PREFIXO_SELECIONAVEL;
        self.editors
            .retain(|k, _| !k.starts_with(prefixo) || bindings.contains(k));
        self.editor_synced
            .retain(|k, _| !k.starts_with(prefixo) || bindings.contains(k));
    }

    /// Rebuilds a `ComboEdit`'s `combo_box::State` whenever its bound value
    /// or its options list genuinely changed from *outside* the combo itself
    /// (its own keystrokes/selections already keep `combo_synced` in step via
    /// `UiComboInput`/`UiComboSelected` — see `dispatch`). `combo_box::State`
    /// has no public "replace the options" setter, so a real change means
    /// reconstructing it from scratch (losing only the in-menu filter
    /// highlight, not the typed text, which lives in `ctx[value_var]`).
    fn sync_combos(&mut self) {
        // (value_var, options_key, label_field, value_field)
        let bindings: Vec<(String, String, String, String)> = self
            .tree_bindings
            .values()
            .flat_map(|b| b.combos.iter().cloned())
            .collect();
        for (value_var, options_key, label_field, value_field) in bindings {
            let ctx_val = self
                .context_data
                .get(&value_var)
                .cloned()
                .unwrap_or_default();
            let versao = self.context_data.versao(&options_key);
            let value_changed = self.combo_synced.get(&value_var) != Some(&ctx_val);
            let options_changed = self.combo_options_synced.get(&value_var) != Some(&versao);
            if !self.combos.contains_key(&value_var) || value_changed || options_changed {
                let opts: Vec<widget::SelectOption> =
                    ctx_path::lista(&self.context_data, &options_key)
                        .iter()
                        .map(|item| {
                            widget::SelectOption::from_json(item, &label_field, &value_field)
                        })
                        .collect();
                // `with_selection`'s second argument seeds the widget's
                // internal typed-text buffer from the option's `Display`
                // (`SelectOption::label`) — it is NOT looked up again from
                // `ctx_val` at render time. When `ctx_val` is free-typed text
                // that doesn't match any saved option (a new, not-yet-saved
                // server URL), falling back to `None` would seed that buffer
                // with an empty string instead of the text the user actually
                // typed, which then renders as a blank field until the value
                // changes again. A synthetic option whose `label` is `ctx_val`
                // itself keeps the buffer in sync without adding a fake entry
                // to `opts` (only `options`, not `selection`, populates the
                // dropdown list).
                let selected = opts
                    .iter()
                    .find(|o| o.value == ctx_val)
                    .cloned()
                    .or_else(|| {
                        (!ctx_val.is_empty()).then(|| widget::SelectOption {
                            label: ctx_val.clone(),
                            value: ctx_val.clone(),
                        })
                    });
                self.combos.insert(
                    value_var.clone(),
                    iced::widget::combo_box::State::with_selection(opts, selected.as_ref()),
                );
                self.combo_synced.insert(value_var.clone(), ctx_val);
                self.combo_options_synced.insert(value_var, versao);
            }
        }
    }

    /// Recursively evaluates the component and translates it into an Iced Element
    /// Renderiza a árvore avaliada de `component_name` em widgets do iced.
    ///
    /// Só os templates **em uso** ficam avaliados (a tela atual e os fixados com
    /// [`GlacierUI::keep_evaluated`]) — ver [`GlacierUI::reevaluate_all`]. Pedir
    /// outro nome aqui devolve [`GlacierError::UnknownComponent`] em vez de
    /// renderizar uma árvore velha em silêncio; o `&self` (exigido pelo `view`
    /// do iced) impede avaliar na hora.
    pub fn render<'a>(&'a self, component_name: &str) -> Result<iced::Element<'a, EngineMessage>> {
        let evaluated_ast = self
            .evaluated_templates
            .get(component_name)
            .ok_or_else(|| {
                // Distingue "nome errado" de "template fora de uso": são causas
                // diferentes, com saídas diferentes, e confundi-las é o que faz um
                // erro de framework virar meia hora de depuração.
                if let Some(msg) = self.erros_de_avaliacao.get(component_name) {
                    GlacierError::EvaluationFailed {
                        component: component_name.to_string(),
                        message: msg.clone(),
                    }
                } else if self.inputs.has_template(component_name) {
                    GlacierError::NotEvaluated(component_name.to_string())
                } else {
                    GlacierError::UnknownComponent(component_name.to_string())
                }
            })?;

        let desenha = |no| {
            render_node(
                no,
                &self.context_data,
                &self.editors,
                &self.combos,
                self.assets.as_ref(),
                crate::widget::RenderView {
                    scroll: &self.scroll_offsets,
                    altura_janela: self.inputs.viewport().1,
                    janela: None,
                },
            )
        };
        // Em tela cheia a tela fica por baixo, escondida: ao sair, ela está onde estava.
        let montar = || {
            let palco = match &self.no_palco {
                Some(no) if self.current_screen.as_deref() == Some(component_name) => Some(no),
                _ => None,
            };
            let mut pilha = iced::widget::Stack::new();
            let tela = desenha(evaluated_ast);
            match palco {
                Some(no) => {
                    pilha = pilha
                        .push(escondido::Escondido::new(tela))
                        .push(desenha(no));
                }
                None => pilha = pilha.push(tela),
            }
            pilha.into()
        };
        // Com `GLACIER_PERF` ligada, cronometra o que é do motor e deixa o
        // resto do quadro sair por diferença — ver `crate::perf`. Desligada,
        // sobra a leitura de um `bool` já resolvido.
        perf::primeira_tela();
        if perf::ligado() {
            let t0 = iced::time::Instant::now();
            let elemento = montar();
            perf::anota(t0.elapsed(), perf::conta_nos(evaluated_ast));
            return Ok(elemento);
        }
        Ok(montar())
    }

    /// Checks registered XML files for changes and re-parses them if modified.
    /// Returns the list of component names that were reloaded.
    pub fn check_reload(&mut self) -> Vec<String> {
        let mut reloaded = Vec::new();
        let mut updates = Vec::new();

        // Um `.vm.luau` mudou: a declaração é relida (é o dessugar que materializa os
        // nomes no contrato, e outros nomes podem ter aparecido) e o módulo cai do
        // cache de toda VM que o carregou. O gatilho é marcar a componente como velha:
        // o laço de templates logo abaixo re-registra pelo caminho de sempre, e o
        // estado das chaves que continuam no arquivo não é tocado — vive no contexto,
        // keyed por instância, que nada aqui limpa.
        let mut vm_mudou: Vec<String> = Vec::new();
        for d in self.viewmodels.values() {
            if let Some(modified) = self.assets.modified(&d.arquivo)
                && self
                    .vm_mod_times
                    .get(&d.arquivo)
                    .is_none_or(|&last| modified > last)
            {
                self.vm_mod_times.insert(d.arquivo.clone(), modified);
                vm_mudou.push(d.arquivo.clone());
            }
        }
        if !vm_mudou.is_empty() {
            for arquivo in &vm_mudou {
                crate::viewmodel::invalida(arquivo);
                for comp in self.components.values_mut() {
                    comp.esquece_viewmodel(arquivo);
                }
            }
            // O módulo mudou: o que as instâncias leram pode já não ser o que ele lê.
            for m in self.vm_montagem.values_mut() {
                m.deps = None;
            }
            for (nome, d) in &self.viewmodels {
                if vm_mudou.contains(&d.arquivo) {
                    self.file_mod_times.remove(nome);
                }
            }
        }

        for (name, path) in &self.registered_components {
            // `modified` é `None` numa fonte embutida → hot-reload desligado.
            if let Some(modified) = self.assets.modified(path) {
                let last_modified = self.file_mod_times.get(name);
                if last_modified.is_none_or(|&last| modified > last) {
                    // File changed, reload it (XML). `content` completo (não só o
                    // markup) segue adiante — é dele que o `script` sai, mais
                    // abaixo, para recompilar o Luau do componente.
                    if let Ok(content) = asset_source::read_markup(&self.assets, path)
                        && let Ok((new_ast, _script)) = parse_markup(Some(path.as_str()), &content)
                    {
                        updates.push((
                            name.clone(),
                            new_ast,
                            modified,
                            path.clone(),
                            content.into_owned(),
                        ));
                        reloaded.push(name.clone());
                    }
                }
            }
        }

        // Detect changed `.gss` files the same way. Here only the global sheets
        // (the scoped ones are in `recarrega_folhas_locais`, below) — inline
        // `style` blocks are rebuilt when their declaring template reloads.
        // (An inline global block's synthetic key simply misses `fs::metadata`
        // and is skipped here, harmlessly.)
        let all_paths = self.inputs.stylesheet_paths().to_vec();
        let mut sheet_updates = Vec::new();
        for path in &all_paths {
            if let Some(modified) = self.assets.modified(path) {
                let last_modified = self.file_mod_times.get(&stylesheet_key(path));
                if last_modified.is_none_or(|&last| modified > last)
                    && let Ok(content) = self.assets.read_to_string(path)
                {
                    match stylesheet::StyleSheet::parse(&content) {
                        Ok(sheet) => {
                            sheet_updates.push((path.clone(), sheet, modified));
                            reloaded.push(path.clone());
                        }
                        Err(e) => eprintln!(
                            "Stylesheet '{}' has an error, keeping the previous version: {}",
                            path, e
                        ),
                    }
                }
            }
        }

        let mut dirty = !updates.is_empty() || !sheet_updates.is_empty();

        // O manifesto do app: mudou o arquivo → re-registra todas as telas dele
        // (as inline não têm arquivo próprio) sem tocar na tela ativa nem no
        // histórico. Com erro, a versão anterior fica — e o aviso sai uma vez.
        let app_mudou = self.app_source.as_ref().and_then(|app| {
            let modified = self.assets.modified(&app.path)?;
            self.file_mod_times
                .get(&app_key(&app.path))
                .is_none_or(|&last| modified > last)
                .then(|| (app.path.clone(), app.so.clone(), modified))
        });
        if let Some((path, so, modified)) = app_mudou {
            match self.load_app(&path, false, so.as_deref()) {
                Ok(_) => {
                    reloaded.push(path);
                    dirty = true;
                }
                Err(e) => {
                    self.file_mod_times.insert(app_key(&path), modified);
                    eprintln!("App '{path}' has an error, keeping the previous version: {e}");
                }
            }
        }

        // Apply XML template changes.
        for (name, mut new_ast, modified, path, content) in updates {
            if let Err(e) = self.prepara_biblioteca(&name, &mut new_ast, &path) {
                eprintln!("Template '{path}' has an error, keeping the previous version: {e}");
                self.file_mod_times.insert(name.clone(), modified);
                continue;
            }
            self.localiza(&mut new_ast, Some(&path), &HashMap::new());
            // Pick up any newly-added `import`/`link` declarations — e as
            // declarações locais (`component(name = "…")`), que o `load_defines`
            // reescreve porque o nome é dele (ver `defined_components`).
            self.load_defines(&new_ast);
            let _ = self.load_imports(&new_ast, Some(&path));
            let _ = self.process_links(&name, &new_ast);
            // …e o `screen`, que é declaração como as outras: editar o
            // `title=` do arquivo tem de trocar o título da janela sem
            // recompilar — é metade do motivo de o cabeçalho existir.
            self.record_screen_meta(&name, &new_ast);
            self.inputs.insert_template(name.clone(), new_ast);
            self.file_mod_times.insert(name.clone(), modified);

            // Recompila o `script` do componente, se houver. Sem isto, o
            // hot-reload só via o markup: `function init()` nunca rodava de
            // novo e uma função/variável nova no script não existia até
            // reiniciar o app inteiro. `from_file_with` recria a VM do zero
            // (novo `ctx` Lua, script top-level executado de novo), e
            // `install_component` chama `init` de novo em cima dela — é o
            // mesmo caminho de um registro do zero.
            //
            // Seguro quando o componente já é 100%-script
            // (`script_only_components` — ver seu doc no struct) OU quando
            // ele ainda nem tem `Component` nenhum instalado (`self.components`
            // sem entrada pro nome): uma tela registrada sem `script` fica
            // UI-only, sem nada em `self.components`, e é exatamente o caso de
            // alguém ACRESCENTAR um `script` depois — sem este segundo braço,
            // o `script` novo nunca era instalado, só o markup reavaliava.
            //
            // O único caso que fica de fora é um componente Lua criado via
            // `luau::LuauComponent::wrap` (Rust + `script` por cima, via
            // `GlacierUI::register`): ele guarda um `inner: Box<dyn Component>`
            // que não dá pra reconstruir aqui, então recriar do zero o
            // perderia. Esse continua com o limite antigo (só o markup
            // recarrega) — é o `contains_key` abaixo que o exclui, já que ele
            // sempre tem uma entrada em `self.components`.
            let pode_instalar_script =
                self.script_only_components.contains(&name) || !self.components.contains_key(&name);
            // As entradas de `active_streams` da versão antiga são descartadas
            // antes: elas referenciam handlers da VM anterior, e a nova
            // instância recomeça a contagem de `id` em 1 — deixá-las seria
            // uma stream fantasma que nunca mais casa com nada.
            if pode_instalar_script && luau::has_script(&content) {
                match luau::LuauComponent::from_file_with(&path, &name, self.assets.clone()) {
                    Ok(comp) => {
                        if let Some(t) = self.inputs.template(&name) {
                            comp.set_estado(estado_do_template(t));
                        }
                        self.active_streams.retain(|(owner, _), _| owner != &name);
                        self.install_component(&name, Box::new(comp));
                        self.script_only_components.insert(name.clone());
                    }
                    Err(e) => eprintln!(
                        "Script '{}' has an error, keeping the previous version: {}",
                        path, e
                    ),
                }
            }
        }

        // Apply stylesheet changes in place, preserving load order/priority.
        // Passa pelo portão (`install_stylesheet` substitui a mesma posição pela
        // chave), que avança a época e invalida o cache. Antes isto escrevia
        // direto em `stylesheets[idx]` e só não servia estilo velho porque um
        // `invalidate` genérico vinha depois — o tipo de furo que este módulo
        // existe para tornar impossível.
        for (path, sheet, modified) in sheet_updates {
            self.inputs.install_stylesheet(path.clone(), sheet);
            self.file_mod_times.insert(stylesheet_key(&path), modified);
        }

        // Depois dos templates: um `.gv` recarregado acima já refez as dele.
        let locais = self.recarrega_folhas_locais();
        dirty |= !locais.is_empty();
        for path in locais {
            if !reloaded.contains(&path) {
                reloaded.push(path);
            }
        }

        // Reload a changed `link(rel = data)` JSON file (re-merged into context).
        for (key, path) in self.data_sources.clone() {
            if let Some(modified) = self.assets.modified(&path) {
                let changed = self
                    .file_mod_times
                    .get(&data_key(&path))
                    .is_none_or(|&last| modified > last);
                if changed {
                    match self.load_data_file(&key, &path) {
                        Ok(()) => {
                            reloaded.push(path.clone());
                            dirty = true;
                        }
                        Err(e) => eprintln!(
                            "Data file '{}' has an error, keeping the previous version: {}",
                            path, e
                        ),
                    }
                }
            }
        }

        // Reload a changed `link(rel = style)` file (reinstalled if active).
        let styles: Vec<(String, String)> = self
            .app_styles
            .iter()
            .map(|(n, s)| (n.clone(), s.path.clone()))
            .collect();
        for (name, path) in styles {
            if let Some(modified) = self.assets.modified(&path) {
                let changed = self
                    .file_mod_times
                    .get(&style_key(&path))
                    .is_none_or(|&last| modified > last);
                if changed {
                    match self.load_style_file(&name, &path) {
                        Ok(()) => {
                            reloaded.push(path.clone());
                            dirty = true;
                        }
                        Err(e) => eprintln!(
                            "Style '{}' has an error, keeping the previous version: {}",
                            path, e
                        ),
                    }
                }
            }
        }

        // Reload a changed `link(rel = theme)` palette file.
        if let Some(path) = self.theme_path.clone()
            && let Some(modified) = self.assets.modified(&path)
        {
            let changed = self
                .file_mod_times
                .get(&theme_key(&path))
                .is_none_or(|&last| modified > last);
            if changed {
                match self.load_theme_file(&path) {
                    Ok(()) => {
                        reloaded.push(path.clone());
                        dirty = true;
                    }
                    Err(e) => eprintln!(
                        "Theme '{}' has an error, keeping the previous version: {}",
                        path, e
                    ),
                }
            }
        }

        if dirty {
            // Re-evaluate all templates against the new markup/styles/data. O
            // cache se alinha sozinho pela época (ver `sync_eval_cache`).
            let _ = self.reevaluate_all();
        }

        reloaded
    }

    /// Returns a Subscription that ticks periodically to trigger file reloading checks.
    /// The client application should map this subscription to call `check_reload`.
    pub fn reload_subscription(period: Duration) -> iced::Subscription<EngineMessage> {
        iced::time::every(period).map(|_| EngineMessage::FileChanged("".to_string()))
    }

    /// Returns a Subscription that ticks periodically to expire toasts (see
    /// [`toasts`]) whose `duration` has elapsed. Without this wired into the
    /// host app's `subscription()`, toasts are only closed by clicking their
    /// "×" — they never disappear on their own. A period around 250ms-1s is
    /// plenty; toasts are seconds-long by nature.
    pub fn toast_subscription(period: Duration) -> iced::Subscription<EngineMessage> {
        iced::time::every(period).map(|_| EngineMessage::ToastTick)
    }
}

/// Parses a template's XML source into a [`UiNode`], returning the tree and its
/// `script` body (if any). `path` é citado nos erros de sintaxe — as duas
/// passadas de pré-processamento aqui (tirar o `script`, normalizar diretivas
/// nuas) preservam a contagem de linhas de propósito, para a linha reportada ser
/// a do arquivo que o autor escreveu.
/// Lê o XML de um arquivo com raiz `app(...)` no seu [`parser::AppManifest`];
/// `Ok(None)` quando a raiz é outra coisa. Para ferramentas e testes — o motor
/// usa [`GlacierUI::register_app`].
pub fn parse_app_manifest(xml: &str, file: Option<&str>) -> Result<Option<parser::AppManifest>> {
    parser::UiNode::parse_app_xml(xml, file)
}

/// O `app(...)`, a `tray` e o título da tela inicial de um arquivo, lidos
/// **antes** de o daemon subir o iced — ver [`parser::AppMeta`]. O arquivo é
/// parseado inteiro (com a mesma validação de sempre); um erro aqui é devolvido,
/// e o registro normal, logo depois, o reporta de novo com o nome do componente.
/// Um arquivo com raiz `screen` não tem `app` nem `tray`: só o título.
pub(crate) fn app_manifest(
    path: &str,
    content: &str,
) -> Result<(
    Option<parser::AppMeta>,
    Option<parser::TrayMeta>,
    Option<String>,
)> {
    if let Some(manifest) = parser::UiNode::parse_app_xml(content, Some(path))? {
        let title = manifest
            .screens
            .iter()
            .find(|s| s.initial)
            .or_else(|| manifest.screens.first())
            .and_then(|s| s.title.clone());
        return Ok((Some(manifest.app), manifest.tray, title));
    }
    let (root, _script) = parse_markup(Some(path), content)?;
    // As declarações do `resources` viajam penduradas na raiz (ver
    // `UiNode::parse_xml_with_source`), então basta olhar os filhos dela.
    let title = root.children.iter().find_map(|child| match &child.kind {
        parser::NodeType::Screen(meta) => meta.title.clone(),
        _ => None,
    });
    Ok((None, None, title))
}

/// O manifesto de um arquivo com raiz `app(...)` carregado no motor.
#[derive(Debug, Clone)]
struct AppSource {
    path: String,
    /// Telas declaradas e ainda **não registradas**: uma tela só é registrada
    /// (e o `init` do script dela roda) quando vira a ativa. É o que mantém as
    /// janelas filhas e as telas fundas fora do boot do motor da principal.
    pending: HashMap<String, parser::ScreenDecl>,
    /// Num motor de janela filha, a única tela registrada (ver
    /// [`GlacierUI::register_app_screen`]); o hot-reload respeita isso.
    so: Option<String>,
    /// `(nome, sem_corpo)`: `sem_corpo` é a tela declarada sem corpo nem `src`,
    /// que um `impl Component` registrado em Rust precisa servir.
    screens: Vec<(String, bool)>,
    /// O bloco `script` do `resources` do app que está instalado como
    /// [`APP_SCRIPT`] — o hot-reload só recria a VM quando ele muda.
    script: Option<String>,
}

/// O nome sob o qual o `process_links` enxerga as declarações globais do `app`.
const APP_SCOPE: &str = "__app";

/// O nome do componente que serve o `script` do `resources` do app. Uma ação
/// `app::nome` (a convenção `dono::ação`) chama a `function nome()` dele; o
/// `init` roda uma vez por janela, antes do de qualquer tela.
const APP_SCRIPT: &str = "__app_script";

fn app_key(path: &str) -> String {
    format!("app::{}", path)
}

/// Namespaced keys under which a resource's modification time is stored in
/// `file_mod_times`, so they never collide with a component of the same name
/// (or with each other across resource kinds).
fn stylesheet_key(path: &str) -> String {
    format!("gss::{}", path)
}
/// Synthetic `stylesheet_paths`/`file_mod_times`-style key for a global inline
/// `style(global = true)` block — `idx` is its position among the
/// declaring component's own inline blocks, so re-registration (hot-reload)
/// replaces the same slot in [`GlacierUI::stylesheets`] instead of piling up
/// duplicates each time the template is re-parsed.
fn inline_style_key(component: &str, idx: usize) -> String {
    format!("inline-style::{}#{}", component, idx)
}
fn data_key(path: &str) -> String {
    format!("data::{}", path)
}
fn theme_key(path: &str) -> String {
    format!("theme::{}", path)
}
fn style_key(path: &str) -> String {
    format!("style::{}", path)
}

/// Um estilo declarado pelo app (`link(rel = style)`): o arquivo (para o
/// hot-reload), a paleta já como `iced::Theme` e a folha que entra como
/// underlay.
#[derive(Debug, Clone)]
struct AppStyle {
    path: String,
    theme: iced::Theme,
    sheet: stylesheet::StyleSheet,
}

/// A paleta de um `link(rel = style)`, tirada dos tokens do `:root` dele —
/// os mesmos campos (e o mesmo default de `warning`) do `theme.json`.
fn theme_from_tokens(
    name: &str,
    vars: &HashMap<String, String>,
    path: &str,
) -> Result<iced::Theme> {
    let bad = |message: String| GlacierError::Theme {
        path: path.to_string(),
        message,
    };
    let color = |field: &str| -> Result<iced::Color> {
        let hex = vars.get(&format!("--{field}")).ok_or_else(|| {
            bad(format!(
                "falta o token '--{field}' no :root (um estilo declara a paleta: \
                 --background, --text, --primary, --success, --danger e, opcional, --warning)"
            ))
        })?;
        widget::parse_hex_color(hex.trim())
            .ok_or_else(|| bad(format!("'{hex}' não é um hex válido para '--{field}'")))
    };
    let palette = iced::theme::Palette {
        background: color("background")?,
        text: color("text")?,
        primary: color("primary")?,
        success: color("success")?,
        warning: color("warning").unwrap_or_else(|_| widget::parse_hex_color("#D29922").unwrap()),
        danger: color("danger")?,
    };
    Ok(iced::Theme::custom(name.to_string(), palette))
}

/// Milissegundos desde a época. É o relógio do `delaybutton`, e ele mede
/// tempo de PAREDE de propósito: a fração do anel tem de andar igual num app
/// que está engasgando e num que não está, senão soltar "no fim" acontece cedo
/// demais numa máquina lenta.
fn agora_ms() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Um `lazy_import`: o caminho, e se `import_component` já o carregou.
struct LazyImport {
    path: String,
    /// O componente cujo arquivo o declarou — só ele pode trocar o caminho.
    declarado_por: String,
    carregado: bool,
}

/// Collects the `value` binding of every `TextArea` and plain `TextInput`
/// in an evaluated tree, so the engine can keep a stateful editor buffer per
/// binding.
#[derive(Default)]
struct TreeBindings {
    /// A árvore tem algum abridor de menu (`MenuBar`, `Menu`,
    /// `ContextMenu`), ou algum campo de texto com o menu de contexto
    /// embutido ligado? Só então o motor precisa saber onde o cursor está —
    /// ver [`GlacierUI::precisa_do_cursor`]. Um campo de texto numa tela faz o
    /// app redesenhar a cada movimento do mouse (o mesmo custo já aceito pelo
    /// `ContextMenu`); `GlacierUI::set_input_context_menu(false)` o dispensa.
    usa_cursor: bool,
    /// `value_var` de cada `TextArea` e `TextInput` não-`secure` da árvore
    /// — os dois precisam de um `text_editor::Content` mantido pelo motor.
    textareas: Vec<String>,
    /// `(chave, texto)` de cada texto estático selecionável (`text(selectable)`):
    /// o buffer deles vem do texto, não do contexto.
    fixos: Vec<(String, String)>,
    /// `(value_var, options, label_field, value_field)` de cada `ComboEdit`.
    combos: Vec<(String, String, String, String)>,
    /// `(combinação normalizada, ação)` de cada `shortcut` — o habilitador B
    /// da Onda 9. Fica aqui, e não num registro do app, porque o atalho
    /// pertence à **tela**: a que sai de cena leva os dela junto, sem ninguém
    /// desregistrar nada. Ver [`crate::keys`].
    atalhos: Vec<(String, String)>,
    /// Every `form_control` node with declarative `rules`/`pattern`, so the
    /// on-change path can keep its error key honest without re-walking.
    form_fields: Vec<FormFieldLive>,
}

/// Colhe, numa **única** passada, os dois tipos de widget cujo estado o motor
/// guarda fora da árvore. Antes eram duas recursões independentes sobre a
/// árvore inteira, rodadas a cada reavaliação; ver [`GlacierUI::tree_bindings`].
fn collect_tree_bindings(node: &UiNode, out: &mut TreeBindings, input_context_menu: bool) {
    if matches!(
        node.kind,
        NodeType::MenuBar | NodeType::Menu { .. } | NodeType::ContextMenu { .. }
    ) {
        out.usa_cursor = true;
    }
    // Qualquer campo de texto com o menu de contexto embutido ligado ancora no
    // cursor (mesmo custo já aceito pelo `ContextMenu`).
    if input_context_menu
        && matches!(
            node.kind,
            NodeType::TextInput { .. } | NodeType::TextArea { .. }
        )
    {
        out.usa_cursor = true;
    }
    // A `form_control` inside a `Form` carrying `rules`/`pattern`: index it so
    // the on-change path keeps its `{prefix}{name}` error key honest without a
    // per-keystroke tree walk. Independent of `node.kind` (any input can be a
    // control), so it lives here, not in the `match` below.
    if node.form_control().is_some()
        && node.form_scope().is_some()
        && (node.rules().is_some_and(|r| !r.is_empty()) || node.form_pattern().is_some())
    {
        let name = node.form_control().unwrap_or_default().to_string();
        if !out.form_fields.iter().any(|f| f.name == name) {
            let prefix = node
                .form_error_prefix()
                .filter(|p| !p.is_empty())
                .unwrap_or("erro_");
            out.form_fields.push(FormFieldLive {
                error_key: format!("{prefix}{name}"),
                validate_on: node.form_validate_on().unwrap_or("submit").to_string(),
                rules: node.rules().unwrap_or("").to_string(),
                pattern: node.form_pattern().map(str::to_string),
                msg: node.form_msg().map(str::to_string),
                name,
            });
        }
    }
    match &node.kind {
        NodeType::TextArea {
            value_var, fixo, ..
        } if !value_var.is_empty() && !out.textareas.contains(value_var) => {
            out.textareas.push(value_var.clone());
            if let Some(f) = fixo {
                out.fixos.push((value_var.clone(), f.content.clone()));
            }
        }
        // `TextInput` não-`secure` também é apoiado num `text_editor` agora
        // (ver o arm de `NodeType::TextInput` em `widget.rs`) — precisa do
        // mesmo `Content`. O `secure` fica no `text_input` do iced, sem buffer.
        NodeType::TextInput {
            value_var,
            secure: false,
            ..
        } if !value_var.is_empty() && !out.textareas.contains(value_var) => {
            out.textareas.push(value_var.clone());
        }
        NodeType::ComboEdit {
            value_var,
            options,
            label_field,
            value_field,
            ..
        } if !value_var.is_empty() && !out.combos.iter().any(|(v, ..)| v == value_var) => {
            out.combos.push((
                value_var.clone(),
                options.clone(),
                label_field.clone(),
                value_field.clone(),
            ));
        }
        NodeType::Shortcut { key, action } if crate::keys::declarado(key, action) => {
            let combo = crate::keys::normaliza(key);
            // O primeiro declarado ganha: dois `shortcut` com a mesma
            // combinação na mesma tela é um bug de quem escreveu a tela, e
            // disparar os dois seria pior do que ignorar o segundo.
            if !out.atalhos.iter().any(|(c, _)| *c == combo) {
                out.atalhos.push((combo, action.clone()));
            }
        }
        _ => {}
    }
    let atalhos = out.atalhos.len();
    for child in &node.children {
        collect_tree_bindings(child, out, input_context_menu);
    }
    // O que está em `visibility: hidden` não ouve o teclado.
    if node.invisivel {
        out.atalhos.truncate(atalhos);
    }
}

/// The file stem of a path (`templates/perfil_card.gv` -> `perfil_card`),
/// used as the default component name for `link(rel = import)`.
fn file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(path)
        .to_string()
}

/// Uma folha que vale só para o componente que a declarou.
#[derive(Debug, Clone)]
enum FolhaLocal {
    /// Um `style { … }`. `line` é a linha dele no arquivo, que traduz "linha 3
    /// do CSS" em "linha 207 do home.gv" num erro (ver
    /// [`stylesheet::parse_gss_in`]).
    Inline { css: String, line: u32 },
    /// O `href` de um `link(rel = stylesheet, scoped = true)`.
    Arquivo(String),
    /// Uma folha da pasta `styles` de uma biblioteca, com o caminho já resolvido.
    Comum(String),
}

/// O que o hot-reload precisa para refazer as folhas locais de um componente.
#[derive(Debug, Clone)]
struct FolhasLocais {
    /// Todas, inclusive as inline: são reinstaladas juntas, na ordem do arquivo.
    folhas: Vec<FolhaLocal>,
    /// O arquivo do componente, âncora dos `href`.
    importer_path: Option<String>,
    /// Os `.gss` já resolvidos, com a data em que foram lidos.
    arquivos: Vec<(String, SystemTime)>,
}

/// Interpreta o corpo de um `style`. O arquivo (quando há) e a linha do bloco
/// posicionam o erro no `.gv` que o declarou.
fn parse_inline(
    component: &str,
    file: Option<&str>,
    css: &str,
    line: u32,
) -> Result<stylesheet::StyleSheet> {
    stylesheet::StyleSheet::parse_in(css, file, line).map_err(|e| e.in_component(component))
}

/// Collects a component's own sheets, in document order: the local ones (`style`
/// and `link(…, scoped = true)`) into `locais`, the `style(global = true)` ones,
/// with their line, into `global_out`. Blank bodies are skipped.
fn collect_styles(
    node: &UiNode,
    locais: &mut Vec<FolhaLocal>,
    global_out: &mut Vec<(String, u32)>,
) {
    match &node.kind {
        NodeType::Style { css, scoped, line } if !css.trim().is_empty() => {
            if *scoped {
                locais.push(FolhaLocal::Inline {
                    css: css.clone(),
                    line: *line,
                });
            } else {
                global_out.push((css.clone(), *line));
            }
        }
        NodeType::Link {
            rel,
            href,
            scoped: true,
            ..
        } if rel == "stylesheet" && !href.is_empty() => {
            locais.push(FolhaLocal::Arquivo(href.clone()));
        }
        _ => {}
    }
    for child in &node.children {
        collect_styles(child, locais, global_out);
    }
}

/// As folhas globais do template de um embutido, com a chave de cada uma. Entra em pânico
/// se ele tiver uma local, que o registro dos embutidos não instala.
#[cfg(test)]
pub(crate) fn folhas_globais_de(nome: &str, ast: &UiNode) -> Vec<(String, String)> {
    let (mut locais, mut globais) = (Vec::new(), Vec::new());
    collect_styles(ast, &mut locais, &mut globais);
    assert!(locais.is_empty(), "{nome} tem folha local");
    globais
        .into_iter()
        .enumerate()
        .map(|(i, (css, _))| (inline_style_key(nome, i), css))
        .collect()
}

/// Um `link` lido da árvore, como o [`GlacierUI::process_links`] o consome.
struct LinkLido {
    rel: String,
    href: String,
    name: Option<String>,
    global: bool,
    scoped: bool,
}

/// Collects every `link` in a parsed tree, in document order. Links with an
/// empty `href` are skipped.
fn collect_links(node: &UiNode, out: &mut Vec<LinkLido>) {
    if let NodeType::Link {
        rel,
        href,
        name,
        global,
        scoped,
    } = &node.kind
        && !href.is_empty()
    {
        out.push(LinkLido {
            rel: rel.clone(),
            href: href.clone(),
            name: name.clone(),
            global: *global,
            scoped: *scoped,
        });
    }
    for child in &node.children {
        collect_links(child, out);
    }
}

/// Maps a raw left-mouse-button release to `EngineMessage::DragEnd`, ignoring
/// every other event. Used by [`GlacierUI::subscription`]'s global listener —
/// a plain `fn` (not a closure) because `iced::event::listen_with` requires one.
/// Builds the event stream for one long-lived stream subscription (see
/// [`GlacierUI::subscription`]). A plain `fn` because `Subscription::run_with`
/// requires a function pointer; everything it needs comes from the `key`. Opens
/// the SSE or WebSocket connection (via [`net`]) and tags each
/// [`net::StreamEvent`] with its `owner`/`id` as an [`EngineMessage::LuaStream`].
fn build_stream(key: &net::StreamKey) -> impl iced::futures::Stream<Item = EngineMessage> + use<> {
    use iced::futures::StreamExt;
    let owner = key.owner.clone();
    let id = key.id;
    let events = match key.kind {
        component::StreamKind::Sse => net::sse(key.url.clone(), key.headers.clone()).left_stream(),
        component::StreamKind::Ws => {
            net::websocket(key.url.clone(), key.headers.clone()).right_stream()
        }
    };
    events.map(move |event| EngineMessage::LuauStream {
        owner: owner.clone(),
        id,
        event,
    })
}

/// Abre `url` no navegador padrão do SO (best-effort, não bloqueante). Usado
/// pelo built-in de ação `open:<alvo>` (ver [`GlacierUI::dispatch`]). Silencioso
/// em falha — é uma conveniência, não um caminho crítico.
#[cfg(target_arch = "wasm32")]
fn open_url(url: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    if let Some(janela) = web_sys::window() {
        let _ = janela.open_with_url_and_target(url, "_blank");
    }
}

/// Ver as macros `eprintln!`/`println!` no topo deste arquivo.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub fn web_console(erro: bool, mensagem: &str) {
    let valor = wasm_bindgen::JsValue::from_str(mensagem);
    if erro {
        web_sys::console::error_1(&valor);
    } else {
        web_sys::console::log_1(&valor);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_url(url: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    use std::process::{Command, Stdio};
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    let _ = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

fn drag_end_from_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    match event {
        iced::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
            Some(EngineMessage::DragEnd)
        }
        _ => None,
    }
}

/// Maps Tab / Shift+Tab to focus movement between focusable widgets (see
/// [`EngineMessage::FocusNext`]). A plain `fn` because `iced::event::listen_with`
/// requires one. iced text inputs ignore Tab, so this is what makes it advance.
fn tab_focus_from_event(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    use iced::keyboard::{Event as Kbd, Key, key::Named};
    // Um widget que consumiu o Tab (um `prose` andando de link em link) já
    // usou a tecla: mover o foco também o faria pular o parágrafo inteiro.
    if status == iced::event::Status::Captured {
        return None;
    }
    match event {
        iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(Named::Tab),
            modifiers,
            ..
        }) => Some(if modifiers.shift() {
            EngineMessage::FocusPrev
        } else {
            EngineMessage::FocusNext
        }),
        _ => None,
    }
}

/// Teclado do `datetimeedit`: ▲▼ mexem na seção selecionada, ← → trocam de
/// seção e um algarismo digita nela — o teclado do `QDateTimeEdit`.
///
/// **O guarda que importa é o `status`.** Este listener é global e não sabe o
/// que está focado; sem o filtro, a seta de um `TextInput` focado (que move o
/// cursor) e cada dígito digitado nele virariam TAMBÉM um passo de hora. O
/// `iced` já entrega `Status::Captured` quando algum widget consumiu o evento,
/// então só tratamos o que ninguém quis. Quem decide se a tecla é mesmo para um
/// `datetimeedit` é o `update` do motor, que enxerga a chave `__timeedit`.
///
/// Uma `fn` simples porque `iced::event::listen_with` exige uma.
fn timeedit_key_from_event(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    use crate::widget::TimeEditKey;
    use iced::keyboard::{Event as Kbd, Key, key::Named};
    if status == iced::event::Status::Captured {
        return None;
    }
    let iced::Event::Keyboard(Kbd::KeyPressed { key, text, .. }) = event else {
        return None;
    };
    let tecla = match key {
        Key::Named(Named::ArrowUp) => TimeEditKey::Passo(1),
        Key::Named(Named::ArrowDown) => TimeEditKey::Passo(-1),
        Key::Named(Named::ArrowLeft) => TimeEditKey::Move(-1),
        Key::Named(Named::ArrowRight) => TimeEditKey::Move(1),
        // O algarismo sai do `text` (o que a tecla PRODUZ), não do código da
        // tecla: assim o teclado numérico e um layout não-ABNT entram igual.
        _ => {
            let d = text
                .as_deref()
                .and_then(|t| t.chars().next())
                .and_then(|c| c.to_digit(10))?;
            TimeEditKey::Algarismo(d as u8)
        }
    };
    Some(EngineMessage::TimeEditKey(tecla))
}

/// Maps a window `Resized` event to [`EngineMessage::Viewport`], so `@media`
/// blocks re-resolve against the new size. A plain `fn` because
/// `iced::event::listen_with` requires one.
fn viewport_from_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    match event {
        iced::Event::Window(iced::window::Event::Resized(size)) => Some(EngineMessage::Viewport {
            width: size.width,
            height: size.height,
        }),
        _ => None,
    }
}

/// Rastreia a posição do cursor (espaço da janela) globalmente, publicando
/// [`EngineMessage::CursorMoved`] a cada movimento — a âncora que
/// `OpenMenuBarDropdown`/`OpenContextMenu` leem no momento em que abrem (ver
/// [`crate::menu`]). Um listener global (em vez de um `mouse_area::on_move`
/// no próprio gatilho) porque `on_move` só expõe uma posição relativa aos
/// limites do PRÓPRIO widget, não à janela — sem posição absoluta não dá
/// para posicionar o overlay corretamente. A `fn` livre é exigida por
/// `iced::event::listen_with`, como os demais listeners globais abaixo.
fn cursor_from_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    match event {
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
            Some(EngineMessage::CursorMoved(position))
        }
        _ => None,
    }
}

/// Mapeia uma combinação de teclas para [`EngineMessage::ShortcutKey`] — o
/// habilitador B da Onda 9, e o **sexto** listener global desta lista.
///
/// Ele reporta o `status` em vez de filtrar por ele (como o
/// `timeedit_key_from_event` faz), e a diferença é a razão de o atalho existir:
/// digitar `s` num `textinput` não pode disparar um `shortcut(key = s)`, mas
/// `Ctrl+S` **tem** de atravessar — nenhum campo de texto consome `Ctrl+S`, e um
/// atalho que morresse porque há um campo focado não seria um atalho. Quem
/// decide é o `dispatch`, que é quem sabe se há um `shortcutinput` armado.
fn shortcut_from_event(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = event
    else {
        return None;
    };
    Some(EngineMessage::ShortcutKey {
        combo: crate::keys::combinacao(&key, modifiers)?,
        capturado: status == iced::event::Status::Captured,
    })
}

/// Backspace, `Alt+←` e o botão "voltar" do mouse → [`EngineMessage::BackKey`]; o Voltar do
/// Android → [`EngineMessage::SystemBack`].
///
/// O Backspace só vale quando **nenhum widget o consumiu**: num `textinput`
/// focado ele apaga um caractere e o `iced` entrega `Status::Captured`. `Alt+←`
/// e o botão do mouse não colidem com edição de texto e atravessam sempre.
fn back_key_from_event(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    use iced::keyboard::{Event as Kbd, Key, key::Named};
    match event {
        iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(Named::Backspace),
            modifiers,
            ..
        }) if modifiers.is_empty() && status == iced::event::Status::Ignored => {
            Some(EngineMessage::BackKey)
        }
        iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(Named::ArrowLeft),
            modifiers,
            ..
        }) if modifiers == iced::keyboard::Modifiers::ALT => Some(EngineMessage::BackKey),
        iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Back)) => {
            Some(EngineMessage::BackKey)
        }
        // Um `popover` aberto consome a tecla e se fecha sozinho.
        iced::Event::Keyboard(Kbd::KeyPressed { key, repeat, .. })
            if !repeat && status == iced::event::Status::Ignored && keys::e_voltar(&key) =>
        {
            Some(EngineMessage::SystemBack)
        }
        _ => None,
    }
}

/// Mapeia a tecla Escape para [`EngineMessage::Escape`]: fecha o menu aberto
/// ou, sem menu, desiste do diálogo aberto; sem nenhum dos dois é no-op, então
/// é seguro registrar globalmente e sempre.
fn menu_escape_from_event(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<EngineMessage> {
    use iced::keyboard::{Event as Kbd, Key, key::Named};
    match event {
        iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(Named::Escape),
            ..
        }) => Some(EngineMessage::Escape),
        _ => None,
    }
}

/// Reorders the JSON array stored at `context[list]` to match `order` (a
/// sequence of `reorder_key` identities), so the list renders the live reflow
/// while a drag is in progress. Elements whose identity isn't in `order`
/// (shouldn't happen — `order` is a snapshot of the same array) are kept, in
/// their original relative order, after the ones that are.
fn reorder_context_json(context: &mut ContextMap, list: &str, reorder_key: &str, order: &[String]) {
    let Some(serde_json::Value::Array(arr)) = context.container(list).map(|v| (**v).clone()) else {
        return;
    };

    let mut by_key: HashMap<String, serde_json::Value> = HashMap::default();
    let mut leftovers: Vec<serde_json::Value> = Vec::new();
    for item in arr {
        match item.get(reorder_key).map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            outro => outro.to_string(),
        }) {
            Some(k) => {
                by_key.insert(k, item);
            }
            None => leftovers.push(item),
        }
    }
    let mut reordered: Vec<serde_json::Value> =
        order.iter().filter_map(|k| by_key.remove(k)).collect();
    reordered.extend(by_key.into_values());
    reordered.extend(leftovers);

    let reordered = serde_json::Value::Array(reordered);
    if context.tag(list) == Some(ctx_types::Tag::Json) {
        context.insert_json(list.to_string(), reordered);
    } else {
        context.insert(list.to_string(), reordered.to_string());
    }
}

/// Merges a parsed JSON `value` into `context` under `key`:
///
/// - an object's top-level fields become `key.field` entries;
/// - an array or scalar is stored as the single entry `key`.
///
/// String values are stored verbatim; everything else as compact JSON (so a
/// nested array under `key.list` still feeds `ForEach(items = "key.list")`).
fn merge_json(context: &mut ContextMap, key: &str, value: &serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                context.insert(format!("{}.{}", key, k), json_to_string(v));
            }
        }
        other => {
            context.insert(key.to_string(), json_to_string(other));
        }
    }
}

/// Renders a JSON value as a context string: strings verbatim, everything else
/// as its compact JSON representation.
fn json_to_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Parses a JSON palette file into an `iced::Theme`. The object must provide
/// hex colors for `background`, `text`, `primary`, `success` and `danger`; an
/// optional `name` labels the theme.
fn parse_theme(content: &str, path: &str) -> Result<iced::Theme> {
    let value: serde_json::Value =
        serde_json::from_str(content).map_err(|e| GlacierError::Json {
            path: path.to_string(),
            source: e,
        })?;
    let bad = |message: String| GlacierError::Theme {
        path: path.to_string(),
        message,
    };
    let obj = value
        .as_object()
        .ok_or_else(|| bad("o tema precisa ser um objeto JSON de cores".to_string()))?;

    let name = obj
        .get("name")
        .and_then(|n| n.as_str())
        .unwrap_or("custom")
        .to_string();
    let color = |field: &str| -> Result<iced::Color> {
        let hex = obj
            .get(field)
            .and_then(|v| v.as_str())
            .ok_or_else(|| bad(format!("falta a cor '{field}'")))?;
        widget::parse_hex_color(hex)
            .ok_or_else(|| bad(format!("'{hex}' não é um hex válido para '{field}'")))
    };

    let palette = iced::theme::Palette {
        background: color("background")?,
        text: color("text")?,
        primary: color("primary")?,
        success: color("success")?,
        // `warning` was added to the palette in iced 0.14; keep it optional in
        // the theme JSON and fall back to a sensible amber when absent.
        warning: color("warning").unwrap_or_else(|_| widget::parse_hex_color("#D29922").unwrap()),
        danger: color("danger")?,
    };
    Ok(iced::Theme::custom(name, palette))
}

/// Parses a resize-handle direction token (used by the built-in
/// `window:resize:<dir>` action) into an [`iced::window::Direction`].
/// Accepts compass abbreviations (`n`,`s`,`e`,`w`,`ne`,`nw`,`se`,`sw`) and
/// their full names (`north`, `south-east`, …).
fn resize_direction(s: &str) -> Option<iced::window::Direction> {
    use iced::window::Direction::*;
    Some(match s.trim().to_ascii_lowercase().as_str() {
        "n" | "north" | "top" => North,
        "s" | "south" | "bottom" => South,
        "e" | "east" | "right" => East,
        "w" | "west" | "left" => West,
        "ne" | "northeast" | "north-east" => NorthEast,
        "nw" | "northwest" | "north-west" => NorthWest,
        "southeast" => SouthEast,
        "sw" | "southwest" | "south-west" => SouthWest,
        _ => return None,
    })
}

/// Emite uma notificação nativa do SO (ver [`component::NotificationSpec`]).
/// Roda num thread destacado (o backend é bloqueante) e é fire-and-forget.
///
/// No **Linux**, tenta primeiro o `notify-send` (subprocesso), caindo para o
/// `notify-rust` in-process se ele não existir. O motivo é sutil mas real: alguns
/// ambientes (observado num GNOME) **suprimem** notificações fdo enviadas
/// *in-process* por um app que tem janela — o compositor associa a notificação ao
/// app pelo PID→janela (`app_id`) e a descarta silenciosamente, mesmo com o app
/// habilitado nas configurações. Um subprocesso **sem janela** (`notify-send`)
/// não é associado a nenhum app e é exibido normalmente. Em outros SOs (Windows
/// WinRT, macOS `NSUserNotification`) o `notify-rust` in-process é o caminho certo.
#[cfg(not(target_arch = "wasm32"))]
fn emit_os_notification(spec: component::NotificationSpec) {
    #[cfg(target_os = "linux")]
    {
        if emit_via_notify_send(&spec) {
            return;
        }
        // notify-send ausente/falhou: cai para o notify-rust in-process.
    }
    emit_via_notify_rust(&spec);
}

/// Dispara a notificação via `notify-send` (libnotify). Devolve `true` se o
/// comando existiu e retornou sucesso; `false` (não instalado / falhou) sinaliza
/// para quem chama tentar o fallback in-process.
#[cfg(target_os = "linux")]
fn emit_via_notify_send(spec: &component::NotificationSpec) -> bool {
    // `notify-send [OPÇÕES] RESUMO [CORPO]` — o resumo é obrigatório; se só há
    // corpo, ele vira o resumo (mesma normalização do prelúdio Luau).
    let (summary, body) = if spec.title.is_empty() {
        (spec.body.as_str(), "")
    } else {
        (spec.title.as_str(), spec.body.as_str())
    };
    let mut cmd = std::process::Command::new("notify-send");
    if let Some(app) = &spec.app_name {
        cmd.arg("--app-name").arg(app);
    }
    if let Some(icon) = &spec.icon {
        cmd.arg("--icon").arg(icon);
    }
    cmd.arg(summary);
    if !body.is_empty() {
        cmd.arg(body);
    }
    match cmd.status() {
        Ok(status) => status.success(),
        Err(_) => false, // provavelmente não instalado — deixa o fallback tentar.
    }
}

/// Dispara a notificação in-process via `notify-rust` (D-Bus no Linux/BSD, WinRT
/// no Windows, `NSUserNotification` no macOS). Falha só loga.
#[cfg(not(target_arch = "wasm32"))]
fn emit_via_notify_rust(spec: &component::NotificationSpec) {
    let mut n = notify_rust::Notification::new();
    if !spec.title.is_empty() {
        n.summary(&spec.title);
    }
    if !spec.body.is_empty() {
        n.body(&spec.body);
    }
    if let Some(app) = &spec.app_name {
        n.appname(app);
    }
    if let Some(icon) = &spec.icon {
        n.icon(icon);
    }
    if let Err(e) = n.show() {
        eprintln!("notify: falha ao emitir notificação do SO: {e}");
    }
}

/// O cache de avaliação é a única parte do motor que pode produzir uma UI
/// **silenciosamente desatualizada** — o pior tipo de bug daqui. Estes testes
/// atacam exatamente isso: cada um muda alguma coisa e exige que a árvore reflita
/// a mudança. Passar nos testes de funcionalidade não bastaria: uma árvore velha
/// servida do cache é, por definição, uma árvore que já esteve certa.
#[cfg(test)]
mod consultas_tests;

#[cfg(test)]
mod caminho_tests {
    use super::*;
    use crate::component::{Component, Context, Template};

    /// Uma tela que lê campos de tabelas do `ctx` por caminho: `{msg.ola}`, um
    /// campo aninhado, um índice de lista e a variável de um `for-each` com campo
    /// aninhado.
    struct Tela;
    impl Component for Tela {
        fn name(&self) -> &str {
            "tela"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
column {
  text(content = @msg.ola)
  text(content = @cfg.db.host)
  text(content = @itens.1.nome)
  text(content = "{msg.x|padrao}")
  column(:for_each = itens, var = i) {
    text(content = "{i.nome}/{i.end.cidade}")
  }
}
"##
                .to_string(),
            )
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }

    fn textos(node: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &node.kind {
            out.push(content.clone());
        }
        for c in &node.children {
            textos(c, out);
        }
    }

    fn tela_com(dados: &[(&str, &str)]) -> GlacierUI {
        let mut m = GlacierUI::new();
        m.register(Box::new(Tela)).unwrap();
        m.set_initial_screen("tela");
        for (k, v) in dados {
            m.define_data(k, v);
        }
        m
    }

    fn lê(m: &mut GlacierUI) -> Vec<String> {
        let mut out = Vec::new();
        textos(m.evaluated("tela").expect("avaliada"), &mut out);
        out
    }

    const DADOS: &[(&str, &str)] = &[
        ("msg", r#"{"ola":"mundo"}"#),
        ("cfg", r#"{"db":{"host":"localhost"}}"#),
        (
            "itens",
            r#"[{"nome":"a","end":{"cidade":"X"}},{"nome":"b","end":{"cidade":"Y"}}]"#,
        ),
    ];

    #[test]
    fn le_campo_aninhado_indice_e_variavel_de_for_each() {
        let mut m = tela_com(DADOS);
        m.reevaluate_all().unwrap();
        assert_eq!(
            lê(&mut m),
            ["mundo", "localhost", "b", "padrao", "a/X", "b/Y"],
            "caminho em objeto, aninhado, índice, `|padrão` e `for-each` com campo aninhado"
        );
    }

    #[test]
    fn o_cache_acompanha_so_o_campo_lido() {
        let mut m = tela_com(DADOS);
        m.reevaluate_all().unwrap();
        // Mudou o campo que a tela lê: o texto muda (o cache invalida).
        m.define_data("msg", r#"{"ola":"mudou"}"#);
        m.reevaluate_all().unwrap();
        assert_eq!(lê(&mut m)[0], "mudou");
        // Mudou só um campo que ninguém lê: o resto continua certo.
        m.define_data("msg", r#"{"ola":"mudou","outro":"nada"}"#);
        m.reevaluate_all().unwrap();
        assert_eq!(lê(&mut m)[0], "mudou");
        // O campo some: vale o padrão da leitura, e a chave plana volta a mandar.
        m.define_data("msg", r#"{"x":"agora existe"}"#);
        m.reevaluate_all().unwrap();
        assert_eq!(lê(&mut m)[3], "agora existe");
        m.define_data("msg.ola", "plana");
        m.reevaluate_all().unwrap();
        assert_eq!(
            lê(&mut m)[0],
            "plana",
            "a chave exata sombreia o campo da tabela"
        );
    }
}

/// Recolhe as ações `on_app_event` declaradas em markup na árvore avaliada.
/// Ações em nós fora do ramo atual não existem; quem emitiu o evento só
/// encontra quem está na tela agora.
fn acoes_app_event(raiz: &UiNode) -> Vec<String> {
    let mut out = Vec::new();
    fn anda(node: &UiNode, out: &mut Vec<String>) {
        if let Some(action) = &node.on_app_event
            && !action.trim().is_empty()
        {
            out.push(action.clone());
        }
        for child in &node.children {
            anda(child, out);
        }
    }
    anda(raiz, &mut out);
    out
}

#[cfg(test)]
mod dirty_tracking_tests {
    use super::*;
    use crate::component::{Component, Context, Template};

    /// Tela com um COMPONENTE (a fronteira de cache que representa a sidebar) e
    /// uma LISTA (a outra fronteira), mais uma chave que ninguém lê — para
    /// simular a linha de log chegando pelo SSE.
    struct Tela;
    impl Component for Tela {
        fn name(&self) -> &str {
            "tela"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
column {
  Cartao(rotulo = @titulo)
  text(content = "titulo: {titulo}")
  column(:for_each = linhas, var = l) {
    text(content = @l.nome)
  }
}
"##
                .to_string(),
            )
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
        fn children(&self) -> Vec<Box<dyn Component>> {
            vec![Box::new(Cartao)]
        }
    }

    /// O componente usado pela tela — sua subárvore é memoizada pelas props.
    struct Cartao;
    impl Component for Cartao {
        fn name(&self) -> &str {
            "Cartao"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
column {
  text(content = "cartao: {rotulo}")
}
"##
                .to_string(),
            )
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }

    fn textos(node: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &node.kind {
            out.push(content.clone());
        }
        for c in &node.children {
            textos(c, out);
        }
    }

    fn tela_com(dados: &[(&str, &str)]) -> GlacierUI {
        let mut m = GlacierUI::new();
        m.register(Box::new(Tela)).unwrap();
        m.set_initial_screen("tela");
        for (k, v) in dados {
            m.define_data(k, v);
        }
        m
    }

    fn conteudo(m: &mut GlacierUI) -> Vec<String> {
        let mut out = Vec::new();
        textos(m.evaluated("tela").unwrap(), &mut out);
        out
    }

    // 1. Mudar uma chave que a tela LÊ tem de refletir. É o teste que pega o
    //    cache servindo uma árvore velha.
    #[test]
    fn mudanca_em_chave_lida_reflete() {
        let mut m = tela_com(&[("titulo", "antes"), ("linhas", "[]")]);
        assert!(conteudo(&mut m).contains(&"titulo: antes".to_string()));

        m.define_data("titulo", "depois");
        let c = conteudo(&mut m);
        assert!(
            c.contains(&"titulo: depois".to_string()),
            "o cache serviu a árvore velha: {c:?}"
        );
        // E a mudança tem de atravessar a fronteira do componente: `titulo` chega
        // lá dentro como a prop `rotulo`, então a subárvore memoizada dele
        // precisa ter sido invalidada pela mudança da PROP, não da chave.
        assert!(
            c.contains(&"cartao: depois".to_string()),
            "o componente ficou com a prop velha: {c:?}"
        );
    }

    // 2. Mudar um ITEM da lista reflete só naquele item — e reflete de verdade.
    #[test]
    fn mudanca_num_item_da_lista_reflete() {
        let mut m = tela_com(&[
            ("titulo", "t"),
            ("linhas", r#"[{"nome":"a"},{"nome":"b"}]"#),
        ]);
        assert!(conteudo(&mut m).contains(&"a".to_string()));

        m.define_data("linhas", r#"[{"nome":"a"},{"nome":"B!"}]"#);
        let c = conteudo(&mut m);
        assert!(
            c.contains(&"a".to_string()),
            "o item intacto deve continuar lá: {c:?}"
        );
        assert!(
            c.contains(&"B!".to_string()),
            "o item alterado deve refletir: {c:?}"
        );
        assert!(
            !c.contains(&"b".to_string()),
            "o valor velho não pode sobreviver: {c:?}"
        );
    }

    // 3. Remover um item o tira da árvore (e a entrada órfã do cache é varrida,
    //    senão o item removido reapareceria — ou o cache cresceria sem fim).
    #[test]
    fn item_removido_some_da_arvore() {
        let mut m = tela_com(&[
            ("titulo", "t"),
            ("linhas", r#"[{"nome":"a"},{"nome":"b"}]"#),
        ]);
        assert!(conteudo(&mut m).contains(&"b".to_string()));

        m.define_data("linhas", r#"[{"nome":"a"}]"#);
        let c = conteudo(&mut m);
        assert!(
            !c.contains(&"b".to_string()),
            "o item removido continuou na árvore: {c:?}"
        );
    }

    // 4. O ganho: mudar uma chave que NINGUÉM lê não reconstrói nada. Se este
    //    passar mas os de cima falharem, o cache está rápido e errado; é a
    //    combinação que importa.
    #[test]
    fn chave_nao_lida_nao_reconstroi_a_arvore() {
        let mut m = tela_com(&[("titulo", "t"), ("linhas", r#"[{"nome":"a"}]"#)]);
        // Identidade da árvore antes: os `node_id` são preservados por clone, mas
        // uma reconstrução gera um `UiNode` novo — comparamos o ponteiro.
        let antes = m.evaluated_templates.get("tela").unwrap() as *const UiNode;

        m.define_data("__ninguem_le_isso", "1");

        let depois = m.evaluated_templates.get("tela").unwrap() as *const UiNode;
        assert_eq!(
            antes, depois,
            "a árvore foi reconstruída à toa: nada que a tela lê mudou"
        );
    }

    // 5. A variável de item (`{l.nome}`) NÃO pode virar dependência do template.
    //    Ela só existe na camada do item, nunca no contexto — se subisse, o motor
    //    perguntaria "o contexto ainda tem `l.nome` = a?", ouviria "não" para
    //    sempre, e a tela ficaria eternamente suja: o cache existiria e nunca
    //    acertaria. Foi exatamente o bug que a medição pegou.
    #[test]
    fn var_de_item_nao_suja_o_template_para_sempre() {
        let mut m = tela_com(&[
            ("titulo", "t"),
            ("linhas", r#"[{"nome":"a"},{"nome":"b"}]"#),
        ]);
        let antes = m.evaluated_templates.get("tela").unwrap() as *const UiNode;

        // Uma chave que ninguém lê. A tela tem uma lista, logo variáveis de item.
        m.define_data("__ninguem_le_isso", "1");

        let depois = m.evaluated_templates.get("tela").unwrap() as *const UiNode;
        assert_eq!(
            antes, depois,
            "a tela com lista foi reconstruída à toa — a var de item vazou para as \
             dependências do template e o deixou permanentemente sujo"
        );
    }

    // 6. Recarregar o ESTILO invalida o cache — o rastreamento só enxerga chaves
    //    de contexto, então um `.gss` novo com o cache quente serviria os nós com
    //    o estilo velho. É a armadilha mais fácil de errar neste desenho.
    #[test]
    fn estilo_novo_invalida_o_cache() {
        let dir = std::env::temp_dir().join(format!("glacier_cache_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let gss = dir.join("t.gss");
        std::fs::write(&gss, ".alvo { padding: 4; }").unwrap();

        let mut m = GlacierUI::new();
        m.load_stylesheet(gss.to_str().unwrap()).unwrap();
        m.register(Box::new(TelaClasse)).unwrap();
        m.set_initial_screen("tela_classe");
        assert_eq!(
            m.evaluated("tela_classe").unwrap().padding.as_deref(),
            Some("4")
        );

        // Mesmo template, mesmo contexto — só o estilo mudou.
        std::fs::write(&gss, ".alvo { padding: 99; }").unwrap();
        m.load_stylesheet(gss.to_str().unwrap()).unwrap();
        assert_eq!(
            m.evaluated("tela_classe").unwrap().padding.as_deref(),
            Some("99"),
            "o cache serviu o nó com o estilo velho"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    // 7. A época dos `RenderInputs` é o que agora garante a invalidação — e ela
    //    só avança quando algo que a avaliação enxerga muda. Um resize que NÃO
    //    cruza `@media` nenhuma não pode custar um cache inteiro (senão arrastar
    //    a borda da janela reconstruiria a UI a cada pixel).
    #[test]
    fn epoca_avanca_no_estilo_e_nao_num_resize_inocuo() {
        use crate::render_inputs::RenderInputs;

        let mut inputs = RenderInputs::default();
        let e0 = inputs.epoch();

        // Sem `@media` no sheet, um resize não muda estilo nenhum.
        assert!(
            !inputs.set_viewport((800.0, 600.0)),
            "resize sem @media não cruza nada"
        );
        assert_eq!(
            inputs.epoch(),
            e0,
            "resize inócuo não pode invalidar o cache"
        );

        // Uma folha nova muda o estilo de qualquer nó: a época avança.
        inputs.install_stylesheet(
            "app.gss".into(),
            stylesheet::StyleSheet::parse("@media (max-width: 500) { .a { padding: 1; } }")
                .unwrap(),
        );
        let e1 = inputs.epoch();
        assert!(e1 > e0, "instalar folha tem de avançar a época");

        // Agora HÁ uma @media em 500: encolher para 400 cruza o breakpoint.
        assert!(inputs.set_viewport((400.0, 600.0)), "cruzou o breakpoint");
        assert!(inputs.epoch() > e1, "cruzar @media tem de avançar a época");

        // Mas mover de 400 para 450 (ambos abaixo de 500) não muda nada.
        let e2 = inputs.epoch();
        assert!(!inputs.set_viewport((450.0, 600.0)));
        assert_eq!(
            inputs.epoch(),
            e2,
            "resize dentro da mesma faixa não invalida"
        );
    }

    struct TelaClasse;
    impl Component for TelaClasse {
        fn name(&self) -> &str {
            "tela_classe"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
column(class = alvo) {
  text(content = x)
}
"##
                .to_string(),
            )
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }
}

#[cfg(test)]
mod ciclo_de_vida_tests {
    use super::*;
    use crate::component::{Component, Context, StreamKind, StreamRequest, Template};

    /// Tela `a`: abre um stream preso à tela e outro à janela no `init`, e
    /// navega para `b` na ação `ir`. Os ganchos deixam rastro no contexto.
    struct A;
    impl Component for A {
        fn name(&self) -> &str {
            "a"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
text(content = a)
"##
                .to_string(),
            )
        }
        fn init(&mut self, ctx: &mut Context) {
            let mk = |id, scope| {
                StreamRequest::new(id, StreamKind::Sse, "http://x/".into(), Vec::new(), scope)
            };
            ctx.streams.push(mk(1, true));
            ctx.streams.push(mk(2, false));
        }
        fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
            match action {
                "ir" => ctx.navigate_to("b"),
                "voltar" => ctx.navigate_back(),
                _ => {}
            }
        }
        fn on_leave(&mut self, ctx: &mut Context) {
            ctx.set("rastro", "a:leave");
            // Navegar de dentro de um gancho é ignorado (sem encadear ganchos).
            ctx.navigate_to("b");
        }
        fn on_enter(&mut self, ctx: &mut Context) {
            ctx.set("rastro", "a:enter");
        }
    }

    struct B;
    impl Component for B {
        fn name(&self) -> &str {
            "b"
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
text(content = b)
"##
                .to_string(),
            )
        }
        fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
            if action == "voltar" {
                ctx.navigate_back();
            }
        }
        fn on_enter(&mut self, ctx: &mut Context) {
            ctx.set("rastro", "b:enter");
        }
    }

    fn motor() -> GlacierUI {
        let mut m = GlacierUI::new();
        m.register(Box::new(A)).unwrap();
        m.register(Box::new(B)).unwrap();
        m.set_initial_screen("a");
        m
    }

    #[test]
    fn sair_da_tela_roda_on_leave_e_fecha_so_o_stream_da_tela() {
        let mut m = motor();
        assert_eq!(m.active_streams.len(), 2);
        let _ = m.dispatch(&EngineMessage::UiClick("ir".into()));

        assert_eq!(m.current_screen_name(), Some("b"));
        // `on_leave` de a rodou, depois `on_enter` de b (o último a escrever).
        assert_eq!(m.get_data("rastro").map(String::as_str), Some("b:enter"));
        let ids: Vec<u64> = m.active_streams.keys().map(|(_, id)| *id).collect();
        assert_eq!(ids, vec![2], "só o stream scope=window sobrevive à saída");
    }

    // O `navigate_to=` / `navigate_back` do markup é a mesma navegação do script:
    // roda os ganchos e fecha os streams da tela.
    #[test]
    fn navegacao_do_markup_roda_os_mesmos_ganchos() {
        let mut m = motor();
        let _ = m.dispatch(&EngineMessage::Navigate("b".into()));
        assert_eq!(m.current_screen_name(), Some("b"));
        assert_eq!(m.get_data("rastro").map(String::as_str), Some("b:enter"));
        let ids: Vec<u64> = m.active_streams.keys().map(|(_, id)| *id).collect();
        assert_eq!(ids, vec![2], "o stream scope=screen de a fechou");

        let _ = m.dispatch(&EngineMessage::NavigateBack);
        assert_eq!(m.current_screen_name(), Some("a"));
        assert_eq!(m.get_data("rastro").map(String::as_str), Some("a:enter"));
    }

    #[test]
    fn voltar_roda_on_enter_da_tela_de_destino() {
        let mut m = motor();
        let _ = m.dispatch(&EngineMessage::UiClick("ir".into()));
        let _ = m.dispatch(&EngineMessage::UiClick("voltar".into()));
        assert_eq!(m.current_screen_name(), Some("a"));
        assert_eq!(m.get_data("rastro").map(String::as_str), Some("a:enter"));
    }
}

#[cfg(test)]
mod scoped_eval_tests {
    use super::*;
    use crate::component::{Component, Context, Template};

    /// Componente de tela mínimo, para montar um motor com vários templates
    /// registrados e observar quais deles a reavaliação de fato constrói.
    struct Tela(&'static str);
    impl Component for Tela {
        fn name(&self) -> &str {
            self.0
        }
        fn template(&self) -> Template {
            Template::Inline(
                r##"
text(content = @msg)
"##
                .to_string(),
            )
        }
        fn update(&mut self, _a: &str, _v: Option<&str>, _c: &mut Context) {}
    }

    // O ponto da avaliação escopada: registrar 3 telas e ativar 1 deve construir
    // UMA árvore, não 3. Antes, cada mudança de contexto reconstruía todas —
    // inclusive as que ninguém renderiza.
    #[test]
    fn so_a_tela_ativa_e_avaliada() {
        let mut motor = GlacierUI::new();
        motor.register(Box::new(Tela("a"))).unwrap();
        motor.register(Box::new(Tela("b"))).unwrap();
        motor.register(Box::new(Tela("c"))).unwrap();
        motor.set_initial_screen("b");
        motor.define_data("msg", "oi");

        assert_eq!(
            motor.evaluated_templates.keys().collect::<Vec<_>>(),
            vec!["b"],
            "só a tela ativa deve estar avaliada"
        );
        assert!(motor.render("b").is_ok());
    }

    // Os demais continuam alcançáveis: `evaluated()` avalia sob demanda.
    #[test]
    fn os_demais_sao_avaliados_sob_demanda() {
        let mut motor = GlacierUI::new();
        motor.register(Box::new(Tela("a"))).unwrap();
        motor.register(Box::new(Tela("b"))).unwrap();
        motor.set_initial_screen("a");
        motor.define_data("msg", "oi");

        assert!(
            motor.evaluated("b").is_ok(),
            "avaliado na hora que foi pedido"
        );
        // E o cache é invalidado por uma mudança de contexto, para não servir
        // uma árvore velha depois.
        motor.define_data("msg", "tchau");
        assert!(!motor.evaluated_templates.contains_key("b"));
    }

    // `keep_evaluated` mantém um template avaliado junto com a tela — o escape
    // hatch para o app que renderiza mais de uma árvore ao mesmo tempo.
    #[test]
    fn keep_evaluated_fixa_um_template() {
        let mut motor = GlacierUI::new();
        motor.register(Box::new(Tela("a"))).unwrap();
        motor.register(Box::new(Tela("b"))).unwrap();
        motor.keep_evaluated("b");
        motor.set_initial_screen("a");
        motor.define_data("msg", "oi");

        assert!(motor.render("a").is_ok());
        assert!(
            motor.render("b").is_ok(),
            "o fixado sobrevive à reavaliação"
        );
    }

    // Renderizar um template registrado mas fora de uso não devolve uma árvore
    // velha em silêncio — devolve um erro que diz como sair.
    #[test]
    fn render_de_template_fora_de_uso_explica_a_saida() {
        let mut motor = GlacierUI::new();
        motor.register(Box::new(Tela("a"))).unwrap();
        motor.register(Box::new(Tela("b"))).unwrap();
        motor.set_initial_screen("a");

        // `Element` não é Debug, então `unwrap_err()` não serve — casamos o Err.
        let Err(err) = motor.render("b") else {
            panic!("deveria falhar")
        };
        assert!(matches!(err, GlacierError::NotEvaluated(_)), "{err}");
        assert!(err.to_string().contains("keep_evaluated"), "{err}");

        // Nome que não existe é outro erro (outra causa, outra saída).
        let Err(err) = motor.render("nao_existe") else {
            panic!("deveria falhar")
        };
        assert!(matches!(err, GlacierError::UnknownComponent(_)), "{err}");
    }
}

#[cfg(test)]
mod editor_append_tests {
    use super::*;

    // `append_textarea` (via apply_editor_appends) cria o buffer no 1º append e,
    // nos seguintes, INSERE no fim sem substituir — as linhas coexistem em ordem.
    // E sincroniza context_data (p/ clipboard) == editor_synced (p/ sync_editors
    // não reconstruir e perder o insert).
    #[test]
    // ~60 s sozinho — mais que o resto da lib junto. Fica para a suíte completa.
    #[cfg_attr(
        not(feature = "suite-completa"),
        ignore = "lento: roda em `make test-completo`"
    )]
    fn append_creates_and_grows_without_replacing() {
        let mut motor = GlacierUI::new();

        motor.apply_editor_appends(vec![("logs".to_string(), "linha 1\n".to_string())]);
        assert!(
            motor
                .get_data("logs")
                .is_some_and(|s| s.contains("linha 1")),
            "1º append deve refletir no ctx"
        );

        motor.apply_editor_appends(vec![("logs".to_string(), "linha 2\n".to_string())]);
        let after = motor.get_data("logs").cloned().unwrap_or_default();
        let p1 = after.find("linha 1");
        let p2 = after.find("linha 2");
        assert!(
            p1.is_some() && p2.is_some(),
            "ambas as linhas devem existir: {after:?}"
        );
        assert!(p1 < p2, "linha 2 deve vir depois da linha 1");

        // ctx == editor_synced → a próxima reavaliação não reconstrói o Content.
        assert_eq!(motor.editor_synced.get("logs"), motor.get_data("logs"));
    }
}

#[cfg(test)]
mod effect_outcome_tests {
    use super::*;
    use crate::component::EffectOutcome;
    use crate::toasts::{ToastKind, ToastSpec};

    // The constructors/builder keep `perform` ergonomic: data-only, toast-only,
    // and data-plus-toast all read cleanly.
    #[test]
    fn constructors_cover_data_and_toast() {
        let only_data = EffectOutcome::data(vec![("a".to_string(), "1".to_string())]);
        assert_eq!(only_data.patch, vec![("a".to_string(), "1".to_string())]);
        assert!(only_data.toast.is_none());

        let only_toast = EffectOutcome::toast(ToastSpec::success("done"));
        assert!(only_toast.patch.is_empty());
        assert_eq!(
            only_toast.toast.as_ref().map(|t| t.kind),
            Some(ToastKind::Success)
        );

        let both = EffectOutcome::data(vec![("k".to_string(), "v".to_string())])
            .with_toast(ToastSpec::error("boom"));
        assert_eq!(both.patch, vec![("k".to_string(), "v".to_string())]);
        assert_eq!(both.toast.as_ref().map(|t| t.kind), Some(ToastKind::Error));
    }

    // Dispatching an EffectOutcome applies its data patch *and* shows its toast,
    // the same things a sync `update()` could request — no reserved context keys.
    #[test]
    fn dispatch_applies_patch_and_toast() {
        let mut motor = GlacierUI::new();
        let outcome = EffectOutcome {
            patch: vec![("status".to_string(), "ok".to_string())],
            toast: Some(ToastSpec::success("saved")),
        };
        let _ = motor.dispatch(&EngineMessage::EffectOutcome(outcome));

        assert_eq!(motor.get_data("status"), Some(&"ok".to_string()));
        assert_eq!(motor.toasts.len(), 1, "the effect's toast should be shown");
        assert_eq!(motor.toasts[0].spec.message, "saved");
    }

    // A data-only outcome patches context without ever touching the toast list.
    #[test]
    fn dispatch_data_only_shows_no_toast() {
        let mut motor = GlacierUI::new();
        let outcome = EffectOutcome::data(vec![("n".to_string(), "42".to_string())]);
        let _ = motor.dispatch(&EngineMessage::EffectOutcome(outcome));

        assert_eq!(motor.get_data("n"), Some(&"42".to_string()));
        assert!(motor.toasts.is_empty(), "no toast requested");
    }
}

/// Roda um `fetch` como tarefa do iced. Com `on_progress` no script, o progresso viaja por um
/// canal e chega como [`EngineMessage::FetchProgress`] antes do [`EngineMessage::LuauResume`].
fn fetch_task(
    mut req: component::PendingFetch,
    id: u64,
    owner: String,
) -> iced::Task<EngineMessage> {
    use futures::StreamExt as _;
    if !req.wants_progress {
        return iced::Task::perform(crate::net::perform(req), move |result| {
            EngineMessage::LuauResume {
                owner: owner.clone(),
                id,
                result,
            }
        });
    }
    let (tx, rx) = futures::channel::mpsc::unbounded();
    req.progress = Some(component::ProgressFn::new(move |p| {
        let _ = tx.unbounded_send(p);
    }));
    let dono = owner.clone();
    let andamento = rx.map(move |progress| EngineMessage::FetchProgress {
        owner: dono.clone(),
        id,
        progress,
    });
    // O `tx` vive dentro de `req`: some quando `perform` termina, e o canal fecha.
    let fim = futures::stream::once(async move {
        let result = crate::net::perform(req).await;
        EngineMessage::LuauResume { owner, id, result }
    });
    iced::Task::stream(futures::stream::select(andamento, fim))
}

/// `nome()` → `nome`: a ação sem argumento na forma de chamada. Qualquer outra
/// coisa (com argumentos, com prefixo `a:b`, interpolada) volta como está.
pub(crate) fn sem_parenteses_vazios(acao: &str) -> &str {
    match acao.strip_suffix("()") {
        Some(nome) if !nome.is_empty() && nome.chars().all(|c| c.is_alphanumeric() || c == '_') => {
            nome
        }
        _ => acao,
    }
}

/// As chaves de `state { … }` de um template (Frente 2): o nome, o default e o
/// tipo. É o que o runtime Luau usa para ligar o `ctx.<chave>` de um handler à
/// chave da instância que o disparou.
fn estado_do_template(ast: &UiNode) -> Vec<luau::EstadoDecl> {
    use crate::ctx_types::Tag;
    let mut out = Vec::new();
    fn anda(n: &UiNode, out: &mut Vec<luau::EstadoDecl>) {
        if let NodeType::Props(decls) = &n.kind {
            for d in decls.iter().filter(|d| d.estado) {
                // `selecionado: Servico? = null`: declarado e sem valor.
                let nulo = d.default.as_deref() == Some(gv::NULO);
                out.push(luau::EstadoDecl {
                    nome: d.name.clone(),
                    default: if nulo {
                        String::new()
                    } else {
                        d.default.clone().unwrap_or_default().trim().to_string()
                    },
                    tag: match d.tipo {
                        _ if nulo => Some(Tag::Json),
                        Some(parser::TipoProp::Bool) => Some(Tag::Bool),
                        Some(parser::TipoProp::Numero) => Some(Tag::Number),
                        Some(parser::TipoProp::Lista) | Some(parser::TipoProp::Objeto) => {
                            Some(Tag::Json)
                        }
                        _ => None,
                    },
                });
            }
        }
        // Um `component` aninhado tem o estado dele.
        for c in n
            .children
            .iter()
            .filter(|c| !matches!(c.kind, NodeType::Define { .. }))
        {
            anda(c, out);
        }
    }
    anda(ast, &mut out);
    out
}

/// O aviso de um `Dono::acao` cujo dono não é componente, tela nem `app` — uma
/// vez por dono.
fn avisa_dono_desconhecido(dono: &str, acao: &str) {
    use std::sync::{Mutex, OnceLock};
    static VISTOS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    let novo = VISTOS
        .get_or_init(Default::default)
        .lock()
        .map(|mut v| v.insert(dono.to_string()))
        .unwrap_or(false);
    if novo {
        eprintln!(
            "glacier-ui: a ação `{dono}::{acao}` tem um dono que não é componente, tela nem `app` — \
             foi para a tela atual; confira o nome antes do `::`"
        );
    }
}

/// Um comando de ViewModel caiu numa tela sem `script` — logo sem VM, que é onde o
/// módulo do ViewModel é carregado. Um aviso por tela, uma vez: o clique não faz nada,
/// e sem isto ele não faz nada em silêncio (ver [`GlacierUI::route_to_owner`]).
fn avisa_viewmodel_sem_maquina(tela: &str) {
    use std::sync::{Mutex, OnceLock};
    static VISTAS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    let novo = VISTAS
        .get_or_init(Default::default)
        .lock()
        .map(|mut v| v.insert(tela.to_string()))
        .unwrap_or(false);
    if novo {
        eprintln!(
            "glacier-ui: a tela '{tela}' recebeu um comando de ViewModel mas não tem `script`: \
             é na VM da tela dona que o módulo do `.vm.luau` é carregado, então nada rodou. \
             Acrescente um `script` à tela (pode ser vazio) ou chame o comando de dentro de \
             uma tela que tenha um."
        );
    }
}

/// A chave interna de um import local: `Nome@arquivo`. O `@` não aparece num nome
/// de tag do `.gv`, então nenhuma tag escrita à mão casa com ela por acaso; o `:`
/// (de um `C:` do Windows) vira `_` porque o `:` separa ação de argumento.
pub(crate) fn chave_de_import(alias: &str, resolved: &str) -> String {
    let arquivo = asset_source::normalize_key(Path::new(resolved)).replace(':', "_");
    format!("{alias}@{arquivo}")
}

/// O nome que o autor escreveu, sem a parte interna de um import local: é o que
/// casa um seletor de tag (`StatCard {}`) e o que vai numa mensagem de erro.
pub(crate) fn nome_visivel(nome: &str) -> &str {
    nome.split_once('@').map_or(nome, |(a, _)| a)
}

/// Troca o nome das tags de componente pelo do mapa (em toda a árvore).
fn renomeia_componentes(n: &mut UiNode, mapa: &HashMap<String, String>) {
    if let NodeType::Component { name, .. } = &mut n.kind
        && let Some(novo) = mapa.get(name.as_str())
    {
        *name = novo.clone();
    }
    // `to_mut` copia a lista compartilhada: só desce onde há o que trocar.
    fn contem(n: &UiNode, mapa: &HashMap<String, String>) -> bool {
        matches!(&n.kind, NodeType::Component { name, .. } if mapa.contains_key(name.as_str()))
            || n.children.iter().any(|c| contem(c, mapa))
    }
    if n.children.iter().any(|c| contem(c, mapa)) {
        for c in n.children.to_mut() {
            renomeia_componentes(c, mapa);
        }
    }
}

#[cfg(test)]
mod testes_import {
    use super::*;

    static DOIS_CARDS: &[(&str, &[u8])] = &[
        ("v/a/Card.gv", b"component {\n  text(\"de a\")\n}"),
        ("v/b/Card.gv", b"component {\n  text(\"de b\")\n}"),
        ("v/um.gv", b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"a/Card.gv\", as = Card)\n  }\n  column {\n    Card()\n  }\n}"),
        ("v/outro.gv", b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"b/Card.gv\", as = Card)\n  }\n  column {\n    Card()\n  }\n}"),
        ("v/sem.gv", b"screen(title = \"t\") {\n  column {\n    Card()\n  }\n}"),
    ];

    fn ui(local: bool) -> GlacierUI {
        let mut g = GlacierUI::new()
            .with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(DOIS_CARDS)));
        g.imports_locais = local;
        g
    }

    fn textos(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            textos(c, out);
        }
    }

    fn texto_de(g: &mut GlacierUI, tela: &str) -> Vec<String> {
        let mut t = Vec::new();
        textos(g.evaluated(tela).unwrap(), &mut t);
        t
    }

    /// O release exige a biblioteca; o debug (o outro lado está em
    /// `tests/bibliotecas.rs`) segue com um aviso.
    #[test]
    fn biblioteca_ausente_e_erro_quando_exigida() {
        let g = ui(true);
        assert!(!g.confere_biblioteca("tela", "sumiu", false).unwrap());
        let e = g.confere_biblioteca("tela", "sumiu", true).unwrap_err();
        assert!(e.to_string().contains("glacier deps sync"), "{e}");
    }

    #[test]
    fn local_cada_tela_ve_o_proprio_import() {
        let mut g = ui(true);
        g.register_component("um", "v/um.gv").unwrap();
        g.register_component("outro", "v/outro.gv").unwrap();
        assert_eq!(texto_de(&mut g, "um"), vec!["de a"]);
        assert_eq!(texto_de(&mut g, "outro"), vec!["de b"]);
    }

    #[test]
    fn local_sem_import_nao_acha_o_do_vizinho() {
        let mut g = ui(true);
        g.register_component("um", "v/um.gv").unwrap();
        g.register_component("sem", "v/sem.gv").unwrap();
        let e = g.evaluated("sem").map(|_| ()).unwrap_err().to_string();
        assert!(e.contains("link(rel = import") && e.contains("Card"), "{e}");
    }

    #[test]
    fn global_continua_como_antes() {
        // Sem `imports = local`, o nome é do app: vence quem importou primeiro, e
        // o arquivo que não importou usa o do vizinho.
        let mut g = ui(false);
        g.register_component("um", "v/um.gv").unwrap();
        g.register_component("outro", "v/outro.gv").unwrap();
        g.register_component("sem", "v/sem.gv").unwrap();
        assert_eq!(texto_de(&mut g, "outro"), vec!["de a"]);
        assert_eq!(texto_de(&mut g, "sem"), vec!["de a"]);
    }

    static APP: &[(&str, &[u8])] = &[
        ("v/a/Card.gv", b"component {\n  text(\"card\")\n}"),
        ("v/b/Selo.gv", b"component {\n  text(\"selo\")\n}"),
        (
            "v/app.gv",
            b"app(id = t, imports = local) {\n  resources {\n    link(rel = import, href = \"a/Card.gv\", as = Card)\n    link(rel = import, href = \"b/Selo.gv\", as = Selo, global = true)\n  }\n  screen(name = home, initial = true, title = \"h\") {\n    column {\n      Card()\n      Selo()\n    }\n  }\n  screen(name = fora, title = \"f\", src = \"v/fora.gv\")\n  screen(name = errada, title = \"e\", src = \"v/errada.gv\")\n}",
        ),
        ("v/fora.gv", b"screen(title = \"f\") {\n  column {\n    Selo()\n  }\n}"),
        ("v/errada.gv", b"screen(title = \"e\") {\n  column {\n    Card()\n  }\n}"),
    ];

    fn app() -> GlacierUI {
        GlacierUI::new().with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(APP)))
    }

    #[test]
    fn app_local_tela_inline_ve_o_resources_do_app() {
        let mut g = app();
        g.register_app("v/app.gv").unwrap();
        assert_eq!(texto_de(&mut g, "home"), vec!["card", "selo"]);
    }

    #[test]
    fn app_local_global_vale_em_outro_arquivo_e_o_resto_nao() {
        let mut g = app();
        g.register_app_screen("v/app.gv", "fora").unwrap();
        assert_eq!(texto_de(&mut g, "fora"), vec!["selo"]);
        let mut g = app();
        g.register_app_screen("v/app.gv", "errada").unwrap();
        let e = g.evaluated("errada").map(|_| ()).unwrap_err().to_string();
        assert!(e.contains("sem import") && e.contains("Card"), "{e}");
    }

    #[test]
    fn nome_visivel_tira_a_chave_interna() {
        assert_eq!(
            nome_visivel(&chave_de_import("Card", "v/./a/Card.gv")),
            "Card"
        );
        assert_eq!(
            chave_de_import("Card", "v/x/../a/Card.gv"),
            "Card@v/a/Card.gv"
        );
        assert_eq!(nome_visivel("Card"), "Card");
    }
}

#[cfg(test)]
mod testes_slot_aninhado {
    use super::*;

    // `Externo` repassa o que recebeu ao `Interno`: o anônimo no anônimo, e o
    // `rodape` dele no `rodape` do de dentro (`slot(name = rodape, slot = rodape)`,
    // a escrita do Vue: o slot de fora é o conteúdo etiquetado do de dentro).
    static ARQUIVOS: &[(&str, &[u8])] = &[
        (
            "v/Interno.gv",
            b"component {\n  column {\n    slot()\n    row {\n      slot(name = rodape)\n    }\n  }\n}",
        ),
        (
            "v/Externo.gv",
            b"component {\n  resources {\n    link(rel = import, href = \"Interno.gv\", as = Interno)\n  }\n  Interno {\n    slot()\n    slot(name = rodape, slot = rodape)\n  }\n}",
        ),
        (
            "v/tela.gv",
            b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"Externo.gv\", as = Externo)\n  }\n  Externo {\n    text(\"corpo\")\n    text(\"fim\", slot = rodape)\n  }\n}",
        ),
    ];

    static SLOT_ERRADO: &[(&str, &[u8])] = &[
        ("v/Interno.gv", b"component {\n  column {\n    slot()\n    slot(name = rodape)\n  }\n}"),
        (
            "v/tela.gv",
            b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"Interno.gv\", as = Interno)\n  }\n  Interno {\n    text(\"x\", slot = rodap)\n  }\n}",
        ),
    ];

    #[test]
    fn slot_que_o_componente_nao_declara_e_avisado_e_a_tela_desenha() {
        // Aviso, não erro: um app que perdia o conteúdo calado continua de pé.
        let mut g = GlacierUI::new()
            .with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(SLOT_ERRADO)));
        g.register_component("tela", "v/tela.gv").unwrap();
        let arvore = g.evaluated("tela").expect("a tela desenha").clone();
        let mut t = Vec::new();
        textos(&arvore, &mut t);
        assert!(
            !t.contains(&"x".to_string()),
            "o conteúdo do slot inexistente não aparece: {t:?}"
        );
    }

    fn textos(n: &UiNode, out: &mut Vec<String>) {
        if let NodeType::Text { content, .. } = &n.kind {
            out.push(content.clone());
        }
        for c in &n.children {
            textos(c, out);
        }
    }

    #[test]
    fn o_slot_atravessa_o_componente_de_dentro() {
        let mut g = GlacierUI::new()
            .with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(ARQUIVOS)));
        g.register_component("tela", "v/tela.gv").unwrap();
        let arvore = g.evaluated("tela").unwrap().clone();
        let mut t = Vec::new();
        textos(&arvore, &mut t);
        assert!(
            t.contains(&"corpo".to_string()),
            "o anônimo não chegou: {t:?}\n{arvore:#?}"
        );
        assert!(t.contains(&"fim".to_string()), "o rodapé não chegou: {t:?}");
    }
}

#[cfg(test)]
mod testes_estado_instancia {
    use super::*;

    static ARQ: &[(&str, &[u8])] = &[
        (
            "v/Cartao.gv",
            b"component {\n  props {\n    prop(name = titulo, type = string)\n  }\n  state {\n    aberto = false,\n    toques = 0,\n  }\n  column {\n    button(\"{@titulo}\", on_click = bater())\n    text(\"{@titulo}:{@aberto}:{@toques}\")\n    toggle(::checked = @aberto)\n  }\n  script \"\"\"\n    function bater()\n      ctx.aberto = not ctx.aberto\n      ctx.toques = ctx.toques + 1\n    end\n  \"\"\"\n}",
        ),
        (
            "v/tela.gv",
            b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"Cartao.gv\", as = Cartao)\n  }\n  column {\n    Cartao(titulo = \"A\")\n    Cartao(titulo = \"B\")\n  }\n}",
        ),
    ];

    fn anda<'a>(n: &'a UiNode, f: &mut dyn FnMut(&'a UiNode)) {
        f(n);
        for c in &n.children {
            anda(c, f);
        }
    }

    fn estado(g: &mut GlacierUI) -> (Vec<String>, Vec<String>, Vec<String>) {
        let arvore = g.evaluated("tela").unwrap().clone();
        let (mut textos, mut acoes, mut vinculos) = (Vec::new(), Vec::new(), Vec::new());
        anda(&arvore, &mut |n| match &n.kind {
            NodeType::Text { content, .. } => textos.push(content.clone()),
            NodeType::Button {
                on_click: Some(a), ..
            } => acoes.push(a.clone()),
            NodeType::Toggle { checked_var, .. } => vinculos.push(checked_var.clone()),
            _ => {}
        });
        (textos, acoes, vinculos)
    }

    static LISTA: &[(&str, &[u8])] = &[
        (
            "v/Linha.gv",
            b"component {\n  props {\n    prop(name = nome, type = string)\n  }\n  state {\n    aberto = false,\n  }\n  column {\n    text(\"{@nome}:{@aberto}\")\n    toggle(::checked = @aberto)\n  }\n}",
        ),
        (
            "v/lista.gv",
            b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"Linha.gv\", as = Linha)\n  }\n  column {\n    each @itens as i (key = id) {\n      Linha(nome = @i.nome)\n    }\n  }\n}",
        ),
    ];

    #[test]
    fn com_key_o_estado_acompanha_o_item() {
        let mut g =
            GlacierUI::new().with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(LISTA)));
        g.define_data("itens", r#"[{"id":"a","nome":"A"},{"id":"b","nome":"B"}]"#);
        g.register_component("lista", "v/lista.gv").unwrap();
        let ver = |g: &mut GlacierUI| {
            let arvore = g.evaluated("lista").unwrap().clone();
            let (mut t, mut v) = (Vec::new(), Vec::new());
            anda(&arvore, &mut |n| match &n.kind {
                NodeType::Text { content, .. } => t.push(content.clone()),
                NodeType::Toggle { checked_var, .. } => v.push(checked_var.clone()),
                _ => {}
            });
            (t, v)
        };
        let (_, v) = ver(&mut g);
        // Abre o B.
        g.define_data(&v[1], "true");
        assert_eq!(ver(&mut g).0, vec!["A:false", "B:true"]);
        // Inverte a lista: o B continua aberto, agora em cima.
        g.define_data("itens", r#"[{"id":"b","nome":"B"},{"id":"a","nome":"A"}]"#);
        assert_eq!(ver(&mut g).0, vec!["B:true", "A:false"]);
    }

    /// `T? = null`: existe e não tem valor. O `??` cede, o script vê `nil`, e um `nil`
    /// escrito pelo script volta a ser nulo.
    #[test]
    fn estado_declarado_sem_valor() {
        static NULO: &[(&str, &[u8])] = &[
            (
                "v/Ficha.gv",
                b"type Pessoa = {\n  nome: string\n}\ncomponent {\n  props {\n    outra: Pessoa?\n    apelido: string?\n  }\n  state {\n    sel: Pessoa? = null\n    visto: string = \"\"\n  }\n  column {\n    text(@sel.nome ?? \"ninguem\")\n    text(@sel ? \"tem\" : \"falta\")\n    text(@sel is empty ? \"vazio\" : \"cheio\")\n    text(\"[@sel]\")\n    text(@outra ?? \"sem outra\")\n    text(@apelido ?? \"sem apelido\")\n    text(@visto)\n    button(\"a\", on_click = escolher())\n    button(\"b\", on_click = limpar())\n  }\n  script \"\"\"\n    function escolher()\n      ctx.visto = tostring(ctx.sel)\n      ctx.sel = { nome = \"Ana\" }\n    end\n    function limpar()\n      ctx.visto = ctx.sel.nome\n      ctx.sel = nil\n    end\n  \"\"\"\n}",
            ),
            (
                "v/tela.gv",
                b"screen(title = \"t\") {\n  resources {\n    link(rel = import, href = \"Ficha.gv\", as = Ficha)\n  }\n  Ficha\n}",
            ),
        ];
        let mut g =
            GlacierUI::new().with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(NULO)));
        g.register_component("tela", "v/tela.gv").unwrap();
        g.set_initial_screen("tela");
        let sem = [
            "ninguem",
            "falta",
            "vazio",
            "[]",
            "sem outra",
            "sem apelido",
        ];
        let (t, acoes, _) = estado(&mut g);
        assert_eq!(t[..6], sem, "{t:?}");

        let _ = g.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
        let (t, _, _) = estado(&mut g);
        assert_eq!(t[..3], ["Ana", "tem", "cheio"], "{t:?}");
        assert_eq!(t[6], "nil", "o script vê nil: {t:?}");

        let _ = g.dispatch(&EngineMessage::UiClick(acoes[1].clone()));
        let (t, _, _) = estado(&mut g);
        assert_eq!(t[..6], sem, "{t:?}");
        assert_eq!(t[6], "Ana");
        // Um turno que não toca nele não o ressuscita nem o apaga.
        let _ = g.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
        let (t, _, _) = estado(&mut g);
        assert_eq!(t[6], "nil", "{t:?}");
    }

    #[test]
    fn duas_instancias_nao_se_veem() {
        let mut g =
            GlacierUI::new().with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(ARQ)));
        g.register_component("tela", "v/tela.gv").unwrap();
        g.set_initial_screen("tela");
        let (t, acoes, vinculos) = estado(&mut g);
        assert_eq!(t, vec!["A:false:0", "B:false:0"], "{t:?}");
        // Cada instância tem a sua chave de vínculo e o seu dono de ação.
        assert_eq!(vinculos.len(), 2);
        assert_ne!(vinculos[0], vinculos[1], "{vinculos:?}");
        assert!(vinculos[0].starts_with("__estado."), "{vinculos:?}");
        assert!(acoes[0].contains("@@") && acoes[0] != acoes[1], "{acoes:?}");

        // O script da instância A: só ela muda, duas vezes seguidas.
        let _ = g.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
        let _ = g.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
        let _ = g.dispatch(&EngineMessage::UiClick(acoes[0].clone()));
        let (t, _, _) = estado(&mut g);
        assert_eq!(t, vec!["A:true:3", "B:false:0"], "{t:?}");
        // E nada vaza para o global.
        assert!(g.get_data("aberto").is_none(), "{:?}", g.get_data("aberto"));

        // O vínculo do widget grava na chave da instância B.
        g.define_data(&vinculos[1], "true");
        let (t, _, _) = estado(&mut g);
        assert_eq!(t, vec!["A:true:3", "B:true:0"], "{t:?}");
    }
}

#[cfg(test)]
mod testes_keyed {
    use super::*;

    static ARQ: &[(&str, &[u8])] = &[(
        "v/tela.gv",
        b"screen(title = \"t\") {\n  column {\n    text(\"topo\")\n    each @itens as i (key = id) {\n      text(\"{@i.nome}\")\n    }\n  }\n  column {\n    text(\"{@j.nome}\", each = @itens as j, key = id)\n  }\n}",
    )];

    #[test]
    fn item_de_each_com_key_leva_a_identidade() {
        let mut g =
            GlacierUI::new().with_asset_source(Arc::new(asset_source::EmbeddedAssets::new(ARQ)));
        g.define_data("itens", r#"[{"id":"a","nome":"A"},{"id":"b","nome":"B"}]"#);
        g.register_component("tela", "v/tela.gv").unwrap();
        let arvore = g.evaluated("tela").unwrap().clone();
        let mut achados = Vec::new();
        fn anda(n: &UiNode, out: &mut Vec<(String, Option<String>)>) {
            if let NodeType::Text { content, .. } = &n.kind {
                out.push((content.clone(), n.item_key().map(str::to_string)));
            }
            for c in &n.children {
                anda(c, out);
            }
        }
        anda(&arvore, &mut achados);
        let esperado: Vec<(String, Option<String>)> = vec![
            ("topo".into(), None),
            ("A".into(), Some("a".into())),
            ("B".into(), Some("b".into())),
            ("A".into(), Some("a".into())),
            ("B".into(), Some("b".into())),
        ];
        assert_eq!(achados, esperado);
    }
}

#[cfg(test)]
mod dialog_style_tests {
    use super::*;

    fn com_confirm() -> GlacierUI {
        let mut m = GlacierUI::new();
        m.show_dialog(dialogs::DialogSpec::confirm("Remover?", "sem volta"));
        m
    }

    #[test]
    fn a_tecla_escape_vira_a_mensagem_escape() {
        use iced::keyboard::{Event as Kbd, Key, Location, Modifiers, key};
        let tecla = iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(key::Named::Escape),
            modified_key: Key::Named(key::Named::Escape),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::default(),
            text: None,
            repeat: false,
        });
        let msg = menu_escape_from_event(
            tecla,
            iced::event::Status::Ignored,
            iced::window::Id::unique(),
        );
        assert!(matches!(msg, Some(EngineMessage::Escape)));
    }

    #[test]
    fn escape_cancela_o_dialogo_pelo_botao_neutro() {
        let mut m = com_confirm();
        assert!(matches!(
            m.alvo_do_escape(),
            EngineMessage::DialogButton(ref a) if a == "cancel"
        ));
        let _ = m.dispatch(&EngineMessage::Escape);
        assert!(m.dialog().is_none());
    }

    #[test]
    fn com_menu_sobre_o_dialogo_o_escape_fecha_so_o_menu() {
        let mut m = com_confirm();
        m.active_menu = Some(menu::ActiveMenuState {
            tree: std::sync::Arc::new(Vec::new()),
            anchor: iced::Point::ORIGIN,
            open_path: Vec::new(),
            style: menu::MenuStyle::from_palette(iced::Theme::Dark.extended_palette()),
            input_target: None,
        });
        let _ = m.dispatch(&EngineMessage::Escape);
        assert!(m.active_menu.is_none(), "o menu fechou");
        assert!(m.dialog().is_some(), "o diálogo ficou");
        let _ = m.dispatch(&EngineMessage::Escape);
        assert!(m.dialog().is_none(), "o segundo Escape desiste do diálogo");
    }

    fn tecla_voltar(repeat: bool, status: iced::event::Status) -> Option<EngineMessage> {
        use iced::keyboard::{Event as Kbd, Key, Location, Modifiers, key};
        let tecla = iced::Event::Keyboard(Kbd::KeyPressed {
            key: Key::Named(key::Named::BrowserBack),
            modified_key: Key::Named(key::Named::BrowserBack),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers: Modifiers::default(),
            text: None,
            repeat,
        });
        back_key_from_event(tecla, status, iced::window::Id::unique())
    }

    #[test]
    fn o_voltar_do_android_vira_system_back_uma_vez() {
        use iced::event::Status;
        assert!(matches!(
            tecla_voltar(false, Status::Ignored),
            Some(EngineMessage::SystemBack)
        ));
        assert!(tecla_voltar(true, Status::Ignored).is_none(), "segurar");
        assert!(
            tecla_voltar(false, Status::Captured).is_none(),
            "um popover já se fechou com ela"
        );
    }

    #[test]
    fn o_voltar_do_android_fecha_menu_e_dialogo_antes_da_tela() {
        let mut m = com_confirm();
        m.active_menu = Some(menu::ActiveMenuState {
            tree: std::sync::Arc::new(Vec::new()),
            anchor: iced::Point::ORIGIN,
            open_path: Vec::new(),
            style: menu::MenuStyle::from_palette(iced::Theme::Dark.extended_palette()),
            input_target: None,
        });
        let _ = m.dispatch(&EngineMessage::SystemBack);
        assert!(m.active_menu.is_none() && m.dialog().is_some());
        let _ = m.dispatch(&EngineMessage::SystemBack);
        assert!(m.dialog().is_none());
        assert!(m.take_minimize_requested().is_none(), "havia o que fechar");
    }

    fn tela_com(script: &str) -> GlacierUI {
        let mut m = GlacierUI::new();
        let comp = crate::luau::LuauComponent::from_source(script, "t.gv", "t").unwrap();
        m.components.insert("t".to_string(), Box::new(comp));
        m.current_screen = Some("t".to_string());
        m
    }

    #[test]
    fn on_back_diz_se_havia_o_que_fechar() {
        let mut m = tela_com(
            "function on_back() if ctx.painel == 'x' then ctx.painel = '' return true end \
             return false end",
        );
        m.context_data.insert("painel".into(), "x".into());
        assert!(m.volta().1, "fechou o painel");
        assert_eq!(m.context_data.get("painel").map(String::as_str), Some(""));
        assert!(!m.volta().1, "nada mais a fechar");
        // Os `on_back` de antes não devolviam nada: seguem contando como tratados.
        assert!(tela_com("function on_back() end").volta().1);
        assert!(!tela_com("function outra() end").volta().1, "sem gancho");
    }

    #[test]
    fn com_os_atalhos_desligados_o_voltar_nao_chama_a_tela() {
        let mut m = tela_com("function on_back() ctx.chamou = 'sim' end");
        m.back_shortcuts(false);
        assert!(!m.volta().1);
        assert!(m.context_data.get("chamou").is_none());
    }

    #[test]
    fn sem_botao_neutro_e_nao_dispensavel_o_escape_nao_fecha() {
        let mut m = GlacierUI::new();
        m.show_dialog(dialogs::DialogSpec::error("Falhou", "x"));
        let _ = m.dispatch(&EngineMessage::Escape);
        assert!(m.dialog().is_some());
    }

    fn motor(gss: &str) -> GlacierUI {
        let dir = std::env::temp_dir().join(format!("glacier_dialogo_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arquivo = dir.join(format!("d{}.gss", gss.len()));
        std::fs::write(&arquivo, gss).unwrap();
        let mut m = GlacierUI::new();
        m.load_stylesheet(arquivo.to_str().unwrap()).unwrap();
        m
    }

    #[test]
    fn sem_classes_o_dialogo_e_o_de_sempre() {
        let m = motor(".outra { padding: 2; }");
        let s = m.resolve_dialog_style();
        assert!(s.show_icon);
        assert_eq!(s.card_width, None);
        assert_eq!(s.title_size, 18.0);
        assert!(s.accept.hover.is_none());
    }

    #[test]
    fn as_classes_reservadas_desenham_o_dialogo() {
        let m = motor(
            r#"
            :root { --verde: #238636; }
            .dialog__backdrop { background: #0D1117CC; padding: 72 0; align_y: start; }
            .dialog { width: 460; padding: 20; spacing: 16; border_radius: 6;
                      border_color: #30363D; background: #161B22; }
            .dialog__icon { hidden: true; }
            .dialog__title { size: 18; bold: true; color: #E6EDF3; }
            .dialog__message { size: 13; color: #8B949E; }
            .dialog__button { padding: 8 15; border_radius: 5; size: 13; background: #21262D; }
            .dialog__button--accept { background: var(--verde); gradient: #2A9142 #1E7A30; }
            .dialog__button--accept:hover { background: #2A9142; }
            .dialog__button--destructive { background: #DA3633; }
            "#,
        );
        let s = m.resolve_dialog_style();
        assert!(!s.show_icon);
        assert_eq!(s.card_width, Some(460.0));
        assert_eq!(s.spacing, 16.0);
        assert_eq!(s.card_radius, 6.0);
        assert_eq!(s.align_y, iced::Alignment::Start);
        assert_eq!(s.backdrop_padding.top, 72.0);
        assert_eq!(s.message_size, 13.0);
        assert!(s.title_font.is_some(), "negrito vira fonte");
        assert!(matches!(s.accept.background, iced::Background::Gradient(_)));
        assert!(matches!(s.accept.hover, Some(iced::Background::Color(_))));
        assert_eq!(
            s.neutral.background,
            iced::Background::Color(crate::widget::parse_hex_color("#21262D").unwrap())
        );
        assert_eq!(
            s.destructive.background,
            iced::Background::Color(crate::widget::parse_hex_color("#DA3633").unwrap())
        );
        assert_eq!(s.neutral.radius, 5.0);
        assert_eq!(s.neutral.size, Some(13.0));
    }
}
