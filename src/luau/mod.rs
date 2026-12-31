//! Comportamento de componente escrito em **Luau**, interpretado em tempo de
//! execução — sem etapa de compilação.
//!
//! O bloco `script` de um template guarda **Luau** (5.4, via [`mlua`]):
//! [`LuauComponent`] o carrega do arquivo e executa as funções quando uma ação
//! chega — nada é compilado, então mudar a lógica não exige recompilar o app.
//!
//! # Combinando com um `Component` Rust
//!
//! `script` não exige abrir mão de um [`Component`] Rust: quando
//! `GlacierUI::register` encontra `script` no template de um componente
//! registrado normalmente (via `Box<dyn Component>`), [`LuauComponent::wrap`]
//! embrulha esse componente — por ação, a função Lua de mesmo nome vence se
//! existir; senão o hook Rust correspondente (`update`, `init`,
//! `on_form_submit`, `on_broadcast`) roda no lugar. `GlacierUI::register_component`
//! (só nome+caminho, sem `Box<dyn Component>`) continua 100%-script, como
//! sempre.
//!
//! # Acesso ao contexto
//!
//! Cada função Luau enxerga uma tabela global `ctx` espelhando o
//! [`Context`] do motor. Ler `ctx.contador` devolve o valor atual; atribuir
//! `ctx.contador = ...` grava de volta. O markup lê **texto**, mas o script lê o
//! **tipo** que gravou: `true`/`false` voltam `boolean` e um número volta `number`
//! (ver [`crate::ctx_types`]); o que veio do markup ou de um widget volta string, e
//! Luau coage strings numéricas em aritmética, então um contador é só:
//!
//! ```luau
//! function incrementar()
//!     ctx.contador = ctx.contador + 1
//! end
//! ```
//!
//! Depois que a função retorna, toda a tabela `ctx` é copiada de volta ao
//! contexto do motor, então os bindings `{contador}` da markup refletem a
//! mudança na próxima avaliação.
//!
//! Ações de `onChange` (inputs) chegam com o texto digitado: a função recebe
//! esse valor como primeiro argumento **e** na global `value`.
//!
//! ```luau
//! function definir_nome(v)
//!     ctx.nome = v          -- ou: ctx.nome = value
//! end
//! ```
//!
//! # Imports / módulos
//!
//! O `script` pode dividir a lógica em **bibliotecas** e importá-las com
//! `require`, mantendo cada peça encapsulada (um client de rede, utilitários,
//! etc.):
//!
//! ```luau
//! local http = require("net/http_client")   -- net/http_client.luau
//! local api  = http.new("https://api.exemplo")
//!
//! function carregar()
//!     local res = api:get("/dados")          -- o módulo pode usar fetch (async)
//!     if res.ok then ctx.dados = res.body end
//! end
//! ```
//!
//! `require("a.b")` procura `a/b.luau` (e `a/b/init.luau`) resolvido, na ordem:
//! diretório do template → `dir/lib` → cada caminho em `GLACIER_LUAU_PATH`
//! (separados por `:`). Módulos rodam no **mesmo** interpretador do componente,
//! então enxergam `fetch` e são carregados uma única vez (cacheados como no Luau
//! padrão). Ver `install_module_system`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use crate::asset_source::{AssetSource, DiskAssets};
use crate::component::{
    Component, Context, DialogOutcome, FetchResult, FullscreenRequest, MinimizeRequest,
    PendingFetch, PendingTimer, StreamCommand, StreamCommandKind, StreamEventKind, StreamKind,
    StreamRequest, Template,
};
use crate::ctx_types::{Tag, numero_para_texto, texto_para_numero};
use crate::error::{GlacierError, Result};
use crate::file_dialog::{FileDialogMode, FileDialogResult, FileDialogSpec, FileFilter};
use mlua::{
    Function, Lua, LuaSerdeExt, MultiValue, RegistryKey, Table, Thread, ThreadStatus, Value,
};

/// Prelúdio Lua injetado antes do `script` do usuário. Define `fetch` e,
/// para streams de vida longa, `sse` / `websocket` (ver [`LuauComponent::drive`]).
///
/// `fetch` **suspende** a corrotina até a resposta (aparência de `await`).
/// `sse`/`websocket` **não** suspendem: cedem um pedido de abertura, o motor
/// registra o stream e retoma na hora devolvendo um handle. A partir daí os
/// eventos chegam pelos callbacks de `opts` (`on_open`, `on_message`,
/// `on_error`, `on_close`), e o handle permite enviar/fechar:
///
/// ```luau
/// function init()
///     conn = websocket("wss://ex/ws", {
///         on_message = function(data) ctx.ultima = data end,
///     })
/// end
/// function enviar() conn:send(ctx.texto) end
/// ```
///
/// O callback é uma **função**, com tudo que isso implica: closure, upvalue,
/// um método de uma tabela. Um nome de função global também é aceito
/// (`on_message = "on_msg"`), como atalho — ver [`LuauComponent::handler_key`].
const PRELUDE: &str = include_str!("prelude.luau");

/// Runner de testes Luau (`glacier test`).
pub mod testing;

/// Um [`Component`] cujo comportamento vem de um bloco `script` em Luav.
///
/// O template XML é lido do disco; seu `script` é extraído e
/// carregado num interpretador Luau próprio. Cada ação (`on_click`, `onChange`,
/// `onSubmit`) roda como uma **corrotina**: chama a função Luau homônima, que
/// lê/escreve o contexto via a tabela global `ctx` e pode chamar `fetch` para
/// rede sem bloquear a UI.
/// Uma chave de `state { … }`: o nome, o default (texto) e o tipo.
#[derive(Debug, Clone)]
pub(crate) struct EstadoDecl {
    pub nome: String,
    pub default: String,
    pub tag: Option<Tag>,
}

/// Separa a instância do comando na identidade de ocupação de um ViewModel; um nome
/// de handler global nunca o contém.
const SEPARADOR_DE_COMANDO: char = '\u{1}';

fn identidade_de_comando(instancia: &str, comando: &str) -> String {
    format!("{instancia}{SEPARADOR_DE_COMANDO}{comando}")
}

pub struct LuauComponent {
    name: String,
    path: String,
    luau: Lua,
    /// Tabela `ctx` persistente (o mesmo objeto entre chamadas), espelhando o
    /// contexto do motor. Mantida fixa para que corrotinas suspensas que a
    /// referenciam continuem válidas ao serem retomadas.
    ctx_table: Table,
    /// As chaves JSON do `ctx` (ver [`JsonState`]): preguiçosas, para um handler que
    /// não toca numa lista grande não pagar para decodificá-la nem recodificá-la.
    json: Rc<RefCell<JsonState>>,
    /// Corrotinas suspensas num `fetch`, aguardando a resposta, por `id`.
    pending: RefCell<HashMap<u64, Thread>>,
    /// As corrotinas de handler suspensas (num `fetch`, num diálogo), com o nome
    /// do handler: enquanto uma delas vive, `__busy.<handler>` fica `true` no
    /// contexto — o botão ocupado automático (`app(busy_buttons = true)`).
    ocupados: RefCell<Vec<(Thread, String)>>,
    /// As chaves de `state { … }` do template deste componente (Frente 2).
    estado: RefCell<Vec<EstadoDecl>>,
    /// A instância de cada corrotina disparada por uma instância com estado: é
    /// o que liga o `ctx.<chave>` dela a `__estado.<inst>.<chave>` também depois
    /// de uma suspensão (`fetch`, `confirm`), quando a retomada não sabe mais
    /// quem disparou.
    instancias: RefCell<Vec<(Thread, String)>>,
    /// Os módulos de ViewModel já carregados NESTA VM, por arquivo. É a VM da tela
    /// (a mesma dos handlers) que carrega o `.vm.luau`, de propósito: um
    /// `require("../scripts/models/service_spec")` do ViewModel tem de devolver a
    /// MESMA tabela que o handler antigo exige, senão o estado dividido entre os dois
    /// passa a existir em duas cópias. Ver `docs/PLANO_VIEWMODEL.md`.
    vm_modulos: RefCell<HashMap<String, mlua::RegistryKey>>,
    /// O `after` pedido por uma corrotina de instância: o disparo herda a
    /// instância (e um `every`, que se reagenda por `after`, também).
    timer_instancia: RefCell<HashMap<u64, String>>,
    /// O mesmo para um stream (`sse`/`websocket`) aberto por uma instância: cada
    /// evento roda com o estado dela.
    stream_instancia: RefCell<HashMap<u64, String>>,
    /// Streams de vida longa abertos (`sse`/`websocket`), por `id`: os handlers
    /// Lua registrados (`on_message`, …) que o motor chama a cada evento.
    streams: RefCell<HashMap<u64, StreamRegistration>>,
    /// Temporizadores (`after`) agendados e ainda não disparados/cancelados,
    /// por `id`: o handler Lua a chamar quando o motor retomar via
    /// [`Component::resume_timer`].
    timers: RefCell<HashMap<u64, RegistryKey>>,
    /// Handlers `on_progress` de `fetch`es em andamento, por `id` do fetch.
    progress_handlers: RefCell<HashMap<u64, RegistryKey>>,
    /// Gerador de `id`, compartilhado por `fetch`es, streams e timers (ids
    /// únicos no componente).
    next_id: Cell<u64>,
    /// Tabela `__glacier_viewport` persistente (o mesmo objeto entre
    /// chamadas), atualizada em [`Self::sync_to_luau`] com o viewport atual do
    /// motor — é o que o `viewport()` do prelúdio lê.
    viewport_table: Table,
    /// Tabela `__glacier_media` persistente, atualizada em [`Self::sync_to_luau`]
    /// para `media.width`/`height`/`platform`/`is(...)` no prelúdio.
    media_table: Table,
    /// Componente Rust opcional que este `script` **complementa**: por
    /// ação, a função Lua de mesmo nome vence se existir; senão o hook
    /// correspondente de `inner` roda (ver [`Self::dispatch`]). `None` no
    /// caminho 100%-script (`from_file`/`from_source`, usado por
    /// `register_component` sem `Box<dyn Component>` nenhum); `Some` só via
    /// [`Self::wrap`], usado por `GlacierUI::register` quando o template de
    /// um `Component` Rust também carrega `script`. `RefCell` porque os
    /// hooks do `Component` pedem `&mut self`, mas `LuauComponent` só empresta
    /// `&self` (mesmo padrão de `pending`/`streams`/`timers`).
    inner: Option<RefCell<Box<dyn Component>>>,
}

/// Handlers Lua de um stream aberto, guardados como referências no registry do
/// interpretador (resolvidas na hora do evento). Um slot `None` = sem handler
/// para aquele evento.
struct StreamRegistration {
    on_open: Option<RegistryKey>,
    on_message: Option<RegistryKey>,
    on_error: Option<RegistryKey>,
    on_close: Option<RegistryKey>,
}

impl StreamRegistration {
    /// A referência do handler para um dado tipo de evento, se registrada.
    fn handler(&self, kind: StreamEventKind) -> Option<&RegistryKey> {
        match kind {
            StreamEventKind::Open => self.on_open.as_ref(),
            StreamEventKind::Message => self.on_message.as_ref(),
            StreamEventKind::Error => self.on_error.as_ref(),
            StreamEventKind::Closed => self.on_close.as_ref(),
        }
    }
}

impl LuauComponent {
    /// Cria um componente Luau a partir de um arquivo de template.
    ///
    /// O corpo Luau vem de uma de duas fontes:
    /// - **externo**: `script(src = "arquivo.luau")` (ou `from="..."`) carrega o
    ///   Luau de outro arquivo, resolvido relativo ao diretório do template;
    /// - **inline**: senão, o corpo do próprio bloco `script...`.
    ///
    /// O script é executado uma vez para definir as funções. Erros de I/O ou de
    /// sintaxe Luau viram [`GlacierError::Luau`], já anotados com o componente
    /// dono — quem chama daqui de fora recebe o mesmo tipo de erro que o resto da
    /// API, não uma `String` solta.
    ///
    /// (Por dentro, a construção segue trocando `String`: as mensagens vêm do
    /// mlua e já dizem arquivo e linha *do Luau*, que é a informação que importa.
    /// O tipo entra na fronteira pública, que é onde ele tem valor.)
    pub fn from_file(path: impl Into<String>, name: impl Into<String>) -> Result<Self> {
        Self::from_file_with(path, name, Arc::new(DiskAssets))
    }

    /// Como [`LuauComponent::from_file`], mas lendo o template, o `script(src)`
    /// externo e os módulos `require`d através de um [`AssetSource`] — o que
    /// permite um binário standalone com os scripts embutidos. A variante sem
    /// `assets` usa [`DiskAssets`].
    pub fn from_file_with(
        path: impl Into<String>,
        name: impl Into<String>,
        assets: Arc<dyn AssetSource>,
    ) -> Result<Self> {
        let path = path.into();
        let name = name.into();
        Self::from_file_inner(&path, &name, &assets).map_err(|message| GlacierError::Luau {
            component: name,
            message,
        })
    }

    /// Cria o componente de uma tela **inline** de um `app(...)`: `markup` é o
    /// bloco `script` cru (inline ou com `src`), e `path` é o arquivo do
    /// manifesto — âncora do `src` e do `require`, como o template é para uma
    /// tela em arquivo.
    pub(crate) fn from_markup_with(
        markup: &str,
        path: impl Into<String>,
        name: impl Into<String>,
        assets: Arc<dyn AssetSource>,
    ) -> Result<Self> {
        let path = path.into();
        let name = name.into();
        Self::from_content_inner(markup, &path, &name, &assets).map_err(|message| {
            GlacierError::Luau {
                component: name,
                message,
            }
        })
    }

    fn from_file_inner(
        path: &str,
        name: &str,
        assets: &Arc<dyn AssetSource>,
    ) -> std::result::Result<Self, String> {
        let content = crate::asset_source::read_markup(assets, path)
            .map_err(|e| format!("Falha ao ler template Luau em '{}': {}", path, e))?;
        Self::from_content_inner(&content, path, name, assets)
    }

    fn from_content_inner(
        content: &str,
        path: &str,
        name: &str,
        assets: &Arc<dyn AssetSource>,
    ) -> std::result::Result<Self, String> {
        crate::eval::script_lang_suportada(content)?;
        let (script, script_path) = resolve_script(content, path, assets.as_ref())?;
        // `require` de um `script(src)` EXTERNO resolve relativo ao diretório do
        // SCRIPT (permite separar `views/` de `views/scripts/` e ainda
        // `require("net/api")` a partir do script); inline, relativo ao template.
        let module_base = script_path.unwrap_or_else(|| PathBuf::from(path));
        Self::build(
            &script,
            path.to_string(),
            name.to_string(),
            &module_base,
            assets.clone(),
        )
    }

    /// Cria um componente Luau a partir do código-fonte já extraído, associando-o
    /// a um `path` de template (para o motor renderizar a UI e manter hot-reload).
    /// Resolve `require` relativo ao diretório do próprio `path`.
    pub fn from_source(
        script: &str,
        path: impl Into<String>,
        name: impl Into<String>,
    ) -> Result<Self> {
        Self::from_source_with(script, path, name, Arc::new(DiskAssets))
    }

    /// Como [`LuauComponent::from_source`], mas resolvendo `require` através de
    /// um [`AssetSource`] (módulos embutidos). A variante sem `assets` usa
    /// [`DiskAssets`].
    pub fn from_source_with(
        script: &str,
        path: impl Into<String>,
        name: impl Into<String>,
        assets: Arc<dyn AssetSource>,
    ) -> Result<Self> {
        let path = path.into();
        let name = name.into();
        let base = PathBuf::from(&path);
        Self::build(script, path, name.clone(), &base, assets).map_err(|message| {
            GlacierError::Luau {
                component: name,
                message,
            }
        })
    }

    /// Núcleo compartilhado: `module_base` é o arquivo cujo diretório ancora a
    /// resolução de `require` (o script externo, ou o template para inline).
    fn build(
        script: &str,
        path: String,
        name: String,
        module_base: &Path,
        assets: Arc<dyn AssetSource>,
    ) -> std::result::Result<Self, String> {
        crate::perf::fase(crate::perf::Fase::Luau, || {
            Self::build_with(script, path, name, module_base, assets, None)
        })
    }

    /// [`Self::build`] com um gancho `pre` que roda na VM depois de TODOS os
    /// globais do motor e antes do script — é por onde o runner de testes
    /// (`glacier test`, ver [`testing`]) instala `test`/`expect`/`component`.
    #[allow(clippy::type_complexity)]
    fn build_with(
        script: &str,
        path: String,
        name: String,
        module_base: &Path,
        assets: Arc<dyn AssetSource>,
        pre: Option<&dyn Fn(&Lua) -> mlua::Result<()>>,
    ) -> std::result::Result<Self, String> {
        let luau = Lua::new();
        crate::perf::registra_vm(&name, &luau);
        // As tabelas de viewport/media têm de existir ANTES do prelúdio: ele as
        // indexa em afirmação de topo (`__glacier_media.is = function…`,
        // `media = __glacier_media`), não dentro de corpo de função. É a
        // exceção à regra de que o prelúdio só lê global do motor por dentro de
        // função (`viewport()`, linha 519) porque ele é carregado primeiro.
        // Populadas a cada execução em `sync_to_luau`.
        let viewport_table = luau
            .create_table()
            .map_err(|e| format!("Erro ao criar tabela de viewport: {}", e))?;
        viewport_table.set("width", 0.0).ok();
        viewport_table.set("height", 0.0).ok();
        luau.globals()
            .set("__glacier_viewport", &viewport_table)
            .map_err(|e| format!("Erro ao registrar __glacier_viewport: {}", e))?;
        let media_table = luau
            .create_table()
            .map_err(|e| format!("Erro ao criar tabela de media: {}", e))?;
        media_table.set("width", 0.0).ok();
        media_table.set("height", 0.0).ok();
        media_table
            .set("platform", crate::eval::current_platform())
            .ok();
        let breakpoints = luau
            .create_table()
            .map_err(|e| format!("Erro ao criar breakpoints de media: {}", e))?;
        media_table.set("breakpoints", breakpoints).ok();
        luau.globals()
            .set("__glacier_media", &media_table)
            .map_err(|e| format!("Erro ao registrar __glacier_media: {}", e))?;
        luau.load(PRELUDE)
            .set_name("<glacier prelude>")
            .exec()
            .map_err(|e| format!("Erro ao carregar prelúdio Luau: {}", e))?;
        // Habilita `require(...)` resolvendo módulos relativo ao script/template.
        install_module_system(&luau, module_roots(module_base), assets)
            .map_err(|e| format!("Erro ao instalar sistema de módulos Luau: {}", e))?;
        // Expõe o global `json` (encode/decode) para o script e seus módulos —
        // essencial para consumir/produzir os payloads JSON das APIs via `fetch`.
        install_json(&luau).map_err(|e| format!("Erro ao instalar `json` Luau: {}", e))?;
        // Expõe o global `storage` (persistência local em JSON, análoga a
        // `localStorage`), num arquivo próprio deste componente.
        install_storage(
            &luau,
            storage_path(module_base, &name, STORAGE_ROOT.get().map(|p| p.as_path())),
        )
        .map_err(|e| format!("Erro ao instalar `storage` Luau: {}", e))?;
        // `audio`: o controle de `audio` pelo script (ver `crate::audio`).
        install_audio(&luau).map_err(|e| format!("Erro ao instalar `audio` Luau: {}", e))?;
        // `video`: o mesmo, de um `video` (ver `crate::video`).
        install_video(&luau).map_err(|e| format!("Erro ao instalar `video` Luau: {}", e))?;
        // `i18n`: as funções cruas que o prelúdio embrulha (`i18n.t`, `i18n.load`…).
        install_i18n(&luau).map_err(|e| format!("Erro ao instalar `i18n` Luau: {}", e))?;
        // `abort_controller()` e `clear_cookies()`: o cancelamento e o jar do `fetch`.
        install_rede(&luau).map_err(|e| format!("Erro ao instalar a rede Luau: {}", e))?;
        // Expõe o global `write_file(path, conteúdo)` (escrita de arquivo local).
        // A leitura correspondente é `fetch("file://…")` (ver `net::perform`).
        install_write_file(&luau)
            .map_err(|e| format!("Erro ao instalar `write_file` Luau: {}", e))?;
        // Expõe `save_download(nome, conteúdo)`: grava na pasta Downloads do SO.
        install_save_download(&luau)
            .map_err(|e| format!("Erro ao instalar `save_download` Luau: {}", e))?;
        // Expõe o global `zip_dir(origem, destino)` (compactar um diretório).
        install_zip_dir(&luau).map_err(|e| format!("Erro ao instalar `zip_dir` Luau: {}", e))?;
        // Expõe `zip_write(destino, entradas)` e `zip_read(origem)` (zip de texto).
        install_zip_text(&luau)
            .map_err(|e| format!("Erro ao instalar `zip_write`/`zip_read` Luau: {}", e))?;
        // Extensões da camada Lua registradas pelo app hospedeiro — funções
        // Rust visíveis no `script` (ver [`register_lua_extension`]). Depois
        // dos globais do motor, antes do script do usuário, para o corpo de
        // topo já poder usá-las.
        install_app_extensions(&luau)
            .map_err(|e| format!("Erro ao instalar extensão Lua do app: {}", e))?;
        // A tabela `ctx` precisa existir ANTES de rodar o script do usuário: o
        // corpo de topo pode referenciá-la (ex.: `Console.new(ctx)`). Ela é o
        // mesmo objeto entre chamadas (só limpa/repopulada em `sync_to_luau`),
        // então uma referência capturada aqui no load continua válida.
        let ctx_table = luau
            .create_table()
            .map_err(|e| format!("Erro ao criar tabela ctx: {}", e))?;
        luau.globals()
            .set("ctx", &ctx_table)
            .map_err(|e| format!("Erro ao registrar ctx: {}", e))?;
        let json = Rc::new(RefCell::new(JsonState::default()));
        instalar_ctx_preguicoso(&luau, &ctx_table, &json)
            .map_err(|e| format!("Erro ao instalar o ctx preguiçoso: {}", e))?;
        if let Some(pre) = pre {
            pre(&luau).map_err(|e| format!("Erro ao instalar o ambiente de testes: {}", e))?;
        }
        crate::perf::fase(crate::perf::Fase::Scripts, || {
            luau.load(script)
                .set_name(format!("<script:{name}>"))
                .exec()
        })
        .map_err(|e| format!("Erro ao carregar script Luau de '{}': {}", name, e))?;
        Ok(Self {
            name,
            path,
            luau,
            ctx_table,
            json,
            pending: RefCell::new(HashMap::default()),
            ocupados: RefCell::new(Vec::new()),
            estado: RefCell::new(Vec::new()),
            instancias: RefCell::new(Vec::new()),
            vm_modulos: RefCell::new(HashMap::default()),
            timer_instancia: RefCell::new(HashMap::default()),
            stream_instancia: RefCell::new(HashMap::default()),
            streams: RefCell::new(HashMap::default()),
            timers: RefCell::new(HashMap::default()),
            progress_handlers: RefCell::new(HashMap::default()),
            next_id: Cell::new(1),
            viewport_table,
            media_table,
            inner: None,
        })
    }

    /// Como [`Self::from_file_with`], mas embrulhando um `Component` Rust já
    /// pronto (`inner`) em vez de deixá-lo 100%-script: o `script` do
    /// template de `inner` vira uma camada por-ação sobre seus hooks (Lua
    /// primeiro, `inner` como fallback — ver [`Self::dispatch`]). Usado por
    /// `GlacierUI::register_one` quando `luau::has_script` encontra
    /// `script` num componente `Template::File` registrado via
    /// `GlacierUI::register`.
    pub(crate) fn wrap(
        name: &str,
        path: &str,
        inner: Box<dyn Component>,
        assets: Arc<dyn AssetSource>,
    ) -> Result<Self> {
        let mut built =
            Self::from_file_inner(path, name, &assets).map_err(|message| GlacierError::Luau {
                component: name.to_string(),
                message,
            })?;
        built.inner = Some(RefCell::new(inner));
        Ok(built)
    }

    /// Espelha o contexto do motor na tabela Luau `ctx`: limpa a tabela e a
    /// repopula com o estado atual, para que ela reflita o contexto *exatamente*
    /// no início da execução. É o que permite ao `sync_from_luau` detectar o que
    /// o Luau removeu (`ctx.x = nil`). A tabela é limpa in-place (mesmo objeto),
    /// preservando referências de corrotinas suspensas.
    fn sync_to_luau(&self, ctx: &Context) -> mlua::Result<()> {
        self.ctx_table.clear()?;
        let mut json = self.json.borrow_mut();
        // Só as chaves que ainda são JSON tipado (e existem) ficam no espelho.
        json.chaves
            .retain(|k, _| ctx.tag_of(k) == Some(Tag::Json) && ctx.data.contains_key(k));
        json.em_texto.retain(|k| ctx.data.contains_key(k));
        for k in ctx.data.keys() {
            if json.em_texto.contains(k) {
                self.ctx_table
                    .raw_set(k.as_str(), ctx.data.get(k).map_or("", String::as_str))?;
                continue;
            }
            // Uma chave JSON não passa pelo texto dela: ver o ramo `Tag::Json`.
            let v = match ctx.tag_of(k) {
                Some(Tag::Json) => "",
                _ => ctx.data.get(k).map_or("", String::as_str),
            };
            // Uma chave que um script gravou com tipo volta com esse tipo —
            // desde que o texto ainda seja o que a tag gravou (ver `ctx_types`).
            match ctx.tag_of(k) {
                Some(Tag::Bool) => self.ctx_table.raw_set(k.as_str(), v == "true")?,
                Some(Tag::Number) => match texto_para_numero(v) {
                    Some(n) => self.ctx_table.raw_set(k.as_str(), n)?,
                    None => self.ctx_table.raw_set(k.as_str(), v)?,
                },
                // Não vai para a tabela agora: o primeiro acesso do script a
                // `ctx.chave` a materializa (ver `instalar_ctx_preguicoso`).
                // Quem diz se mudou desde o turno anterior é a versão da chave: no
                // caso comum — o handler é de outra coisa — não há cópia nenhuma.
                Some(Tag::Json) => {
                    let versao = ctx.data.versao(k).unwrap_or_default();
                    match json.chaves.get_mut(k) {
                        Some(e) => {
                            if e.versao != versao {
                                e.versao = versao;
                                e.tabela = None;
                                e.fonte = FonteJson::Solta;
                            }
                            e.pendente = true;
                            if e.tabela.is_none() && matches!(e.fonte, FonteJson::Solta) {
                                e.fonte = FonteJson::de(ctx.data, k);
                            }
                        }
                        None => {
                            json.chaves.insert(
                                k.clone(),
                                EntradaJson {
                                    versao,
                                    fonte: FonteJson::de(ctx.data, k),
                                    tabela: None,
                                    pendente: true,
                                },
                            );
                        }
                    }
                }
                None => self.ctx_table.raw_set(k.as_str(), v)?,
            }
        }
        self.viewport_table.set("width", ctx.viewport.0)?;
        self.viewport_table.set("height", ctx.viewport.1)?;
        if let Some(m) = crate::eval::media_atual() {
            self.media_table.set("width", m.width)?;
            self.media_table.set("height", m.height)?;
            self.media_table
                .set("platform", crate::eval::current_platform())?;
            let bps = self.media_table.get::<mlua::Table>("breakpoints")?;
            bps.clear()?;
            for (i, b) in m.breakpoints.iter().enumerate() {
                let bp = self.luau.create_table()?;
                bp.set("name", b.name.as_str())?;
                bp.set("min", b.min)?;
                if let Some(max) = b.max {
                    bp.set("max", max)?;
                }
                bps.raw_set(i + 1, bp)?;
            }
        }
        Ok(())
    }

    /// Copia a tabela `ctx` de volta ao contexto do motor, tratando-a como a
    /// fonte da verdade: chaves com valor string-izável são gravadas (novas
    /// incluídas); chaves que o Luau apagou (`ctx.x = nil`) são **removidas** do
    /// contexto — como a tabela começou espelhando o contexto (ver
    /// [`Self::sync_to_luau`]), toda chave do contexto ausente aqui foi
    /// deliberadamente removida pelo script. `nil`/tabelas/funções não são
    /// gravados.
    fn sync_from_luau(&self, ctx: &mut Context) -> mlua::Result<()> {
        let mut present = std::collections::HashSet::new();
        for pair in self.ctx_table.pairs::<String, Value>() {
            let (k, val) = pair?;
            present.insert(k.clone());
            // Uma tabela vai e volta como valor, sem virar texto: grava só se difere do que
            // o contexto guarda.
            if let Value::Table(t) = &val
                && let Some(novo) = table_to_value(&self.luau, t)
            {
                let igual = ctx.tag_of(&k) == Some(Tag::Json)
                    && ctx.data.container(&k).is_some_and(|v| **v == novo);
                if !igual {
                    ctx.data.insert_json(k.clone(), novo);
                }
                let versao = ctx.data.versao(&k).unwrap_or_default();
                self.json.borrow_mut().chaves.insert(
                    k,
                    EntradaJson {
                        versao,
                        fonte: FonteJson::Solta,
                        tabela: Some(t.clone()),
                        pendente: false,
                    },
                );
                continue;
            }
            match luau_value_to_ctx(&self.luau, &val) {
                Some((s, mut tag)) => {
                    if tag.is_none() && self.json.borrow().em_texto.contains(&k) {
                        tag = Some(Tag::Json);
                    }
                    // Um número que não mudou mantém o texto que o widget escreveu
                    // (`0.50` de um slider, `5.00` de um spinbox): re-serializar
                    // o `0.5` que o script devolveu mudaria o que o markup exibe.
                    let mesmo_numero = tag == Some(Tag::Number)
                        && ctx.tag_of(&k) == Some(Tag::Number)
                        && ctx.data.get(&k).and_then(|c| texto_para_numero(c))
                            == texto_para_numero(&s);
                    // Sem mudança (texto e tipo iguais) não há o que gravar.
                    if !mesmo_numero && (ctx.data.get(&k) != Some(&s) || ctx.tag_of(&k) != tag) {
                        ctx.set_tagged(&k, s, tag);
                    }
                }
                // `nil` é remoção deliberada (tratada abaixo via `present`);
                // qualquer outro tipo que não virou string é descartado, mas
                // avisado — ao contrário do silêncio total de antes.
                None if !matches!(val, Value::Nil) => eprintln!(
                    "[glacier-ui] aviso: <script> Lua '{}' descartou ctx.{} ao sincronizar \
                     (valor do tipo '{}' não é serializável — funções/threads/userdata, NaN e \
                     inf não podem ir para o contexto; tabelas com esses tipos dentro \
                     também falham)",
                    self.name,
                    k,
                    val.type_name()
                ),
                None => {}
            }
        }
        // Chaves que existiam no contexto mas não estão mais na tabela (o Luau as
        // setou para nil) são removidas. Uma chave JSON que o script não tocou
        // neste turno (ainda pendente) não está na tabela, mas também não foi
        // apagada: continua como estava.
        let mut json = self.json.borrow_mut();
        // O valor é solto no fim do turno: quem o segurasse obrigaria a próxima escrita
        // num item (`insert_no_caminho`) a copiar a lista inteira.
        for e in json.chaves.values_mut() {
            if matches!(e.fonte, FonteJson::Valor(_)) {
                e.fonte = FonteJson::Solta;
            }
        }
        let removed: Vec<String> = ctx
            .data
            .keys()
            .filter(|k| !present.contains(*k) && !json.chaves.get(*k).is_some_and(|e| e.pendente))
            .cloned()
            .collect();
        drop(json);
        for k in removed {
            ctx.data.remove(&k);
        }
        Ok(())
    }

    /// Roda `func` em Lua se existir função global correspondente; senão roda
    /// `fallback` contra o `inner` (Rust) embrulhado — se houver — ou, num
    /// componente 100%-script (`inner` ausente), aplica o binding legado
    /// `ctx[func] = value` (mesmo comportamento de sempre para um
    /// `formControl` sem handler próprio). É o ponto único onde a
    /// precedência "Lua por ação, Rust como fallback" (ver [`Self::wrap`])
    /// é aplicada.
    fn dispatch(
        &self,
        func: &str,
        value: Option<&str>,
        ctx: &mut Context,
        fallback: impl FnOnce(&mut dyn Component, &mut Context),
    ) {
        match self.run_inner(func, value, ctx) {
            Ok(true) => {}
            Ok(false) => match &self.inner {
                Some(inner) => fallback(&mut **inner.borrow_mut(), ctx),
                None => {
                    if let Some(v) = value {
                        ctx.set_input(func, v);
                    }
                }
            },
            Err(e) => self.report_error(func, e, ctx),
        }
    }

    /// [`Self::dispatch`] sem fallback Rust — para os testes deste módulo,
    /// que rodam `LuauComponent` diretamente (sempre `inner = None`, então o
    /// fallback nunca dispararia mesmo com um).
    #[cfg(test)]
    fn run(&self, func: &str, value: Option<&str>, ctx: &mut Context) {
        self.dispatch(func, value, ctx, |_, _| {});
    }

    /// Relata um erro de execução do script: sempre loga em `stderr` (o
    /// equivalente ao console do DevTools) e, além disso —
    ///
    /// - se o script define um `on_error(msg)` global, chama-o como
    ///   corrotina (pode, ele mesmo, mostrar um `toast`/abrir um `confirm`);
    /// - senão, promove automaticamente a mensagem a um toast de erro, para
    ///   que o usuário final veja *algo* em vez de "o botão não faz nada".
    ///
    /// Nunca propaga: se o próprio `on_error` falhar, só loga (evita loop).
    fn report_error(&self, where_: &str, err: impl std::fmt::Display, ctx: &mut Context) {
        let msg = format!(
            "[glacier-ui] erro em script Lua '{}::{}': {}",
            self.name, where_, err
        );
        eprintln!("{msg}");
        match self.luau.globals().get::<Function>("on_error") {
            Ok(f) => {
                if let Ok(thread) = self.luau.create_thread(f) {
                    let arg = match self.luau.create_string(&msg) {
                        Ok(s) => Value::String(s),
                        Err(_) => Value::Nil,
                    };
                    if let Err(e2) = self.drive(thread, MultiValue::from_iter([arg]), ctx) {
                        eprintln!(
                            "[glacier-ui] erro dentro do próprio on_error de '{}': {}",
                            self.name, e2
                        );
                    }
                }
            }
            Err(_) => {
                ctx.show_toast(crate::toasts::ToastSpec::error(msg).with_title("Erro de script"));
            }
        }
    }

    /// Devolve `Ok(true)` se uma função Lua correspondente rodou, `Ok(false)`
    /// se nenhuma foi encontrada (aí quem chama decide o fallback — ver
    /// [`Self::dispatch`]).
    fn run_inner(&self, func: &str, value: Option<&str>, ctx: &mut Context) -> mlua::Result<bool> {
        crate::perf::fase(crate::perf::Fase::Scripts, || {
            self.roda_acao(func, value, ctx)
        })
    }

    fn roda_acao(&self, func: &str, value: Option<&str>, ctx: &mut Context) -> mlua::Result<bool> {
        // Guarda de reentrada (Frente 4 do `TODO.md`): com `busy_buttons` ligado,
        // a ação cujo handler está suspenso não roda de novo — o segundo clique é
        // **descartado**, não só desenhado como desabilitado. `busy = false` num
        // nó libera a ação dele, e `nome:sufixo` (por linha, por campo) fica de
        // fora: são ações diferentes sharing o mesmo nome de função.
        // Um comando de ViewModel é identificado por instância + comando: duas linhas
        // com o mesmo comando não se travam.
        let identidade = match &ctx.vm {
            Some(c) if c.declaracao.e_comando(crate::eval::nome_do_handler(func)) => {
                identidade_de_comando(&c.instancia, crate::eval::nome_do_handler(func))
            }
            _ => crate::eval::nome_do_handler(func).to_string(),
        };
        if crate::eval::busy_buttons() && self.reentrada_proibida(func, &identidade) {
            return Ok(true);
        }
        self.sync_to_luau(ctx)?;
        // O valor do evento chega com o tipo do widget: `ctx.ligado = value` de um
        // `toggle` grava um booleano (o texto "false" seria verdadeiro).
        let value = match value {
            Some(v) => Some(self.valor_do_evento(v, ctx.input_hint)?),
            None => None,
        };
        self.luau.globals().set("value", value.clone())?;

        // Resolve a ação para uma função global. Primeiro tenta o nome exato;
        // se não houver e a ação for `nome:sufixo`, cai para `nome(sufixo, value)`
        // — a convenção que templates parametrizados usam para ações por-linha
        // (`open_service:<id>`, `field:<chave>`, `proj_tab:<aba>`), espelhando o
        // que um componente Rust faria fatiando a própria string. Sem nenhum
        // match, devolve `Ok(false)` — o fallback (`inner` Rust, ou o binding
        // legado sem `inner`) é decidido por [`Self::dispatch`].
        let globals = self.luau.globals();
        // Comando de ViewModel: a ação veio de um componente com `viewmodel` e o nome
        // é um comando dele → roda o comando, não o handler global. A checagem do nome
        // é dentro porque `route_to_owner` já aceita prefixo de componente sem script:
        // um nome que NÃO é comando tem de cair no handler da tela, como caía antes.
        if let Some(chamada) = ctx.vm.clone() {
            // `produtos.reload()`: só deixa o pedido; a passada depois deste turno dispara.
            if let Some(consulta) = chamada.declaracao.recarga(func) {
                globals
                    .get::<Function>("__glacier_recarrega")?
                    .call::<()>((chamada.instancia.as_str(), consulta))?;
                self.sync_from_luau(ctx)?;
                return Ok(true);
            }
            let nome = crate::eval::nome_do_handler(func);
            if chamada.declaracao.e_comando(nome) {
                let mut itens: Vec<Value> = Vec::new();
                if let Some((_, args)) = acao_com_argumentos(func) {
                    for a in &args {
                        itens.push(self.luau.to_value(a)?);
                    }
                }
                if self.roda_comando_vm(&chamada, nome, itens, value.clone(), ctx)? {
                    return Ok(true);
                }
            }
        }
        // `nome([…])` — a ação com argumentos do `.gv` (`salvar(@id, true)`): o
        // array JSON vira os argumentos, separados e com o tipo do JSON, antes do
        // `value` de um on_change. Testado antes do `nome:sufixo`, porque um texto
        // dentro do JSON pode ter `:`.
        if let Some((nome, args)) = acao_com_argumentos(func)
            && let Ok(f) = globals.get::<Function>(nome)
        {
            let thread = self.luau.create_thread(f)?;
            self.prende_instancia(&thread, ctx);
            let mut items: Vec<Value> = Vec::with_capacity(args.len() + 1);
            for a in &args {
                items.push(self.luau.to_value(a)?);
            }
            if let Some(v) = &value {
                items.push(v.clone());
            }
            self.roda_ocupando(thread, MultiValue::from_iter(items), nome, ctx)?;
            return Ok(true);
        }
        let (f, lead) = match globals.get::<Function>(func) {
            Ok(f) => (f, None),
            Err(_) => match func.split_once(':') {
                Some((name, suffix)) => match globals.get::<Function>(name) {
                    Ok(f) => (f, Some(suffix.to_string())),
                    Err(_) => return Ok(false),
                },
                None => return Ok(false),
            },
        };

        let thread = self.luau.create_thread(f)?;
        self.prende_instancia(&thread, ctx);
        // Args na ordem: [sufixo?, value?]. Para `nome:sufixo` o sufixo vem
        // primeiro; o `value` de um onChange/onToggle segue (permite
        // `field(chave, texto)`). Sem sufixo, só o `value` (comportamento antigo).
        let mut items: Vec<Value> = Vec::new();
        if let Some(s) = &lead {
            items.push(Value::String(self.luau.create_string(s)?));
        }
        if let Some(v) = value {
            items.push(v);
        }
        let args = MultiValue::from_iter(items);
        self.roda_ocupando(thread, args, crate::eval::nome_do_handler(func), ctx)?;
        Ok(true)
    }

    /// O valor de um evento de widget como o script o recebe: `boolean` de um
    /// `checkbox`/`toggle`, `number` de um `slider`/`rating`/`spinbox`, string do
    /// resto.
    fn valor_do_evento(&self, v: &str, hint: Option<Tag>) -> mlua::Result<Value> {
        Ok(match hint {
            Some(Tag::Bool) if matches!(v, "true" | "false") => Value::Boolean(v == "true"),
            Some(Tag::Number) => match texto_para_numero(v) {
                Some(n) => Value::Number(n),
                None => Value::String(self.luau.create_string(v)?),
            },
            _ => Value::String(self.luau.create_string(v)?),
        })
    }

    /// A guarda de reentrada do `run_inner`: a mesma ação clicada duas vezes, com
    /// a corrotina da primeira ainda suspensa. A identidade é a corrotina — como
    /// no `busy.luau` do rustploy, uma ação chamada de dentro de outra segura as
    /// duas chaves, e o toast de uma não libera a outra.
    fn reentrada_proibida(&self, func: &str, identidade: &str) -> bool {
        let a = func.rsplit_once("::").map_or(func, |(_, h)| h);
        if a.contains(':') {
            return false;
        }
        let nome = crate::eval::nome_do_handler(func);
        if nome.is_empty() || crate::eval::acao_livre_para_reentrada(nome) {
            return false;
        }
        self.ocupados
            .borrow()
            .iter()
            .any(|(t, n)| n == identidade && t.status() == ThreadStatus::Resumable)
    }

    /// O pedido `busy.release()` do script: libera o handler **desta** corrotina,
    /// sem esperar ela terminar (o `toast` do rustploy era o sinal de "a resposta
    /// chegou"; aqui o sinal é explícito).
    fn solta_ocupado_de(&self, thread: &Thread, ctx: &mut Context) {
        let id = thread.state();
        let liberados: Vec<String> = {
            let mut ocupados = self.ocupados.borrow_mut();
            if !ocupados.iter().any(|(t, _)| t.state() == id) {
                return;
            }
            let mut nomes = Vec::new();
            ocupados.retain(|(t, nome)| {
                if t.state() == id {
                    nomes.push(nome.clone());
                    false
                } else {
                    true
                }
            });
            nomes
        };
        let livres: Vec<String> = {
            let ainda = self.ocupados.borrow();
            liberados
                .into_iter()
                .filter(|nome| !ainda.iter().any(|(_, n)| n == nome))
                .collect()
        };
        for nome in livres {
            self.grava_ocupado(ctx, &nome, false);
        }
    }

    /// Roda a corrotina de um handler com ela **já registrada** como dona de
    /// `nome`: um `toast`/`busy.release()` antes da primeira suspensão tem o que
    /// liberar (antes, o registro vinha depois do primeiro `drive`, e a liberação
    /// precoce não achava nada — o botão ficava preso até o fim da corrotina).
    ///
    /// Se ela ficou suspensa (um `fetch`, a resposta de um diálogo) e ninguém a
    /// liberou no caminho, o handler está **ocupado** até ela terminar:
    /// `__busy.<handler> = true`. Se terminou de uma vez, sai do registro sem
    /// tocar no contexto.
    fn roda_ocupando(
        &self,
        thread: Thread,
        args: MultiValue,
        nome: &str,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        if nome.is_empty() {
            return self.drive(thread, args, ctx);
        }
        self.ocupados
            .borrow_mut()
            .push((thread.clone(), nome.to_string()));
        let r = self.drive(thread.clone(), args, ctx);
        let id = thread.state();
        let ainda = self.ocupados.borrow().iter().any(|(t, _)| t.state() == id);
        if ainda {
            if thread.status() == ThreadStatus::Resumable {
                self.grava_ocupado(ctx, nome, true);
            } else {
                self.ocupados.borrow_mut().retain(|(t, _)| t.state() != id);
            }
        }
        r
    }

    /// `__busy.<nome>` no contexto **e** no espelho `ctx` do Luau: só no contexto,
    /// o próximo `sync_from_luau` da mesma corrotina devolvia o valor antigo da
    /// tabela e desfazia a liberação. Um `false` só é escrito sobre um `true` — um
    /// handler que nunca ficou ocupado não ganha chave nenhuma.
    fn grava_ocupado(&self, ctx: &mut Context, nome: &str, valor: bool) {
        if let Some((instancia, comando)) = nome.split_once(SEPARADOR_DE_COMANDO) {
            self.grava_comando_ocupado(ctx, instancia, comando, valor);
            return;
        }
        let chave = format!("{}{nome}", crate::eval::BUSY_PREFIX);
        if !valor && ctx.data.get(&chave).map(String::as_str) != Some("true") {
            return;
        }
        // Bool tipado (Frente 1): o template lê `spinner(if = @__busy.salvar)`,
        // sem `== "true"` e sem a regra textual de verdade.
        ctx.set_bool(&chave, valor);
        let _ = self.ctx_table.raw_set(chave.as_str(), valor);
    }

    /// `@busy.<comando>` de uma instância de ViewModel: um campo do objeto em
    /// `__estado.<inst>.busy`, nos dois lados do espelho.
    fn grava_comando_ocupado(
        &self,
        ctx: &mut Context,
        instancia: &str,
        comando: &str,
        valor: bool,
    ) {
        let chave = format!("{}{instancia}.busy", crate::gv::PREFIXO_ESTADO);
        let mut objeto = ctx
            .data
            .get(&chave)
            .and_then(|t| {
                serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(t).ok()
            })
            .unwrap_or_default();
        if valor {
            objeto.insert(comando.to_string(), serde_json::Value::Bool(true));
        } else if objeto.remove(comando).is_none() {
            return;
        }
        let texto = serde_json::Value::Object(objeto).to_string();
        if let Ok(valor) = self.luau.create_string(&texto) {
            let _ = self.ctx_table.set(chave.as_str(), valor);
        }
        ctx.data.insert(chave, texto);
    }

    /// A cada retomada: as corrotinas registradas que terminaram saem da lista,
    /// e o handler que ficou sem nenhuma volta a `__busy.<handler> = false`.
    fn solta_ocupados(&self, ctx: &mut Context) {
        let livres: Vec<String> = {
            let mut ocupados = self.ocupados.borrow_mut();
            if ocupados.is_empty() {
                return;
            }
            let mut terminados = Vec::new();
            ocupados.retain(|(t, nome)| {
                let vivo = t.status() == ThreadStatus::Resumable;
                if !vivo {
                    terminados.push(nome.clone());
                }
                vivo
            });
            terminados.retain(|nome| !ocupados.iter().any(|(_, n)| n == nome));
            terminados
        };
        for nome in livres {
            self.grava_ocupado(ctx, &nome, false);
        }
    }

    /// Roda um trecho Luau **dentro da VM deste componente**, com o mesmo `ctx`,
    /// os mesmos globais e os mesmos módulos (`require`) que os handlers
    /// enxergam — o `tela:eval(código)` do harness de testes. Serve para
    /// preparar o que um handler usa e que o teste não alcança de fora (um
    /// `State.api` falso, por exemplo). Como um handler: pode suspender.
    ///
    /// Devolve o `return` do trecho (o primeiro valor) quando ele termina sem
    /// suspender; suspenso, ou sem `return`, devolve `nil`. É como o teste lê
    /// algo de volta sem passar pelo `ctx`.
    fn eval_inner(&self, code: &str, ctx: &mut Context) -> mlua::Result<Value> {
        const RET: &str = "__glacier_eval_ret";
        self.sync_to_luau(ctx)?;
        let f = self.luau.load(code).set_name("=eval").into_function()?;
        let envolve = self
            .luau
            .load("local f = ...\n__glacier_eval_ret = f()")
            .set_name("=eval")
            .into_function()?;
        let globais = self.luau.globals();
        globais.raw_set(RET, Value::Nil)?;
        let thread = self.luau.create_thread(envolve)?;
        self.drive(thread, MultiValue::from_iter([Value::Function(f)]), ctx)?;
        let ret: Value = globais.raw_get(RET)?;
        globais.raw_set(RET, Value::Nil)?;
        Ok(ret)
    }

    /// Retoma a corrotina suspensa `id` com o resultado do `fetch`.
    fn resume_inner(&self, id: u64, result: &FetchResult, ctx: &mut Context) -> mlua::Result<()> {
        self.progress_handlers.borrow_mut().remove(&id);
        let Some(thread) = self.pending.borrow_mut().remove(&id) else {
            return Ok(());
        };
        self.sync_to_luau(ctx)?;
        let res = self.result_to_luau(result)?;
        self.drive(thread, MultiValue::from_iter([Value::Table(res)]), ctx)
    }

    /// Retoma a corrotina suspensa num `confirm{}`/`prompt{}` (id alocado no
    /// `drive`) com a resposta do usuário, que vira o valor de retorno do
    /// `coroutine.yield` no prelúdio (`local ok = confirm{...}`, `local nome =
    /// prompt{...}`).
    ///
    /// As três formas do [`DialogOutcome`] viram os três valores que o Luau já
    /// esperava de um suspensivo: um booleano, uma string, ou `nil` — este
    /// último a convenção de desistência que o `open_file()` cancelado já
    /// usava.
    fn resume_dialog_inner(
        &self,
        id: u64,
        outcome: DialogOutcome,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        let Some(thread) = self.pending.borrow_mut().remove(&id) else {
            return Ok(());
        };
        self.sync_to_luau(ctx)?;
        let valor = match outcome {
            DialogOutcome::Confirmed(b) => Value::Boolean(b),
            DialogOutcome::Value(s) => Value::String(self.luau.create_string(&s)?),
            DialogOutcome::Cancelled => Value::Nil,
        };
        self.drive(thread, MultiValue::from_iter([valor]), ctx)
    }

    /// Retoma a corrotina suspensa num `open_file`/`open_files`/`save_file`/
    /// `pick_folder` (id alocado no `drive`) com o resultado do diálogo
    /// nativo — uma string (caminho único), uma tabela-array de strings
    /// (`open_files`), ou `nil` se o usuário cancelou —, que vira o valor de
    /// retorno do `coroutine.yield` no prelúdio.
    fn resume_file_dialog_inner(
        &self,
        id: u64,
        result: &FileDialogResult,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        let Some(thread) = self.pending.borrow_mut().remove(&id) else {
            return Ok(());
        };
        self.sync_to_luau(ctx)?;
        let value = self.file_dialog_result_to_luau(result)?;
        self.drive(thread, MultiValue::from_iter([value]), ctx)
    }

    /// Dispara o handler de um temporizador (`after`) vencido: se ainda
    /// registrado (não cancelado, não já disparado — é de disparo único),
    /// chama-o numa corrotina nova, como um evento de stream.
    fn resume_timer_inner(&self, id: u64, ctx: &mut Context) -> mlua::Result<()> {
        let Some(key) = self.timers.borrow_mut().remove(&id) else {
            return Ok(()); // cancelado, ou id desconhecido
        };
        let func: Function = self.luau.registry_value(&key)?;
        self.sync_to_luau(ctx)?;
        let thread = self.luau.create_thread(func)?;
        if let Some(i) = self.timer_instancia.borrow_mut().remove(&id) {
            self.instancias.borrow_mut().push((thread.clone(), i));
        }
        self.drive(thread, MultiValue::new(), ctx)
    }

    /// Semeia uma chave do rascunho de diálogo **nos dois lados**: no contexto
    /// do motor e na tabela `ctx` do Luau.
    ///
    /// # Por que os dois, e não só o contexto
    ///
    /// O [`Self::sync_from_luau`] trata a tabela `ctx` como a **fonte da
    /// verdade**: toda chave do contexto ausente nela é considerada apagada
    /// pelo script e removida. A tabela foi copiada do contexto no início do
    /// turno ([`Self::sync_to_luau`]), então uma chave que o Rust escreve
    /// **durante** o turno não está lá — e é apagada no caminho de volta.
    ///
    /// Isso não aparece num diálogo que suspende (o `drive` para antes do
    /// sync), e é justamente por isso que passou: o `prompt{}` sobrevive, o
    /// `progress{}` não. O sintoma era o progresso abrir sem barra e sem
    /// máximo, porque as duas chaves tinham sido apagadas no mesmo turno em que
    /// nasceram.
    fn semeia(&self, ctx: &mut Context, chave: &str, valor: &str) -> mlua::Result<()> {
        ctx.set(chave, valor);
        // Escrita direta: não passa pelo `__newindex` do `ctx` preguiçoso, mas tira a
        // chave das pendentes (o valor novo é texto, não mais o JSON de antes).
        if let Some(e) = self.json.borrow_mut().chaves.get_mut(chave) {
            e.pendente = false;
        }
        self.ctx_table.raw_set(chave, valor)
    }

    /// Aloca o próximo `id` (único no componente, compartilhado por fetch/stream).
    fn alloc_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    /// Guia a corrotina até ela terminar ou suspender num `fetch`. Cada `yield`
    /// carrega um pedido que o motor entende:
    ///
    /// - `__glacier_fetch`: registra a requisição, guarda a corrotina em
    ///   `pending` e **para** (retomada depois via [`Self::resume_inner`]).
    /// - `__glacier_stream_open`: abre um stream, registra os handlers e
    ///   **retoma na hora** devolvendo o `id` (o Luau recebe o handle).
    /// - `__glacier_stream_cmd`: registra o comando de saída (`send`/`close`) e
    ///   **retoma na hora**.
    ///
    /// Só `fetch` suspende de verdade; stream-open/cmd continuam o mesmo turno.
    /// As chaves de `state` do template — o motor as passa ao registrar.
    pub(crate) fn set_estado(&self, decls: Vec<EstadoDecl>) {
        *self.estado.borrow_mut() = decls;
    }

    /// O interpretador deste componente. É o que permite a
    /// [`crate::viewmodel`] montar uma VM descartável com o prelúdio e o `require`
    /// já instalados — construir isso à mão no outro módulo duplicaria a lista de
    /// globais do motor, que é justamente o que tem de bater com a VM da tela.
    pub(crate) fn lua(&self) -> &Lua {
        &self.luau
    }

    /// O módulo de um ViewModel, carregado NESTA VM e memoizado por arquivo.
    ///
    /// É a VM da tela que o carrega — nunca uma VM por ViewModel — para que os
    /// `require` do módulo sejam os MESMOS objetos que os handlers da tela já usam:
    /// dois espelhos da sessão da API é exatamente o tipo de estado dividido que
    /// ninguém diagnostica. Nomear o chunk pelo arquivo é o que faz um
    /// `require("../scripts/models/service_spec")` ser relativo ao `.vm.luau`, e não
    /// ao script da tela.
    fn modulo_vm(&self, d: &crate::viewmodel::Declaracao) -> mlua::Result<Table> {
        if let Some(key) = self.vm_modulos.borrow().get(&d.arquivo) {
            return self.luau.registry_value(key);
        }
        let tabela: Value = self
            .luau
            .load(d.fonte.as_ref())
            .set_name(format!("@{}", d.arquivo))
            .eval()?;
        let Value::Table(t) = tabela else {
            return Err(mlua::Error::runtime(format!(
                "{}: o módulo precisa terminar em `return {{ state = …, commands = … }}`",
                d.arquivo
            )));
        };
        let confere: Function = self.luau.globals().get("viewmodel")?;
        let t: Table = confere.call(t)?;
        let key = self.luau.create_registry_value(t.clone())?;
        self.vm_modulos.borrow_mut().insert(d.arquivo.clone(), key);
        Ok(t)
    }

    /// As props de uma instância como tabela Lua, cada uma com o tipo que a view
    /// passou — um `false` de prop tem de chegar booleano, senão o `if` do comando
    /// lê o texto `"false"`, que é verdadeiro (a regra de verdade do motor).
    fn props_para_luau(&self, props: &[(String, String, Option<Tag>)]) -> mlua::Result<Table> {
        let t = self.luau.create_table()?;
        for (nome, texto, tag) in props {
            let v = match tag {
                Some(Tag::Bool) => Value::Boolean(texto == "true"),
                Some(Tag::Number) => match crate::ctx_types::texto_para_numero(texto) {
                    Some(n) => Value::Number(n),
                    None => Value::String(self.luau.create_string(texto)?),
                },
                Some(Tag::Json) if texto.is_empty() => Value::Nil,
                Some(Tag::Json) => match json_to_table(&self.luau, texto) {
                    Some(tab) => Value::Table(tab),
                    None => Value::String(self.luau.create_string(texto)?),
                },
                None => Value::String(self.luau.create_string(texto)?),
            };
            t.set(nome.as_str(), v)?;
        }
        Ok(t)
    }

    /// Roda um comando do ViewModel como corrotina, com o `vm` desta instância no
    /// primeiro argumento e os argumentos da ação depois (o `value` do widget por
    /// último, como num handler comum).
    ///
    /// `Ok(false)` = o nome não é comando da componente dona da ação: o chamador
    /// segue para o handler global da tela, que é o que deixa migrar uma tela por vez.
    ///
    /// Não prende a corrotina à instância: o proxy `vm` já carrega o caminho
    /// completo `__estado.<inst>.<nome>`, então não precisa da troca de chaves que
    /// [`Self::drive`] faz para o `state { }` — e prendê-la faria o `drive` remapear
    /// as chaves de estado DA TELA para a instância de OUTRO componente.
    fn roda_comando_vm(
        &self,
        chamada: &crate::component::VmChamada,
        nome: &str,
        args: Vec<Value>,
        value: Option<Value>,
        ctx: &mut Context,
    ) -> mlua::Result<bool> {
        let modulo = self.modulo_vm(&chamada.declaracao)?;
        let Ok(comandos) = modulo.get::<Table>("commands") else {
            return Ok(false);
        };
        let func = match comandos.get::<Value>(nome)? {
            Value::Function(f) => f,
            Value::Table(c) => match c.get::<Value>("run")? {
                Value::Function(f) => f,
                _ => {
                    return Err(mlua::Error::runtime(format!(
                        "{}: o comando '{nome}' não tem run",
                        chamada.componente
                    )));
                }
            },
            _ => return Ok(false),
        };
        // Comando com `can` falso não roda, nem vindo de atalho de teclado nem de teste:
        // a desabilitação do botão é a consequência visível, não a guarda. Lido da chave
        // da instância, que a passada de status escreveu no mesmo turno.
        let Some(comando) = chamada.declaracao.comando(nome) else {
            return Ok(false);
        };
        if comando.tem_can {
            let libera = ctx
                .data
                .get(&format!("__estado.{}.can", chamada.instancia))
                .and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok())
                .and_then(|j| j.get(nome).and_then(|v| v.as_bool()))
                .unwrap_or(true);
            if !libera {
                return Ok(true);
            }
        }
        let props = self.props_para_luau(&chamada.props)?;
        // `validate = true` (ou a lista de campos): marca a tentativa, escreve `errors` e
        // segura o `run` se algo falhou — é o que faz o erro só aparecer depois da
        // primeira tentativa, e ao vivo depois dela.
        if comando.valida.sim() {
            let tenta: Function = self.luau.globals().get("__glacier_tenta")?;
            let ok: bool = tenta.call((
                modulo.clone(),
                chamada.instancia.as_str(),
                props.clone(),
                nome,
            ))?;
            if !ok {
                self.sync_from_luau(ctx)?;
                return Ok(true);
            }
        }
        let montar: Function = self.luau.globals().get("__glacier_vm")?;
        let vm: Table = montar.call((modulo, chamada.instancia.as_str(), props))?;
        let mut itens: Vec<Value> = Vec::with_capacity(args.len() + 2);
        itens.push(Value::Table(vm));
        itens.extend(args);
        if let Some(v) = value {
            itens.push(v);
        }
        let thread = self.luau.create_thread(func)?;
        let identidade = identidade_de_comando(&chamada.instancia, nome);
        self.roda_ocupando(thread, MultiValue::from_iter(itens), &identidade, ctx)?;
        Ok(true)
    }

    /// Cancela as consultas em voo de uma instância e faz a próxima montagem refazê-las.
    fn cancela_consultas_de(&self, instancia: &str) -> mlua::Result<()> {
        self.luau
            .globals()
            .get::<Function>("__glacier_consultas_cancela")?
            .call(instancia)
    }

    /// As consultas da instância que precisam começar nesta passada: na montagem, quando
    /// uma das `keys` mudou e depois de um `reload`. Ver "Consultas" no `prelude.luau`.
    fn consultas_a_comecar(
        &self,
        modulo: &Table,
        chamada: &crate::component::VmChamada,
    ) -> mlua::Result<Vec<(String, bool)>> {
        let quais: Table = self
            .luau
            .globals()
            .get::<Function>("__glacier_consultas")?
            .call((
                modulo.clone(),
                chamada.instancia.as_str(),
                self.props_para_luau(&chamada.props)?,
            ))?;
        quais
            .sequence_values::<Table>()
            .map(|par| par.and_then(|p| Ok((p.get(1)?, p.get(2)?))))
            .collect()
    }

    /// Uma passada de montagem de UMA instância: apaga o estado e roda o `init` quando a
    /// passada mandou reiniciar, e recalcula os derivados sempre. `true` se algo mudou.
    ///
    /// O `init` é corrotina (pode `fetch`, e a retomada é a máquina de sempre); os
    /// derivados são chamada direta, porque suspender ali dentro é justamente o ciclo que
    /// o modo puro do prelúdio barra.
    ///
    /// Apagar uma chave tem de ser nos DOIS lados do espelho: a tabela `ctx` é a verdade
    /// no fim do turno (`sync_from_luau` escreve o que ela tem), então tirar só do
    /// `context_data` faria o valor voltar no turno seguinte.
    fn roda_passada_de_um_viewmodel(
        &self,
        chamada: &crate::component::VmChamada,
        ctx: &mut Context,
    ) -> mlua::Result<bool> {
        self.roda_passada_rastreada(chamada, ctx)
            .map(|(mudou, _)| mudou)
    }

    /// [`Self::roda_passada_de_um_viewmodel`] que também devolve as chaves que o
    /// cálculo leu (`None` se não houve cálculo a rastrear). O rastreio liga depois do
    /// `init`, que pode ler e escrever o que quiser, e desliga mesmo em erro.
    fn roda_passada_rastreada(
        &self,
        chamada: &crate::component::VmChamada,
        ctx: &mut Context,
    ) -> mlua::Result<(bool, Option<Vec<String>>)> {
        let modulo = self.modulo_vm(&chamada.declaracao)?;
        let prefixo = format!("__estado.{}.", chamada.instancia);
        let mut mudou = false;
        if chamada.reinicia {
            let mut chaves: Vec<String> = chamada
                .declaracao
                .estado
                .iter()
                .map(|campo| format!("{prefixo}{}", campo.nome))
                .collect();
            chaves.extend(
                chamada
                    .declaracao
                    .derivados
                    .iter()
                    .map(|nome| format!("{prefixo}{nome}")),
            );
            chaves.push(format!("{prefixo}__tentou"));
            if !chamada.declaracao.consultas.is_empty() {
                self.cancela_consultas_de(&chamada.instancia)?;
                for c in &chamada.declaracao.consultas {
                    chaves.push(format!("{prefixo}{}", c.nome));
                    chaves.push(format!("{prefixo}__recarga.{}", c.nome));
                }
            }
            // As pastas de status saem junto. São recalculadas na mesma passada, mas
            // limpar aqui é o que evita um botão aparecer habilitado pelo `can` do
            // formulário antigo durante o turno entre o reset e a passada.
            // `busy` fica: um comando suspenso continua ocupado depois do reinício.
            for pasta in ["can", "errors"] {
                chaves.push(format!("{prefixo}{pasta}"));
            }
            for chave in &chaves {
                self.ctx_table.set(chave.as_str(), Value::Nil).ok();
                ctx.data.remove(chave);
            }
            mudou = true;
            if chamada.declaracao.tem_init {
                let init: Function = modulo.get("init")?;
                let props = self.props_para_luau(&chamada.props)?;
                let montar: Function = self.luau.globals().get("__glacier_vm")?;
                let vm: Table = montar.call((modulo.clone(), chamada.instancia.as_str(), props))?;
                let thread = self.luau.create_thread(init)?;
                self.drive(thread, MultiValue::from_iter(vec![Value::Table(vm)]), ctx)?;
                self.repoe_fontes(ctx);
            }
        }
        let inicio: Function = self.luau.globals().get("__vm_deps_inicio")?;
        let fim: Function = self.luau.globals().get("__vm_deps_fim")?;
        inicio.call::<()>(())?;
        let mut comecar = Vec::new();
        let calculo = (|| -> mlua::Result<bool> {
            let mut mudou = false;
            if !chamada.declaracao.derivados.is_empty() {
                let calcular: Function = self.luau.globals().get("__glacier_derivados")?;
                let props = self.props_para_luau(&chamada.props)?;
                let (n, em_texto): (i64, Vec<String>) =
                    calcular.call((modulo.clone(), chamada.instancia.as_str(), props))?;
                mudou |= n > 0;
                let marcadas = &mut self.json.borrow_mut().em_texto;
                for campo in &chamada.declaracao.campos_store {
                    let chave = format!("{prefixo}{}", campo.nome);
                    if em_texto.contains(&campo.nome) {
                        marcadas.insert(chave);
                    } else {
                        marcadas.remove(&chave);
                    }
                }
            }
            // O status depois dos derivados: um `can` pode apontar para o nome de um
            // computed, e é esta a ordem que faz a passada ler o valor já resolvido em
            // vez de calcular duas vezes.
            if chamada.declaracao.tem_status() {
                let status: Function = self.luau.globals().get("__glacier_status")?;
                let props = self.props_para_luau(&chamada.props)?;
                let n: i64 = status.call((modulo.clone(), chamada.instancia.as_str(), props))?;
                mudou |= n > 0;
            }
            if !chamada.declaracao.consultas.is_empty() {
                comecar = self.consultas_a_comecar(&modulo, chamada)?;
            }
            Ok(mudou)
        })();
        // Desliga o rastreio em qualquer caso; num erro as dependências não valem nada
        // (a próxima passada tem de rodar de novo).
        let lidas: mlua::Result<Vec<String>> = fim.call(());
        let calculo = calculo?;
        // Fora do rastreio: o que o `run` lê não é dependência de cálculo nenhum.
        mudou |= !comecar.is_empty();
        for (nome, imediata) in comecar {
            let roda: Function = self.luau.globals().get("__glacier_consulta")?;
            let args = (
                modulo.clone(),
                chamada.instancia.as_str(),
                self.props_para_luau(&chamada.props)?,
                nome,
                imediata,
            );
            let args = mlua::IntoLuaMulti::into_lua_multi(args, &self.luau)?;
            let thread = self.luau.create_thread(roda)?;
            self.drive(thread, args, ctx)?;
            self.repoe_fontes(ctx);
        }
        Ok((mudou | calculo, lidas.ok()))
    }

    /// Devolve às listas e objetos ainda não lidos o conteúdo deles. O fim de uma
    /// corrotina ([`Self::sync_from_luau`]) o solta, porque ali o turno costuma acabar; no
    /// meio de uma passada de montagem ainda há quem os leia, e uma lista sem fonte se lê
    /// como `""` — que a sincronização seguinte gravaria por cima da lista.
    fn repoe_fontes(&self, ctx: &Context) {
        for (chave, e) in &mut self.json.borrow_mut().chaves {
            if e.pendente && e.tabela.is_none() && matches!(e.fonte, FonteJson::Solta) {
                e.fonte = FonteJson::de(ctx.data, chave);
            }
        }
    }

    /// Prende a corrotina à instância que disparou a ação (`ctx.instancia`).
    fn prende_instancia(&self, thread: &Thread, ctx: &Context) {
        if let Some(i) = &ctx.instancia
            && !self.estado.borrow().is_empty()
        {
            self.instancias
                .borrow_mut()
                .push((thread.clone(), i.clone()));
        }
    }

    /// [`Self::drive_inner`] com o estado da instância no lugar: antes de retomar,
    /// `ctx.<chave>` passa a ser o valor de `__estado.<inst>.<chave>`; depois, o
    /// que o handler escreveu volta para a chave da instância e a global de mesmo
    /// nome é restaurada. Uma corrotina sem instância roda como sempre.
    fn instancia_de(&self, thread: &Thread) -> Option<String> {
        let id = thread.state();
        self.instancias
            .borrow()
            .iter()
            .find(|(t, _)| t.state() == id)
            .map(|(_, i)| i.clone())
    }

    fn drive(&self, thread: Thread, args: MultiValue, ctx: &mut Context) -> mlua::Result<()> {
        let id = thread.state();
        let inst = self.instancia_de(&thread);
        let Some(inst) = inst else {
            return self.drive_inner(thread, args, ctx);
        };
        let decls = self.estado.borrow().clone();
        let chave = |k: &str| format!("{}{inst}.{k}", crate::gv::PREFIXO_ESTADO);
        let mut salvo = Vec::with_capacity(decls.len());
        for d in &decls {
            salvo.push(
                ctx.data
                    .get(&d.nome)
                    .map(|v| (v.clone(), ctx.tag_of(&d.nome))),
            );
            let (v, tag) = match ctx.data.get(&chave(&d.nome)) {
                Some(v) => (v.clone(), ctx.tag_of(&chave(&d.nome))),
                None => (d.default.clone(), d.tag),
            };
            ctx.set_tagged(&d.nome, v, tag);
        }
        self.sync_to_luau(ctx)?;
        let r = self.drive_inner(thread.clone(), args, ctx);
        for (d, antes) in decls.iter().zip(salvo) {
            if let Some(v) = ctx.data.get(&d.nome).cloned() {
                let tag = ctx.tag_of(&d.nome);
                ctx.set_tagged(&chave(&d.nome), v, tag);
            } else if d.default.is_empty() && d.tag == Some(Tag::Json) {
                // `ctx.selecionado = nil` num campo que pode faltar.
                ctx.set_tagged(&chave(&d.nome), String::new(), Some(Tag::Json));
            }
            match antes {
                Some((v, tag)) => ctx.set_tagged(&d.nome, v, tag),
                None => {
                    ctx.data.remove(&d.nome);
                }
            }
        }
        if thread.status() != ThreadStatus::Resumable {
            self.instancias
                .borrow_mut()
                .retain(|(t, _)| t.state() != id);
        }
        r
    }

    fn drive_inner(
        &self,
        thread: Thread,
        mut args: MultiValue,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        loop {
            let yielded: MultiValue = match thread.resume(args) {
                Ok(v) => v,
                Err(e) => {
                    // A corrotina morreu: o handler dela não está mais ocupado.
                    self.solta_ocupados(ctx);
                    return Err(e);
                }
            };
            self.sync_from_luau(ctx)?;
            self.solta_ocupados(ctx);

            if thread.status() != ThreadStatus::Resumable {
                // Corrotina terminou. O `return false` só significa algo para o `on_back`; o
                // motor ignora a marca nos outros handlers.
                if matches!(yielded.front(), Some(Value::Boolean(false))) {
                    ctx.back_unhandled();
                }
                return Ok(());
            }

            let Some(Value::Table(req)) = yielded.into_iter().next() else {
                return Ok(()); // yield que o motor não entende: deixa parada
            };

            if req.get::<bool>("__glacier_fetch").unwrap_or(false) {
                let id = self.alloc_id();
                ctx.fetches.push(self.parse_fetch(id, &req)?);
                self.pending.borrow_mut().insert(id, thread);
                return Ok(()); // suspende até a resposta
            }

            if req.get::<bool>("__glacier_stream_open").unwrap_or(false) {
                let id = self.alloc_id();
                self.register_stream(id, &req, ctx)?;
                if let Some(i) = self.instancia_de(&thread) {
                    self.stream_instancia.borrow_mut().insert(id, i);
                }
                // Retoma devolvendo o id como handle e segue no mesmo turno.
                args = MultiValue::from_iter([Value::Integer(id as i64)]);
                continue;
            }

            if req.get::<bool>("__glacier_stream_cmd").unwrap_or(false) {
                self.record_stream_cmd(&req, ctx)?;
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_dialog_open").unwrap_or(false) {
                // NÃO suspende, e é a diferença que define este diálogo: os
                // outros são perguntas (aparecem, esperam, somem), este é uma
                // janela sobre um trabalho que continua rodando. Suspender a
                // corrotina aqui seria parar justamente o que ele acompanha.
                let pedido = build_progress_dialog(&req)?;
                for (chave, valor) in pedido.rascunho {
                    self.semeia(ctx, &chave, &valor)?;
                }
                ctx.show_dialog(pedido.spec);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_dialog_named").unwrap_or(false) {
                // `open_dialog("nome")`: abre um `dialog` declarado no markup e
                // SUSPENDE (como `confirm`/`prompt`) até o usuário escolher. Volta
                // com o `value` do `choice` clicado, ou `nil` (outro botão, fundo,
                // nome inexistente).
                let nome: String = req.get::<Option<String>>("name")?.unwrap_or_default();
                let id = self.alloc_id();
                ctx.open_dialog_resumable(nome, id);
                self.pending.borrow_mut().insert(id, thread);
                return Ok(()); // suspende até a resposta do usuário
            }

            if req.get::<bool>("__glacier_import").unwrap_or(false) {
                // Suspende: quem lê o arquivo, parseia e instala é o motor, que
                // retoma esta corrotina com `nil` (carregou) ou a mensagem do erro.
                let id = self.alloc_id();
                ctx.imports.push(crate::component::PendingImport::Load {
                    id,
                    target: req.get("target")?,
                    alias: req.get("alias")?,
                });
                self.pending.borrow_mut().insert(id, thread);
                return Ok(());
            }

            if req.get::<bool>("__glacier_unload").unwrap_or(false) {
                ctx.imports
                    .push(crate::component::PendingImport::Unload(req.get("alias")?));
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_dialog_close").unwrap_or(false) {
                ctx.close_dialog();
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_dialog").unwrap_or(false) {
                // Suspende igual ao `fetch`: guarda a corrotina e para. O motor
                // exibe o diálogo e, quando o usuário responde, retoma esta
                // corrotina com a resposta (ver `resume_dialog_inner`) — é o
                // que dá a `confirm()`/`prompt()` a aparência síncrona
                // (`local ok = confirm{...}`, `local nome = prompt{...}`).
                let id = self.alloc_id();
                let pedido = build_dialog(&req)?;
                // O rascunho vai para o contexto ANTES do diálogo aparecer: é
                // o valor inicial do campo, e ele precisa já estar lá no
                // primeiro quadro, senão o usuário vê o campo piscar vazio.
                for (chave, valor) in pedido.rascunho {
                    self.semeia(ctx, &chave, &valor)?;
                }
                ctx.show_dialog_resumable(pedido.spec, id, pedido.resume_key);
                self.pending.borrow_mut().insert(id, thread);
                return Ok(()); // suspende até a resposta do usuário
            }

            if req.get::<bool>("__glacier_file_dialog").unwrap_or(false) {
                // Suspende igual ao `__glacier_dialog`: guarda a corrotina e
                // para. O motor mostra o diálogo nativo do SO fora da thread
                // de UI e, quando o usuário escolhe (ou cancela), retoma esta
                // corrotina com o resultado (ver `resume_file_dialog_inner`)
                // — a mesma aparência síncrona que `confirm()` dá a
                // `open_file`/`open_files`/`save_file`/`pick_folder`.
                let id = self.alloc_id();
                ctx.show_file_dialog_resumable(build_file_dialog(&req)?, id);
                self.pending.borrow_mut().insert(id, thread);
                return Ok(()); // suspende até a escolha do usuário
            }

            if req.get::<bool>("__glacier_busy_release").unwrap_or(false) {
                // `busy.release()` do script: a resposta chegou, o botão volta antes
                // de a corrotina terminar o que ela faz depois do toast.
                self.solta_ocupado_de(&thread, ctx);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_toast").unwrap_or(false) {
                ctx.show_toast(build_toast(&req)?);
                // `app(busy_release = toast)`: o primeiro toast DESTA corrotina
                // libera o handler dela — o comportamento do `busy.luau` do
                // rustploy, levado ao motor (Frente 4 do `TODO.md`).
                if crate::eval::busy_release_toast() {
                    self.solta_ocupado_de(&thread, ctx);
                }
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_copy").unwrap_or(false) {
                let text: String = req.get("text")?;
                ctx.copy_to_clipboard(text);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_notify").unwrap_or(false) {
                ctx.notify(build_notification(&req)?);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_nav").unwrap_or(false) {
                let screen: String = req.get("screen")?;
                ctx.navigate_to(&screen);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_nav_back").unwrap_or(false) {
                ctx.navigate_back();
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_style").unwrap_or(false) {
                let name: String = req.get("name")?;
                ctx.set_style(&name);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_window").unwrap_or(false) {
                ctx.open_window(build_window_spec(&self.luau, &req)?);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_broadcast").unwrap_or(false) {
                let event: String = req.get("event")?;
                // `payload` é opcional; uma tabela é serializada em JSON (o mesmo
                // caminho de `ctx.foo = tabela`), uma string vai como está, `nil`
                // vira "".
                let payload = match req.get::<Value>("payload")? {
                    Value::Nil => String::new(),
                    Value::String(s) => s.to_string_lossy(),
                    other => luau_value_to_string(&self.luau, &other).unwrap_or_default(),
                };
                ctx.broadcast(event, payload);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_app_event").unwrap_or(false) {
                let event: String = req.get("event")?;
                let payload = match req.get::<Value>("payload")? {
                    Value::Nil => String::new(),
                    Value::String(s) => s.to_string_lossy(),
                    other => luau_value_to_string(&self.luau, &other).unwrap_or_default(),
                };
                ctx.emit_app_event(event, payload);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_window_close").unwrap_or(false) {
                ctx.close_window();
                args = MultiValue::new();
                continue;
            }

            if let Ok(Some(request)) = req.get::<Option<String>>("__glacier_window_minimize") {
                ctx.minimize_window(match request.as_str() {
                    "minimize" => MinimizeRequest::Minimize,
                    "restore" => MinimizeRequest::Restore,
                    _ => MinimizeRequest::Toggle,
                });
                args = MultiValue::new();
                continue;
            }

            if let Ok(Some(request)) = req.get::<Option<String>>("__glacier_window_fullscreen") {
                let request = match request.as_str() {
                    "enter" => FullscreenRequest::Enter,
                    "exit" => FullscreenRequest::Exit,
                    _ => FullscreenRequest::Toggle,
                };
                let alvo = req.get::<Option<String>>("alvo").ok().flatten();
                ctx.fullscreen_node(request, &alvo.unwrap_or_default());
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_editor_append").unwrap_or(false) {
                let binding: String = req.get("binding")?;
                let text: String = req.get("text")?;
                ctx.append_textarea(binding, text);
                args = MultiValue::new();
                continue;
            }

            if req.get::<bool>("__glacier_after").unwrap_or(false) {
                let id = self.alloc_id();
                let ms: u64 = req.get("ms")?;
                if let Some(key) = self.resolve_handler_value(req.get("fn")?)? {
                    self.timers.borrow_mut().insert(id, key);
                    if let Some(i) = self.instancia_de(&thread) {
                        self.timer_instancia.borrow_mut().insert(id, i);
                    }
                }
                ctx.timers.push(PendingTimer::new(id, ms));
                // Retoma devolvendo o id como handle (cancelável) — não bloqueia
                // como `fetch`, no mesmo espírito de `sse`/`websocket`.
                args = MultiValue::from_iter([Value::Integer(id as i64)]);
                continue;
            }

            if req.get::<bool>("__glacier_after_cancel").unwrap_or(false) {
                let id: u64 = req.get("id")?;
                self.timers.borrow_mut().remove(&id);
                self.timer_instancia.borrow_mut().remove(&id);
                args = MultiValue::new();
                continue;
            }

            return Ok(()); // tabela cedida sem marcador conhecido
        }
    }

    /// Registra um stream pedido por `sse`/`websocket`: lê `kind`, `url`, os
    /// headers e os handlers nomeados de `opts`, guarda os handlers e empurra o
    /// [`StreamRequest`] para o motor abrir a conexão.
    fn register_stream(&self, id: u64, req: &Table, ctx: &mut Context) -> mlua::Result<()> {
        let kind = match req.get::<String>("kind")?.as_str() {
            "ws" => StreamKind::Ws,
            _ => StreamKind::Sse,
        };
        let url: String = req.get("url")?;
        let opts: Option<Table> = req.get("opts")?;
        let opts_scope: Option<String> = match &opts {
            Some(o) => o.get("scope")?,
            None => None,
        };
        let (headers, reg) = match opts {
            Some(o) => {
                let headers = parse_headers_table(&o)?;
                let reg = StreamRegistration {
                    on_open: self.handler_key(&o, "on_open")?,
                    on_message: self.handler_key(&o, "on_message")?,
                    on_error: self.handler_key(&o, "on_error")?,
                    on_close: self.handler_key(&o, "on_close")?,
                };
                (headers, reg)
            }
            None => (
                Vec::new(),
                StreamRegistration {
                    on_open: None,
                    on_message: None,
                    on_error: None,
                    on_close: None,
                },
            ),
        };
        let scope_screen = match &opts_scope {
            Some(v) if v == "screen" => true,
            Some(v) if v == "window" => false,
            Some(v) => {
                return Err(mlua::Error::RuntimeError(format!(
                    "sse/websocket: scope '{v}' inválido (use \"screen\" ou \"window\")"
                )));
            }
            None => false,
        };
        self.streams.borrow_mut().insert(id, reg);
        ctx.streams
            .push(StreamRequest::new(id, kind, url, headers, scope_screen));
        Ok(())
    }

    /// Resolve um handler de `opts[name]` num [`RegistryKey`].
    ///
    /// A forma normal é a **função** — é o que a referência guardada preserva,
    /// closure e upvalues inclusive, então `on_message = function(d) … end`
    /// funciona como em qualquer API de eventos.
    ///
    /// Uma **string** também é aceita, e vale como o nome de uma função global,
    /// resolvido agora. É atalho, não a forma canônica: ela obriga o handler a
    /// ser global, não fecha sobre nada, e falha em silêncio (um nome sem
    /// global correspondente vira `None`, e o evento não chama nada). Existe
    /// porque apps escritos antes da API aceitar função dependem dela.
    fn handler_key(&self, opts: &Table, name: &str) -> mlua::Result<Option<RegistryKey>> {
        match opts.get::<Value>(name)? {
            Value::Function(f) => Ok(Some(self.luau.create_registry_value(f)?)),
            Value::String(s) => match self.luau.globals().get::<Value>(s.to_string_lossy())? {
                Value::Function(f) => Ok(Some(self.luau.create_registry_value(f)?)),
                _ => Ok(None),
            },
            _ => Ok(None),
        }
    }

    /// Resolve um valor de handler (o `fn` de `after(ms, fn)`) num
    /// [`RegistryKey`]: aceita uma função direta ou o **nome** de uma função
    /// global (resolvida agora), igual a [`Self::handler_key`] mas para um
    /// valor solto em vez de um campo de `opts`. Um nome sem global
    /// correspondente, ou um valor de outro tipo, vira `None` (o
    /// temporizador ainda dispara, só não chama nada).
    fn resolve_handler_value(&self, v: Value) -> mlua::Result<Option<RegistryKey>> {
        match v {
            Value::Function(f) => Ok(Some(self.luau.create_registry_value(f)?)),
            Value::String(s) => match self.luau.globals().get::<Value>(s.to_string_lossy())? {
                Value::Function(f) => Ok(Some(self.luau.create_registry_value(f)?)),
                _ => Ok(None),
            },
            _ => Ok(None),
        }
    }

    /// Extrai o [`StreamCommand`] (`send`/`close`) que o handle Luau cedeu.
    fn record_stream_cmd(&self, req: &Table, ctx: &mut Context) -> mlua::Result<()> {
        let id: u64 = req.get("id")?;
        let kind = match req.get::<String>("cmd")?.as_str() {
            "close" => StreamCommandKind::Close,
            _ => StreamCommandKind::Send,
        };
        let text: Option<String> = req.get("text")?;
        ctx.stream_cmds
            .push(StreamCommand::new(id, kind, text.unwrap_or_default()));
        Ok(())
    }

    /// Entrega um evento de stream ao handler Luau registrado (se houver),
    /// rodando-o como corrotina (pode, ele mesmo, chamar `fetch`/abrir streams).
    /// No `Closed`, descarta o registro do stream (e suas refs de handler).
    fn on_stream_event_inner(
        &self,
        id: u64,
        kind: StreamEventKind,
        data: &str,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        let func: Option<Function> = {
            let streams = self.streams.borrow();
            match streams.get(&id).and_then(|r| r.handler(kind)) {
                Some(key) => Some(self.luau.registry_value(key)?),
                None => None,
            }
        };
        let inst = self.stream_instancia.borrow().get(&id).cloned();
        if kind == StreamEventKind::Closed {
            self.streams.borrow_mut().remove(&id);
            self.stream_instancia.borrow_mut().remove(&id);
        }
        let Some(func) = func else { return Ok(()) };

        self.sync_to_luau(ctx)?;
        self.luau.globals().set("value", data)?;
        let thread = self.luau.create_thread(func)?;
        if let Some(i) = inst {
            self.instancias.borrow_mut().push((thread.clone(), i));
        }
        let args = MultiValue::from_iter([Value::String(self.luau.create_string(data)?)]);
        self.drive(thread, args, ctx)
    }

    /// Chama o `on_progress` de um `fetch` em andamento com
    /// `{ phase = "upload"|"download", done, total?, fraction? }`. Sem handler (o fetch já
    /// terminou), ignora.
    fn on_fetch_progress_inner(
        &self,
        id: u64,
        p: crate::component::Progress,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        let func: Option<Function> = match self.progress_handlers.borrow().get(&id) {
            Some(key) => Some(self.luau.registry_value(key)?),
            None => None,
        };
        let Some(func) = func else { return Ok(()) };
        let t = self.luau.create_table()?;
        t.set(
            "phase",
            match p.phase {
                crate::component::ProgressPhase::Upload => "upload",
                crate::component::ProgressPhase::Download => "download",
            },
        )?;
        t.set("done", p.done)?;
        if let Some(total) = p.total {
            t.set("total", total)?;
            if total > 0 {
                t.set("fraction", p.done as f64 / total as f64)?;
            }
        }
        self.sync_to_luau(ctx)?;
        let thread = self.luau.create_thread(func)?;
        self.drive(thread, MultiValue::from_iter([Value::Table(t)]), ctx)
    }

    /// Entrega um broadcast de outra janela chamando a função Lua global
    /// `on_broadcast(event, payload)`. `payload` (JSON) é decodificado para um
    /// valor Lua (tabela) antes da chamada; vazio vira `nil`, JSON inválido vira
    /// a string crua. Janelas sem `on_broadcast` global ignoram (no-op).
    fn on_broadcast_inner(
        &self,
        event: &str,
        payload: &str,
        ctx: &mut Context,
    ) -> mlua::Result<()> {
        let Ok(func) = self.luau.globals().get::<Function>("on_broadcast") else {
            return Ok(());
        };
        self.sync_to_luau(ctx)?;
        let payload_val: Value = if payload.is_empty() {
            Value::Nil
        } else {
            match serde_json::from_str::<serde_json::Value>(payload) {
                Ok(json) => self.luau.to_value(&json)?,
                Err(_) => Value::String(self.luau.create_string(payload)?),
            }
        };
        let thread = self.luau.create_thread(func)?;
        let args =
            MultiValue::from_iter([Value::String(self.luau.create_string(event)?), payload_val]);
        self.drive(thread, args, ctx)
    }

    fn on_destroy_inner(&self, ctx: &mut Context) -> mlua::Result<()> {
        self.call_global_inner("on_destroy", ctx)
    }

    /// Chama a função Lua global `name()` (sem argumentos) como corrotina, se
    /// existir — os ganchos de ciclo de vida (`on_destroy`, `on_enter`, `on_leave`).
    fn call_global_inner(&self, name: &str, ctx: &mut Context) -> mlua::Result<()> {
        let Ok(func) = self.luau.globals().get::<Function>(name) else {
            return Ok(());
        };
        self.sync_to_luau(ctx)?;
        let thread = self.luau.create_thread(func)?;
        self.drive(thread, MultiValue::new(), ctx)
    }

    /// Extrai uma [`PendingFetch`] da tabela `{ url, opts }` que o `fetch` cedeu.
    fn parse_fetch(&self, id: u64, req: &Table) -> mlua::Result<PendingFetch> {
        let url: String = req.get("url")?;
        // `download_file(url, caminho, opts)` marca o pedido com o caminho de
        // destino, no nível do req (não do opts) — ver `download_file` no
        // prelúdio Luau e `PendingFetch::download_to`.
        let download_to: Option<String> = req.get("download_to")?;
        let opts: Option<Table> = req.get("opts")?;
        let mut body_bytes: Option<Vec<u8>> = None;
        let mut body_file: Option<String> = None;
        let mut max_redirects: u32 = 0;
        let mut max_bytes: Option<u64> = None;
        let mut response_base64 = false;
        let mut timeout_ms: Option<u64> = None;
        let mut cookies = true;
        let mut abort: Option<crate::component::AbortHandle> = None;
        let mut multipart: Option<crate::component::Multipart> = None;
        let mut opts_progress: Option<Function> = None;
        let (method, body, headers) = match opts {
            Some(o) => {
                let method = o
                    .get::<Option<String>>("method")?
                    .unwrap_or_else(|| "GET".into());
                let body = o.get::<Option<String>>("body")?;
                opts_progress = o.get::<Option<Function>>("on_progress")?;
                // `timeout = ms`: teto da requisição inteira. `<= 0` = sem teto.
                timeout_ms = o
                    .get::<Option<f64>>("timeout")?
                    .filter(|ms| *ms > 0.0)
                    .map(|ms| ms as u64);
                // `body_base64`: corpo binário (ex.: um .zip) codificado em base64.
                // Decodifica aqui e vence o `body` textual em `send`.
                if let Some(b64) = o.get::<Option<String>>("body_base64")? {
                    use base64::Engine as _;
                    body_bytes = Some(
                        base64::prelude::BASE64_STANDARD
                            .decode(b64.trim())
                            .map_err(|e| {
                                mlua::Error::runtime(format!("body_base64 inválido: {e}"))
                            })?,
                    );
                }
                // `body_file`: o corpo é o conteúdo cru de um arquivo (lido ao enviar).
                body_file = o.get::<Option<String>>("body_file")?;
                // `max_redirects = N`: segue até N redirecionamentos (padrão 0 = devolve o 3xx).
                if let Some(n) = o.get::<Option<f64>>("max_redirects")? {
                    max_redirects = n.max(0.0) as u32;
                }
                // `max_bytes = N`: teto do corpo da resposta.
                max_bytes = o
                    .get::<Option<f64>>("max_bytes")?
                    .filter(|n| *n > 0.0)
                    .map(|n| n as u64);
                // `response = "base64"`: aplicável a `file://` — devolve o conteúdo
                // do arquivo como base64 em vez de texto UTF-8 (ver net::read_file).
                if let Some(r) = o.get::<Option<String>>("response")? {
                    response_base64 = r.eq_ignore_ascii_case("base64");
                }
                // `cookies = false`: nada é enviado nem guardado no jar.
                if let Some(c) = o.get::<Option<bool>>("cookies")? {
                    cookies = c;
                }
                // `signal = abort_controller()`: permite cancelar o pedido depois.
                if let Some(ud) = o.get::<Option<mlua::AnyUserData>>("signal")? {
                    let ctl = ud.borrow::<AbortCtl>().map_err(|_| {
                        mlua::Error::runtime("fetch: `signal` deve vir de abort_controller()")
                    })?;
                    abort = Some(ctl.0.clone());
                }
                // `multipart = { fields = { k = "v" }, files = { { name, path, filename?, content_type? } } }`
                if let Some(m) = o.get::<Option<Table>>("multipart")? {
                    let mut mp = crate::component::Multipart::default();
                    if let Some(f) = m.get::<Option<Table>>("fields")? {
                        for par in f.pairs::<String, mlua::Value>() {
                            let (k, v) = par?;
                            let texto = match v {
                                mlua::Value::String(t) => t.to_str()?.to_string(),
                                mlua::Value::Integer(n) => n.to_string(),
                                mlua::Value::Number(n) => match numero_para_texto(n) {
                                    Some(t) => t,
                                    None => continue,
                                },
                                mlua::Value::Boolean(b) => b.to_string(),
                                _ => continue,
                            };
                            mp.fields.push((k, texto));
                        }
                        // `pairs` não tem ordem; a do formulário não importa para o servidor,
                        // mas ordenar deixa a saída reproduzível.
                        mp.fields.sort_by(|a, b| a.0.cmp(&b.0));
                    }
                    if let Some(files) = m.get::<Option<Table>>("files")? {
                        for item in files.sequence_values::<Table>() {
                            let t = item?;
                            mp.files.push(crate::component::MultipartFile {
                                name: t.get::<Option<String>>("name")?.unwrap_or_else(|| "file".into()),
                                path: t.get::<String>("path").map_err(|_| {
                                    mlua::Error::runtime("fetch: cada arquivo de `multipart.files` precisa de `path`")
                                })?,
                                filename: t.get::<Option<String>>("filename")?,
                                content_type: t.get::<Option<String>>("content_type")?,
                            });
                        }
                    }
                    multipart = Some(mp);
                }
                let mut headers = parse_headers_table(&o)?;
                // Atalho `user_agent = "..."`: vira um header User-Agent, a menos
                // que o chamador já tenha posto um em `headers` (esse vence). Sem
                // isto, o net aplica o UA padrão (ver DEFAULT_USER_AGENT).
                if let Some(ua) = o.get::<Option<String>>("user_agent")?
                    && !headers
                        .iter()
                        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"))
                {
                    headers.push(("User-Agent".to_string(), ua));
                }
                (method, body, headers)
            }
            None => ("GET".into(), None, Vec::new()),
        };
        let mut pf = PendingFetch::new(id, url, method, body, headers);
        // `on_progress = function(p) … end`: guarda o handler; o motor entrega cada
        // `Progress` por `on_fetch_progress`.
        if let Some(f) = opts_progress {
            let key = self.luau.create_registry_value(f)?;
            self.progress_handlers.borrow_mut().insert(id, key);
            pf.wants_progress = true;
        }
        pf.body_bytes = body_bytes;
        pf.body_file = body_file;
        pf.max_redirects = max_redirects;
        pf.max_bytes = max_bytes;
        pf.response_base64 = response_base64;
        pf.timeout_ms = timeout_ms;
        pf.download_to = download_to;
        pf.cookies = cookies;
        pf.abort = abort;
        pf.multipart = multipart;
        Ok(pf)
    }

    /// Converte um [`FetchResult`] na tabela Luau `{ ok, status, body, error }`.
    fn result_to_luau(&self, r: &FetchResult) -> mlua::Result<Table> {
        let t = self.luau.create_table()?;
        t.set("ok", r.ok)?;
        t.set("status", r.status)?;
        t.set("body", r.body.as_str())?;
        t.set("error", r.error.as_str())?;
        Ok(t)
    }

    /// Converte um [`FileDialogResult`] no valor Luau que `open_file`/
    /// `open_files`/`save_file`/`pick_folder` devolve: `Path(Some(p))` vira a
    /// string `p`; `Paths(Some(v))` vira uma tabela-array de strings
    /// (1-indexada, como todo array Lua); `Path(None)`/`Paths(None)`
    /// (cancelado) viram `nil` — o mesmo "silêncio" que `confirm()` dá com
    /// `false`, só que aqui é a ausência do valor, não um booleano.
    fn file_dialog_result_to_luau(&self, r: &FileDialogResult) -> mlua::Result<Value> {
        match r {
            FileDialogResult::Path(Some(p)) => Ok(Value::String(self.luau.create_string(p)?)),
            FileDialogResult::Path(None) => Ok(Value::Nil),
            FileDialogResult::Paths(Some(paths)) => {
                let t = self.luau.create_table()?;
                for (i, p) in paths.iter().enumerate() {
                    t.set(i + 1, p.as_str())?;
                }
                Ok(Value::Table(t))
            }
            FileDialogResult::Paths(None) => Ok(Value::Nil),
        }
    }
}

impl Component for LuauComponent {
    fn name(&self) -> &str {
        &self.name
    }

    fn template(&self) -> Template {
        Template::File(self.path.clone())
    }

    /// Chama `init()` Lua se existir; senão, `inner.init()` (se houver).
    fn init(&mut self, ctx: &mut Context) {
        self.dispatch("init", None, ctx, |inner, ctx| inner.init(ctx));
    }

    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
        // O fallback é o `inner` em Rust: recebe a ação no protocolo dele.
        self.dispatch(action, value, ctx, |inner, ctx| {
            inner.update(&crate::component::acao_para_rust(action), value, ctx)
        });
    }

    fn entende_chamada(&self) -> bool {
        true
    }

    fn on_form_submit(&mut self, action: &str, ctx: &mut Context) {
        self.dispatch(action, None, ctx, |inner, ctx| {
            inner.on_form_submit(action, ctx)
        });
    }

    fn on_form_validation_error(&mut self, action: &str, errors_json: &str, ctx: &mut Context) {
        // The handler gets the failures as its `value` argument — a JSON array
        // `[{"campo":"nome","msg":"..."}]` it can `json.decode`.
        self.dispatch(action, Some(errors_json), ctx, |inner, ctx| {
            inner.on_form_validation_error(action, errors_json, ctx)
        });
    }

    fn validate_field(&mut self, rule: &str, value: &str, ctx: &mut Context) -> Option<String> {
        if let Err(e) = self.sync_to_luau(ctx) {
            self.report_error(&format!("validate_field '{rule}'"), e, ctx);
            return None;
        }
        let Ok(f) = self.luau.globals().get::<Function>(rule) else {
            return self
                .inner
                .as_ref()
                .and_then(|inner| inner.borrow_mut().validate_field(rule, value, ctx));
        };
        // A validator is a plain function (no `yield`/`await`), so call it
        // directly instead of driving a coroutine. `nil`/`""` mean "valid".
        match f.call::<Option<String>>(value) {
            Ok(msg) => msg.filter(|m| !m.is_empty()),
            Err(e) => {
                self.report_error(&format!("validate_field '{rule}'"), e, ctx);
                None
            }
        }
    }

    fn on_fetch_progress(&mut self, id: u64, p: crate::component::Progress, ctx: &mut Context) {
        if let Err(e) = self.on_fetch_progress_inner(id, p, ctx) {
            self.report_error(&format!("on_progress #{id}"), e, ctx);
        }
    }

    fn resume_fetch(&mut self, id: u64, result: &FetchResult, ctx: &mut Context) {
        if let Err(e) = self.resume_inner(id, result, ctx) {
            self.report_error(&format!("fetch #{id}"), e, ctx);
        }
    }

    fn resume_dialog(&mut self, id: u64, outcome: DialogOutcome, ctx: &mut Context) {
        if let Err(e) = self.resume_dialog_inner(id, outcome, ctx) {
            self.report_error(&format!("dialogo #{id}"), e, ctx);
        }
    }

    fn resume_file_dialog(
        &mut self,
        id: u64,
        result: &crate::file_dialog::FileDialogResult,
        ctx: &mut Context,
    ) {
        if let Err(e) = self.resume_file_dialog_inner(id, result, ctx) {
            self.report_error(&format!("file_dialog #{id}"), e, ctx);
        }
    }

    fn on_stream_event(&mut self, id: u64, kind: StreamEventKind, data: &str, ctx: &mut Context) {
        if let Err(e) = self.on_stream_event_inner(id, kind, data, ctx) {
            self.report_error(&format!("stream #{id}"), e, ctx);
        }
    }

    fn on_broadcast(&mut self, event: &str, payload: &str, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_broadcast").is_ok() {
            if let Err(e) = self.on_broadcast_inner(event, payload, ctx) {
                self.report_error(&format!("on_broadcast '{event}'"), e, ctx);
            }
        } else if let Some(inner) = &self.inner {
            inner.borrow_mut().on_broadcast(event, payload, ctx);
        }
    }

    fn on_app_event(&mut self, event: &str, payload: &str, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_app_event").is_ok() {
            if let Err(e) = self.on_broadcast_inner(event, payload, ctx) {
                self.report_error(&format!("on_app_event '{event}'"), e, ctx);
            }
        } else {
            // Compat: um componente que só conhece o gancho de broadcast
            // continua a receber o evento.
            self.on_broadcast(event, payload, ctx);
        }
    }

    fn on_enter(&mut self, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_enter").is_ok() {
            if let Err(e) = self.call_global_inner("on_enter", ctx) {
                self.report_error("on_enter", e, ctx);
            }
        } else if let Some(inner) = &self.inner {
            inner.borrow_mut().on_enter(ctx);
        }
    }

    fn on_leave(&mut self, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_leave").is_ok() {
            if let Err(e) = self.call_global_inner("on_leave", ctx) {
                self.report_error("on_leave", e, ctx);
            }
        } else if let Some(inner) = &self.inner {
            inner.borrow_mut().on_leave(ctx);
        }
    }

    fn on_back(&mut self, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_back").is_ok() {
            if let Err(e) = self.call_global_inner("on_back", ctx) {
                self.report_error("on_back", e, ctx);
            }
        } else if let Some(inner) = &self.inner {
            inner.borrow_mut().on_back(ctx);
        } else {
            ctx.back_unhandled();
        }
    }

    fn on_destroy(&mut self, ctx: &mut Context) {
        if self.luau.globals().get::<Function>("on_destroy").is_ok() {
            if let Err(e) = self.on_destroy_inner(ctx) {
                self.report_error("on_destroy", e, ctx);
            }
        } else if let Some(inner) = &self.inner {
            inner.borrow_mut().on_destroy(ctx);
        }
    }

    fn resume_timer(&mut self, id: u64, ctx: &mut Context) {
        if let Err(e) = self.resume_timer_inner(id, ctx) {
            self.report_error(&format!("after #{id}"), e, ctx);
        }
    }

    fn esquece_viewmodel(&mut self, arquivo: &str) {
        // Só a entrada deste arquivo: os ViewModels das outras componentes desta tela
        // não mudaram e reavaliá-los seria recarregar módulos à toa.
        self.vm_modulos.borrow_mut().remove(arquivo);
    }

    fn cancela_consultas(&mut self, instancia: &str) {
        if let Err(e) = self.cancela_consultas_de(instancia) {
            eprintln!("[glacier-ui] {}: {e}", self.name);
        }
    }

    fn roda_viewmodels(
        &mut self,
        chamadas: &[crate::component::VmChamada],
        ctx: &mut Context,
    ) -> crate::component::ResultadoDaPassada {
        let mut saida = crate::component::ResultadoDaPassada::default();
        // UM espelho para a passada toda, não um por instância: `sync_to_luau`/
        // `sync_from_luau` percorrem o contexto inteiro (e recodificam cada chave JSON),
        // então fazê-lo 20 vezes para 20 linhas custa mais que os 60 derivados que a
        // passada calcula. É também o que a passada passa a ter de comum com um turno de
        // ação: um espelho na entrada, um na saída.
        if let Err(e) = self.sync_to_luau(ctx) {
            self.report_error("viewmodel", e, ctx);
            return saida;
        }
        let mut pendentes: Vec<(String, Vec<String>)> = Vec::new();
        for chamada in chamadas {
            match self.roda_passada_rastreada(chamada, ctx) {
                Ok((mudou, lidas)) => {
                    saida.mudou |= mudou;
                    if let Some(lidas) = lidas {
                        pendentes.push((chamada.instancia.clone(), lidas));
                    }
                }
                // O erro de um `init` ou de um derivado é erro de script como qualquer
                // outro: `on_error`, senão toast, citando a componente.
                Err(e) => {
                    let o_que = if chamada.reinicia { "init" } else { "computed" };
                    self.report_error(&format!("{}.{}", chamada.componente, o_que), e, ctx);
                }
            }
        }
        if let Err(e) = self.sync_from_luau(ctx) {
            self.report_error("viewmodel", e, ctx);
        }
        // O valor das chaves lidas é o do FIM da passada, já espelhado em `ctx.data`:
        // é o que a próxima comparação vê, e o que um derivado gravado por esta mesma
        // passada (lido pelo status) já era quando foi lido.
        for (instancia, lidas) in pendentes {
            let le_props = lidas.iter().any(|k| k == "@props");
            let chaves = lidas
                .into_iter()
                .filter(|k| k != "@props")
                .map(|k| {
                    let v = ctx.data.get(&k).cloned();
                    (k, v)
                })
                .collect();
            saida.deps.push(crate::component::DepsDaInstancia {
                instancia,
                le_props,
                chaves,
            });
        }
        saida
    }

    /// Delega ao `inner` (Rust) embrulhado, se houver — o `script` em si
    /// não tem subscriptions próprias fora do que `sse`/`websocket`/`after`
    /// já cobrem via `Context` (drenados pelo motor, não por este método).
    fn subscription(&self) -> iced::Subscription<crate::EngineMessage> {
        match &self.inner {
            Some(inner) => inner.borrow().subscription(),
            None => iced::Subscription::none(),
        }
    }
}

/// Lê a subtabela `headers` de uma tabela de opções (`fetch`/`sse`/`websocket`)
/// como uma lista de pares `(nome, valor)`. Ausente/`nil` devolve vazio.
fn parse_headers_table(opts: &Table) -> mlua::Result<Vec<(String, String)>> {
    let mut headers = Vec::new();
    if let Some(h) = opts.get::<Option<Table>>("headers")? {
        for pair in h.pairs::<String, String>() {
            let (k, v) = pair?;
            headers.push((k, v));
        }
    }
    Ok(headers)
}

/// O que um `confirm{}`/`prompt{}` do prelúdio vira: a especificação do
/// diálogo, a chave de retorno (ver [`crate::component::Context::show_dialog_resumable`])
/// e o rascunho a semear no contexto antes de abrir.
pub(crate) struct PedidoDeDialogo {
    pub spec: crate::dialogs::DialogSpec,
    /// `None` no `confirm{}` (a resposta é o booleano do botão), `Some` no
    /// `prompt{}` (a resposta é o que estiver nessa chave no aceite).
    pub resume_key: Option<String>,
    /// As chaves `__dialog.*` que configuram o corpo — o rótulo, o tipo de
    /// campo, os limites do número, a lista do `item`, e o valor inicial.
    /// Semeadas pelo motor antes de o diálogo aparecer, e apagadas por ele
    /// quando o diálogo fecha (ver [`crate::dialogs::DIALOG_KEY_PREFIX`]).
    pub rascunho: Vec<(String, String)>,
}

/// Constrói o pedido a partir da tabela `confirm(opts)`/`prompt(opts)` do
/// prelúdio.
///
/// As duas funções do Luau chegam aqui pela mesma porta e se separam por um
/// campo: `kind`. Sem ele é o `confirm{}` de sempre — pergunta, dois botões,
/// resposta booleana. Com ele é o `QInputDialog`, e as quatro variantes
/// estáticas do Qt (`getText`/`getInt`/`getDouble`/`getItem`) são os quatro
/// valores que ele aceita.
fn build_dialog(req: &Table) -> mlua::Result<PedidoDeDialogo> {
    use crate::dialogs::{
        ButtonRole, CONFIRM_NO, CONFIRM_YES, DIALOG_VALUE_KEY, DialogButton, DialogIcon, DialogSpec,
    };
    let title: String = req.get::<Option<String>>("title")?.unwrap_or_default();
    let message: String = req.get::<Option<String>>("message")?.unwrap_or_default();
    let confirm_label = req
        .get::<Option<String>>("confirm_label")?
        .unwrap_or_else(|| "OK".into());
    let cancel_label = req
        .get::<Option<String>>("cancel_label")?
        .unwrap_or_else(|| "Cancelar".into());
    let destructive = req.get::<Option<bool>>("destructive")?.unwrap_or(false);
    let role = if destructive {
        ButtonRole::Destructive
    } else {
        ButtonRole::Accept
    };
    let kind = req.get::<Option<String>>("kind")?;

    // A moldura é a mesma nos dois; o `prompt{}` só troca o ícone (não é uma
    // pergunta de sim/não, é um pedido) e ganha corpo.
    let icone = if kind.is_some() {
        DialogIcon::None
    } else {
        DialogIcon::Question
    };
    let mut spec = DialogSpec::new(icone, title, message)
        .with_button(DialogButton::new(
            cancel_label,
            CONFIRM_NO,
            ButtonRole::Neutral,
        ))
        .with_button(DialogButton::new(confirm_label, CONFIRM_YES, role))
        .dismissible(false);

    let Some(kind) = kind else {
        return Ok(PedidoDeDialogo {
            spec,
            resume_key: None,
            rascunho: Vec::new(),
        });
    };

    // O corpo é um builtin, e a configuração dele vai por chaves — não há uso
    // de tag onde pendurar props (ver `builtins::input_dialog`).
    //
    // `color` é o `QColorDialog`, e ele entra por esta mesma porta de
    // propósito: um seletor de cor é um `prompt` cujo campo é uma roda. Tudo o
    // que o separa dos outros quatro é o nome do corpo.
    let k = kind.trim();
    let cor = k.eq_ignore_ascii_case("color") || k.eq_ignore_ascii_case("cor");
    // `font` entra pela mesma porta que `color`, pelo mesmo motivo: um seletor
    // de fonte é um `prompt` cujo campo é uma lista de famílias. O que o separa
    // é o nome do corpo (Onda 10, `builtins::font_dialog`).
    let fonte = k.eq_ignore_ascii_case("font") || k.eq_ignore_ascii_case("fonte");
    spec = spec.with_body(if cor {
        crate::builtins::COLOR_DIALOG_BODY
    } else if fonte {
        crate::builtins::FONT_DIALOG_BODY
    } else {
        crate::builtins::INPUT_DIALOG_BODY
    });

    if fonte {
        // A família inicial é o que veio em `value` (ou vazio: o `fontselect`
        // abre sem seleção, degradação aceitável). O tamanho semeia o campo —
        // é pré-visualização, não faz parte do retorno.
        let familia = req.get::<Option<String>>("value")?.unwrap_or_default();
        let tamanho = req.get::<Option<f64>>("size")?.unwrap_or(16.0);
        let rascunho = vec![
            (DIALOG_VALUE_KEY.to_string(), familia),
            ("__dialog.size".to_string(), formata_numero(tamanho)),
        ];
        return Ok(PedidoDeDialogo {
            spec,
            resume_key: Some(DIALOG_VALUE_KEY.to_string()),
            rascunho,
        });
    }

    if cor {
        // Sem cor inicial, começa no branco — que é o que a roda desenha
        // diante de uma chave que não parseia, então o default e a degradação
        // dizem a mesma coisa.
        let inicial = req
            .get::<Option<String>>("value")?
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| "#ffffff".to_string());
        // As duas chaves nascem iguais: a cor cometida e o texto que o campo
        // mostra. Semear só a primeira deixaria o campo hexadecimal em branco
        // até o primeiro gesto na roda (ver `builtins::color_dialog`).
        let mut rascunho = vec![
            (
                crate::builtins::COLOR_DIALOG_HEX_KEY.to_string(),
                inicial.clone(),
            ),
            (DIALOG_VALUE_KEY.to_string(), inicial),
        ];
        if let Some(size) = req.get::<Option<f64>>("size")? {
            rascunho.push(("__dialog.size".to_string(), formata_numero(size)));
        }
        return Ok(PedidoDeDialogo {
            spec,
            resume_key: Some(DIALOG_VALUE_KEY.to_string()),
            rascunho,
        });
    }

    let kind = match kind.trim().to_lowercase().as_str() {
        "int" | "integer" | "inteiro" => "int".to_string(),
        "double" | "float" | "number" | "decimal" => "double".to_string(),
        "item" | "list" | "lista" | "escolha" => "item".to_string(),
        // Desconhecido cai em texto, que é o campo que aceita qualquer coisa —
        // um `kind` com erro de digitação vira um diálogo que funciona, não um
        // diálogo vazio.
        _ => "text".to_string(),
    };

    let mut rascunho = vec![
        ("__dialog.kind".to_string(), kind.clone()),
        (
            DIALOG_VALUE_KEY.to_string(),
            req.get::<Option<String>>("value")?.unwrap_or_default(),
        ),
        (
            "__dialog.label".to_string(),
            req.get::<Option<String>>("label")?.unwrap_or_default(),
        ),
        (
            "__dialog.placeholder".to_string(),
            req.get::<Option<String>>("placeholder")?
                .unwrap_or_default(),
        ),
    ];
    if kind == "int" || kind == "double" {
        // O default de `decimals` é o que separa as duas: `getInt` é
        // `getDouble` com zero casas, e é assim que o `spinbox` já lê o
        // número desde a 0.85.
        let decimals = req
            .get::<Option<i64>>("decimals")?
            .unwrap_or(if kind == "int" { 0 } else { 2 });
        rascunho.push(("__dialog.decimals".to_string(), decimals.to_string()));
        for (chave, valor) in [
            ("__dialog.min", req.get::<Option<f64>>("min")?),
            ("__dialog.max", req.get::<Option<f64>>("max")?),
            ("__dialog.step", req.get::<Option<f64>>("step")?),
        ] {
            if let Some(v) = valor {
                rascunho.push((chave.to_string(), formata_numero(v)));
            }
        }
    }
    if kind == "item"
        && let Some(items) = req.get::<Option<Value>>("items")?
    {
        // A lista chega como tabela-array do Luau e vai para o contexto como
        // JSON — a MESMA convenção de `items="chave"` que o `menu` usa desde
        // sempre, e que a Onda 6 descobriu que já era o "binding a coleção".
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string());
        rascunho.push(("__dialog.items".to_string(), json));
    }

    Ok(PedidoDeDialogo {
        spec,
        resume_key: Some(DIALOG_VALUE_KEY.to_string()),
        rascunho,
    })
}

/// Constrói o diálogo de progresso a partir do `progress(opts)` do prelúdio.
///
/// Ao contrário do [`build_dialog`], não devolve chave de retorno: este diálogo
/// não suspende ninguém, e o que o encerra é um `progress_close()` do app ou o
/// botão de cancelar — que despacha uma **ação comum**, não um mecanismo novo
/// (ver `builtins::progress_dialog`).
fn build_progress_dialog(req: &Table) -> mlua::Result<PedidoDeDialogo> {
    use crate::dialogs::{ButtonRole, DialogButton, DialogIcon, DialogSpec};
    let title: String = req.get::<Option<String>>("title")?.unwrap_or_default();
    let message: String = req.get::<Option<String>>("message")?.unwrap_or_default();

    let mut spec = DialogSpec::new(DialogIcon::None, title, message)
        .with_body(crate::builtins::PROGRESS_DIALOG_BODY)
        // Um progresso não se dispensa clicando fora: sair dele é decisão
        // (cancelar) ou consequência (a tarefa terminou), nunca acidente.
        .dismissible(false);

    // Sem `on_cancel` o diálogo não ganha botão nenhum — é o QProgressDialog de
    // uma etapa que não dá para interromper, e mostrar um "Cancelar" que não
    // cancela seria pior do que não mostrar botão.
    if let Some(acao) = req.get::<Option<String>>("on_cancel")? {
        let rotulo = req
            .get::<Option<String>>("cancel_label")?
            .unwrap_or_else(|| "Cancelar".into());
        spec = spec.with_button(DialogButton::new(rotulo, acao, ButtonRole::Neutral));
    }

    let mut rascunho = vec![
        (
            "__dialog.label".to_string(),
            req.get::<Option<String>>("label")?.unwrap_or_default(),
        ),
        (
            "__dialog.max".to_string(),
            formata_numero(req.get::<Option<f64>>("max")?.unwrap_or(100.0)),
        ),
        // Sem `value`, o rascunho nasce vazio — e vazio é o indeterminado, que
        // o corpo desenha como `spinner`. É o default certo: quem abre um
        // progresso quase nunca sabe o primeiro número ainda.
        (
            "__dialog.progresso".to_string(),
            req.get::<Option<f64>>("value")?
                .map(formata_numero)
                .unwrap_or_default(),
        ),
        // A escala 0–100 que a barra desenha; vazia é o indeterminado. Nasce
        // junto porque o corpo a lê no primeiro quadro — ver
        // `builtins::progress_dialog`.
        (
            "__dialog.pct".to_string(),
            match (
                req.get::<Option<f64>>("value")?,
                req.get::<Option<f64>>("max")?,
            ) {
                (Some(v), Some(m)) if m > 0.0 => formata_numero((v / m * 100.0).clamp(0.0, 100.0)),
                (Some(v), None) => formata_numero(v.clamp(0.0, 100.0)),
                _ => String::new(),
            },
        ),
    ];
    if let Some(t) = req.get::<Option<String>>("busy_label")? {
        rascunho.push(("__dialog.indeterminado".to_string(), t));
    }

    Ok(PedidoDeDialogo {
        spec,
        resume_key: None,
        rascunho,
    })
}

/// Escreve um `f64` como o Luau o escreveria: sem o `.0` quando é inteiro.
/// `min=0` virando `"0"` e não `"0.0"` importa porque quem lê é o `spinbox`,
/// e ele deduz as casas decimais do texto do `step` (ver `builtins::spin_box`).
fn formata_numero(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// Constrói o [`FileDialogSpec`] a partir do pedido `open_file`/`open_files`/
/// `save_file`/`pick_folder(opts)` do prelúdio. `mode` decide o método de
/// `rfd::AsyncFileDialog` chamado em [`crate::file_dialog::run`];
/// `filters` é um array Lua de `{ name = "...", extensions = {"png", ...} }`,
/// ausente/vazio se não informado.
fn build_file_dialog(req: &Table) -> mlua::Result<FileDialogSpec> {
    let mode = match req.get::<Option<String>>("mode")?.as_deref() {
        Some("open_multiple") => FileDialogMode::OpenMultiple,
        Some("save") => FileDialogMode::Save,
        Some("directory") => FileDialogMode::Directory,
        _ => FileDialogMode::Open,
    };
    let title = req.get::<Option<String>>("title")?;
    let starting_dir = req.get::<Option<String>>("starting_dir")?;
    let default_name = req.get::<Option<String>>("default_name")?;
    let filters = match req.get::<Option<Table>>("filters")? {
        Some(list) => list
            .sequence_values::<Table>()
            .map(|f| {
                let f = f?;
                let name: String = f.get("name")?;
                let extensions = match f.get::<Option<Table>>("extensions")? {
                    Some(exts) => exts
                        .sequence_values::<String>()
                        .collect::<mlua::Result<Vec<_>>>()?,
                    None => Vec::new(),
                };
                Ok(FileFilter { name, extensions })
            })
            .collect::<mlua::Result<Vec<_>>>()?,
        None => Vec::new(),
    };
    Ok(FileDialogSpec {
        mode,
        title,
        starting_dir,
        default_name,
        filters,
    })
}

/// O que `abort_controller()` devolve: o lado que cancela de um `fetch`.
struct AbortCtl(crate::component::AbortHandle);

impl mlua::UserData for AbortCtl {
    fn add_methods<M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        // `ctrl:abort()` — todo `fetch` que usa este controle termina com
        // `ok = false` e `error = "cancelado"`.
        methods.add_method("abort", |_, this, ()| {
            this.0.abort();
            Ok(())
        });
        methods.add_method("aborted", |_, this, ()| Ok(this.0.is_aborted()));
    }
}

/// `abort_controller()` e `clear_cookies(host?)`.
/// O global `audio`: controla um `audio` pelo `name` (ver [`crate::audio`]).
fn install_audio(luau: &Lua) -> mlua::Result<()> {
    let t = luau.create_table()?;
    let f = |luau: &Lua, t: &Table, nome: &str, f: fn(&str)| -> mlua::Result<()> {
        t.set(
            nome,
            luau.create_function(move |_, n: String| {
                f(&n);
                Ok(())
            })?,
        )
    };
    f(luau, &t, "play", crate::audio::play)?;
    f(luau, &t, "pause", crate::audio::pause)?;
    f(luau, &t, "toggle", crate::audio::toggle)?;
    f(luau, &t, "stop", crate::audio::stop)?;
    t.set(
        "seek",
        luau.create_function(|_, (n, s): (String, f64)| {
            crate::audio::seek(&n, s);
            Ok(())
        })?,
    )?;
    t.set(
        "volume",
        luau.create_function(|_, (n, v): (String, f32)| {
            crate::audio::set_volume(&n, v);
            Ok(())
        })?,
    )?;
    t.set(
        "position",
        luau.create_function(|_, n: String| Ok(crate::audio::status(&n).posicao))?,
    )?;
    t.set(
        "duration",
        luau.create_function(|_, n: String| Ok(crate::audio::status(&n).duracao))?,
    )?;
    t.set(
        "playing",
        luau.create_function(|_, n: String| Ok(crate::audio::status(&n).tocando))?,
    )?;
    t.set(
        "error",
        luau.create_function(|_, n: String| Ok(crate::audio::status(&n).erro))?,
    )?;
    t.set(
        "available",
        luau.create_function(|_, ()| Ok(crate::audio::compilado()))?,
    )?;
    luau.globals().set("audio", t)?;
    Ok(())
}

/// O global `video`: controla um `video` pelo `name` (ver [`crate::video`]).
fn install_video(luau: &Lua) -> mlua::Result<()> {
    use crate::video;
    let t = luau.create_table()?;
    for (nome, f) in [
        ("play", video::play as fn(&str)),
        ("pause", video::pause),
        ("toggle", video::toggle),
        ("stop", video::stop),
        ("next_audio", video::next_audio),
        ("toggle_subtitles", video::toggle_subtitles),
    ] {
        t.set(
            nome,
            luau.create_function(move |_, n: String| {
                f(&n);
                Ok(())
            })?,
        )?;
    }
    t.set(
        "seek",
        luau.create_function(|_, (n, s, opts): (String, f64, Option<Table>)| {
            let relativo = opts.map_or(Ok(None), |o| o.get::<Option<bool>>("relative"))?;
            if relativo == Some(true) {
                video::skip(&n, s);
            } else {
                video::seek(&n, s);
            }
            Ok(())
        })?,
    )?;
    // Relativos: somam ao que está valendo.
    t.set(
        "volume_by",
        luau.create_function(|_, (n, quanto): (String, f64)| {
            video::volume_by(&n, quanto);
            Ok(())
        })?,
    )?;
    t.set(
        "subtitle_delay_by",
        luau.create_function(|_, (n, quanto): (String, f64)| {
            video::subtitle_delay_by(&n, quanto);
            Ok(())
        })?,
    )?;
    t.set(
        "speed_by",
        luau.create_function(|_, (n, passos): (String, i32)| {
            video::speed_by(&n, passos);
            Ok(())
        })?,
    )?;
    // Uma lista fechada: um nome errado é erro, e não um campo que não faz nada.
    t.set(
        "set",
        luau.create_function(|_, (n, campos): (String, Table)| {
            for par in campos.pairs::<String, Value>() {
                let (campo, v) = par?;
                let numero = || {
                    // O `mlua` entrega `2` como inteiro, que o `as_f64` não lê.
                    let inteiro = v.as_i64().map(|i| i as f64);
                    v.as_f64().or(inteiro).ok_or_else(|| {
                        mlua::Error::runtime(format!("video.set: {campo} é um número"))
                    })
                };
                let booleano = || {
                    v.as_boolean().ok_or_else(|| {
                        mlua::Error::runtime(format!("video.set: {campo} é true ou false"))
                    })
                };
                match campo.as_str() {
                    "volume" => video::set_volume(&n, numero()?),
                    "speed" => video::set_speed(&n, numero()?),
                    "subtitle_delay" => video::set_subtitle_delay(&n, numero()?),
                    "subtitle_encoding" => {
                        let qual = v.to_string()?;
                        video::set_subtitle_encoding(&n, &qual);
                    }
                    "muted" => video::set_muted(&n, booleano()?),
                    "loop" => video::set_loop(&n, booleano()?),
                    _ => {
                        return Err(mlua::Error::runtime(format!(
                            "video.set não conhece {campo:?}; os aceitos: volume, muted, speed, loop, subtitle_delay, subtitle_encoding"
                        )));
                    }
                }
            }
            Ok(())
        })?,
    )?;
    t.set(
        "select",
        luau.create_function(|luau, (n, tipo, id): (String, String, Value)| {
            // `legenda(null)` no markup entrega o nulo do JSON, e não um `nil`.
            let id: Option<i64> = match id {
                Value::LightUserData(p) if p.0.is_null() => None,
                id => luau.unpack(id)?,
            };
            video::select(&n, &tipo, id).map_err(mlua::Error::runtime)
        })?,
    )?;
    t.set(
        "add_subtitle",
        luau.create_function(|_, (n, arquivo, opts): (String, String, Option<Table>)| {
            let mut l = video::Legenda::default();
            if let Some(o) = opts {
                l.titulo = o.get("title")?;
                l.idioma = o.get("lang")?;
                l.codificacao = o.get("encoding")?;
                l.selecionar = o.get::<Option<bool>>("select")?.unwrap_or(true);
            }
            video::add_subtitle(&n, &arquivo, l);
            Ok(())
        })?,
    )?;
    t.set(
        "state",
        luau.create_function(|luau, n: String| {
            let e = video::retrato(&n).map(|r| r.estado);
            luau.to_value(&e.unwrap_or_else(|| video::estado_ocioso("")))
        })?,
    )?;
    t.set(
        "tracks",
        luau.create_function(|luau, n: String| luau.to_value(&video::tracks(&n)))?,
    )?;
    // `true`, ou `false` e o que falta.
    t.set(
        "available",
        luau.create_function(|_, ()| {
            Ok(match video::available() {
                Ok(()) => (true, None),
                Err(e) => (false, Some(e)),
            })
        })?,
    )?;
    luau.globals().set("video", t)?;
    Ok(())
}

/// As funções cruas do catálogo (ver [`crate::i18n`]); o prelúdio monta o global
/// `i18n` em cima delas, porque a locale ativa mora no `ctx`, que só o Luau enxerga.
fn install_i18n(luau: &Lua) -> mlua::Result<()> {
    let g = luau.globals();
    g.set(
        "__i18n_t",
        luau.create_function(
            |_,
             (locale, chave, args): (
                String,
                String,
                Option<std::collections::HashMap<String, String>>,
            )| {
                Ok(crate::i18n::translate(
                    &locale,
                    &chave,
                    &args.unwrap_or_default(),
                ))
            },
        )?,
    )?;
    g.set(
        "__i18n_tr",
        luau.create_function(|_, (locale, source): (String, String)| {
            Ok(crate::i18n::translate_source(&locale, &source))
        })?,
    )?;
    g.set(
        "__i18n_load",
        luau.create_function(|_, (locale, json): (String, String)| {
            crate::i18n::load_json(&locale, &json).map_err(mlua::Error::RuntimeError)
        })?,
    )?;
    g.set(
        "__i18n_available",
        luau.create_function(|_, ()| Ok(crate::i18n::available()))?,
    )?;
    // Define a locale ativa do processo e a espalha para todas as janelas (cada janela é um
    // motor isolado, com o próprio `__locale`). Devolve a locale que ficou, ou nil.
    g.set(
        "__i18n_activate",
        luau.create_function(|_, pedida: String| {
            let Some(l) = crate::i18n::set_active(&pedida) else {
                return Ok(None);
            };
            #[cfg(not(target_arch = "wasm32"))]
            crate::external::sender().send(crate::widget::EngineMessage::LocaleChanged(l.clone()));
            Ok(Some(l))
        })?,
    )?;
    // A locale de reserva de uma janela sem `__locale` próprio: a ativa do processo, senão a
    // padrão — a MESMA cadeia do `{t(…)}` do markup (não a do sistema, que só semeia a partida).
    g.set(
        "__i18n_fallback",
        luau.create_function(|_, ()| {
            Ok(crate::i18n::active().or_else(crate::i18n::default_locale))
        })?,
    )?;
    g.set(
        "__i18n_best",
        luau.create_function(|_, pedida: String| Ok(crate::i18n::best_match(&pedida)))?,
    )?;
    g.set(
        "__i18n_system",
        luau.create_function(|_, ()| Ok(crate::i18n::system_locale()))?,
    )?;
    g.set(
        "__i18n_num",
        luau.create_function(|_, (locale, v, casas): (String, f64, Option<usize>)| {
            Ok(crate::i18n::formata_numero(&locale, v, casas.unwrap_or(0)))
        })?,
    )?;
    g.set(
        "__i18n_date",
        luau.create_function(|_, (locale, v): (String, String)| {
            Ok(crate::i18n::formata_data(&locale, &v))
        })?,
    )?;
    Ok(())
}

fn install_rede(luau: &Lua) -> mlua::Result<()> {
    let novo = luau.create_function(|_, ()| Ok(AbortCtl(crate::component::AbortHandle::new())))?;
    luau.globals().set("abort_controller", novo)?;
    let limpa = luau.create_function(|_, host: Option<String>| {
        #[cfg(not(target_arch = "wasm32"))]
        crate::net::limpa_cookies(host.as_deref());
        #[cfg(target_arch = "wasm32")]
        let _ = host;
        Ok(())
    })?;
    luau.globals().set("clear_cookies", limpa)?;
    Ok(())
}

/// Constrói o [`WindowSpec`] a partir do pedido `open_window(opts)` do prelúdio.
/// A fonte é `file` (caminho de template) ou `component` (nome já registrado no
/// motor de origem, resolvido para o arquivo em `run_on_owner`). `title`,
/// `width`/`height`/`size`, `resizable` e `decorations` são opcionais. Sempre
/// local: uma janela nova nunca carrega nada de uma URL.
fn build_window_spec(lua: &Lua, req: &Table) -> mlua::Result<crate::component::WindowSpec> {
    use crate::component::WindowSpec;
    if req.get::<Option<String>>("webview_url")?.is_some() {
        return Err(mlua::Error::RuntimeError(
            "open_window: `webview_url` não existe mais — o Glacier só abre telas locais".into(),
        ));
    }
    let mut spec = match (
        req.get::<Option<String>>("file")?,
        req.get::<Option<String>>("component")?,
    ) {
        (Some(file), _) => WindowSpec::file(file),
        (None, Some(name)) => WindowSpec::named(name),
        (None, None) => {
            return Err(mlua::Error::RuntimeError(
                "open_window: informe `file` (caminho) ou `component` (nome registrado)".into(),
            ));
        }
    };
    if let Some(title) = req.get::<Option<String>>("title")? {
        spec = spec.title(title);
    }
    if let (Some(w), Some(h)) = (
        req.get::<Option<f32>>("width")?,
        req.get::<Option<f32>>("height")?,
    ) {
        spec = spec.size(w, h);
    } else if let Some(par) = req.get::<Option<String>>("size")? {
        // `size = "420 300"`: o mesmo par do `size` do markup.
        match crate::parser::parse_size_pair(&par) {
            Some((w, h)) => spec = spec.size(w, h),
            None => {
                return Err(mlua::Error::RuntimeError(format!(
                    "open_window: size=\"{par}\" não é um par de números (ex.: \"420 300\")"
                )));
            }
        }
    }
    if let Some(resizable) = req.get::<Option<bool>>("resizable")? {
        spec = spec.resizable(resizable);
    }
    if let Some(decorations) = req.get::<Option<bool>>("decorations")? {
        spec = spec.decorations(decorations);
    }
    // `data = { chave = valor, ... }`: semeia o contexto da nova janela. Cada
    // valor é convertido pela mesma regra de `ctx.foo = ...` (o tipo vai junto;
    // tabelas viram JSON); `nil` é ignorado.
    if let Some(data) = req.get::<Option<Table>>("data")? {
        for pair in data.pairs::<String, Value>() {
            let (key, value) = pair?;
            if let Some((texto, tag)) = luau_value_to_ctx(lua, &value) {
                spec = match tag {
                    None => spec.with_data(key, texto),
                    Some(tag) => {
                        spec.with_value(key, crate::ctx_types::Value::de_entrada(&texto, Some(tag)))
                    }
                };
            }
        }
    }
    Ok(spec)
}

/// Constrói o [`ToastSpec`] a partir do pedido `toast(opts)` do prelúdio.
/// `kind` = "success"/"warning"/"error"/"info" (default info); `title` opcional.
fn build_toast(req: &Table) -> mlua::Result<crate::toasts::ToastSpec> {
    use crate::toasts::{ToastKind, ToastSpec};
    let message: String = req.get::<Option<String>>("message")?.unwrap_or_default();
    let kind = match req.get::<Option<String>>("kind")?.as_deref() {
        Some("success") => ToastKind::Success,
        Some("warning") => ToastKind::Warning,
        Some("error") => ToastKind::Error,
        _ => ToastKind::Info,
    };
    let mut spec = ToastSpec::new(kind, message);
    if let Some(title) = req.get::<Option<String>>("title")? {
        spec = spec.with_title(title);
    }
    Ok(spec)
}

/// Constrói uma [`NotificationSpec`] a partir da tabela pedida por `notify(opts)`
/// na camada Luau: `{ title?, body?, app_name?, icon? }` — todos opcionais (o
/// prelúdio normaliza uma string única para `body`).
fn build_notification(req: &Table) -> mlua::Result<crate::component::NotificationSpec> {
    Ok(crate::component::NotificationSpec {
        title: req.get::<Option<String>>("title")?.unwrap_or_default(),
        body: req.get::<Option<String>>("body")?.unwrap_or_default(),
        app_name: req.get::<Option<String>>("app_name")?,
        icon: req.get::<Option<String>>("icon")?,
    })
}

/// Converte um [`Value`] Luau na string que o contexto do motor guarda.
/// Ver [`luau_value_to_ctx`], que também devolve o tipo.
fn luau_value_to_string(lua: &Lua, v: &Value) -> Option<String> {
    luau_value_to_ctx(lua, v).map(|(texto, _)| texto)
}

/// Converte um [`Value`] Luau no texto que o contexto do motor guarda e no **tipo**
/// com que o script o escreveu (ver [`crate::ctx_types`]).
///
/// `true`/`false` viram `"true"`/`"false"` com a tag `Bool`; um número vira o
/// texto canônico (`3`, `3.5`, `1e300`) com a tag `Number`; `NaN` e `±inf` não têm
/// representação e devolvem `None`. `nil` devolve `None` para não sobrescrever
/// chaves com valor vazio à toa. Uma **tabela** é serializada via `json.encode` por
/// baixo (o mesmo caminho que `json` expõe ao script) — `ctx.foo = {1,2,3}`
/// grava `"[1,2,3]"` em vez de desaparecer; uma tabela com função/thread/userdata
/// dentro ainda falha (devolve `None`, e quem chama loga o motivo — ver
/// [`LuauComponent::sync_from_luau`]). Uma string fica string (sem tag).
fn luau_value_to_ctx(lua: &Lua, v: &Value) -> Option<(String, Option<Tag>)> {
    match v {
        Value::Nil => None,
        Value::Boolean(b) => Some((b.to_string(), Some(Tag::Bool))),
        Value::Integer(i) => Some((numero_para_texto(*i as f64)?, Some(Tag::Number))),
        Value::Number(n) => Some((numero_para_texto(*n)?, Some(Tag::Number))),
        Value::String(s) => Some((s.to_string_lossy(), None)),
        Value::Table(t) => Some((table_to_json(lua, t)?, Some(Tag::Json))),
        _ => None,
    }
}

/// As chaves JSON do `ctx`, preguiçosas.
///
/// Decodificar uma lista de 10 000 itens para o Luau (e recodificá-la ao fim do
/// turno para saber se mudou) custa centenas de milissegundos — e custaria a CADA
/// evento, mexesse o handler na lista ou não. Por isso uma chave `Json` não vai
/// para a tabela `ctx` no começo do turno: fica pendente no espelho (`JsonState`) e
/// só vira tabela no primeiro acesso do script a `ctx.chave`. No fim do turno só as
/// materializadas são recodificadas; as outras ficam exatamente como estavam.
///
/// **Memória.** O espelho não copia a lista: divide o valor com o contexto enquanto o
/// turno dura e o solta no fim. Só uma chave que o contexto guarda como texto (e que
/// ninguém interpretou ainda) tem o texto copiado, uma vez por versão.
#[derive(Default)]
struct JsonState {
    /// `chave → entrada`, uma por chave JSON do contexto.
    chaves: HashMap<String, EntradaJson>,
    /// As chaves que são lista ou objeto para a tela e texto para o script: os campos de
    /// `app_store` que um ViewModel publica (`vm.lista` é o JSON em texto).
    em_texto: std::collections::HashSet<String>,
}

/// Uma chave JSON do `ctx`: a versão dela, a tabela decodificada (se já houve
/// acesso a esta versão) e se ela ainda está pendente neste turno.
struct EntradaJson {
    /// A versão da chave no contexto (ver `ContextMap::versao`).
    versao: u64,
    /// De onde sai a tabela, se o script pedir a chave.
    fonte: FonteJson,
    /// A tabela decodificada. Reusa o mesmo objeto Luau enquanto a versão for
    /// a mesma, mantendo referências válidas entre turnos.
    tabela: Option<Table>,
    /// `true` = o script ainda não leu nem escreveu `ctx.chave` neste turno.
    pendente: bool,
}

/// O conteúdo de uma chave JSON à espera de virar tabela.
enum FonteJson {
    /// A lista ou o objeto, dividido com o contexto.
    Valor(std::sync::Arc<serde_json::Value>),
    /// O contexto a guarda como texto, ainda não interpretado.
    Texto(String),
    /// Nada guardado: a tabela já existe, ou o turno acabou.
    Solta,
}

impl FonteJson {
    fn de(data: &crate::ContextMap, chave: &str) -> Self {
        match data.container_pronto(chave) {
            Some(v) => FonteJson::Valor(v.clone()),
            None => FonteJson::Texto(data.get(chave).cloned().unwrap_or_default()),
        }
    }
}

/// Dá à tabela `ctx` o `__index` que materializa uma chave JSON pendente no primeiro
/// acesso, e o `__newindex` que, quando o script a sobrescreve (ou apaga) sem ler,
/// a tira das pendentes. Chaves comuns nunca passam por aqui (já estão na tabela).
fn instalar_ctx_preguicoso(
    lua: &Lua,
    ctx: &Table,
    estado: &Rc<RefCell<JsonState>>,
) -> mlua::Result<()> {
    let mt = lua.create_table()?;
    let e = estado.clone();
    mt.set(
        "__index",
        lua.create_function(move |lua, (t, k): (Table, Value)| {
            let Value::String(k) = k else {
                return Ok(Value::Nil);
            };
            let mut st = e.borrow_mut();
            let Some(entrada) = st.chaves.get_mut(k.to_str()?.as_ref()) else {
                return Ok(Value::Nil);
            };
            // O nulo (`T? = null`) é `nil` para o script, e continua pendente: a chave
            // existe, só não tem valor.
            let nulo = matches!(&entrada.fonte, FonteJson::Texto(t) if t.is_empty());
            if !entrada.pendente || nulo {
                return Ok(Value::Nil);
            }
            entrada.pendente = false;
            let tabela = match &entrada.tabela {
                Some(tab) => Some(tab.clone()),
                None => match &entrada.fonte {
                    FonteJson::Valor(v) => value_to_table(lua, v),
                    FonteJson::Texto(t) => json_to_table(lua, t),
                    FonteJson::Solta => None,
                },
            };
            match tabela {
                Some(tab) => {
                    entrada.tabela = Some(tab.clone());
                    entrada.fonte = FonteJson::Solta;
                    t.raw_set(k, tab.clone())?;
                    Ok(Value::Table(tab))
                }
                None => {
                    let s = lua.create_string(match &entrada.fonte {
                        FonteJson::Texto(t) => t.as_str(),
                        _ => "",
                    })?;
                    t.raw_set(k, s.clone())?;
                    Ok(Value::String(s))
                }
            }
        })?,
    )?;
    let e = estado.clone();
    mt.set(
        "__newindex",
        lua.create_function(move |_, (t, k, v): (Table, Value, Value)| {
            if let Value::String(s) = &k
                && let Some(entrada) = e.borrow_mut().chaves.get_mut(s.to_str()?.as_ref())
            {
                entrada.pendente = false;
            }
            t.raw_set(k, v)
        })?,
    )?;
    ctx.set_metatable(Some(mt))?;
    // As que ainda não estão na tabela: um `pairs(ctx)` do prelúdio (`app_reset`,
    // `open_dialog`) não as veria.
    let e = estado.clone();
    lua.globals().set(
        "__glacier_ctx_pendentes",
        lua.create_function(move |lua, ()| {
            let st = e.borrow();
            lua.create_sequence_from(
                st.chaves
                    .iter()
                    .filter(|(_, entrada)| entrada.pendente)
                    .map(|(chave, _)| chave.as_str()),
            )
        })?,
    )?;
    Ok(())
}

/// O metatable que marca uma tabela como **objeto** JSON (`json.object`), no registry.
const OBJECT_MT: &str = "glacier.json_object";

/// `true` se `t` tem o metatable de `mark` (array do `mlua` ou o de objeto nosso).
fn tem_marca(t: &Table, marca: &Table) -> bool {
    t.metatable()
        .is_some_and(|m| m.to_pointer() == marca.to_pointer())
}

/// [`table_to_json`] exposta para dentro do crate: é como [`crate::viewmodel`] lê um
/// padrão de lista/objeto do `.vm.luau` — pelo mesmo caminho (e com as mesmas regras
/// de "tabela vazia é `[]`") que o `ctx` usa.
pub(crate) fn json_de_tabela(lua: &Lua, t: &Table) -> Option<String> {
    table_to_json(lua, t)
}

/// O JSON compacto de uma tabela do `ctx`, ou `None` se ela tem função/thread/
/// userdata dentro (ou ciclo).
///
/// Uma tabela **vazia sem marca** vira `[]` (e não `{}`): no `ctx` ninguém quer um
/// "objeto vazio", e a lista vazia é o caso comum; `json.object({})` é que dá `{}`.
/// Uma tabela marcada como array mas que ganhou chaves que não são sequência
/// (`ctx.x.foo = 1`) vira objeto — a marca não pode produzir um JSON que perde o dado.
fn table_to_json(lua: &Lua, t: &Table) -> Option<String> {
    serde_json::to_string(&table_to_value(lua, t)?).ok()
}

/// [`table_to_json`] sem o texto: o valor, com as mesmas regras.
fn table_to_value(lua: &Lua, t: &Table) -> Option<serde_json::Value> {
    let objeto = lua
        .named_registry_value::<Table>(OBJECT_MT)
        .ok()
        .is_some_and(|mt| tem_marca(t, &mt));
    if t.is_empty() && !objeto {
        return Some(serde_json::Value::Array(Vec::new()));
    }
    let array = tem_marca(t, &lua.array_metatable());
    let misto = array && t.raw_len() == 0 && !t.is_empty();
    let opts = mlua::DeserializeOptions::new().detect_mixed_tables(misto);
    lua.from_value_with(Value::Table(t.clone()), opts).ok()
}

/// A tabela Luau que o texto JSON `texto` descreve — o caminho do `json.decode`
/// (arrays com a marca, `null` vira `nil`). Um **objeto** de topo ganha a marca de
/// objeto, para um `{}` vazio voltar `{}` e não `[]`. `None` se não for JSON, ou se
/// for um escalar (a tag `Json` só guarda tabelas).
fn json_to_table(lua: &Lua, texto: &str) -> Option<Table> {
    value_to_table(lua, &serde_json::from_str(texto).ok()?)
}

/// [`json_to_table`] a partir do valor já interpretado.
fn value_to_table(lua: &Lua, v: &serde_json::Value) -> Option<Table> {
    let opts = mlua::SerializeOptions::new()
        .serialize_none_to_null(false)
        .serialize_unit_to_null(false);
    let Value::Table(t) = lua.to_value_with(v, opts).ok()? else {
        return None;
    };
    if v.is_object() {
        let mt = lua.named_registry_value::<Table>(OBJECT_MT).ok()?;
        t.set_metatable(Some(mt)).ok()?;
    }
    Some(t)
}

/// Chave (no registry do interpretador) da tabela que cacheia os módulos já
/// carregados por `require` — o equivalente ao `package.loaded` do Luau padrão,
/// mas privado ao motor.
const LOADED_KEY: &str = "glacier.loaded";

/// O arquivo que `require(modname)` carregaria a partir de `base`, no disco.
pub(crate) fn arquivo_do_require(base: &Path, modname: &str) -> Option<PathBuf> {
    resolve_module(modname, &module_roots(base), &DiskAssets)
}

/// Diretórios onde `require` procura módulos, em ordem de prioridade, a partir
/// de `base_file` — o **script externo** (`script(src)`) quando há um, senão o
/// próprio template (script inline):
///
/// 1. o diretório de `base_file`;
/// 2. um subdiretório `lib/` dele (convenção para código compartilhado);
/// 3. cada caminho em `GLACIER_LUAU_PATH` (separados por `:`), para bibliotecas
///    fora da árvore do template.
///
/// Ancorar no diretório do *script* (e não no do template) é o que permite
/// separar `views/` de `views/scripts/` e ainda `require("net/api")` relativo ao
/// script.
fn module_roots(base_file: &Path) -> Vec<PathBuf> {
    let base = base_file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let mut roots = vec![base.clone(), base.join("lib")];
    if let Ok(extra) = std::env::var("GLACIER_LUAU_PATH") {
        roots.extend(
            extra
                .split(':')
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
        );
    }
    roots
}

/// Normaliza um `modname` de `require(...)` para uma string de caminho
/// relativo. Aceita ponto (`"net.http_client"`) OU barra (`"net/http_client"`)
/// como separador de pacote — como sempre — e agora também um ou mais
/// prefixos `./`/`../` de navegação explícita (estilo Node.js/Lua padrão), que
/// NÃO sofrem a conversão ponto→barra (só o restante da string sofre). Nenhum
/// nome de pacote legítimo começa com `.`, então os dois estilos nunca colidem.
fn normalize_modname(modname: &str) -> String {
    let mut prefix = String::new();
    let mut rest = modname;
    loop {
        if let Some(r) = rest.strip_prefix("../") {
            prefix.push_str("../");
            rest = r;
        } else if let Some(r) = rest.strip_prefix("./") {
            rest = r;
        } else {
            break;
        }
    }
    format!("{prefix}{}", rest.replace('.', "/"))
}

/// Resolve o nome de módulo `a.b.c` (ou `a/b/c`, opcionalmente prefixado por
/// `./`/`../`) para um arquivo `.luau`, testando `a/b/c.luau` e depois
/// `a/b/c/init.luau` em cada raiz, na ordem.
fn resolve_module(modname: &str, roots: &[PathBuf], assets: &dyn AssetSource) -> Option<PathBuf> {
    let rel = normalize_modname(modname);
    for ext in &["luau", "lua"] {
        for root in roots {
            let file = normalize_key(&root.join(format!("{rel}.{ext}")));
            if assets.exists(&file) {
                return Some(PathBuf::from(file));
            }
            let init = normalize_key(&root.join(&rel).join(format!("init.{ext}")));
            if assets.exists(&init) {
                return Some(PathBuf::from(init));
            }
        }
    }

    None
}

pub(crate) use crate::asset_source::normalize_key;

/// O módulo de uma biblioteca não baixada: qualquer campo é uma função que erra com
/// `msg`.
fn modulo_ausente(lua: &Lua, msg: String) -> mlua::Result<Value> {
    let falha = lua.create_function(move |_, _: mlua::MultiValue| -> mlua::Result<()> {
        Err(mlua::Error::runtime(msg.clone()))
    })?;
    let meta = lua.create_table()?;
    meta.set("__call", falha.clone())?;
    meta.set(
        "__index",
        lua.create_function(move |_, _: mlua::MultiValue| Ok(falha.clone()))?,
    )?;
    let modulo = lua.create_table()?;
    modulo.set_metatable(Some(meta))?;
    Ok(Value::Table(modulo))
}

/// Instala um `require` próprio no interpretador, com resolução **relativa ao
/// arquivo que chama `require`** (como Node.js/Lua padrão) — não ao diretório
/// de trabalho nem, para módulos aninhados, ao script de entrada. Isso permite
/// organizar módulos em pacotes (subpastas que se referenciam entre si por
/// nome nu, como irmãos) e navegação explícita para fora do pacote atual com
/// `./`/`../`, exatamente como um type-checker Luau externo (ex.: `luau-lsp`)
/// já resolve — então os dois concordam sem gambiarra de estrutura de arquivo.
///
/// Regras de resolução, para cada `require(modname)`:
/// - **Prefixo `./`/`../` explícito**: busca **só** relativo ao diretório do
///   arquivo chamador. Sem fallback — igual a um import relativo em qualquer
///   outra linguagem, que não existindo é erro, não procura em outro lugar.
///   Erro se chamado de um contexto sem arquivo de origem (o script de nível
///   superior do componente, cujo chunk nunca tem nome `@arquivo` — ver
///   [`LuauComponent::build`]).
/// - **Nome nu** (sem prefixo): tenta primeiro o diretório do chamador (irmão
///   no mesmo pacote); se não achar, cai nas `roots` fixas de sempre (ver
///   [`module_roots`]: diretório do script de entrada, `lib/`,
///   `GLACIER_LUAU_PATH`) — mantém bibliotecas "globais" alcançáveis de
///   qualquer módulo aninhado, e é o único caminho disponível para requires
///   feitos direto do script de nível superior (que nunca tem "diretório do
///   chamador" próprio).
/// - **`@lib/modulo`**: só na biblioteca (ver [`crate::bibliotecas`]).
///
/// Como o módulo roda no **mesmo** interpretador do componente, ele enxerga o
/// prelúdio (`fetch`) e as globais — um client de rede importado pode chamar
/// `fetch` e suspender a corrotina da ação como qualquer código inline. Cada
/// módulo é carregado uma vez — o cache é por **caminho de arquivo resolvido**
/// (canonicalizado), não pela string pedida: a mesma string (ex.: `"types"`)
/// pode resolver a arquivos diferentes dependendo de quem chama, então a
/// identidade do cache tem que ser pelo arquivo, não pelo texto. O valor do
/// módulo é o que seu arquivo `return`a (uma tabela, por convenção); um módulo
/// sem `return` é cacheado como `true`.
fn install_module_system(
    luau: &Lua,
    roots: Vec<PathBuf>,
    assets: Arc<dyn AssetSource>,
) -> mlua::Result<()> {
    let cache = luau.create_table()?;
    luau.set_named_registry_value(LOADED_KEY, cache)?;

    let require = luau.create_function(move |luau, modname: String| {
        let is_explicit_relative = modname.starts_with("./") || modname.starts_with("../");

        // Diretório do chunk que está chamando require() agora (nível 1 acima
        // desta função nativa). `None` para o script de nível superior (seu
        // chunk se chama `<script:nome>`, sem prefixo `@`) — nesse caso só as
        // roots fixas se aplicam.
        let caller_dir: Option<PathBuf> = luau
            .inspect_stack(1, |dbg| {
                dbg.source()
                    .source
                    .as_ref()
                    .and_then(|s| s.strip_prefix('@').map(PathBuf::from))
            })
            .flatten()
            .and_then(|p| p.parent().map(Path::to_path_buf));

        let mut search: Vec<PathBuf> = Vec::new();
        if let Some(dir) = &caller_dir {
            search.push(dir.clone());
        }
        if is_explicit_relative {
            if caller_dir.is_none() {
                return Err(mlua::Error::runtime(format!(
                    "require('{modname}'): caminho relativo usado fora de um módulo com \
                     arquivo de origem (ex.: direto do script de nível superior)"
                )));
            }
        } else {
            search.extend(roots.iter().cloned());
        }

        // `@lib/modulo`: só na pasta da biblioteca, nunca no diretório do chamador.
        let mut pedido = modname.clone();
        if let Some((raizes, resto)) =
            crate::bibliotecas::raizes_do_modulo(&modname, assets.as_ref())
        {
            let lib = crate::bibliotecas::nome_no_href(&modname).unwrap_or_default();
            match crate::bibliotecas::estado(lib, assets.as_ref()) {
                crate::bibliotecas::Estado::Pronta => {
                    crate::bibliotecas::carrega_locales(lib, assets.as_ref());
                }
                crate::bibliotecas::Estado::Recusada(m) => {
                    return Err(mlua::Error::runtime(format!("require('{modname}'): {m}")));
                }
                crate::bibliotecas::Estado::Ausente => {
                    let msg = format!(
                        "require('{modname}'): a biblioteca `{lib}` não está em {}/{lib}; \
                         rode `glacier deps sync`",
                        crate::bibliotecas::raiz()
                    );
                    // A mesma tolerância do `link` (ver `confere_biblioteca`): em debug o
                    // script carrega, e o erro só vem de quem chamar algo do módulo.
                    if cfg!(debug_assertions) {
                        eprintln!("glacier-ui: {msg}");
                        return modulo_ausente(luau, msg);
                    }
                    return Err(mlua::Error::runtime(msg));
                }
            }
            (search, pedido) = (raizes, resto);
        }

        let path = resolve_module(&pedido, &search, assets.as_ref()).ok_or_else(|| {
            let procurados = search
                .iter()
                .map(|r| r.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            mlua::Error::runtime(format!(
                "módulo Luau '{modname}' não encontrado (procurado como \
                 '{rel}.luau' e '{rel}/init.luau' em: {procurados})",
                rel = normalize_modname(&pedido),
            ))
        })?;

        // Cache pela chave lógica resolvida (já normalizada por
        // `resolve_module`), não pela string pedida — ver docstring da função.
        // O `canonicalize` de antes não serve numa fonte embutida (sem disco).
        let cache_key = path.to_string_lossy().into_owned();

        let cache: Table = luau.named_registry_value(LOADED_KEY)?;
        match cache.get::<Value>(cache_key.as_str())? {
            Value::Nil => {}
            cached => return Ok(cached),
        }

        let src = assets.read_to_string(&cache_key).map_err(|e| {
            mlua::Error::runtime(format!(
                "falha ao ler módulo Luau '{modname}' ({}): {e}",
                path.display()
            ))
        })?;

        let value: Value = luau
            .load(src.as_ref())
            .set_name(format!("@{}", path.display()))
            .eval()?;
        // Módulo sem `return` explícito vira `true`, como no Luau padrão, para
        // não recarregar a cada chamada.
        let value = match value {
            Value::Nil => Value::Boolean(true),
            v => v,
        };
        cache.set(cache_key.as_str(), value.clone())?;
        Ok(value)
    })?;

    luau.globals().set("require", require)?;
    Ok(())
}

/// Instala o global `json` com `json.encode(value)` e `json.decode(str)`,
/// ponte para o `serde_json` via [`LuaSerdeExt`] do `mlua`. É o que permite ao
/// `script` consumir a resposta de um `fetch` (`json.decode(res.body)`) e
/// montar payloads/strings JSON que os templates iteram
/// (`ctx.lista = json.encode(t)`), sem um parser em Lua puro.
///
/// Mapeamento:
/// - `decode`: string JSON → [`serde_json::Value`] → tabela Luau (objetos viram
///   tabelas por chave; arrays, tabelas 1-indexadas; `null` vira `nil`).
/// - `encode`: valor Luau → [`serde_json::Value`] → string JSON. Uma tabela com
///   chaves `1..n` sequenciais vira array JSON; caso contrário, objeto. Uma
///   tabela **vazia** é ambígua e serializa como objeto `{}` — quem precisa de
///   `[]` para uma lista vazia deve tratar esse caso no próprio script.
fn install_json(luau: &Lua) -> mlua::Result<()> {
    let json = luau.create_table()?;

    let decode = luau.create_function(|luau, s: String| {
        let v: serde_json::Value = serde_json::from_str(&s)
            .map_err(|e| mlua::Error::runtime(format!("json.decode: {e}")))?;
        // `null` → `nil` (não o sentinel userdata `null` do mlua): campos
        // ausentes/Option None viram `nil` em Lua, para os checks `x ~= nil` /
        // `x and …` funcionarem. Sem isto, `json.decode('{"d":null}').d` seria um
        // userdata (truthy!) e quebraria (ex.: `string.gsub(d, …)` → "got
        // userdata"). `set_array_metatable` fica ligado (default) para arrays
        // seguirem marcados (round-trip / `json.array`).
        let opts = mlua::SerializeOptions::new()
            .serialize_none_to_null(false)
            .serialize_unit_to_null(false);
        luau.to_value_with(&v, opts)
    })?;

    let encode = luau.create_function(|luau, v: Value| {
        let json: serde_json::Value = luau
            .from_value(v)
            .map_err(|e| mlua::Error::runtime(format!("json.encode: {e}")))?;
        serde_json::to_string(&json).map_err(|e| mlua::Error::runtime(format!("json.encode: {e}")))
    })?;

    // `json.array(t)` marca `t` como ARRAY para o encode, resolvendo a ambiguidade
    // da tabela vazia: `json.encode({})` produz `{}` (objeto), mas
    // `json.encode(json.array({}))` produz `[]`. Necessário ao (re)encodar structs
    // com campos `Vec` que podem ficar vazios (ex.: reencodar um spec editado
    // cujo `watch_paths`/`domains` esvaziou) — sem isso o servidor recusaria o
    // `[]` esperado ao ver um `{}`. Tabelas vindas de `json.decode('[]')` já vêm
    // marcadas; isto é para arrays CRIADOS no Luau. Sem efeito em tabelas com
    // itens (já detectadas como array). Devolve a própria tabela (encadeável).
    let array = luau.create_function(|luau, t: Table| {
        t.set_metatable(Some(luau.array_metatable()))?;
        Ok(t)
    })?;

    // A marca de OBJETO: o metatable que diz "isto é um objeto JSON", mesmo
    // vazio (`json.object({})` → `{}`, enquanto uma tabela vazia sem marca vai
    // para o `ctx` como `[]`). Mora no registry para o Rust reconhecê-la.
    let object_mt = luau.create_table()?;
    luau.set_named_registry_value(OBJECT_MT, object_mt.clone())?;
    let object = luau.create_function(|luau, t: Table| {
        let mt: Table = luau.named_registry_value(OBJECT_MT)?;
        t.set_metatable(Some(mt))?;
        Ok(t)
    })?;
    // `tostring(t)` de uma tabela marcada devolve o JSON dela (e não uma chave nova
    // no dado: um método `t:to_string()` colidiria com um campo de mesmo nome).
    let tostring_json = luau.create_function(|luau, t: Table| {
        table_to_json(luau, &t)
            .ok_or_else(|| mlua::Error::runtime("tostring: tabela não serializável em JSON"))
    })?;
    object_mt.set("__tostring", tostring_json.clone())?;
    luau.array_metatable().set("__tostring", tostring_json)?;

    json.set("decode", decode)?;
    json.set("encode", encode)?;
    json.set("array", array)?;
    json.set("object", object)?;
    luau.globals().set("json", json)?;
    Ok(())
}

/// Caminho do arquivo de persistência de um componente: um `.json` por
/// componente sob `.glacier-storage/`, ao lado do arquivo que ancora
/// `require` (`module_base`, ver [`module_roots`]) — mesma convenção de
/// vizinhança que `lib/`. `name` é sanitizado (só `[A-Za-z0-9_-]`, resto vira
/// `_`) para nunca produzir um caminho fora do diretório esperado.
/// Raiz de gravação do global `storage`, definida pelo app hospedeiro (ver
/// [`set_storage_root`]). Quando presente, todos os motores do processo gravam
/// seus arquivos de `storage` sob esta pasta em vez de relativo ao diretório do
/// script — necessário quando os assets moram num diretório read-only (ex.: um
/// app empacotado que roda de `/usr/share`), onde o local legado não é
/// gravável. `OnceLock`: é config global do processo, semeada uma vez na
/// inicialização e compartilhada por todas as janelas.
static STORAGE_ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Define a raiz de gravação do global `storage` (ver [`STORAGE_ROOT`]). Chame
/// uma única vez, antes de subir os motores (o [`crate::GlacierDaemon`] a chama
/// a partir de `storage_dir`). Sem isto, `storage` mantém o comportamento
/// legado: grava em `.glacier-storage/` relativo ao diretório do script.
pub fn set_storage_root(path: PathBuf) {
    let _ = STORAGE_ROOT.set(path);
}

/// A raiz definida por [`set_storage_root`], se houver — o diretório de dados
/// do app. [`crate::GlacierUI::new`] a expõe ao markup e ao script na chave
/// `__data_dir`.
pub fn storage_root() -> Option<&'static std::path::Path> {
    STORAGE_ROOT.get().map(PathBuf::as_path)
}

/// O `storage` de um teste do `glacier test`: com uma pasta aqui, todo
/// `storage.get/set/remove` do processo vai para ela (o mesmo nome de arquivo,
/// noutra pasta). O runner troca a pasta a cada teste, então um teste não
/// herda o que outro gravou — nem estraga o `storage` de quem roda o app.
static TEST_STORAGE: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

pub(crate) fn set_test_storage(dir: Option<PathBuf>) {
    if let Ok(mut atual) = TEST_STORAGE.lock() {
        *atual = dir;
    }
}

/// O arquivo de `storage` que vale agora: o do teste em curso, se houver.
fn effective_storage_path(path: &Path) -> PathBuf {
    let teste = TEST_STORAGE.lock().ok().and_then(|d| d.clone());
    match (teste, path.file_name()) {
        (Some(dir), Some(nome)) => dir.join(nome),
        _ => path.to_path_buf(),
    }
}

/// Uma extensão da camada Lua registrada pelo **app hospedeiro**: recebe cada
/// VM Luau nova (uma por componente com `script`, em qualquer janela) e
/// instala nela globais/tabelas — a ponte de funções Rust para o `script`.
/// Um cliente SQLite (ver o exemplo `sqlite_crud`), um cofre de segredos, um
/// cliente gRPC: o que o app precisar expor.
///
/// Um closure `Fn(&mlua::Lua) -> mlua::Result<()>` já implementa este trait, e
/// é a forma usual de registrar; ver [`register_lua_extension`] e
/// [`crate::GlacierDaemon::lua_extension`].
pub trait LuaExtension: Send + Sync + 'static {
    /// Instala esta extensão numa VM Luau recém-criada. Roda **depois** dos
    /// globais do motor (`fetch`, `json`, `storage`, …) e **antes** do
    /// `script` do usuário, então o corpo de topo do script já enxerga o que
    /// ela expõe. Um `Err` aqui aborta a construção do componente com o mesmo
    /// erro de um `script` malformado — melhor que um componente
    /// meio-instalado.
    fn install(&self, lua: &mlua::Lua) -> mlua::Result<()>;
}

impl<F> LuaExtension for F
where
    F: Fn(&mlua::Lua) -> mlua::Result<()> + Send + Sync + 'static,
{
    fn install(&self, lua: &mlua::Lua) -> mlua::Result<()> {
        self(lua)
    }
}

/// Config de processo, no mesmo molde de [`STORAGE_ROOT`]: as extensões são
/// semeadas uma vez, na inicialização, e compartilhadas por todos os motores
/// (um por janela). `RwLock` e não `OnceLock` porque `register_lua_extension`
/// **acumula** — um app pode registrar várias pontes.
static LUA_EXTENSIONS: std::sync::RwLock<Vec<std::sync::Arc<dyn LuaExtension>>> =
    std::sync::RwLock::new(Vec::new());

/// Registra uma extensão da camada Lua (ver [`LuaExtension`]). Aplica-se a
/// **toda** VM Luau criada a partir daqui — inclusive as de janelas abertas
/// depois. Chame na inicialização, antes de subir os motores;
/// [`crate::GlacierDaemon::lua_extension`] é o atalho no builder.
///
/// Registrar a mesma extensão duas vezes a instala duas vezes — idempotência
/// é responsabilidade do app.
pub fn register_lua_extension(ext: impl LuaExtension) {
    if let Ok(mut lista) = LUA_EXTENSIONS.write() {
        lista.push(std::sync::Arc::new(ext));
    }
}

/// Instala, numa VM nova, todas as extensões registradas via
/// [`register_lua_extension`]. Chamado por [`LuauComponent::build`].
fn install_app_extensions(luau: &Lua) -> mlua::Result<()> {
    let lista = LUA_EXTENSIONS
        .read()
        .map_err(|_| mlua::Error::runtime("registro de extensões Lua envenenado"))?;
    for ext in lista.iter() {
        ext.install(luau)?;
    }
    Ok(())
}

/// Resolve o arquivo de `storage` de um componente. Quando `root` é `Some`
/// (raiz definida pelo app via [`set_storage_root`]), grava sob ela; senão,
/// mantém o comportamento legado: relativo ao diretório do script
/// (`module_base`). Recebe a raiz por parâmetro (resolvida do global no
/// call-site) em vez de ler o global aqui, para permanecer uma função pura,
/// testável sem tocar no [`STORAGE_ROOT`] (que é global do processo e só pode
/// ser semeado uma vez).
fn storage_path(module_base: &Path, name: &str, root: Option<&Path>) -> PathBuf {
    let base = match root {
        Some(root) => root.to_path_buf(),
        None => module_base
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    let safe: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    base.join(".glacier-storage").join(format!("{safe}.json"))
}

/// Lê o arquivo de persistência como um objeto JSON (vazio se ausente ou
/// corrompido — persistência é "best effort", não deve derrubar o script).
fn read_storage_file(path: &Path) -> serde_json::Map<String, serde_json::Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| match v {
            serde_json::Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default()
}

/// Grava o objeto JSON de volta no arquivo de persistência, criando o
/// diretório `.glacier-storage/` se necessário. Falhas de I/O são logadas,
/// não propagadas — `storage.set` não deveria poder derrubar um script.
fn write_storage_file(path: &Path, map: &serde_json::Map<String, serde_json::Value>) {
    if let Some(parent) = path.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        eprintln!(
            "[glacier-ui] storage: falha ao criar '{}': {}",
            parent.display(),
            e
        );
        return;
    }
    match serde_json::to_string_pretty(&serde_json::Value::Object(map.clone())) {
        Ok(s) => {
            if let Err(e) = std::fs::write(path, s) {
                eprintln!(
                    "[glacier-ui] storage: falha ao gravar '{}': {}",
                    path.display(),
                    e
                );
            }
        }
        Err(e) => eprintln!("[glacier-ui] storage: falha ao serializar: {}", e),
    }
}

/// Instala o global `storage` (`get`/`set`/`remove`), persistência local em
/// JSON análoga ao `localStorage` do browser — o que sobrevive a um restart
/// do processo (ao contrário de `ctx`, que é só memória). Cada chamada lê/
/// grava o arquivo inteiro (simples e correto para o volume de dados que um
/// `script` de UI guarda; não pensado para alta frequência/concorrência).
///
/// - `storage.get(key)`: devolve o valor guardado (qualquer tipo
///   JSON-serializável — string, número, booleano, tabela) ou `nil`.
/// - `storage.set(key, value)`: grava `value` sob `key`, sobrescrevendo.
/// - `storage.remove(key)`: apaga `key`, se existir.
fn install_storage(luau: &Lua, path: PathBuf) -> mlua::Result<()> {
    let storage = luau.create_table()?;

    let get_path = path.clone();
    let get = luau.create_function(move |luau, key: String| {
        let map = read_storage_file(&effective_storage_path(&get_path));
        match map.get(&key) {
            Some(v) => luau.to_value(v),
            None => Ok(Value::Nil),
        }
    })?;

    let set_path = path.clone();
    let set = luau.create_function(move |luau, (key, value): (String, Value)| {
        let set_path = effective_storage_path(&set_path);
        let mut map = read_storage_file(&set_path);
        let json: serde_json::Value = luau
            .from_value(value)
            .map_err(|e| mlua::Error::runtime(format!("storage.set: {e}")))?;
        map.insert(key, json);
        write_storage_file(&set_path, &map);
        Ok(())
    })?;

    let remove_path = path.clone();
    let remove = luau.create_function(move |_, key: String| {
        let remove_path = effective_storage_path(&remove_path);
        let mut map = read_storage_file(&remove_path);
        map.remove(&key);
        write_storage_file(&remove_path, &map);
        Ok(())
    })?;

    storage.set("get", get)?;
    storage.set("set", set)?;
    storage.set("remove", remove)?;
    luau.globals().set("storage", storage)?;
    Ok(())
}

/// Instala o global `write_file(path, conteúdo)` — escrita de arquivo local,
/// contraparte do `fetch("file://…")` (leitura). Ao contrário do `storage`
/// (JSON chaveado num arquivo que o glacier gerencia), este grava o conteúdo
/// literal no caminho dado pelo chamador, criando o diretório pai se preciso.
///
/// Síncrono (como o `storage`): escrita local é rápida e não justifica suspender
/// a corrotina. Nunca derruba o script — falha de I/O vira valor de retorno:
///
/// - sucesso: `write_file(path, txt)` → `true`
/// - falha:   `write_file(path, txt)` → `false, "mensagem"`
fn install_write_file(luau: &Lua) -> mlua::Result<()> {
    // `contents` é a string Luau como BYTES (`mlua::String`), não um `String` do Rust: uma string Luau
    // carrega qualquer byte, e exigir UTF-8 aqui recusava gravar um arquivo binário.
    let write_file = luau.create_function(|_, (path, contents): (String, mlua::String)| {
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return Ok((false, Some(e.to_string())));
        }
        match std::fs::write(&path, &*contents.as_bytes()) {
            Ok(()) => Ok((true, None)),
            Err(e) => Ok((false, Some(e.to_string()))),
        }
    })?;
    luau.globals().set("write_file", write_file)?;

    // `append_file(path, texto)` — irmão do `write_file`, mas ACRESCENTA em vez
    // de sobrescrever. Sem ele, um log em Luau só teria duas saídas ruins:
    // manter o arquivo inteiro em memória e reescrevê-lo a cada linha, ou
    // ler-modificar-gravar com `fetch("file://…")`, que suspende a corrotina —
    // veneno dentro de uma seção crítica. Mesma assinatura de retorno:
    // `(ok, erro?)`, e também cria os diretórios que faltarem.
    let append_file = luau.create_function(|_, (path, contents): (String, mlua::String)| {
        use std::io::Write;
        let path = PathBuf::from(path);
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Err(e) = std::fs::create_dir_all(parent)
        {
            return Ok((false, Some(e.to_string())));
        }
        let mut arquivo = match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            Ok(f) => f,
            Err(e) => return Ok((false, Some(e.to_string()))),
        };
        match arquivo.write_all(&contents.as_bytes()) {
            Ok(()) => Ok((true, None)),
            Err(e) => Ok((false, Some(e.to_string()))),
        }
    })?;
    luau.globals().set("append_file", append_file)?;

    // `read_file(path)` — a leitura SÍNCRONA e em bytes crus, contraparte do `write_file`. O
    // `fetch("file://…")` suspende a corrotina e entrega texto UTF-8 (ou base64, que o Luau não
    // decodifica sozinho); um arquivo binário precisava dos dois contornos. Devolve `conteúdo` ou
    // `nil, "mensagem"`.
    let read_file = luau.create_function(|lua, path: String| match std::fs::read(&path) {
        Ok(bytes) => Ok((Some(lua.create_string(&bytes)?), None)),
        Err(e) => Ok((None, Some(e.to_string()))),
    })?;
    luau.globals().set("read_file", read_file)?;

    // `base64.encode(bytes)` / `base64.decode(texto)` — a ponte entre um corpo JSON (texto) e bytes
    // crus: uma resposta da API que carrega um arquivo binário chega em base64, e o Luau não tinha como
    // voltar aos bytes para gravá-los. `decode` devolve `bytes` ou `nil, "mensagem"`.
    let base64 = luau.create_table()?;
    base64.set(
        "encode",
        luau.create_function(|_, bytes: mlua::String| {
            use base64::Engine as _;
            Ok(base64::prelude::BASE64_STANDARD.encode(&*bytes.as_bytes()))
        })?,
    )?;
    base64.set(
        "decode",
        luau.create_function(|lua, text: String| {
            use base64::Engine as _;
            let limpo: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            match base64::prelude::BASE64_STANDARD.decode(limpo) {
                Ok(bytes) => Ok((Some(lua.create_string(&bytes)?), None)),
                Err(e) => Ok((None, Some(format!("base64 inválido: {e}")))),
            }
        })?,
    )?;
    luau.globals().set("base64", base64)?;
    Ok(())
}

/// Grava `contents` em `dir/<nome>` **sem sobrescrever**: se o nome já existe, tenta `nome-1.ext`,
/// `nome-2.ext`… (perder um arquivo antigo por colisão de nome é o pior desfecho para uma chave).
/// No Unix o arquivo nasce `0600` (costuma ser uma credencial). Devolve o caminho gravado.
fn save_unique(dir: &std::path::Path, filename: &str, contents: &[u8]) -> std::io::Result<PathBuf> {
    use std::io::Write;
    // só o último componente: `../x` ou `/etc/x` não escapam da pasta
    let name = std::path::Path::new(filename)
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| !n.is_empty())
        .unwrap_or("download.txt");
    std::fs::create_dir_all(dir)?;
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.to_string(), String::new()),
    };
    for attempt in 0..1000u32 {
        let candidate = if attempt == 0 {
            dir.join(name)
        } else {
            dir.join(format!("{stem}-{attempt}{ext}"))
        };
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&candidate) {
            Ok(mut file) => {
                file.write_all(contents)?;
                return Ok(candidate);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "já existem 1000 arquivos com esse nome",
    ))
}

/// Instala o global `save_download(nome, conteúdo)`: grava na pasta **Downloads** do sistema, sem
/// diálogo e sem sobrescrever (ver `save_unique`). Síncrono, como o `write_file`.
///
/// - sucesso: `true, "/caminho/gravado"`
/// - falha:   `false, "mensagem"` — inclusive "sem pasta Downloads" (ambiente headless), caso em que o
///   chamador deve cair no `save_file` (diálogo).
fn install_save_download(luau: &Lua) -> mlua::Result<()> {
    let save_download =
        luau.create_function(|_, (filename, contents): (String, mlua::String)| {
            #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
            {
                let Some(dir) = dirs::download_dir() else {
                    return Ok((false, "o sistema não tem uma pasta Downloads".to_string()));
                };
                match save_unique(&dir, &filename, &contents.as_bytes()) {
                    Ok(path) => Ok((true, path.display().to_string())),
                    Err(e) => Ok((false, e.to_string())),
                }
            }
            #[cfg(any(target_arch = "wasm32", target_os = "android"))]
            {
                let _ = (filename, contents);
                Ok((false, "indisponível nesta plataforma".to_string()))
            }
        })?;
    luau.globals().set("save_download", save_download)?;
    Ok(())
}

/// Expõe `zip_dir(origem, destino)`: compacta a árvore de arquivos em
/// `origem` num `.zip` escrito direto em `destino`. Mesma assinatura de
/// retorno `(ok, erro?)` de `write_file`/`append_file`, e o mesmo raciocínio
/// pra ser **síncrono** (não suspende como `confirm()`/`fetch()`/
/// `open_file()`): é I/O local, não rede nem diálogo de usuário — zipar um
/// punhado de arquivos de texto não é lento o bastante pra justificar
/// suspensão.
///
/// Recebe o caminho FINAL já resolvido (não zipa "em algum lugar" pra depois
/// mover): mover um `.zip` pronto exigiria um primitivo binary-safe que não
/// existe hoje (`write_file` só aceita `String` Lua — precisa ser UTF-8
/// válido, o que um `.zip` não é). O chamador Lua típico já sabe o destino
/// de antemão (ex.: `pick_folder()` retomou com a pasta escolhida pelo
/// usuário) — zipar direto ali evita o passo de mover e o arquivo órfão que
/// sobraria se a cópia falhasse no meio.
fn install_zip_dir(luau: &Lua) -> mlua::Result<()> {
    let zip_dir =
        luau.create_function(|_, (source, dest): (String, String)| {
            match zip_directory(&source, &dest) {
                Ok(()) => Ok((true, None)),
                Err(e) => Ok((false, Some(e.to_string()))),
            }
        })?;
    luau.globals().set("zip_dir", zip_dir)?;
    Ok(())
}

/// Expõe `zip_write(destino, entradas)` e `zip_read(origem)`: criar e ler um
/// `.zip` de entradas de TEXTO, sem passar por diretório de staging. Síncronos,
/// pelo mesmo motivo de `zip_dir` (I/O local).
///
/// - `zip_write(destino, { { name = "a.yml", text = "…" }, … })` →
///   `(ok, erro?)`. A ordem do array é a ordem no `.zip`.
/// - `zip_read(origem)` → `{ ok = true, entries = { { name, dir, text? }, … } }`
///   ou `{ ok = false, error }`. `text` falta em diretório e em entrada que
///   não é UTF-8 válido; quem valida o conteúdo (quais nomes aceitar) é o
///   chamador, o motor só entrega o que está no arquivo.
fn install_zip_text(luau: &Lua) -> mlua::Result<()> {
    let write = luau.create_function(|_, (dest, entries): (String, mlua::Table)| {
        let mut list: Vec<(String, String)> = Vec::new();
        for entry in entries.sequence_values::<mlua::Table>() {
            let entry = entry?;
            list.push((entry.get("name")?, entry.get("text")?));
        }
        match zip_write_text(&dest, &list) {
            Ok(()) => Ok((true, None)),
            Err(e) => Ok((false, Some(e.to_string()))),
        }
    })?;
    luau.globals().set("zip_write", write)?;

    let read = luau.create_function(|luau, source: String| {
        let result = luau.create_table()?;
        match zip_read_text(&source) {
            Ok(entries) => {
                let list = luau.create_table()?;
                for (name, dir, text) in entries {
                    let entry = luau.create_table()?;
                    entry.set("name", name)?;
                    entry.set("dir", dir)?;
                    if let Some(text) = text {
                        entry.set("text", text)?;
                    }
                    list.push(entry)?;
                }
                result.set("ok", true)?;
                result.set("entries", list)?;
            }
            Err(e) => {
                result.set("ok", false)?;
                result.set("error", e)?;
            }
        }
        Ok(result)
    })?;
    luau.globals().set("zip_read", read)?;
    Ok(())
}

/// Grava `entries` (nome, texto) num `.zip` novo em `dest`, criando os
/// diretórios pais que faltarem.
fn zip_write_text(dest: &str, entries: &[(String, String)]) -> std::io::Result<()> {
    use std::io::Write;
    let dest_path = PathBuf::from(dest);
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&dest_path)?);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, text) in entries {
        zip.start_file(name, options)
            .map_err(std::io::Error::other)?;
        zip.write_all(text.as_bytes())?;
    }
    zip.finish().map_err(std::io::Error::other)?;
    Ok(())
}

/// Lê todas as entradas de `source`: `(nome, é_diretório, texto UTF-8?)`.
fn zip_read_text(source: &str) -> std::result::Result<Vec<(String, bool, Option<String>)>, String> {
    use std::io::Read;
    let file = std::fs::File::open(source).map_err(|e| format!("não consegui abrir o zip: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("zip inválido: {e}"))?;
    let mut out = Vec::with_capacity(zip.len());
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| format!("erro ao ler a entrada {i} do zip: {e}"))?;
        let name = entry.name().to_string();
        if entry.is_dir() {
            out.push((name, true, None));
            continue;
        }
        let mut bytes = Vec::new();
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("erro ao ler {name}: {e}"))?;
        out.push((name, false, String::from_utf8(bytes).ok()));
    }
    Ok(out)
}

/// Compacta `source` (diretório) num `.zip` em `dest`, criando os diretórios
/// pais de `dest` que faltarem — mesma conveniência de `write_file`.
fn zip_directory(source: &str, dest: &str) -> std::io::Result<()> {
    let dest_path = PathBuf::from(dest);
    if let Some(parent) = dest_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(&dest_path)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let base = Path::new(source);
    add_dir_recursive(base, base, &mut zip, options)?;
    zip.finish()?;
    Ok(())
}

/// Percorre `dir` recursivamente (relativo a `base`, que ancora os nomes
/// dentro do `.zip`), escrevendo uma entrada de arquivo por arquivo e uma
/// entrada de diretório (`nome/`) por subpasta.
fn add_dir_recursive(
    base: &Path,
    dir: &Path,
    zip: &mut zip::ZipWriter<std::fs::File>,
    options: zip::write::SimpleFileOptions,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        // Windows usa `\` como separador; um .zip sempre usa `/` — sem essa
        // troca, um arquivo gerado no Windows abriria com nomes errados em
        // qualquer outro SO.
        let rel = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            zip.add_directory(format!("{rel}/"), options)
                .map_err(std::io::Error::other)?;
            add_dir_recursive(base, &path, zip, options)?;
        } else {
            zip.start_file(&rel, options)
                .map_err(std::io::Error::other)?;
            std::io::copy(&mut std::fs::File::open(&path)?, zip)?;
        }
    }
    Ok(())
}

/// Se o template tem um bloco `script` (inline ou apontando para um `.luau`
/// externo via `src`/`from`) — ou seja, se ele traz comportamento Luau. O motor
/// usa isto para decidir, ao registrar um componente por arquivo, se liga um
/// [`LuauComponent`] (há script) ou o mantém só-UI (não há).
pub(crate) fn has_script(markup: &str) -> bool {
    extract_script_src(markup).is_some() || extract_script(markup).is_some()
}

/// Resolve o corpo Luau de um template: se o `script` referencia um arquivo
/// externo via `src="..."` (ou `from="..."`), lê esse arquivo (caminho relativo
/// ao diretório do `template_path`); senão, usa o corpo inline do bloco.
/// Devolve `(conteúdo, Option<caminho do script externo>)`. Para um
/// `script(src)` externo, o caminho é resolvido relativo ao diretório do
/// template e devolvido para ancorar a resolução de `require` (ver
/// [`LuauComponent::from_file`]). Inline → `(corpo, None)`.
fn resolve_script(
    markup: &str,
    template_path: &str,
    assets: &dyn AssetSource,
) -> std::result::Result<(String, Option<PathBuf>), String> {
    if let Some(src) = extract_script_src(markup) {
        let base = std::path::Path::new(template_path)
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."));
        let luau_path = PathBuf::from(normalize_key(&base.join(&src)));
        let content = assets
            .read_to_string(&luau_path.to_string_lossy())
            .map_err(|e| {
                format!(
                    "Falha ao ler script Luau externo '{}': {}",
                    luau_path.display(),
                    e
                )
            })?
            .into_owned();
        return Ok((content, Some(luau_path)));
    }
    Ok((extract_script(markup).unwrap_or_default(), None))
}

/// Lê o atributo `src`/`from` da tag de abertura `script(...)`, se houver — o
/// caminho de um arquivo `.luau` externo.
fn extract_script_src(markup: &str) -> Option<String> {
    let lower = markup.to_ascii_lowercase();
    // `find_script_open` e não `find("<script")`: um `script(src = "…")` citado
    // dentro de um comentário XML não abre bloco nenhum (ver o doc dela).
    let open = crate::eval::find_script_open(markup)?;
    // Só o texto da tag de abertura (até o primeiro `>`).
    let gt = lower[open..].find('>')? + open;
    let tag = &markup[open..gt];
    let re = regex::Regex::new(r#"(?i)\b(?:src|from)\s*=\s*["']([^"']+)["']"#).ok()?;
    re.captures(tag)
        .map(|c| c.get(1).map_or(String::new(), |m| m.as_str().to_string()))
        .filter(|s| !s.is_empty())
}

/// Extrai o corpo de um bloco `script...` de um template XML.
/// Espelha a lógica de remoção do parser (`eval::strip_script`) — a MESMA
/// varredura inclusive, para as duas nunca apontarem para blocos diferentes —,
/// mas devolve o conteúdo em vez de descartá-lo.
fn extract_script(markup: &str) -> Option<String> {
    let lower = markup.to_ascii_lowercase();
    let open = crate::eval::find_script_open(markup)?;
    let gt = lower[open..].find('>')? + open + 1;
    let close = lower[gt..].find("</script>")? + gt;
    Some(markup[gt..close].to_string())
}

/// `nome([…])` → `("nome", […])`: a forma que a ação com argumentos do `.gv`
/// (`nome(arg, arg)`) tem depois de avaliada. `None` para qualquer outra ação.
pub(crate) fn acao_com_argumentos(func: &str) -> Option<(&str, Vec<serde_json::Value>)> {
    let abre = func.find('(')?;
    if !func.ends_with(')') {
        return None;
    }
    let nome = &func[..abre];
    if nome.is_empty() || !nome.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    // `salvar()` — a ação sem argumento na forma de chamada.
    if abre + 2 == func.len() {
        return Some((nome, Vec::new()));
    }
    match serde_json::from_str::<serde_json::Value>(&func[abre + 1..func.len() - 1]).ok()? {
        serde_json::Value::Array(a) => Some((nome, a)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ContextMap;

    /// Roda `func`/`value` contra um mapa de contexto e devolve o mapa mutado,
    /// exercitando o mesmo caminho de `update`.
    fn drive(
        comp: &LuauComponent,
        func: &str,
        value: Option<&str>,
        mut data: ContextMap,
    ) -> ContextMap {
        let mut ctx = Context::new(&mut data);
        comp.run(func, value, &mut ctx);
        data
    }

    #[test]
    fn incrementa_lendo_e_escrevendo_o_contexto() {
        let comp = LuauComponent::from_source(
            "function incrementar() ctx.contador = ctx.contador + 1 end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("contador".into(), "0".into());
        let data = drive(&comp, "incrementar", None, data);
        // Coerção de string numérica + volta a inteiro (não "1.0").
        assert_eq!(data.get("contador").map(String::as_str), Some("1"));
    }

    /// A ação com argumentos do `.gv` (`salvar(@id, true, 3)`), já avaliada para
    /// `salvar(["x",true,3])`: cada argumento chega separado e com o tipo dele.
    #[test]
    fn acao_com_argumentos_chega_tipada() {
        let comp = LuauComponent::from_source(
            "function salvar(id, ligado, n) ctx.r = id .. '|' .. type(ligado) .. '|' .. tostring(n + 1) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(
            &comp,
            r#"salvar(["a:b",true,3])"#,
            None,
            crate::ContextMap::default(),
        );
        assert_eq!(data.get("r").map(String::as_str), Some("a:b|boolean|4"));
    }

    #[test]
    fn acao_com_argumentos_so_reconhece_array_json() {
        assert!(acao_com_argumentos("salvar([1])").is_some());
        assert!(acao_com_argumentos("salvar(1)").is_none());
        assert!(acao_com_argumentos("a:b(x)").is_none());
        assert!(acao_com_argumentos("salvar").is_none());
    }

    #[test]
    fn onchange_recebe_o_valor() {
        let comp = LuauComponent::from_source("function set_nome(v) ctx.nome = v end", "t.gv", "c")
            .unwrap();
        let data = drive(&comp, "set_nome", Some("Ana"), crate::ContextMap::default());
        assert_eq!(data.get("nome").map(String::as_str), Some("Ana"));
    }

    #[test]
    fn atribuir_nil_remove_a_chave_no_contexto() {
        let comp = LuauComponent::from_source("function limpar() ctx.temp = nil end", "t.gv", "c")
            .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("temp".into(), "algo".into());
        data.insert("manter".into(), "ok".into());
        let data = drive(&comp, "limpar", None, data);
        assert_eq!(
            data.get("temp"),
            None,
            "ctx.temp = nil deveria remover a chave"
        );
        // Chaves não tocadas pelo script permanecem.
        assert_eq!(data.get("manter").map(String::as_str), Some("ok"));
    }

    #[test]
    fn acao_sem_funcao_e_ignorada() {
        let comp = LuauComponent::from_source("function a() end", "t.gv", "c").unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("x".into(), "keep".into());
        let data = drive(&comp, "inexistente", None, data);
        assert_eq!(data.get("x").map(String::as_str), Some("keep"));
    }

    #[test]
    fn acao_com_sufixo_passa_o_sufixo_como_argumento() {
        // `open_service:<id>` deve chamar open_service("abc") quando não existe
        // uma função com o nome exato "open_service:abc".
        let comp = LuauComponent::from_source(
            "function open_service(id) ctx.aberto = id end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(
            &comp,
            "open_service:abc",
            None,
            crate::ContextMap::default(),
        );
        assert_eq!(data.get("aberto").map(String::as_str), Some("abc"));
    }

    #[test]
    fn acao_com_sufixo_e_value_passa_ambos() {
        // `field:<chave>` num onChange chama field(chave, texto): sufixo 1º, o
        // valor do input em seguida.
        let comp =
            LuauComponent::from_source("function field(k, v) ctx[k] = v end", "t.gv", "c").unwrap();
        let data = drive(
            &comp,
            "field:nome",
            Some("Ana"),
            crate::ContextMap::default(),
        );
        assert_eq!(data.get("nome").map(String::as_str), Some("Ana"));
    }

    #[test]
    fn nome_exato_tem_precedencia_sobre_o_split() {
        // Se existe função com o nome literal (sem interpretar ':'), ela ganha.
        // (Nomes Lua não contêm ':', então na prática o exato é sempre sem ':'.)
        let comp = LuauComponent::from_source(
            "function salvar(v) ctx.via = 'exato' end \
             function salvar_x() ctx.via = 'split' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "salvar", None, crate::ContextMap::default());
        assert_eq!(data.get("via").map(String::as_str), Some("exato"));
    }

    #[test]
    fn toast_empilha_no_contexto() {
        let comp = LuauComponent::from_source(
            "function go() toast({ message='falhou', kind='error', title='Erro' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        assert_eq!(ctx.toasts.len(), 1);
        assert_eq!(ctx.toasts[0].message, "falhou");
        assert_eq!(ctx.toasts[0].kind, crate::toasts::ToastKind::Error);
    }

    #[test]
    fn toast_aceita_string_curta() {
        let comp =
            LuauComponent::from_source("function go() toast('oi') end", "t.gv", "c").unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        assert_eq!(ctx.toasts.len(), 1);
        assert_eq!(ctx.toasts[0].message, "oi");
    }

    #[test]
    fn confirm_abre_dialogo_resumivel_e_suspende() {
        let comp = LuauComponent::from_source(
            "function go() confirm({ title='T', message='M', confirm_label='Sim', \
             destructive=true }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        match &ctx.dialog {
            Some(crate::component::DialogAction::ShowResumable(spec, _id, chave)) => {
                assert_eq!(spec.buttons.len(), 2, "cancelar + confirmar");
                assert_eq!(spec.buttons[1].action, crate::dialogs::CONFIRM_YES);
                assert_eq!(
                    spec.buttons[1].role,
                    crate::dialogs::ButtonRole::Destructive
                );
                assert_eq!(spec.buttons[0].action, crate::dialogs::CONFIRM_NO);
                assert_eq!(
                    *chave, None,
                    "o confirm nao tem chave de retorno: a resposta e o botao"
                );
                assert_eq!(spec.body, None, "o confirm continua sem corpo");
            }
            _ => panic!("esperava um diálogo ShowResumable"),
        }
    }

    #[test]
    fn confirm_ignora_extra_label_e_fica_com_dois_botoes() {
        let comp = LuauComponent::from_source(
            "function go() confirm({ title='T', message='M', extra_label='X' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        match &ctx.dialog {
            Some(crate::component::DialogAction::ShowResumable(spec, _, _)) => {
                assert_eq!(spec.buttons.len(), 2);
            }
            _ => panic!("esperava um diálogo ShowResumable"),
        }
    }

    #[test]
    fn open_dialog_suspende_e_retoma_com_o_valor_do_choice_ou_nil() {
        // Três desfechos: um `choice` (string), e `nil` para o resto. Nunca booleano.
        let casos = [
            (DialogOutcome::Value("aceitar".into()), "string:aceitar"),
            (DialogOutcome::Cancelled, "nil"),
        ];
        for (outcome, esperado) in casos {
            let mut comp = LuauComponent::from_source(
                "function go()\n\
                 local r = open_dialog('plano')\n\
                 ctx.r = type(r) .. (r and (':' .. r) or '')\n\
                 end",
                "t.gv",
                "c",
            )
            .unwrap();
            let mut data = crate::ContextMap::default();
            let id = {
                let mut ctx = Context::new(&mut data);
                comp.run("go", None, &mut ctx);
                match ctx.dialog {
                    Some(crate::component::DialogAction::OpenNamedResumable(n, id)) => {
                        assert_eq!(n, "plano");
                        id
                    }
                    _ => panic!("esperava DialogAction::OpenNamedResumable"),
                }
            };
            assert_eq!(
                data.get("r"),
                None,
                "suspende: não resolve antes da escolha"
            );
            {
                let mut ctx = Context::new(&mut data);
                comp.resume_dialog(id, outcome, &mut ctx);
            }
            assert_eq!(data.get("r").map(String::as_str), Some(esperado));
        }
    }

    #[test]
    fn confirm_retoma_com_booleano_da_escolha() {
        // Confirmar (`true`) roda o ramo então; cancelar (`false`) roda o senão.
        // Exercita o caminho `drive` → suspende no `confirm` → `resume_dialog`.
        for (confirmed, esperado) in [(true, "sim"), (false, "nao")] {
            let mut comp = LuauComponent::from_source(
                "function go()\n\
                 if confirm({ title='T', message='M' }) then ctx.r = 'sim' \
                 else ctx.r = 'nao' end\n\
                 end",
                "t.gv",
                "c",
            )
            .unwrap();
            let mut data = crate::ContextMap::default();
            let id = {
                let mut ctx = Context::new(&mut data);
                comp.run("go", None, &mut ctx);
                match ctx.dialog {
                    Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                    _ => panic!("esperava suspender num diálogo resumível"),
                }
            };
            // Ainda não decidiu: o ramo não rodou.
            assert_eq!(data.get("r"), None, "não deve resolver antes da escolha");
            {
                let mut ctx = Context::new(&mut data);
                comp.resume_dialog(id, DialogOutcome::Confirmed(confirmed), &mut ctx);
            }
            assert_eq!(data.get("r").map(String::as_str), Some(esperado));
        }
    }

    /// Fase 6: enquanto a corrotina de `salvar` espera o `confirm`, o handler está
    /// ocupado (`__busy.salvar = true`); quando ela termina, deixa de estar.
    #[test]
    fn handler_suspenso_fica_ocupado_ate_terminar() {
        let mut comp = LuauComponent::from_source(
            "function salvar()\n if confirm({ title='T', message='M' }) then ctx.r = 'ok' end\n end\n\
             function rapido() ctx.x = 1 end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender num diálogo resumível"),
            }
        };
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("true"));
        // Um handler que termina na hora nunca fica ocupado.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("rapido", None, &mut ctx);
        }
        assert_eq!(data.get("__busy.rapido"), None);
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(data.get("r").map(String::as_str), Some("ok"));
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("false"));
    }

    // ── Frente 4 do `TODO.md`: o botão ocupado do motor ────────────────────
    //
    // Os casos espelham o `tests/lib/busy.test.luau` do rustploy (duplo clique,
    // toast libera, erro libera, corrotinas independentes) para que o `busy.luau`
    // do app possa ser apagado quando a versão for publicada.

    /// A guarda do `app(busy_buttons = true)`: os flags do motor são globais, e os
    /// testes rodam em paralelo — quem liga, desliga na saída.
    struct BusyGuarda {
        antes: bool,
        release: bool,
    }

    impl BusyGuarda {
        fn ligar(release_toast: bool) -> Self {
            let g = BusyGuarda {
                antes: crate::eval::busy_buttons(),
                release: crate::eval::busy_release_toast(),
            };
            crate::eval::set_busy_buttons(true);
            crate::eval::set_busy_release_toast(release_toast);
            g
        }
    }

    impl Drop for BusyGuarda {
        fn drop(&mut self) {
            crate::eval::set_busy_buttons(self.antes);
            crate::eval::set_busy_release_toast(self.release);
        }
    }

    #[test]
    fn reentrada_do_mesmo_handler_e_descartada() {
        let _b = BusyGuarda::ligar(false);
        let mut comp = LuauComponent::from_source(
            "function salvar()\n if confirm({ title='T', message='M' }) then ctx.r = 'ok' end\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender num diálogo resumível"),
            }
        };
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("true"));
        // O segundo clique: descartado ANTES de rodar — nenhum diálogo novo é
        // pedido, e a primeira corrotina continua sendo a dona da chave.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar", None, &mut ctx);
            assert!(
                ctx.dialog.is_none(),
                "a reentrada não pode despachar de novo"
            );
        }
        // A primeira, sim, termina e libera.
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(data.get("r").map(String::as_str), Some("ok"));
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("false"));
    }

    #[test]
    fn busy_release_libera_antes_de_a_corrotina_terminar() {
        let _b = BusyGuarda::ligar(false);
        // `toast` → `busy.release()` → outro `confirm`: depois de liberado, a
        // corrotina ainda está viva suspensa — é exatamente o caso do rustploy, em
        // que o handler continua trabalhando depois de mostrar a resposta.
        let mut comp = LuauComponent::from_source(
            "function salvar()\n\
             local ok = confirm({ title='T', message='M' })\n\
             toast('pronto')\n\
             busy.release()\n\
             confirm({ title='T2', message='M' })\n\
             ctx.r = if ok then 'ok' else 'não'\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender no confirm"),
            }
        };
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("true"));
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Confirmed(true), &mut ctx);
        }
        // Liberado pelo `busy.release()`, com o handler ainda suspenso.
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("false"));
        assert_eq!(data.get("r"), None, "o segundo confirm ainda não voltou");
    }

    #[test]
    fn toast_libera_so_a_corrotina_de_quem_mostrando_o_app_pede() {
        let _b = BusyGuarda::ligar(true);
        // Duas correntes suspensas: o toast de `a` não toca em `b` (identidade pela
        // corrotina, como no `busy.luau` do app).
        let mut comp = LuauComponent::from_source(
            "function a()\n local ok = confirm({ title='A', message='M' })\n toast('a')\n ctx.a = 'fim'\n end\n\
             function b()\n local ok = confirm({ title='B', message='M' })\n ctx.b = 'fim'\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let (ida, idb) = {
            let mut ctx = Context::new(&mut data);
            comp.run("a", None, &mut ctx);
            let ida = match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava o diálogo de a"),
            };
            comp.run("b", None, &mut ctx);
            let idb = match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava o diálogo de b"),
            };
            (ida, idb)
        };
        assert_eq!(data.get("__busy.a").map(String::as_str), Some("true"));
        assert_eq!(data.get("__busy.b").map(String::as_str), Some("true"));
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(ida, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(
            data.get("__busy.a").map(String::as_str),
            Some("false"),
            "o toast de a liberou a"
        );
        assert_eq!(
            data.get("__busy.b").map(String::as_str),
            Some("true"),
            "b não viu o toast de a"
        );
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(idb, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(data.get("__busy.b").map(String::as_str), Some("false"));
    }

    #[test]
    fn estado_da_instancia_sobrevive_a_suspensao() {
        let mut comp = LuauComponent::from_source(
            "function lento()\n ctx.n = ctx.n + 1\n local ok = confirm({ title='T', message='M' })\n ctx.n = ctx.n + 10\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        comp.set_estado(vec![EstadoDecl {
            nome: "n".into(),
            default: "0".into(),
            tag: Some(Tag::Number),
        }]);
        let mut data = crate::ContextMap::default();
        data.insert("n".to_string(), "global".to_string());
        let id = {
            let mut ctx = Context::new(&mut data);
            ctx.instancia = Some("i1".into());
            comp.run("lento", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender no confirm"),
            }
        };
        assert_eq!(data.get("__estado.i1.n").map(String::as_str), Some("1"));
        assert_eq!(
            data.get("n").map(String::as_str),
            Some("global"),
            "a global fica"
        );
        // A retomada não sabe quem disparou — a corrotina sabe.
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(data.get("__estado.i1.n").map(String::as_str), Some("11"));
        assert_eq!(data.get("n").map(String::as_str), Some("global"));
    }

    #[test]
    fn after_de_instancia_herda_a_instancia() {
        let mut comp = LuauComponent::from_source(
            "function abre()\n after(10, function() ctx.n = ctx.n + 5 end)\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        comp.set_estado(vec![EstadoDecl {
            nome: "n".into(),
            default: "1".into(),
            tag: Some(Tag::Number),
        }]);
        let mut data = crate::ContextMap::default();
        let timer = {
            let mut ctx = Context::new(&mut data);
            ctx.instancia = Some("i9".into());
            comp.run("abre", None, &mut ctx);
            ctx.timers[0].id
        };
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer(timer, &mut ctx);
        }
        assert_eq!(data.get("__estado.i9.n").map(String::as_str), Some("6"));
        assert!(!data.contains_key("n"), "{:?}", data.get("n"));
    }

    #[test]
    fn erro_no_handler_libera_o_ocupado() {
        let _b = BusyGuarda::ligar(false);
        let mut comp = LuauComponent::from_source(
            "function quebrado()\n local ok = confirm({ title='T', message='M' })\n error('boom')\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("quebrado", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender no confirm"),
            }
        };
        assert_eq!(
            data.get("__busy.quebrado").map(String::as_str),
            Some("true")
        );
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Confirmed(true), &mut ctx);
        }
        assert_eq!(
            data.get("__busy.quebrado").map(String::as_str),
            Some("false")
        );
    }

    #[test]
    fn a_chave_de_ocupacao_e_um_bool_tipado() {
        let _b = BusyGuarda::ligar(false);
        let mut comp = LuauComponent::from_source(
            "function salvar()\n if confirm({ title='T', message='M' }) then ctx.r = 'ok' end\n end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar", None, &mut ctx);
            match ctx.dialog {
                Some(crate::component::DialogAction::ShowResumable(_, id, _)) => id,
                _ => panic!("esperava suspender no confirm"),
            }
        };
        // Frente 1: `spinner(if = @__busy.salvar)` testa o booleano, não o texto.
        assert_eq!(data.tag("__busy.salvar"), Some(crate::ctx_types::Tag::Bool));
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_dialog(id, DialogOutcome::Cancelled, &mut ctx);
        }
        assert_eq!(data.tag("__busy.salvar"), Some(crate::ctx_types::Tag::Bool));
        assert_eq!(data.get("__busy.salvar").map(String::as_str), Some("false"));
    }

    #[test]
    fn open_file_abre_dialogo_resumivel_e_suspende() {
        let comp = LuauComponent::from_source(
            "function go() open_file({ title = 'Escolha' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        assert_eq!(
            ctx.file_dialogs.len(),
            1,
            "deve suspender pedindo um diálogo"
        );
        assert_eq!(
            ctx.file_dialogs[0].spec.mode,
            crate::file_dialog::FileDialogMode::Open
        );
        assert_eq!(ctx.file_dialogs[0].spec.title.as_deref(), Some("Escolha"));
    }

    #[test]
    fn open_file_retoma_com_caminho_ou_nil() {
        // Escolheu um arquivo: a variável Lua recebe a string do caminho;
        // cancelou: recebe nil. Exercita `drive` → suspende no
        // `open_file` → `resume_file_dialog`.
        use crate::file_dialog::FileDialogResult;
        for (resultado, esperado) in [
            (
                FileDialogResult::Path(Some("/tmp/x.txt".to_string())),
                Some("/tmp/x.txt"),
            ),
            (FileDialogResult::Path(None), None),
        ] {
            let mut comp = LuauComponent::from_source(
                "function go()\n\
                 local caminho = open_file({})\n\
                 ctx.r = caminho or 'cancelado'\n\
                 end",
                "t.gv",
                "c",
            )
            .unwrap();
            let mut data = crate::ContextMap::default();
            let id = {
                let mut ctx = Context::new(&mut data);
                comp.run("go", None, &mut ctx);
                ctx.file_dialogs
                    .first()
                    .map(|d| d.id)
                    .expect("esperava suspender pedindo um diálogo")
            };
            assert_eq!(data.get("r"), None, "não deve resolver antes da escolha");
            {
                let mut ctx = Context::new(&mut data);
                comp.resume_file_dialog(id, &resultado, &mut ctx);
            }
            assert_eq!(
                data.get("r").map(String::as_str),
                Some(esperado.unwrap_or("cancelado"))
            );
        }
    }

    #[test]
    fn open_files_retoma_com_array_de_caminhos() {
        use crate::file_dialog::FileDialogResult;
        let mut comp = LuauComponent::from_source(
            "function go()\n\
             local caminhos = open_files({})\n\
             ctx.total = tostring(#caminhos)\n\
             ctx.primeiro = caminhos[1]\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("go", None, &mut ctx);
            assert_eq!(
                ctx.file_dialogs[0].spec.mode,
                crate::file_dialog::FileDialogMode::OpenMultiple
            );
            ctx.file_dialogs[0].id
        };
        {
            let mut ctx = Context::new(&mut data);
            let resultado = FileDialogResult::Paths(Some(vec![
                "/tmp/a.txt".to_string(),
                "/tmp/b.txt".to_string(),
            ]));
            comp.resume_file_dialog(id, &resultado, &mut ctx);
        }
        assert_eq!(data.get("total").map(String::as_str), Some("2"));
        assert_eq!(data.get("primeiro").map(String::as_str), Some("/tmp/a.txt"));
    }

    #[test]
    fn json_decode_null_vira_nil_nao_userdata() {
        // Campo `null` deve virar `nil` (ausente), não o sentinel userdata do
        // mlua — senão `x ~= nil`/`x and …` falham e ops de string quebram
        // ("string expected, got userdata").
        let comp = LuauComponent::from_source(
            "function go()\n\
               local t = json.decode('{\"d\":null,\"n\":\"x\"}')\n\
               ctx.d_nil = tostring(t.d == nil)\n\
               ctx.d_type = type(t.d)\n\
               -- não deve erro: gsub num campo null-que-virou-nil guardado com fallback\n\
               ctx.safe = (t.d or 'vazio')\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let d = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(d.get("d_nil").map(String::as_str), Some("true"));
        assert_eq!(d.get("d_type").map(String::as_str), Some("nil"));
        assert_eq!(d.get("safe").map(String::as_str), Some("vazio"));
    }

    #[test]
    fn json_array_forca_colchetes_em_tabela_vazia() {
        let comp = LuauComponent::from_source(
            "function go()\n\
               ctx.obj = json.encode({})\n\
               ctx.arr = json.encode(json.array({}))\n\
               ctx.nested = json.encode({ ws = json.array({}), name = 'x' })\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let d = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(d.get("obj").map(String::as_str), Some("{}"));
        assert_eq!(d.get("arr").map(String::as_str), Some("[]"));
        assert_eq!(
            d.get("nested").map(String::as_str),
            Some(r#"{"name":"x","ws":[]}"#)
        );
    }

    #[test]
    fn form_control_sem_handler_escreve_no_contexto() {
        // Um `formControl="url"` (onChange implícito = "url") sem função `url`
        // no script deve gravar ctx.url com o texto digitado — o loop que o
        // Form do Rust fechava, agora nativo para componentes Luau.
        let comp = LuauComponent::from_source("function init() end", "t.gv", "c").unwrap();
        let data = drive(
            &comp,
            "url",
            Some("https://x.tech"),
            crate::ContextMap::default(),
        );
        assert_eq!(data.get("url").map(String::as_str), Some("https://x.tech"));
    }

    #[test]
    fn acao_simples_sem_value_e_sem_funcao_e_ignorada() {
        // Sem função e sem value, nada acontece (não cria chave espúria).
        let comp = LuauComponent::from_source("function a() end", "t.gv", "c").unwrap();
        let data = drive(&comp, "inexistente", None, crate::ContextMap::default());
        assert_eq!(data.get("inexistente"), None);
    }

    #[test]
    fn init_semea_default() {
        let comp = LuauComponent::from_source(
            "function init() ctx.contador = ctx.contador or 5 end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "init", None, crate::ContextMap::default());
        assert_eq!(data.get("contador").map(String::as_str), Some("5"));
    }

    #[test]
    fn json_decode_le_campos_de_um_objeto() {
        let comp = LuauComponent::from_source(
            "function go() local t = json.decode(ctx.raw) ctx.nome = t.nome ctx.n = t.n end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("raw".into(), r#"{"nome":"web","n":3}"#.into());
        let data = drive(&comp, "go", None, data);
        assert_eq!(data.get("nome").map(String::as_str), Some("web"));
        // Número inteiro do JSON vira inteiro Luau → "3" (não "3.0").
        assert_eq!(data.get("n").map(String::as_str), Some("3"));
    }

    #[test]
    fn json_encode_de_array_preserva_ordem() {
        let comp = LuauComponent::from_source(
            "function go() ctx.out = json.encode({ 'a', 'b', 'c' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "go", None, crate::ContextMap::default());
        // Tabela 1-indexada sequencial → array JSON, na ordem.
        assert_eq!(
            data.get("out").map(String::as_str),
            Some(r#"["a","b","c"]"#)
        );
    }

    #[test]
    fn json_roundtrip_array_de_objetos_reencaixa_a_forma() {
        // Espelha o uso real: decodificar a lista crua de uma API e reencodar
        // só os campos que o template itera.
        let comp = LuauComponent::from_source(
            "function build()\n\
               local svcs = json.decode(ctx.raw)\n\
               local out = {}\n\
               for i, s in ipairs(svcs) do out[i] = { name = s.name, up = s.running } end\n\
               ctx.services = json.encode(out)\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert(
            "raw".into(),
            r#"[{"name":"web","running":true},{"name":"db","running":false}]"#.into(),
        );
        let data = drive(&comp, "build", None, data);
        // Ordem de chaves de objeto não é garantida; valida a estrutura.
        let out: serde_json::Value =
            serde_json::from_str(data.get("services").expect("services")).unwrap();
        assert_eq!(out[0]["name"], "web");
        assert_eq!(out[0]["up"], true);
        assert_eq!(out[1]["name"], "db");
        assert_eq!(out[1]["up"], false);
    }

    /// Uma `local` no topo do módulo **sobrevive entre chamadas** — é o mesmo
    /// interpretador Luau a cada ação do componente.
    ///
    /// Isto não é curiosidade de linguagem: é a premissa que deixa um script
    /// guardar estado que NÃO é do contexto (o handle de um stream, o de um
    /// temporizador) sem recorrer a uma global implícita, que o luau-lsp
    /// recusa em modo estrito. Os `examples/stream_lua` dependem disso.
    #[test]
    fn local_do_modulo_sobrevive_entre_chamadas() {
        let comp = LuauComponent::from_source(
            r#"
            local guardado = nil

            function guardar()
                guardado = "vivo"
            end

            function ler()
                ctx.eco = guardado or "PERDEU"
            end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        // Duas ações separadas, como dois cliques do usuário.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("guardar", None, &mut ctx);
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.run("ler", None, &mut ctx);
        }
        assert_eq!(
            data.get("eco").map(String::as_str),
            Some("vivo"),
            "a local do módulo tem de atravessar a fronteira entre duas ações"
        );
    }

    #[test]
    fn fetch_suspende_a_corrotina_e_retoma_com_a_resposta() {
        let comp = LuauComponent::from_source(
            r#"
            function carregar()
                local res = fetch("http://exemplo/api", { method = "POST", body = "q" })
                if res.ok then ctx.dados = res.body else ctx.erro = res.error end
            end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        // 1) roda a ação: `fetch` cede, a corrotina suspende e um PendingFetch aparece.
        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("carregar", None, &mut ctx);
            assert_eq!(ctx.fetches.len(), 1, "deveria ter suspendido num fetch");
            assert_eq!(ctx.fetches[0].url, "http://exemplo/api");
            assert_eq!(ctx.fetches[0].method, "POST");
            assert_eq!(ctx.fetches[0].body.as_deref(), Some("q"));
            id = ctx.fetches[0].id;
        }

        // 2) o motor entrega a resposta: a corrotina retoma no ponto do fetch.
        {
            let mut ctx = Context::new(&mut data);
            let res = FetchResult {
                ok: true,
                status: 200,
                body: "OLA".into(),
                error: String::new(),
            };
            comp.resume_inner(id, &res, &mut ctx).unwrap();
        }
        assert_eq!(data.get("dados").map(String::as_str), Some("OLA"));
        assert_eq!(data.get("erro"), None);
    }

    #[test]
    fn sse_registra_stream_sem_suspender_e_handler_recebe_mensagens() {
        let mut comp = LuauComponent::from_source(
            "function init() sse('http://ex/stream', { on_message = 'on_ev', on_close = 'on_fim' }) end\n\
             function on_ev(d) ctx.ultima = d end\n\
             function on_fim() ctx.fim = 'sim' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        // init abre o stream: um StreamRequest aparece e a corrotina NÃO fica
        // suspensa (sse não bloqueia como fetch).
        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("init", None, &mut ctx);
            assert_eq!(ctx.streams.len(), 1, "init deveria ter aberto 1 stream");
            assert_eq!(ctx.streams[0].kind, StreamKind::Sse);
            assert_eq!(ctx.streams[0].url, "http://ex/stream");
            assert!(ctx.fetches.is_empty(), "sse não usa o caminho de fetch");
            id = ctx.streams[0].id;
        }

        // Uma mensagem do stream chama on_message('on_ev') com o texto.
        {
            let mut ctx = Context::new(&mut data);
            comp.on_stream_event(id, StreamEventKind::Message, "oi", &mut ctx);
        }
        assert_eq!(data.get("ultima").map(String::as_str), Some("oi"));

        // Ao fechar, on_close roda e o registro do stream é descartado.
        {
            let mut ctx = Context::new(&mut data);
            comp.on_stream_event(id, StreamEventKind::Closed, "", &mut ctx);
        }
        assert_eq!(data.get("fim").map(String::as_str), Some("sim"));
        assert!(
            comp.streams.borrow().is_empty(),
            "Closed deveria limpar o registro"
        );
    }

    /// A forma que um usuário escreve primeiro: a função ali mesmo, no lugar do
    /// callback. `handler_key` casa `Value::Function` antes de tentar resolver
    /// uma string como nome de global, então closure e upvalue funcionam — o
    /// nome existe como atalho, não como a única forma.
    #[test]
    fn sse_aceita_a_funcao_no_lugar_do_nome() {
        let mut comp = LuauComponent::from_source(
            "function init()\n\
             \x20   local prefixo = 'ev: '\n\
             \x20   sse('http://ex/stream', {\n\
             \x20       on_message = function(d) ctx.ultima = prefixo .. d end,\n\
             \x20       on_close = function() ctx.fim = 'sim' end,\n\
             \x20   })\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("init", None, &mut ctx);
            assert_eq!(ctx.streams.len(), 1);
            id = ctx.streams[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.on_stream_event(id, StreamEventKind::Message, "oi", &mut ctx);
        }
        // O prefixo prova que é a closure que rodou, com o upvalue vivo — um
        // nome de global não teria como capturar `prefixo`.
        assert_eq!(data.get("ultima").map(String::as_str), Some("ev: oi"));

        {
            let mut ctx = Context::new(&mut data);
            comp.on_stream_event(id, StreamEventKind::Closed, "", &mut ctx);
        }
        assert_eq!(data.get("fim").map(String::as_str), Some("sim"));
    }

    /// O mesmo para `websocket`: os dois passam pelo mesmo `register_stream`.
    #[test]
    fn websocket_aceita_a_funcao_no_lugar_do_nome() {
        let mut comp = LuauComponent::from_source(
            "function init()\n\
             \x20   conn = websocket('wss://ex/ws', {\n\
             \x20       on_open = function() ctx.aberto = 'sim' end,\n\
             \x20   })\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("init", None, &mut ctx);
            assert_eq!(ctx.streams.len(), 1);
            assert_eq!(ctx.streams[0].kind, StreamKind::Ws);
            id = ctx.streams[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.on_stream_event(id, StreamEventKind::Open, "", &mut ctx);
        }
        assert_eq!(data.get("aberto").map(String::as_str), Some("sim"));
    }

    #[test]
    fn websocket_handle_envia_comando_de_saida() {
        let comp = LuauComponent::from_source(
            "function go()\n\
               local c = websocket('ws://ex', { on_message = 'on_ev' })\n\
               c:send('ola')\n\
             end\n\
             function on_ev(d) ctx.ultima = d end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("go", None, &mut ctx);
        // Abriu um WebSocket e enfileirou um `send` — sem suspender.
        assert_eq!(ctx.streams.len(), 1);
        assert_eq!(ctx.streams[0].kind, StreamKind::Ws);
        assert_eq!(
            ctx.stream_cmds.len(),
            1,
            "c:send deveria enfileirar 1 comando"
        );
        assert_eq!(ctx.stream_cmds[0].kind, StreamCommandKind::Send);
        assert_eq!(ctx.stream_cmds[0].text, "ola");
        // O comando referencia o mesmo id do stream aberto.
        assert_eq!(ctx.stream_cmds[0].id, ctx.streams[0].id);
    }

    #[test]
    fn detecta_src_externo() {
        assert_eq!(
            extract_script_src(r#"<script src="scripts/c.luau"></script>"#).as_deref(),
            Some("scripts/c.luau")
        );
        assert_eq!(
            extract_script_src(r#"<script from='a.luau' />"#).as_deref(),
            Some("a.luau")
        );
        // Sem src: inline, então None.
        assert_eq!(extract_script_src("<script> a </script>"), None);
    }

    #[test]
    fn carrega_luau_de_arquivo_externo_relativo_ao_template() {
        // Monta template + .luau num diretório temporário e confere que o `src`
        // é resolvido relativo ao diretório do template.
        let dir = std::env::temp_dir().join(format!("glacier_lua_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let tpl = dir.join("t.gv");
        let luau = dir.join("beh.luau");
        std::fs::write(&luau, "function incrementar() ctx.n = ctx.n + 1 end").unwrap();
        std::fs::write(
            &tpl,
            "screen {\n  resources {\n    script(src = \"beh.luau\")\n  }\n  text(\"x\")\n}\n",
        )
        .unwrap();

        let comp = LuauComponent::from_file(tpl.to_str().unwrap(), "c").unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("n".into(), "41".into());
        let data = drive(&comp, "incrementar", None, data);
        assert_eq!(data.get("n").map(String::as_str), Some("42"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_file_grava_arquivo_local() {
        let dir = std::env::temp_dir().join(format!("glacier_writefile_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Grava num subdiretório inexistente para exercitar o create_dir_all.
        let alvo = dir.join("sub").join("saida.txt");
        let comp = LuauComponent::from_source(
            "function gravar()\n\
             local ok, err = write_file(ctx.path, 'conteúdo do luau')\n\
             ctx.ok = tostring(ok)\n\
             ctx.err = err or ''\n\
             end",
            dir.join("t.gv").to_str().unwrap(),
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("path".into(), alvo.to_str().unwrap().to_string());
        let data = drive(&comp, "gravar", None, data);

        assert_eq!(data.get("ok").map(String::as_str), Some("true"));
        assert_eq!(data.get("err").map(String::as_str), Some(""));
        assert_eq!(std::fs::read_to_string(&alvo).unwrap(), "conteúdo do luau");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_unique_nao_sobrescreve_e_numera() {
        let dir = temp_dir("save_unique");
        let primeiro = save_unique(&dir, "chave.txt", b"A").unwrap();
        let segundo = save_unique(&dir, "chave.txt", b"B").unwrap();
        let terceiro = save_unique(&dir, "chave.txt", b"C").unwrap();
        assert_eq!(primeiro.file_name().unwrap(), "chave.txt");
        assert_eq!(segundo.file_name().unwrap(), "chave-1.txt");
        assert_eq!(terceiro.file_name().unwrap(), "chave-2.txt");
        assert_eq!(std::fs::read_to_string(&primeiro).unwrap(), "A");
        assert_eq!(std::fs::read_to_string(&segundo).unwrap(), "B");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&primeiro).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_unique_nao_escapa_da_pasta() {
        let dir = temp_dir("save_unique_escape");
        let caminho = save_unique(&dir, "../../fora.txt", b"x").unwrap();
        assert_eq!(caminho, dir.join("fora.txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Cria um diretório temporário exclusivo do teste (isolado por nome), útil
    /// para montar árvores de módulos.
    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("glacier_luau_{}_{}", std::process::id(), tag));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn require_carrega_modulo_relativo_ao_template() {
        let dir = temp_dir("require_rel");
        std::fs::create_dir_all(dir.join("util")).unwrap();
        // Biblioteca pura: sem rede, só lógica encapsulada.
        std::fs::write(
            dir.join("util").join("strings.luau"),
            "local M = {}\nfunction M.shout(s) return s:upper() .. '!' end\nreturn M\n",
        )
        .unwrap();
        let comp = LuauComponent::from_source(
            "local strings = require('util.strings')\n\
             function grita() ctx.msg = strings.shout(ctx.msg) end",
            dir.join("t.gv").to_str().unwrap(),
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("msg".into(), "ola".into());
        let data = drive(&comp, "grita", None, data);
        assert_eq!(data.get("msg").map(String::as_str), Some("OLA!"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn require_cacheia_modulo_uma_vez() {
        let dir = temp_dir("require_cache");
        // O módulo incrementa um contador global A CADA carga; se `require`
        // cacheasse errado (recarregando), o contador subiria.
        std::fs::write(
            dir.join("once.luau"),
            "_G.__cargas = (_G.__cargas or 0) + 1\nreturn { n = _G.__cargas }\n",
        )
        .unwrap();
        let comp = LuauComponent::from_source(
            "local a = require('once')\nlocal b = require('once')\n\
             function checar() ctx.cargas = a.n ctx.mesmo = tostring(a == b) end",
            dir.join("t.gv").to_str().unwrap(),
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        assert_eq!(data.get("cargas").map(String::as_str), Some("1"));
        assert_eq!(data.get("mesmo").map(String::as_str), Some("true"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn modulo_importado_pode_chamar_fetch_e_suspender() {
        let dir = temp_dir("require_fetch");
        std::fs::create_dir_all(dir.join("net")).unwrap();
        // Client de rede reutilizável: encapsula base_url e usa `fetch` por baixo.
        std::fs::write(
            dir.join("net").join("client.luau"),
            "local Client = {}\nClient.__index = Client\n\
             function Client.new(base) return setmetatable({ base = base }, Client) end\n\
             function Client:get(p) return fetch(self.base .. p) end\n\
             return Client\n",
        )
        .unwrap();
        let comp = LuauComponent::from_source(
            "local http = require('net.client')\nlocal api = http.new('http://ex')\n\
             function carregar() local r = api:get('/x') if r.ok then ctx.dados = r.body end end",
            dir.join("t.gv").to_str().unwrap(),
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        // A chamada ao módulo suspende a corrotina num fetch — prova de que o
        // `fetch` do prelúdio funciona dentro do módulo importado.
        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("carregar", None, &mut ctx);
            assert_eq!(
                ctx.fetches.len(),
                1,
                "o módulo deveria ter suspendido num fetch"
            );
            assert_eq!(ctx.fetches[0].url, "http://ex/x");
            id = ctx.fetches[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            let res = FetchResult {
                ok: true,
                status: 200,
                body: "PONG".into(),
                error: String::new(),
            };
            comp.resume_inner(id, &res, &mut ctx).unwrap();
        }
        assert_eq!(data.get("dados").map(String::as_str), Some("PONG"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── `http(...)` — o cliente do prelúdio sobre `fetch` ────────────────────

    fn ok_json(body: &str) -> FetchResult {
        FetchResult {
            ok: true,
            status: 200,
            body: body.into(),
            error: String::new(),
        }
    }

    #[test]
    fn http_client_junta_base_url_headers_e_query() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("https://ex.com/v1", { headers = { Accept = "application/json" } })
            function carregar()
                local r = api:get("/itens", { query = { page = 2, q = "a b" } })
                ctx.dados = r.body
            end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("carregar", None, &mut ctx);
        let f = &ctx.fetches[0];
        assert_eq!(f.url, "https://ex.com/v1/itens?page=2&q=a%20b");
        assert_eq!(f.method, "GET");
        assert!(
            f.headers
                .iter()
                .any(|(k, v)| k == "Accept" && v == "application/json")
        );
    }

    #[test]
    fn http_client_post_com_tabela_vira_json_e_content_type() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex")
            function salvar() api:post("/itens", { nome = "x" }) end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("salvar", None, &mut ctx);
        let f = &ctx.fetches[0];
        assert_eq!(f.method, "POST");
        assert_eq!(f.body.as_deref(), Some(r#"{"nome":"x"}"#));
        assert!(
            f.headers
                .iter()
                .any(|(k, v)| k.eq_ignore_ascii_case("content-type") && v == "application/json")
        );
    }

    #[test]
    fn http_client_interceptor_de_request_muta_os_headers() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex")
            api:on_request(function(req) req.headers["X-Trace"] = "abc"; return req end)
            function carregar() api:get("/x") end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("carregar", None, &mut ctx);
        assert!(
            ctx.fetches[0]
                .headers
                .iter()
                .any(|(k, v)| k == "X-Trace" && v == "abc")
        );
    }

    #[test]
    fn http_client_timeout_base_desce_pro_fetch() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex", { timeout = 1500 })
            function carregar() api:get("/x") end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("carregar", None, &mut ctx);
        assert_eq!(ctx.fetches[0].timeout_ms, Some(1500));
    }

    #[test]
    fn http_client_repete_em_5xx_e_para_no_primeiro_ok() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex", { retries = 2 })
            function carregar()
                local r = api:get("/x")
                ctx.status = tostring(r.status)
                ctx.dados = r.json and r.json.msg or "?"
            end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        // Tentativa 1: suspende num fetch.
        let id1 = {
            let mut ctx = Context::new(&mut data);
            comp.run("carregar", None, &mut ctx);
            ctx.fetches[0].id
        };
        // Entrega um 500 → o cliente repete: suspende de novo, num fetch NOVO.
        let id2 = {
            let mut ctx = Context::new(&mut data);
            let f500 = FetchResult {
                ok: false,
                status: 500,
                body: String::new(),
                error: String::new(),
            };
            comp.resume_inner(id1, &f500, &mut ctx).unwrap();
            assert_eq!(ctx.fetches.len(), 1, "deveria ter reenviado");
            ctx.fetches[0].id
        };
        // Segunda entrega: 200 com JSON → para, decodifica, escreve.
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_inner(id2, &ok_json(r#"{"msg":"ok"}"#), &mut ctx)
                .unwrap();
        }
        assert_eq!(data.get("status").map(String::as_str), Some("200"));
        assert_eq!(data.get("dados").map(String::as_str), Some("ok"));
    }

    #[test]
    fn http_client_error_handler_dispara_apos_os_retries() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex")
            api:on_error(function(err) ctx.falhou = err.method .. " " .. tostring(err.status) end)
            function carregar() api:get("/x") end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let id = {
            let mut ctx = Context::new(&mut data);
            comp.run("carregar", None, &mut ctx);
            ctx.fetches[0].id
        };
        {
            let mut ctx = Context::new(&mut data);
            let f404 = FetchResult {
                ok: false,
                status: 404,
                body: String::new(),
                error: String::new(),
            };
            comp.resume_inner(id, &f404, &mut ctx).unwrap();
        }
        assert_eq!(data.get("falhou").map(String::as_str), Some("GET 404"));
    }

    #[test]
    fn http_client_extend_herda_base_e_interceptors() {
        let comp = LuauComponent::from_source(
            r#"
            local api = http("http://ex", { headers = { Accept = "application/json" } })
            api:on_request(function(req) req.headers["X-App"] = "g"; return req end)
            local admin = api:extend("/admin", { headers = { ["X-Role"] = "root" } })
            function carregar() admin:get("/users") end
            "#,
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("carregar", None, &mut ctx);
        let f = &ctx.fetches[0];
        assert_eq!(f.url, "http://ex/admin/users");
        let tem = |k: &str, v: &str| f.headers.iter().any(|(a, b)| a == k && b == v);
        assert!(tem("Accept", "application/json"), "herdou o header base");
        assert!(tem("X-Role", "root"), "acrescentou o header do extend");
        assert!(tem("X-App", "g"), "herdou o interceptor do pai");
    }

    // ── `console` — logs coloridos, decorados e filtráveis ──────────────────
    //
    // O `console.*` escreve por `print` (stdout), que o teste não captura de
    // fora. O truque: o script substitui o `print` global por um coletor ANTES
    // de chamar o `console`, e devolve o que saiu pelo contexto.

    const CONSOLE_CAPTURA: &str = r##"
        local capturado
        local function _cap(...)
            local p = {}
            for i = 1, select("#", ...) do p[i] = tostring(select(i, ...)) end
            table.insert(capturado, table.concat(p, "\t"))
        end
        local function comecar()
            capturado = {}
            _G.__print_real = print
            print = _cap
        end
        local function terminar()
            print = _G.__print_real
            ctx.linhas = json.encode(capturado)
            ctx.n = tostring(#capturado)
        end
    "##;

    #[test]
    fn console_respeita_o_nivel_e_decora_a_linha() {
        let src = format!(
            "{CONSOLE_CAPTURA}\n\
             function ir()\n\
                 comecar()\n\
                 console.config({{ color = false, timestamp = false }})\n\
                 console.log('oi', 42, {{ id = 7 }})\n\
                 console.warn('cuidado')\n\
                 console.set_level('error')\n\
                 console.log('sumiu')\n\
                 console.info('sumiu tambem')\n\
                 console.error('deu ruim')\n\
                 terminar()\n\
             end"
        );
        let comp = LuauComponent::from_source(&src, "t.gv", "c").unwrap();
        let data = drive(&comp, "ir", None, crate::ContextMap::default());

        assert_eq!(
            data.get("n").map(String::as_str),
            Some("3"),
            "log/warn passam no nível default; os dois logs após set_level('error') somem"
        );
        let linhas: Vec<String> = serde_json::from_str(data.get("linhas").unwrap()).unwrap();
        assert!(linhas[0].contains("INFO") && linhas[0].contains("oi 42"));
        assert!(
            linhas[0].contains("id = 7"),
            "a tabela é inspecionada inline"
        );
        assert!(linhas[1].contains("WARN") && linhas[1].contains("cuidado"));
        assert!(linhas[2].contains("ERROR") && linhas[2].contains("deu ruim"));
        // `color = false` → nenhum código ANSI (`\27[`) na saída.
        assert!(
            !linhas.iter().any(|l| l.contains('\u{1b}')),
            "com color=false não deve haver escape ANSI"
        );
    }

    #[test]
    fn console_config_prefixo_e_silencio() {
        let src = format!(
            "{CONSOLE_CAPTURA}\n\
             function ir()\n\
                 comecar()\n\
                 console.config({{ color = false, timestamp = false, prefix = '[api]' }})\n\
                 console.log('com prefixo')\n\
                 console.set_level('silent')\n\
                 console.error('nem erro sai no silent')\n\
                 terminar()\n\
             end"
        );
        let comp = LuauComponent::from_source(&src, "t.gv", "c").unwrap();
        let data = drive(&comp, "ir", None, crate::ContextMap::default());
        let linhas: Vec<String> = serde_json::from_str(data.get("linhas").unwrap()).unwrap();
        assert_eq!(linhas.len(), 1);
        assert!(linhas[0].starts_with("[api]"));
    }

    #[test]
    fn console_table_desenha_a_grade() {
        let src = format!(
            "{CONSOLE_CAPTURA}\n\
             function ir()\n\
                 comecar()\n\
                 console.config({{ color = false }})\n\
                 console.table({{ {{ nome = 'Ana', idade = 30 }}, {{ nome = 'Beto', idade = 25 }} }})\n\
                 terminar()\n\
             end"
        );
        let comp = LuauComponent::from_source(&src, "t.gv", "c").unwrap();
        let data = drive(&comp, "ir", None, crate::ContextMap::default());
        let linhas: Vec<String> = serde_json::from_str(data.get("linhas").unwrap()).unwrap();
        let tudo = linhas.join("\n");
        assert!(tudo.contains('┌') && tudo.contains('┼') && tudo.contains('└'));
        assert!(tudo.contains("(índice)") && tudo.contains("nome") && tudo.contains("idade"));
        assert!(tudo.contains("Ana") && tudo.contains("Beto"));
        // 2 réguas de topo/meio/base + cabeçalho + 2 linhas = 6.
        assert_eq!(linhas.len(), 6);
    }

    #[test]
    fn require_de_modulo_inexistente_falha_com_mensagem_clara() {
        let dir = temp_dir("require_missing");
        let comp = LuauComponent::from_source(
            "function usar() require('nao.existe') end",
            dir.join("t.gv").to_str().unwrap(),
            "c",
        )
        .unwrap();
        // Não deve derrubar o processo: o erro é logado e a ação vira no-op.
        let data = drive(&comp, "usar", None, crate::ContextMap::default());
        assert!(data.is_empty());
        // A resolução em si devolve None para um módulo ausente.
        assert!(
            resolve_module("nao.existe", &module_roots(&dir.join("t.gv")), &DiskAssets).is_none()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn require_de_script_externo_resolve_relativo_ao_script() {
        // Template em dir/app.gv com `script(src = "scripts/app.luau")`; o
        // script faz `require("m")` que deve resolver dir/scripts/m.luau
        // (relativo ao SCRIPT, não ao template) — permite separar views/scripts.
        let dir = std::env::temp_dir().join(format!("glacier_ext_{}", std::process::id()));
        let scripts = dir.join("scripts");
        std::fs::create_dir_all(&scripts).unwrap();
        std::fs::write(
            dir.join("app.gv"),
            "screen {\n  resources {\n    script(src = \"scripts/app.luau\")\n  }\n  column {\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            scripts.join("app.luau"),
            "local m = require(\"m\")\nfunction go() ctx.v = m.hi end",
        )
        .unwrap();
        std::fs::write(scripts.join("m.luau"), "return { hi = \"ok\" }").unwrap();

        let comp = LuauComponent::from_file(dir.join("app.gv").to_str().unwrap(), "app").unwrap();
        let data = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(data.get("v").map(String::as_str), Some("ok"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn require_bare_entre_irmaos_em_modulo_aninhado_resolve_pelo_proprio_diretorio() {
        // dir/app.gv (template) -> scripts/app.luau (topo) faz
        // require("pkg/a"); pkg/a.luau, por sua vez, faz require("b") (NOME
        // NU, sem prefixo) esperando achar pkg/b.luau — não dir/scripts/b.luau.
        // Antes do fix, a resolução era sempre pelas roots fixas (dir do
        // script de ENTRADA), então isto teria falhado: o bare "b" só existia
        // relativo ao pacote pkg/, não à raiz.
        let dir = std::env::temp_dir().join(format!("glacier_pkg_sib_{}", std::process::id()));
        let scripts = dir.join("scripts");
        let pkg = scripts.join("pkg");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(
            dir.join("app.gv"),
            "screen {\n  resources {\n    script(src = \"scripts/app.luau\")\n  }\n  column {\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            scripts.join("app.luau"),
            "local A = require(\"pkg/a\")\nfunction go() ctx.v = A.hi end",
        )
        .unwrap();
        std::fs::write(
            pkg.join("a.luau"),
            "local B = require(\"b\")\nreturn { hi = B.msg }",
        )
        .unwrap();
        std::fs::write(pkg.join("b.luau"), "return { msg = \"irmao-ok\" }").unwrap();

        let comp = LuauComponent::from_file(dir.join("app.gv").to_str().unwrap(), "app").unwrap();
        let data = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(data.get("v").map(String::as_str), Some("irmao-ok"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn require_com_prefixo_dotdot_sobe_um_nivel() {
        // scripts/pkg/a.luau faz require("../shared") esperando achar
        // scripts/shared.luau (um nível acima do próprio pacote) — navegação
        // explícita estilo Node, sem depender do fallback de roots fixas.
        let dir = std::env::temp_dir().join(format!("glacier_dotdot_{}", std::process::id()));
        let scripts = dir.join("scripts");
        let pkg = scripts.join("pkg");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(
            dir.join("app.gv"),
            "screen {\n  resources {\n    script(src = \"scripts/app.luau\")\n  }\n  column {\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            scripts.join("app.luau"),
            "local A = require(\"pkg/a\")\nfunction go() ctx.v = A.hi end",
        )
        .unwrap();
        std::fs::write(
            pkg.join("a.luau"),
            "local S = require(\"../shared\")\nreturn { hi = S.msg }",
        )
        .unwrap();
        std::fs::write(scripts.join("shared.luau"), "return { msg = \"subiu-ok\" }").unwrap();

        let comp = LuauComponent::from_file(dir.join("app.gv").to_str().unwrap(), "app").unwrap();
        let data = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(data.get("v").map(String::as_str), Some("subiu-ok"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn require_de_mesmo_nome_em_pacotes_diferentes_nao_colide_no_cache() {
        // pkg_a/x.luau e pkg_b/x.luau são arquivos DIFERENTES com o MESMO nome
        // "x". Dois módulos, um em cada pacote, fazem require("x") (bare,
        // irmão) — cada um deve receber o SEU, não um cacheado por engano por
        // causa da mesma string "x" (prova a mudança de chave do cache para
        // caminho resolvido, não string pedida).
        let dir = std::env::temp_dir().join(format!("glacier_cache_{}", std::process::id()));
        let scripts = dir.join("scripts");
        let pa = scripts.join("pkg_a");
        let pb = scripts.join("pkg_b");
        std::fs::create_dir_all(&pa).unwrap();
        std::fs::create_dir_all(&pb).unwrap();
        std::fs::write(
            dir.join("app.gv"),
            "screen {\n  resources {\n    script(src = \"scripts/app.luau\")\n  }\n  column {\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            scripts.join("app.luau"),
            "local A = require(\"pkg_a/user\")\nlocal B = require(\"pkg_b/user\")\n\
             function go() ctx.a = A.who() ctx.b = B.who() end",
        )
        .unwrap();
        std::fs::write(
            pa.join("user.luau"),
            "local X = require(\"x\")\nreturn { who = function() return X.name end }",
        )
        .unwrap();
        std::fs::write(
            pb.join("user.luau"),
            "local X = require(\"x\")\nreturn { who = function() return X.name end }",
        )
        .unwrap();
        std::fs::write(pa.join("x.luau"), "return { name = \"de-a\" }").unwrap();
        std::fs::write(pb.join("x.luau"), "return { name = \"de-b\" }").unwrap();

        let comp = LuauComponent::from_file(dir.join("app.gv").to_str().unwrap(), "app").unwrap();
        let data = drive(&comp, "go", None, crate::ContextMap::default());
        assert_eq!(data.get("a").map(String::as_str), Some("de-a"));
        assert_eq!(data.get("b").map(String::as_str), Some("de-b"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exemplo_imports_luau_carrega_e_importa_os_modulos() {
        // Exercita a árvore REAL do exemplo: app.gv -> script.luau, que faz
        // require("net.http_client") e require("util.strings"). Se algum caminho
        // quebrar, `from_file` (que roda o script no load) falha aqui.
        let comp = LuauComponent::from_file("examples/imports_luau/app.gv", "app").unwrap();
        // init() não usa rede; só semeia o estado — prova que os módulos
        // resolveram e o script rodou.
        let data = drive(&comp, "init", None, crate::ContextMap::default());
        assert_eq!(data.get("status").map(String::as_str), Some("pronto"));
    }

    #[test]
    fn resolve_module_acha_arquivo_e_init() {
        let dir = temp_dir("resolve");
        std::fs::create_dir_all(dir.join("pkg")).unwrap();
        std::fs::write(dir.join("solo.luau"), "return 1").unwrap();
        std::fs::write(dir.join("pkg").join("init.luau"), "return 2").unwrap();
        let roots = vec![dir.clone()];
        assert_eq!(
            resolve_module("solo", &roots, &DiskAssets),
            Some(dir.join("solo.luau"))
        );
        assert_eq!(
            resolve_module("pkg", &roots, &DiskAssets),
            Some(dir.join("pkg").join("init.luau"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extrai_script_de_xml() {
        assert_eq!(
            extract_script("<text/>\n<script> a </script>").as_deref(),
            Some(" a ")
        );
        // Sem bloco script: nada a extrair.
        assert_eq!(extract_script("<text/>"), None);
    }

    #[test]
    fn navigate_pede_navegacao_ao_motor() {
        let comp = LuauComponent::from_source("function ir() navigate('perfil') end", "t.gv", "c")
            .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("ir", None, &mut ctx);
        match ctx.nav {
            Some(crate::component::Nav::To(ref s)) => assert_eq!(s, "perfil"),
            _ => panic!("esperava Nav::To(\"perfil\")"),
        }
    }

    #[test]
    fn navigate_back_pede_volta_ao_motor() {
        let comp = LuauComponent::from_source("function voltar() navigate_back() end", "t.gv", "c")
            .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("voltar", None, &mut ctx);
        assert!(matches!(ctx.nav, Some(crate::component::Nav::Back)));
    }

    #[test]
    fn set_style_pede_estilo_ao_motor() {
        let comp =
            LuauComponent::from_source("function escuro() set_style('qt-escuro') end", "t.gv", "c")
                .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("escuro", None, &mut ctx);
        assert_eq!(ctx.style.as_deref(), Some("qt-escuro"));
    }

    #[test]
    fn open_window_pede_janela_ao_motor() {
        // Forma tabela: fonte `file` + título + tamanho.
        let comp = LuauComponent::from_source(
            "function abrir() open_window({ file = 'telas/detalhe.gv', title = 'Detalhe', width = 400, height = 300 }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("abrir", None, &mut ctx);
        assert_eq!(
            ctx.windows.len(),
            1,
            "open_window deveria enfileirar uma janela"
        );
        let spec = &ctx.windows[0];
        match &spec.source {
            crate::component::WindowSource::File(p) => assert_eq!(p, "telas/detalhe.gv"),
            _ => panic!("esperava WindowSource::File"),
        }
        assert_eq!(spec.title.as_deref(), Some("Detalhe"));
        assert_eq!(spec.size, Some((400.0, 300.0)));
    }

    #[test]
    fn open_window_string_vira_arquivo() {
        // Forma string curta: `open_window("...")` = `{ file = "..." }`.
        let comp = LuauComponent::from_source(
            "function abrir() open_window('telas/x.gv') end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("abrir", None, &mut ctx);
        assert_eq!(ctx.windows.len(), 1);
        assert!(
            matches!(&ctx.windows[0].source, crate::component::WindowSource::File(p) if p == "telas/x.gv")
        );
    }

    #[test]
    fn notify_pede_notificacao_do_so() {
        // Forma tabela: título + corpo viram uma NotificationSpec enfileirada.
        let comp = LuauComponent::from_source(
            "function avisar() notify({ title = 'Deploy', body = 'api no ar' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("avisar", None, &mut ctx);
        assert_eq!(
            ctx.notifications.len(),
            1,
            "notify deveria enfileirar uma notificação"
        );
        assert_eq!(ctx.notifications[0].title, "Deploy");
        assert_eq!(ctx.notifications[0].body, "api no ar");
        assert_eq!(ctx.notifications[0].app_name, None);
        assert_eq!(ctx.notifications[0].icon, None);
    }

    #[test]
    fn notify_aceita_app_name_e_icon() {
        // `app_name`/`icon` opcionais chegam à NotificationSpec.
        let comp = LuauComponent::from_source(
            "function avisar() notify({ body = 'ok', app_name = 'Rustploy', icon = 'rustploy-gui' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("avisar", None, &mut ctx);
        assert_eq!(ctx.notifications.len(), 1);
        assert_eq!(ctx.notifications[0].app_name.as_deref(), Some("Rustploy"));
        assert_eq!(ctx.notifications[0].icon.as_deref(), Some("rustploy-gui"));
    }

    #[test]
    fn notify_string_vira_corpo_sem_titulo() {
        // Forma string curta: `notify("...")` = `{ body = "..." }`, sem título.
        let comp =
            LuauComponent::from_source("function avisar() notify('build pronto') end", "t.gv", "c")
                .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("avisar", None, &mut ctx);
        assert_eq!(ctx.notifications.len(), 1);
        assert_eq!(ctx.notifications[0].title, "");
        assert_eq!(ctx.notifications[0].body, "build pronto");
    }

    #[test]
    fn open_window_component_vira_named() {
        let comp = LuauComponent::from_source(
            "function abrir() open_window({ component = 'perfil' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("abrir", None, &mut ctx);
        assert_eq!(ctx.windows.len(), 1);
        assert!(
            matches!(&ctx.windows[0].source, crate::component::WindowSource::Named(n) if n == "perfil")
        );
    }

    #[test]
    fn open_window_com_data_semeia_contexto_da_nova_janela() {
        // `data` vira pares no WindowSpec (o daemon/runtime os semeia no motor
        // da nova janela). Uma tabela dentro de `data` é serializada em JSON.
        let comp = LuauComponent::from_source(
            "function abrir() open_window({ file = 'f.gv', data = { url = 'http://x', n = 3 } }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("abrir", None, &mut ctx);
        assert_eq!(ctx.windows.len(), 1);
        let seeded = &ctx.windows[0].data;
        assert!(seeded.iter().any(|(k, v)| k == "url" && v == "http://x"));
        assert!(seeded.iter().any(|(k, v)| k == "n" && v == "3"));
    }

    #[test]
    fn broadcast_enfileira_mensagem_com_payload_json() {
        // `broadcast(event, tabela)` serializa a tabela em JSON no payload.
        let comp = LuauComponent::from_source(
            "function enviar() broadcast('project_created', { id = '42', name = 'api' }) end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("enviar", None, &mut ctx);
        assert_eq!(ctx.broadcasts.len(), 1);
        assert_eq!(ctx.broadcasts[0].event, "project_created");
        let json: serde_json::Value = serde_json::from_str(&ctx.broadcasts[0].payload).unwrap();
        assert_eq!(json["id"], "42");
        assert_eq!(json["name"], "api");
    }

    #[test]
    fn close_window_pede_fechar_a_propria_janela() {
        let comp =
            LuauComponent::from_source("function sair() close_window() end", "t.gv", "c").unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        assert!(!ctx.close_self);
        comp.run("sair", None, &mut ctx);
        assert!(ctx.close_self);
    }

    #[test]
    fn minimizar_restaurar_e_alternar_a_propria_janela() {
        for (call, expected) in [
            ("minimize_window()", MinimizeRequest::Minimize),
            ("restore_window()", MinimizeRequest::Restore),
            ("toggle_minimize_window()", MinimizeRequest::Toggle),
        ] {
            let source = format!("function acao() {call} end");
            let comp = LuauComponent::from_source(&source, "t.gv", "c").unwrap();
            let mut data = crate::ContextMap::default();
            let mut ctx = Context::new(&mut data);
            comp.run("acao", None, &mut ctx);
            assert_eq!(ctx.minimize_self, Some(expected), "{call}");
        }
    }

    #[test]
    fn on_broadcast_recebe_evento_e_payload_decodificado() {
        // O handler global `on_broadcast(event, payload)` recebe o payload já
        // decodificado de JSON numa tabela Lua.
        let comp = LuauComponent::from_source(
            "function on_broadcast(event, payload)\n\
             ctx.got_event = event\n\
             ctx.got_name = payload.name\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.on_broadcast_inner("project_created", "{\"name\":\"api\"}", &mut ctx)
            .unwrap();
        assert_eq!(
            ctx.get("got_event").map(String::as_str),
            Some("project_created")
        );
        assert_eq!(ctx.get("got_name").map(String::as_str), Some("api"));
    }

    #[test]
    fn sse_scope_screen_marca_o_pedido_e_o_padrao_e_janela() {
        let mut comp = LuauComponent::from_source(
            "function init()\n\
               sse('http://ex/a', { scope = 'screen' })\n\
               sse('http://ex/b', {})\n\
               websocket('ws://ex/c', { scope = 'window' })\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.init(&mut ctx);
        let escopos: Vec<bool> = ctx.streams.iter().map(|r| r.scope_screen).collect();
        assert_eq!(escopos, vec![true, false, false]);
    }

    #[test]
    fn on_enter_e_on_leave_globais_rodam() {
        let mut comp = LuauComponent::from_source(
            "function on_enter() ctx.ev = 'entrou' end\n\
             function on_leave() ctx.ev = 'saiu' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        Component::on_enter(&mut comp, &mut ctx);
        assert_eq!(ctx.get("ev").map(String::as_str), Some("entrou"));
        Component::on_leave(&mut comp, &mut ctx);
        assert_eq!(ctx.get("ev").map(String::as_str), Some("saiu"));
    }

    #[test]
    fn on_destroy_global_roda_e_pode_fechar_o_stream() {
        // `on_destroy()` é o gancho de saída: aqui fecha o handle do SSE aberto
        // no `init`, o que vira um `StreamCommand` de `Close`.
        let mut comp = LuauComponent::from_source(
            "local conn\n\
             function init() conn = sse('http://ex/stream', {}) end\n\
             function on_destroy() conn:close() ctx.saiu = 'sim' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.init(&mut ctx);
        assert!(ctx.stream_cmds.is_empty());
        Component::on_destroy(&mut comp, &mut ctx);
        assert_eq!(ctx.get("saiu").map(String::as_str), Some("sim"));
        assert_eq!(ctx.stream_cmds.len(), 1);
        assert_eq!(ctx.stream_cmds[0].kind, StreamCommandKind::Close);
    }

    #[test]
    fn after_agenda_sem_suspender_e_dispara_o_handler() {
        let comp = LuauComponent::from_source(
            "function iniciar() after(50, 'disparou') end\n\
             function disparou() ctx.tocou = 'sim' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("iniciar", None, &mut ctx);
            assert_eq!(
                ctx.timers.len(),
                1,
                "after não deveria suspender a corrotina"
            );
            assert_eq!(ctx.timers[0].delay_ms, 50);
            id = ctx.timers[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer_inner(id, &mut ctx).unwrap();
        }
        assert_eq!(data.get("tocou").map(String::as_str), Some("sim"));
    }

    #[test]
    fn after_cancelado_pelo_handle_nao_dispara() {
        let comp = LuauComponent::from_source(
            "function iniciar() local t = after(50, 'disparou') t:cancel() end\n\
             function disparou() ctx.tocou = 'sim' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("iniciar", None, &mut ctx);
            id = ctx.timers[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer_inner(id, &mut ctx).unwrap();
        }
        assert_eq!(
            data.get("tocou"),
            None,
            "cancelado antes de vencer não deveria disparar"
        );
    }

    #[test]
    fn every_reagenda_apos_cada_disparo() {
        let comp = LuauComponent::from_source(
            "function iniciar() ctx.contador = 0 every(50, 'tique') end\n\
             function tique() ctx.contador = ctx.contador + 1 end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let first_id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("iniciar", None, &mut ctx);
            assert_eq!(
                ctx.timers.len(),
                1,
                "every não deveria suspender a corrotina"
            );
            first_id = ctx.timers[0].id;
        }

        let second_id;
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer_inner(first_id, &mut ctx).unwrap();
            assert_eq!(
                ctx.timers.len(),
                1,
                "cada disparo deveria reagendar o próximo"
            );
            second_id = ctx.timers[0].id;
        }
        assert_ne!(
            first_id, second_id,
            "a repetição usa um novo handle a cada disparo"
        );
        assert_eq!(data.get("contador").map(String::as_str), Some("1"));

        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer_inner(second_id, &mut ctx).unwrap();
        }
        assert_eq!(data.get("contador").map(String::as_str), Some("2"));
    }

    #[test]
    fn every_cancelado_para_de_reagendar() {
        let comp = LuauComponent::from_source(
            "function iniciar() ctx.contador = 0 handle = every(50, 'tique') end\n\
             function tique() ctx.contador = ctx.contador + 1 end\n\
             function parar() handle:cancel() end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();

        let first_id;
        {
            let mut ctx = Context::new(&mut data);
            comp.run("iniciar", None, &mut ctx);
            first_id = ctx.timers[0].id;
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.resume_timer_inner(first_id, &mut ctx).unwrap();
        }
        assert_eq!(data.get("contador").map(String::as_str), Some("1"));

        // Cancela antes do próximo disparo: não deve reagendar nem incrementar de novo.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("parar", None, &mut ctx);
        }
        assert_eq!(data.get("contador").map(String::as_str), Some("1"));
    }

    #[test]
    fn on_error_hook_e_chamado_quando_definido_em_vez_de_promover_a_toast() {
        let comp = LuauComponent::from_source(
            "function quebra() error('deu ruim') end\n\
             function on_error(msg) ctx.capturado = msg end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        {
            let mut ctx = Context::new(&mut data);
            comp.run("quebra", None, &mut ctx);
            assert!(
                ctx.toasts.is_empty(),
                "on_error definido não deveria também promover a um toast"
            );
        }
        assert!(
            data.get("capturado")
                .map(|s| s.contains("deu ruim"))
                .unwrap_or(false),
            "on_error deveria ter recebido a mensagem do erro"
        );
    }

    #[test]
    fn erro_sem_on_error_e_promovido_a_toast() {
        let comp =
            LuauComponent::from_source("function quebra() error('deu ruim') end", "t.gv", "c")
                .unwrap();
        let mut data = crate::ContextMap::default();
        let mut ctx = Context::new(&mut data);
        comp.run("quebra", None, &mut ctx);
        assert_eq!(
            ctx.toasts.len(),
            1,
            "sem on_error, o erro deveria virar toast visível"
        );
        assert_eq!(ctx.toasts[0].kind, crate::toasts::ToastKind::Error);
    }

    #[test]
    fn ctx_aceita_tabela_serializando_via_json() {
        let comp = LuauComponent::from_source(
            "function ir() ctx.obj = { a = 1, b = 'x' } end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "ir", None, crate::ContextMap::default());
        let raw = data
            .get("obj")
            .expect("ctx.obj deveria ter sido gravado (serializado como JSON)");
        let v: serde_json::Value = serde_json::from_str(raw).unwrap();
        assert_eq!(v["a"], 1);
        assert_eq!(v["b"], "x");
    }

    #[test]
    fn ctx_com_funcao_dentro_da_tabela_e_descartado_sem_afetar_o_resto() {
        let comp = LuauComponent::from_source(
            "function ir() ctx.ruim = { f = function() end } ctx.bom = 'ok' end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "ir", None, crate::ContextMap::default());
        assert_eq!(
            data.get("ruim"),
            None,
            "tabela com função dentro não é serializável"
        );
        assert_eq!(data.get("bom").map(String::as_str), Some("ok"));
    }

    #[test]
    fn viewport_reflete_o_tamanho_atual_do_motor() {
        let comp = LuauComponent::from_source(
            "function ler() local v = viewport() ctx.w = v.width ctx.h = v.height end",
            "t.gv",
            "c",
        )
        .unwrap();
        let mut data = crate::ContextMap::default();
        {
            let mut ctx = Context::new(&mut data);
            ctx.set_viewport((1024.0, 768.0));
            comp.run("ler", None, &mut ctx);
        }
        assert_eq!(data.get("w").map(String::as_str), Some("1024"));
        assert_eq!(data.get("h").map(String::as_str), Some("768"));
    }

    #[test]
    fn storage_persiste_entre_instancias_do_componente() {
        let dir = temp_dir("storage");
        let path = dir.join("t.gv");
        let script = "function salvar() storage.set('contador', ctx.contador) end\n\
                      function carregar() ctx.contador = storage.get('contador') end";

        let comp1 = LuauComponent::from_source(script, path.to_str().unwrap(), "app").unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("contador".into(), "7".into());
        let _ = drive(&comp1, "salvar", None, data);

        // Nova instância (simula reiniciar o processo): mesmo `path`/nome, então
        // o mesmo arquivo `.glacier-storage/app.json` — deveria ler o valor salvo.
        let comp2 = LuauComponent::from_source(script, path.to_str().unwrap(), "app").unwrap();
        let data2 = drive(&comp2, "carregar", None, crate::ContextMap::default());
        assert_eq!(data2.get("contador").map(String::as_str), Some("7"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn storage_remove_apaga_a_chave() {
        let dir = temp_dir("storage_remove");
        let path = dir.join("t.gv");
        let comp = LuauComponent::from_source(
            "function fluxo()\n\
               storage.set('k', 'v')\n\
               storage.remove('k')\n\
               ctx.depois = storage.get('k')\n\
               ctx.tipo = type(ctx.depois)\n\
             end",
            path.to_str().unwrap(),
            "app",
        )
        .unwrap();
        let data = drive(&comp, "fluxo", None, crate::ContextMap::default());
        assert_eq!(
            data.get("depois"),
            None,
            "storage.get de uma chave removida deveria ser nil"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn storage_path_usa_a_raiz_do_app_quando_definida() {
        let module_base = Path::new("/opt/app/scripts/app.luau");

        // Sem raiz (legado): relativo ao diretório do script.
        assert_eq!(
            storage_path(module_base, "app", None),
            PathBuf::from("/opt/app/scripts/.glacier-storage/app.json")
        );

        // Com raiz do app: grava sob ela, ignorando o local do script — é o que
        // torna o `storage` gravável quando os assets moram num caminho
        // read-only. O nome do componente é sanitizado (`:` vira `_`).
        let root = Path::new("/home/u/.local/share/rustploy");
        assert_eq!(
            storage_path(module_base, "app:main", Some(root)),
            PathBuf::from("/home/u/.local/share/rustploy/.glacier-storage/app_main.json")
        );
    }

    #[test]
    fn sandbox_nao_expoe_io_nem_os_execute() {
        // Fixa o contrato de segurança implícito do Luau (dialeto Roblox): sem
        // `io`, sem `os.execute` — um script não deveria conseguir abrir
        // arquivo arbitrário nem rodar processo.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               ctx.tem_io = tostring(io ~= nil)\n\
               local ok = pcall(function() return os.execute('echo oi') end)\n\
               ctx.os_execute_ok = tostring(ok)\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        assert_eq!(
            data.get("tem_io").map(String::as_str),
            Some("false"),
            "io não deveria estar disponível"
        );
        assert_eq!(
            data.get("os_execute_ok").map(String::as_str),
            Some("false"),
            "os.execute não deveria existir/funcionar"
        );
    }

    #[test]
    fn date_do_prelude_faz_aritmetica_de_calendario_sobre_iso() {
        // O contrato do módulo `date`: entra string ISO, sai string ISO, na
        // MESMA forma da entrada. Os casos abaixo são os que a aritmética à mão
        // costuma errar — fim de mês, bissexto, e a virada de dia pela hora.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               ctx.mes = date.add('2026-01-31', { months = 1 })\n\
               ctx.bissexto = date.add('2024-01-31', { months = 1 })\n\
               ctx.dia = date.add('2026-12-31', { days = 1 })\n\
               ctx.vira = date.add('2026-09-10 23:30', { minutes = 45 })\n\
               ctx.so_hora = date.add('23:30', { hours = 1 })\n\
               ctx.com_seg = date.add('2026-09-10 08:00:05', { seconds = 60 })\n\
               ctx.invalido = tostring(date.add('2026-02-31', { days = 1 }))\n\
               ctx.recua = date.add('2026-01-01', { days = -1 })\n\
               ctx.recua_mes = date.add('2026-03-31', { months = -1 })\n\
               local p = date.parse('2026-09-10 18:05:30')\n\
               ctx.partes = `{p.year}/{p.month}/{p.day} {p.hour}:{p.min}:{p.sec}`\n\
               ctx.seculo = tostring(date.days_in_month(2100, 2))\n\
               ctx.seculo_400 = tostring(date.days_in_month(2000, 2))\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        let g = |k: &str| data.get(k).map(String::as_str);
        // 31/01 + 1 mês gruda no fim de fevereiro, como o QDateEdit ao trocar
        // a seção do mês — e o ano bissexto muda a resposta.
        assert_eq!(g("mes"), Some("2026-02-28"));
        assert_eq!(g("bissexto"), Some("2024-02-29"));
        assert_eq!(g("dia"), Some("2027-01-01"));
        // A hora transborda para o dia quando há data...
        assert_eq!(g("vira"), Some("2026-09-11 00:15"));
        // ...e vira dentro do dia quando não há para onde transbordar.
        assert_eq!(g("so_hora"), Some("00:30"));
        // A forma da entrada é preservada: com segundos, sai com segundos.
        assert_eq!(g("com_seg"), Some("2026-09-10 08:01:05"));
        // Data que não existe é recusada (o parse do Luau é estrito, ao
        // contrário do `Instante` do widget).
        assert_eq!(g("invalido"), Some("nil"));
        // Delta negativo atravessa o ano para trás...
        assert_eq!(g("recua"), Some("2025-12-31"));
        // ...e o mês para trás gruda igual (31/03 - 1 mês = 28/02).
        assert_eq!(g("recua_mes"), Some("2026-02-28"));
        assert_eq!(g("partes"), Some("2026/9/10 18:5:30"));
        // A regra do século, que um `% 4` ingênuo erraria.
        assert_eq!(g("seculo"), Some("28"), "2100 não é bissexto");
        assert_eq!(g("seculo_400"), Some("29"), "2000 é bissexto");
    }

    #[test]
    fn date_compara_formas_diferentes_e_conta_dias() {
        // A pegadinha que o módulo existe para tirar da frente: como texto,
        // "2026-09-10 08:00" > "2026-09-10" só porque a string é mais longa.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               ctx.texto = tostring('2026-09-10 08:00' > '2026-09-10')\n\
               ctx.certo = tostring(date.is_after('2026-09-10 08:00', '2026-09-10'))\n\
               ctx.mesmo_dia = tostring(date.diff('2026-09-10 08:00', '2026-09-10'))\n\
               ctx.noites = tostring(date.diff('2026-09-12', '2026-09-10'))\n\
               ctx.segundos = tostring(date.diff_seconds('2026-09-10 08:00', '2026-09-10'))\n\
               ctx.wday = tostring(date.weekday('1970-01-01'))\n\
               ctx.fmt = date.format('2026-09-10 18:05', 'DD/MM/YYYY HHhmm')\n\
               ctx.recorte = tostring(date.date_of('2026-09-10 18:05'))\n\
               ctx.sem_hora = tostring(date.time_of('2026-09-10'))\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        let g = |k: &str| data.get(k).map(String::as_str);
        assert_eq!(g("texto"), Some("true"), "a comparação ingênua mente");
        assert_eq!(g("certo"), Some("true"), "08:00 é depois da meia-noite");
        // `diff` conta dias de CALENDÁRIO: mesmo dia, ainda que a hora difira.
        assert_eq!(g("mesmo_dia"), Some("0"));
        assert_eq!(g("noites"), Some("2"));
        assert_eq!(g("segundos"), Some("28800"));
        // 1970-01-01 foi quinta — wday 5, a mesma base do os.date("*t").
        assert_eq!(g("wday"), Some("5"));
        assert_eq!(g("fmt"), Some("10/09/2026 18h05"));
        assert_eq!(g("recorte"), Some("2026-09-10"));
        // Seção que a string não tem devolve nil, e não um "00:00" inventado.
        assert_eq!(g("sem_hora"), Some("nil"));
    }

    #[test]
    fn date_aceita_rfc3339_e_preserva_o_fuso() {
        // O formato que um backend fala. As asserções são todas
        // INDEPENDENTES DE FUSO — a máquina que roda o teste não importa.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               ctx.epoch_z = tostring(date.epoch('1970-01-01T00:00:00Z'))\n\
               ctx.epoch_off = tostring(date.epoch('1970-01-01T00:00:00-03:00'))\n\
               ctx.utc = tostring(date.to_utc('2026-07-06T12:34:56Z'))\n\
               ctx.utc_de_off = tostring(date.to_utc('2026-07-06T09:34:56-03:00'))\n\
               ctx.frac = tostring(date.to_utc('2026-07-06T12:34:56.789Z'))\n\
               ctx.compacto = tostring(date.to_utc('2026-07-06T09:34:56-0300'))\n\
               ctx.preserva = tostring(date.add('2026-07-06T12:34:56Z', { days = 1 }))\n\
               ctx.preserva_off = tostring(date.add('2026-07-06T12:34:56-03:00', { hours = 1 }))\n\
               ctx.from_epoch = tostring(date.from_epoch(0, true))\n\
               ctx.segundos = tostring(date.diff_seconds('2026-07-06T12:00:00Z', '2026-07-06T10:00:00Z'))\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        let g = |k: &str| data.get(k).map(String::as_str);
        assert_eq!(g("epoch_z"), Some("0"));
        // O mesmo relógio de parede três horas a oeste é três horas DEPOIS.
        assert_eq!(g("epoch_off"), Some("10800"));
        assert_eq!(g("utc"), Some("2026-07-06 12:34:56"));
        assert_eq!(
            g("utc_de_off"),
            Some("2026-07-06 12:34:56"),
            "-03:00 tem de bater com o mesmo instante em Z"
        );
        // Fração de segundo entra e é descartada; `±HHMM` sem dois-pontos vale.
        assert_eq!(g("frac"), Some("2026-07-06 12:34:56"));
        assert_eq!(g("compacto"), Some("2026-07-06 12:34:56"));
        // `add` devolve na mesma forma: com `T` e com o fuso que entrou.
        assert_eq!(g("preserva"), Some("2026-07-07T12:34:56Z"));
        assert_eq!(g("preserva_off"), Some("2026-07-06T13:34:56-03:00"));
        assert_eq!(g("from_epoch"), Some("1970-01-01 00:00:00"));
        assert_eq!(g("segundos"), Some("7200"));
    }

    #[test]
    fn date_normaliza_para_hora_local_antes_de_comparar() {
        // A propriedade que importa e que não depende do fuso da máquina: um
        // valor com fuso e a conversão dele para local são o MESMO instante, e
        // o módulo tem de enxergar isso sozinho, sem quem chama converter.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               local z = '2026-07-06T12:34:56Z'\n\
               ctx.mesmo = tostring(date.compare(z, date.to_local(z)))\n\
               ctx.ida_volta = tostring(date.epoch(date.to_local(z)) - date.epoch(z))\n\
               ctx.utc_local = tostring(date.to_utc(date.to_local(z)))\n\
               ctx.relogio = tostring(math.abs(date.epoch(date.now(true)) - os.time()) <= 1)\n\
               ctx.epoch_hoje = tostring(date.from_epoch(date.epoch(date.today())) ~= nil)\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        let g = |k: &str| data.get(k).map(String::as_str);
        assert_eq!(g("mesmo"), Some("0"), "o mesmo instante em duas escritas");
        assert_eq!(g("ida_volta"), Some("0"));
        assert_eq!(
            g("utc_local"),
            Some("2026-07-06 12:34:56"),
            "local -> UTC tem de voltar ao valor original"
        );
        // `date.now()` é hora local, então `epoch` dela tem de bater com o
        // relógio do sistema. É o que fixa a convenção "sem fuso = local".
        assert_eq!(g("relogio"), Some("true"));
        assert_eq!(g("epoch_hoje"), Some("true"));
    }

    #[test]
    fn date_le_o_relogio_local_no_formato_dos_campos() {
        // `today`/`now`/`time` saem do os.date do próprio Luau — nenhuma crate
        // de data no motor. O teste fixa o FORMATO (que é o contrato com os
        // widgets), não o instante.
        let comp = LuauComponent::from_source(
            "function checar()\n\
               ctx.hoje = date.today()\n\
               ctx.agora = date.now()\n\
               ctx.agora_s = date.now(true)\n\
               ctx.hora = date.time()\n\
               ctx.ida_e_volta = tostring(date.diff(date.today(), date.today()))\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "checar", None, crate::ContextMap::default());
        let hoje = data.get("hoje").expect("date.today()");
        assert_eq!(hoje.len(), 10, "today = YYYY-MM-DD, deu {hoje}");
        assert_eq!(data.get("agora").map(String::len), Some(16));
        assert_eq!(data.get("agora_s").map(String::len), Some(19));
        assert_eq!(data.get("hora").map(String::len), Some(5));
        // O que o relógio devolve tem de voltar a entrar no módulo.
        assert_eq!(data.get("ida_e_volta").map(String::as_str), Some("0"));
    }

    #[test]
    fn exemplo_navegacao_luau_login_correto_navega_para_o_dashboard() {
        let comp =
            LuauComponent::from_file("examples/navegacao_luau/login.gv", "login_luau").unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("usuario".into(), "admin".into());
        data.insert("senha".into(), "123".into());
        let mut ctx = Context::new(&mut data);
        comp.run("entrar", None, &mut ctx);
        match ctx.nav {
            Some(crate::component::Nav::To(ref s)) => assert_eq!(s, "dashboard_luau"),
            _ => panic!("credenciais corretas deveriam navegar para dashboard_luau"),
        }
    }

    #[test]
    fn exemplo_navegacao_luau_login_errado_nao_navega_e_seta_erro() {
        let comp =
            LuauComponent::from_file("examples/navegacao_luau/login.gv", "login_luau").unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("usuario".into(), "quemquer".into());
        data.insert("senha".into(), "errada".into());
        {
            let mut ctx = Context::new(&mut data);
            comp.run("entrar", None, &mut ctx);
            assert!(
                ctx.nav.is_none(),
                "credenciais erradas não deveriam navegar"
            );
        }
        assert!(data.get("erro").map(|s| !s.is_empty()).unwrap_or(false));
    }

    #[test]
    fn exemplo_navegacao_luau_dashboard_sai_volta_e_limpa_senha() {
        let comp =
            LuauComponent::from_file("examples/navegacao_luau/dashboard.gv", "dashboard_luau")
                .unwrap();
        let mut data = crate::ContextMap::default();
        data.insert("senha".into(), "123".into());
        {
            let mut ctx = Context::new(&mut data);
            comp.run("sair", None, &mut ctx);
            assert!(matches!(ctx.nav, Some(crate::component::Nav::Back)));
        }
        assert_eq!(data.get("senha"), None, "sair deveria limpar ctx.senha");
    }

    #[test]
    fn exemplo_robustez_luau_exercita_timers_storage_viewport_ctx_tabela_e_erro() {
        let storage_file = PathBuf::from("examples/robustez_luau/.glacier-storage/robustez.json");
        let _ = std::fs::remove_file(&storage_file);

        let comp =
            LuauComponent::from_file("examples/robustez_luau/robustez.gv", "robustez").unwrap();
        let mut data = crate::ContextMap::default();

        // init() lê o storage (vazio na primeira vez) e semeia os defaults.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("init", None, &mut ctx);
        }
        assert_eq!(data.get("rascunho").map(String::as_str), Some(""));

        // after(): agenda sem suspender; cancelar impede o disparo.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("iniciar_temporizador", None, &mut ctx);
            assert_eq!(ctx.timers.len(), 1);
        }
        {
            let mut ctx = Context::new(&mut data);
            comp.run("cancelar_temporizador", None, &mut ctx);
        }
        assert_eq!(data.get("status").map(String::as_str), Some("cancelado"));

        // viewport(): reflete o que o motor informou via Context::set_viewport.
        {
            let mut ctx = Context::new(&mut data);
            ctx.set_viewport((800.0, 600.0));
            comp.run("ler_viewport", None, &mut ctx);
        }
        assert_eq!(data.get("largura").map(String::as_str), Some("800"));
        assert_eq!(data.get("altura").map(String::as_str), Some("600"));

        // ctx aceita tabela: gerar_prefs grava JSON, não desaparece.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("gerar_prefs", None, &mut ctx);
        }
        let prefs: serde_json::Value =
            serde_json::from_str(data.get("prefs").expect("prefs deveria ter sido gravado"))
                .unwrap();
        assert_eq!(prefs["tema"], "escuro");
        assert_eq!(prefs["volume"], 7);

        // erro visível: provocar_erro falha, on_error captura e mostra um toast.
        {
            let mut ctx = Context::new(&mut data);
            comp.run("provocar_erro", None, &mut ctx);
            assert_eq!(
                ctx.toasts.len(),
                1,
                "on_error do exemplo deveria mostrar um toast"
            );
        }
        assert!(
            data.get("ultimo_erro")
                .map(|s| s != "(nenhum ainda)")
                .unwrap_or(false)
        );

        // storage: salvar e reler numa instância NOVA (simula reiniciar o app).
        data.insert("rascunho".into(), "anotação importante".into());
        {
            let mut ctx = Context::new(&mut data);
            comp.run("salvar_rascunho", None, &mut ctx);
        }
        let comp2 =
            LuauComponent::from_file("examples/robustez_luau/robustez.gv", "robustez").unwrap();
        let mut data2 = crate::ContextMap::default();
        {
            let mut ctx2 = Context::new(&mut data2);
            comp2.run("init", None, &mut ctx2);
        }
        assert_eq!(
            data2.get("rascunho").map(String::as_str),
            Some("anotação importante")
        );

        let _ = std::fs::remove_file(&storage_file);
    }

    /// `append_file` acrescenta em vez de sobrescrever, cria o arquivo na
    /// primeira chamada e os diretórios que faltarem — é o que sustenta um log
    /// que sobrevive a um crash no meio de uma produção longa.
    #[test]
    fn append_file_cria_e_acrescenta_sem_substituir() {
        let dir = std::env::temp_dir().join(format!("glacier_append_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let alvo = dir.join("sub").join("log.txt");
        let comp = LuauComponent::from_source(
            &format!(
                "function escrever()\n\
                   append_file({0:?}, 'linha 1\\n')\n\
                   append_file({0:?}, 'linha 2\\n')\n\
                 end",
                alvo.to_str().unwrap()
            ),
            "t.gv",
            "c",
        )
        .unwrap();
        drive(&comp, "escrever", None, crate::ContextMap::default());

        let conteudo =
            std::fs::read_to_string(&alvo).expect("o arquivo (e o diretório) foi criado");
        assert_eq!(
            conteudo, "linha 1\nlinha 2\n",
            "a segunda chamada não pode substituir a primeira"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `write_file`/`read_file` levam e trazem **bytes**: NUL, 0xFF e uma sequência que não é UTF-8
    /// atravessam intactos (antes o `write_file` recebia `String` e recusava o binário).
    #[test]
    fn write_file_e_read_file_preservam_bytes_fora_de_utf8() {
        let dir = std::env::temp_dir().join(format!("glacier_bytes_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let alvo = dir.join("dados.bin");
        let comp = LuauComponent::from_source(
            &format!(
                "function gravar()\n\
                   local ok = write_file({0:?}, '\\0\\255\\192\\1fim')\n\
                   local lido, erro = read_file({0:?})\n\
                   ctx.tamanho = tostring(#lido)\n\
                   ctx.igual = tostring(lido == '\\0\\255\\192\\1fim')\n\
                   local nada, motivo = read_file({0:?} .. '.nao-existe')\n\
                   ctx.ausente = tostring(nada == nil and motivo ~= nil)\n\
                 end",
                alvo.to_str().unwrap()
            ),
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "gravar", None, crate::ContextMap::default());
        assert_eq!(std::fs::read(&alvo).unwrap(), b"\0\xff\xc0\x01fim");
        assert_eq!(data.get("tamanho").map(String::as_str), Some("7"));
        assert_eq!(data.get("igual").map(String::as_str), Some("true"));
        assert_eq!(data.get("ausente").map(String::as_str), Some("true"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `base64` vai e volta com bytes fora de UTF-8, e `decode` de lixo devolve `nil, mensagem`.
    #[test]
    fn base64_codifica_e_decodifica_bytes() {
        let comp = LuauComponent::from_source(
            "function testar()\n\
               local original = '\\0\\255\\128ok'\n\
               local texto = base64.encode(original)\n\
               ctx.texto = texto\n\
               ctx.volta = tostring(base64.decode(texto) == original)\n\
               local nada, erro = base64.decode('***')\n\
               ctx.invalido = tostring(nada == nil and erro ~= nil)\n\
             end",
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "testar", None, crate::ContextMap::default());
        assert_eq!(data.get("texto").map(String::as_str), Some("AP+Ab2s="));
        assert_eq!(data.get("volta").map(String::as_str), Some("true"));
        assert_eq!(data.get("invalido").map(String::as_str), Some("true"));
    }

    /// `zip_dir` compacta a árvore inteira (arquivo no topo + arquivo numa
    /// subpasta) e escreve o `.zip` já no caminho de destino, criando os
    /// diretórios pais que faltarem — reabre o resultado com
    /// `zip::ZipArchive` e confere nomes/conteúdo, provando que o roteiro
    /// completo (`open_file`/`pick_folder` → `zip_dir` direto no destino
    /// escolhido) produz um arquivo válido sem precisar de um diálogo real.
    #[test]
    fn zip_dir_compacta_arvore_e_escreve_no_destino() {
        let base = std::env::temp_dir().join(format!("glacier_zip_{}", std::process::id()));
        let origem = base.join("origem");
        let destino = base.join("saida").join("obra.zip");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(origem.join("sub")).unwrap();
        std::fs::write(origem.join("raiz.txt"), "conteúdo raiz").unwrap();
        std::fs::write(origem.join("sub").join("filho.txt"), "conteúdo filho").unwrap();

        let comp = LuauComponent::from_source(
            &format!(
                "function compactar()\n\
                   local ok, erro = zip_dir({0:?}, {1:?})\n\
                   ctx.ok = tostring(ok)\n\
                   ctx.erro = erro or ''\n\
                 end",
                origem.to_str().unwrap(),
                destino.to_str().unwrap()
            ),
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "compactar", None, crate::ContextMap::default());
        assert_eq!(
            data.get("ok").map(String::as_str),
            Some("true"),
            "{:?}",
            data.get("erro")
        );

        let arquivo = std::fs::File::open(&destino).expect("o .zip (e a pasta pai) foi criado");
        let mut zip = zip::ZipArchive::new(arquivo).unwrap();
        let mut raiz = zip.by_name("raiz.txt").unwrap();
        let mut conteudo = String::new();
        std::io::Read::read_to_string(&mut raiz, &mut conteudo).unwrap();
        assert_eq!(conteudo, "conteúdo raiz");
        drop(raiz);
        let mut filho = zip.by_name("sub/filho.txt").unwrap();
        let mut conteudo_filho = String::new();
        std::io::Read::read_to_string(&mut filho, &mut conteudo_filho).unwrap();
        assert_eq!(conteudo_filho, "conteúdo filho");

        let _ = std::fs::remove_dir_all(&base);
    }

    /// `zip_write` + `zip_read` fecham o ciclo: o que se grava volta igual, na
    /// mesma ordem, e uma subpasta aparece com `dir = true`.
    #[test]
    fn zip_write_e_zip_read_fazem_round_trip() {
        let base = std::env::temp_dir().join(format!("glacier_zip_rw_{}", std::process::id()));
        let destino = base.join("saida").join("texto.zip");
        let _ = std::fs::remove_dir_all(&base);

        let comp = LuauComponent::from_source(
            &format!(
                "function ida_e_volta()\n\
                   local ok, erro = zip_write({0:?}, {{\n\
                     {{ name = 'a.yml', text = 'um: 1' }},\n\
                     {{ name = 'b.toml', text = 'dois = 2' }},\n\
                   }})\n\
                   local lido = zip_read({0:?})\n\
                   ctx.ok = tostring(ok and lido.ok)\n\
                   ctx.erro = erro or lido.error or ''\n\
                   ctx.n = tostring(#lido.entries)\n\
                   ctx.nome = lido.entries[2].name\n\
                   ctx.texto = lido.entries[2].text\n\
                   ctx.ausente = tostring(zip_read('/nao/existe.zip').ok)\n\
                 end",
                destino.to_str().unwrap()
            ),
            "t.gv",
            "c",
        )
        .unwrap();
        let data = drive(&comp, "ida_e_volta", None, crate::ContextMap::default());
        assert_eq!(
            data.get("ok").map(String::as_str),
            Some("true"),
            "{:?}",
            data.get("erro")
        );
        assert_eq!(data.get("n").map(String::as_str), Some("2"));
        assert_eq!(data.get("nome").map(String::as_str), Some("b.toml"));
        assert_eq!(data.get("texto").map(String::as_str), Some("dois = 2"));
        assert_eq!(data.get("ausente").map(String::as_str), Some("false"));

        let _ = std::fs::remove_dir_all(&base);
    }

    // ── `script` citado em comentário XML ──────────────────────────────────
    //
    // `eval::strip_script` sempre pulou comentários; estas três funções não —
    // elas faziam um `find("<script")` cru. O markup ia para o parser sem o
    // bloco certo enquanto o Luau compilava o texto errado: o corpo "extraído"
    // começava no `>` da tag CITADA e ia até o `` de verdade,
    // arrastando o resto do comentário e a tag de abertura real como se fossem
    // código. O erro saía como um `syntax error` na linha 1, sem nada que
    // apontasse para o comentário. Encontrado escrevendo os templates do
    // `glacier new`, que documentavam a própria tag num comentário.

    /// Um `script` citado num comentário não abre bloco: o corpo extraído é o
    /// do bloco de verdade, que vem depois.
    #[test]
    fn extract_script_ignora_script_citado_em_comentario() {
        let markup = r#"<screen>
            <!-- mova para um arquivo com <script src="a.luau"> quando crescer -->
            <script>
            function init() end
            </script>
        </screen>"#;

        let corpo = extract_script(markup).expect("o bloco de verdade");
        assert!(corpo.contains("function init() end"));
        assert!(
            !corpo.contains("quando crescer"),
            "o corpo veio do comentário: {corpo:?}"
        );
    }

    /// E o `src` lido é o do bloco de verdade — não o citado no comentário, que
    /// mandaria o motor ler um arquivo que ninguém escreveu.
    #[test]
    fn extract_script_src_ignora_script_citado_em_comentario() {
        let markup = r#"<screen>
            <!-- exemplo: <script src="exemplo.luau"></script> -->
            <script src="real.luau"></script>
        </screen>"#;

        assert_eq!(extract_script_src(markup).as_deref(), Some("real.luau"));
    }

    /// Um template cujo ÚNICO `<script` está num comentário não tem script
    /// nenhum: ele segue só-UI, e suas ações caem na tela que o hospeda.
    ///
    /// O par `script</script>` COMPLETO dentro do comentário é o que dá
    /// dentes ao teste: com só a tag de abertura citada, a varredura antiga já
    /// devolvia `None` — por não achar um `` adiante, e não por ter
    /// entendido o comentário.
    #[test]
    fn has_script_e_falso_quando_a_unica_tag_esta_comentada() {
        let markup = r#"<component>
            <!-- Sem <script>codigo()</script>: o comportamento vive em Rust. -->
            <column />
        </component>"#;

        assert!(!has_script(markup));
        assert_eq!(extract_script(markup), None);
        assert_eq!(extract_script_src(markup), None);
    }

    /// As duas varreduras precisam concordar sobre ONDE o bloco começa: se
    /// discordarem, o parser tira um trecho e o Luau compila outro.
    #[test]
    fn strip_script_e_extract_script_veem_o_mesmo_bloco() {
        let markup = r#"<screen>
            <!-- <script src="fantasma.luau"> -->
            <script>
            function somar() ctx.n = "1" end
            </script>
        </screen>"#;

        let (_markup, do_strip) = crate::eval::strip_script(markup);
        assert_eq!(do_strip.as_deref(), extract_script(markup).as_deref());
    }
}
