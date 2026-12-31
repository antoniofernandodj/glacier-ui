use crate::ContextMap;
use crate::error::{Diagnostic, GlacierError, Result};
use crate::stylesheet::StyleRule;
use roxmltree::Node;

/// O que o `screen` de um template diz sobre a **janela** que o hospeda.
///
/// ```gv
/// screen(title = "Detalhe do serviço", size = "960 700", min-size = "640 480") {
///   resources {
///     style { … }
///   }
///   column("…")
/// }
/// ```
///
/// Tudo é opcional: um campo `None` significa "não opino", e quem abre a janela
/// decide (o builder do [`crate::GlacierDaemon`] para a principal, o
/// [`crate::component::WindowSpec`] para as filhas).
///
/// Só vale quando o template é a **tela** de uma janela. Num `.gv` usado como
/// componente (`import`), não há janela a que estes valores se apliquem e eles
/// são ignorados.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScreenMeta {
    /// Título da barra de janela. Acompanha a navegação: ir para outra tela que
    /// declara `title` troca o título da janela.
    pub title: Option<String>,
    /// Tamanho inicial `(largura, altura)`, de `size="960 700"`.
    pub size: Option<(f32, f32)>,
    /// Tamanho mínimo `(largura, altura)`, de `min-size="640 480"`.
    pub min_size: Option<(f32, f32)>,
    /// Se a janela pode ser redimensionada (`resizable="false"`).
    pub resizable: Option<bool>,
    /// Tamanho máximo `(largura, altura)`, de `max_size="1600 1000"`.
    pub max_size: Option<(f32, f32)>,
    /// `fixed_size="800 600"`: o tamanho, o mínimo e o máximo ao mesmo tempo, e
    /// a janela deixa de ser redimensionável. Não convive com `size`,
    /// `min_size`, `max_size` nem `resizable` no mesmo `screen` (erro de
    /// parse).
    pub fixed_size: Option<(f32, f32)>,
    /// `decorations="false"`: sem a moldura do sistema (barra de título,
    /// bordas) — para uma titlebar própria com `window:drag`/`window:close`.
    pub decorations: Option<bool>,
    /// `icon="views/assets/icone.png"`: o ícone da janela, lido pela fonte de
    /// assets do app (o mesmo caminho de um `link(href)`).
    pub icon: Option<String>,
}

impl ScreenMeta {
    /// Nenhum atributo declarado — um `screen` que só agrupa recursos.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// O tamanho com que a janela abre: o `fixed_size`, se houver, ou o `size`.
    pub fn effective_size(&self) -> Option<(f32, f32)> {
        self.fixed_size.or(self.size)
    }
}

/// O `app(...)` que é a **raiz** de um arquivo: o que é do **aplicativo**, e não
/// de uma tela. Ver `docs/PLANO_APP_TELAS.md`.
///
/// Lido pelo [`crate::GlacierDaemon`] **antes** de subir o iced — a instância
/// única é decidida antes de qualquer janela existir, e o diretório de dados
/// precisa estar definido antes do primeiro motor. Só existe na raiz: nenhuma
/// tela tem como discordar dele (`id`, instância única, geometria, bandeja).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AppMeta {
    /// Identifica o app: é a chave da instância única e o nome do diretório de
    /// dados (`$XDG_DATA_HOME/id`, `%APPDATA%\id`, …).
    pub id: String,
    /// `single_instance="true"`: uma segunda execução foca a primeira e sai.
    pub single_instance: bool,
    /// `remember_geometry="true"`: tamanho e posição da principal gravados ao
    /// fechar e restaurados ao abrir, no diretório de dados.
    pub remember_geometry: bool,
    /// Os atributos da **janela principal** (`size`, `min_size`, `max_size`,
    /// `fixed_size`, `resizable`, `decorations`, `icon`) — a única janela que o
    /// daemon abre sem ninguém pedir. O `title` fica de fora: ele é da tela e
    /// acompanha a navegação.
    pub window: ScreenMeta,
    /// `antialiasing = false`: desliga o MSAA do renderer. `None` = o default do
    /// daemon (ligado). O builder (`.antialiasing(…)`) vence.
    pub antialiasing: Option<bool>,
    /// `toast_period = 250`: período (ms) do tick que expira toasts.
    pub toast_period: Option<u64>,
    /// `reload_period = 500`: período (ms) do tick de hot-reload.
    pub reload_period: Option<u64>,
    /// `font = "JetBrains Mono"`: a família da fonte padrão de todas as janelas
    /// (uma das declaradas com `font(...)` no `resources`, ou uma do sistema).
    pub font: Option<String>,
    /// `mono_font = "JetBrains Mono"`: a família que `font: mono` (`.gss`) e
    /// `font = mono` (markup) resolvem. Sem ele, `mono` é a mono do sistema.
    pub mono_font: Option<String>,
    /// `gss_strict = true`: propriedade desconhecida num `.gss` é ERRO (a tela
    /// não carrega), não aviso. Ver `crate::stylesheet::set_estrito`.
    pub gss_strict: bool,
    /// `busy_buttons = true`: todo botão fica desabilitado enquanto o handler
    /// do próprio `on_click` está rodando (a corrotina dele suspensa num
    /// `fetch`/diálogo). Ver `crate::eval::ocupado`.
    pub busy_buttons: bool,
    /// A semântica de cor do CSS — `background` é o fundo e `color` a cor do
    /// conteúdo em todo widget — é o padrão desde a 0.171 (Frente 8). Só
    /// `gss_color = legacy` (depreciado) a desliga: o `color` de `button`,
    /// `select`, `comboedit` e `menu` volta a ser o fundo. Ver
    /// `crate::eval::set_cor_css`.
    pub gss_color_css: bool,
    /// `imports = local`: o nome dado por um `link(rel = import, as = X)` vale só
    /// no arquivo que importou (Frente 11 do `TODO.md`). Sem isto, o nome é do
    /// app inteiro e vence quem importou primeiro.
    pub imports_local: bool,
    /// `busy_release = toast`: o primeiro `toast` de uma corrotina libera o botão
    /// ocupado dela, em vez de esperar o handler terminar (Frente 4).
    pub busy_release_toast: bool,
    /// `application_id = "meu-app"`: o `application_id` (Wayland/X11) das
    /// janelas, que o desktop usa para casar a janela com o `.desktop`. Só
    /// existe no Linux; nas outras plataformas é ignorado.
    pub application_id: Option<String>,
    /// As fontes embutidas declaradas com `font(src = …, family = …)` no
    /// `resources` do `app`.
    pub fonts: Vec<FontDecl>,
}

/// Uma `font(src = "assets/fonts/X.ttf", family = "Nome")` do `resources` do `app`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FontDecl {
    /// O arquivo `.ttf`/`.otf`, lido pela fonte de assets.
    pub src: String,
    /// O nome de família com que `font = "…"` (markup) e `font_family` (`.gss`)
    /// a chamam. Sem ele a fonte é carregada, mas nada a pede pelo nome.
    pub family: Option<String>,
}

/// O manifesto de um arquivo com raiz `app`: o [`AppMeta`], a bandeja, as
/// declarações globais (`resources` do `app`) e as telas.
#[derive(Debug, Clone)]
pub struct AppManifest {
    pub app: AppMeta,
    pub tray: Option<TrayMeta>,
    /// As declarações do `resources` do `app` (`link`, `style`, `component`,
    /// `dialog`, `import`), somadas às de cada tela.
    pub decls: Vec<UiNode>,
    pub screens: Vec<ScreenDecl>,
    /// O bloco `script` cru do `resources` do `app`: o script do app inteiro,
    /// que roda uma vez por janela, antes do `init` de qualquer tela (ver
    /// `docs/PLANO_SCRIPT_APP.md`).
    pub script: Option<String>,
}

/// Um `screen(...)` filho do `app`.
#[derive(Debug, Clone)]
pub struct ScreenDecl {
    /// O nome de navegação (`navigate_to`, `open_window`).
    pub name: String,
    pub initial: bool,
    /// O `title` da tela, para quem precisa dele antes de registrá-la.
    pub title: Option<String>,
    pub source: ScreenSource,
}

/// De onde vem o conteúdo de uma [`ScreenDecl`].
// `Inline` carrega uma árvore inteira e as outras variantes quase nada; o clippy
// pede um `Box`. Há um destes por tela, lido uma vez no boot — o tamanho não
// pesa, e o `Box` quebraria quem casa `ScreenSource::Inline { tree, .. }`.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum ScreenSource {
    /// O corpo escrito no próprio manifesto: a árvore já montada (a mesma que um
    /// arquivo com raiz `screen` produziria) e o bloco `script` cru, se houver.
    Inline {
        tree: UiNode,
        script: Option<String>,
    },
    /// `src = "..."`: um arquivo com raiz `screen`/`component`, como sempre.
    File(String),
    /// Sem corpo e sem `src`: servida por um `impl Component` registrado em Rust
    /// com este nome.
    Rust,
}

/// A `tray` do `resources` do template principal: o ícone de bandeja e o
/// menu dele. Lida antes do boot, como o [`AppMeta`]. Ver [`crate::tray`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrayMeta {
    /// Caminho do ícone, lido pela fonte de assets.
    pub icon: String,
    /// Texto do tooltip. `None` usa o título da janela principal.
    pub tooltip: Option<String>,
    pub items: Vec<TrayItemDecl>,
}

/// Um item do menu da `tray`: `item`, `check` ou `separator`.
#[derive(Debug, Clone, PartialEq)]
pub struct TrayItemDecl {
    pub kind: TrayItemKind,
    /// `id="…"`, ou um gerado pela posição quando não veio.
    pub id: String,
    /// O rótulo; aceita `{chave}` do contexto da janela principal.
    pub label: String,
    /// Só no `check`: `checked="{chave}"`, lido como truthy.
    pub checked: Option<String>,
    /// A ação do clique: `tray:open`, `tray:quit`, `notifications:toggle`, ou
    /// qualquer outra, entregue ao script/`update` da tela principal.
    pub on_click: Option<String>,
}

/// O tipo de um [`TrayItemDecl`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayItemKind {
    Item,
    Check,
    Separator,
}

/// Os metadados de um `dialog(name = "…")` declarado no `resources` — a
/// moldura do modal, sem o conteúdo.
///
/// O conteúdo é o **corpo** da tag, e ele segue o caminho de qualquer outro
/// template: vira um componente registrado sob `name`, avaliado e montado pelo
/// mesmo `render_node` de uma tela. Esta struct guarda só o que emoldura esse
/// corpo — o que no Qt seriam os argumentos do `QDialog`/`QMessageBox`, e o que
/// aqui vira um [`crate::dialogs::DialogSpec`] em
/// `GlacierUI::dialog_spec`.
///
/// Os botões são escritos num bloco `actions` dentro do `dialog`:
///
/// ```gv
/// dialog(name = editar_perfil, title = "Editar perfil") {
///   form("…")
///   actions {
///     button("Cancelar")
///     button("Salvar", on_click = salvar_perfil)
///   }
/// }
/// ```
///
/// A lista compacta `buttons = "Cancelar::neutral|Salvar:salvar_perfil:accept"`,
/// na forma `Rótulo:acao:papel`, segue valendo.
///
/// Sem `buttons`, o diálogo nasce com um `OK`/`Cancelar` — o par que um
/// `QDialog` padrão traz, e o que um formulário quer em 90% dos casos.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DialogMeta {
    /// O nome pelo qual `dialog:nome` (e `ctx.show_dialog`) o abrem — e também
    /// o nome do template do corpo, porque são a mesma coisa.
    pub name: String,
    /// Título do cartão. Vazio esconde a linha do cabeçalho inteira.
    pub title: Option<String>,
    /// Texto acima do corpo. Quase sempre ausente num diálogo com conteúdo — o
    /// conteúdo já diz o que ele pede.
    pub message: Option<String>,
    /// `information`/`warning`/`error`/`question`/`none`. Ausente = nenhum.
    pub icon: Option<String>,
    /// A lista compacta de botões, `Rótulo:acao:papel` separados por `|`.
    pub buttons: Option<String>,
    /// Os botões escritos como filhos, num bloco `actions { button("…", on_click = …) }`.
    /// `Some` (mesmo vazio) manda sobre `buttons`; `None` = bloco ausente. O rótulo
    /// guarda o texto **cru**: `{t('…')}` e `{chave}` são resolvidos ao abrir.
    pub actions: Option<Vec<DialogActionMeta>>,
    /// Se clicar no fundo escurecido fecha o diálogo. Default `true`, como no
    /// [`crate::dialogs::DialogSpec`] cru.
    pub dismissible: Option<bool>,
}

/// Um botão do bloco `actions` de um `dialog`: `button("Salvar", on_click = salvar,
/// role = accept)`. Sem `on_click` o botão só fecha o diálogo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DialogActionMeta {
    /// O texto do botão, ainda com `{interpolação}`.
    pub label: String,
    /// A ação despachada ao clicar; ausente ou vazia = só fecha.
    pub action: Option<String>,
    /// `accept`/`neutral`/`destructive`. Ausente: `accept` se há ação, `neutral` se não.
    pub role: Option<String>,
    /// `Some(valor)` quando é um `choice(…, value = …)`: o botão **devolve** esse
    /// valor a quem abriu o diálogo com `open_dialog` (e não despacha ação).
    pub value: Option<String>,
}

/// Uma prop declarada no `props` de um `component` — o **contrato** do
/// componente com quem o usa.
///
/// ```gv
/// component {
///   props {
///     prop(name = label)
///     prop(name = accent, default = 0)
///   }
///   …
/// }
/// ```
///
/// Antes disso o contrato existia só como comentário no topo do arquivo, e
/// nada o verificava. O custo era pior do que "prop ausente vira vazio": as
/// props entram como uma **camada** sobre o contexto de quem usa, e um lookup
/// que falha na camada cai para o contexto de baixo — então `<StatCard
/// labl="CPU"/>` não renderiza vazio, renderiza o `label` que existir no
/// contexto global. Um typo era indetectável até alguém ver o valor errado na
/// tela.
///
/// Declarar é **opcional**: um `component` sem `props` se comporta como
/// sempre (nada é checado). A partir do momento em que existe um `props`, ele
/// é a verdade — prop passada e não declarada é erro, e prop declarada sem
/// `default` é obrigatória.
#[derive(Debug, Clone, PartialEq)]
pub struct PropDecl {
    /// Nome da prop, como quem usa o componente a escreve (`label="…"`).
    pub name: String,
    /// Valor usado quando quem chama não passa a prop. `None` torna a prop
    /// **obrigatória**: a ausência vira erro em vez de cair no contexto global.
    pub default: Option<String>,
    /// `prop(component, name = vazio)` — o valor da prop é o **nome de um
    /// componente**, que o template desenha com `render(component = @vazio)`
    /// ou `fallback="{vazio}"`. O marcador é um atributo sem valor.
    ///
    /// Tem dois efeitos: a fronteira do componente confere o nome no uso (ver
    /// `GlacierError::NotAComponent`), e a extensão do VS Code sabe que o valor
    /// daquele atributo leva a um componente.
    pub component: bool,
    /// `prop(name = ativo, type = bool)` — o tipo do valor. `None` = qualquer um
    /// (o comportamento de antes). Ver [`TipoProp`].
    pub tipo: Option<TipoProp>,
    /// Campo de um `app_store` exposto pelo ViewModel: o `::value = @nome` (aqui e num
    /// `scope = parent`) grava nesta chave, não no estado da instância.
    pub chave: Option<String>,
    /// Declarado num `state { … }` do componente, não num `props { … }`: o valor é
    /// do componente, e quem usa não o passa. Chega ao parser como
    /// `prop(nome, default = …, estado)` (ver a Frente 2 do `TODO.md`).
    pub estado: bool,
}

pub use glacier_markup::tipos::TipoProp;

/// Os atributos que o `screen` aceita, um grupo por campo do [`ScreenMeta`].
/// A leitura (`from_node`) e a validação (`validate_header`) usam estas mesmas
/// listas, para não existir um atributo que uma delas conheça e a outra não.
const SCREEN_TITLE_ATTRS: &[&str] = &["title"];
const SCREEN_SIZE_ATTRS: &[&str] = &["size"];
const SCREEN_MIN_SIZE_ATTRS: &[&str] = &["min_size"];
const SCREEN_RESIZABLE_ATTRS: &[&str] = &["resizable"];
const SCREEN_MAX_SIZE_ATTRS: &[&str] = &["max_size"];
const SCREEN_FIXED_SIZE_ATTRS: &[&str] = &["fixed_size"];
const SCREEN_DECORATIONS_ATTRS: &[&str] = &["decorations", "decoracoes"];
const SCREEN_ICON_ATTRS: &[&str] = &["icon"];
const SCREEN_ATTR_GROUPS: &[&[&str]] = &[
    SCREEN_TITLE_ATTRS,
    SCREEN_SIZE_ATTRS,
    SCREEN_MIN_SIZE_ATTRS,
    SCREEN_RESIZABLE_ATTRS,
    SCREEN_MAX_SIZE_ATTRS,
    SCREEN_FIXED_SIZE_ATTRS,
    SCREEN_DECORATIONS_ATTRS,
    SCREEN_ICON_ATTRS,
];

/// Os atributos do `app`, um grupo por campo do [`AppMeta`].
const APP_ID_ATTRS: &[&str] = &["id"];
const APP_SINGLE_INSTANCE_ATTRS: &[&str] = &["single_instance"];
const APP_REMEMBER_GEOMETRY_ATTRS: &[&str] = &["remember_geometry"];
const APP_ANTIALIASING_ATTRS: &[&str] = &["antialiasing"];
const APP_TOAST_PERIOD_ATTRS: &[&str] = &["toast_period"];
const APP_RELOAD_PERIOD_ATTRS: &[&str] = &["reload_period"];
const APP_FONT_ATTRS: &[&str] = &["font"];
const APP_MONO_FONT_ATTRS: &[&str] = &["mono_font"];
const APP_GSS_STRICT_ATTRS: &[&str] = &["gss_strict"];
const APP_BUSY_BUTTONS_ATTRS: &[&str] = &["busy_buttons"];
const APP_GSS_COLOR_ATTRS: &[&str] = &["gss_color"];
/// `imports = local | global` — o escopo do nome importado (Frente 11).
const APP_IMPORTS_ATTRS: &[&str] = &["imports"];
/// `busy_release = toast | fim` — quando o botão ocupado se libera (Frente 4).
const APP_BUSY_RELEASE_ATTRS: &[&str] = &["busy_release", "libera_busy"];
const APP_APPLICATION_ID_ATTRS: &[&str] = &["application_id"];
const APP_ATTR_GROUPS: &[&[&str]] = &[
    APP_IMPORTS_ATTRS,
    APP_ID_ATTRS,
    APP_SINGLE_INSTANCE_ATTRS,
    APP_REMEMBER_GEOMETRY_ATTRS,
    APP_ANTIALIASING_ATTRS,
    APP_TOAST_PERIOD_ATTRS,
    APP_RELOAD_PERIOD_ATTRS,
    APP_FONT_ATTRS,
    APP_MONO_FONT_ATTRS,
    APP_GSS_STRICT_ATTRS,
    APP_BUSY_BUTTONS_ATTRS,
    APP_GSS_COLOR_ATTRS,
    APP_BUSY_RELEASE_ATTRS,
    APP_APPLICATION_ID_ATTRS,
];
const FONT_SRC_ATTRS: &[&str] = &["src"];
const FONT_FAMILY_ATTRS: &[&str] = &["family"];

fn is_font_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("font")
}

/// Os atributos da `tray` e dos itens dela — ver [`TrayMeta`].
const TRAY_ICON_ATTRS: &[&str] = &["icon"];
const TRAY_TOOLTIP_ATTRS: &[&str] = &["tooltip"];
const TRAY_ITEM_ID_ATTRS: &[&str] = &["id"];
const TRAY_ITEM_LABEL_ATTRS: &[&str] = &["label"];
const TRAY_ITEM_CLICK_ATTRS: &[&str] = &["on_click"];
const TRAY_ITEM_CHECKED_ATTRS: &[&str] = &["checked"];

fn is_app_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("app")
}

fn is_tray_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("tray")
}

/// Um nome de preset vira a máscara que ele nomeia; qualquer outra coisa passa
/// intacta e é lida como máscara literal.
///
/// Os presets existem porque nenhum app brasileiro escapa deles — CPF, CNPJ,
/// telefone, CEP, placa — e porque escrever `###.###.###-##` à mão em toda tela
/// é a classe de erro que ninguém revisa. Um nome desconhecido **não** é erro:
/// ele simplesmente é a máscara, o que mantém `mask="##/##"` funcionando sem
/// registro nenhum.
pub(crate) fn mascara_preset(bruta: &str) -> String {
    match bruta.trim().to_ascii_lowercase().as_str() {
        "cpf" => "###.###.###-##",
        "cnpj" => "##.###.###/####-##",
        // Celular brasileiro, com o nono dígito. Fixo cabe na mesma máscara
        // com um caractere a menos digitado.
        "phone" | "telefone" | "celular" => "(##) #####-####",
        "cep" => "#####-###",
        // Mercosul: três letras, um dígito, uma letra, dois dígitos. A antiga
        // (`AAA-####`) também cabe aqui, com o `*` no lugar da 5ª posição.
        "placa" => "AAA#*##",
        "date" => "##/##/####",
        "time" => "##:##",
        "card" => "#### #### #### ####",
        _ => return bruta.to_string(),
    }
    .to_string()
}

/// Atributos que o motor consome como **diretiva** em qualquer nó — inclusive
/// no uso de um componente (`Card(:for-each = itens, var = i, nome = @i.nome)`).
///
/// Eles entram no mapa de props junto com o resto (todo atributo entra), mas
/// não são props: quem os lê é o `expand_children`, antes de o componente ser
/// inlinado. A checagem do `props` os pula por isso — do contrário o
/// `for-each` de um `ServiceCard` seria acusado de prop desconhecida.
#[rustfmt::skip] // agrupado por natureza da diretiva; uma por linha esconde isso
pub(crate) const DIRECTIVE_ATTRS: &[&str] = &[
    // condicionais
    "if", "else", "else_if", "equals", "eq", "not_equals", "ne", "one_of", "equals_any", "contains", "has", "matches", "empty", "not_empty", "platform", // repetição
    "for_each", "foreach", "each", "repeat", "var", // destino num slot nomeado do componente
    "slot",
    // arrastar-e-soltar da lista repetida
    "on_reorder", "reorder_key",
    // botão ocupado (`busy = false` no uso de um componente não é prop)
    "busy", ];

/// O atributo que passa um objeto **inteiro** no lugar de um atributo por campo
/// (`ServiceCard(:for-each = "r.cards", var = c, spread = @c)`). Como as
/// diretivas, ele entra no mapa de props mas **não é** uma prop: quem o lê é a
/// fronteira de componente do `eval`, e a checagem do `props` o pula.
///
/// Só os campos que o `props` declara entram — o objeto que vem do Luau quase
/// sempre carrega mais do que o componente usa, e recusá-lo por isso tornaria o
/// spread inútil justamente no caso para o qual ele existe.
pub(crate) const SPREAD_ATTRS: &[&str] = &["spread"];

/// `fallback="ListaVazia"` num `foreach`: o componente que aparece quando a
/// lista está vazia. Ver [`NodeType::ForEach::fallback`].
///
/// Não entra em [`DIRECTIVE_ATTRS`]: só as tags de repetição o leem, e na tag de
/// um componente `fallback` continua sendo uma prop como outra qualquer.
const FALLBACK_ATTRS: &[&str] = &["fallback"];

/// O mesmo `fallback`, com a grafia que o `template` exige.
///
/// O `template` também é `if`/`else-if`/`else`/`slot`, e um `fallback` solto
/// num `template(if)` leria como "senão". O nome carrega o papel, e
/// [`validate_template_fallback`] recusa a forma curta ali.
const TEMPLATE_FALLBACK_ATTRS: &[&str] = &["foreach_fallback", "for_each_fallback"];

/// O que faz de um `template` uma repetição (em vez de `if`/`else`/grupo).
const TEMPLATE_FOREACH_ATTRS: &[&str] =
    &["for_each", "foreach", "each", "repeat", "items", "source"];

/// O atributo de um `render` que diz **qual** componente desenhar. Tudo o mais
/// no nó é prop. Ver [`NodeType::Render`].
const RENDER_COMPONENT_ATTRS: &[&str] = &["component", "is"];

/// Os atributos de um `prop`, um grupo por campo do [`PropDecl`]. Mesmo
/// contrato das listas do `screen`: leitura e validação partilham a lista.
const PROP_NAME_ATTRS: &[&str] = &["name"];
const PROP_DEFAULT_ATTRS: &[&str] = &["default"];
/// O marcador sem valor de [`PropDecl::component`]. Chega aqui como
/// `component=""`, reescrito por `eval::normalize_bare_directives`.
const PROP_COMPONENT_ATTRS: &[&str] = &["component"];
const PROP_TYPE_ATTRS: &[&str] = &["type"];
/// O marcador sem valor de um estado local (`state { aberto = false }`, dessugarado
/// como `prop(name = aberto, default = false, type = bool, estado)`).
const PROP_ESTADO_ATTRS: &[&str] = &["estado", "state"];
/// `prop(name = x, shadow = true)`: a sombra de uma chave global é intencional, e
/// o `glacier check` deixa de avisar (Frente 11).
const PROP_SHADOW_ATTRS: &[&str] = &["shadow", "sombra"];
/// Posto pelo dessugar do ViewModel num campo de `store`: a chave de contexto que o
/// vínculo do widget grava. Ver [`PropDecl::chave`].
const PROP_CHAVE_ATTRS: &[&str] = &["__chave"];
const PROP_ATTR_GROUPS: &[&[&str]] = &[
    PROP_NAME_ATTRS,
    PROP_DEFAULT_ATTRS,
    PROP_COMPONENT_ATTRS,
    PROP_TYPE_ATTRS,
    PROP_ESTADO_ATTRS,
    PROP_SHADOW_ATTRS,
    PROP_CHAVE_ATTRS,
];

/// O único atributo de um `component(name = "…")` declarado no `resources` —
/// a tag pela qual o componente passa a ser usado. Ver [`NodeType::Define`].
const DEFINE_NAME_ATTRS: &[&str] = &["name", "as"];
/// Atributos do `dialog(name = "…")` — ver [`DialogMeta`]. O `name` reusa
/// [`DEFINE_NAME_ATTRS`] de propósito: um `dialog` **é** uma declaração de
/// componente com moldura, e as duas tags devem aceitar a mesma grafia.
const DIALOG_MESSAGE_ATTRS: &[&str] = &["message"];
const DIALOG_ICON_ATTRS: &[&str] = &["icon"];
const DIALOG_BUTTONS_ATTRS: &[&str] = &["buttons"];
const DIALOG_DISMISSIBLE_ATTRS: &[&str] = &["dismissible"];

/// As tags que podem morar dentro de um `resources`. Tudo o mais ali dentro é
/// erro: um widget num bloco de declarações não desenharia nada, e sumir em
/// silêncio é pior do que não compilar.
const RESOURCE_TAGS: &[&str] = &[
    "style",
    "stylesheet",
    "link",
    "import",
    "lazy_import",
    "script",
    // A **declaração local** de um componente: `component(name = X)…`
    // dentro do `resources`. É a terceira forma de ter um componente (as
    // outras duas trazem de um arquivo), e usa a mesma casca da primeira — o
    // que se escreve aqui é byte a byte o que se escreveria num `.gv` próprio.
    // Ver [`NodeType::Define`].
    "component",
    // A declaração de um **modal com corpo em markup** (Onda 8):
    // `dialog(name = X)…`. Mora aqui, e não no layout, porque é uma
    // declaração como o `component` — nada desenha no lugar onde ela está
    // escrita, e o que a faz aparecer é a ação `dialog:X`. Ver
    // [`NodeType::DialogDef`].
    "dialog",
    // A declaração do **ViewModel** do componente (Frente `PLANO_VIEWMODEL.md`):
    // `viewmodel(src = "domains.vm.luau")`. Declaração como o `component(name = …)`
    // e o `dialog(name = …)` — nada desenha no lugar onde está escrita; o que ela
    // faz é materializar o `state` do `.vm.luau` em `prop(…, estado)` no contrato do
    // componente, no dessugar, e dizer ao registro qual módulo carregar na VM da
    // tela. O `src` que chega aqui já é o caminho resolvido: foi o dessugar que o
    // resolveu, contra o arquivo `.gv`.
    "viewmodel",
    // O que é do **aplicativo**, lido pelo daemon antes do boot: `app` e
    // `tray`. Só valem no `screen` principal — ver [`AppMeta`]/[`TrayMeta`].
    "app",
    "tray",
    // `font(src = …, family = …)`: uma fonte embutida, só no `resources` do `app`.
    "font",
];

/// Lê um par de números de um atributo de tamanho (`size`, `min-size`).
///
/// Aceita as três separações que alguém escreveria sem pensar — `960 700`,
/// `960x700`, `960, 700` — porque nenhuma delas é ambígua. O formato de
/// referência é o do espaço, o mesmo que o `padding` já usa; `width`/`height`
/// separados ficariam ambíguos com os atributos de layout de mesmo nome, que
/// querem dizer outra coisa (`fill`, `shrink`, `fill 2`).
/// Lê um atributo booleano do cabeçalho. `None` para qualquer coisa que não seja
/// um booleano reconhecível — o que `validate_header` transforma em erro, em vez
/// de deixar um `resizable="talvez"` valer silenciosamente como `false`.
fn parse_bool_value(raw: &str) -> Option<bool> {
    let v = raw.trim();
    if v.eq_ignore_ascii_case("true") || v == "1" || v.eq_ignore_ascii_case("sim") {
        Some(true)
    } else if v.eq_ignore_ascii_case("false") || v == "0" || v.eq_ignore_ascii_case("nao") {
        Some(false)
    } else {
        None
    }
}

/// Confere o cabeçalho (`screen`/`component`, e o `resources`/`props`
/// de dentro dele) **antes** de o template ser montado, e devolve o primeiro
/// problema encontrado.
///
/// O cabeçalho é a parte do template que não desenha nada, e é justamente por
/// isso que ele precisa de erro alto: um `titel=` trocado, um `size="960"` pela
/// metade ou um `button` dentro do `resources` não produzem nenhum sintoma
/// visual — a tela abre igual, só que sem o que você acabou de escrever. Sem
/// esta passada, o autor fica olhando para um arquivo que "está certo".
///
/// A partir da 0.61 esta passada também é quem **exige** o cabeçalho num
/// arquivo (`file.is_some()`) e quem garante que ele envolve o arquivo inteiro.
/// Antes, um `screen` escrito como *irmão* do layout não dava erro: ele caía
/// no caminho do `Fragment`, os metadados até eram recolhidos, e o layout
/// ganhava calado um `column![]` implícito por volta — a janela abria com o
/// título certo e o layout diferente. Um dos vários meios-termos que esta
/// função agora fecha.
///
/// Roda sobre o documento do roxmltree (e não sobre a árvore já convertida) para
/// citar o nome do atributo como o autor o escreveu e apontar a linha certa.
fn validate_header(fragment: Node, file: Option<&str>) -> Option<Diagnostic> {
    let topo: Vec<Node> = fragment.children().filter(Node::is_element).collect();
    let cabecalho = topo
        .iter()
        .find(|n| is_screen_tag(n.tag_name().name()) || is_component_tag(n.tag_name().name()));

    // Um cabeçalho só é cabeçalho se envolve o arquivo inteiro. Escrito ao lado
    // do layout ele não envolve nada — e é justamente a forma que passava calada.
    if let Some(h) = cabecalho
        && topo.len() > 1
    {
        let tag = h.tag_name().name();
        return Some(
            diagnostic_at(*h, format!("{tag} não é a raiz do arquivo")).with_hint(
                "o cabeçalho envolve o template inteiro: tudo — resources, props e o \
                 layout — vai DENTRO dele, e ele é a única tag no topo do arquivo",
            ),
        );
    }

    if cabecalho.is_none()
        && let Some(a) = topo.iter().find(|n| is_app_tag(n.tag_name().name()))
    {
        return Some(
            diagnostic_at(
                *a,
                "app é a raiz de um manifesto, não de uma tela".to_string(),
            )
            .with_hint(
                "um arquivo com raiz app(...) carrega pelo daemon (`main_template`/o \
                     views/app padrão) ou por GlacierUI::register_app; register_component \
                     lê só telas (raiz screen/component)",
            ),
        );
    }

    // Arquivo sem cabeçalho: erro desde a 0.61. Markup inline (`Template::Inline`,
    // usado pelos builtins) não tem janela nem arquivo a que um cabeçalho se
    // aplique, e segue sendo um fragmento — por isso a regra olha o `file`.
    if cabecalho.is_none()
        && let Some(f) = file
    {
        let d = Diagnostic::new(1, 1, format!("{f}: template sem cabeçalho")).with_hint(
            "todo .gv começa com screen(…) (uma janela: título e tamanho no atributo) \
             ou component (um pedaço de tela importado por outro template), e o resto \
             do arquivo vai dentro dele — resources para style/link/import/script, \
             props para as props, e depois o layout",
        );
        return Some(d);
    }

    for child in topo {
        let tag = child.tag_name().name();
        if is_resources_tag(tag) || is_props_tag(tag) {
            // Solto na raiz não agrupa nada: fora do cabeçalho não é cabeçalho de
            // coisa alguma, e o parse o descartaria.
            return Some(
                diagnostic_at(child, format!("{tag} fora de um cabeçalho")).with_hint(
                    "o resources e o props só existem dentro do screen (uma janela) \
                     ou do component (um pedaço de tela)",
                ),
            );
        }
        // O `component` é a mesma casca do `screen` para um arquivo que não é
        // janela: agrupa igual, mas não leva atributo nenhum — `title`/`size`
        // ali não teriam a quem se aplicar, e aceitá-los em silêncio seria
        // prometer um efeito que não existe.
        if is_component_tag(tag) {
            if let Some(attr) = child.attributes().next() {
                let name = attr.name();
                let hint = if SCREEN_ATTR_GROUPS.iter().any(|g| g.contains(&name)) {
                    "title, size, decorations, icon e companhia descrevem uma JANELA, e um \
                     component não é uma — quem é janela usa screen"
                } else {
                    "o component não leva atributos; as props que ele ACEITA se declaram \
                     no props de dentro dele, e os valores vêm de quem o usa \
                     (MeuCard(prop = \"…\"))"
                };
                return Some(
                    diagnostic_at_attr(child, attr, format!("atributo '{name}' no {tag}"))
                        .with_hint(hint),
                );
            }
            if let Some(d) = validate_resources(child, false).or_else(|| validate_props(child)) {
                return Some(d);
            }
            if let Some(d) = validate_no_nested_header(child) {
                return Some(d);
            }
            continue;
        }
        if !is_screen_tag(tag) {
            continue;
        }

        // Atributos do próprio `screen`.
        for attr in child.attributes() {
            let name = attr.name();
            if !SCREEN_ATTR_GROUPS.iter().any(|group| group.contains(&name)) {
                return Some(
                    diagnostic_at_attr(
                        child,
                        attr,
                        format!("atributo '{name}' desconhecido no {tag}"),
                    )
                    .with_hint(
                        "o screen aceita title, size, min_size, max_size, fixed_size, \
                         resizable, decorations e icon; o que é do aplicativo (instância \
                         única, geometria lembrada, bandeja) vai no app(...) que é a raiz \
                         do arquivo",
                    ),
                );
            }
        }
        if let Some(d) = validate_window_values(child) {
            return Some(d);
        }

        // Uma janela não tem quem lhe passe props: ela é aberta, não usada por
        // outro template. Um `props` aqui prometeria uma checagem que não tem
        // como acontecer.
        if let Some(p) = child
            .children()
            .filter(Node::is_element)
            .find(|n| is_props_tag(n.tag_name().name()))
        {
            return Some(diagnostic_at(p, "props num screen".to_string()).with_hint(
                "props são o contrato de um componente com quem o USA, e ninguém usa \
                     uma janela — ela é aberta. Um arquivo que é as duas coisas vira \
                     component, e a janela que o abre importa ele",
            ));
        }

        if let Some(d) = validate_resources(child, false) {
            return Some(d);
        }
        if let Some(d) = validate_no_nested_header(child) {
            return Some(d);
        }
    }
    None
}

/// Confere os **valores** dos atributos de janela (`size`, `min_size`,
/// `max_size`, `fixed_size`, `resizable`, `decorations`) de um `screen` ou de
/// um `app(...)`, e a regra de que `fixed_size` não convive com os outros.
fn validate_window_values(node: Node) -> Option<Diagnostic> {
    for attr in node.attributes() {
        let name = attr.name();
        let Some(group) = SCREEN_ATTR_GROUPS.iter().find(|g| g.contains(&name)) else {
            continue;
        };
        let value = attr.value();
        let bad = if std::ptr::eq(*group, SCREEN_SIZE_ATTRS)
            || std::ptr::eq(*group, SCREEN_MIN_SIZE_ATTRS)
            || std::ptr::eq(*group, SCREEN_MAX_SIZE_ATTRS)
            || std::ptr::eq(*group, SCREEN_FIXED_SIZE_ATTRS)
        {
            parse_size_pair(value).is_none().then_some(
                "um tamanho é um par de números: `960 700`, `960x700` ou `960, 700` \
                 (em px, sem unidade)",
            )
        } else if std::ptr::eq(*group, SCREEN_RESIZABLE_ATTRS)
            || std::ptr::eq(*group, SCREEN_DECORATIONS_ATTRS)
        {
            parse_bool_value(value)
                .is_none()
                .then_some("um booleano é `true`/`false` (ou `1`/`0`, `sim`/`nao`)")
        } else {
            None
        };
        if let Some(hint) = bad {
            return Some(
                diagnostic_at_attr(node, attr, format!("valor inválido em {name}=\"{value}\""))
                    .with_hint(hint),
            );
        }
    }

    // `fixed_size` já decide tamanho, mínimo, máximo e redimensionamento:
    // escrever um deles ao lado é pedir duas coisas diferentes para o mesmo
    // campo, e qualquer ordem de precedência seria uma surpresa.
    if let Some(fixo) = node
        .attributes()
        .find(|a| SCREEN_FIXED_SIZE_ATTRS.contains(&a.name()))
        && let Some(outro) = node.attributes().find(|a| {
            [
                SCREEN_SIZE_ATTRS,
                SCREEN_MIN_SIZE_ATTRS,
                SCREEN_MAX_SIZE_ATTRS,
                SCREEN_RESIZABLE_ATTRS,
            ]
            .iter()
            .any(|g| g.contains(&a.name()))
        })
    {
        return Some(
            diagnostic_at_attr(
                node,
                outro,
                format!("'{}' ao lado de '{}'", outro.name(), fixo.name()),
            )
            .with_hint(
                "fixed_size já é o tamanho, o mínimo e o máximo, e desliga o \
                 redimensionamento; tire o outro atributo, ou troque fixed_size por \
                 size/min_size/max_size",
            ),
        );
    }
    None
}

/// Recusa um `screen`/`component`/`resources`/`props` escrito no meio do
/// layout, em qualquer profundidade.
///
/// Nenhum deles desenha: a avaliação os descarta como declaração fora de lugar,
/// então o sintoma de escrever um ali é a subárvore inteira sumir da tela sem
/// uma linha de aviso. É o mesmo raciocínio do widget dentro do `resources` —
/// só que este `validate_header` antigo não descia além do topo.
fn validate_no_nested_header(header: Node) -> Option<Diagnostic> {
    fn desce(node: Node, dentro_do_cabecalho: bool) -> Option<Diagnostic> {
        for child in node.children().filter(Node::is_element) {
            let tag = child.tag_name().name();
            // Os blocos legítimos do cabeçalho ficam no primeiro nível dele, e o
            // conteúdo deles já é conferido por `validate_resources`/`validate_props`.
            // O `resources` inclui, desde a 0.86, `component(name = "…")` — que
            // é declaração, não cabeçalho aninhado, e por isso não desce daqui.
            if dentro_do_cabecalho && (is_resources_tag(tag) || is_props_tag(tag)) {
                continue;
            }
            if is_screen_tag(tag) || is_component_tag(tag) || is_resources_tag(tag) {
                return Some(
                    diagnostic_at(child, format!("{tag} dentro do layout")).with_hint(
                        "o cabeçalho é a raiz do arquivo, não um widget: screen/component \
                         envolvem o template inteiro e só aparecem uma vez, no topo",
                    ),
                );
            }
            if is_props_tag(tag) {
                return Some(
                    diagnostic_at(child, "props dentro do layout".to_string()).with_hint(
                        "o props é o primeiro bloco de dentro do component, ao lado do \
                         resources — não um nó de layout",
                    ),
                );
            }
            if let Some(d) = desce(child, false) {
                return Some(d);
            }
        }
        None
    }
    desce(header, true)
}

/// Recusa as duas formas de `fallback` num `template` que não fariam nada.
///
/// - `fallback` (a grafia do `foreach`): o `template` também é `if`/`else`,
///   e ali ele pareceria um "senão" — só que seria ignorado em silêncio.
/// - `foreach_fallback` sem `foreach`: não há lista para estar vazia.
fn validate_template_fallback(root: Node) -> Option<Diagnostic> {
    for node in root.descendants().filter(Node::is_element) {
        if !matches!(node.tag_name().name(), "template") {
            continue;
        }
        if let Some(attr) = FALLBACK_ATTRS.iter().find(|a| node.has_attribute(**a)) {
            return Some(
                diagnostic_at(
                    node,
                    format!("`{attr}` num template: use `foreach_fallback`"),
                )
                .with_hint(
                    "o template também é if/else/slot, e ali `fallback` leria como um senão. \
                     Numa repetição, escreva template(:foreach = \"…\", foreach_fallback = Componente)",
                ),
            );
        }
        let tem_fallback = TEMPLATE_FALLBACK_ATTRS
            .iter()
            .find(|a| node.has_attribute(**a));
        // `:for-each="lista"` chega como `bind_for-each` (ver `mark_bindings`)
        let tem_foreach = TEMPLATE_FOREACH_ATTRS.iter().any(|a| {
            node.has_attribute(*a) || node.has_attribute(format!("{BIND_PREFIX}{a}").as_str())
        });
        if let (Some(attr), false) = (tem_fallback, tem_foreach) {
            return Some(
                diagnostic_at(node, format!("`{attr}` num template sem `foreach`")).with_hint(
                    "o fallback é o que aparece no lugar de uma lista vazia; sem `foreach` não há \
                     lista. Para um senão de um `if`, use template(else)",
                ),
            );
        }
    }
    None
}

/// Confere todo `prose`: ou ele tem `content` (conteúdo dinâmico, sem filhos) ou tem
/// filhos que respeitam a gramática de blocos (ver `crate::prose`). Erra alto — texto
/// solto ou uma tag fora do lugar sumiria ou sairia sem estilo, e a tela pareceria certa.
fn validate_prose(root: Node) -> Option<Diagnostic> {
    use crate::prose::{Opcoes, Sintaxe};
    for prose in root
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("prose"))
    {
        if let Some(attr) = prose
            .attributes()
            .find(|a| PROSE_SYNTAX_ATTRS.contains(&a.name()))
            && Sintaxe::parse(attr.value()).is_none()
        {
            return Some(
                diagnostic_at_attr(
                    prose,
                    attr,
                    format!("syntax=\"{}\" não existe", attr.value()),
                )
                .with_hint("as sintaxes são gv, html e markdown"),
            );
        }
        let tem_content = prose
            .attributes()
            .any(|a| PROSE_CONTENT_ATTRS.contains(&a.name()));
        let filhos = crate::prose::de_xml(prose);
        let tem_filhos = filhos.iter().any(|n| match n {
            crate::prose::No::Texto(t, _) => !t.trim().is_empty(),
            crate::prose::No::Elem { .. } => true,
        });
        if tem_content {
            if tem_filhos {
                return Some(
                    diagnostic_at(prose, "prose com `content` e com filhos".to_string()).with_hint(
                        "ou o conteúdo vem do atributo `content`, ou dos filhos — não dos dois",
                    ),
                );
            }
            continue;
        }
        if let Err(e) = crate::prose::blocos(
            &filhos,
            Opcoes {
                confiavel: true,
                leniente: false,
            },
        ) {
            let mut d = match e.pos {
                Some(p) => position_of(prose, p, e.msg),
                None => diagnostic_at(prose, e.msg),
            };
            if let Some(h) = e.dica {
                d = d.with_hint(h);
            }
            return Some(d);
        }
    }
    None
}

/// A sintaxe de um `prose(content)` sem `syntax`: a do próprio `.gv`.
fn sintaxe_do_documento() -> crate::prose::Sintaxe {
    crate::prose::Sintaxe::Gv
}

/// Os nomes do atributo de sintaxe e do de conteúdo de um `prose`.
const PROSE_SYNTAX_ATTRS: &[&str] = &["syntax"];
const PROSE_CONTENT_ATTRS: &[&str] = &["content"];

/// Confere o `props` de um `component`: só `prop(name = "…")` entra nele,
/// todo `prop` tem nome, e nenhum nome se repete.
///
/// Um `props` com erro é pior do que nenhum: ele **liga** a checagem de props
/// do componente (ver [`PropDecl`]), então um nome escrito errado aqui vira uma
/// prop obrigatória que ninguém passa — e a prop de verdade vira desconhecida.
fn validate_props(header: Node) -> Option<Diagnostic> {
    for bloco in header.children().filter(Node::is_element) {
        if !is_props_tag(bloco.tag_name().name()) {
            continue;
        }
        if let Some(attr) = bloco.attributes().next() {
            return Some(
                diagnostic_at_attr(bloco, attr, format!("atributo '{}' no props", attr.name()))
                    .with_hint("o props só agrupa prop; quem leva atributo é cada prop"),
            );
        }
        let mut vistos: Vec<String> = Vec::new();
        for decl in bloco.children().filter(Node::is_element) {
            let tag = decl.tag_name().name();
            if !is_prop_tag(tag) {
                return Some(
                    diagnostic_at(decl, format!("{tag} não é um prop")).with_hint(
                        "dentro do props só entram prop(name = \"…\") — um por prop que \
                         o componente aceita",
                    ),
                );
            }
            for attr in decl.attributes() {
                let name = attr.name();
                if !PROP_ATTR_GROUPS.iter().any(|g| g.contains(&name)) {
                    return Some(
                        diagnostic_at_attr(
                            decl,
                            attr,
                            format!("atributo '{name}' desconhecido no prop"),
                        )
                        .with_hint(
                            "um prop aceita name, default, type e o marcador component (apelidos: \
                             nome, padrao, componente); sem default a prop é obrigatória",
                        ),
                    );
                }
                if PROP_TYPE_ATTRS.contains(&name) && TipoProp::parse(attr.value()).is_none() {
                    return Some(
                        diagnostic_at_attr(
                            decl,
                            attr,
                            format!("tipo '{}' desconhecido no prop", attr.value()),
                        )
                        .with_hint(
                            "os tipos são string, number, bool, list, object, action e component",
                        ),
                    );
                }
                // `component` é marcador: escrito com valor, quase sempre é
                // alguém tentando dar o NOME do componente no lugar errado.
                if PROP_COMPONENT_ATTRS.contains(&name) && !attr.value().is_empty() {
                    return Some(
                        diagnostic_at_attr(
                            decl,
                            attr,
                            format!("'{name}' com valor no prop"),
                        )
                        .with_hint(
                            "`component` é um marcador sem valor: prop(component, name = vazio) \
                             diz que a prop recebe o nome de um componente; o nome em si vem de \
                             quem usa (vazio=\"ListaVazia\")",
                        ),
                    );
                }
            }
            let Some(nome) = UiNode::get_attr(&decl, PROP_NAME_ATTRS) else {
                return Some(diagnostic_at(decl, "prop sem name".to_string()).with_hint(
                    "toda prop precisa do nome com que quem usa o componente a escreve: \
                         prop(name = label)",
                ));
            };
            if vistos.contains(&nome) {
                return Some(
                    diagnostic_at(decl, format!("prop '{nome}' declarada duas vezes"))
                        .with_hint("cada prop aparece uma vez; o segundo prop não tem efeito"),
                );
            }
            vistos.push(nome);
        }
    }
    None
}

/// Confere o `resources` de um cabeçalho: ele não leva atributos, e só
/// declaração entra nele. `tray_ok` é verdadeiro só no `resources` do `app(...)`
/// raiz — a `tray` é do aplicativo, e `app` nunca mora num `resources`.
fn validate_resources(header: Node, tray_ok: bool) -> Option<Diagnostic> {
    for res in header.children().filter(Node::is_element) {
        if !is_resources_tag(res.tag_name().name()) {
            continue;
        }
        if let Some(attr) = res.attributes().next() {
            return Some(
                diagnostic_at_attr(
                    res,
                    attr,
                    format!("atributo '{}' desconhecido no resources", attr.name()),
                )
                .with_hint("o resources só agrupa declarações; ele não leva atributos"),
            );
        }
        for decl in res.children().filter(Node::is_element) {
            let name = decl.tag_name().name();
            if !RESOURCE_TAGS.iter().any(|t| t.eq_ignore_ascii_case(name)) {
                return Some(
                    diagnostic_at(decl, format!("{name} não é uma declaração")).with_hint(
                        "dentro do resources só entram style, script, link, \
                         import, component(name = \"…\"), dialog(name = \"…\") e (no do \
                         app) tray; um widget vai no layout, depois do ",
                    ),
                );
            }
            if is_component_tag(name)
                && let Some(d) = validate_define(decl)
            {
                return Some(d);
            }
            if is_dialog_tag(name)
                && let Some(d) = validate_dialog(decl)
            {
                return Some(d);
            }
            if is_font_tag(name) {
                if !tray_ok {
                    return Some(
                        diagnostic_at(decl, format!("{name} fora do resources do app")).with_hint(
                            "as fontes são do APLICATIVO (valem em todas as janelas): declare \
                             font(src = …, family = …) no resources do app(...) raiz",
                        ),
                    );
                }
                if let Some(d) = validate_font(decl) {
                    return Some(d);
                }
            }
            if is_app_tag(name) {
                return Some(
                    diagnostic_at(decl, format!("{name} dentro de um resources")).with_hint(
                        "o app(...) é a RAIZ do arquivo, não uma declaração: \
                         app(id = meu_app) { resources { … } screen(name = home) { … } }",
                    ),
                );
            }
            if is_tray_tag(name) {
                if !tray_ok {
                    return Some(
                        diagnostic_at(decl, format!("{name} fora do resources do app")).with_hint(
                            "a tray descreve o APLICATIVO e só existe no resources do \
                             app(...) raiz; uma tela não tem como declará-la",
                        ),
                    );
                }
                if res
                    .children()
                    .filter(Node::is_element)
                    .filter(|d| is_tray_tag(d.tag_name().name()))
                    .count()
                    > 1
                {
                    return Some(
                        diagnostic_at(decl, format!("{name} declarado mais de uma vez"))
                            .with_hint("um aplicativo tem no máximo uma tray"),
                    );
                }
                if let Some(d) = validate_tray(decl) {
                    return Some(d);
                }
            }
        }
    }
    None
}

/// Confere o `app(...)` raiz: `id` obrigatório e utilizável como nome de
/// diretório, os dois interruptores booleanos, os atributos da janela principal
/// (`size`, `icon`, …) e nada mais.
fn validate_app(decl: Node) -> Option<Diagnostic> {
    for attr in decl.attributes() {
        let name = attr.name();
        let da_janela = SCREEN_ATTR_GROUPS.iter().any(|g| g.contains(&name))
            && !SCREEN_TITLE_ATTRS.contains(&name);
        let Some(group) = APP_ATTR_GROUPS.iter().find(|g| g.contains(&name)) else {
            if da_janela {
                continue;
            }
            let hint = if SCREEN_TITLE_ATTRS.contains(&name) {
                "o title é da TELA e acompanha a navegação: screen(name = home, title = \"…\")"
            } else {
                "o app aceita id, single_instance, remember_geometry, antialiasing, \
                 toast_period, reload_period, font, application_id e os atributos da \
                 janela principal (size, min_size, max_size, fixed_size, resizable, \
                 decorations, icon)"
            };
            return Some(
                diagnostic_at_attr(decl, attr, format!("atributo '{name}' desconhecido no app"))
                    .with_hint(hint),
            );
        };
        let bool_attr = std::ptr::eq(*group, APP_SINGLE_INSTANCE_ATTRS)
            || std::ptr::eq(*group, APP_GSS_STRICT_ATTRS)
            || std::ptr::eq(*group, APP_BUSY_BUTTONS_ATTRS)
            || std::ptr::eq(*group, APP_REMEMBER_GEOMETRY_ATTRS)
            || std::ptr::eq(*group, APP_ANTIALIASING_ATTRS);
        let periodo = std::ptr::eq(*group, APP_TOAST_PERIOD_ATTRS)
            || std::ptr::eq(*group, APP_RELOAD_PERIOD_ATTRS);
        let hint = if bool_attr && parse_bool_value(attr.value()).is_none() {
            Some("um booleano é `true`/`false` (ou `1`/`0`, `sim`/`nao`)")
        } else if periodo && !attr.value().trim().parse::<u64>().is_ok_and(|n| n > 0) {
            Some("um período é um número inteiro de milissegundos, maior que zero (`250`)")
        } else if std::ptr::eq(*group, APP_GSS_COLOR_ATTRS)
            && !matches!(attr.value().trim(), "css" | "legacy")
        {
            Some(
                "`gss_color` é `css` (background = fundo, color = conteúdo) ou `legacy` (o `color` de um button é o fundo)",
            )
        } else if (std::ptr::eq(*group, APP_FONT_ATTRS)
            || std::ptr::eq(*group, APP_MONO_FONT_ATTRS)
            || std::ptr::eq(*group, APP_APPLICATION_ID_ATTRS))
            && attr.value().trim().is_empty()
        {
            Some("o valor não pode ser vazio")
        } else {
            None
        };
        if let Some(hint) = hint {
            return Some(
                diagnostic_at_attr(
                    decl,
                    attr,
                    format!("valor inválido em {name}=\"{}\"", attr.value()),
                )
                .with_hint(hint),
            );
        }
    }
    if let Some(d) = validate_window_values(decl) {
        return Some(d);
    }
    let id = UiNode::get_attr(&decl, APP_ID_ATTRS).unwrap_or_default();
    let id = id.trim();
    if id.is_empty() {
        return Some(diagnostic_at(decl, "app sem id".to_string()).with_hint(
            "o id identifica o aplicativo: é a chave da instância única e o nome do \
             diretório de dados — app(id = meu_app)",
        ));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        || id.starts_with('.')
    {
        return Some(
            diagnostic_at(decl, format!("id \"{id}\" inválido no app")).with_hint(
                "o id vira nome de diretório: use letras, dígitos, `-`, `_` e `.` (sem começar \
                 com ponto), como `meu-app`",
            ),
        );
    }
    None
}

/// Confere uma `font(src = …, family = …)`: `src` obrigatório, `family` opcional.
fn validate_font(decl: Node) -> Option<Diagnostic> {
    for attr in decl.attributes() {
        let name = attr.name();
        if !FONT_SRC_ATTRS.contains(&name) && !FONT_FAMILY_ATTRS.contains(&name) {
            return Some(
                diagnostic_at_attr(
                    decl,
                    attr,
                    format!("atributo '{name}' desconhecido na font"),
                )
                .with_hint("a font aceita src (o .ttf/.otf) e family (o nome da família)"),
            );
        }
    }
    if UiNode::get_attr(&decl, FONT_SRC_ATTRS).is_none_or(|v| v.trim().is_empty()) {
        return Some(diagnostic_at(decl, "font sem src".to_string()).with_hint(
            "diga o arquivo: font(src = \"assets/fonts/Inter.ttf\", family = \"Inter\")",
        ));
    }
    None
}

/// Confere a `tray`: `icon` obrigatório, e o menu feito só de `item`,
/// `check` e `separator`, com `label` onde há texto e ids sem repetição.
fn validate_tray(decl: Node) -> Option<Diagnostic> {
    for attr in decl.attributes() {
        let name = attr.name();
        if !TRAY_ICON_ATTRS.contains(&name) && !TRAY_TOOLTIP_ATTRS.contains(&name) {
            return Some(
                diagnostic_at_attr(
                    decl,
                    attr,
                    format!("atributo '{name}' desconhecido na tray"),
                )
                .with_hint(
                    "a tray aceita icon e tooltip; os itens do menu são filhos: \
                         item, check e separator",
                ),
            );
        }
    }
    if UiNode::get_attr(&decl, TRAY_ICON_ATTRS).is_none_or(|i| i.trim().is_empty()) {
        return Some(diagnostic_at(decl, "tray sem icon".to_string()).with_hint(
            "sem ícone não há o que mostrar na bandeja: tray(icon = \"views/assets/icone.png\")",
        ));
    }
    let mut ids: Vec<String> = Vec::new();
    for item in decl.children().filter(Node::is_element) {
        let tag = item.tag_name().name();
        let kind = match tag.to_ascii_lowercase().as_str() {
            "item" => TrayItemKind::Item,
            "check" => TrayItemKind::Check,
            "separator" => TrayItemKind::Separator,
            _ => {
                return Some(
                    diagnostic_at(item, format!("{tag} não é um item de tray")).with_hint(
                        "o menu da bandeja tem item(label = \"…\", on_click = \"…\"), <check \
                         label=\"…\" checked=\"{chave}\" on_click=\"…\" /> e separator",
                    ),
                );
            }
        };
        for attr in item.attributes() {
            let name = attr.name();
            let aceito = match kind {
                TrayItemKind::Separator => false,
                TrayItemKind::Item => {
                    TRAY_ITEM_ID_ATTRS.contains(&name)
                        || TRAY_ITEM_LABEL_ATTRS.contains(&name)
                        || TRAY_ITEM_CLICK_ATTRS.contains(&name)
                }
                TrayItemKind::Check => {
                    TRAY_ITEM_ID_ATTRS.contains(&name)
                        || TRAY_ITEM_LABEL_ATTRS.contains(&name)
                        || TRAY_ITEM_CLICK_ATTRS.contains(&name)
                        || TRAY_ITEM_CHECKED_ATTRS.contains(&name)
                }
            };
            if !aceito {
                let hint = match kind {
                    TrayItemKind::Separator => "o separator não leva atributos",
                    TrayItemKind::Item => "um item aceita id, label e on_click",
                    TrayItemKind::Check => "um check aceita id, label, checked e on_click",
                };
                return Some(
                    diagnostic_at_attr(
                        item,
                        attr,
                        format!("atributo '{name}' desconhecido no {tag}"),
                    )
                    .with_hint(hint),
                );
            }
        }
        if kind == TrayItemKind::Separator {
            continue;
        }
        if UiNode::get_attr(&item, TRAY_ITEM_LABEL_ATTRS).is_none_or(|l| l.trim().is_empty()) {
            return Some(
                diagnostic_at(item, format!("{tag} sem label"))
                    .with_hint("o label é o texto do item no menu; aceita {chave}"),
            );
        }
        if let Some(id) = UiNode::get_attr(&item, TRAY_ITEM_ID_ATTRS) {
            if ids.contains(&id) {
                return Some(
                    diagnostic_at(item, format!("id \"{id}\" repetido na tray"))
                        .with_hint("cada item do menu precisa de um id próprio"),
                );
            }
            ids.push(id);
        }
    }
    None
}

/// Confere um `component(name = X)` declarado dentro do `resources`.
///
/// A regra é o espelho da do cabeçalho, e por um motivo: lá o `component` é a
/// raiz de um arquivo e **não leva atributo nenhum** (não há a quem dar um
/// nome — o nome é o do registro); aqui ele é uma declaração no meio de outra
/// tela, e o `name` é justamente o que a torna utilizável. É por isso que a
/// mesma tag aceita atributos num lugar e não no outro, e é a única diferença
/// entre as duas formas.
fn validate_define(decl: Node) -> Option<Diagnostic> {
    let mut tem_nome = false;
    for attr in decl.attributes() {
        let a = attr.name();
        if DEFINE_NAME_ATTRS.contains(&a) {
            tem_nome = true;
            if attr.value().trim().is_empty() {
                return Some(
                    diagnostic_at_attr(decl, attr, format!("'{a}' vazio no component")).with_hint(
                        "o nome é a TAG pela qual o componente passa a ser usado \
                             (name=\"CartaoServico\" → CartaoServico)",
                    ),
                );
            }
            continue;
        }
        let hint = if SCREEN_ATTR_GROUPS.iter().any(|g| g.contains(&a)) {
            "title/size/min-size/resizable descrevem uma JANELA, e um component não é uma"
        } else {
            "um component declarado no resources leva só o `name`; as props que ele \
             ACEITA se declaram no props de dentro dele, e os valores vêm de quem o usa"
        };
        return Some(
            diagnostic_at_attr(decl, attr, format!("atributo '{a}' no component")).with_hint(hint),
        );
    }
    if !tem_nome {
        return Some(
            diagnostic_at(decl, "component sem `name` dentro do resources".to_string()).with_hint(
                "no resources, o component DECLARA um componente e precisa do nome \
                     pelo qual ele será usado (component(name = CartaoServico)…); sem nome, \
                     use import/link(rel = component) para trazer um de um arquivo",
            ),
        );
    }
    // O corpo: `props` opcional e ao menos um nó de layout. Sem layout, o
    // componente existe e não desenha nada — o mesmo sintoma silencioso que o
    // `screen` vazio já rejeitava.
    let tem_layout = decl
        .children()
        .filter(Node::is_element)
        .any(|c| !is_props_tag(c.tag_name().name()) && !is_resources_tag(c.tag_name().name()));
    if !tem_layout {
        return Some(
            diagnostic_at(decl, "component declarado sem conteúdo".to_string()).with_hint(
                "o que não está no props é o layout do componente — e ele não pode \
                 faltar (ex.: row… dentro do component(name = \"…\"))",
            ),
        );
    }
    validate_props(decl)
}

fn is_component_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("component")
}

/// `dialog`/`dialogo`/`diálogo` — a declaração de modal da Onda 8.
fn is_dialog_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("dialog")
}

/// O filho `actions` de um `dialog`.
fn is_dialog_actions(node: Node) -> bool {
    node.is_element() && node.tag_name().name().eq_ignore_ascii_case("actions")
}

/// Lê os botões do bloco `actions { button("…", on_click = …, role = …) }` de um
/// `dialog`. `None` quando não há bloco; `Some(vazio)` para `actions {}`.
fn dialog_actions(dialog: Node) -> Option<Vec<DialogActionMeta>> {
    let bloco = dialog.children().find(|c| is_dialog_actions(*c))?;
    Some(
        bloco
            .children()
            .filter(|c| {
                c.is_element()
                    && (c.tag_name().name().eq_ignore_ascii_case("button")
                        || c.tag_name().name().eq_ignore_ascii_case("choice"))
            })
            .map(|b| DialogActionMeta {
                value: if b.tag_name().name().eq_ignore_ascii_case("choice") {
                    Some(Node::attribute(&b, "value").unwrap_or_default().to_string())
                } else {
                    None
                },
                label: Node::attribute(&b, "text")
                    .or_else(|| Node::attribute(&b, "content"))
                    .unwrap_or_default()
                    .to_string(),
                action: Node::attribute(&b, "on_click").map(str::to_string),
                role: Node::attribute(&b, "role").map(str::to_string),
            })
            .collect(),
    )
}

/// Confere um `dialog(name = X)` declarado dentro do `resources`.
///
/// A regra do nome é a do [`validate_define`] — sem nome não há como abri-lo, e
/// um nome vazio é quase sempre um `name="{algo}"` que não interpolou. O resto
/// dos atributos é a moldura ([`DialogMeta`]), e um atributo fora dela vira
/// erro posicionado em vez de silêncio: `dialog(size = "400 300")` é a confusão
/// natural de quem veio do `screen`, e ela merece a frase que a desfaz.
fn validate_dialog(decl: Node) -> Option<Diagnostic> {
    const CONHECIDOS: &[&[&str]] = &[
        DEFINE_NAME_ATTRS,
        SCREEN_TITLE_ATTRS,
        DIALOG_MESSAGE_ATTRS,
        DIALOG_ICON_ATTRS,
        DIALOG_BUTTONS_ATTRS,
        DIALOG_DISMISSIBLE_ATTRS,
    ];
    let mut tem_nome = false;
    for attr in decl.attributes() {
        let a = attr.name();
        if DEFINE_NAME_ATTRS.contains(&a) {
            tem_nome = true;
            if attr.value().trim().is_empty() {
                return Some(
                    diagnostic_at_attr(decl, attr, format!("'{a}' vazio no dialog")).with_hint(
                        "o nome é como o diálogo é aberto: name=\"editar_perfil\" vira \
                         on_click=\"dialog:editar_perfil\"",
                    ),
                );
            }
            continue;
        }
        if CONHECIDOS.iter().any(|g| g.contains(&a)) {
            continue;
        }
        let hint = if SCREEN_ATTR_GROUPS.iter().any(|g| g.contains(&a)) {
            "size/min-size/resizable descrevem uma JANELA; um diálogo se dimensiona pelo \
             conteúdo do corpo dele"
        } else {
            "o dialog leva name, title, message, icon, buttons e dismissible; o CONTEÚDO \
             dele é o corpo da tag, escrito como o de qualquer tela"
        };
        return Some(
            diagnostic_at_attr(decl, attr, format!("atributo '{a}' no dialog")).with_hint(hint),
        );
    }
    if let Some(d) = validate_dialog_actions(decl) {
        return Some(d);
    }
    if !tem_nome {
        return Some(
            diagnostic_at(decl, "dialog sem `name` dentro do resources".to_string()).with_hint(
                "o diálogo é aberto pelo nome (dialog(name = editar_perfil) → \
                 on_click=\"dialog:editar_perfil\"); sem nome não há como abri-lo",
            ),
        );
    }
    None
}

/// Confere o bloco `actions` de um `dialog`: só `button` (dispara uma ação) e
/// `choice` (devolve um valor) cabem ali, e cada um é uma coisa **ou** a outra.
fn validate_dialog_actions(decl: Node) -> Option<Diagnostic> {
    let bloco = decl.children().find(|c| is_dialog_actions(*c))?;
    for filho in bloco.children().filter(Node::is_element) {
        let tag = filho.tag_name().name();
        let tem = |nome: &str| filho.attribute(nome).is_some();
        if tag.eq_ignore_ascii_case("choice") {
            if filho
                .attribute("value")
                .map(str::trim)
                .unwrap_or_default()
                .is_empty()
            {
                return Some(
                    diagnostic_at(filho, "choice sem `value`".to_string()).with_hint(
                        "o choice existe para devolver um valor a quem chamou open_dialog: \
                         choice(\"Aceitar\", value = aceitar). Para só fechar, ou disparar uma \
                         ação, use button",
                    ),
                );
            }
            if tem("on_click") {
                return Some(
                    diagnostic_at(filho, "choice com `on_click`".to_string()).with_hint(
                        "um botão ou devolve um valor (choice + value) ou dispara uma ação \
                         (button + on_click), nunca os dois",
                    ),
                );
            }
        } else if tag.eq_ignore_ascii_case("button") {
            if tem("value") {
                return Some(
                    diagnostic_at(filho, "button com `value` dentro do actions".to_string())
                        .with_hint(
                            "quem devolve um valor é o choice: choice(\"Aceitar\", value = \
                             aceitar). O button só dispara uma ação (on_click) ou fecha",
                        ),
                );
            }
        } else {
            return Some(
                diagnostic_at(filho, format!("`{tag}` dentro do actions")).with_hint(
                    "o actions só tem button (dispara uma ação ou fecha) e choice (devolve \
                     um valor)",
                ),
            );
        }
    }
    None
}

fn is_screen_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("screen")
}

fn is_resources_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("resources")
}

fn is_props_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("props")
}

fn is_prop_tag(tag: &str) -> bool {
    tag.eq_ignore_ascii_case("prop")
}

/// Posição de um nó no arquivo do autor, já descontando a raiz sintética (que
/// só desloca a coluna da linha 1 — mesma correção de [`xml_error`]).
fn diagnostic_at(node: Node, message: String) -> Diagnostic {
    position_of(node, node.range().start, message)
}

/// O prefixo com que um `:nome="chave"` chega ao parser de XML.
///
/// O roxmltree apaga o `:` de um nome de atributo (`:value` vira o nome local
/// `value`), e a marca de ligação se perderia: o motor não distinguiria o nome de
/// uma chave de um texto. Antes de ler o XML, [`mark_bindings`] reescreve
/// `:value=` como `bind_value=`, e daí em diante são dois atributos de verdade.
const BIND_PREFIX: &str = "bind_";

/// As chaves de contexto que as **ligações** do markup nomeiam — `:value="nome"`,
/// `:items="linhas"`, `:columns="colunas"` — e que, por isso, o widget lê só ao
/// desenhar: o avaliador de `{chave}` nunca as vê (ver [`crate::bindings`]).
///
/// `tela`, se dada, restringe a busca à `screen(name = tela)` (um arquivo
/// `app(...)` traz várias telas, e só a ativa precisa estar publicada). Valores
/// interpolados (`{...}`) ficam de fora: não nomeiam uma chave, calculam uma.
///
/// Existe para o `:missing()` dos testes (`glacier test`). Devolve `Err` com a
/// causa se o markup não parseia, em vez de uma lista vazia: uma verificação
/// que passa em silêncio por não ter conseguido olhar é pior que nenhuma.
pub(crate) fn binding_keys(
    xml: &str,
    tela: Option<&str>,
) -> std::result::Result<Vec<String>, String> {
    let (sem_script, _) = crate::eval::strip_script(xml);
    let prepared = protect_style_bodies(&mark_bindings(&sem_script.replace("&nbsp;", "\u{00A0}")));
    let wrapped = format!("{FRAGMENT_OPEN}{prepared}</__glacier_fragment__>");
    let doc = roxmltree::Document::parse(&wrapped).map_err(|e| e.to_string())?;

    let raiz = tela
        .and_then(|nome| {
            doc.descendants().find(|n| {
                n.is_element()
                    && n.tag_name().name().eq_ignore_ascii_case("screen")
                    && n.attribute("name") == Some(nome)
            })
        })
        .unwrap_or_else(|| doc.root_element());

    let mut chaves = Vec::new();
    for no in raiz.descendants().filter(|n| n.is_element()) {
        let tag = no.tag_name().name();
        for attr in no.attributes() {
            let Some(nome) = attr.name().strip_prefix(BIND_PREFIX) else {
                continue;
            };
            let valor = attr.value().trim();
            if valor.is_empty() || valor.contains('{') || !crate::bindings::leva_chave(tag, nome) {
                continue;
            }
            chaves.push(valor.to_string());
        }
    }
    chaves.sort();
    chaves.dedup();
    Ok(chaves)
}

/// Troca o `:` que abre um nome de atributo por [`BIND_PREFIX`], só dentro das
/// tags (nunca em texto, comentário, string de atributo ou corpo de
/// `script`/`style`). Preserva as linhas — a coluna da mesma linha avança.
fn mark_bindings(xml: &str) -> String {
    if !xml.contains(" :") && !xml.contains("\n:") && !xml.contains("\t:") {
        return xml.to_string();
    }
    let b = xml.as_bytes();
    let mut out = String::with_capacity(xml.len() + 16);
    let mut i = 0;
    let mut last = 0; // o que ainda não foi copiado para `out`
    while i < b.len() {
        if b[i..].starts_with(b"<!--") {
            i = xml[i..].find("-->").map_or(b.len(), |e| i + e + 3);
            continue;
        }
        if b[i] == b'<'
            && b.get(i + 1)
                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        {
            let nome_fim = xml[i + 1..]
                .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .map_or(b.len(), |e| i + 1 + e);
            let nome = xml[i + 1..nome_fim].to_ascii_lowercase();
            let mut j = nome_fim;
            let mut aspas: Option<u8> = None;
            while j < b.len() {
                let c = b[j];
                match aspas {
                    Some(q) => {
                        if c == q {
                            aspas = None;
                        }
                    }
                    None => match c {
                        b'"' | b'\'' => aspas = Some(c),
                        b'>' => break,
                        b':' if b[j - 1].is_ascii_whitespace()
                            && b.get(j + 1)
                                .is_some_and(|n| n.is_ascii_alphabetic() || *n == b'_') =>
                        {
                            out.push_str(&xml[last..j]);
                            out.push_str(BIND_PREFIX);
                            last = j + 1;
                        }
                        _ => {}
                    },
                }
                j += 1;
            }
            i = j + 1;
            // o corpo de um `script`/`style` é código: não tem tags a marcar
            if (nome == "script" || nome == "style") && !xml[..j].ends_with('/') {
                let fecha = format!("</{nome}");
                i = xml[i.min(b.len())..]
                    .to_ascii_lowercase()
                    .find(&fecha)
                    .map_or(b.len(), |e| i + e);
            }
            continue;
        }
        i += 1;
    }
    out.push_str(&xml[last.min(xml.len())..]);
    out
}

/// Os atributos de ligação (ver [`crate::bindings`]) escritos sem o `:`.
///
/// `value="{x}"` entrega ao widget o valor da chave `x` onde ele quer o nome dela,
/// e é a forma que falha em silêncio; `value="x"` funciona, mas é indistinguível
/// do texto "x". As duas se escrevem `:value="…"`.
fn unmarked_bindings(fragment: Node) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for el in fragment.descendants().filter(Node::is_element) {
        let tag = el.tag_name().name();
        for attr in el.attributes() {
            // `:value` chega como `bind_value` (ver `mark_bindings`); só o `value`
            // sem marca é pego aqui.
            if !crate::bindings::is_binding(tag, attr.name()) {
                continue;
            }
            // O `check` de uma `tray` é um item de bandeja, não um checkbox:
            // o `checked` dele é o valor (`{__notifications}`), não uma chave.
            if el
                .parent()
                .is_some_and(|p| p.tag_name().name().eq_ignore_ascii_case("tray"))
            {
                continue;
            }
            let name = attr.name();
            let (msg, hint) = if attr.value().contains('{') {
                (
                    format!(
                        "<{tag} {name}=\"{}\"> passa o VALOR onde o widget quer o NOME de uma chave",
                        attr.value()
                    ),
                    format!(
                        "escreva `:{name}=\"…\"` com o nome da chave; o valor interpolado vira o nome de uma chave que não existe"
                    ),
                )
            } else {
                (
                    format!(
                        "<{tag} {name}=\"{}\"> é uma ligação sem a marca",
                        attr.value()
                    ),
                    format!(
                        "escreva `:{name}=\"{}\"` — o `:` diz que é o nome de uma chave, e não um texto",
                        attr.value()
                    ),
                )
            };
            out.push(diagnostic_at_attr(el, attr, msg).with_hint(hint));
        }
    }
    out
}

fn diagnostic_at_attr(node: Node, attr: roxmltree::Attribute, message: String) -> Diagnostic {
    position_of(node, attr.range().start, message)
}

fn position_of(node: Node, offset: usize, message: String) -> Diagnostic {
    let pos = node.document().text_pos_at(offset);
    let col = if pos.row == 1 {
        pos.col.saturating_sub(FRAGMENT_OPEN.len() as u32).max(1)
    } else {
        pos.col
    };
    Diagnostic::new(pos.row, col, message)
}

pub(crate) fn parse_size_pair(raw: &str) -> Option<(f32, f32)> {
    let mut parts = raw
        .split(|c: char| c.is_whitespace() || c == 'x' || c == 'X' || c == ',')
        .filter(|s| !s.is_empty())
        .map(str::parse::<f32>);
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(w)), Some(Ok(h)), None) => Some((w, h)),
        _ => None,
    }
}

/// `button(type = "...")` inside a `Form` — see [`NodeType::Button::button_type`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    /// Emits the enclosing form's submit (runs `rules`, then `on_submit` or
    /// `on_validation_error`).
    Submit,
    /// Clears the form's per-field error keys and `:invalid` state, then routes
    /// the button's own `on_click` (for the script to re-seed values).
    Reset,
}

/// A aparência de um `tableview` com `header_class`/`row_class`, já resolvida
/// contra as folhas pelo eval (a `@media` do momento inclusa). Ver
/// [`NodeType::TableView`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableLook {
    /// A faixa do cabeçalho.
    pub header: StyleRule,
    /// Cada linha do corpo.
    pub row: StyleRule,
    /// O `:hover` da classe da linha, por cima de `row`.
    pub row_hover: StyleRule,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Container,
    Column,
    Row,
    /// `stack`: empilha os filhos no mesmo espaço, o primeiro embaixo — a
    /// capacidade que a Onda 11 do `PLANO_WIDGETS.md` promove a tag (o
    /// `iced::widget::stack` já existia; o motor só usava `stack!` uma vez,
    /// hardcoded, no `progressbar`).
    ///
    /// Um filho com `x=`/`y=` (pixels — dado, não estilo, então só inline)
    /// ganha posição livre via `iced::widget::pin`; um filho com `anchor=`
    /// (`"top-right"`, os nove cantos da grade 3×3) ganha um `container`
    /// `Fill` alinhado para aquele canto — sem `pin`, porque um canto não
    /// precisa saber o tamanho de nada. `x`/`y` vencem `anchor` quando os dois
    /// aparecem no mesmo nó. Um filho sem nenhum dos dois ocupa o espaço
    /// inteiro do `stack`, como primeira camada.
    Stack,
    Text {
        content: String,
        size: Option<f32>,
        bold: bool,
        color: Option<String>,
    },
    /// **Texto de leitura em blocos**: parágrafos, títulos, citações, listas, figuras
    /// (imagem com legenda), código e régua, com negrito, itálico, código inline e
    /// links dentro dos parágrafos. Só existe dentro de um `prose` — o `text` fica
    /// simples, de propósito. Ver `crate::prose`.
    ///
    /// Os blocos vêm dos **filhos** do `prose` (lidos na carga) ou, se ele tem
    /// `content`, de `fonte` (lida na avaliação: um texto vindo de um arquivo, de um
    /// `fetch` ou de um banco, em `gv`, `html` ou `markdown`).
    ///
    /// `size` e `color` valem para o texto todo; o que muda por trecho está em
    /// [`TextSpan`].
    Prose {
        blocos: Vec<crate::prose::Bloco>,
        fonte: Option<crate::prose::FonteProse>,
        size: Option<f32>,
        color: Option<String>,
    },
    /// `markdown`: CommonMark renderizado como widgets (ver `crate::markdown`).
    /// O texto vem do filho — com a indentação comum removida e as quebras de linha
    /// **preservadas**, ao contrário do `text` — ou do atributo `content`.
    Markdown {
        content: String,
        size: Option<f32>,
    },
    Button {
        text: String,
        on_click: Option<String>,
        /// Destination screen on click (`navigateTo` attribute).
        navigate_to: Option<String>,
        /// if `true`, goes back to the previous screen (`navigateBack` attribute).
        navigate_back: bool,
        color: Option<String>,
        /// `type="submit"`/`"reset"` (aliases `tipo`, `enviar`/`limpar`): inside
        /// a `Form`, wires the click to the enclosing form's submit / reset
        /// instead of `on_click` — no action name to keep in sync. `None` for a
        /// plain button.
        button_type: Option<ButtonType>,
    },
    TextInput {
        placeholder: String,
        value_var: String,
        on_change: String,
        /// Masks the input (passwords/tokens) when true (`secure`/`password`).
        secure: bool,
        /// `autofocus`: o campo **recebe o foco ao aparecer** (uma vez por instância do widget).
        /// Serve à edição no lugar — um campo que nasce de um clique (✏️) já nasce pronto para
        /// digitar. Só vale para o campo de uma linha comum (não `secure`).
        autofocus: bool,
        /// `.gss` class styling the built-in right-click context menu
        /// (`menu_class="x"` → `.x` on the panel body, `.x-item` /
        /// `.x-item:hover` / `.x-item:active` on the rows). `None` → the menu
        /// follows the active theme. See `GlacierUI::resolve_menu_style`.
        menu_class: Option<String>,
        /// `on_blur`: ação disparada quando o campo perde o foco por um clique
        /// fora ou pelo Tab. Esc não dispara; o Enter que já enviou o `form`
        /// também não. Roda antes da ação do clique que tirou o foco. Só no
        /// campo comum (não `secure`).
        on_blur: String,
        /// `commit_on_blur`: perder o foco envia o `form` em volta, como o Enter.
        commit_on_blur: bool,
        /// `readonly`: seleciona e copia, mas não edita — o valor que se mostra
        /// para ser copiado (uma URL, um comando, um token), com a cara de
        /// campo. O mesmo tratamento do `textarea(readonly)`: o motor descarta
        /// toda edição (`UiEditorAction::readonly`). Só no campo comum (não
        /// `secure`).
        readonly: bool,
    },
    /// A multi-line text editor bound to a context key. Unlike [`NodeType::TextInput`]
    /// the engine keeps a stateful `text_editor::Content` for it (keyed by
    /// `value_var`); edits are written back to the context and emit `on_change`.
    TextArea {
        placeholder: String,
        value_var: String,
        on_change: String,
        /// Somente-leitura: o usuário pode selecionar, rolar e mover o cursor,
        /// mas edições (digitar/apagar/colar) são ignoradas. Útil para exibir
        /// texto selecionável/copiável (ex.: logs) sem permitir alteração.
        readonly: bool,
        /// Ver [`NodeType::TextInput::menu_class`].
        menu_class: Option<String>,
        /// Ação do Enter (vazia = o Enter quebra a linha). Com ela, quem quebra a linha é o
        /// Shift+Enter: é o campo de uma conversa.
        on_submit: String,
        /// Ver [`NodeType::TextInput::autofocus`].
        autofocus: bool,
        /// `Some` quando este nó é um **texto estático selecionável**
        /// (`text(selectable)` / `prose(selectable)`): um `TextArea` somente
        /// leitura cujo buffer vem deste texto — e não de uma chave do contexto —,
        /// sem borda nem fundo. Perde o que um `text_editor` não tem: trechos
        /// estilizados e links (ver `docs/TEXTO.md`).
        fixo: Option<TextoFixo>,
    },
    Image {
        source: String,
        clip_circle: bool,
        /// Fator de zoom sobre o tamanho que cabe no espaço (`1` = ajustado),
        /// com rolagem quando passa dele. Vazio = imagem comum.
        zoom: String,
        /// Ação que recebe o fator pedido por clique ou `Ctrl` + rolagem.
        on_zoom: String,
    },
    /// A vector (SVG) image, e.g. `Svg(source = "icons/rocket.svg")`. Rendered
    /// with `iced`'s svg widget; `color` (inline/class) tints it.
    Svg {
        source: String,
        color: Option<String>,
    },
    /// A scrollable viewport wrapping a single child (like `Container`).
    /// `direction` is `vertical` (default), `horizontal` or `both`.
    Scrollable {
        direction: String,
        /// Ação disparada quando a rolagem chega perto do fim (vazia = nenhuma).
        /// Ver `crate::smooth_scroll::Fim`.
        on_end: String,
        /// A quantos pixels do fim o `on_end` dispara.
        end_margin: f32,
        /// Se ainda há o que carregar. `None` (não declarado) vale `true`; falso cala o
        /// `on_end`, e voltar a verdadeiro o arma de novo.
        has_more: Option<String>,
        /// Se a rolagem acompanha o fim enquanto o conteúdo cresce, até o usuário se afastar
        /// dele. `None` (não declarado) vale `false`.
        follow_end: Option<String>,
    },
    /// A checkbox bound to a context key. `checked_var` holds the truthy state;
    /// toggling emits `on_toggle` as an `UiInputChanged` carrying `"true"`/`"false"`.
    ///
    /// Com `tristate` (atributo `tristate="true"`), a variável assume **três**
    /// valores — `"false"` → `"mixed"` → `"true"` — ciclados nessa ordem a cada
    /// clique (a mesma do `Qt::CheckState`), e `"mixed"` desenha o traço de
    /// estado parcial em vez do check.
    Checkbox {
        label: String,
        checked_var: String,
        on_toggle: String,
        tristate: bool,
    },
    /// An on/off toggler. Same binding semantics as [`NodeType::Checkbox`].
    Toggle {
        label: String,
        checked_var: String,
        on_toggle: String,
    },
    /// A separator line. `horizontal` true draws a horizontal rule (default),
    /// false a vertical one. Thickness comes from `width`/`height`.
    Rule {
        horizontal: bool,
    },
    /// `QProgressBar`: uma barra determinada, de `min` a `max`. `value_var` é
    /// uma chave de contexto com o valor numérico atual (mesma convenção de
    /// `checked_var`/`value_var` dos demais widgets bindados) — ausente ou
    /// não-numérica conta como `min`. `color` é o preenchimento ("bar"); o
    /// trilho vem do `background` genérico do nó. `show_value` sobrepõe o
    /// percentual centralizado, como o `QProgressBar::textVisible` do Qt.
    ProgressBar {
        value_var: String,
        min: f32,
        max: f32,
        vertical: bool,
        show_value: bool,
        color: Option<String>,
    },
    /// `QProgressBar` indeterminado (`setRange(0, 0)`) / `BusyIndicator` do
    /// QML: um anel girando sem fim, para operações sem duração conhecida.
    /// Sem `value_var` — não é `●` no sentido do `PLANO_WIDGETS.md` (não
    /// precisa de estado por instância no contexto global): a fase da
    /// rotação vive no `tree::State` do próprio widget (ver
    /// `crate::spinner`), então N instâncias na tela não colidem. `color`
    /// sem valor cai na `primary` do tema ativo.
    Spinner {
        color: Option<String>,
    },
    /// `<audio name src …>`: um arquivo de áudio **local** e o player dele (botão, barra de
    /// posição, tempo). `src` e `name` chegam crus (`{…}` resolvido no eval). O estado de
    /// reprodução NÃO mora no contexto: está no serviço [`crate::audio`], por `name`, e o
    /// widget o lê a cada quadro. `controls = false` não desenha nada (só a fonte, para
    /// controlar por `audio:play:nome` ou pelo global Luau `audio`).
    Audio {
        name: String,
        src: String,
        autoplay: bool,
        looping: bool,
        volume: String,
        controls: bool,
        on_ended: Option<String>,
        on_error: Option<String>,
    },
    /// `video(name = …, src = …)`: um vídeo na janela. A sessão é de [`crate::video`], por `name`,
    /// e quem a abre é o widget. Num `Box` porque são muitos campos para um nó raro.
    Video(Box<crate::video::VideoNode>),
    /// `seekbar(position = …, duration = …, on_seek = …) { … }`: a barra de posição. A aparência é
    /// dos filhos, cada um num `slot`. Ver [`crate::blocos::seekbar`].
    Seekbar(Box<crate::blocos::SeekbarNode>),
    /// `idlearea(::idle = @parado) { … }`: percebe que ninguém mexe no ponteiro nem no teclado.
    /// Ver [`crate::blocos::idle`].
    IdleArea(Box<crate::blocos::IdleNode>),
    /// `filedrop(accepts = [srt, ass], on_drop = abrir()) { … }`: recebe um arquivo arrastado de
    /// fora do app. Ver [`crate::blocos::solta`].
    FileDrop(Box<crate::blocos::FileDropNode>),
    /// `subtitlesample("Assim fica a legenda", :subtitle_style = @estilo)`: a amostra do painel de
    /// estilo. Ver [`crate::video::amostra`].
    SubtitleSample {
        text: String,
        subtitle_style: String,
    },
    /// `flash(value = @x) { … }`: mostra os filhos por um instante quando `value` muda.
    Flash {
        value: String,
        /// Milissegundos.
        duration: String,
    },
    /// `Reveal`/`Collapse`: um corpo que **abre e fecha animado** — a
    /// altura do filho interpolada de 0 até a natural (e de volta), com o que
    /// transborda recortado. Ver [`crate::reveal`].
    ///
    /// `open` é o valor **cru** (`"true"`/`"false"`, ou um `{var}` já
    /// interpolado), não o nome de uma chave: ao contrário de
    /// `Checkbox`/`ProgressBar`, o que abre a seção quase nunca é uma chave
    /// booleana solta — é uma comparação (`contains`/`equals`) que só o
    /// `template(if)` sabe fazer, e que chega aqui já resolvida como literal.
    /// É o que o `accordionitem` faz (ver `crate::builtins::accordion`).
    ///
    /// `duration` é em milissegundos; `0` desliga a animação.
    Reveal {
        open: String,
        duration: Option<String>,
        /// `axis="x"`: anima a **largura** em vez da altura — a gaveta lateral
        /// do `drawer`. O mecanismo é o mesmo (ver [`crate::reveal`]); o que
        /// muda é qual dimensão do filho a animação governa.
        horizontal: bool,
    },
    /// A dropdown (`pick_list`) bound to context. `options` is a context key
    /// holding a JSON array (objects with `label_field`/`value_field`, or plain
    /// strings); `value_var` holds the selected value; selecting an option emits
    /// `on_change` as an `UiInputChanged` carrying the chosen option's value.
    Select {
        options: String,
        value_var: String,
        on_change: String,
        placeholder: String,
        label_field: String,
        value_field: String,
        /// Text color (inline `color`/`cor` or resolved from a `.gss` class).
        color: Option<String>,
    },
    /// A searchable/editable dropdown (`combo_box`), e.g. a "saved servers"
    /// field the user can either pick from or type a brand-new value into.
    /// Unlike [`NodeType::Select`]/`pick_list`, this one is stateful (the
    /// engine keeps a `combo_box::State` for it, keyed by `value_var` — see
    /// `crate::widget::ComboMap` and `GlacierUI::sync_combos`) because the
    /// in-progress typed/filtered text has to survive across frames the same
    /// way a `TextArea`'s buffer does. `options`/`label_field`/`value_field`
    /// mirror `Select`'s shape (a context JSON array). `on_change` fires on
    /// every keystroke with the raw typed text (auto-written to `value_var`
    /// by the engine, like `TextArea`'s `on_change`); `on_select` fires only
    /// when an *existing* option is picked (click, or Enter on a filtered
    /// match), letting a script react differently to "typed something new"
    /// vs. "picked something we already know" (e.g. auto-filling a token that
    /// goes with a saved server).
    ComboEdit {
        options: String,
        value_var: String,
        on_change: String,
        on_select: String,
        placeholder: String,
        label_field: String,
        value_field: String,
        /// Text color (inline `color`/`cor` or resolved from a `.gss` class).
        color: Option<String>,
    },
    /// A form container, e.g. `Form(onSubmit = entrar)...`. Its
    /// descendant inputs bind to [`crate::forms::Form`]/`FormControl`s by name
    /// via the generic `formControl` attribute (see [`UiNode::form_control`]);
    /// renders like a [`NodeType::Column`]. `name` disambiguates two `Form`s
    /// in the same component that happen to share a control name (rare —
    /// optional).
    Form {
        on_submit: Option<String>,
        /// Action routed to `Component::on_form_validation_error` when a
        /// submit fails its controls' `rules`. Only fires on the validated
        /// path (some control carries a `rules` attribute).
        on_validation_error: Option<String>,
        name: Option<String>,
        /// `"submit"` (default) — rules run only when the form is submitted;
        /// `"change"` — a touched control re-runs its own rules on every edit.
        validate_on: Option<String>,
        /// Context-key prefix for per-field messages (default `"erro_"`), so a
        /// `text{erro_nome}` placeholder shows the inline error.
        error_prefix: Option<String>,
    },
    Include {
        src: String,
        props: ContextMap,
    },
    /// A reference to another registered component by its own tag name,
    /// e.g. `PerfilCard(nome = "...")`. Attributes become props.
    Component {
        name: String,
        props: ContextMap,
    },
    /// `render(component = @cabecalho, titulo = "…")` — um componente cujo
    /// **nome é um valor**, não uma tag escrita no markup.
    ///
    /// É o que permite a um componente receber outro por atributo:
    ///
    /// ```gv
    /// Painel(cabecalho = TituloGrande, vazio = ListaVazia)
    /// ```
    ///
    /// e, dentro do `Painel`, desenhar o que veio com
    /// `render(component = @cabecalho)`. O nome interpola no contexto de
    /// quem escreveu o `render` e, dali em diante, o nó se comporta
    /// exatamente como `<TituloGrande …/>`: os demais atributos são as props,
    /// os filhos são o conteúdo do slot, `class`/`id` viram overlay.
    ///
    /// Nome que interpola para vazio não desenha nada — é o componente
    /// opcional. Nome que não está registrado é `UnknownComponent`.
    Render {
        component: String,
        props: ContextMap,
    },
    /// Declares that a component named `name` should be loaded from the XML
    /// file at `from`, e.g. `import(name = PerfilCard, from = "templates/perfil_card.gv")`.
    /// Processed at registration time and stripped before rendering.
    Import {
        name: String,
        from: String,
    },
    /// Metadados da janela declarados pelo `screen` na raiz do template —
    /// título, tamanho inicial, mínimo, se redimensiona. Como `Import`/`Link`/
    /// `Style`, é uma **declaração**: viaja pendurada na raiz e é descartada na
    /// avaliação, sem desenhar nada. Ver [`ScreenMeta`].
    Screen(ScreenMeta),
    /// `app(id = "…")` no `resources` do template principal — ver [`AppMeta`].
    /// Declaração: viaja pendurada na raiz e é descartada na avaliação.
    App(AppMeta),
    /// `tray(icon = "…")` no `resources` do template principal — ver
    /// [`TrayMeta`]. Declaração, como o `App`.
    Tray(TrayMeta),
    /// Um `dialog(name = "…")` declarado no `resources`: a **classe-base** da
    /// §2.10, o `QDialog` que o catálogo nunca teve.
    ///
    /// Como [`NodeType::Define`], é uma declaração com **um filho só** — o
    /// corpo já montado pela regra do arquivo (ver
    /// [`corpo_de_componente`]) —, e o motor a instala como um template comum
    /// sob o nome dela. O que ela tem a mais é a moldura, em [`DialogMeta`].
    ///
    /// Nada disso desenha: a declaração viaja pendurada na raiz e é descartada
    /// na avaliação, como `Screen`/`Props`/`Import`. Quem a faz aparecer é a
    /// ação `dialog:nome`.
    DialogDef(DialogMeta),
    /// A raiz `component`: o mesmo cabeçalho do [`NodeType::Screen`] para um
    /// arquivo que **não é uma janela** — um pedaço de tela importado por outro
    /// template. Agrupa as declarações do mesmo jeito e não leva atributo
    /// nenhum: título e tamanho não teriam a quem se aplicar.
    ComponentRoot,
    /// O `resources` de dentro de um `screen`/`component`: um agrupador
    /// puro. Some no próprio parse (seus filhos sobem como declarações da raiz),
    /// então esta variante só existe para o achatamento em
    /// [`UiNode::parse_xml_with_source`].
    Resources,
    /// O `props` de um `component`: as props que ele aceita. Como
    /// [`NodeType::Screen`], é uma **declaração** — viaja pendurada na raiz e é
    /// descartada na avaliação; quem a consome é o inline de componente, em
    /// `eval.rs`. Ver [`PropDecl`].
    Props(Vec<PropDecl>),
    /// Um `viewmodel(src = "…")` declarado no nível do componente que É o
    /// arquivo: o módulo que dá a ele estado, derivados, validadores e comandos.
    ///
    /// É declaração, não widget: viaja pendurada na raiz e é descartada na
    /// avaliação, como `Screen`/`Props`/`Import`. O que ela faz por onde passa é o
    /// dessugar ter materializado o `state` dela em [`PropDecl::estado`] — este nó é
    /// o que sobra dela para o registro, que carrega o módulo na VM da tela quando
    /// um comando é chamado. O `src` já está resolvido contra o arquivo.
    ViewModel {
        src: String,
        /// Os comandos que têm `can`. O dessugar escreve a lista (separada por vírgula)
        /// no nó, depois de ler o `.vm.luau`: é o que dá ao `eval` desabilitar o botão
        /// daquele comando sozinho — o `eval` não conhece o módulo, conhece o nó.
        can: Vec<String>,
    },
    /// `computed { nome = expr }`: o estado derivado de um bloco, como pares
    /// `(nome, "{expr}")`. `raiz` marca o do cabeçalho (`component`/`screen`),
    /// que também vale para os atributos da raiz. Não desenha nada.
    Computed {
        decls: Vec<(String, String)>,
        raiz: bool,
    },
    /// Um `prop(name = "…", default = "…")` de dentro do `props`. Vira
    /// [`PropDecl`] no próprio parse, então esta variante só existe para o
    /// achatamento — como [`NodeType::Resources`].
    Prop,
    ForEach {
        items: String,
        var: String,
        /// `fallback="ListaVazia"` (`foreach_fallback` num `template`) — o
        /// componente desenhado no lugar da lista
        /// quando ela está vazia (ou a chave ainda não guarda um array). É um
        /// **nome de componente** já declarado no `resources`, importado ou
        /// registrado, e interpola: `fallback="{vazio}"` usa o componente que
        /// chegou por prop. Ver `expand_fallback` em `eval.rs`.
        fallback: Option<String>,
    },
    /// Conditionally renders its children, e.g.
    /// `if @logado { … }` (truthy),
    /// `if @status == "active" { … }` (comparison),
    /// `template(if = @view, one_of = "projects project new_service") { … }`
    /// (comparison against a space-separated list — true if `cond` matches
    /// any one of them, e.g. "keep this nav item highlighted across its
    /// sub-screens" without inventing an expression grammar), or
    /// `if @proj_secrets is empty { … }` (true when `cond` parses
    /// as a JSON array with zero elements — or isn't valid JSON at all,
    /// which is the honest reading of "no list here yet"). `cond` is
    /// already a list's raw JSON string in context (`ctx.proj_secrets =
    /// "[...]"`), so this retires the `*_count` keys that existed only to
    /// give templates something to compare against `equals="0"`.
    If {
        cond: String,
        equals: Option<String>,
        not_equals: Option<String>,
        one_of: Option<String>,
        /// `contains="rede"` — o simétrico de `one_of`: a lista está na chave,
        /// o item está no markup. Ver [`Cond::if_contains`].
        contains: Option<String>,
        /// `matches="{busca}"` — busca de texto. Ver [`Cond::if_matches`].
        matches: Option<String>,
        empty: bool,
        not_empty: bool,
    },
    /// Renders its children when the immediately preceding `if` was false.
    Else,
    /// Chains off the immediately preceding `if`/`else-if`: only
    /// evaluates its own `cond` when that one was false, e.g.
    /// `if @tab == "a" { … } else if @tab == "b" { … } else { … }`.
    /// Flattens what used to need a nested
    /// `if` inside an `else` per extra branch.
    ElseIf {
        cond: String,
        equals: Option<String>,
        not_equals: Option<String>,
        one_of: Option<String>,
        /// Ver [`NodeType::If::contains`].
        contains: Option<String>,
        /// Ver [`Cond::if_matches`].
        matches: Option<String>,
        empty: bool,
        not_empty: bool,
    },
    /// **Declara um componente ali mesmo**, dentro do `resources`, sem um
    /// arquivo para ele:
    ///
    /// ```gv
    /// screen(title = Serviços) {
    ///   resources {
    ///     component(name = CartaoServico) {
    ///       props {
    ///         prop(name = nome)
    ///         prop(name = estado, default = ok)
    ///       }
    ///       card(title = @nome) {
    ///         badge(badge_text = @estado)
    ///       }
    ///     }
    ///   }
    ///   column {
    ///     CartaoServico(:for-each = servicos, var = s, nome = @s.nome, estado = @s.estado)
    ///   }
    /// }
    /// ```
    ///
    /// # A terceira forma de ter um componente
    ///
    /// As outras duas trazem de um arquivo — `import(name = X, from = "x.gv")` e
    /// `link(rel = component, href = "x.gv", as = X)`. Esta não traz de lugar
    /// nenhum: o componente **é** o que está escrito entre as tags.
    ///
    /// Ela existe porque a maior parte dos componentes de uma tela é pequena e
    /// **só serve àquela tela** — a linha de um item, o cabeçalho de um cartão,
    /// o rótulo com um `badge` do lado. Obrigar cada um a virar arquivo troca
    /// três linhas de markup por um arquivo, um caminho relativo e um
    /// `import`, e espalha por seis arquivos o que se lê melhor num. É a
    /// mesma razão de existir um `style` inline ao lado do
    /// `link(rel = stylesheet)`.
    ///
    /// # É a mesma casca do arquivo, de propósito
    ///
    /// O que se escreve aqui é **byte a byte** o que se escreveria num `.gv`
    /// próprio: `component`, o `props` dentro dele, o layout depois. A
    /// única diferença é o `name` — no arquivo o nome vem do registro, aqui ele
    /// precisa ser dito. Promover uma declaração a arquivo (ou o contrário) é
    /// recortar e colar, sem reescrever nada.
    ///
    /// # O que ele **não** tem
    ///
    /// - **`script` próprio.** Não há arquivo contra o qual resolver um
    ///   `src`/`require`, a mesma limitação que o `Template::Inline` dos
    ///   builtins sempre teve. Na prática isso é o comportamento desejado: as
    ///   ações escritas dentro de um componente local caem no `update` da tela
    ///   que o declarou, que é de quem elas são.
    /// - **Escopo.** O nome entra no mesmo espaço de nomes de tudo o mais
    ///   (`import`, builtins, `register`), pela mesma regra: declara se o nome
    ///   está livre **ou** se hoje ele guarda um builtin da lib.
    Define {
        /// A tag pela qual o componente passa a ser usado.
        name: String,
    },
    /// Declares an external resource to load, e.g.
    /// `link(rel = stylesheet, href = "styles/card.gss")`. `rel` selects the
    /// kind of resource:
    /// - `stylesheet` (default): an `.gss` sheet, applied **globally** (every
    ///   component, regardless of where it's declared) — same as calling
    ///   [`crate::GlacierUI::load_stylesheet`] from Rust. With `scoped = true`
    ///   it applies only to the component/screen that declares it, like an
    ///   inline `style`;
    /// - `import`/`component`: another component template (declarative
    ///   equivalent of `import`); `name`/`as` names it (defaults to the file
    ///   stem);
    /// - `data`: a JSON file merged into the context under the `name`/`as` key;
    /// - `theme`: a JSON palette applied as the app's `iced::Theme`.
    ///
    /// Processed at registration time and stripped before rendering.
    Link {
        rel: String,
        href: String,
        /// The `name`/`as` attribute: context key for `data`, component name
        /// for `import`/`component`.
        name: Option<String>,
        /// `link(rel = import, …, global = true)`: com `app(imports = local)`, a
        /// única forma de um nome importado valer para o app inteiro.
        global: bool,
        /// `link(rel = stylesheet, …, scoped = true)`: a folha vale só para o
        /// componente (ou a tela) que a declarou, e o `href` é resolvido primeiro
        /// ao lado do arquivo dele, como o de um `import`.
        scoped: bool,
    },
    /// An inline stylesheet, e.g. `style.card { padding: 16; }`. The
    /// body is `.gss` source (the same grammar as a linked `.gss` file).
    ///
    /// Local ao arquivo é o padrão: o bloco entra nas folhas com escopo do
    /// componente que o declarou. `style(global = true)` é opt-out do
    /// comportamento antigo; `scoped = true` segue aceito, só redundante.
    /// Processed at registration time and stripped before rendering.
    Style {
        css: String,
        scoped: bool,
        /// Linha (1-based) do `style` no arquivo que o declarou. É o
        /// deslocamento que traduz a linha de um erro **dentro do `.gss`
        /// inline** para a linha do arquivo XML onde o autor a escreveu — sem
        /// isso, um erro de GSS num `style` na linha 200 seria reportado como
        /// "linha 3" (a 3ª linha do corpo), que não ajuda ninguém. Ver
        /// [`crate::stylesheet::parse_gss_in`].
        line: u32,
    },
    /// A horizontal bar of top-level `Menu` triggers (File/Edit/View-style).
    /// Each child is expected to be a [`NodeType::Menu`]; rendered as a plain
    /// row of dropdown-trigger buttons (see `widget::render_node`).
    MenuBar,
    /// Either a `MenuBar`'s top-level trigger, or a nested submenu (when
    /// itself a child of another `Menu`/`ContextMenu`) — which role it
    /// plays depends only on where it sits, not on anything stored here.
    /// `items` is a context KEY NAME (same convention as
    /// [`NodeType::Select::options`], not the JSON itself) holding a JSON
    /// array to merge in alongside/instead of static `Menu`/`MenuItem`/
    /// `MenuSeparator` children — see [`crate::menu::build_tree`].
    Menu {
        label: String,
        icon: Option<String>,
        disabled: bool,
        items: Option<String>,
        /// Como o **gatilho** se desenha: vazio = o botão chapado de uma
        /// `menubar` (fundo transparente, cinza no hover); `primary` /
        /// `secondary` = o estilo de botão do tema, o mesmo de um `button`.
        /// É o que deixa um `menu` avulso parecer um botão de verdade — o
        /// `dropdownbutton` usa `primary` para a metade do "▾" casar com a
        /// metade da ação principal. Só vale no gatilho; um submenu ignora.
        variant: Option<String>,
        /// Com ação, o gatilho vira **split button**: `label` à esquerda
        /// dispara esta ação, um "▾" colado à direita abre o menu. As duas
        /// metades saem do mesmo render (mesmo texto, mesmo padding) e só
        /// arredondam os cantos de fora — é o que as faz ler como um grupo.
        /// Namespaceada como o `on_click` de um `button`.
        on_click: Option<String>,
        /// O fundo do gatilho, como o `color` de um `button` (o atributo ou
        /// o `color` da classe `.gss`). Presente, o gatilho se pinta como um
        /// botão do app — gradiente, `text_color`, `:hover`/`:disabled`,
        /// `padding` e `size` da classe — em vez do botão do tema (0.166).
        color: Option<String>,
    },
    /// A leaf, clickable menu row. `on_click` is namespaced exactly like
    /// [`NodeType::Button::on_click`]. `checked_var` is a context key read as
    /// a boolean truthy check (like `Checkbox::checked_var`), shown as a
    /// checkmark — there is no built-in way to toggle it back, the script's
    /// `on_click` handler is expected to flip it.
    MenuItem {
        label: String,
        icon: Option<String>,
        on_click: Option<String>,
        checked_var: Option<String>,
        disabled: bool,
    },
    /// A thin dividing line between menu rows.
    MenuSeparator,
    /// Wraps exactly one child (`children[0]`, the trigger) plus menu
    /// content (`children[1..]`, `Menu`/`MenuItem`/`MenuSeparator`)
    /// shown at the cursor position on right-click of that child. `items` is
    /// the same context-key convention as [`NodeType::Menu::items`].
    ContextMenu {
        items: Option<String>,
    },
    /// A transparent grouping node: renders its children inline into the parent,
    /// adding no layout box of its own. Produced by [`UiNode::parse_xml`] when a
    /// template has more than one top-level node (so a component template can be
    /// a "fragment" of siblings — e.g. an `if`/`else` pair — without a wrapper),
    /// and also writable explicitly as `Fragment { … }`. During evaluation
    /// (`expand_children`) a `Fragment`'s children are spliced into the
    /// surrounding list, so it normally never reaches rendering; `render_node`
    /// falls back to stacking them in a `Column` if one ever does (e.g. a
    /// multi-root screen root).
    Fragment,
    /// `QSlider`: arrastar um cursor por uma faixa. O par do `SpinBox` — no Qt
    /// os dois costumam editar o mesmo valor —, e como ele, o número mora numa
    /// chave que o app nomeia (`value_var`), não num estado do widget.
    ///
    /// `step` é guardado como **f32 e como o texto cru** do markup: o f32 vai
    /// para o `.step()` do iced, e o texto é quem sabe quantas casas decimais a
    /// saída deve ter (`step="0.05"` → 2). Sem isso, arrastar grava
    /// `0.30000001192092896` na chave — o mesmo cuidado que o `SpinBox` toma
    /// (ver `crate::builtins::spin_box`), só que ali o step já chega como texto.
    Slider {
        value_var: String,
        on_change: String,
        /// Ação disparada só ao SOLTAR o cursor, para quem não quer um efeito
        /// colateral (rede, disco) por pixel arrastado. `None` = não usa.
        on_release: Option<String>,
        min: f32,
        max: f32,
        step: f32,
        step_raw: String,
        /// Passo fino com Shift segurado (`shift_step` do iced). `None` = o iced
        /// decide.
        shift_step: Option<f32>,
        /// Valor para onde um clique duplo devolve o cursor (`default` do iced).
        default: Option<f32>,
        vertical: bool,
        color: Option<String>,
    },
    /// `QRadioButton`: uma opção de um grupo mutuamente exclusivo.
    ///
    /// O que forma o grupo não é um nó pai (como o `QButtonGroup`), é a chave:
    /// todo `Radio` que aponta para o mesmo `group_var` é do mesmo grupo, e
    /// fica marcado quando o valor guardado ali é igual ao `value` dele. Dois
    /// grupos na mesma tela são duas chaves — a mesma regra que deixa dois
    /// `SpinBox` independentes.
    ///
    /// ```gv
    /// radio(label = Grátis, value = free, :group = plano, onChange = escolher)
    /// radio(label = Pro, value = pro, :group = plano, onChange = escolher)
    /// ```
    ///
    /// `group="plano"` — sem chaves. Escrever `group="{plano}"` passa o *valor*
    /// no lugar do nome, e aí a busca é por uma chave chamada `free`, que não
    /// existe: nenhuma opção casa e o grupo inteiro aparece desmarcado.
    ///
    /// Como o `Checkbox`, ele **não escreve** a chave sozinho: dispara
    /// `on_change` e quem grava é o app — ou o `builtins::radio_group`,
    /// que existe para poupar esse handler.
    Radio {
        label: String,
        /// O valor que ESTA opção representa.
        value: String,
        /// **Nome** da chave de contexto que guarda a escolha do grupo — não o
        /// valor dela. A mesma convenção do `checked=` do `Checkbox` e do
        /// `value=` do `TextInput`: no motor, esses atributos sempre apontam
        /// para uma chave. É o render que faz `ctx.get(group_var) == value`.
        group_var: String,
        on_change: String,
    },
    /// `QDateEdit` / `QTimeEdit` / `QDateTimeEdit`: **um** campo que edita a
    /// data e/ou a hora inteira por **seções**.
    ///
    /// É a forma que o Qt usa, e a diferença dela para um spin box comum é o
    /// ponto todo: clicar numa seção (dia, mês, ano, hora, minuto, segundo) a
    /// **seleciona** — ela ganha o realce da paleta, como o `2001` destacado
    /// num `QDateEdit` — e as setas ▴▾ passam a mexer naquela seção. Um
    /// controle só cobre o valor completo, sem uma prop de passo e sem um
    /// widget por campo.
    ///
    /// As três tags do Qt são a mesma primitiva com seções diferentes:
    ///
    /// | tag | seções | chave |
    /// |---|---|---|
    /// | `timeedit` (`timepicker`) | hora, minuto \[, segundo\] | `HH:MM[:SS]` |
    /// | `dateedit` (`datepicker`) | ano, mês, dia | `YYYY-MM-DD` |
    /// | `datetimeedit` | as duas | `YYYY-MM-DD HH:MM[:SS]` |
    ///
    /// # Armazenamento é sempre ISO; exibição é que varia
    ///
    /// A chave guarda `YYYY-MM-DD` — ordenável, sem ambiguidade e o que um
    /// backend espera — independentemente de como o campo desenha. `day_first`
    /// (`format="br"`) só troca a **ordem das seções na tela** e o separador,
    /// para `DD/MM/YYYY`. É a separação que o Qt faz entre o valor e o
    /// `displayFormat`.
    ///
    /// # Por que primitiva, e não builtin
    ///
    /// O `TimePicker` foi builtin até a 0.67 e não podia continuar. Um template
    /// de builtin exibiria o valor inteiro (`{inicio}`) num campo só; para
    /// desenhar `13` e `45` em seções separadas ele precisaria ler partes de
    /// uma chave cujo **nome** vem de uma prop — a indireção `{{value}}` que o
    /// interpolador não tem (o mesmo limite que obriga o `tabbar` a receber
    /// `value` e `active` em par). Em Rust, no `render_node`, partir a string é
    /// trivial.
    ///
    /// # Onde mora a seção selecionada
    ///
    /// Numa chave **global** do motor (`__timeedit`), com o valor
    /// `"chave:<seção>"`. Global não é atalho: só uma seção da tela inteira
    /// pode estar selecionada por vez — é o que "foco" significa —, e guardar a
    /// identidade da instância junto (`inicio:h`) é o que mantém duas
    /// instâncias independentes.
    DateTimeEdit {
        /// Nome da chave de contexto com o valor.
        value_var: String,
        /// Mostra as seções de data (ano, mês, dia).
        date: bool,
        /// Mostra as seções de hora (hora, minuto).
        time: bool,
        /// Acrescenta a seção de segundos ao tempo.
        seconds: bool,
        /// Exibe a data como `DD/MM/YYYY` em vez de `YYYY-MM-DD`. **Só a
        /// exibição** — a chave continua ISO.
        day_first: bool,
        /// Ação disparada a cada alteração, com o valor novo. Vazio = o widget
        /// **grava a chave sozinho**.
        ///
        /// Os dois modos são o mesmo contrato que o `TextInput` sempre teve,
        /// com um default conveniente: sem `onChange` ninguém precisa escrever
        /// código para o campo funcionar; com `onChange`, quem grava é o
        /// handler — que é o que permite validar um intervalo, recusar um valor
        /// ou derivar outra chave antes de aceitar.
        on_change: String,
        /// `calendarPopup="true"` (`QDateTimeEdit::setCalendarPopup`): põe um
        /// botão 📅 ao lado das setas que abre a **grade de mês ancorada ao
        /// campo**.
        ///
        /// É o último buraco do foco declarado do projeto: a linha do
        /// `QDateEdit` está ✅ desde a 0.68 carregando um "falta a variante
        /// `calendarPopup`" desde então, porque ela é uma **composição** — o
        /// campo por seções (0.68) mais a grade (0.84) mais o overlay ancorado
        /// (Onda 5). Os três lados já existiam; isto é a solda.
        ///
        /// O aberto/fechado mora numa chave do motor derivada da chave editada
        /// (`__dtpop_<chave>`), pelo mesmo motivo do `__cal_<chave>`: dois
        /// campos na mesma tela abrem e fecham sem se ver. O app não configura
        /// nada.
        popup: bool,
        /// Repassados à grade do popup — inertes sem `calendarPopup`. Mesmos
        /// papéis que em [`NodeType::Calendar`]: `today` é **prop, não
        /// relógio** (`date.today()` é uma linha de Luau), e `min`/`max`
        /// deixam os dias fora da faixa inertes.
        today: String,
        min: String,
        max: String,
    },
    /// `QCalendarWidget`: a **grade** de um mês, com navegação e drill-up —
    /// e, pelas mesmas quatro linhas de render, o seletor de mês/ano e o de
    /// intervalo.
    ///
    /// Três tags, uma primitiva só, exatamente como `dateedit`/`timeedit`
    /// são um `DateTimeEdit` só:
    ///
    /// | tag | o que grava | chave |
    /// |---|---|---|
    /// | `calendar` | um dia | `YYYY-MM-DD` |
    /// | `monthyearpicker` | um mês | `YYYY-MM` |
    /// | `daterangepicker` | duas datas, em **duas chaves** | `start` e `end` |
    ///
    /// # Por que primitiva, e não builtin
    ///
    /// Mesma resposta do `DateTimeEdit`, e é a quarta vez que ela aparece: a
    /// grade precisa saber em que dia da semana o mês começa, quantos dias ele
    /// tem e quais células são do mês vizinho — dados que **o template não
    /// consegue derivar** de uma chave cujo *nome* vem de uma prop. Em Rust, a
    /// grade é um `for`; é por isso que o `Grid` (`QGridLayout`) nunca foi
    /// pré-requisito deste widget, ao contrário do que o `PLANO_WIDGETS.md`
    /// afirmou por três revisões.
    ///
    /// # Onde mora o mês visível
    ///
    /// Numa chave do motor derivada da chave editada (`__cal_<chave>`), no
    /// formato `YYYY-MM|nível` — o nível é a escada de drill-up do Qt (`d`
    /// dia, `M` mês, `y` ano). O app não configura nada; quem quiser dirigir o
    /// mês de fora passa `month="chave"` e escreve nela.
    ///
    /// Ao contrário do `__timeedit`, esta chave **não** é global: duas grades
    /// na mesma tela navegam meses diferentes ao mesmo tempo, e é isso que a
    /// diferencia de foco (do qual só existe um). O que é global é o **hover**
    /// do intervalo (`__cal_hover`) — aí sim, só uma célula da tela inteira
    /// está sob o cursor por vez.
    Calendar {
        /// Nome da chave com o dia (ou, em `range`, com o **início**).
        value_var: String,
        /// Nome da chave com o **fim** do intervalo. Só em `range`.
        end_var: String,
        /// Nome da chave que dirige o mês visível. Vazio = o motor usa a dele
        /// (`__cal_<value_var>`).
        month_var: String,
        /// A data de hoje (`YYYY-MM-DD`), para o realce. **Prop, não relógio**:
        /// o motor não lê o hora do sistema em lugar nenhum, e `date.today()` é
        /// uma linha de Luau. Vazia = nenhum dia fica destacado.
        today: String,
        /// Limites da faixa (ISO). Dias fora saem inertes.
        min: String,
        max: String,
        /// O que um clique **grava**: `d` (dia), `M` (mês), `y` (ano). É o piso
        /// da escada de drill-up, não o nível visível.
        mode: char,
        /// Semana começando na segunda em vez de no domingo.
        monday_first: bool,
        /// Quantas grades desenhar lado a lado. Default 1.
        months: u8,
        /// Modo intervalo: grava `value_var` e `end_var`.
        range: bool,
        /// Rótulos dos meses, separados por espaço (12). Vazio = pt-BR.
        month_names: String,
        /// Iniciais dos dias da semana, **sempre a partir de domingo** (7).
        /// Vazio = pt-BR. `monday_first` gira a lista sozinho.
        day_names: String,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega, com
        /// o mesmo contrato do `datetimeedit` e do `TextInput`. Em `range`,
        /// o valor entregue é `"início fim"` (o fim pode vir vazio).
        on_change: String,
    },
    /// A paginação de uma lista longa: `« ‹ 1 … 4 [5] 6 … 20 › »`.
    ///
    /// **Reclassificada de builtin para primitiva na 0.85**, e vale registrar
    /// por quê: a janela de números é *repetição dirigida por um número*, não
    /// por uma coleção. O `for-each` do motor lê uma chave de contexto com um
    /// array; aqui o array não existe em lugar nenhum — ele é **derivado** da
    /// página atual e do total, e derivar é justamente o que um template não
    /// faz. É o mesmo sinal que o `PRIMITIVAS.md` já registrava: *um builtin
    /// que só funcionaria se o interpolador tivesse mais uma capacidade é,
    /// quase sempre, uma primitiva mal classificada.*
    ///
    /// A alternativa seria o app calcular a janela em Luau e passá-la por
    /// `items=` — que é exatamente o trabalho que este widget existe para
    /// poupar.
    ///
    /// # A convenção da chave é a do `SpinBox`
    ///
    /// `value` é o **nome** da chave com a página atual; o widget a escreve
    /// sozinho, saturando em `[1, total]`. Com `onChange`, ele só avisa.
    Pagination {
        /// Nome da chave com a página atual (base 1).
        value_var: String,
        /// Total de páginas, **como escrito no markup** — é uma `String` porque
        /// ele quase sempre vem do dado (`total="{total_paginas}"`), e um campo
        /// já convertido no parse não teria como interpolar. A conversão
        /// acontece no render.
        ///
        /// Zero ou um esconde o widget inteiro: uma paginação de uma página é
        /// ruído, não informação.
        total: String,
        /// Quantos números aparecem em volta do atual. Default 5.
        window: usize,
        /// Mostra `«` / `»` (primeira/última) além de `‹` / `›`.
        ends: bool,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega.
        on_change: String,
        /// `pageindicator`: os pontinhos em vez dos números — o `QML
        /// PageIndicator`, que é **a mesma primitiva** vista de outro jeito.
        ///
        /// Ele saiu de carona no `swipeview` da Onda 9, e o catálogo já
        /// previa isso: "o irmão visual do `Pagination`, mesma chave". A
        /// diferença de código é uma `bool` — o resto (a janela, as pontas
        /// inertes, a aritmética de saturar) já estava escrito desde a Onda 4.
        ///
        /// Ele também **conta do zero**, e não do um: o `pagination` numera
        /// páginas para gente ler, o `pageindicator` marca o índice de um
        /// `swipeview`, que é o `currentIndex` do QML.
        dots: bool,
    },
    /// A navegação de um `wizard`: o cabeçalho de passo e a fileira de
    /// botões. Ver [`crate::wizard`] para o porquê de ela ser primitiva
    /// enquanto o `wizard` que a usa é builtin.
    ///
    /// Todos os campos são texto **como escrito no markup**, pelo mesmo motivo
    /// do `total` da [`NodeType::Pagination`]: quase todos vêm do dado
    /// (`valid="{pode_avancar}"`), e um campo já convertido no parse não teria
    /// como interpolar.
    WizardNav {
        /// Nome da chave que guarda o passo atual (o id, não o índice).
        value_var: String,
        /// Os ids dos passos, separados por vírgula — a ordem é esta lista.
        steps: String,
        /// Os títulos, na mesma ordem. Faltando, o passo mostra o próprio id.
        titles: String,
        /// O `QWizardPage::isComplete()`: enquanto falso, não avança. Vazio =
        /// sempre válido.
        valid: String,
        /// Ação do botão do último passo.
        on_finish: String,
        /// Ação do Cancelar. Vazia = sem botão Cancelar.
        on_cancel: String,
        back_label: String,
        next_label: String,
        finish_label: String,
        cancel_label: String,
        /// Mostra o cabeçalho "Passo 2 de 3 — Pagamento". `false` deixa só a
        /// fileira de botões, para quem quer desenhar o próprio cabeçalho.
        show_header: bool,
    },
    /// A roda de cor do `colorwheel` (Onda 8): o anel de matiz mais o
    /// quadrado de saturação × valor. Ver [`crate::color_picker`].
    ///
    /// Escreve `#rrggbb` na chave nomeada, como o `dial` escreve um número —
    /// e é por isso que o `ColorDialog` que a usa não exige estado por
    /// instância, ao contrário do que o catálogo dizia.
    ColorWheel {
        /// Nome da chave que guarda a cor, em `#rrggbb`.
        value_var: String,
        /// Lado do quadrado que contém a roda, em pixels. Default 220.
        size: f32,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega.
        on_change: String,
        /// Mostra sem responder ao gesto.
        readonly: bool,
    },
    /// A nota por estrelas: N alvos numa linha, com pré-visualização no hover.
    ///
    /// **Também reclassificada de builtin para primitiva na 0.85**, e por dois
    /// motivos independentes — o que é o mais interessante deles:
    ///
    /// 1. a mesma repetição dirigida por número da [`NodeType::Pagination`]
    ///    (`max="5"` são cinco alvos que não vêm de coleção nenhuma);
    /// 2. o **hover**, que o markup não expõe: o motor tem `on_press`,
    ///    `on_double_click`, `cursor` e `tooltip` num nó qualquer, mas não um
    ///    `on_enter`. E a pré-visualização ao passar o mouse é metade do que
    ///    um `Rating` faz.
    ///
    /// O hover mora numa chave **global** (`__rating`), como o do
    /// `daterangepicker` e pelo mesmo motivo: só uma estrela da tela inteira
    /// está sob o cursor por vez. A identidade da instância viaja no valor.
    Rating {
        /// Nome da chave com a nota.
        value_var: String,
        /// Quantos alvos desenhar, como escrito no markup. `String` pelo mesmo
        /// motivo do `total` da [`NodeType::Pagination`]: `max="{estrelas}"`
        /// precisa interpolar. Default 5, e preso em `[1, 20]` no render.
        max: String,
        /// Glifos cheio/vazio. Default `★`/`☆`.
        filled: String,
        empty: String,
        /// Corpo do glifo. Default 20.
        size: f32,
        /// Cor do glifo cheio. Vazia = a primária do tema.
        color: String,
        /// Só leitura: desenha a nota e não aceita clique nem hover. É o
        /// `Rating` de uma **lista** de avaliações, que é onde ele mais
        /// aparece.
        readonly: bool,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega.
        on_change: String,
    },
    /// `QLineEdit` com `setInputMask`: guarda o valor **cru** na chave e exibe
    /// mascarado.
    ///
    /// A quarta aplicação da lição do `DateEdit`, e a mais direta: a máscara é
    /// função pura da string, aplicada no `on_input`. O que impedia isso de ser
    /// um builtin era ler o valor de uma chave cujo *nome* vem de uma prop — a
    /// indireção `{{value}}` que o interpolador não tem. Em Rust, mascarar é
    /// uma passada por dois iteradores.
    ///
    /// # Cru na chave, mascarado na tela
    ///
    /// A mesma separação valor/`displayFormat` do `dateedit`, e pelo mesmo
    /// motivo: `"12345678901"` é o que um backend espera e o que compara sem
    /// surpresa; `"123.456.789-01"` é o que uma pessoa lê.
    ///
    /// # A gramática da máscara
    ///
    /// | símbolo | aceita |
    /// |---|---|
    /// | `#` | dígito |
    /// | `A` | letra |
    /// | `*` | letra ou dígito |
    ///
    /// Qualquer outro caractere é **literal** e aparece sozinho na hora certa.
    /// Os presets (`cpf`, `cnpj`, `phone`, `cep`, `placa`, `date`, `card`) são
    /// só nomes para máscaras escritas nessa gramática.
    ///
    /// # Limite conhecido: apagar um separador do **meio**
    ///
    /// No fim da string — que é onde se digita — apagar funciona sempre, porque
    /// a máscara nunca deixa um separador pendurado (`"123"`, não `"123."`).
    /// Apagar o `.` do meio de `"123.456"`, porém, não muda o valor cru, e a
    /// remascaração devolve a tela ao estado anterior: a tecla parece não fazer
    /// nada, e a seguinte remove o dígito.
    ///
    /// Consertar isso exigiria a **posição do cursor**, que o `on_input` do
    /// `iced` não entrega. A alternativa — comer o último caractere do cru — é
    /// destrutiva num lugar onde a pessoa não está olhando; ver a nota acima de
    /// `extrai_cru` em `src/widget.rs`.
    MaskedInput {
        /// Nome da chave com o valor **cru**.
        value_var: String,
        /// A máscara já resolvida (um preset vira a máscara dele no parse).
        mask: String,
        placeholder: String,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega,
        /// **com o valor cru** — nunca com o mascarado.
        on_change: String,
    },
    /// `popover` / `popup`: um painel que **flutua sobre a tela**, ancorado
    /// a um gatilho (ou centrado na janela). O habilitador B da Onda 5 virado
    /// tag — ver [`crate::anchored`], que é onde mora a mecânica.
    ///
    /// ```gv
    /// popover(:value = menu_usuario, placement = bottom, align = end) {
    ///   button(slot = anchor, text = "Antônio ▾")
    ///   column(class = painel) {
    ///     button(text = Perfil, on_click = perfil)
    ///     button(text = Sair, on_click = sair)
    ///   }
    /// }
    /// /* a MESMA primitiva sem âncora: centrada na janela, e sem a
    ///      modalidade de um `dialog` */
    /// popup(value = atalhos) {
    ///   column("…", class = painel)
    /// }
    /// ```
    ///
    /// # Como os filhos se dividem
    ///
    /// Pelo atributo `slot`, que desde a Onda 5 atravessa a avaliação quando o
    /// pai é uma **primitiva** (numa fronteira de componente ele continua sendo
    /// consumido pela partição — ver `eval.rs`):
    ///
    /// - `slot="anchor"` (ou `gatilho`, `trigger`) → o **gatilho**, que fica no
    ///   fluxo normal e é o que ancora o painel;
    /// - todo o resto → o **painel**, que só existe quando a chave está ligada.
    ///
    /// Sem nenhum filho marcado, o **primeiro** é o gatilho e os demais são o
    /// painel — a forma curta, que é a que um `popup` centrado usa (ele não
    /// precisa de gatilho nenhum, e aí o motor põe um `space` de tamanho
    /// zero no lugar).
    ///
    /// # Quem abre e quem fecha é o widget
    ///
    /// **Sem uma linha de app**, que é o contrato de toda primitiva desta
    /// biblioteca: pressionar o gatilho abre, clicar fora fecha, Esc fecha, e
    /// pressionar o gatilho com o painel aberto fecha (o clique de fora é
    /// consumido pelo overlay antes de chegar de volta ao gatilho).
    ///
    /// Abrir **não** consome o evento — o `button` que serve de gatilho
    /// continua disparando o `on_click` dele. `trigger="none"` desliga a
    /// abertura automática, para o caso em que quem manda é o app (um popup
    /// que abre por um item de menu, um wizard).
    ///
    /// # Por que primitiva, e não builtin
    ///
    /// Pelo terceiro sinal do `PRIMITIVAS.md`: não falta markup, falta uma
    /// **camada**. Um painel que sai do fluxo, mede a si mesmo contra a janela
    /// e vira para cima quando o rodapé corta não é composição de nós — é um
    /// `iced::advanced::Overlay`. E, como toda primitiva desta biblioteca, ela
    /// lê a chave direto do contexto, o que a livra da indireção `{{value}}`
    /// que obriga `accordionitem` a receber `value` e `open` em par.
    Popover {
        /// Nome da chave que diz se o painel está aberto (o padrão do
        /// `SpinBox`: `value` é sempre o NOME, nunca o valor).
        value_var: String,
        /// De que lado do gatilho ele abre. `popup` força `center`.
        placement: crate::anchored::Placement,
        /// Alinhamento no eixo transversal.
        align: crate::anchored::Align,
        /// Folga entre gatilho e painel, em pixels. Default 4.
        offset: f32,
        /// Largura do painel: natural, a do gatilho (`anchor`) ou um número.
        largura: crate::anchored::Largura,
        /// Clique fora e Esc fecham. Default `true`; `false` deixa o
        /// fechamento inteiramente com o app.
        dismiss: bool,
        /// Pressionar o gatilho abre. Default `true`; `trigger="none"` desliga.
        trigger: bool,
        /// Vazio = o motor **zera a chave sozinho** ao fechar; preenchido =
        /// delega, com o mesmo contrato do `textinput`. O valor entregue é
        /// sempre a string vazia — quem fecha não escolhe nada.
        on_close: String,
    },
    /// `autocomplete` / `completer` (`QCompleter`): o campo que **filtra
    /// enquanto se digita** e oferece a lista num painel ancorado.
    ///
    /// ```gv
    /// autocomplete(:value = cidade, :items = cidades, placeholder = "Cidade…")
    /// ```
    ///
    /// # As três chaves
    ///
    /// | chave | quem escreve | o quê |
    /// |---|---|---|
    /// | `value_var` | o widget, a cada tecla | o texto digitado |
    /// | `items_var` | o **app** | o array JSON de candidatos |
    /// | `__ac_<value_var>` | o motor | o índice realçado, `-1` = painel fechado |
    ///
    /// A terceira é a que faz o widget existir: o realce sobe e desce com ▲▼
    /// **e** com o mouse, e um índice por instância é o que permite duas
    /// buscas na mesma tela. Ao contrário do `__timeedit` (que é global porque
    /// só um campo tem foco), aqui a chave é derivada da chave editada, como o
    /// `__cal_<chave>` do `calendar`.
    ///
    /// # A filtragem é do widget, não do app
    ///
    /// É a razão de ser dele. `items` é a lista **inteira**; quem recorta é o
    /// `render`, por `contains` sem acento e sem caixa. Um app que precise
    /// filtrar no servidor passa `filter="false"` e reescreve `items` no
    /// `onChange` — o widget então só desenha o que recebeu.
    ///
    /// # Por que primitiva
    ///
    /// Duas razões, e nenhuma delas é o desenho: a lista sai de um **overlay**
    /// (a mesma camada do `popover`), e ▲▼/Enter/Esc precisam ganhar do
    /// `text_input` focado — o que só quem está na camada de cima consegue.
    Autocomplete {
        /// Nome da chave com o texto digitado.
        value_var: String,
        /// Nome da chave com o array JSON de candidatos. Cada item pode ser uma
        /// string ou um objeto `{id, label, sub}` — a mesma convenção do
        /// `listview` e do `select`.
        items_var: String,
        placeholder: String,
        /// Quantos caracteres antes de o painel abrir. Default 1; `0` abre a
        /// lista inteira ao focar.
        min_chars: usize,
        /// Teto de sugestões desenhadas. Default 8 — um painel de sugestões que
        /// precisa de rolagem já perdeu a briga para uma lista de verdade.
        max_items: usize,
        /// O widget recorta `items` pelo texto digitado. `false` = ele desenha
        /// o que recebeu, e quem filtra é o app (busca no servidor).
        filter: bool,
        /// Ação disparada a cada tecla, com o texto novo. Vazia = o widget só
        /// grava a chave.
        on_change: String,
        /// Ação disparada ao **aceitar** uma sugestão, com o `id` dela. Vazia =
        /// o widget grava o rótulo escolhido em `value_var` e fecha.
        on_select: String,
    },
    /// `grid` (`QGridLayout`): a grade com **colunas medidas** — o item 1 da
    /// Onda 6, e o mais simples que exercita a medição de [`crate::grid`].
    ///
    /// ```gv
    /// grid(columns = 3, spacing = 8, row_spacing = 6) {
    ///   text("Nome")
    ///   text("Estado")
    ///   text("Uso")
    ///   text("api")
    ///   text("no ar")
    ///   text("41%")
    /// }
    /// ```
    ///
    /// # Por que primitiva
    ///
    /// Pela regra que a Onda 4 nomeou — *repetição dirigida por um número, não
    /// por uma coleção* —, que já a previa por escrito: `columns="3"` não é
    /// coleção nenhuma. E por uma segunda razão, mais forte: a largura de uma
    /// coluna é o **máximo das células dela**, e uma `Row` de `Column`s não
    /// consegue saber isso (cada coluna mede só os próprios filhos). A medição
    /// bidimensional é um `iced::advanced::Widget`, não composição de nós.
    ///
    /// # `columns` aceita duas formas
    ///
    /// Um número (`"3"`, três colunas medidas) ou uma trilha por palavra
    /// (`"140 fill 80"`). Ver [`crate::grid::Trilha`].
    Grid {
        /// A especificação das colunas, **crua** — interpola, então
        /// `columns="{trilhas}"` funciona.
        columns: String,
        /// Vão vertical entre linhas. Sem ele, o `spacing` do nó vale para os
        /// dois eixos.
        row_spacing: Option<f32>,
    },
    /// `flow` / `wrap`: a fileira que **quebra linha** quando não cabe —
    /// o campo de tags, a nuvem de chips, a galeria de cartões.
    ///
    /// # A correção de rota da Onda 6
    ///
    /// O plano listava este item como "a mesma medição num eixo só", saindo do
    /// mesmo mecanismo do `grid`. **O `iced` já tinha**: `Row::wrap()`
    /// quebra linha exatamente assim, com alinhamento por linha e vão vertical
    /// próprio. Então este nó não passa por [`crate::grid`] — é um `Row`
    /// embrulhado, e a Onda 6 ficou um item mais barata do que o catálogo
    /// dizia.
    ///
    /// É a sexta vez que este documento descobre que algo catalogado como caro
    /// já existia, e a primeira em que quem já tinha era o `iced`, não o motor.
    ///
    /// Com `virtualize` (a altura do item) e `item_width`, só os itens visíveis são
    /// montados, e quem desenha é o `crate::fluxo`.
    Flow {
        /// Vão vertical entre as linhas quebradas. Sem ele, o `spacing` do nó.
        row_spacing: Option<f32>,
        /// A largura de cada item, para o `virtualize`.
        item_width: Option<f32>,
    },
    /// `tableview` (`QTableView`) e `tableheader` (`QHeaderView`): a tabela
    /// com cabeçalho, ordenação, seleção e colunas redimensionáveis.
    ///
    /// ```gv
    /// tableview(:items = linhas, :columns = colunas, :value = escolhida, :sort = ordem, :widths = larguras, height = 320)
    /// ```
    ///
    /// # As chaves, e de quem é cada uma
    ///
    /// | chave | quem escreve | o quê |
    /// |---|---|---|
    /// | `items_var` | o **app** | o array JSON das linhas |
    /// | `columns_var` | o **app** | o array JSON das colunas: `{key, label, width, align}` |
    /// | `value_var` | o widget | a linha escolhida (o `id` dela); um conjunto em `mode="multi"` |
    /// | `sort_var` | o widget | `"coluna asc"` / `"coluna desc"` |
    /// | `widths_var` | o widget | as larguras arrastadas, no formato de `columns` |
    /// | `__colgrip` | o motor | o arrasto em curso — um por app, como o `__drag_key` |
    ///
    /// A ligação a coleção que o §3 catalogava como "caro, e o maior
    /// investimento restante" **já existia**: `items="chave"` é a mesma
    /// convenção do `menu(items)`, do `tabbar(items)` e de todo `for-each` do
    /// motor. O que faltava era a medição — e ela está em [`crate::grid`].
    ///
    /// # Ordenar e selecionar são o padrão do `SpinBox`
    ///
    /// Coluna e direção numa chave nomeada, linha escolhida noutra, o widget
    /// escrevendo as duas sozinho. A comparação é numérica quando os dois lados
    /// parseiam como número e textual (sem caixa, sem acento) quando não — o
    /// que evita `"10"` vir antes de `"9"` numa coluna de contagem.
    ///
    /// # Redimensionar arrasta contra uma chave global
    ///
    /// Só uma coluna do app inteiro está sendo arrastada por vez, então o
    /// estado do arrasto é global (`__colgrip`) e carrega a identidade junto —
    /// a mesma família do `__timeedit` e do `__cal_hover`. Enquanto ele existe,
    /// e **só** enquanto, o motor passa a escutar o movimento do mouse (ver
    /// `GlacierUI::precisa_do_cursor`): um listener sempre ligado custaria uma
    /// centena de quadros por segundo por nada.
    ///
    /// Sem `widths`, o cabeçalho não tem alças e as colunas ficam como o
    /// `columns` as declarou.
    TableView {
        /// Nome da chave com o array JSON das linhas.
        items_var: String,
        /// Nome da chave com o array JSON das colunas — ou, quando não houver
        /// chave com esse nome, a própria especificação de trilhas
        /// (`columns="140 fill 80"`), caso em que os rótulos saem das chaves das
        /// linhas.
        columns_var: String,
        /// Nome da chave com a linha escolhida. Vazio = tabela sem seleção.
        value_var: String,
        /// Seleção múltipla: `value_var` guarda um conjunto nomeado, e o
        /// destaque testa pertencimento — o mesmo mecanismo do `listview`.
        multi: bool,
        /// Nome da chave com a ordenação. Vazio = tabela não ordenável.
        sort_var: String,
        /// Nome da chave com as larguras arrastadas. Vazio = colunas fixas.
        widths_var: String,
        /// `true` = só o cabeçalho (`tableheader`), para quem monta o corpo à
        /// mão. É a mesma primitiva, pelo padrão `dateedit`/`timeedit`.
        header_only: bool,
        /// Altura declarada de uma linha, para `virtualize`. `0` = sem
        /// virtualização (o default; ver `PRIMITIVAS.md` para quando ela vale).
        row_height: f32,
        /// Vazio = o widget grava as chaves sozinho; preenchido = delega.
        on_select: String,
        on_sort: String,
        /// O nome da linha dentro de um `tablecolumn` com corpo: `@row.nome`.
        /// Default `row`. Ver [`NodeType::TableColumn`].
        row_var: String,
        /// O campo que identifica a linha para a seleção (`value`/`onSelect`).
        /// Vazio = o `id` da linha, ou a primeira coluna.
        row_key: String,
        /// Classe `.gss` da faixa do cabeçalho: `background`, `border-radius`,
        /// `padding` e o texto (`color`, `size`, `bold`) dos rótulos.
        header_class: String,
        /// Classe `.gss` de cada linha do corpo: `background` (e `:hover`),
        /// `padding`, o texto das células sem corpo e — `border-color` /
        /// `border-width` — o fio entre uma linha e a próxima.
        row_class: String,
        /// As duas classes acima já resolvidas contra as folhas, preenchido
        /// pelo eval. `None` = nenhuma das duas foi dada: a aparência de sempre.
        look: Option<Box<TableLook>>,
    },
    /// `tablecolumn`: uma coluna de `tableview` declarada no markup, em vez
    /// de no array JSON do `columns`.
    ///
    /// ```text
    /// tableview(:items = containers, var = c, header_class = thead, row_class = trow) {
    ///   tablecolumn(key = name, label = NOME, class = col_nome) {
    ///     text(class = td_key, content = "@c.name")
    ///   }
    ///   tablecolumn(key = image, label = IMAGEM, width = fill)
    ///   tablecolumn(label = "AÇÃO", width = 120) {
    ///     button(on_click = remover:@c.id, text = Remover)
    ///   }
    /// }
    /// ```
    ///
    /// O **corpo** é o modelo da célula, avaliado uma vez por linha com a linha
    /// em `@<var>.campo` — qualquer nó serve: badge, botão, componente. Sem
    /// corpo, a célula é o texto do campo `key`, como numa coluna do JSON.
    ///
    /// `width` (inline ou pela `class`, inclusive em `@media`) é a trilha da
    /// coluna: um número fixa, `fill` reparte a sobra, ausente mede o
    /// conteúdo. `hidden: true` (idem) tira a coluna inteira — cabeçalho e
    /// células. Uma coluna sem `key` (nem `sort_key`) não ordena.
    ///
    /// Os filhos do `tableview` que **não** são `tablecolumn` são o que
    /// aparece sob o cabeçalho quando não há linha nenhuma — "carregando",
    /// "nenhum item" —, avaliados no contexto da tela.
    TableColumn {
        /// O campo da linha: o texto da célula sem corpo e o que `sort` ordena.
        key: String,
        /// O rótulo no cabeçalho. Vazio = o próprio `key`.
        label: String,
        /// `left` (default), `center` ou `right`.
        align: String,
        /// O campo que o clique no cabeçalho ordena, quando não é o `key` —
        /// uma coluna que mostra `"1.2 GB"` ordena por `size_bytes`. Vazio =
        /// o próprio `key`.
        sort_key: String,
    },
    /// `treeview` (`QTreeView`): a árvore com nós que abrem e fecham.
    ///
    /// ```gv
    /// treeview(:items = arvore, :value = no, :open = abertos)
    /// ```
    ///
    /// # Ele nunca esteve bloqueado por estado por instância
    ///
    /// O §3 o colocava atrás do "estado por instância" — o habilitador que este
    /// documento chamou por três revisões de "o desbloqueio de maior
    /// alavancagem". Não era: o conjunto de nós abertos é um **conjunto
    /// nomeado** (`abertos="raiz,raiz/src"`), exatamente como as seções de um
    /// `accordion`, e o `contains` que o destrancou saiu na 0.84.
    ///
    /// É a décima linha que este projeto encontra marcada como bloqueada sem
    /// estar.
    ///
    /// # A identidade de um nó é o caminho
    ///
    /// `raiz/src/main.rs`, montado a partir do `id` de cada nível. Um `id`
    /// repetido em ramos diferentes não colide, e o conjunto de abertos é
    /// legível a olho — o que importa quando quem o semeia é um script.
    TreeView {
        /// Nome da chave com o array JSON aninhado (`{id, label, items}`).
        items_var: String,
        /// Nome da chave com o nó escolhido (o caminho dele).
        value_var: String,
        /// Nome da chave com o **conjunto** de caminhos abertos.
        open_var: String,
        /// Recuo por nível, em pixels. Default 16.
        indent: f32,
        /// Vazio = o widget grava sozinho; preenchido = delega (o caminho).
        on_select: String,
    },
    /// `columnview` (`QColumnView`): a navegação Miller — uma lista por
    /// nível, como o Finder do macOS.
    ///
    /// ```gv
    /// columnview(:items = arvore, :value = caminho, column_width = 200)
    /// ```
    ///
    /// Quase de graça depois do [`NodeType::TreeView`]: a mesma coleção
    /// aninhada, o mesmo caminho como identidade — o que muda é o desenho, que
    /// põe os níveis lado a lado em vez de recuados.
    ColumnView {
        items_var: String,
        value_var: String,
        /// Largura de cada coluna, em pixels. Default 180.
        column_width: f32,
        on_select: String,
    },
    // ── Onda 7 — o que o `canvas` destravou ─────────────────────────────────
    //
    // As sete tags desenhadas: três medidores (`crate::gauges`) e quatro
    // gráficos (`crate::charts`), todos sobre a caixa de ferramentas de
    // `crate::canvas`. Nenhuma delas expõe o `canvas` ao markup — ver o
    // cabeçalho daquele módulo para o porquê.
    /// `QDial`: o **knob rotativo**. Arrasta, clica no arco ou rola a roda; o
    /// valor vai para a chave que o markup nomeia.
    ///
    /// ```gv
    /// dial(:value = volume, min = 0, max = 11, step = 1, notches = 11, showValue = true)
    /// ```
    ///
    /// # Não é `●`
    ///
    /// O catálogo o marcava como "exige estado por instância". Não exige: o
    /// valor mora em `value_var`, como no `slider`, e o único estado interno
    /// — se a alça está presa agora — vive no `canvas::Program::State`, que o
    /// `iced` dá por widget. É a terceira reclassificação desse tipo (depois do
    /// `Spinner` na 0.66 e do `Rating` na 0.85), e a lição já é regra: o que
    /// parece estado por instância quase sempre é o **valor**, e o valor cabe
    /// numa chave.
    ///
    /// `on_release` existe pelo mesmo motivo do `slider`: quem dispara rede
    /// ou disco não quer fazê-lo uma vez por pixel arrastado.
    Dial {
        /// Nome da chave com o valor. **Obrigatória** aqui: sem ela o widget
        /// não tem onde gravar o que a pessoa girou.
        value_var: String,
        min: f32,
        max: f32,
        /// `0` = contínuo.
        step: f32,
        /// Diâmetro em pixels. Default 96.
        size: f32,
        /// Quantos traços de escala desenhar em volta. `0` = nenhum.
        notches: usize,
        /// Vazia = a primária do tema.
        color: String,
        /// Escrever o valor no miolo do knob.
        show_value: bool,
        decimals: usize,
        readonly: bool,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega.
        on_change: String,
        /// Ação disparada só ao SOLTAR. Vazia = não usa.
        on_release: String,
    },
    /// O medidor de arco do QML (`Gauge`): um valor num setor circular, com
    /// faixas coloridas opcionais, agulha e o número no meio.
    ///
    /// ```gv
    /// gauge(:value = cpu, max = 100, unit = "%", label = CPU, bands = "[{\"to\":60,\"color\":\"#A6E3A1\"},{\"to\":85,\"color\":\"#F9E2AF\"},{\"to\":100,\"color\":\"#F38BA8\"}]")
    /// ```
    ///
    /// Apresentacional: não escreve nada, não recebe clique. Por isso `value`
    /// aceita **também** um número escrito à mão — é o que faz uma tela de
    /// exemplo não precisar de uma chave por medidor.
    Gauge {
        value_var: String,
        min: f32,
        max: f32,
        /// Lado do quadrado em pixels. Default 132.
        size: f32,
        /// Espessura do anel. Default 14.
        thickness: f32,
        /// Onde o arco começa e quanto varre, em graus (0° = 3 horas, horário).
        /// Defaults 135°/270°, os do `QDial`.
        start: f32,
        sweep: f32,
        color: String,
        /// Faixas coloridas: nome de chave **ou** JSON escrito no atributo.
        bands: String,
        needle: bool,
        show_value: bool,
        decimals: usize,
        /// Sufixo colado no número (`%`, `°C`).
        unit: String,
        /// Legenda curta abaixo do número.
        label: String,
    },
    /// `QLCDNumber`: dígitos de **sete segmentos**.
    ///
    /// ```gv
    /// lcdnumber(:value = relogio, digits = 5, size = 44)
    /// ```
    ///
    /// O valor é lido como **texto**, e só vira número formatado quando parseia
    /// como tal — é o que deixa um `12:34` de relógio passar inteiro. `.`, `,`
    /// e `:` ocupam menos que um dígito, como num mostrador de verdade.
    LcdNumber {
        value_var: String,
        /// Quantos dígitos reservar (o `setDigitCount`). `0` = o que vier.
        digits: usize,
        /// Altura de um dígito, em pixels. Default 44.
        size: f32,
        color: String,
        decimals: usize,
        /// Preencher à esquerda com `0` em vez de espaço.
        pad_zeros: bool,
        /// Desenhar os segmentos apagados num tom fraco, como num display real.
        ghost: bool,
    },
    /// `linechart` e `sparkline`: a mesma linha, com e sem moldura.
    ///
    /// ```gv
    /// linechart(:items = vendas, min = 0, area = true, points = true)
    /// sparkline(items = latencia, width = 140, height = 30)
    /// ```
    ///
    /// `items` é a convenção de sempre — o nome de uma chave com um array JSON
    /// —, e aceita `[1, 2, 3]` ou `[{"label":"Jan","value":12}]`. Ver
    /// [`crate::canvas::Serie`].
    ///
    /// `min`/`max` são `String` porque vazio significa **automático**, e porque
    /// precisam interpolar (`max="{teto}"`). Fixá-los importa: dois gráficos
    /// lado a lado com escalas automáticas diferentes é a forma clássica de
    /// mentir com um painel sem querer.
    LineChart {
        items_var: String,
        /// `series="chave"` — várias linhas no mesmo eixo (habilitador C da
        /// Onda 11). Um array de `{name, points, color?}`; ver
        /// [`crate::charts::SerieNomeada`]. Quando presente, vence `items_var`.
        series_var: String,
        min: String,
        max: String,
        color: String,
        /// Preencher a área sob a linha.
        area: bool,
        /// Marcar cada ponto com um círculo (só até 40 pontos).
        points: bool,
        /// `sparkline` é esta tag com `axes="false"`.
        axes: bool,
        grid: bool,
        thickness: f32,
    },
    /// `barchart`: barras verticais, uma por ponto da série.
    ///
    /// A base é sempre o **zero** quando `min` não é declarado — um gráfico de
    /// barras que começa em 40 exagera a diferença entre 41 e 42, e é o erro de
    /// leitura mais comum que um painel produz.
    BarChart {
        items_var: String,
        min: String,
        max: String,
        color: String,
        /// Uma cor por barra, ciclando a paleta do tema. É o que separa
        /// "quanto por mês" (uma cor) de "quanto por categoria" (uma cada).
        colorful: bool,
        axes: bool,
        grid: bool,
    },
    /// `piechart`: setores, ou rosquinha quando `donut` é maior que zero.
    PieChart {
        items_var: String,
        /// Lado do quadrado em pixels. Default 180.
        size: f32,
        /// Buraco do meio como fração do raio: `0` pizza, `0.6` rosquinha.
        donut: f32,
        /// Escrever a porcentagem sobre cada fatia com espaço para ela.
        percentages: bool,
        /// Cores por fatia: chave, JSON de hex, ou lista separada por vírgula.
        /// Vazio = a paleta do tema.
        colors: String,
    },
    // ── Onda 13 — o desenho que o `.gv` escreve ─────────────────────────────
    //
    // A condicional da Onda 7, executada: o `canvas` não vira callback
    // imperativo, vira um **vocabulário de formas**. `canvas` é o pai; sob ele
    // `path`/`arc`/`circle`/`rect`/`line`/`polyline`/`polygon`/
    // `text`, cada um um [`NodeType::Shape`], cada um lido no render e virado
    // um `canvas::Path` pelo `src/shapes.rs`. Geometria (`cx`, `d`, `points`) é
    // dado e fica inline; traço/preenchimento é estilo e sai do `.gss`.
    /// A superfície de desenho declarativa. Filhos são [`NodeType::Shape`].
    Canvas,
    /// Uma forma dentro de um `canvas` — ver [`crate::shapes::FormaKind`].
    ///
    /// O `text` de um `canvas` **não** é um `Shape`: continua um
    /// [`NodeType::Text`] normal (interpolação, `size` da classe `.gss`), e é o
    /// `render_canvas` que o lê como forma de texto, pela posição em `x=`/`y=`
    /// (os atributos universais do `stack` da Onda 11).
    Shape {
        kind: crate::shapes::FormaKind,
        /// Atributos de geometria como strings cruas — o eval interpola cada
        /// valor (`cx="{x}"`, `d="{traçado}"`). Um `Vec` de pares, não campos
        /// nomeados: as sete formas não compartilham a mesma geometria.
        geo: Vec<(String, String)>,
    },
    // ── Onda 9 — o ponteiro preso ───────────────────────────────────────────
    //
    // Sete tags, e o que as junta não é a seção da tabela onde o catálogo as
    // pôs (botões, numéricas, containers, navegação, janela, overlays): é o
    // ponteiro apertado ao longo do tempo. As três primeiras arrastam sobre
    // FILHOS e por isso passam pelo `crate::grip`; as quatro seguintes desenham
    // o próprio arrasto num `canvas` e guardam o "estou arrastando" no
    // `Program::State` do iced, como o `dial` da Onda 7 já fazia.
    /// `QSplitter`: painéis lado a lado com uma alça arrastável entre cada par.
    ///
    /// ```gv
    /// splitter(:sizes = painel) {
    ///   column("…", class = lateral)
    ///   column("…", class = conteudo)
    /// }
    /// ```
    ///
    /// É a **mesma alça** do `tableheader` (Onda 6) aplicada a um container
    /// em vez de a um cabeçalho — mesma chave de trilhas, mesmo formato
    /// (`"240 fill"`), mesmo `crate::grip::Alvo::Trilha`. Nunca esteve
    /// bloqueado por estado por instância: o tamanho dos painéis é um valor que
    /// o app nomeia.
    Splitter {
        /// Nome da chave com as trilhas dos painéis, no formato do `columns` do
        /// `grid`. Vazia = os painéis repartem igual e nada é arrastável.
        sizes_var: String,
        /// Empilha na vertical (a alça anda em `y`).
        vertical: bool,
        /// Espessura da alça em pixels. Default 6.
        handle: f32,
        /// Piso de um painel arrastado, em pixels. Default 60 — abaixo disso o
        /// painel some da tela junto com a alça dele.
        min: f32,
        /// Teto de cada painel, na ordem deles (`"360 - 640"`; `-` é sem teto).
        /// Um número só vale para todos. Vazio = sem teto.
        max: String,
    },
    /// `QDockWidget`: um painel acoplável — o habilitador D da Onda 12.
    ///
    /// ```gv
    /// dock(:mode = lado_expl, edge = left, :size = tam_expl, :float_x = expl_x, :float_y = expl_y, title = Explorador) {
    ///   tree(items = arvore, value = no, abertos = @abertos)
    ///   // painel
    ///   texteditor(:value = doc)
    ///   // centro
    /// }
    /// ```
    ///
    /// Dois filhos: painel (0) e centro (1). N painéis = `dock` aninhados. A
    /// chave `mode=` guarda `left`/`right`/`top`/`bottom`/`float`/`hidden`; o
    /// cabeçalho arrastado para uma borda **reancora na soltura**
    /// (`crate::grip::Alvo::Zona`), sem trocar `splitter`↔`stack` de pai no
    /// meio do gesto — foi o que a Onda 11 cortou.
    Dock {
        /// Chave com o estado atual. Vazia = fixo em `edge`, sem botões nem
        /// arrasto de reancoragem.
        mode_var: String,
        /// Borda default quando a chave está vazia. `left` (default), `right`,
        /// `top` ou `bottom`.
        edge: String,
        /// Ação disparada **depois** de cada mudança de estado (botão do
        /// cabeçalho ou arrasto de reancoragem) — o gancho de persistência: o
        /// handler lê as chaves e grava (`storage.set` no Luau, um arquivo no
        /// Rust). Vazia = nada é disparado.
        on_change: String,
        /// Chave da trilha do `splitter` quando acoplado (formato `"240 fill"`).
        /// Vazia = painel e centro repartem igual, sem alça.
        size_var: String,
        /// Chaves `x`/`y` do painel flutuante. Vazias = caem em
        /// `__dock_<mode>_x`/`_y`.
        float_x_var: String,
        float_y_var: String,
        /// Título do painel, na faixa do cabeçalho.
        title: String,
        /// Piso de um painel acoplado arrastado. Default 120.
        min: f32,
        /// Espessura da alça do `splitter`. Default 6.
        handle: f32,
        /// Tamanho do painel quando flutuante. Default 280×220.
        float_w: f32,
        float_h: f32,
    },
    /// `QML SwipeView`: páginas trocadas arrastando o dedo.
    ///
    /// ```gv
    /// swipeview(:value = pagina) {
    ///   column("… página 0 …")
    ///   column("… página 1 …")
    /// }
    /// ```
    ///
    /// A página é o **índice** numa chave (o `currentIndex` do QML), e é só
    /// isso que ele guarda: `stackview` (Onda 8) escolhe a página por nome de
    /// slot, este escolhe por posição, porque é a posição que um arrasto
    /// move. O que faltava era o meio — o arrasto —, e ele agora é
    /// `crate::grip::Alvo::Indice`.
    SwipeView {
        /// Chave com o índice da página visível (base 0).
        value_var: String,
        /// Quantos pixels arrastar para virar uma página. Default 120.
        threshold: f32,
        /// Vazio = o widget **grava a chave sozinho**; preenchido = delega.
        on_change: String,
    },
    /// `QML RangeSlider`: uma faixa com **dois** cursores.
    ///
    /// Duas chaves nomeadas, que é exatamente o que o `daterangepicker(range)`
    /// da Onda 3 já fazia com `start`/`end` — e a razão de o `●` do catálogo
    /// nunca ter valido aqui. Qual das duas pontas está presa é o único estado
    /// do widget, e ele vive no `Program::State`.
    RangeSlider {
        start_var: String,
        end_var: String,
        min: f32,
        max: f32,
        /// `0` = contínuo.
        step: f32,
        /// Comprimento da barra. Default 240.
        size: f32,
        /// Vazia = a primária do tema.
        color: String,
        /// Vazio = o widget grava as duas chaves sozinho.
        on_change: String,
        /// Ação disparada só ao SOLTAR. Vazia = não usa.
        on_release: String,
        readonly: bool,
    },
    /// `QML Tumbler`: a roleta de valores.
    ///
    /// O `dial` desenrolado numa linha: o valor mora na chave, o arrasto e a
    /// rolagem andam o índice, e a lista é a mesma convenção `items="chave"` de
    /// todo o motor.
    Tumbler {
        /// Chave com o valor escolhido (o texto do item, não o índice).
        value_var: String,
        /// Coleção: nome de chave ou JSON/lista escrita no atributo.
        items: String,
        /// Quantos itens aparecem de uma vez. Ímpar de propósito — uma janela
        /// par não tem centro. Default 3.
        visible: usize,
        /// Altura de um item em pixels. Default 34.
        row: f32,
        /// Largura do widget. Default 120.
        size: f32,
        on_change: String,
    },
    /// `QML DelayButton`: o botão que só dispara depois de segurado.
    ///
    /// A metade do arrasto em que **o que anda é o tempo, não o pixel**: a
    /// fração decorrida mora numa chave global do motor (`__hold`) e o anel a
    /// desenha. Soltar antes do fim desiste sem disparar nada, que é o ponto
    /// todo — é um botão para a ação que não se quer por engano.
    DelayButton {
        /// Rótulo no miolo do anel.
        text: String,
        /// A ação, disparada **só** quando o anel fecha.
        action: String,
        /// Quanto tempo segurar, em milissegundos. Default 1200.
        delay: f32,
        /// Diâmetro em pixels. Default 84.
        size: f32,
        color: String,
    },
    /// `QRubberBand`: o retângulo de seleção arrastado sobre uma área.
    ///
    /// O retângulo em curso é uma chave global do motor (um por tela, como o
    /// `__cal_hover` do `calendar`). O que ele **seleciona** é o conjunto
    /// nomeado que o `listview(mode = multi)` já guarda desde a 0.85 — e é por
    /// isso que ele aceita `items`: sem eles publica só a geometria, com eles
    /// escreve a seleção.
    RubberBand {
        /// Coleção de retângulos (`[{"id","x","y","w","h"}]`): chave ou JSON.
        /// Vazia = o widget não seleciona nada, só publica o retângulo.
        items: String,
        /// Chave que recebe o conjunto nomeado dos `id` tocados.
        selection_var: String,
        /// Ação disparada ao soltar, com `"x,y,w,h"` por valor. Vazia = não usa.
        on_select: String,
        color: String,
    },
    /// `surface`: a grade de células com arrasto e seleção — ver [`crate::surface`].
    Surface {
        /// Chave com `[{key, column, row, width, height, selected, movable,
        /// handle}]`, na ordem dos filhos.
        items: String,
        /// Vazio = quantas couberem. Texto, como as medidas, porque aceita `@x`.
        columns: String,
        cell_width: String,
        cell_height: String,
        /// Vazia = não arrasta.
        on_move: String,
        /// Vazia = não seleciona.
        on_select: String,
        color: String,
    },
    /// `draggable`: leva `data` até um `dropzone` — ver [`crate::arrasto`].
    Draggable {
        kind: String,
        data: String,
        label: String,
    },
    /// `dropzone`: recebe o `data` de um `draggable` cujo `kind` está em `accepts`.
    Dropzone {
        accepts: String,
        on_drop: String,
        color: String,
    },
    /// `QKeySequenceEdit`: o campo que captura uma combinação de teclas.
    ///
    /// É o listener de teclado do habilitador B em **modo de captura**. Qual
    /// campo está armado é global por natureza (um por tela) e mora numa chave
    /// do motor com a identidade da instância no valor — literalmente o que o
    /// `__timeedit` faz com a seção selecionada desde a 0.70.
    ShortcutInput {
        /// Chave que recebe a combinação (`"ctrl+shift+s"`).
        value_var: String,
        /// Texto quando a chave está vazia. Default "Clique e tecle".
        placeholder: String,
        on_change: String,
    },
    /// `otpinput`: o código de uso único em N caixinhas — ver [`crate::otp`].
    OtpInput {
        /// Chave do código (o padrão do `textinput`: o NOME, nunca o valor).
        value_var: String,
        /// Quantas caixas. Texto, porque aceita `{prop}`; o render converte
        /// (default 6, entre 1 e 12).
        length: String,
        /// `digits` (default) ou `alnum`.
        mode: String,
        /// Desenha `•` no lugar do caractere.
        secure: bool,
        /// Largura de cada caixa, em px (texto, como `length`). Default 44.
        size: String,
        /// Vazio = o widget grava a chave; preenchido = delega.
        on_change: String,
        /// Ação disparada com o código inteiro quando a última caixa enche.
        on_complete: String,
    },
    /// `QShortcut`/`QAction`: um atalho global declarado no markup.
    ///
    /// Não desenha nada — é uma **declaração** que o motor colhe da árvore
    /// avaliada (ver `collect_tree_bindings`) e casa contra o teclado. Fica no
    /// markup, e não numa API de Rust, porque o atalho pertence à tela: a tela
    /// que sai de cena leva os atalhos dela junto, sem ninguém desregistrar
    /// nada.
    Shortcut {
        /// A combinação, como se escreve: `"ctrl+s"`, `"ctrl+shift+p"`, `"f5"`,
        /// `"escape"`. A ordem dos modificadores não importa.
        key: String,
        /// A ação despachada quando ela chega.
        action: String,
    },
    /// `QSpacerItem`: espaço vazio que empurra o resto. Sem `width`/`height`
    /// explícitos ele é `Length::Fill` nos dois eixos — o espaçador flexível,
    /// que é para o que ele serve em 90% dos casos; com eles, vira um vão fixo.
    Space,
    /// `QMdiArea`: área de janelas internas — um `stack` de
    /// `mdisubwindow`, cada um arrastável (mover pela barra de título) e
    /// redimensionável (o canto), pela mesma capacidade da Onda 9
    /// generalizada para DUAS dimensões — o habilitador B da Onda 11
    /// (`grip::Alvo::Ponto`, ver `src/grip.rs`).
    ///
    /// **Reclassificado de `Comp ●` para `Prim ◐`** — a 17ª correção de nível
    /// deste catálogo (`PLANO_WIDGETS.md`): o que parecia "estado por
    /// instância" é, como sempre, um valor que o app nomeia — quatro chaves
    /// por janela (`x`/`y`/`w`/`h`), a mesma forma que o `rangeslider` usa
    /// para duas.
    ///
    /// Os filhos são [`NodeType::MdiSubWindow`] — uma tag por janela, porque o
    /// **conteúdo** de cada uma é diferente (a mesma razão do `accordion`
    /// ter uma tag por seção). Sem reordenação por clique: a ordem de
    /// empilhamento é a ordem do markup, uma simplificação anotada por
    /// escrito na Onda 11 — as janelas são filhos ESTÁTICOS, não uma coleção,
    /// e não há como "mover para o fim" sem uma.
    MdiArea,
    /// Uma janela interna de um `mdiarea`. Ver [`NodeType::MdiArea`].
    ///
    /// **Grafia recomendada dos quatro atributos: `x_var`/`y_var`/`w_var`
    /// (ou `width_var`)/`h_var` (ou `height_var`)**, não a curta `x`/`y`/`w`/
    /// `h` — as duas funcionam (`get_attr` aceita ambas), mas a curta
    /// **colide de nome** com `x`/`y` de um filho de `stack` (ali um pixel
    /// literal; aqui o NOME de uma chave), e o Ctrl+clique do
    /// `editors/vscode-gv` (que liga pelo nome do atributo, não pela tag) só
    /// reconhece a longa como referência de chave. Achado testando a
    /// extensão com os widgets desta onda — ver `BINDING_ATTRS`.
    MdiSubWindow {
        title: String,
        /// Chave com a posição X, em pixels. Sem valor ainda, o `mdiarea`
        /// (não este nó) escolhe um cascade — janelas novas não nascem
        /// empilhadas exatamente na mesma coordenada.
        x_var: String,
        /// Chave com a posição Y.
        y_var: String,
        /// Chave com a largura, em pixels.
        w_var: String,
        /// Chave com a altura.
        h_var: String,
        /// Largura/altura quando a chave de tamanho ainda não tem valor.
        default_w: f32,
        default_h: f32,
    },
    /// `QrCode`: o `qr_code` nativo do `iced`, o último item barato da Fase A
    /// (`PLANO_WIDGETS.md` §5) — de carona na Onda 11, que esvazia a §6.3.
    /// `content` é o texto codificado; vazio ou grande demais para caber num
    /// QR desenha nada (degradação silenciosa, como um `image` sem `src`).
    QrCode {
        content: String,
        /// Cor dos módulos escuros. Default: o `text.strong` do tema.
        color: Option<String>,
    },
    /// O buraco que o conteúdo escrito **entre as tags** de um componente
    /// preenche: `GroupBox…` renderiza esse `…` onde o template do
    /// `GroupBox` escreveu `slot`.
    ///
    /// Antes disto, `NodeType::Component` carregava só props e os filhos do uso
    /// eram descartados na expansão — o que deixava fora do nível Builtin todo
    /// widget cuja razão de existir é **envolver** conteúdo (`GroupBox`,
    /// `Frame`, `Card`, `ToolBar`, `StatusBar`). Ver `PLANO_WIDGETS.md` §3.
    ///
    /// Os filhos do próprio `slot` são o **conteúdo de reserva**: aparecem
    /// quando quem usou o componente não escreveu nada dentro dele.
    ///
    /// Com `name`, o componente abre **mais de um** buraco e escolhe o que vai
    /// em cada um — o rodapé de um `card`, as ações no cabeçalho de um
    /// `groupbox`. Quem usa etiqueta o conteúdo com o atributo `slot`:
    ///
    /// ```gv
    /// card(title = Servidor) {
    ///   text(content = "uptime 31 dias")
    ///   // vai no anônimo
    ///   template(slot = footer) {
    ///     button(text = Reiniciar, on_click = reiniciar)
    ///   }
    /// }
    /// ```
    ///
    /// `None` é o slot **anônimo**, que recebe tudo que não foi etiquetado. Um
    /// nome que ninguém preencheu cai no conteúdo de reserva dele, como sempre.
    Slot {
        name: Option<String>,
    },
}

impl NodeType {
    /// The canonical (lowercase) tag name a **tag selector** (`Button { }`)
    /// matches this node by — its builtin kind. `None` for reference/structural
    /// nodes (components, imports, `if`/`else`, `Fragment`, …), which either
    /// inline away before styling (components are matched by *name*, as an
    /// underlay, not here) or never render a box. Tag selectors are normalized
    /// to lowercase, so `Button {}` and `button {}` both match a `Button`.
    pub fn tag_name(&self) -> Option<&'static str> {
        Some(match self {
            // `dialog` é declaração, não caixa: não há nó na tela para um
            // seletor de tag alcançar. O corpo dele, sim — e o corpo é
            // alcançado pelos seletores dos widgets que o compõem, como o de
            // qualquer outro template.
            NodeType::DialogDef(_) => return None,
            NodeType::Container => "container",
            NodeType::Column => "column",
            NodeType::Row => "row",
            NodeType::Stack => "stack",
            NodeType::QrCode { .. } => "qrcode",
            NodeType::MdiArea => "mdiarea",
            NodeType::MdiSubWindow { .. } => "mdisubwindow",
            NodeType::Text { .. } => "text",
            NodeType::Prose { .. } => "prose",
            NodeType::Markdown { .. } => "markdown",
            NodeType::Button { .. } => "button",
            NodeType::TextInput { .. } => "textinput",
            NodeType::TextArea { .. } => "textarea",
            NodeType::Image { .. } => "image",
            NodeType::Svg { .. } => "svg",
            NodeType::Scrollable { .. } => "scrollable",
            NodeType::Checkbox { .. } => "checkbox",
            NodeType::Toggle { .. } => "toggle",
            NodeType::Rule { .. } => "rule",
            NodeType::Select { .. } => "select",
            NodeType::ComboEdit { .. } => "comboedit",
            NodeType::ProgressBar { .. } => "progressbar",
            NodeType::Radio { .. } => "radio",
            NodeType::DateTimeEdit { .. } => "timeedit",
            NodeType::Calendar { .. } => "calendar",
            // `pageindicator` é `pagination(dots)`: uma tag a menos no
            // motor, e o `tag_name` diz a verdade sobre qual nó é — a mesma
            // decisão do `sparkline` na Onda 7.
            NodeType::Pagination { .. } => "pagination",
            NodeType::WizardNav { .. } => "wizardnav",
            NodeType::ColorWheel { .. } => "colorwheel",
            NodeType::Rating { .. } => "rating",
            NodeType::MaskedInput { .. } => "maskedinput",
            NodeType::Popover { .. } => "popover",
            NodeType::Autocomplete { .. } => "autocomplete",
            NodeType::Grid { .. } => "grid",
            NodeType::Flow { .. } => "flow",
            NodeType::TableView { .. } => "tableview",
            NodeType::TableColumn { .. } => "tablecolumn",
            NodeType::TreeView { .. } => "treeview",
            NodeType::ColumnView { .. } => "columnview",
            NodeType::Dial { .. } => "dial",
            NodeType::Gauge { .. } => "gauge",
            NodeType::LcdNumber { .. } => "lcdnumber",
            // `sparkline` é `linechart(axes = false)`: uma tag a menos no
            // motor, e o `tag_name` diz a verdade sobre qual nó é.
            NodeType::LineChart { .. } => "linechart",
            NodeType::BarChart { .. } => "barchart",
            NodeType::PieChart { .. } => "piechart",
            NodeType::Canvas => "canvas",
            NodeType::Shape { kind, .. } => match kind {
                crate::shapes::FormaKind::Path => "path",
                crate::shapes::FormaKind::Arc => "arc",
                crate::shapes::FormaKind::Circle => "circle",
                crate::shapes::FormaKind::Rect => "rect",
                crate::shapes::FormaKind::Line => "line",
                crate::shapes::FormaKind::Polyline => "polyline",
                crate::shapes::FormaKind::Polygon => "polygon",
                crate::shapes::FormaKind::Text => "shapetext",
            },
            NodeType::Slider { .. } => "slider",
            NodeType::Splitter { .. } => "splitter",
            NodeType::Dock { .. } => "dock",
            NodeType::SwipeView { .. } => "swipeview",
            NodeType::RangeSlider { .. } => "rangeslider",
            NodeType::Tumbler { .. } => "tumbler",
            NodeType::DelayButton { .. } => "delaybutton",
            NodeType::RubberBand { .. } => "rubberband",
            NodeType::ShortcutInput { .. } => "shortcutinput",
            NodeType::Surface { .. } => "surface",
            NodeType::Draggable { .. } => "draggable",
            NodeType::Dropzone { .. } => "dropzone",
            NodeType::OtpInput { .. } => "otpinput",
            NodeType::Shortcut { .. } => "shortcut",
            NodeType::Space => "space",
            NodeType::Spinner { .. } => "spinner",
            NodeType::Audio { .. } => "audio",
            NodeType::Video(_) => "video",
            NodeType::Seekbar(_) => "seekbar",
            NodeType::IdleArea(_) => "idlearea",
            NodeType::FileDrop(_) => "filedrop",
            NodeType::SubtitleSample { .. } => "subtitlesample",
            NodeType::Flash { .. } => "flash",
            NodeType::Reveal { .. } => "reveal",
            NodeType::Form { .. } => "form",
            NodeType::MenuBar => "menubar",
            NodeType::Menu { .. } => "menu",
            NodeType::MenuItem { .. } => "menuitem",
            NodeType::MenuSeparator => "menuseparator",
            NodeType::ContextMenu { .. } => "contextmenu",
            NodeType::Include { .. }
            | NodeType::Component { .. }
            | NodeType::Render { .. }
            | NodeType::Import { .. }
            | NodeType::ForEach { .. }
            | NodeType::If { .. }
            | NodeType::Else
            | NodeType::ElseIf { .. }
            | NodeType::Link { .. }
            | NodeType::Style { .. }
            | NodeType::Screen(_)
            | NodeType::ComponentRoot
            | NodeType::Define { .. }
            | NodeType::Resources
            | NodeType::Props(_)
            | NodeType::ViewModel { .. }
            | NodeType::Computed { .. }
            | NodeType::Prop
            | NodeType::Slot { .. }
            | NodeType::App(_)
            | NodeType::Tray(_)
            | NodeType::Fragment => return None,
        })
    }
}

/// A numeric attribute that normally parses to `f32` at parse time. When its
/// value carries a `{...}` placeholder it can't be parsed until the context is
/// known, so the raw string is stashed in [`UiNode::numeric_templates`] under
/// the matching variant and resolved during evaluation instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NumAttr {
    Spacing,
    BorderRadius,
    BorderWidth,
    MaxWidth,
    MaxHeight,
    /// `size` of a `Text` node.
    Size,
    /// `virtualize` de um `Column`/`Row`/`Flow`: a altura (ou largura) de cada filho.
    Virtualize,
    /// `item_width` de um `Flow` com `virtualize`.
    ItemWidth,
}

/// A boolean attribute that normally parses to `bool` at parse time. Same
/// problem — e a mesma solução — dos [`NumAttr`]: com um `{...}` no valor, a
/// string crua ainda não é `"true"`/`"false"`, é o placeholder. Comparar ali
/// dava sempre `false`, e `hidden="{oculto}"` / `disabled="{ocupado}"` — data
/// binding que a documentação promete — nunca ligavam. Fica guardada em
/// [`UiNode::bool_templates`] e é resolvida na avaliação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoolAttr {
    Hidden,
    Disabled,
}

/// Contador global que dá a cada nó parseado uma identidade única no processo.
/// Ver [`UiNode::node_id`].
pub(crate) static NEXT_NODE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Os filhos de um [`UiNode`], **compartilhados** por contagem de referência.
///
/// A razão é o cache de avaliação (`eval.rs`): um acerto de cache devolve a
/// subárvore guardada, e antes disto isso era uma cópia profunda — a árvore
/// inteira memcpy'ada nó a nó, a cada mudança de estado, mesmo quando nada
/// naquela subárvore tinha mudado. Com o `Arc`, clonar um nó custa um
/// incremento de contador, e a árvore avaliada passa a **dividir** a memória
/// com a entrada de cache em vez de duplicá-la.
///
/// A escrita continua possível e continua correta: [`Children::to_mut`] é
/// copy-on-write (`Arc::make_mut`), então quem altera filhos compartilhados
/// paga a cópia **daquele** vetor, uma vez, e ninguém mais enxerga a mudança.
///
/// Deref para `Vec<UiNode>` e `IntoIterator` para `&Children` existem para que
/// todo o código de leitura — `node.children.len()`, `node.children[0]`,
/// `for c in &node.children` — continue escrito como sempre foi.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Children(std::sync::Arc<Vec<UiNode>>);

impl Children {
    /// Acesso mutável aos filhos, copiando o vetor **só** se ele estiver
    /// compartilhado com outro dono (`Arc::make_mut`).
    pub fn to_mut(&mut self) -> &mut Vec<UiNode> {
        std::sync::Arc::make_mut(&mut self.0)
    }

    /// Consome e devolve o vetor, sem copiar quando este é o único dono.
    pub fn into_vec(self) -> Vec<UiNode> {
        std::sync::Arc::try_unwrap(self.0).unwrap_or_else(|a| (*a).clone())
    }
}

impl std::ops::Deref for Children {
    type Target = Vec<UiNode>;
    fn deref(&self) -> &Vec<UiNode> {
        &self.0
    }
}

impl From<Vec<UiNode>> for Children {
    fn from(v: Vec<UiNode>) -> Self {
        Self(std::sync::Arc::new(v))
    }
}

impl FromIterator<UiNode> for Children {
    fn from_iter<I: IntoIterator<Item = UiNode>>(it: I) -> Self {
        Self(std::sync::Arc::new(it.into_iter().collect()))
    }
}

impl<'a> IntoIterator for &'a Children {
    type Item = &'a UiNode;
    type IntoIter = std::slice::Iter<'a, UiNode>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// Embrulha um grupo de campos opcionais do [`UiNode`] numa caixa — e devolve
/// `None` quando **nenhum** deles foi usado, que é o caso da esmagadora maioria
/// dos nós. É o que faz o grupo custar 8 bytes no nó em vez do tamanho somado
/// dos campos dele.
pub(crate) fn caixa<T: Default + PartialEq>(v: T) -> Option<Box<T>> {
    (v != T::default()).then(|| Box::new(v))
}

/// A próxima identidade de nó.
pub(crate) fn next_node_id() -> u64 {
    NEXT_NODE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// Diretivas de fluxo (`if`/`else-if`/`for-each`) — presentes em
/// pouquíssimos nós, e por isso fora do corpo do [`UiNode`].
///
/// Ver [`UiNode::cond`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cond {
    pub if_cond: Option<String>,
    pub if_equals: Option<String>,
    pub if_not_equals: Option<String>,
    /// `one_of="a b c"` (aliases `equals_any`) — casa se `if`/`else-if`
    /// bater com QUALQUER um dos tokens separados por espaço, avaliado uma
    /// vez via `process_tpl` e então dividido — sem gramática de expressão
    /// nova. Ex.: manter um item de nav "aceso" em várias sub-telas
    /// (`one_of="projects project new_service service"`).
    pub if_one_of: Option<String>,
    /// `contains="rede"` — o **caso simétrico** do [`Self::if_one_of`]: lá a
    /// lista está no markup e o valor da chave é um item; aqui a lista está na
    /// chave (`abertas="rede,proxy"`) e o item está no markup.
    ///
    /// É o que dá ao motor o **conjunto nomeado**: um `Accordion` com várias
    /// seções abertas, um `ListView` de seleção múltipla, um campo de filtros
    /// por tags — coisas que o `PLANO_WIDGETS.md` §3 declarava presas ao estado
    /// por instância e que nunca estiveram. Uma chave, uma string, e uma
    /// comparação invertida.
    ///
    /// Separadores: vírgula, ponto-e-vírgula ou espaço, todos ao mesmo tempo —
    /// o conjunto é montado por código de app (`"a,b"` sai de um `concat`, `"a
    /// b"` de um `table.concat` com espaço) e exigir um deles só seria uma
    /// pegadinha sem contrapartida.
    pub if_contains: Option<String>,
    /// `matches="{busca}"` — **busca de texto**: casa quando cada palavra do
    /// valor do atributo aparece, sem diferenciar maiúsculas, em algum lugar
    /// da condição. Agulha vazia casa sempre, que é o que uma lista filtrada
    /// quer antes de alguém digitar.
    ///
    /// Não é o [`Self::if_contains`]: lá a chave guarda um *conjunto* de
    /// tokens e o teste é de pertença exata; aqui a chave guarda *texto* e o
    /// teste é de substring. Nasceu para o `command` (a paleta filtra os
    /// comandos pelo que se digita), mas vale em qualquer lista:
    /// `row(for_each = itens, var = i) { template(if = @i.nome, matches = @busca) { … } }`.
    pub if_matches: Option<String>,
    /// `platform="desktop"`/`"web"` — filtro independente de `if`/`else-if`/
    /// `else` (não participa da cadeia, não mexe em `last_if`): um valor que
    /// não bate com [`crate::eval::current_platform`] some o nó inteiro da
    /// árvore, como se ele nunca tivesse existido — o mesmo tratamento de
    /// `import`/`link`/`style`. Funciona em QUALQUER elemento (`<if
    /// platform="desktop">`, `column(platform = web)`…), sozinho ou
    /// combinado com outro directive no mesmo nó. Deixa cromo só-desktop
    /// (titlebar, resize handles) e só-web (PWA) no MESMO arquivo em vez de
    /// forçar dois — ver `expand_children` em `eval.rs`.
    pub if_platform: Option<String>,
    /// `else-if="{cond}"` — encadeia com o `if`/`else-if` anterior (só avalia
    /// quando o anterior deu falso; reaproveita `if_equals`/`if_not_equals`
    /// pro comparador, já que um nó só pode ser `if=` OU `else-if=`, nunca os
    /// dois). Ver `expand_children` em `eval.rs`.
    pub else_if_cond: Option<String>,
    pub for_each: Option<String>,
    pub for_each_var: Option<String>,
}

/// Metadados de arrasto de uma lista reordenável, hidratados pela expansão
/// do `for-each` — nulos em todo nó que não seja item de lista.
///
/// Ver [`UiNode::drag`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Drag {
    /// Action dispatched (with the new order as a JSON array of `reorderKey`
    /// identities) when a reorderable `for-each`/`ForEach` item is dropped in a
    /// new position. Set on the same node that carries `for_each`/`for_each_var`.
    pub on_reorder: Option<String>,
    /// Field name (within each item's JSON object) used as its stable identity
    /// for reordering — the array itself has no positional index of its own.
    pub reorder_key: Option<String>,
    /// Internal, evaluation-only fields hydrated by the for-each expansion of a
    /// reorderable list (never set from raw markup): which list (`items` key)
    /// and which item (`reorder_key` value) a node belongs to, used to attach
    /// the hover target (`drag_list`+`drag_item_key`) every item gets, and the
    /// full drag payload (`drag_order`+`drag_on_reorder`) the handle gets.
    pub drag_list: Option<String>,
    pub drag_item_key: Option<String>,
    pub drag_on_reorder: Option<String>,
    /// Same, for the `reorderKey` field name — needed by [`crate::GlacierUI`]
    /// to reorder the context's JSON array by identity as the drag moves.
    pub drag_reorder_key: Option<String>,
    pub drag_order: Option<Vec<String>>,
    /// A identidade estável do item de um `each` com `key` (Frente 5 do
    /// `TODO.md`): o valor do campo `key` do item. Só da avaliação. A coluna que
    /// tem filhos com ela é desenhada com o `keyed_column` do iced — inserir ou
    /// remover um item no meio não recria os widgets de baixo (foco, texto
    /// digitado e rolagem ficam com o item, não com a posição).
    pub item_key: Option<String>,
    /// A chave `__hover.<inst>` de um nó cujo ponteiro o `.gss` quer saber (um
    /// `:hover` em ancestral, Frente 5). Só da avaliação; o desenho o embrulha
    /// num `mouse_area` que grava `true`/`false` nela.
    pub hover_key: Option<String>,
    /// A chave `__active.<inst>` de um nó cujo botão apertado o `.gss` quer saber
    /// (um `:active` em ancestral). O desenho grava `true` no `on_press` e `false`
    /// ao soltar ou sair.
    pub active_key: Option<String>,
    /// O nó é um container (`container: true` no `.gss`) e alguém usa `@container`: o
    /// desenho o mede. Só da avaliação. Ver [`crate::container`].
    pub container: Option<crate::container::Marca>,
}

/// Ligação a um [`crate::forms::Form`] — só nos nós de entrada dentro de um
/// `Form`.
///
/// Ver [`UiNode::form`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FormBits {
    /// Binds this input to a [`crate::forms::Form`]'s `FormControl` by name
    /// (Angular's `formControlName`, e.g. `TextInput formControl="email"`). A
    /// `TextInput` with no explicit `value`/`onChange` uses this name for
    /// both, so the input reads/writes the control without repeating the name.
    pub form_control: Option<String>,
    /// Internal, evaluation-only: hydrated by the enclosing `Form` (never set
    /// from raw markup) onto every `form_control`-bound descendant — the shared
    /// `"{owner}::{form name}"` prefix used to build this input's stable focus
    /// id and the enclosing form's evaluated `onSubmit` action, so Enter always
    /// fires it (see [`crate::widget::EngineMessage::UiSubmit`]).
    pub form_scope: Option<String>,
    pub form_submit_action: Option<String>,
    /// Internal, evaluation-only: the *name* of the next `form_control` in
    /// document order within the same `Form` (`None` on the last one) — Enter
    /// also focuses it, Tab-like, so the user can fill the whole form with the
    /// keyboard alone.
    pub form_next_focus: Option<String>,
    /// Raw `rules="required|minlen:3"` from the markup — parsed by
    /// [`crate::forms::Validator::parse_rules`] when the enclosing `Form` is
    /// submitted. Its presence on *any* control switches the form to the
    /// validated path (`on_submit` only when valid; `on_validation_error`
    /// otherwise). Only meaningful alongside `form_control`.
    pub rules: Option<String>,
    /// Raw `msg="..."` — the single user-facing error line for this field,
    /// shown in place of the engine's default English message when any of the
    /// field's `rules` fails.
    pub msg: Option<String>,
    /// Raw `pattern="..."` — a regular expression the value must match. Kept
    /// out of the `rules` string because a regex freely contains `|` and `:`.
    pub pattern: Option<String>,
    /// Internal, evaluation-only: hydrated from the enclosing `Form`'s
    /// `on_validation_error` action onto every control and every
    /// submit/reset `button` inside it.
    pub form_error_action: Option<String>,
    /// Internal, evaluation-only: the enclosing `Form`'s `error_prefix`
    /// (default `"erro_"`) — where per-field messages land in the context.
    pub form_error_prefix: Option<String>,
    /// Internal, evaluation-only: the enclosing `Form`'s `validate_on`
    /// (`"submit"` default, or `"change"`).
    pub form_validate_on: Option<String>,
    /// Internal, evaluation-only: set by the `Form` post-pass when this
    /// control's `{form_error_prefix}{form_control}` context key is non-empty,
    /// i.e. it failed its last validation. Drives `:invalid` styling.
    pub form_invalid: bool,
}

/// Interação de ponteiro (press, duplo clique, cursor, tooltip) — atributos
/// raros, que quase nenhum nó de uma tela usa.
///
/// Ver [`UiNode::interact`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Interact {
    /// Action dispatched on mouse press (button-down) over this element, which
    /// wraps it in a `mouse_area`. Unlike a `Button`'s click (which fires on
    /// release), press semantics are required for window dragging
    /// (`onPress="window:drag"`). Emitted as an [`crate::EngineMessage::UiClick`].
    pub on_press: Option<String>,
    /// Action dispatched on a double-click over this element (wraps it in a
    /// `mouse_area`). Common for titlebars (`onDoubleClick="window:maximize"`).
    pub on_double_click: Option<String>,
    /// Mouse cursor shown while hovering this element (`cursor="pointer"`,
    /// `cursor="resize-h"`, …). Wraps the element in a `mouse_area` with the
    /// corresponding `mouse::Interaction`. Useful for window resize handles.
    pub cursor: Option<String>,
    /// Texto exibido num balão flutuante ao pairar o mouse sobre o elemento
    /// (`tooltip="..."`/`title="..."`), via `iced::widget::Tooltip`. Só
    /// atributo inline (sem `.classe { }` equivalente — é conteúdo, não
    /// estilo). Útil sobretudo em ícones sem rótulo visível (ex.: a sidebar
    /// colapsada de rustploy-gui).
    pub tooltip: Option<String>,
    /// Lado do balão (`tooltipPosition="right"`, padrão): `top`/`bottom`/
    /// `left`/`right`/`follow` (segue o cursor). Ignorado sem `tooltip`.
    pub tooltip_position: Option<String>,
    /// Quanto o ponteiro tem de ficar parado sobre o elemento antes de o
    /// balão aparecer (`tooltip_delay="600ms"`, `"1.5s"`, ou um número puro em
    /// milissegundos, a convenção de `delay`/`duration` do motor). Ausente =
    /// imediato, o comportamento de sempre. Ver [`crate::widget::parse_duracao`].
    pub tooltip_delay: Option<String>,
    /// `whats_this="…"` (`QWhatsThis`, Onda 13): a ajuda que só aparece no
    /// **modo pegajoso**, ligado pela chave do motor `__whatsthis`
    /// (`whatsthis:on`/`off`/`toggle`). Com o modo ligado, pairar sobre o
    /// elemento mostra este texto em vez do `tooltip` transiente. Atributo
    /// universal, como `tooltip=`.
    pub whats_this: Option<String>,
    /// `role="button"` (acessibilidade): o papel do nó para um leitor de tela, quando o
    /// padrão da tag não serve (um `container(on_click)` que é, na prática, um botão).
    /// Valores: ver `a11y::papel`. Atributo universal, como `tooltip=`.
    pub role: Option<String>,
    /// `aria_label="Fechar"` (acessibilidade): o nome que o leitor de tela lê, no lugar do
    /// texto do nó — um botão só com ícone (`✕`) precisa dele. `aria_hidden="true"` (abaixo)
    /// tira o nó da árvore de acessibilidade.
    pub aria_label: Option<String>,
    /// `aria_hidden="true"`: decorativo, fora da árvore de acessibilidade.
    pub aria_hidden: bool,
    /// `busy = false` desliga, NESTE nó, o botão ocupado automático do
    /// `app(busy_buttons = true)`; `busy = @chave` usa outra condição. Ver
    /// `crate::eval::ocupado`.
    pub busy: Option<String>,
}

/// Overlays de estilo por pseudo-estado, resolvidos em `eval.rs`.
///
/// Ver [`UiNode::pseudo`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pseudo {
    /// Overlays de estilo por pseudo-estado (`.classe:hover { }`,
    /// `:focus`, `:active`, `:disabled`), resolvidos em `eval.rs` a partir
    /// da(s) classe(s) do nó — nunca vêm de atributo inline, sempre `None`
    /// logo após o parse do XML. `None` quando o `.gss` não declara aquele
    /// estado para nenhuma classe do nó (custo zero no caso comum). Aplicados
    /// por `widget.rs` dentro da closure de `Status` do widget correspondente
    /// (ex.: `button::Status::Hovered`); hoje só `Button` e `TextInput`
    /// consultam esses campos — `Select` só usa `hover_style` para a borda.
    pub hover_style: Option<Box<StyleRule>>,
    pub focus_style: Option<Box<StyleRule>>,
    pub active_style: Option<Box<StyleRule>>,
    pub disabled_style: Option<Box<StyleRule>>,
    /// `.classe:invalid { }` — unlike the others this is NOT an iced `Status`:
    /// `widget.rs` merges it over the base style whenever [`UiNode::form_invalid`]
    /// is set (a `form_control` whose `{error_prefix}{name}` context key is
    /// non-empty after a `Form` ran its `rules`). `None` in the common case.
    pub invalid_style: Option<Box<StyleRule>>,
}

/// Aparência de segunda ordem: alinhamento, fonte, gradiente e cores que
/// não são o `background`. Fora do corpo do nó porque a maioria é `None`.
///
/// Ver [`UiNode::look`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Look {
    pub align_x: Option<String>,
    pub align_y: Option<String>,
    pub border_color: Option<String>,
    /// Font family hint for text-bearing nodes: `mono`/`monospace` selects the
    /// monospaced font; anything else (or `None`) uses the default.
    pub font: Option<String>,
    /// A linear gradient background, overriding `background` when present.
    /// Syntax: `"#RRGGBB #RRGGBB"` (top→bottom) or `"angle #a #b [#c ...]"`
    /// where `angle` is in degrees.
    pub gradient: Option<String>,
    /// Horizontal text alignment for `Text`: `start`/`center`/`end`.
    pub text_align: Option<String>,
    /// Cor do rótulo de um `Button` (`textColor`); o `color` do botão é o fundo.
    pub text_color: Option<String>,
    /// Tamanho do rótulo de um `Button` (`.classe { size }`): o botão não tem
    /// `size` no tipo, e o `size` do `text` não se aplica ao rótulo dele.
    pub text_size: Option<f32>,
    /// `bold` do rótulo de um `Button`, o par de [`Look::text_size`].
    pub text_bold: Option<bool>,
    /// `x="…"` dentro de um `stack`: posição livre em pixels sobre o
    /// `iced::widget::pin`. Valor dirigido por dado (a regra do `CLAUDE.md`),
    /// então só inline — sem `.classe { }` equivalente, como `on_press`.
    pub pin_x: Option<String>,
    /// `y="…"`, o par vertical de [`Look::pin_x`].
    pub pin_y: Option<String>,
    /// `anchor="top-right"` dentro de um `stack`: um dos nove cantos da
    /// grade 3×3, sem precisar de coordenada — o `container` `Fill` alinhado
    /// resolve sem conhecer o tamanho de nada. Cede a `x`/`y` quando os dois
    /// aparecem no mesmo filho.
    pub anchor: Option<String>,
    /// `slot="footer"` — em qual buraco **nomeado** do componente este nó entra.
    /// É a contraparte, do lado de quem usa, do `slot(name = footer)` que o
    /// template do componente escreve (ver [`NodeType::Slot`]). `None` = vai
    /// para o slot anônimo.
    ///
    /// Como as outras diretivas, é lido pela fronteira de componente do `eval`
    /// (que particiona os filhos do uso antes de expandi-los) e não chega a ser
    /// uma prop — por isso está em [`DIRECTIVE_ATTRS`].
    pub slot_name: Option<String>,
    /// `border_radius = "0 6 6 0"` — um raio por canto. Ver
    /// [`crate::stylesheet::parse_raio_cantos`]; `None` = o raio único de
    /// [`UiNode::border_radius`] vale nos quatro.
    pub border_radius_corners: Option<[f32; 4]>,
    /// `transition: background 150ms` do `.gss` (texto cru): o botão o lê para animar
    /// a troca entre os estados (repouso, hover, pressionado). Ver `crate::transition`.
    pub transition: Option<String>,
    /// `font_weight` do `.gss` (100…900). Ver [`crate::stylesheet::parse_peso`].
    pub font_weight: Option<u16>,
    /// `font_style: italic`.
    pub italic: bool,
    /// `line_height` do `.gss`, cru. Ver [`crate::stylesheet::parse_altura_linha`].
    pub line_height: Option<String>,
    /// `box_shadow` do `.gss`, cru. Ver [`crate::stylesheet::parse_sombra`].
    pub box_shadow: Option<String>,
}

/// O texto de um [`NodeType::TextArea`] selecionável — ver o campo `fixo`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextoFixo {
    pub content: String,
    pub size: Option<f32>,
    pub color: Option<String>,
    pub bold: bool,
}

/// Um trecho de um parágrafo de [`NodeType::Prose`]: o texto e como ele se veste.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextSpan {
    pub content: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Option<String>,
    pub link: Option<SpanLink>,
}

/// Para onde um `<a>` leva. Pode ter mais de um destino: `href` abre no navegador
/// do SO, `navigate` troca de tela, `on_click` dispara uma ação — nessa ordem.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpanLink {
    pub href: Option<String>,
    pub navigate: Option<String>,
    pub on_click: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UiNode {
    /// Identidade **do nó no template**, atribuída no parse e preservada pelos
    /// clones que a avaliação faz. É o que dá ao cache de avaliação uma chave
    /// estável: sem ela, dois `for-each` irmãos (ou aninhados) não teriam como
    /// ser distinguidos um do outro entre uma reavaliação e a seguinte. Ver
    /// [`crate::eval::EvalCache`].
    ///
    /// Recarregar o template gera ids novos — as entradas velhas do cache viram
    /// órfãs e são varridas, que é o comportamento desejado (o markup mudou).
    pub node_id: u64,
    pub kind: NodeType,
    pub children: Children,
    /// Raw, still-templated values of numeric attributes whose XML value held a
    /// `{...}` placeholder (so they couldn't be parsed to `f32` at parse time).
    /// Resolved and parsed during evaluation; see [`NumAttr`]. Empty for the
    /// common case where every numeric attribute was a literal.
    pub numeric_templates: Vec<(NumAttr, String)>,
    /// O mesmo que `numeric_templates`, para os booleanos `hidden`/`disabled`
    /// escritos com placeholder (`hidden="{oculto}"`). Resolvidos na avaliação;
    /// ver [`BoolAttr`]. Vazio no caso comum (valor literal).
    pub bool_templates: Vec<(BoolAttr, String)>,
    pub width: Option<String>,
    pub height: Option<String>,
    pub padding: Option<String>,
    pub spacing: Option<f32>,
    /// **Virtualização**: a altura (num `Column`) ou largura (num `Row`) que
    /// **todo** filho tem, em pixels. Presente = o motor só monta os filhos que
    /// caem na janela visível do `scrollable` que envolve este nó, e substitui
    /// os de fora por um vão do tamanho exato — a barra de rolagem continua
    /// proporcional e a rolagem, contínua.
    ///
    /// Por que a altura é declarada em vez de medida: descobrir a altura real
    /// exige o layout, e o layout é justamente o trabalho que se quer evitar.
    /// É a mesma troca do `uniformItemSizes` do `QListView`.
    ///
    /// Sem um `scrollable` acima, ou com valor não positivo, o nó renderiza
    /// inteiro — a virtualização degrada para o comportamento de sempre.
    pub virtualize: Option<f32>,
    pub background: Option<String>,
    pub border_radius: Option<f32>,
    pub border_width: Option<f32>,
    /// Space-separated stylesheet classes (`class="card centered"`), resolved
    /// against the loaded `.gss` stylesheets during evaluation.
    pub class: Option<String>,
    /// Element id (`id="save"`), matched against `#id { }` GSS selectors during
    /// evaluation. Higher specificity than `class` (applied on top of it, still
    /// under inline attributes). Uniqueness isn't enforced — several nodes may
    /// share an id and all pick up the same `#id` rule.
    pub id: Option<String>,
    /// Teto de largura/altura (`maxWidth`/`maxHeight`) — envolve o elemento num
    /// `container` que limita, já que `Row`/`Column` não capam o próprio tamanho.
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    /// `hidden`/`oculto` (ou via `.classe { hidden: true }` / `display: none`) —
    /// remove o elemento do layout sem ocupar espaço nem `spacing`. Uso típico:
    /// `@media` esconder cromo em janelas estreitas (ver [`crate::stylesheet::StyleRule::hidden`]).
    pub hidden: Option<bool>,
    /// `visibility: hidden` da folha: continua na árvore e no lugar, sem ser pintado nem receber
    /// eventos (ver [`crate::stylesheet::StyleRule::visibility_hidden`]).
    pub invisivel: bool,
    /// `disabled`/`desabilitado` — desativa a interação (Button/TextInput/
    /// Checkbox/Toggle deixam de anexar seus handlers `on_press`/`on_input`/
    /// `on_toggle`, então o `Status::Disabled` nativo do iced entra em vigor
    /// sozinho, sem o motor precisar rastrear estado). Ao contrário de
    /// `hidden`, o elemento continua ocupando espaço e renderizando — só perde
    /// a interatividade. Só existe como atributo inline (sem `.classe { }`
    /// equivalente, ao contrário de `hidden`).
    pub disabled: Option<bool>,
    /// `direction`/`columns` escritos no markup. Só eles impedem que o `.gss`
    /// troque o eixo/número de colunas — o inline vence a folha.
    pub direction_inline: bool,
    pub columns_inline: bool,
    /// `on_app_event = fechar()` — escuta `app.emit("fechar")` na janela.
    pub on_app_event: Option<String>,
    // Structural directives as attributes (Vue/Angular style)
    /// `empty`/`not_empty` (bare, como `else` — ver `normalize_bare_directives`
    /// em `eval.rs`) — `cond` já é o JSON cru de uma lista no contexto
    /// (`ctx.proj_secrets = "[...]"`); casa se ela tiver zero elementos (ou
    /// não for um array JSON válido — "sem lista ainda" também conta como
    /// vazio) ou o oposto. Aposenta os `*_count` que só existiam pra dar a
    /// um template algo pra comparar com `equals="0"`.
    pub if_empty: bool,
    pub if_not_empty: bool,
    pub is_else: bool,
    /// Marks a descendant of a reorderable item as the "grab handle": only it
    /// starts a drag on mouse-press. Doesn't interpolate; a plain marker.
    pub drag_handle: bool,
    /// Os lados (cima, direita, baixo, esquerda) que uma `safearea` reserva. Vira `padding` a
    /// cada avaliação, com os insets daquele momento.
    pub area_segura: Option<[bool; 4]>,
    /// Diretivas de fluxo (`if`/`else-if`/`for-each`) — presentes em
    /// Alocado só quando algum dos campos de [`Cond`] é usado.
    pub cond: Option<Box<Cond>>,
    /// Metadados de arrasto de uma lista reordenável, hidratados pela expansão
    /// Alocado só quando algum dos campos de [`Drag`] é usado.
    pub drag: Option<Box<Drag>>,
    /// Ligação a um [`crate::forms::Form`] — só nos nós de entrada dentro de um
    /// Alocado só quando algum dos campos de [`FormBits`] é usado.
    pub form: Option<Box<FormBits>>,
    /// Interação de ponteiro (press, duplo clique, cursor, tooltip) — atributos
    /// Alocado só quando algum dos campos de [`Interact`] é usado.
    pub interact: Option<Box<Interact>>,
    /// Overlays de estilo por pseudo-estado, resolvidos em `eval.rs`.
    /// Alocado só quando algum dos campos de [`Pseudo`] é usado.
    /// Dividido (`Arc`) entre os nós de mesmo estilo; os `set_*` copiam antes de escrever.
    pub pseudo: Option<std::sync::Arc<Pseudo>>,
    /// Aparência de segunda ordem: alinhamento, fonte, gradiente e cores que
    /// Alocado só quando algum dos campos de [`Look`] é usado.
    pub look: Option<Box<Look>>,
}

impl UiNode {
    /// Ver [`Cond::if_cond`].
    pub fn if_cond(&self) -> Option<&str> {
        self.cond.as_ref()?.if_cond.as_deref()
    }
    /// Escreve [`Cond::if_cond`], alocando o grupo se preciso.
    pub fn set_if_cond(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_cond = v;
    }
    /// Ver [`Cond::if_equals`].
    pub fn if_equals(&self) -> Option<&str> {
        self.cond.as_ref()?.if_equals.as_deref()
    }
    /// Escreve [`Cond::if_equals`], alocando o grupo se preciso.
    pub fn set_if_equals(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_equals = v;
    }
    /// Ver [`Cond::if_not_equals`].
    pub fn if_not_equals(&self) -> Option<&str> {
        self.cond.as_ref()?.if_not_equals.as_deref()
    }
    /// Escreve [`Cond::if_not_equals`], alocando o grupo se preciso.
    pub fn set_if_not_equals(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_not_equals = v;
    }
    /// Ver [`Cond::if_one_of`].
    pub fn if_one_of(&self) -> Option<&str> {
        self.cond.as_ref()?.if_one_of.as_deref()
    }
    /// Escreve [`Cond::if_one_of`], alocando o grupo se preciso.
    pub fn set_if_one_of(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_one_of = v;
    }
    /// Ver [`Cond::if_contains`].
    pub fn if_contains(&self) -> Option<&str> {
        self.cond.as_ref()?.if_contains.as_deref()
    }
    /// Escreve [`Cond::if_contains`], alocando o grupo se preciso.
    pub fn set_if_contains(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_contains = v;
    }
    /// Ver [`Cond::if_matches`].
    pub fn if_matches(&self) -> Option<&str> {
        self.cond.as_ref()?.if_matches.as_deref()
    }
    /// Escreve [`Cond::if_matches`], alocando o grupo se preciso.
    pub fn set_if_matches(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_matches = v;
    }
    /// Ver [`Cond::if_platform`].
    pub fn if_platform(&self) -> Option<&str> {
        self.cond.as_ref()?.if_platform.as_deref()
    }
    /// Escreve [`Cond::if_platform`], alocando o grupo se preciso.
    pub fn set_if_platform(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).if_platform = v;
    }
    /// Ver [`Cond::else_if_cond`].
    pub fn else_if_cond(&self) -> Option<&str> {
        self.cond.as_ref()?.else_if_cond.as_deref()
    }
    /// Escreve [`Cond::else_if_cond`], alocando o grupo se preciso.
    pub fn set_else_if_cond(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).else_if_cond = v;
    }
    /// Ver [`Cond::for_each`].
    pub fn for_each(&self) -> Option<&str> {
        self.cond.as_ref()?.for_each.as_deref()
    }
    /// Escreve [`Cond::for_each`], alocando o grupo se preciso.
    pub fn set_for_each(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).for_each = v;
    }
    /// Ver [`Cond::for_each_var`].
    pub fn for_each_var(&self) -> Option<&str> {
        self.cond.as_ref()?.for_each_var.as_deref()
    }
    /// Escreve [`Cond::for_each_var`], alocando o grupo se preciso.
    pub fn set_for_each_var(&mut self, v: Option<String>) {
        if v.is_none() && self.cond.is_none() {
            return;
        }
        self.cond.get_or_insert_with(Default::default).for_each_var = v;
    }
    /// Ver [`Drag::on_reorder`].
    pub fn on_reorder(&self) -> Option<&str> {
        self.drag.as_ref()?.on_reorder.as_deref()
    }
    /// Escreve [`Drag::on_reorder`], alocando o grupo se preciso.
    pub fn set_on_reorder(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).on_reorder = v;
    }
    /// Ver [`Drag::reorder_key`].
    pub fn reorder_key(&self) -> Option<&str> {
        self.drag.as_ref()?.reorder_key.as_deref()
    }
    /// Escreve [`Drag::reorder_key`], alocando o grupo se preciso.
    pub fn set_reorder_key(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).reorder_key = v;
    }
    /// Ver [`Drag::drag_list`].
    pub fn drag_list(&self) -> Option<&str> {
        self.drag.as_ref()?.drag_list.as_deref()
    }
    /// Escreve [`Drag::drag_list`], alocando o grupo se preciso.
    pub fn set_drag_list(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).drag_list = v;
    }
    /// Ver [`Drag::drag_item_key`].
    pub fn hover_key(&self) -> Option<&str> {
        self.drag.as_ref()?.hover_key.as_deref()
    }
    /// Ver [`Drag::active_key`].
    pub fn active_key(&self) -> Option<&str> {
        self.drag.as_ref()?.active_key.as_deref()
    }
    /// Ver [`Drag::container`].
    pub fn container(&self) -> Option<&crate::container::Marca> {
        self.drag.as_ref()?.container.as_ref()
    }
    pub fn item_key(&self) -> Option<&str> {
        self.drag.as_ref()?.item_key.as_deref()
    }
    /// Escreve [`Drag::item_key`], alocando o grupo se preciso.
    pub fn set_item_key(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).item_key = v;
    }
    pub fn drag_item_key(&self) -> Option<&str> {
        self.drag.as_ref()?.drag_item_key.as_deref()
    }
    /// Escreve [`Drag::drag_item_key`], alocando o grupo se preciso.
    pub fn set_drag_item_key(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).drag_item_key = v;
    }
    /// Ver [`Drag::drag_on_reorder`].
    pub fn drag_on_reorder(&self) -> Option<&str> {
        self.drag.as_ref()?.drag_on_reorder.as_deref()
    }
    /// Escreve [`Drag::drag_on_reorder`], alocando o grupo se preciso.
    pub fn set_drag_on_reorder(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag
            .get_or_insert_with(Default::default)
            .drag_on_reorder = v;
    }
    /// Ver [`Drag::drag_reorder_key`].
    pub fn drag_reorder_key(&self) -> Option<&str> {
        self.drag.as_ref()?.drag_reorder_key.as_deref()
    }
    /// Escreve [`Drag::drag_reorder_key`], alocando o grupo se preciso.
    pub fn set_drag_reorder_key(&mut self, v: Option<String>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag
            .get_or_insert_with(Default::default)
            .drag_reorder_key = v;
    }
    /// Ver [`Drag::drag_order`].
    pub fn drag_order(&self) -> Option<&[String]> {
        self.drag.as_ref()?.drag_order.as_deref()
    }
    /// Escreve [`Drag::drag_order`], alocando o grupo se preciso.
    pub fn set_drag_order(&mut self, v: Option<Vec<String>>) {
        if v.is_none() && self.drag.is_none() {
            return;
        }
        self.drag.get_or_insert_with(Default::default).drag_order = v;
    }
    /// Ver [`FormBits::form_control`].
    pub fn form_control(&self) -> Option<&str> {
        self.form.as_ref()?.form_control.as_deref()
    }
    /// Escreve [`FormBits::form_control`], alocando o grupo se preciso.
    pub fn set_form_control(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).form_control = v;
    }
    /// Ver [`FormBits::form_scope`].
    pub fn form_scope(&self) -> Option<&str> {
        self.form.as_ref()?.form_scope.as_deref()
    }
    /// Escreve [`FormBits::form_scope`], alocando o grupo se preciso.
    pub fn set_form_scope(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).form_scope = v;
    }
    /// Ver [`FormBits::form_submit_action`].
    pub fn form_submit_action(&self) -> Option<&str> {
        self.form.as_ref()?.form_submit_action.as_deref()
    }
    /// Escreve [`FormBits::form_submit_action`], alocando o grupo se preciso.
    pub fn set_form_submit_action(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form
            .get_or_insert_with(Default::default)
            .form_submit_action = v;
    }
    /// Ver [`FormBits::form_next_focus`].
    pub fn form_next_focus(&self) -> Option<&str> {
        self.form.as_ref()?.form_next_focus.as_deref()
    }
    /// Escreve [`FormBits::form_next_focus`], alocando o grupo se preciso.
    pub fn set_form_next_focus(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form
            .get_or_insert_with(Default::default)
            .form_next_focus = v;
    }
    /// Ver [`FormBits::rules`].
    pub fn rules(&self) -> Option<&str> {
        self.form.as_ref()?.rules.as_deref()
    }
    /// Escreve [`FormBits::rules`], alocando o grupo se preciso.
    pub fn set_rules(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).rules = v;
    }
    /// Ver [`FormBits::msg`].
    pub fn form_msg(&self) -> Option<&str> {
        self.form.as_ref()?.msg.as_deref()
    }
    /// Escreve [`FormBits::msg`], alocando o grupo se preciso.
    pub fn set_form_msg(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).msg = v;
    }
    /// Ver [`FormBits::pattern`].
    pub fn form_pattern(&self) -> Option<&str> {
        self.form.as_ref()?.pattern.as_deref()
    }
    /// Escreve [`FormBits::pattern`], alocando o grupo se preciso.
    pub fn set_form_pattern(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).pattern = v;
    }
    /// Ver [`FormBits::form_error_action`].
    pub fn form_error_action(&self) -> Option<&str> {
        self.form.as_ref()?.form_error_action.as_deref()
    }
    /// Escreve [`FormBits::form_error_action`], alocando o grupo se preciso.
    pub fn set_form_error_action(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form
            .get_or_insert_with(Default::default)
            .form_error_action = v;
    }
    /// Ver [`FormBits::form_error_prefix`].
    pub fn form_error_prefix(&self) -> Option<&str> {
        self.form.as_ref()?.form_error_prefix.as_deref()
    }
    /// Escreve [`FormBits::form_error_prefix`], alocando o grupo se preciso.
    pub fn set_form_error_prefix(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form
            .get_or_insert_with(Default::default)
            .form_error_prefix = v;
    }
    /// Ver [`FormBits::form_validate_on`].
    pub fn form_validate_on(&self) -> Option<&str> {
        self.form.as_ref()?.form_validate_on.as_deref()
    }
    /// Escreve [`FormBits::form_validate_on`], alocando o grupo se preciso.
    pub fn set_form_validate_on(&mut self, v: Option<String>) {
        if v.is_none() && self.form.is_none() {
            return;
        }
        self.form
            .get_or_insert_with(Default::default)
            .form_validate_on = v;
    }
    /// Ver [`FormBits::form_invalid`].
    pub fn form_invalid(&self) -> bool {
        self.form.as_ref().map(|f| f.form_invalid).unwrap_or(false)
    }
    /// Escreve [`FormBits::form_invalid`], alocando o grupo se preciso.
    pub fn set_form_invalid(&mut self, v: bool) {
        if !v && self.form.is_none() {
            return;
        }
        self.form.get_or_insert_with(Default::default).form_invalid = v;
    }
    /// Ver [`Interact::on_press`].
    pub fn on_press(&self) -> Option<&str> {
        self.interact.as_ref()?.on_press.as_deref()
    }
    /// Escreve [`Interact::on_press`], alocando o grupo se preciso.
    pub fn set_on_press(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact.get_or_insert_with(Default::default).on_press = v;
    }
    /// Ver [`Interact::on_double_click`].
    pub fn on_double_click(&self) -> Option<&str> {
        self.interact.as_ref()?.on_double_click.as_deref()
    }
    /// Escreve [`Interact::on_double_click`], alocando o grupo se preciso.
    pub fn set_on_double_click(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact
            .get_or_insert_with(Default::default)
            .on_double_click = v;
    }
    /// Ver [`Interact::cursor`].
    pub fn cursor(&self) -> Option<&str> {
        self.interact.as_ref()?.cursor.as_deref()
    }
    /// Escreve [`Interact::cursor`], alocando o grupo se preciso.
    pub fn set_cursor(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact.get_or_insert_with(Default::default).cursor = v;
    }
    /// Ver [`Interact::tooltip`].
    pub fn tooltip(&self) -> Option<&str> {
        self.interact.as_ref()?.tooltip.as_deref()
    }
    /// Escreve [`Interact::tooltip`], alocando o grupo se preciso.
    pub fn set_tooltip(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact.get_or_insert_with(Default::default).tooltip = v;
    }
    /// Ver [`Interact::tooltip_position`].
    pub fn tooltip_position(&self) -> Option<&str> {
        self.interact.as_ref()?.tooltip_position.as_deref()
    }
    /// Ver [`Interact::tooltip_delay`].
    pub fn tooltip_delay(&self) -> Option<&str> {
        self.interact.as_ref()?.tooltip_delay.as_deref()
    }
    /// Ver [`Interact::whats_this`].
    pub fn whats_this(&self) -> Option<&str> {
        self.interact.as_ref()?.whats_this.as_deref()
    }
    /// Ver [`Interact::role`].
    pub fn role(&self) -> Option<&str> {
        self.interact.as_ref()?.role.as_deref()
    }
    /// Ver [`Interact::aria_label`].
    pub fn aria_label(&self) -> Option<&str> {
        self.interact.as_ref()?.aria_label.as_deref()
    }
    /// Ver [`Interact::aria_hidden`].
    pub fn aria_hidden(&self) -> bool {
        self.interact.as_ref().is_some_and(|i| i.aria_hidden)
    }
    /// Escreve [`Interact::whats_this`], alocando o grupo se preciso.
    pub fn set_whats_this(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact
            .get_or_insert_with(Default::default)
            .whats_this = v;
    }
    /// Escreve [`Interact::tooltip_position`], alocando o grupo se preciso.
    pub fn set_tooltip_position(&mut self, v: Option<String>) {
        if v.is_none() && self.interact.is_none() {
            return;
        }
        self.interact
            .get_or_insert_with(Default::default)
            .tooltip_position = v;
    }
    fn pseudo_mut(&mut self) -> &mut Pseudo {
        std::sync::Arc::make_mut(self.pseudo.get_or_insert_with(Default::default))
    }
    /// Ver [`Pseudo::hover_style`].
    pub fn hover_style(&self) -> Option<&StyleRule> {
        self.pseudo.as_ref()?.hover_style.as_deref()
    }
    /// Escreve [`Pseudo::hover_style`], alocando o grupo se preciso.
    pub fn set_hover_style(&mut self, v: Option<Box<StyleRule>>) {
        if v.is_none() && self.pseudo.is_none() {
            return;
        }
        self.pseudo_mut().hover_style = v;
    }
    /// Ver [`Pseudo::focus_style`].
    pub fn focus_style(&self) -> Option<&StyleRule> {
        self.pseudo.as_ref()?.focus_style.as_deref()
    }
    /// Escreve [`Pseudo::focus_style`], alocando o grupo se preciso.
    pub fn set_focus_style(&mut self, v: Option<Box<StyleRule>>) {
        if v.is_none() && self.pseudo.is_none() {
            return;
        }
        self.pseudo_mut().focus_style = v;
    }
    /// Ver [`Pseudo::active_style`].
    pub fn active_style(&self) -> Option<&StyleRule> {
        self.pseudo.as_ref()?.active_style.as_deref()
    }
    /// Escreve [`Pseudo::active_style`], alocando o grupo se preciso.
    pub fn set_active_style(&mut self, v: Option<Box<StyleRule>>) {
        if v.is_none() && self.pseudo.is_none() {
            return;
        }
        self.pseudo_mut().active_style = v;
    }
    /// Ver [`Pseudo::disabled_style`].
    pub fn disabled_style(&self) -> Option<&StyleRule> {
        self.pseudo.as_ref()?.disabled_style.as_deref()
    }
    /// Escreve [`Pseudo::disabled_style`], alocando o grupo se preciso.
    pub fn set_disabled_style(&mut self, v: Option<Box<StyleRule>>) {
        if v.is_none() && self.pseudo.is_none() {
            return;
        }
        self.pseudo_mut().disabled_style = v;
    }
    /// Ver [`Pseudo::invalid_style`].
    pub fn invalid_style(&self) -> Option<&StyleRule> {
        self.pseudo.as_ref()?.invalid_style.as_deref()
    }
    /// Escreve [`Pseudo::invalid_style`], alocando o grupo se preciso.
    pub fn set_invalid_style(&mut self, v: Option<Box<StyleRule>>) {
        if v.is_none() && self.pseudo.is_none() {
            return;
        }
        self.pseudo_mut().invalid_style = v;
    }
    /// Ver [`Look::align_x`].
    pub fn align_x(&self) -> Option<&str> {
        self.look.as_ref()?.align_x.as_deref()
    }
    /// Escreve [`Look::align_x`], alocando o grupo se preciso.
    pub fn set_align_x(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).align_x = v;
    }
    /// Ver [`Look::align_y`].
    pub fn align_y(&self) -> Option<&str> {
        self.look.as_ref()?.align_y.as_deref()
    }
    /// Escreve [`Look::align_y`], alocando o grupo se preciso.
    pub fn set_align_y(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).align_y = v;
    }
    /// Ver [`Look::pin_x`].
    pub fn pin_x(&self) -> Option<&str> {
        self.look.as_ref()?.pin_x.as_deref()
    }
    /// Escreve [`Look::pin_x`], alocando o grupo se preciso.
    pub fn set_pin_x(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).pin_x = v;
    }
    /// Ver [`Look::pin_y`].
    pub fn pin_y(&self) -> Option<&str> {
        self.look.as_ref()?.pin_y.as_deref()
    }
    /// Escreve [`Look::pin_y`], alocando o grupo se preciso.
    pub fn set_pin_y(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).pin_y = v;
    }
    /// Ver [`Look::anchor`].
    pub fn anchor(&self) -> Option<&str> {
        self.look.as_ref()?.anchor.as_deref()
    }
    /// Escreve [`Look::anchor`], alocando o grupo se preciso.
    pub fn set_anchor(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).anchor = v;
    }
    /// Ver [`Look::border_color`].
    pub fn border_color(&self) -> Option<&str> {
        self.look.as_ref()?.border_color.as_deref()
    }
    /// Escreve [`Look::border_color`], alocando o grupo se preciso.
    pub fn set_border_color(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).border_color = v;
    }
    /// Ver [`Look::border_radius_corners`].
    pub fn border_radius_corners(&self) -> Option<[f32; 4]> {
        self.look.as_ref()?.border_radius_corners
    }
    /// Ver [`Look::font`].
    pub fn font(&self) -> Option<&str> {
        self.look.as_ref()?.font.as_deref()
    }
    /// Escreve [`Look::font`], alocando o grupo se preciso.
    pub fn set_font(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).font = v;
    }
    /// Ver [`Look::gradient`].
    pub fn gradient(&self) -> Option<&str> {
        self.look.as_ref()?.gradient.as_deref()
    }
    /// Escreve [`Look::gradient`], alocando o grupo se preciso.
    pub fn set_gradient(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).gradient = v;
    }
    /// Ver [`Look::text_align`].
    pub fn text_align(&self) -> Option<&str> {
        self.look.as_ref()?.text_align.as_deref()
    }
    /// Escreve [`Look::text_align`], alocando o grupo se preciso.
    pub fn set_text_align(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).text_align = v;
    }
    /// Ver [`Look::transition`].
    pub fn busy_attr(&self) -> Option<&str> {
        self.interact.as_ref()?.busy.as_deref()
    }
    /// Ver [`Look::transition`].
    pub fn transition(&self) -> Option<&str> {
        self.look.as_ref()?.transition.as_deref()
    }
    /// Ver [`Look::font_weight`].
    pub fn font_weight(&self) -> Option<u16> {
        self.look.as_ref()?.font_weight
    }
    /// Ver [`Look::italic`].
    pub fn italic(&self) -> bool {
        self.look.as_ref().is_some_and(|l| l.italic)
    }
    /// Ver [`Look::line_height`].
    pub fn line_height(&self) -> Option<&str> {
        self.look.as_ref()?.line_height.as_deref()
    }
    /// Ver [`Look::box_shadow`].
    pub fn box_shadow(&self) -> Option<&str> {
        self.look.as_ref()?.box_shadow.as_deref()
    }
    /// Ver [`Look::text_color`].
    pub fn text_color(&self) -> Option<&str> {
        self.look.as_ref()?.text_color.as_deref()
    }
    /// Escreve [`Look::text_color`], alocando o grupo se preciso.
    pub fn set_text_color(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).text_color = v;
    }
    /// Ver [`Look::text_size`].
    pub fn text_size(&self) -> Option<f32> {
        self.look.as_ref()?.text_size
    }
    /// Ver [`Look::text_bold`].
    pub fn text_bold(&self) -> Option<bool> {
        self.look.as_ref()?.text_bold
    }
    /// Ver [`Look::slot_name`].
    pub fn slot_name(&self) -> Option<&str> {
        self.look.as_ref()?.slot_name.as_deref()
    }
    /// Escreve [`Look::slot_name`], alocando o grupo se preciso.
    pub fn set_slot_name(&mut self, v: Option<String>) {
        if v.is_none() && self.look.is_none() {
            return;
        }
        self.look.get_or_insert_with(Default::default).slot_name = v;
    }

    /// Helper to find a specific attribute case-insensitively
    fn get_attr(node: &Node, keys: &[&str]) -> Option<String> {
        for key in keys {
            if let Some(val) = node.attribute(*key) {
                return Some(val.to_string());
            }
        }
        // A ligação: `:value="chave"` chega aqui como `bind_value` (ver
        // `mark_bindings`) — o mesmo atributo `value`, marcado como o nome de uma
        // chave (ver `crate::bindings`).
        for key in keys {
            if let Some(val) = node.attribute(format!("{BIND_PREFIX}{key}").as_str()) {
                return Some(val.to_string());
            }
        }
        None
    }

    /// Todos os atributos de uma forma de `canvas` (Onda 13), menos os de
    /// estilo/estrutura — que descem pelo `Look` (classe/`fill`/`stroke`). O
    /// resto é geometria (`cx`, `d`, `points`, `x1`…) e o eval interpola cada
    /// valor.
    fn shape_geo(node: &Node) -> Vec<(String, String)> {
        const PULA: &[&str] = &[
            "class",
            "id",
            "style",
            "hidden",
            "display",
            "fill",
            "stroke",
            "stroke_width",
            "background",
            "bg",
            "border_color",
            "border_width",
        ];
        node.attributes()
            .filter(|a| !PULA.contains(&a.name()))
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect()
    }

    /// Parse a float attribute. If the value carries a `{...}` placeholder it
    /// can't be parsed yet: the raw string is recorded in `templates` under
    /// `attr` (resolved at eval time) and `None` is returned so the static field
    /// stays empty. A literal value parses as before.
    /// Um número literal com default — o caminho simples, para os atributos
    /// que **não** entram na lista de [`NumAttr`] (a de quem precisa interpolar
    /// `{...}` na avaliação). É o que o `size` do `rating` já fazia; as sete
    /// tags da Onda 7 usam o mesmo.
    fn get_attr_f32(node: &Node, keys: &[&str], padrao: f32) -> f32 {
        Self::get_attr(node, keys)
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(padrao)
    }

    fn get_attr_num(
        node: &Node,
        keys: &[&str],
        attr: NumAttr,
        templates: &mut Vec<(NumAttr, String)>,
    ) -> Option<f32> {
        match Self::get_attr(node, keys) {
            Some(s) if s.contains('{') => {
                templates.push((attr, s));
                None
            }
            Some(s) => s.parse::<f32>().ok(),
            None => None,
        }
    }

    /// Parse a boolean attribute. Como [`Self::get_attr_num`]: com um `{...}` no
    /// valor, guarda a string crua em `templates` (resolvida na avaliação) e
    /// devolve `None`, para o campo estático não fixar um `false` mentiroso.
    fn get_attr_bool_opt(
        node: &Node,
        keys: &[&str],
        attr: BoolAttr,
        templates: &mut Vec<(BoolAttr, String)>,
    ) -> Option<bool> {
        match Self::get_attr(node, keys) {
            Some(s) if s.contains('{') => {
                templates.push((attr, s));
                None
            }
            Some(s) => Some(s.eq_ignore_ascii_case("true") || s == "1"),
            None => None,
        }
    }

    /// Normalize text content HTML-style: trim the ends and collapse any run of
    /// whitespace (including newlines from multi-line indented source) into a
    /// single space — *except* the non-breaking space (U+00A0, written
    /// `&nbsp;`), which is a hard, literal space. NBSP is never collapsed nor
    /// trimmed, and it absorbs adjacent collapsible whitespace so it stays a
    /// single space; the parser rewrites `&nbsp;` to U+00A0 before parsing (see
    /// [`UiNode::parse_xml`]).
    fn normalize_text(raw: &str) -> String {
        let mut out = String::new();
        let mut pending_space = false; // a run of collapsible whitespace is pending
        for ch in raw.chars() {
            if ch == '\u{00A0}' {
                // Hard space: always emitted, and it consumes any pending
                // collapsible run so `space + nbsp + space` stays one space.
                out.push(' ');
                pending_space = false;
            } else if ch.is_whitespace() {
                pending_space = true;
            } else {
                // Flush the pending run as a single space, unless it would be a
                // leading space (out empty) or double a space already emitted by
                // an adjacent NBSP.
                if pending_space && !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                pending_space = false;
                out.push(ch);
            }
        }
        out
    }

    /// Collect the direct text children of `node`, HTML-style. See
    /// [`UiNode::normalize_text`] for the whitespace/`&nbsp;` rules.
    /// Um texto estático selecionável: um `TextArea` somente leitura, ver
    /// [`NodeType::TextArea::fixo`]. A chave do buffer só se conhece na avaliação,
    /// depois da interpolação.
    fn selecionavel(fixo: TextoFixo) -> NodeType {
        NodeType::TextArea {
            placeholder: String::new(),
            value_var: String::new(),
            on_change: String::new(),
            readonly: true,
            menu_class: None,
            on_submit: String::new(),
            autofocus: false,
            fixo: Some(fixo),
        }
    }

    /// O texto dos filhos sem mexer em espaço nem quebra de linha.
    fn texto_cru(node: &Node) -> String {
        node.children()
            .filter(|c| c.is_text())
            .filter_map(|c| c.text())
            .collect()
    }

    /// Tira a indentação comum e as linhas vazias das pontas: o Markdown escrito
    /// dentro de um `.gv` indentado não pode virar um bloco de código por causa
    /// dos quatro espaços da tag.
    fn dedentar(raw: &str) -> String {
        let linhas: Vec<&str> = raw.lines().collect();
        let recuo = linhas
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        linhas
            .iter()
            .map(|l| l.get(recuo..).unwrap_or(l.trim_start()))
            .collect::<Vec<_>>()
            .join("\n")
            .trim_matches('\n')
            .to_string()
    }

    fn collect_child_text(node: &Node) -> String {
        let raw = node
            .children()
            .filter(|c| c.is_text())
            .filter_map(|c| c.text())
            .collect::<String>();
        Self::normalize_text(&raw)
    }

    /// Helper to parse a bool attribute
    fn get_attr_bool(node: &Node, keys: &[&str]) -> bool {
        Self::get_attr(node, keys)
            .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
            .unwrap_or(false)
    }

    /// A largura do painel de um `popover`/`popup`, num atributo só.
    ///
    /// Não reusa o `width` do nó de propósito: `width` num `popover` é a
    /// largura do **gatilho** (é ele que está no fluxo), e sobrecarregar o
    /// mesmo atributo com dois significados seria a armadilha silenciosa que o
    /// `AGENTS.md` dos templates avisa sobre prop-vs-classe.
    ///
    /// `panel_width="anchor"` copia a largura do gatilho — o que um
    /// `autocomplete` quer, e o que faz a lista parecer parte do campo.
    fn largura_painel(node: &Node) -> crate::anchored::Largura {
        use crate::anchored::Largura;
        match Self::get_attr(node, &["panel_width"]) {
            None => Largura::Natural,
            Some(v) => {
                let v = v.trim().to_ascii_lowercase();
                match v.as_str() {
                    "anchor" | "trigger" => Largura::Ancora,
                    _ => v
                        .parse::<f32>()
                        .ok()
                        .filter(|w| *w > 0.0)
                        .map_or(Largura::Natural, Largura::Fixa),
                }
            }
        }
    }

    /// Recursively parse a roxmltree Node into UiNode
    pub fn from_node(node: Node) -> Option<Self> {
        if !node.is_element() {
            return None;
        }

        let tag = node.tag_name().name();

        // Parse standard layout/style attributes
        let width = Self::get_attr(&node, &["width", "w"]);
        let height = Self::get_attr(&node, &["height", "h"]);
        let padding = Self::get_attr(&node, &["padding"]);
        let align_x = Self::get_attr(&node, &["align_x"]);
        let align_y = Self::get_attr(&node, &["align_y"]);
        let mut numeric_templates: Vec<(NumAttr, String)> = Vec::new();
        let spacing = Self::get_attr_num(
            &node,
            &["spacing"],
            NumAttr::Spacing,
            &mut numeric_templates,
        );
        let virtualize = Self::get_attr_num(
            &node,
            &["virtualize", "item_height"],
            NumAttr::Virtualize,
            &mut numeric_templates,
        );
        // `fill` é apelido de `background`: o preenchimento de uma forma do
        // `canvas` (Onda 13) é o mesmo campo, e assim `fill="{cor}"` interpola
        // pelo caminho que já existe.
        let background = Self::get_attr(&node, &["background", "bg", "fill"]);
        let mut border_radius = Self::get_attr_num(
            &node,
            &["border_radius"],
            NumAttr::BorderRadius,
            &mut numeric_templates,
        );
        // `border_radius = "0 6 6 0"`: o `get_attr_num` não lê (não é UM
        // número); a forma por canto sai daqui.
        let mut border_radius_corners = None;
        if border_radius.is_none()
            && let Some(cru) = Self::get_attr(&node, &["border_radius"])
            && !cru.contains('{')
            && let Some((uniforme, cantos)) = crate::stylesheet::parse_raio_cantos(&cru)
        {
            border_radius = Some(uniforme);
            border_radius_corners = cantos;
        }
        let border_width = Self::get_attr_num(
            &node,
            &[
                "border_width",
                // Apelidos de forma do `canvas` (Onda 13): o traço é a borda.
                "stroke_width",
            ],
            NumAttr::BorderWidth,
            &mut numeric_templates,
        );
        let border_color = Self::get_attr(&node, &["border_color", "stroke"]);
        let class = Self::get_attr(&node, &["class"]);
        let id = Self::get_attr(&node, &["id"]);
        let font = Self::get_attr(&node, &["font"]);
        let gradient = Self::get_attr(&node, &["gradient"]);
        let text_align = Self::get_attr(&node, &["text_align"]);
        let on_press = Self::get_attr(&node, &["on_press"]);
        let on_double_click = Self::get_attr(&node, &["on_double_click"]);
        let cursor = Self::get_attr(&node, &["cursor"]);
        // `x`/`y`/`anchor`: só têm efeito num filho direto de `stack`, mas
        // são lidos de qualquer nó, como `tooltip`/`cursor` — universais no
        // parser, específicos no consumidor (ver `NodeType::Stack`).
        let pin_x = Self::get_attr(&node, &["x"]);
        let pin_y = Self::get_attr(&node, &["y"]);
        let anchor = Self::get_attr(&node, &["anchor"]);
        let text_color = Self::get_attr(&node, &["text_color"]);
        let tooltip = Self::get_attr(&node, &["tooltip", "title"]);
        let tooltip_position = Self::get_attr(&node, &["tooltip_position"]);
        let tooltip_delay = Self::get_attr(&node, &["tooltip_delay"]);
        let whats_this = Self::get_attr(&node, &["whats_this"]);
        let role = Self::get_attr(&node, &["role"]);
        let aria_label = Self::get_attr(&node, &["aria_label"]);
        let aria_hidden = Self::get_attr_bool(&node, &["aria_hidden"]);
        let busy = Self::get_attr(&node, &["busy"]);
        let max_width = Self::get_attr_num(
            &node,
            &["max_width"],
            NumAttr::MaxWidth,
            &mut numeric_templates,
        );
        let max_height = Self::get_attr_num(
            &node,
            &["max_height"],
            NumAttr::MaxHeight,
            &mut numeric_templates,
        );
        let mut bool_templates: Vec<(BoolAttr, String)> = Vec::new();
        let hidden =
            Self::get_attr_bool_opt(&node, &["hidden"], BoolAttr::Hidden, &mut bool_templates);
        let disabled = Self::get_attr_bool_opt(
            &node,
            &["disabled"],
            BoolAttr::Disabled,
            &mut bool_templates,
        );
        let form_control = Self::get_attr(&node, &["form_control"]);
        // Declarative validation, only meaningful on a `form_control` inside a
        // `Form` (see `FormBits::rules`/`msg`/`pattern`).
        let form_rules = Self::get_attr(&node, &["rules"]);
        let form_msg = Self::get_attr(&node, &["msg", "error_msg"]);
        let form_pattern = Self::get_attr(&node, &["pattern"]);

        // Structural directives as attributes (Vue/Angular style).
        //
        // `template` (see the tag-name match below) is itself a structural
        // directive host: it reads `if`/`else`/`else-if`/`for-each` through
        // its OWN arm, to get `If`/`ForEach`'s hoist-children-without-a-
        // wrapper behaviour (`eval.rs::expand_children` step 4) instead of
        // the single-element behaviour these generic fields drive (steps
        // 1-3). So on a `template` node these four stay unset here — if
        // they were read here too, step 1-3 would intercept the node before
        // its `NodeType` (built below) was ever reached, and it would render
        // as a single (empty) element instead of hoisting its children.
        let is_template_tag = tag == "template";
        let if_cond = if is_template_tag {
            None
        } else {
            Self::get_attr(&node, &["if"])
        };
        let if_equals = Self::get_attr(&node, &["equals", "eq"]);
        let if_not_equals = Self::get_attr(&node, &["not_equals", "ne"]);
        let if_one_of = Self::get_attr(&node, &["one_of", "equals_any"]);
        let if_contains = Self::get_attr(&node, &["contains", "has"]);
        let if_matches = Self::get_attr(&node, &["matches"]);
        let if_empty = node.has_attribute("empty");
        let if_not_empty = node.has_attribute("not_empty");
        let if_platform = Self::get_attr(&node, &["platform"]);
        let direction_inline =
            matches!(tag, "row" | "column") && Self::get_attr(&node, &["direction"]).is_some();
        let columns_inline = tag == "grid" && Self::get_attr(&node, &["columns", "cols"]).is_some();
        let on_app_event = Self::get_attr(&node, &["on_app_event"]);
        let is_else = !is_template_tag && (node.has_attribute("else"));
        let else_if_cond = if is_template_tag {
            None
        } else {
            Self::get_attr(&node, &["else_if"])
        };
        let for_each = if is_template_tag {
            None
        } else {
            Self::get_attr(&node, &["for_each", "foreach", "each", "repeat"])
        };
        let for_each_var = Self::get_attr(&node, &["var"]);
        // `slot="footer"` no USO. Num `slot(name = footer)` (a declaração, do
        // lado do componente) quem carrega o nome é o `NodeType`, não isto — a
        // tag `slot` usa o atributo `name`, e o atributo `slot` é de qualquer
        // outra tag.
        let slot_name = if matches!(tag, "slot") {
            None
        } else {
            Self::get_attr(&node, &["slot"]).filter(|n| !n.trim().is_empty())
        };
        let on_reorder = Self::get_attr(&node, &["on_reorder"]);
        let reorder_key = Self::get_attr(&node, &["reorder_key"]);
        let drag_handle = Self::get_attr_bool(&node, &["drag_handle"]);

        let mut area_segura = None;
        let kind = match tag {
            "container" => NodeType::Container,
            "safearea" => {
                let sides = [
                    Self::get_attr_bool(&node, &["top"]),
                    Self::get_attr_bool(&node, &["right"]),
                    Self::get_attr_bool(&node, &["bottom"]),
                    Self::get_attr_bool(&node, &["left"]),
                ];
                // O valor é do `eval`: aqui a janela do Android ainda nem existe.
                area_segura = sides.iter().any(|s| *s).then_some(sides);
                NodeType::Container
            }
            "column" => NodeType::Column,
            "row" => NodeType::Row,
            "stack" => NodeType::Stack,
            "markdown" | "md" => {
                let content = Self::get_attr(&node, &["content", "source"])
                    .unwrap_or_else(|| Self::dedentar(&Self::texto_cru(&node)));
                let size =
                    Self::get_attr_num(&node, &["size"], NumAttr::Size, &mut numeric_templates);
                NodeType::Markdown { content, size }
            }
            "prose" => {
                let size =
                    Self::get_attr_num(&node, &["size"], NumAttr::Size, &mut numeric_templates);
                let color = Self::get_attr(&node, &["color"]);
                let content = Self::get_attr(&node, crate::parser::PROSE_CONTENT_ATTRS);
                match content {
                    // Conteúdo dinâmico: lido na avaliação, depois da interpolação.
                    Some(content) => {
                        let sintaxe = Self::get_attr(&node, PROSE_SYNTAX_ATTRS)
                            .and_then(|v| crate::prose::Sintaxe::parse(&v))
                            .unwrap_or_else(sintaxe_do_documento);
                        NodeType::Prose {
                            blocos: Vec::new(),
                            fonte: Some(crate::prose::FonteProse { sintaxe, content }),
                            size,
                            color,
                        }
                    }
                    None => {
                        let nos = crate::prose::de_xml(node);
                        let blocos = crate::prose::blocos(
                            &nos,
                            crate::prose::Opcoes {
                                confiavel: true,
                                leniente: false,
                            },
                        )
                        // `validate_prose` já recusou o erro com posição; aqui só
                        // sobra o caso de uma árvore montada sem passar por ele.
                        .unwrap_or_else(|e| vec![crate::prose::Bloco::Erro(e.msg)]);
                        // `selectable`: vira um texto simples selecionável — o preço é
                        // perder os trechos estilizados, os links e as figuras.
                        if Self::get_attr_bool(&node, &["selectable"]) {
                            Self::selecionavel(TextoFixo {
                                content: blocos
                                    .iter()
                                    .map(|b| b.texto_simples())
                                    .collect::<Vec<_>>()
                                    .join("\n\n"),
                                size,
                                color,
                                bold: Self::get_attr_bool(&node, &["bold"]),
                            })
                        } else {
                            NodeType::Prose {
                                blocos,
                                fonte: None,
                                size,
                                color,
                            }
                        }
                    }
                }
            }
            "text" | "span" => {
                // Text accepts its content either via the `content` attribute or
                // as a text child (`Textlorem ipsum</Text>`). The child wins when
                // both are present. Like HTML, child text is trimmed and any run of
                // whitespace is collapsed to a single space, so long texts can be
                // written across multiple indented lines.
                let child_content = Self::collect_child_text(&node);
                let content = if !child_content.is_empty() {
                    child_content
                } else {
                    Self::get_attr(&node, &["content", "text"]).unwrap_or_default()
                };
                let size =
                    Self::get_attr_num(&node, &["size"], NumAttr::Size, &mut numeric_templates);
                let bold = Self::get_attr_bool(&node, &["bold"]);
                let color = Self::get_attr(&node, &["color"]);
                if Self::get_attr_bool(&node, &["selectable"]) {
                    Self::selecionavel(TextoFixo {
                        content,
                        size,
                        color,
                        bold,
                    })
                } else {
                    NodeType::Text {
                        content,
                        size,
                        bold,
                        color,
                    }
                }
            }
            "button" => {
                let text = Self::get_attr(&node, &["text", "content"]).unwrap_or_default();
                let on_click = Self::get_attr(&node, &["on_click"]);
                let navigate_to = Self::get_attr(&node, &["navigate_to"]);
                let navigate_back = Self::get_attr_bool(&node, &["navigate_back"]);
                let color = Self::get_attr(&node, &["color"]);
                let button_type = Self::get_attr(&node, &["type"]).and_then(|t| {
                    match t.trim().to_ascii_lowercase().as_str() {
                        "submit" => Some(ButtonType::Submit),
                        "reset" => Some(ButtonType::Reset),
                        _ => None,
                    }
                });
                NodeType::Button {
                    text,
                    on_click,
                    navigate_to,
                    navigate_back,
                    color,
                    button_type,
                }
            }
            "textinput" | "input" => {
                let placeholder = Self::get_attr(&node, &["placeholder"]).unwrap_or_default();
                let mut value_var = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let mut on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                // `formControl="username"` without an explicit `value`/`onChange`
                // binds both to the control name, so `Form::sync_to_context`'s
                // `ctx.set(name, ...)` round-trips straight back into this input.
                if let Some(control) = &form_control {
                    if value_var.is_empty() {
                        value_var = control.clone();
                    }
                    if on_change.is_empty() {
                        on_change = control.clone();
                    }
                }
                let secure = Self::get_attr_bool(&node, &["secure", "password"]);
                let autofocus = Self::get_attr_bool(&node, &["autofocus"]);
                let menu_class = Self::get_attr(&node, &["menu_class"]);
                NodeType::TextInput {
                    placeholder,
                    value_var,
                    on_change,
                    secure,
                    autofocus,
                    menu_class,
                    on_blur: Self::get_attr(&node, &["on_blur"]).unwrap_or_default(),
                    commit_on_blur: Self::get_attr_bool(&node, &["commit_on_blur"]),
                    readonly: Self::get_attr_bool(&node, &["readonly"]),
                }
            }
            "textarea" | "texteditor" | "editor" => {
                let placeholder = Self::get_attr(&node, &["placeholder"]).unwrap_or_default();
                let value_var = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                let readonly = Self::get_attr_bool(&node, &["read_only"]);
                let menu_class = Self::get_attr(&node, &["menu_class"]);
                NodeType::TextArea {
                    placeholder,
                    value_var,
                    on_change,
                    readonly,
                    menu_class,
                    on_submit: Self::get_attr(&node, &["on_submit"]).unwrap_or_default(),
                    autofocus: Self::get_attr_bool(&node, &["autofocus"]),
                    fixo: None,
                }
            }
            "image" => {
                let source = Self::get_attr(&node, &["source", "src"]).unwrap_or_default();
                let clip = Self::get_attr(&node, &["clip"]);
                let clip_circle = clip
                    .map(|s| s.eq_ignore_ascii_case("circle"))
                    .unwrap_or(false);
                NodeType::Image {
                    source,
                    clip_circle,
                    zoom: Self::get_attr(&node, &["zoom"]).unwrap_or_default(),
                    on_zoom: Self::get_attr(&node, &["on_zoom"]).unwrap_or_default(),
                }
            }
            "svg" | "icon" => {
                let source = Self::get_attr(&node, &["source", "src"]).unwrap_or_default();
                let color = Self::get_attr(&node, &["color"]);
                NodeType::Svg { source, color }
            }
            "mdiarea" => NodeType::MdiArea,
            "mdisubwindow" => NodeType::MdiSubWindow {
                title: Self::get_attr(&node, &["title"]).unwrap_or_default(),
                x_var: Self::get_attr(&node, &["x", "x_var"]).unwrap_or_default(),
                y_var: Self::get_attr(&node, &["y", "y_var"]).unwrap_or_default(),
                w_var: Self::get_attr(&node, &["w", "w_var", "width_var"]).unwrap_or_default(),
                h_var: Self::get_attr(&node, &["h", "h_var", "height_var"]).unwrap_or_default(),
                default_w: Self::get_attr_f32(&node, &["default_w", "w_default"], 320.0),
                default_h: Self::get_attr_f32(&node, &["default_h", "h_default"], 220.0),
            },
            "qrcode" | "qr" => {
                // Sem "value"/"valor" na lista, de propósito: em todo widget
                // bindado deste motor esse nome carrega o NOME de uma chave
                // sem chaves (`value="volume"`), e o `content` daqui é o
                // oposto — um texto literal, quase sempre `{interpolado}`. Os
                // dois com o mesmo nome e semânticas opostas confundiria
                // quem escreve E a extensão do VS Code (que trata `value`
                // como "isto é o nome de uma chave" em qualquer tag).
                let content = Self::get_attr(&node, &["content"]).unwrap_or_default();
                let color = Self::get_attr(&node, &["color"]);
                NodeType::QrCode { content, color }
            }
            "scrollable" | "scroll" => {
                let direction = Self::get_attr(&node, &["direction", "axis"])
                    .unwrap_or_else(|| "vertical".to_string());
                NodeType::Scrollable {
                    direction,
                    on_end: Self::get_attr(&node, &["on_end"]).unwrap_or_default(),
                    end_margin: Self::get_attr(&node, &["end_margin"])
                        .and_then(|v| v.trim().parse::<f32>().ok())
                        .unwrap_or(crate::smooth_scroll::MARGEM_DO_FIM),
                    has_more: Self::get_attr(&node, &["has_more"]),
                    follow_end: Self::get_attr(&node, &["follow_end"]),
                }
            }
            "checkbox" | "check" => {
                let label = Self::get_attr(&node, &["label", "text"]).unwrap_or_default();
                let mut checked_var =
                    Self::get_attr(&node, &["checked", "value"]).unwrap_or_default();
                let mut on_toggle = Self::get_attr(&node, &["on_toggle"]).unwrap_or_default();
                // `formControl="aceite"` with no explicit `checked`/`onToggle`
                // binds both to the control name, so the box reads/writes
                // `ctx.aceite` and the `Form` can validate it (`rules`).
                if let Some(control) = &form_control {
                    if checked_var.is_empty() {
                        checked_var = control.clone();
                    }
                    if on_toggle.is_empty() {
                        on_toggle = control.clone();
                    }
                }
                let tristate = Self::get_attr_bool(&node, &["tri_state"]);
                NodeType::Checkbox {
                    label,
                    checked_var,
                    on_toggle,
                    tristate,
                }
            }
            "toggle" | "toggler" | "switch" => {
                let label = Self::get_attr(&node, &["label", "text"]).unwrap_or_default();
                let checked_var = Self::get_attr(&node, &["checked", "value"]).unwrap_or_default();
                let on_toggle = Self::get_attr(&node, &["on_toggle"]).unwrap_or_default();
                NodeType::Toggle {
                    label,
                    checked_var,
                    on_toggle,
                }
            }
            "rule" | "divider" | "hr" | "HR" => {
                let horizontal = Self::get_attr(&node, &["direction", "axis"])
                    .map(|s| !s.eq_ignore_ascii_case("vertical") && !s.eq_ignore_ascii_case("v"))
                    .unwrap_or(true);
                NodeType::Rule { horizontal }
            }
            "progressbar" | "progress" => {
                let value_var = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let parse_f32 = |keys: &[&str], default: f32| {
                    Self::get_attr(&node, keys)
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .unwrap_or(default)
                };
                let min = parse_f32(&["min", "minimum"], 0.0);
                let max = parse_f32(&["max", "maximum"], 100.0);
                let vertical = Self::get_attr_bool(&node, &["vertical"]);
                let show_value = Self::get_attr_bool(&node, &["show_value"]);
                let color = Self::get_attr(&node, &["color"]);
                NodeType::ProgressBar {
                    value_var,
                    min,
                    max,
                    vertical,
                    show_value,
                    color,
                }
            }
            // As três tags do Qt, uma primitiva só — muda quais seções entram.
            "timeedit" | "timepicker" | "dateedit" | "datepicker" | "datetimeedit"
            | "datetimepicker" => {
                let baixo = tag.to_ascii_lowercase();
                let tem_data = baixo.starts_with("date");
                let tem_hora = !baixo.starts_with("date") || baixo.starts_with("datetime");
                NodeType::DateTimeEdit {
                    value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                    date: tem_data,
                    time: tem_hora,
                    seconds: Self::get_attr_bool(&node, &["seconds"]),
                    // `format="br"` é só a ordem de exibição; a chave é ISO.
                    day_first: Self::get_attr(&node, &["format"]).is_some_and(|f| {
                        let f = f.trim().to_ascii_lowercase();
                        f == "br" || f == "dmy" || f == "dd/mm/yyyy"
                    }),
                    on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                    // Só faz sentido com seções de data: um popup de calendário
                    // num `timeedit` abriria uma grade que não escreve nada.
                    popup: tem_data && Self::get_attr_bool(&node, &["calendar_popup", "popup"]),
                    today: Self::get_attr(&node, &["today"]).unwrap_or_default(),
                    min: Self::get_attr(&node, &["min"]).unwrap_or_default(),
                    max: Self::get_attr(&node, &["max"]).unwrap_or_default(),
                }
            }
            // As três tags do calendário, uma primitiva só — muda o que um
            // clique grava e quantas grades aparecem.
            "calendar" | "monthyearpicker" | "daterangepicker" => {
                let baixo = tag.to_ascii_lowercase();
                let mes_ano = baixo.starts_with("monthyear") || baixo.starts_with("seletor_mes");
                let range = baixo.starts_with("daterange") || baixo.starts_with("seletor_interv");
                // `mode` sobrescreve o piso que a tag escolheu — é a escada do
                // Qt (dia → mês → ano) exposta como prop.
                let mode = Self::get_attr(&node, &["mode"])
                    .map(|m| match m.trim().to_ascii_lowercase().as_str() {
                        "month" | "monthyear" => 'M',
                        "year" => 'y',
                        _ => 'd',
                    })
                    .unwrap_or(if mes_ano { 'M' } else { 'd' });
                NodeType::Calendar {
                    value_var: Self::get_attr(&node, &["value", "start"]).unwrap_or_default(),
                    end_var: Self::get_attr(&node, &["end"]).unwrap_or_default(),
                    month_var: Self::get_attr(&node, &["month"]).unwrap_or_default(),
                    today: Self::get_attr(&node, &["today"]).unwrap_or_default(),
                    min: Self::get_attr(&node, &["min"]).unwrap_or_default(),
                    max: Self::get_attr(&node, &["max"]).unwrap_or_default(),
                    mode,
                    monday_first: Self::get_attr(&node, &["first_day"]).is_some_and(|d| {
                        let d = d.trim().to_ascii_lowercase();
                        d == "monday" || d == "segunda" || d == "1"
                    }),
                    months: Self::get_attr(&node, &["months"])
                        .and_then(|m| m.trim().parse::<u8>().ok())
                        .unwrap_or(1)
                        .clamp(1, 4),
                    range,
                    month_names: Self::get_attr(&node, &["month_names"]).unwrap_or_default(),
                    day_names: Self::get_attr(&node, &["day_names"]).unwrap_or_default(),
                    on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                }
            }
            "pagination" | "pageindicator" => {
                let dots = tag.eq_ignore_ascii_case("pageindicator");
                NodeType::Pagination {
                    dots,
                    value_var: Self::get_attr(&node, &["value", "page"]).unwrap_or_default(),
                    total: Self::get_attr(&node, &["total", "pages"]).unwrap_or_default(),
                    // Ímpar de propósito: uma janela par não tem centro, e o
                    // número atual ficaria fora do meio.
                    window: Self::get_attr(&node, &["window", "around"])
                        .and_then(|w| w.trim().parse::<usize>().ok())
                        .unwrap_or(5)
                        .clamp(1, 21),
                    ends: !Self::get_attr(&node, &["ends"]).is_some_and(|e| {
                        let e = e.trim().to_ascii_lowercase();
                        e == "false" || e == "0"
                    }),
                    on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                }
            }
            "wizardnav" | "wizard_nav" => {
                let attr = |nomes: &[&str]| Self::get_attr(&node, nomes).unwrap_or_default();
                NodeType::WizardNav {
                    value_var: attr(&["value", "step"]),
                    steps: attr(&["steps"]),
                    titles: attr(&["titles"]),
                    valid: attr(&["valid", "complete"]),
                    on_finish: attr(&["on_finish"]),
                    on_cancel: attr(&["on_cancel"]),
                    back_label: attr(&["back_label"]),
                    next_label: attr(&["next_label"]),
                    finish_label: attr(&["finish_label"]),
                    cancel_label: attr(&["cancel_label"]),
                    show_header: !Self::get_attr(&node, &["header"]).is_some_and(|h| {
                        let h = h.trim().to_ascii_lowercase();
                        h == "false" || h == "0"
                    }),
                }
            }
            "colorwheel" => NodeType::ColorWheel {
                value_var: Self::get_attr(&node, &["value", "color"]).unwrap_or_default(),
                size: Self::get_attr(&node, &["size"])
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .unwrap_or(220.0)
                    .clamp(80.0, 640.0),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                readonly: Self::get_attr_bool(&node, &["read_only"]),
            },
            "rating" => NodeType::Rating {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                max: Self::get_attr(&node, &["max", "count"]).unwrap_or_default(),
                filled: Self::get_attr(&node, &["filled", "icon"])
                    .unwrap_or_else(|| "★".to_string()),
                empty: Self::get_attr(&node, &["empty_icon"]).unwrap_or_else(|| "☆".to_string()),
                size: Self::get_attr(&node, &["size"])
                    .and_then(|s| s.trim().parse::<f32>().ok())
                    .unwrap_or(20.0),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                readonly: Self::get_attr_bool(&node, &["read_only"]),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
            },
            "maskedinput" => {
                let bruta = Self::get_attr(&node, &["mask", "format"]).unwrap_or_default();
                let mut value_var = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let mut on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                // Like `TextInput`: `formControl="cpf"` with no explicit
                // `value`/`onChange` binds both to the control name, so the
                // masked field reads/writes `ctx.cpf` straight.
                if let Some(control) = &form_control {
                    if value_var.is_empty() {
                        value_var = control.clone();
                    }
                    if on_change.is_empty() {
                        on_change = control.clone();
                    }
                }
                NodeType::MaskedInput {
                    value_var,
                    mask: mascara_preset(&bruta),
                    placeholder: Self::get_attr(&node, &["placeholder"]).unwrap_or_default(),
                    on_change,
                }
            }
            // As duas tags do painel flutuante, uma primitiva só — a mesma
            // divisão de `calendar`/`monthyearpicker`: muda o que ancora.
            "popover" | "popup" => {
                let centrado = tag.eq_ignore_ascii_case("popup");
                NodeType::Popover {
                    value_var: Self::get_attr(&node, &["value", "open"]).unwrap_or_default(),
                    placement: if centrado {
                        crate::anchored::Placement::Center
                    } else {
                        crate::anchored::Placement::parse(
                            &Self::get_attr(&node, &["placement"]).unwrap_or_default(),
                        )
                    },
                    align: crate::anchored::Align::parse(
                        &Self::get_attr(&node, &["align"]).unwrap_or_default(),
                    ),
                    offset: Self::get_attr(&node, &["offset"])
                        .and_then(|o| o.trim().parse::<f32>().ok())
                        .unwrap_or(4.0),
                    largura: Self::largura_painel(&node),
                    // `dismiss="false"` é a única forma escrita: o default é
                    // fechar, porque um painel que não fecha sozinho é uma
                    // armadilha, não um recurso.
                    dismiss: !Self::get_attr(&node, &["dismiss"]).is_some_and(|d| {
                        let d = d.trim().to_ascii_lowercase();
                        d == "false" || d == "0"
                    }),
                    trigger: !Self::get_attr(&node, &["trigger"]).is_some_and(|t| {
                        let t = t.trim().to_ascii_lowercase();
                        t == "none" || t == "nenhum" || t == "false" || t == "0"
                    }),
                    on_close: Self::get_attr(&node, &["on_close"]).unwrap_or_default(),
                }
            }
            "autocomplete" | "completer" => NodeType::Autocomplete {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                items_var: Self::get_attr(&node, &["items", "options"]).unwrap_or_default(),
                placeholder: Self::get_attr(&node, &["placeholder"]).unwrap_or_default(),
                min_chars: Self::get_attr(&node, &["min_chars"])
                    .and_then(|m| m.trim().parse::<usize>().ok())
                    .unwrap_or(1),
                max_items: Self::get_attr(&node, &["max_items"])
                    .and_then(|m| m.trim().parse::<usize>().ok())
                    .unwrap_or(8)
                    .clamp(1, 50),
                filter: !Self::get_attr(&node, &["filter"]).is_some_and(|f| {
                    let f = f.trim().to_ascii_lowercase();
                    f == "false" || f == "0"
                }),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
            },
            // ── Onda 6: a grade e a família que sai dela ──────────────
            "grid" => NodeType::Grid {
                columns: Self::get_attr(&node, &["columns", "cols"])
                    .unwrap_or_else(|| "1".to_string()),
                row_spacing: Self::get_attr(&node, &["row_spacing", "vspacing"])
                    .and_then(|v| v.trim().parse::<f32>().ok()),
            },
            "flow" | "wrap" => NodeType::Flow {
                row_spacing: Self::get_attr(&node, &["row_spacing", "vspacing"])
                    .and_then(|v| v.trim().parse::<f32>().ok()),
                item_width: Self::get_attr_num(
                    &node,
                    &["item_width"],
                    NumAttr::ItemWidth,
                    &mut numeric_templates,
                ),
            },
            // As duas tags da tabela, uma primitiva só — o cabeçalho é a
            // tabela sem o corpo, pelo padrão `dateedit`/`timeedit`.
            "tableview" | "tableheader" => {
                let baixo = tag.to_ascii_lowercase();
                NodeType::TableView {
                    items_var: Self::get_attr(&node, &["items", "rows"]).unwrap_or_default(),
                    columns_var: Self::get_attr(&node, &["columns", "cols"]).unwrap_or_default(),
                    value_var: Self::get_attr(&node, &["value", "selected"]).unwrap_or_default(),
                    multi: Self::get_attr(&node, &["mode", "selection"]).is_some_and(|m| {
                        let m = m.trim().to_ascii_lowercase();
                        m == "multi" || m == "multiple"
                    }),
                    sort_var: Self::get_attr(&node, &["sort"]).unwrap_or_default(),
                    widths_var: Self::get_attr(&node, &["widths", "resize"]).unwrap_or_default(),
                    header_only: baixo.starts_with("tableheader"),
                    row_height: Self::get_attr(&node, &["row_height", "virtualize"])
                        .and_then(|h| h.trim().parse::<f32>().ok())
                        .unwrap_or(0.0),
                    on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
                    on_sort: Self::get_attr(&node, &["on_sort"]).unwrap_or_default(),
                    row_var: Self::get_attr(&node, &["var", "as"])
                        .filter(|v| !v.trim().is_empty())
                        .unwrap_or_else(|| "row".to_string()),
                    row_key: Self::get_attr(&node, &["row_key"]).unwrap_or_default(),
                    header_class: Self::get_attr(&node, &["header_class"]).unwrap_or_default(),
                    row_class: Self::get_attr(&node, &["row_class"]).unwrap_or_default(),
                    look: None,
                }
            }
            "tablecolumn" => NodeType::TableColumn {
                key: Self::get_attr(&node, &["key", "field"]).unwrap_or_default(),
                label: Self::get_attr(&node, &["label", "title"]).unwrap_or_default(),
                align: Self::get_attr(&node, &["align"]).unwrap_or_default(),
                sort_key: Self::get_attr(&node, &["sort_key"]).unwrap_or_default(),
            },
            "treeview" => NodeType::TreeView {
                items_var: Self::get_attr(&node, &["items", "nodes"]).unwrap_or_default(),
                value_var: Self::get_attr(&node, &["value", "selected"]).unwrap_or_default(),
                open_var: Self::get_attr(&node, &["open", "expanded"]).unwrap_or_default(),
                indent: Self::get_attr(&node, &["indent"])
                    .and_then(|i| i.trim().parse::<f32>().ok())
                    .unwrap_or(16.0)
                    .clamp(0.0, 64.0),
                on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
            },
            "columnview" | "miller" => NodeType::ColumnView {
                items_var: Self::get_attr(&node, &["items", "nodes"]).unwrap_or_default(),
                value_var: Self::get_attr(&node, &["value", "path"]).unwrap_or_default(),
                column_width: Self::get_attr(&node, &["column_width"])
                    .and_then(|w| w.trim().parse::<f32>().ok())
                    .unwrap_or(180.0)
                    .clamp(60.0, 800.0),
                on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
            },
            // ── Onda 7 ──────────────────────────────────────────────────────
            //
            // Uma nota sobre os apelidos em pt-BR, que esta onda aprendeu por
            // um teste que quebrou: **um substantivo comum não pode virar
            // tag.** A primeira versão registrou `linha` para o
            // `linechart`, e com isso roubou o nome de todo componente que um
            // app chame de `Linha` — o parser mapeia a tag ANTES de procurar
            // componentes, então `component(name = Linha)` passava a ser
            // ignorado em silêncio. O mesmo valia para `display`, `barras`
            // e `pizza`. Os apelidos daqui ficam nos nomes que ninguém
            // usaria para um componente próprio (`grafico_linha`, `medidor`,
            // `minigrafico`), e a regra vale para a próxima onda.
            "dial" | "knob" => NodeType::Dial {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                min: Self::get_attr_f32(&node, &["min"], 0.0),
                max: Self::get_attr_f32(&node, &["max"], 100.0),
                step: Self::get_attr_f32(&node, &["step"], 1.0).max(0.0),
                size: Self::get_attr_f32(&node, &["size", "diameter"], 96.0),
                notches: Self::get_attr_f32(&node, &["notches", "ticks"], 0.0).max(0.0) as usize,
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                show_value: Self::get_attr_bool(&node, &["show_value"]),
                decimals: Self::get_attr_f32(&node, &["decimals"], 0.0).max(0.0) as usize,
                readonly: Self::get_attr_bool(&node, &["read_only"]),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                on_release: Self::get_attr(&node, &["on_release"]).unwrap_or_default(),
            },
            "gauge" => NodeType::Gauge {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                min: Self::get_attr_f32(&node, &["min"], 0.0),
                max: Self::get_attr_f32(&node, &["max"], 100.0),
                size: Self::get_attr_f32(&node, &["size"], 132.0),
                thickness: Self::get_attr_f32(&node, &["thickness"], 14.0),
                start: Self::get_attr_f32(&node, &["start"], 135.0),
                sweep: Self::get_attr_f32(&node, &["sweep", "angle"], 270.0),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                bands: Self::get_attr(&node, &["bands"]).unwrap_or_default(),
                needle: Self::get_attr_bool(&node, &["needle"]),
                // O número no meio é o default aqui, ao contrário do `dial`:
                // um medidor existe para ser lido, um knob para ser girado.
                show_value: Self::get_attr(&node, &["show_value"])
                    .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                    .unwrap_or(true),
                decimals: Self::get_attr_f32(&node, &["decimals"], 0.0).max(0.0) as usize,
                unit: Self::get_attr(&node, &["unit", "suffix"]).unwrap_or_default(),
                label: Self::get_attr(&node, &["label"]).unwrap_or_default(),
            },
            "lcdnumber" | "lcd" => NodeType::LcdNumber {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                digits: Self::get_attr_f32(&node, &["digits"], 0.0).max(0.0) as usize,
                size: Self::get_attr_f32(&node, &["size", "height"], 44.0),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                decimals: Self::get_attr_f32(&node, &["decimals"], 0.0).max(0.0) as usize,
                pad_zeros: Self::get_attr_bool(&node, &["pad", "zeros"]),
                ghost: Self::get_attr(&node, &["ghost", "dim"])
                    .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                    .unwrap_or(true),
            },
            // Uma tag a menos no motor: `sparkline` é `linechart` sem
            // moldura. Os defaults é que mudam, e é só o que muda.
            "linechart" | "sparkline" => {
                let mini = tag.eq_ignore_ascii_case("sparkline");
                NodeType::LineChart {
                    items_var: Self::get_attr(&node, &["items", "data"]).unwrap_or_default(),
                    series_var: Self::get_attr(&node, &["series", "series_var"])
                        .unwrap_or_default(),
                    min: Self::get_attr(&node, &["min"]).unwrap_or_default(),
                    max: Self::get_attr(&node, &["max"]).unwrap_or_default(),
                    color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                    area: Self::get_attr_bool(&node, &["area", "fill"]),
                    points: Self::get_attr(&node, &["points", "markers"])
                        .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                        .unwrap_or(false),
                    axes: Self::get_attr(&node, &["axes"])
                        .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                        .unwrap_or(!mini),
                    grid: Self::get_attr(&node, &["grid"])
                        .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                        .unwrap_or(!mini),
                    thickness: Self::get_attr_f32(
                        &node,
                        &["thickness", "width_line"],
                        if mini { 1.5 } else { 2.0 },
                    ),
                }
            }
            "barchart" => NodeType::BarChart {
                items_var: Self::get_attr(&node, &["items", "data"]).unwrap_or_default(),
                min: Self::get_attr(&node, &["min"]).unwrap_or_default(),
                max: Self::get_attr(&node, &["max"]).unwrap_or_default(),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                colorful: Self::get_attr_bool(&node, &["colorful", "multicolor"]),
                axes: Self::get_attr(&node, &["axes"])
                    .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                    .unwrap_or(true),
                grid: Self::get_attr(&node, &["grid"])
                    .map(|s| s.eq_ignore_ascii_case("true") || s == "1")
                    .unwrap_or(true),
            },
            "piechart" | "donut" => {
                let rosquinha = tag.eq_ignore_ascii_case("donut");
                NodeType::PieChart {
                    items_var: Self::get_attr(&node, &["items", "data"]).unwrap_or_default(),
                    size: Self::get_attr_f32(&node, &["size"], 180.0),
                    // `donut` é a mesma tag com o buraco já aberto — o mesmo
                    // atalho de `popup` para `popover(placement = center)`.
                    donut: Self::get_attr_f32(
                        &node,
                        &["donut", "hole"],
                        if rosquinha { 0.6 } else { 0.0 },
                    )
                    .clamp(0.0, 0.95),
                    percentages: Self::get_attr_bool(&node, &["percentages"]),
                    colors: Self::get_attr(&node, &["colors", "palette"]).unwrap_or_default(),
                }
            }
            // ── Onda 13 — o vocabulário de formas do `canvas` ─────────────
            //
            // A regra de apelido das ondas 7 e 9 vale aqui também: nada de
            // `forma` ou `desenho` como tag (seriam substantivos que um app
            // usaria para um componente). Os nomes são os do SVG, que ninguém
            // registra como componente.
            "canvas" => NodeType::Canvas,
            "path" | "arc" | "circle" | "rect" | "line" | "polyline" | "polygon" => {
                let kind = match tag.to_ascii_lowercase().as_str() {
                    "arc" => crate::shapes::FormaKind::Arc,
                    "circle" => crate::shapes::FormaKind::Circle,
                    "rect" => crate::shapes::FormaKind::Rect,
                    "line" => crate::shapes::FormaKind::Line,
                    "polyline" => crate::shapes::FormaKind::Polyline,
                    "polygon" => crate::shapes::FormaKind::Polygon,
                    _ => crate::shapes::FormaKind::Path,
                };
                NodeType::Shape {
                    kind,
                    geo: Self::shape_geo(&node),
                }
            }
            // ── Onda 9 ──────────────────────────────────────────────────────
            //
            // A regra de apelido que a Onda 7 aprendeu continua valendo, e esta
            // onda a pisou de novo: um substantivo comum não pode virar tag,
            // porque o parser mapeia a tag ANTES de procurar componentes e um
            // `component(name = Painel)` do app passaria a ser ignorado em
            // silêncio. Daí `divisor` e `roleta`, e nada de `painel` ou
            // `faixa`.
            //
            // E há uma segunda metade da regra, que só apareceu aqui: o apelido
            // também não pode ser o de **outra tag**. `deslizante` foi a
            // primeira escolha para o `swipeview` e já era o apelido do
            // `slider` desde sempre — o `match` casava no braço de cima e o
            // de baixo virava código morto. O compilador avisou
            // (`unreachable pattern`), o que não teria acontecido se a colisão
            // fosse com um componente do app.
            "splitter" | "panegrid" => {
                NodeType::Splitter {
                    max: Self::get_attr(&node, &["max"]).unwrap_or_default(),
                    sizes_var: Self::get_attr(&node, &["sizes", "value"]).unwrap_or_default(),
                    // `direction="v"`, `vertical="true"` e `orientation="vertical"`
                    // dizem a mesma coisa; a primeira letra decide.
                    vertical: Self::get_attr_bool(&node, &["vertical"])
                        || Self::get_attr(&node, &["direction", "orientation"])
                            .is_some_and(|d| d.trim().to_ascii_lowercase().starts_with('v')),
                    handle: Self::get_attr_f32(&node, &["handle", "thickness"], 6.0)
                        .clamp(2.0, 24.0),
                    min: Self::get_attr_f32(&node, &["min"], 60.0).max(0.0),
                }
            }
            "dock" | "dockwidget" => {
                let edge = Self::get_attr(&node, &["edge", "side"])
                    .map(|s| s.trim().to_ascii_lowercase())
                    .filter(|s| matches!(s.as_str(), "left" | "right" | "top" | "bottom"))
                    .unwrap_or_else(|| "left".to_string());
                NodeType::Dock {
                    mode_var: Self::get_attr(&node, &["mode", "value"]).unwrap_or_default(),
                    edge,
                    on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                    size_var: Self::get_attr(&node, &["size", "sizes"]).unwrap_or_default(),
                    float_x_var: Self::get_attr(&node, &["float_x", "x"]).unwrap_or_default(),
                    float_y_var: Self::get_attr(&node, &["float_y", "y"]).unwrap_or_default(),
                    title: Self::get_attr(&node, &["title"]).unwrap_or_default(),
                    min: Self::get_attr_f32(&node, &["min"], 120.0).max(0.0),
                    handle: Self::get_attr_f32(&node, &["handle"], 6.0).clamp(2.0, 24.0),
                    float_w: Self::get_attr_f32(&node, &["float_w"], 280.0).max(80.0),
                    float_h: Self::get_attr_f32(&node, &["float_h"], 220.0).max(60.0),
                }
            }
            "swipeview" => NodeType::SwipeView {
                value_var: Self::get_attr(&node, &["value", "index"]).unwrap_or_default(),
                threshold: Self::get_attr_f32(&node, &["threshold", "distance"], 120.0).max(16.0),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
            },
            "rangeslider" => {
                NodeType::RangeSlider {
                    // `start`/`end` são os mesmos nomes do `daterangepicker`,
                    // e de propósito: é o mesmo par de chaves, e quem já
                    // escreveu um não precisa aprender outro.
                    start_var: Self::get_attr(&node, &["start", "from"]).unwrap_or_default(),
                    end_var: Self::get_attr(&node, &["end", "to"]).unwrap_or_default(),
                    min: Self::get_attr_f32(&node, &["min"], 0.0),
                    max: Self::get_attr_f32(&node, &["max"], 100.0),
                    step: Self::get_attr_f32(&node, &["step"], 1.0).max(0.0),
                    size: Self::get_attr_f32(&node, &["size", "width"], 240.0).clamp(60.0, 1600.0),
                    color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
                    on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                    on_release: Self::get_attr(&node, &["on_release"]).unwrap_or_default(),
                    readonly: Self::get_attr_bool(&node, &["read_only"]),
                }
            }
            "tumbler" => NodeType::Tumbler {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                items: Self::get_attr(&node, &["items", "options"]).unwrap_or_default(),
                // Ímpar de propósito: uma janela par não tem centro, e o item
                // escolhido ficaria fora do meio. A mesma conta do `window` do
                // `pagination`.
                visible: {
                    let v = Self::get_attr_f32(&node, &["visible"], 3.0).clamp(1.0, 15.0) as usize;
                    if v.is_multiple_of(2) { v + 1 } else { v }
                },
                row: Self::get_attr_f32(&node, &["row", "item_height"], 34.0).clamp(14.0, 120.0),
                size: Self::get_attr_f32(&node, &["size", "width"], 120.0).clamp(40.0, 800.0),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
            },
            "delaybutton" => NodeType::DelayButton {
                text: Self::get_attr(&node, &["text", "label"]).unwrap_or_default(),
                action: Self::get_attr(&node, &["on_press", "on_click"]).unwrap_or_default(),
                delay: Self::get_attr_f32(&node, &["delay", "duration"], 1200.0)
                    .clamp(120.0, 20_000.0),
                size: Self::get_attr_f32(&node, &["size"], 84.0).clamp(32.0, 400.0),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
            },
            "rubberband" => NodeType::RubberBand {
                items: Self::get_attr(&node, &["items", "data"]).unwrap_or_default(),
                selection_var: Self::get_attr(&node, &["selection", "value", "selected"])
                    .unwrap_or_default(),
                on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
            },
            "surface" => NodeType::Surface {
                items: Self::get_attr(&node, &["items"]).unwrap_or_default(),
                columns: Self::get_attr(&node, &["columns"]).unwrap_or_default(),
                cell_width: Self::get_attr(&node, &["cell_width"]).unwrap_or_default(),
                cell_height: Self::get_attr(&node, &["cell_height"]).unwrap_or_default(),
                on_move: Self::get_attr(&node, &["on_move"]).unwrap_or_default(),
                on_select: Self::get_attr(&node, &["on_select"]).unwrap_or_default(),
                color: Self::get_attr(&node, &["color", "selection_color"]).unwrap_or_default(),
            },
            "draggable" => NodeType::Draggable {
                kind: Self::get_attr(&node, &["kind"]).unwrap_or_default(),
                data: Self::get_attr(&node, &["data"]).unwrap_or_default(),
                label: Self::get_attr(&node, &["label"]).unwrap_or_default(),
            },
            "dropzone" => NodeType::Dropzone {
                accepts: Self::get_attr(&node, &["accepts"]).unwrap_or_default(),
                on_drop: Self::get_attr(&node, &["on_drop"]).unwrap_or_default(),
                color: Self::get_attr(&node, &["color"]).unwrap_or_default(),
            },
            "otpinput" => NodeType::OtpInput {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                length: Self::get_attr(&node, &["length"]).unwrap_or_default(),
                mode: Self::get_attr(&node, &["mode"]).unwrap_or_default(),
                secure: Self::get_attr_bool(&node, &["secure", "password"]),
                size: Self::get_attr(&node, &["size"]).unwrap_or_default(),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
                on_complete: Self::get_attr(&node, &["on_complete"]).unwrap_or_default(),
            },
            "shortcutinput" | "keysequenceedit" => NodeType::ShortcutInput {
                value_var: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                placeholder: Self::get_attr(&node, &["placeholder", "hint"]).unwrap_or_default(),
                on_change: Self::get_attr(&node, &["on_change"]).unwrap_or_default(),
            },
            "shortcut" => NodeType::Shortcut {
                key: Self::get_attr(&node, &["key", "keys", "sequence"]).unwrap_or_default(),
                action: Self::get_attr(&node, &["on_press", "on_activate", "action"])
                    .unwrap_or_default(),
            },
            "radio" | "radiobutton" => {
                let label = Self::get_attr(&node, &["label", "text"]).unwrap_or_default();
                let value = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let group_var =
                    Self::get_attr(&node, &["group", "checked", "selected"]).unwrap_or_default();
                let on_change =
                    Self::get_attr(&node, &["on_change", "on_click"]).unwrap_or_default();
                NodeType::Radio {
                    label,
                    value,
                    group_var,
                    on_change,
                }
            }
            "slider" => {
                let value_var = Self::get_attr(&node, &["value"]).unwrap_or_default();
                let on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                let on_release = Self::get_attr(&node, &["on_release"]);
                let parse_f32 = |keys: &[&str], default: f32| {
                    Self::get_attr(&node, keys)
                        .and_then(|s| s.trim().parse::<f32>().ok())
                        .unwrap_or(default)
                };
                let min = parse_f32(&["min", "minimum"], 0.0);
                let max = parse_f32(&["max", "maximum"], 100.0);
                // O texto cru do `step` sobrevive ao parse: é dele que saem as
                // casas decimais da saída (ver `NodeType::Slider`).
                let step_raw = Self::get_attr(&node, &["step"]).unwrap_or_else(|| "1".to_string());
                let step = step_raw.trim().parse::<f32>().unwrap_or(1.0);
                let shift_step = Self::get_attr(&node, &["shift_step"])
                    .and_then(|s| s.trim().parse::<f32>().ok());
                let default =
                    Self::get_attr(&node, &["default"]).and_then(|s| s.trim().parse::<f32>().ok());
                let vertical = Self::get_attr_bool(&node, &["vertical"]);
                let color = Self::get_attr(&node, &["color"]);
                NodeType::Slider {
                    value_var,
                    on_change,
                    on_release,
                    min,
                    max,
                    step,
                    step_raw,
                    shift_step,
                    default,
                    vertical,
                    color,
                }
            }
            "space" | "spacer" => NodeType::Space,
            "spinner" | "busyindicator" | "busy_indicator" | "indicador_ocupado" | "carregando" => {
                let color = Self::get_attr(&node, &["color"]);
                NodeType::Spinner { color }
            }
            "audio" => {
                let src = Self::get_attr(&node, &["src", "source", "file"]).unwrap_or_default();
                // Sem `name`, o próprio caminho identifica a fonte.
                let name = Self::get_attr(&node, &["name", "id"]).unwrap_or_else(|| src.clone());
                NodeType::Audio {
                    name,
                    src,
                    autoplay: Self::get_attr_bool(&node, &["autoplay"]),
                    looping: Self::get_attr_bool(&node, &["loop"]),
                    volume: Self::get_attr(&node, &["volume"]).unwrap_or_else(|| "1".into()),
                    controls: Self::get_attr(&node, &["controls"])
                        .map(|v| !(v.eq_ignore_ascii_case("false") || v == "0"))
                        .unwrap_or(true),
                    on_ended: Self::get_attr(&node, &["on_ended"]),
                    on_error: Self::get_attr(&node, &["on_error"]),
                }
            }
            "video" => {
                let a = |nomes: &[&str]| Self::get_attr(&node, nomes).unwrap_or_default();
                let src = a(&["src", "source", "file"]);
                NodeType::Video(Box::new(crate::video::VideoNode {
                    // Sem `name`, o próprio endereço identifica a sessão.
                    name: Self::get_attr(&node, &["name", "id"]).unwrap_or_else(|| src.clone()),
                    src,
                    start: a(&["start"]),
                    autoplay: a(&["autoplay"]),
                    looping: a(&["loop"]),
                    muted: a(&["muted"]),
                    volume: a(&["volume"]),
                    speed: a(&["speed"]),
                    subtitle: a(&["subtitle"]),
                    subtitle_lang: a(&["subtitle_lang"]),
                    subtitles: a(&["subtitles"]),
                    subtitle_sidecar: a(&["subtitle_sidecar"]),
                    subtitle_encoding: a(&["subtitle_encoding"]),
                    subtitle_delay: a(&["subtitle_delay"]),
                    subtitle_style: a(&["subtitle_style"]),
                    subtitle_inset: a(&["subtitle_inset"]),
                    audio_lang: a(&["audio_lang"]),
                    network: a(&["network"]),
                    fit: a(&["fit"]),
                    max_render_height: a(&["max_render_height"]),
                    poster: a(&["poster"]),
                    state: a(&["state"]),
                    tracks: a(&["tracks"]),
                    mirror_state: a(&["mirror_state"]),
                    mirror_tracks: a(&["mirror_tracks"]),
                    on_ready: a(&["on_ready"]),
                    on_ended: a(&["on_ended"]),
                    on_error: a(&["on_error"]),
                    on_tracks: a(&["on_tracks"]),
                    gestures: a(&["gestures"]),
                    fullscreen_target: a(&["fullscreen_target"]),
                    keep_awake: a(&["keep_awake"]),
                }))
            }
            "seekbar" => {
                let a = |nome: &str| Self::get_attr(&node, &[nome]).unwrap_or_default();
                NodeType::Seekbar(Box::new(crate::blocos::SeekbarNode {
                    position: a("position"),
                    duration: a("duration"),
                    buffered: a("buffered"),
                    hover: a("hover"),
                    on_seek: a("on_seek"),
                    live: a("live"),
                    color: Self::get_attr(&node, &["color"]),
                }))
            }
            "idlearea" => {
                let a = |nome: &str| Self::get_attr(&node, &[nome]).unwrap_or_default();
                NodeType::IdleArea(Box::new(crate::blocos::IdleNode {
                    idle: a("idle"),
                    after: a("after"),
                    hold: a("hold"),
                    hide_cursor: a("hide_cursor"),
                    on_idle: a("on_idle"),
                    on_active: a("on_active"),
                }))
            }
            "filedrop" => {
                let a = |nome: &str| Self::get_attr(&node, &[nome]).unwrap_or_default();
                NodeType::FileDrop(Box::new(crate::blocos::FileDropNode {
                    accepts: a("accepts"),
                    over: a("over"),
                    on_drop: a("on_drop"),
                }))
            }
            "subtitlesample" => {
                let a = |nome: &str| Self::get_attr(&node, &[nome]).unwrap_or_default();
                NodeType::SubtitleSample {
                    text: a("text"),
                    subtitle_style: a("subtitle_style"),
                }
            }
            "flash" => NodeType::Flash {
                value: Self::get_attr(&node, &["value"]).unwrap_or_default(),
                duration: Self::get_attr(&node, &["duration"]).unwrap_or_default(),
            },
            "reveal" | "collapse" => {
                // `open` e `duration` ficam CRUS (`Option<String>`): os dois
                // chegam com `{…}` quando quem escreve é um builtin (o
                // `accordionitem` passa `duration="{duration|180}"`), e quem
                // resolve interpolação é o `eval`, não o parser.
                let open = Self::get_attr(&node, &["open", "show", "visible"]).unwrap_or_default();
                let duration = Self::get_attr(&node, &["duration", "ms"]);
                NodeType::Reveal {
                    open,
                    duration,
                    horizontal: Self::get_attr(&node, &["axis", "direction"]).is_some_and(|a| {
                        let a = a.trim().to_ascii_lowercase();
                        a == "x" || a == "horizontal" || a == "width"
                    }),
                }
            }
            "select" | "dropdown" | "picklist" | "combobox" | "combo" | "seletor" => {
                let options =
                    Self::get_attr(&node, &["options", "items", "source"]).unwrap_or_default();
                let mut value_var =
                    Self::get_attr(&node, &["value", "selected"]).unwrap_or_default();
                let mut on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                // `formControl="uf"` with no explicit `value`/`onChange` binds
                // both to the control name, so the `Form` can validate it.
                if let Some(control) = &form_control {
                    if value_var.is_empty() {
                        value_var = control.clone();
                    }
                    if on_change.is_empty() {
                        on_change = control.clone();
                    }
                }
                let placeholder = Self::get_attr(&node, &["placeholder"]).unwrap_or_default();
                let label_field =
                    Self::get_attr(&node, &["label_field"]).unwrap_or_else(|| "label".to_string());
                let value_field =
                    Self::get_attr(&node, &["value_field"]).unwrap_or_else(|| "value".to_string());
                let color = Self::get_attr(&node, &["color"]);
                NodeType::Select {
                    options,
                    value_var,
                    on_change,
                    placeholder,
                    label_field,
                    value_field,
                    color,
                }
            }
            "comboedit" | "editablecombo" | "editableselect" => {
                let options =
                    Self::get_attr(&node, &["options", "items", "source"]).unwrap_or_default();
                let value_var = Self::get_attr(&node, &["value", "selected"]).unwrap_or_default();
                let on_change = Self::get_attr(&node, &["on_change"]).unwrap_or_default();
                let on_select = Self::get_attr(&node, &["on_select"]).unwrap_or_default();
                let placeholder = Self::get_attr(&node, &["placeholder"]).unwrap_or_default();
                let label_field =
                    Self::get_attr(&node, &["label_field"]).unwrap_or_else(|| "label".to_string());
                let value_field =
                    Self::get_attr(&node, &["value_field"]).unwrap_or_else(|| "value".to_string());
                let color = Self::get_attr(&node, &["color"]);
                NodeType::ComboEdit {
                    options,
                    value_var,
                    on_change,
                    on_select,
                    placeholder,
                    label_field,
                    value_field,
                    color,
                }
            }
            "menubar" => NodeType::MenuBar,
            "menu" => {
                let label = Self::get_attr(&node, &["label", "text"]).unwrap_or_default();
                let icon = Self::get_attr(&node, &["icon"]);
                let disabled = Self::get_attr_bool(&node, &["disabled"]);
                let items = Self::get_attr(&node, &["items", "options", "source"]);
                NodeType::Menu {
                    label,
                    icon,
                    disabled,
                    items,
                    variant: Self::get_attr(&node, &["variant"]),
                    on_click: Self::get_attr(&node, &["on_click"]),
                    color: Self::get_attr(&node, &["color"]),
                }
            }
            "menuitem" => {
                let label = Self::get_attr(&node, &["label", "text"]).unwrap_or_default();
                let icon = Self::get_attr(&node, &["icon"]);
                let on_click = Self::get_attr(&node, &["on_click"]);
                let checked_var = Self::get_attr(&node, &["checked"]);
                let disabled = Self::get_attr_bool(&node, &["disabled"]);
                NodeType::MenuItem {
                    label,
                    icon,
                    on_click,
                    checked_var,
                    disabled,
                }
            }
            "menuseparator" => NodeType::MenuSeparator,
            "contextmenu" => {
                let items = Self::get_attr(&node, &["items", "options", "source"]);
                NodeType::ContextMenu { items }
            }
            "form" => {
                let on_submit = Self::get_attr(&node, &["on_submit"]);
                let on_validation_error = Self::get_attr(&node, &["on_validation_error"]);
                let validate_on = Self::get_attr(&node, &["validate_on"]);
                let error_prefix = Self::get_attr(&node, &["error_prefix"]);
                let name = Self::get_attr(&node, &["name"]);
                NodeType::Form {
                    on_submit,
                    on_validation_error,
                    name,
                    validate_on,
                    error_prefix,
                }
            }
            "include" => {
                let src = Self::get_attr(&node, &["src"]).unwrap_or_default();
                // Extract all other attributes as custom parameters
                let mut props = ContextMap::default();
                for attr in node.attributes() {
                    let attr_name = attr.name();
                    if attr_name != "src" {
                        props.insert(attr_name.to_string(), attr.value().to_string());
                    }
                }
                NodeType::Include { src, props }
            }
            // `lazy_import(href = "…", as = X)`: só a declaração; quem carrega é
            // o `import_component("X")` do Luau.
            "lazy_import" => NodeType::Link {
                rel: "lazy_import".to_string(),
                href: Self::get_attr(&node, &["href", "src", "from"]).unwrap_or_default(),
                name: Self::get_attr(&node, &["as", "name"]),
                global: false,
                scoped: false,
            },
            "import" => {
                let name = Self::get_attr(&node, &["name", "as"]).unwrap_or_default();
                let from = Self::get_attr(&node, &["from", "src", "path"]).unwrap_or_default();
                NodeType::Import { name, from }
            }
            "foreach" | "for" => {
                let items = Self::get_attr(&node, &["items", "source"]).unwrap_or_default();
                let var = Self::get_attr(&node, &["var"]).unwrap_or_default();
                let fallback = Self::get_attr(&node, FALLBACK_ATTRS);
                NodeType::ForEach {
                    items,
                    var,
                    fallback,
                }
            }
            // `<render component="{x}" …/>` — ver [`NodeType::Render`]. Todo
            // atributo que não é o nome vai para as props, como numa tag de
            // componente comum.
            "render" => {
                let component = Self::get_attr(&node, RENDER_COMPONENT_ATTRS).unwrap_or_default();
                let props = node
                    .attributes()
                    .filter(|a| !RENDER_COMPONENT_ATTRS.contains(&a.name()))
                    .map(|a| (a.name().to_string(), a.value().to_string()))
                    .collect();
                NodeType::Render { component, props }
            }
            // `template`: a single tag unifying `ForEach`/`If`/
            // `ElseIf`/`Else` under one name (Vue/Alpine's `<template
            // v-if>`/`template(x-for)`), which flavour it takes depends on
            // which attribute is present — `for-each`/`items` wins over
            // `else`/`else-if`/`if`/`cond` (same outer-precedence rule the
            // `for-each` attribute directive already has on ordinary
            // elements). A bare `template` with none of those hoists its
            // children unconditionally — for a component that needs more
            // than one root node without an artificial `Row`/`Column`.
            // To condition a loop's items, nest a directive INSIDE the body
            // rather than combining `for-each` with `if`/`cond` on the same
            // tag — the two aren't composable on one node here.
            "template" => {
                let items = Self::get_attr(&node, TEMPLATE_FOREACH_ATTRS);
                let var = Self::get_attr(&node, &["var"]).unwrap_or_default();
                let equals = Self::get_attr(&node, &["equals", "eq"]);
                let not_equals = Self::get_attr(&node, &["not_equals", "ne"]);
                let one_of = Self::get_attr(&node, &["one_of", "equals_any"]);
                let contains = Self::get_attr(&node, &["contains", "has"]);
                let matches = Self::get_attr(&node, &["matches"]);
                let empty = node.has_attribute("empty");
                let not_empty = node.has_attribute("not_empty");
                let is_else = node.has_attribute("else");
                let else_if_cond = Self::get_attr(&node, &["else_if"]);
                let if_cond = Self::get_attr(&node, &["if"]);

                if let Some(items) = items {
                    NodeType::ForEach {
                        items,
                        var,
                        fallback: Self::get_attr(&node, TEMPLATE_FALLBACK_ATTRS),
                    }
                } else if is_else {
                    NodeType::Else
                } else if let Some(cond) = else_if_cond {
                    NodeType::ElseIf {
                        cond,
                        equals,
                        not_equals,
                        one_of,
                        contains,
                        matches,
                        empty,
                        not_empty,
                    }
                } else if let Some(cond) = if_cond {
                    NodeType::If {
                        cond,
                        equals,
                        not_equals,
                        one_of,
                        contains,
                        matches,
                        empty,
                        not_empty,
                    }
                } else {
                    NodeType::If {
                        cond: "true".to_string(),
                        equals: None,
                        not_equals: None,
                        one_of: None,
                        contains: None,
                        matches: None,
                        empty: false,
                        not_empty: false,
                    }
                }
            }
            "app" => NodeType::App(Self::app_meta_from(&node)),
            // `tray`: os itens são lidos do XML aqui mesmo, como os `prop` de
            // um `props` — não são nós de layout, e o `check` de dentro nem
            // pode passar pelo `match` de tags (é apelido do `checkbox`).
            "tray" => NodeType::Tray(TrayMeta {
                icon: Self::get_attr(&node, TRAY_ICON_ATTRS)
                    .map(|i| i.trim().to_string())
                    .unwrap_or_default(),
                tooltip: Self::get_attr(&node, TRAY_TOOLTIP_ATTRS),
                items: node
                    .children()
                    .filter(Node::is_element)
                    .enumerate()
                    .map(|(i, item)| {
                        let kind = match item.tag_name().name().to_ascii_lowercase().as_str() {
                            "check" => TrayItemKind::Check,
                            "separator" => TrayItemKind::Separator,
                            _ => TrayItemKind::Item,
                        };
                        TrayItemDecl {
                            kind,
                            id: Self::get_attr(&item, TRAY_ITEM_ID_ATTRS)
                                .unwrap_or_else(|| format!("item{i}")),
                            label: Self::get_attr(&item, TRAY_ITEM_LABEL_ATTRS).unwrap_or_default(),
                            checked: Self::get_attr(&item, TRAY_ITEM_CHECKED_ATTRS),
                            on_click: Self::get_attr(&item, TRAY_ITEM_CLICK_ATTRS),
                        }
                    })
                    .collect(),
            }),
            "screen" => {
                // Só os metadados são lidos aqui; o achatamento (recursos viram
                // declarações da raiz, o resto vira o layout) acontece em
                // `parse_xml_with_source`, que é quem enxerga a raiz.
                // Valores mal formados não chegam aqui: `validate_header` roda
                // antes e transforma cada um num erro posicionado.
                NodeType::Screen(ScreenMeta {
                    title: Self::get_attr(&node, SCREEN_TITLE_ATTRS),
                    ..Self::window_meta_from(&node)
                })
            }
            // `dialog(name = "…")`: a declaração de um modal com corpo em
            // markup (Onda 8). Mora no `resources` ao lado do
            // `component(name = "…")`, e por um bom motivo — é o mesmo objeto:
            // um template registrado sob um nome. O que ele tem a mais é a
            // moldura (título, ícone, botões), que vira um `DialogSpec`.
            //
            // Não é um widget: nada desenha no lugar onde a tag está escrita. A
            // declaração viaja pendurada na raiz, como `Screen`/`Props`, e o
            // que a faz aparecer é a ação `dialog:nome`. É por isso que a tag
            // pode se dar ao luxo de tomar um substantivo comum sem repetir o
            // acidente do `linha` da Onda 7 (que roubava o nome de qualquer
            // componente `Linha`): `dialog` nunca é resolvida como
            // componente, ela é lida só aqui e só dentro do `resources`.
            "dialog" => NodeType::DialogDef(DialogMeta {
                name: Self::get_attr(&node, DEFINE_NAME_ATTRS)
                    .map(|n| n.trim().to_string())
                    .unwrap_or_default(),
                title: Self::get_attr(&node, SCREEN_TITLE_ATTRS),
                message: Self::get_attr(&node, DIALOG_MESSAGE_ATTRS),
                icon: Self::get_attr(&node, DIALOG_ICON_ATTRS),
                buttons: Self::get_attr(&node, DIALOG_BUTTONS_ATTRS),
                actions: dialog_actions(node),
                dismissible: Self::get_attr(&node, DIALOG_DISMISSIBLE_ATTRS)
                    .as_deref()
                    .and_then(parse_bool_value),
            }),
            // A MESMA tag em dois papéis, e o `name` é o que os separa.
            //
            // Sem atributo, ela é o **cabeçalho** de um arquivo que não é
            // janela — a casca do `.gv` importado por outro. Com `name`, ela é
            // uma **declaração** dentro do `resources`: o mesmo componente,
            // escrito ali em vez de num arquivo próprio. `validate_resources` /
            // `validate_header` já garantiram que cada forma está no lugar
            // certo (raiz sem nome, `resources` com nome), então aqui a
            // distinção é só a presença do atributo.
            "component" => match Self::get_attr(&node, DEFINE_NAME_ATTRS) {
                Some(nome) => NodeType::Define {
                    name: nome.trim().to_string(),
                },
                None => NodeType::ComponentRoot,
            },
            "resources" => NodeType::Resources,
            // O `src` já veio resolvido do dessugar (ver `gv::materializar_viewmodel`):
            // é a chave do `AssetSource`, não o caminho escrito no arquivo.
            "viewmodel" => {
                let can = Self::get_attr(&node, &["can"]).unwrap_or_default();
                NodeType::ViewModel {
                    src: Self::get_attr(&node, &["src", "href"]).unwrap_or_default(),
                    can: can
                        .split(',')
                        .map(str::trim)
                        .filter(|c| !c.is_empty())
                        .map(str::to_string)
                        .collect(),
                }
            }
            "computed" => NodeType::Computed {
                decls: node
                    .children()
                    .filter(Node::is_element)
                    .filter_map(|p| {
                        Some((
                            p.attribute("name")?.to_string(),
                            p.attribute("value")?.to_string(),
                        ))
                    })
                    .collect(),
                raiz: false,
            },
            "props" => {
                // As props são lidas do XML aqui mesmo (como os atributos do
                // `screen`), e não dos `children` montados abaixo: um `prop`
                // não é nó de layout nenhum, é uma linha de contrato. O que
                // chega aqui já passou por `validate_header` — nome ausente ou
                // repetido virou erro posicionado antes.
                NodeType::Props(
                    node.children()
                        .filter(Node::is_element)
                        .filter_map(|p| {
                            let tipo = Self::get_attr(&p, PROP_TYPE_ATTRS)
                                .and_then(|t| TipoProp::parse(&t));
                            Some(PropDecl {
                                name: Self::get_attr(&p, PROP_NAME_ATTRS)?,
                                default: Self::get_attr(&p, PROP_DEFAULT_ATTRS),
                                component: PROP_COMPONENT_ATTRS.iter().any(|a| p.has_attribute(*a))
                                    || tipo == Some(TipoProp::Componente),
                                estado: PROP_ESTADO_ATTRS.iter().any(|a| p.has_attribute(*a)),
                                chave: Self::get_attr(&p, PROP_CHAVE_ATTRS),
                                tipo,
                            })
                        })
                        .collect(),
                )
            }
            "prop" => NodeType::Prop,
            "link" => {
                let rel =
                    Self::get_attr(&node, &["rel"]).unwrap_or_else(|| "stylesheet".to_string());
                let href = Self::get_attr(&node, &["href", "src", "from"]).unwrap_or_default();
                let name = Self::get_attr(&node, &["as", "name"]);
                let global = Self::get_attr(&node, &["global"])
                    .is_some_and(|v| matches!(v.trim(), "true" | "1" | "yes" | ""));
                NodeType::Link {
                    rel,
                    href,
                    name,
                    global,
                    scoped: Self::get_attr_bool(&node, &["scoped"]),
                }
            }
            // `slot` — ver [`NodeType::Slot`]. Os filhos escritos dentro dele
            // ficam no nó (são o conteúdo de reserva); é o `eval` que decide
            // entre eles e o que veio do uso do componente.
            "slot" => NodeType::Slot {
                name: Self::get_attr(&node, &["name"]).filter(|n| !n.trim().is_empty()),
            },
            "style" | "stylesheet" => {
                // `style(href = "...")` (or `src`) is an external sheet, equivalent
                // to `link(rel = stylesheet)` (global unless `scoped = true`).
                // A bodied `style` is inline `.gss` source, local to the file
                // unless marked `global = true`.
                if let Some(href) = Self::get_attr(&node, &["href", "src", "from"]) {
                    NodeType::Link {
                        rel: "stylesheet".to_string(),
                        href,
                        name: None,
                        global: false,
                        scoped: Self::get_attr_bool(&node, &["scoped"]),
                    }
                } else {
                    // O corpo veio blindado em CDATA (ver `protect_style_bodies`),
                    // e o roxmltree entrega CDATA como nó de texto comum — então
                    // `.gss` com `<`, `&` ou tags citadas em comentário chega aqui
                    // verbatim, sem nunca ter sido lido como XML.
                    let css = node
                        .children()
                        .filter(|c| c.is_text())
                        .filter_map(|c| c.text())
                        .collect::<String>();
                    let global = Self::get_attr_bool(&node, &["global"]);
                    let scoped_pedida = Self::get_attr_bool(&node, &["scoped"]);
                    if global && scoped_pedida {
                        eprintln!(
                            "glacier-ui: style(scoped = true) é redundante com global = true"
                        );
                    }
                    // Decisão do dono: local por arquivo é o padrão. O global
                    // antigo agora precisa `style(global = true)`.
                    let scoped = !global;
                    // Linha do `style` no arquivo, para posicionar erros do
                    // `.gss` inline (o pré-processamento preserva linhas).
                    let line = node.document().text_pos_at(node.range().start).row;
                    NodeType::Style { css, scoped, line }
                }
            }
            _ => {
                // Any unknown tag is treated as a reference to another component
                // by its own name (e.g. PerfilCard(nome = "...")).
                // All attributes are forwarded as props.
                let mut props = ContextMap::default();
                // `:value="chave"` entra como a prop `value`: a marca de ligação
                // é de quem escreve o uso, e o template do componente continua
                // lendo `{value}`.
                for attr in node.attributes() {
                    let name = attr.name().strip_prefix(BIND_PREFIX).unwrap_or(attr.name());
                    props.insert(name.to_string(), attr.value().to_string());
                }
                NodeType::Component {
                    name: tag.to_string(),
                    props,
                }
            }
        };

        // Recursively parse children. Bare text nodes aren't elements, so
        // `from_node` skips them; instead we wrap any non-empty loose text in
        // an implicit `Text` node (HTML-style), collapsing whitespace runs the
        // same way `collect_child_text` does. Nodes that already consume their
        // text child (`Text`/`Span`) are excluded so the content isn't
        // duplicated.
        let wrap_loose_text = !matches!(
            kind,
            NodeType::Text { .. }
                | NodeType::Prose { .. }
                | NodeType::Markdown { .. }
                | NodeType::TextArea { fixo: Some(_), .. }
        );
        // Os itens de uma `tray` já foram lidos no braço dela; parseá-los de
        // novo como nós faria o `check` virar um checkbox perdido na árvore.
        let le_filhos = !matches!(
            kind,
            NodeType::App(_)
                | NodeType::Tray(_)
                | NodeType::Prose { .. }
                | NodeType::Markdown { .. }
                | NodeType::TextArea { fixo: Some(_), .. }
        );
        let mut children = Vec::new();
        for child in node.children().filter(|_| le_filhos) {
            // O `actions` de um `dialog` são os botões da moldura (lidos em
            // `dialog_actions`), não parte do corpo.
            if matches!(kind, NodeType::DialogDef(_)) && is_dialog_actions(child) {
                continue;
            }
            if let Some(child_node) = Self::from_node(child) {
                children.push(child_node);
            } else if wrap_loose_text && child.is_text() {
                let text = Self::normalize_text(child.text().unwrap_or_default());
                if !text.is_empty() {
                    children.push(empty_node(
                        NodeType::Text {
                            content: text,
                            size: None,
                            bold: false,
                            color: None,
                        },
                        Vec::new(),
                    ));
                }
            }
        }

        // O corpo de um `component(name = "…")` declarado no `resources` é
        // montado com a **mesma** regra do arquivo — o `props` desce como
        // declaração, o layout vira a raiz, vários irmãos viram um `Fragment`.
        // É isso que faz promover a declaração a arquivo (ou o contrário) ser
        // recortar e colar, sem reescrever nada. O `Define` fica com um filho
        // só: a árvore pronta para virar template.
        let children = if matches!(kind, NodeType::Define { .. } | NodeType::DialogDef(_)) {
            vec![corpo_de_componente(children)]
        } else {
            children
        };

        Some(Self {
            node_id: next_node_id(),
            kind,
            children: children.into(),
            numeric_templates,
            bool_templates,
            width,
            height,
            padding,
            spacing,
            virtualize,
            background,
            border_radius,
            border_width,
            class,
            id,
            max_width,
            max_height,
            hidden,
            invisivel: false,
            disabled,
            direction_inline,
            columns_inline,
            on_app_event,
            if_empty,
            if_not_empty,
            is_else,
            drag_handle,
            area_segura,
            look: caixa(Look {
                align_x,
                align_y,
                border_color,
                font,
                gradient,
                text_align,
                text_color,
                text_size: None,
                text_bold: None,
                pin_x,
                pin_y,
                anchor,
                slot_name,
                border_radius_corners,
                transition: None,
                font_weight: None,
                italic: false,
                line_height: None,
                box_shadow: None,
            }),
            interact: caixa(Interact {
                on_press,
                on_double_click,
                cursor,
                tooltip,
                tooltip_position,
                tooltip_delay,
                whats_this,
                role,
                aria_label,
                aria_hidden,
                busy,
            }),
            pseudo: None,
            cond: caixa(Cond {
                if_cond,
                if_equals,
                if_not_equals,
                if_one_of,
                if_contains,
                if_matches,
                if_platform,
                else_if_cond,
                for_each,
                for_each_var,
            }),
            drag: caixa(Drag {
                on_reorder,
                reorder_key,
                ..Default::default()
            }),
            form: caixa(FormBits {
                form_control,
                rules: form_rules,
                msg: form_msg,
                pattern: form_pattern,
                ..Default::default()
            }),
        })
    }

    /// Os atributos de **janela** de um nó (`size`, `min_size`, …), sem o `title`.
    /// Partilhado pelo `screen` de um arquivo avulso e pelo `app(...)` raiz.
    fn window_meta_from(node: &Node) -> ScreenMeta {
        ScreenMeta {
            title: None,
            size: Self::get_attr(node, SCREEN_SIZE_ATTRS)
                .as_deref()
                .and_then(parse_size_pair),
            min_size: Self::get_attr(node, SCREEN_MIN_SIZE_ATTRS)
                .as_deref()
                .and_then(parse_size_pair),
            resizable: Self::get_attr(node, SCREEN_RESIZABLE_ATTRS)
                .as_deref()
                .and_then(parse_bool_value),
            max_size: Self::get_attr(node, SCREEN_MAX_SIZE_ATTRS)
                .as_deref()
                .and_then(parse_size_pair),
            fixed_size: Self::get_attr(node, SCREEN_FIXED_SIZE_ATTRS)
                .as_deref()
                .and_then(parse_size_pair),
            decorations: Self::get_attr(node, SCREEN_DECORATIONS_ATTRS)
                .as_deref()
                .and_then(parse_bool_value),
            icon: Self::get_attr(node, SCREEN_ICON_ATTRS)
                .map(|i| i.trim().to_string())
                .filter(|i| !i.is_empty()),
        }
    }

    fn app_meta_from(node: &Node) -> AppMeta {
        AppMeta {
            id: Self::get_attr(node, APP_ID_ATTRS)
                .map(|s| s.trim().to_string())
                .unwrap_or_default(),
            single_instance: Self::get_attr(node, APP_SINGLE_INSTANCE_ATTRS)
                .as_deref()
                .and_then(parse_bool_value)
                .unwrap_or(false),
            remember_geometry: Self::get_attr(node, APP_REMEMBER_GEOMETRY_ATTRS)
                .as_deref()
                .and_then(parse_bool_value)
                .unwrap_or(false),
            window: Self::window_meta_from(node),
            antialiasing: Self::get_attr(node, APP_ANTIALIASING_ATTRS)
                .as_deref()
                .and_then(parse_bool_value),
            toast_period: Self::get_attr(node, APP_TOAST_PERIOD_ATTRS)
                .and_then(|v| v.trim().parse().ok()),
            reload_period: Self::get_attr(node, APP_RELOAD_PERIOD_ATTRS)
                .and_then(|v| v.trim().parse().ok()),
            font: Self::get_attr(node, APP_FONT_ATTRS)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            // Frente 8: o CSS é o padrão; só `legacy` (depreciado) pede o antigo.
            gss_color_css: Self::get_attr(node, APP_GSS_COLOR_ATTRS)
                .is_none_or(|v| v.trim() != "legacy"),
            busy_buttons: Self::get_attr(node, APP_BUSY_BUTTONS_ATTRS)
                .as_deref()
                .and_then(parse_bool_value)
                .unwrap_or(false),
            // Decisão do dono: local é o padrão. `global` é opt-out depreciado;
            // existe para app antigo enquanto `fmt --migrate` não roda.
            imports_local: Self::get_attr(node, APP_IMPORTS_ATTRS).is_none_or(|v| {
                if matches!(v.trim(), "global" | "globais") {
                    eprintln!("glacier-ui: app(imports = global) é depreciado; o padrão é local");
                    false
                } else {
                    matches!(v.trim(), "local" | "locais" | "")
                }
            }),
            busy_release_toast: Self::get_attr(node, APP_BUSY_RELEASE_ATTRS)
                .is_some_and(|v| v.trim() == "toast"),
            gss_strict: Self::get_attr(node, APP_GSS_STRICT_ATTRS)
                .as_deref()
                .and_then(parse_bool_value)
                .unwrap_or(false),
            mono_font: Self::get_attr(node, APP_MONO_FONT_ATTRS)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            application_id: Self::get_attr(node, APP_APPLICATION_ID_ATTRS)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty()),
            fonts: node
                .children()
                .filter(|c| c.is_element() && is_resources_tag(c.tag_name().name()))
                .flat_map(|r| r.children().filter(Node::is_element).collect::<Vec<_>>())
                .filter(|f| is_font_tag(f.tag_name().name()))
                .filter_map(|f| {
                    Some(FontDecl {
                        src: Self::get_attr(&f, FONT_SRC_ATTRS)?.trim().to_string(),
                        family: Self::get_attr(&f, FONT_FAMILY_ATTRS)
                            .map(|v| v.trim().to_string())
                            .filter(|v| !v.is_empty()),
                    })
                })
                .collect(),
        }
    }

    /// Parse a full XML string into UiNode, sem saber de que arquivo veio — os
    /// erros saem posicionados (linha/coluna) mas sem caminho. Prefira
    /// [`UiNode::parse_xml_in`] quando houver um arquivo a citar.
    pub fn parse_xml(xml: &str) -> Result<Self> {
        Self::parse_xml_in(xml, None)
    }

    /// Parse a full XML string into UiNode, citando `file` nos erros.
    ///
    /// A file may declare `import(name = "...", from = "...")` or
    /// `link(rel = stylesheet, href = "...")` at the top level, before its
    /// actual root element. To allow these sibling declarations the content is
    /// wrapped in a synthetic root before parsing; the declarations are then
    /// attached to the real root as children (they are stripped before
    /// rendering, so they have no visual effect but remain discoverable).
    ///
    /// A outra forma de escrever a mesma coisa é a **com cabeçalho**: um
    /// `screen(title = "…", size = "…")` como raiz, com as declarações agrupadas num
    /// `resources` e o layout depois dele. As duas convergem para a mesma
    /// árvore — o `screen` vira mais uma declaração ([`NodeType::Screen`],
    /// lida pelo daemon para o título/tamanho da janela) e o `resources` some.
    ///
    /// **Toda transformação feita aqui antes do parse preserva a contagem de
    /// linhas**, para o `line` que o roxmltree reporta ser o `line` do arquivo
    /// que o autor escreveu (ver [`crate::error::Diagnostic`]). O embrulho na
    /// raiz sintética fica na linha 1 (a coluna é descontada depois), e o corpo
    /// dos `style` é blindado com CDATA — que não introduz quebra de linha.
    pub fn parse_xml_in(xml: &str, file: Option<&str>) -> Result<Self> {
        Self::parse_xml_with_source(xml, xml, file)
    }

    /// Igual a [`UiNode::parse_xml_in`], mas recorta o trecho ofensor dos erros
    /// de `source` em vez de `xml`.
    ///
    /// Os dois diferem porque o motor **pré-processa** o markup antes de
    /// parseá-lo (tira o `script`, reescreve `else` como `else=""`): `xml` é o
    /// resultado dessas passadas — o texto que o roxmltree de fato viu, e a que
    /// as posições se referem — enquanto `source` é o arquivo como o autor o
    /// escreveu, que é o que ele espera ver de volta na mensagem de erro. Como
    /// as passadas preservam a contagem de linhas, a linha serve para os dois.
    pub fn parse_xml_with_source(xml: &str, source: &str, file: Option<&str>) -> Result<Self> {
        crate::perf::fase(crate::perf::Fase::Markup, || {
            Self::monta_do_xml(xml, source, file)
        })
    }

    fn monta_do_xml(xml: &str, source: &str, file: Option<&str>) -> Result<Self> {
        // `&nbsp;` isn't a predefined XML entity, so roxmltree would reject it.
        // Rewrite it to a literal non-breaking space (U+00A0) up front; the text
        // normalizer then preserves it as a hard space (see `normalize_text`).
        let prepared = protect_style_bodies(&mark_bindings(&xml.replace("&nbsp;", "\u{00A0}")));
        let wrapped = format!("{FRAGMENT_OPEN}{prepared}</__glacier_fragment__>");
        let doc = roxmltree::Document::parse(&wrapped).map_err(|e| xml_error(e, source, file))?;
        let fragment = doc.root_element();

        // O cabeçalho não desenha nada, então um engano nele é invisível em
        // tempo de execução: erra alto, antes de montar a árvore. É também aqui
        // que a obrigatoriedade mora — ver `validate_header`.
        if let Some(mut d) = validate_header(fragment, file)
            .or_else(|| validate_template_fallback(fragment))
            .or_else(|| validate_prose(fragment))
        {
            d = match file {
                Some(f) => d.in_file(f, source),
                None => d.with_source(source),
            };
            return Err(GlacierError::Xml(Box::new(d)));
        }

        // Uma ligação sem o `:` não é erro (o jeito antigo de escrever é todo assim), mas é a
        // família de bug que falha calada: avisa, com a linha.
        if file.is_some() {
            for d in unmarked_bindings(fragment) {
                let d = match file {
                    Some(f) => d.in_file(f, source),
                    None => d.with_source(source),
                };
                eprintln!("glacier-ui: aviso: {d}");
            }
        }

        let mut decls = Vec::new();
        let mut roots: Vec<Self> = Vec::new();
        for child in fragment.children() {
            if let Some(node) = Self::from_node(child) {
                if matches!(
                    node.kind,
                    NodeType::Import { .. } | NodeType::Link { .. } | NodeType::Style { .. }
                ) {
                    decls.push(node);
                } else {
                    roots.push(node);
                }
            }
        }

        // O cabeçalho não é layout nem desenha nada — é uma casca. Aqui ela se
        // abre: os metadados do `screen` viram mais uma declaração (como um
        // `style`), o `props` do `component` idem, o `resources` se
        // dissolve nas declarações que carrega, e os filhos restantes são o
        // layout de verdade — que segue daqui para baixo pelo mesmo caminho de
        // sempre. É por isso que o resto do motor (eval, widget, daemon) nunca
        // precisa saber que um cabeçalho existiu: depois deste bloco a árvore é
        // a mesma que a forma sem cabeçalho produzia até a 0.60.
        Self::assemble(decls, roots, source, file)
    }

    /// Abre a casca (`screen`/`component`) das `roots` e monta a árvore do
    /// template. É o miolo de [`UiNode::parse_xml_with_source`], extraído para o
    /// `app(...)` montar cada tela inline **pelo mesmo caminho** de um arquivo
    /// com raiz `screen`.
    fn assemble(
        mut decls: Vec<Self>,
        mut roots: Vec<Self>,
        source: &str,
        file: Option<&str>,
    ) -> Result<Self> {
        let mut header_is_empty = false;
        let mut header_tag = "screen";
        if roots.len() == 1
            && matches!(roots[0].kind, NodeType::Screen(_) | NodeType::ComponentRoot)
        {
            let header = roots.pop().expect("len checked");
            // O `component` é o mesmo cabeçalho sem metadados de janela: um
            // arquivo que não é janela nenhuma, só um pedaço de tela que outro
            // template importa. Daqui para baixo os dois se comportam igual.
            let meta = match header.kind {
                NodeType::Screen(meta) => Some(meta),
                _ => {
                    header_tag = "component";
                    None
                }
            };
            header_is_empty = true;
            for child in header.children.into_vec() {
                match child.kind {
                    // Tudo que está dentro do `resources` é declaração por
                    // construção — inclusive o que não for (um widget perdido
                    // ali dentro é stripado na avaliação, não desenha).
                    NodeType::Resources => decls.extend(child.children.into_vec()),
                    NodeType::Import { .. }
                    | NodeType::Link { .. }
                    | NodeType::Style { .. }
                    | NodeType::Props(_)
                    | NodeType::ViewModel { .. } => decls.push(child),
                    NodeType::Computed { decls: d, .. } => decls.push(empty_node(
                        NodeType::Computed {
                            decls: d,
                            raiz: true,
                        },
                        Vec::new(),
                    )),
                    _ => {
                        header_is_empty = false;
                        roots.push(child);
                    }
                }
            }
            if let Some(meta) = meta {
                decls.push(empty_node(NodeType::Screen(meta), Vec::new()));
            }
        }

        // Multiple top-level layout nodes become a `Fragment` (their siblings
        // are spliced into the parent at eval time) instead of silently keeping
        // only the first — so a component template can be an `if`/`else` pair
        // (or any list of siblings) with no wrapper node. A single root is kept
        // as-is for backwards compatibility. Declarations ride along as
        // children (they're stripped during evaluation) so `load_imports` /
        // `process_links` still find them.
        let mut root = match roots.len() {
            0 => {
                let (msg, hint) = if header_is_empty {
                    (
                        if header_tag == "screen" {
                            "o screen não tem conteúdo"
                        } else {
                            "o component não tem conteúdo"
                        },
                        "o que não está em resources é o layout — e ele não pode faltar \
                         (ex.: column… depois do )",
                    )
                } else {
                    (
                        "o template não tem nenhum elemento raiz",
                        "um template precisa de ao menos um nó de layout (ex.: Column…); \
                         só import/link/style não basta",
                    )
                };
                let mut d = Diagnostic::new(1, 1, msg).with_hint(hint);
                if let Some(f) = file {
                    d = d.in_file(f, source);
                }
                return Err(GlacierError::Xml(Box::new(d)));
            }
            1 => raiz_unica(roots.pop().expect("len checked")),
            _ => empty_node(NodeType::Fragment, roots),
        };
        root.children.to_mut().extend(decls);
        Ok(root)
    }

    /// Lê um arquivo cuja **raiz é `app(...)`** — o manifesto de um app com telas
    /// (ver `docs/PLANO_APP_TELAS.md`). `Ok(None)` quando a raiz é outra coisa
    /// (um `screen`/`component` de sempre), e quem chama segue o caminho antigo.
    ///
    /// `source` é o XML do arquivo **com os `script` ainda dentro**: eles não
    /// são XML (o corpo é Luau), então são tirados antes do parse — trocados por
    /// brancos, o que preserva linhas e colunas — e devolvidos, crus, na tela em
    /// cuja faixa de linhas caem. Cada tela inline passa depois por
    /// [`UiNode::assemble`], o mesmo caminho de um arquivo com raiz `screen`.
    pub(crate) fn parse_app_xml(source: &str, file: Option<&str>) -> Result<Option<AppManifest>> {
        if !first_tag_is_app(source) {
            return Ok(None);
        }
        let (blanked, scripts) = lift_scripts(source);
        let normalized = crate::eval::normalize_bare_directives(&blanked);
        let prepared =
            protect_style_bodies(&mark_bindings(&normalized.replace("&nbsp;", "\u{00A0}")));
        let wrapped = format!("{FRAGMENT_OPEN}{prepared}</__glacier_fragment__>");
        let doc = roxmltree::Document::parse(&wrapped).map_err(|e| xml_error(e, source, file))?;
        let fragment = doc.root_element();
        let fail = |d: Diagnostic| -> GlacierError {
            let d = match file {
                Some(f) => d.in_file(f, source),
                None => d.with_source(source),
            };
            GlacierError::Xml(Box::new(d))
        };
        let row = |pos: usize| doc.text_pos_at(pos).row;

        let topo: Vec<Node> = fragment.children().filter(Node::is_element).collect();
        let app_el = topo[0];
        if let Some(extra) = topo.get(1) {
            return Err(fail(
                diagnostic_at(*extra, format!("<{}> fora do app", extra.tag_name().name()))
                    .with_hint("o app(...) envolve o arquivo inteiro: é a única tag no topo"),
            ));
        }
        if let Some(d) = validate_app(app_el)
            .or_else(|| validate_resources(app_el, true))
            .or_else(|| validate_template_fallback(fragment))
            .or_else(|| validate_prose(fragment))
        {
            return Err(fail(d));
        }
        if file.is_some() {
            for d in unmarked_bindings(fragment) {
                let d = match file {
                    Some(f) => d.in_file(f, source),
                    None => d.with_source(source),
                };
                eprintln!("glacier-ui: aviso: {d}");
            }
        }

        let app = Self::app_meta_from(&app_el);
        let mut decls: Vec<Self> = Vec::new();
        let mut tray: Option<TrayMeta> = None;
        let mut screens: Vec<ScreenDecl> = Vec::new();
        // Nome de componente → onde foi declarado. O espaço de nomes é UM só (o
        // do app inteiro): dois iguais, mesmo em telas diferentes, se
        // sobrescreveriam em silêncio.
        let mut componentes: Vec<(String, String)> = Vec::new();
        let mut faixas: Vec<(u32, u32)> = Vec::new();
        // As linhas do(s) `resources` do próprio app: um `script` aqui é o do app.
        let mut app_faixas: Vec<(u32, u32)> = Vec::new();

        if let Some(d) = declara_componentes(app_el, "o resources do app", &mut componentes) {
            return Err(fail(d));
        }

        for child in app_el.children().filter(Node::is_element) {
            let tag = child.tag_name().name();
            if is_resources_tag(tag) {
                app_faixas.push((row(child.range().start), row(child.range().end)));
                for decl in child.children().filter(Node::is_element) {
                    let t = decl.tag_name().name();
                    if t.eq_ignore_ascii_case("style")
                        && Self::get_attr(&decl, &["scoped"])
                            .as_deref()
                            .and_then(parse_bool_value)
                            .unwrap_or(false)
                    {
                        return Err(fail(
                            diagnostic_at(decl, "style(scoped) no resources do app".to_string())
                                .with_hint(
                                    "scoped vale para UMA tela; no app o estilo é global — \
                                     tire o scoped, ou mova o style para a tela",
                                ),
                        ));
                    }
                }
                let Some(res) = Self::from_node(child) else {
                    continue;
                };
                for decl in res.children.into_vec() {
                    match decl.kind {
                        // A `font` já foi lida em `AppMeta::fonts`.
                        NodeType::Component { ref name, .. } if is_font_tag(name) => {}
                        NodeType::Tray(meta) => {
                            if tray.is_some() {
                                return Err(fail(
                                    diagnostic_at(child, "tray declarada duas vezes".to_string())
                                        .with_hint("um aplicativo tem no máximo uma tray"),
                                ));
                            }
                            tray = Some(meta);
                        }
                        _ => decls.push(decl),
                    }
                }
            } else if is_tray_tag(tag) {
                if let Some(d) = validate_tray(child) {
                    return Err(fail(d));
                }
                if tray.is_some() {
                    return Err(fail(
                        diagnostic_at(child, "tray declarada duas vezes".to_string())
                            .with_hint("um aplicativo tem no máximo uma tray"),
                    ));
                }
                if let Some(NodeType::Tray(meta)) = Self::from_node(child).map(|n| n.kind) {
                    tray = Some(meta);
                }
            } else if is_screen_tag(tag) {
                let decl = Self::parse_screen_decl(
                    child,
                    &doc,
                    &scripts,
                    &screens,
                    &mut componentes,
                    source,
                    file,
                    &fail,
                )?;
                faixas.push((row(child.range().start), row(child.range().end)));
                screens.push(decl);
            } else {
                return Err(fail(
                    diagnostic_at(child, format!("{tag} dentro do app")).with_hint(
                        "o app(...) tem `resources { … }` (declarações globais) e `screen(…)` \
                         (as telas); o layout vai dentro de uma screen",
                    ),
                ));
            }
        }

        if screens.is_empty() {
            return Err(fail(
                diagnostic_at(app_el, "o app não tem nenhuma tela".to_string())
                    .with_hint("declare ao menos uma: screen(name = home) { … }"),
            ));
        }
        // O `script` do `resources` do app é o do app inteiro; só um. Um
        // `script` fora de qualquer tela e fora desse `resources` não
        // pertence a ninguém: erro, em vez de sumir.
        let mut app_script: Option<String> = None;
        for (r, bloco) in &scripts {
            if faixas.iter().any(|(a, b)| r >= a && r <= b) {
                continue;
            }
            if app_faixas.iter().any(|(a, b)| r >= a && r <= b) {
                if app_script.is_some() {
                    return Err(fail(
                        Diagnostic::new(*r, 1, "mais de um script no resources do app")
                            .with_hint("o app tem um script só"),
                    ));
                }
                app_script = Some(bloco.clone());
                continue;
            }
            return Err(fail(
                Diagnostic::new(*r, 1, "script fora de uma screen").with_hint(
                    "o script de uma tela vive na tela: screen(name = x) { resources { script … } … }; \
                     o do app inteiro vive no resources do app: app(…) { resources { script … } … }",
                ),
            ));
        }
        Ok(Some(AppManifest {
            app,
            tray,
            decls,
            screens,
            script: app_script,
        }))
    }

    /// Lê um `screen(...)` filho do `app` — ver [`UiNode::parse_app_xml`].
    #[allow(clippy::too_many_arguments)]
    fn parse_screen_decl(
        sc: Node,
        doc: &roxmltree::Document,
        scripts: &[(u32, String)],
        anteriores: &[ScreenDecl],
        componentes: &mut Vec<(String, String)>,
        source: &str,
        file: Option<&str>,
        fail: &dyn Fn(Diagnostic) -> GlacierError,
    ) -> Result<ScreenDecl> {
        const NAME: &[&str] = &["name"];
        const INITIAL: &[&str] = &["initial"];
        const SRC: &[&str] = &["src"];

        for attr in sc.attributes() {
            let a = attr.name();
            if NAME.contains(&a)
                || INITIAL.contains(&a)
                || SRC.contains(&a)
                || SCREEN_TITLE_ATTRS.contains(&a)
            {
                continue;
            }
            let hint = if SCREEN_ATTR_GROUPS.iter().any(|g| g.contains(&a)) {
                "a screen é só CONTEÚDO: size, min_size, icon e o resto da janela vão no \
                 app(...) (a janela principal) ou na chamada \
                 open_window(\"nome\", { size = \"420 300\" }) (uma filha)"
            } else {
                "a screen aceita name, initial, title e src"
            };
            return Err(fail(
                diagnostic_at_attr(sc, attr, format!("atributo '{a}' na screen")).with_hint(hint),
            ));
        }
        if let Some(p) = sc
            .children()
            .filter(Node::is_element)
            .find(|n| is_props_tag(n.tag_name().name()))
        {
            return Err(fail(
                diagnostic_at(p, "props numa screen".to_string()).with_hint(
                    "props são o contrato de um componente; uma tela é aberta, não usada",
                ),
            ));
        }
        if let Some(d) = validate_resources(sc, false).or_else(|| validate_no_nested_header(sc)) {
            return Err(fail(d));
        }

        let src = Self::get_attr(&sc, SRC)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let name = Self::get_attr(&sc, NAME)
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .or_else(|| {
                src.as_deref().and_then(|s| {
                    std::path::Path::new(s)
                        .file_stem()
                        .map(|f| f.to_string_lossy().into_owned())
                })
            });
        let Some(name) = name else {
            return Err(fail(
                diagnostic_at(sc, "screen sem name nem src".to_string()).with_hint(
                    "toda tela tem um nome (é o de navigate_to/open_window): \
                     screen(name = home) { … }, ou screen(src = \"views/ajustes.gv\")",
                ),
            ));
        };
        if anteriores.iter().any(|s| s.name == name) {
            return Err(fail(
                diagnostic_at(sc, format!("tela '{name}' declarada duas vezes"))
                    .with_hint("o nome da tela é único no app"),
            ));
        }
        let initial = match sc.attributes().find(|a| INITIAL.contains(&a.name())) {
            None => false,
            Some(a) if a.value().trim().is_empty() => true,
            Some(a) => match parse_bool_value(a.value()) {
                Some(b) => b,
                None => {
                    return Err(fail(
                        diagnostic_at_attr(
                            sc,
                            a,
                            format!("valor inválido em initial=\"{}\"", a.value()),
                        )
                        .with_hint("um booleano é `true`/`false`"),
                    ));
                }
            },
        };
        if initial && anteriores.iter().any(|s| s.initial) {
            return Err(fail(
                diagnostic_at(sc, "duas telas `initial`".to_string())
                    .with_hint("só uma tela abre primeiro; tire o `initial` de uma delas"),
            ));
        }
        let title = Self::get_attr(&sc, SCREEN_TITLE_ATTRS);

        let tem_corpo = sc.children().any(|n| n.is_element());
        let source_kind = match (&src, tem_corpo) {
            (Some(_), true) => {
                return Err(fail(
                    diagnostic_at(sc, format!("a tela '{name}' tem `src` e corpo")).with_hint(
                        "ou o arquivo (src) ou o corpo escrito aqui — as duas coisas disputariam \
                         o conteúdo",
                    ),
                ));
            }
            (Some(src), false) => ScreenSource::File(src.clone()),
            (None, false) => ScreenSource::Rust,
            (None, true) => {
                if let Some(d) = declara_componentes(sc, &format!("a tela '{name}'"), componentes) {
                    return Err(fail(d));
                }
                let (r0, r1) = (
                    doc.text_pos_at(sc.range().start).row,
                    doc.text_pos_at(sc.range().end).row,
                );
                let mut dela = scripts.iter().filter(|(r, _)| *r >= r0 && *r <= r1);
                let script = dela.next().map(|(_, t)| t.clone());
                if dela.next().is_some() {
                    return Err(fail(
                        diagnostic_at(sc, format!("mais de um script na tela '{name}'"))
                            .with_hint("uma tela tem um script só"),
                    ));
                }
                let Some(node) = Self::from_node(sc) else {
                    return Err(fail(diagnostic_at(sc, "screen ilegível".to_string())));
                };
                let tree = Self::assemble(Vec::new(), vec![node], source, file)?;
                ScreenSource::Inline { tree, script }
            }
        };
        Ok(ScreenDecl {
            name,
            initial,
            title,
            source: source_kind,
        })
    }
}

/// Se a primeira tag do arquivo (pulando comentários, `<?xml?>` e espaço) é a
/// `app`. Decide, sem parsear, se o arquivo é um manifesto.
pub(crate) fn first_tag_is_app(xml: &str) -> bool {
    let mut rest = xml;
    loop {
        rest = rest.trim_start();
        if let Some(r) = rest.strip_prefix("<!--") {
            match r.find("-->") {
                Some(e) => rest = &r[e + 3..],
                None => return false,
            }
        } else if let Some(r) = rest.strip_prefix("<?") {
            match r.find("?>") {
                Some(e) => rest = &r[e + 2..],
                None => return false,
            }
        } else {
            break;
        }
    }
    let Some(r) = rest.strip_prefix('<') else {
        return false;
    };
    let nome: String = r
        .chars()
        .take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/')
        .collect();
    is_app_tag(&nome)
}

/// Tira os blocos `script` do texto, trocando cada um por brancos **do mesmo
/// tamanho em bytes** (as quebras de linha ficam): o corpo é Luau, não XML. Cada
/// bloco sai com a linha em que começava, para o `app(...)` entregar o script à
/// tela em cuja faixa ele cai.
fn lift_scripts(xml: &str) -> (String, Vec<(u32, String)>) {
    let mut out = String::with_capacity(xml.len());
    let mut found = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = crate::eval::find_script_open(&xml[cursor..]) {
        let open = cursor + rel;
        let Some(gt_rel) = xml[open..].find('>') else {
            break;
        };
        let gt = open + gt_rel;
        let end = if xml[..gt].ends_with('/') {
            gt + 1
        } else {
            match xml[gt + 1..].to_ascii_lowercase().find("</script>") {
                Some(c) => gt + 1 + c + "</script>".len(),
                None => break,
            }
        };
        out.push_str(&xml[cursor..open]);
        let block = &xml[open..end];
        for c in block.chars() {
            if c == '\n' {
                out.push('\n');
            } else {
                out.extend(std::iter::repeat_n(' ', c.len_utf8()));
            }
        }
        found.push((
            xml[..open].matches('\n').count() as u32 + 1,
            block.to_string(),
        ));
        cursor = end;
    }
    out.push_str(&xml[cursor..]);
    (out, found)
}

/// Registra os `component(name = "…")` do `resources` de `owner` em `componentes`
/// e devolve o erro de um nome repetido. O espaço de nomes é do app inteiro.
fn declara_componentes(
    owner: Node,
    dono: &str,
    componentes: &mut Vec<(String, String)>,
) -> Option<Diagnostic> {
    for res in owner.children().filter(Node::is_element) {
        if !is_resources_tag(res.tag_name().name()) {
            continue;
        }
        for decl in res.children().filter(Node::is_element) {
            if !is_component_tag(decl.tag_name().name()) {
                continue;
            }
            let Some(nome) = UiNode::get_attr(&decl, DEFINE_NAME_ATTRS) else {
                continue;
            };
            let nome = nome.trim().to_string();
            if let Some((_, onde)) = componentes.iter().find(|(n, _)| *n == nome) {
                return Some(
                    diagnostic_at(decl, format!("componente '{nome}' declarado duas vezes"))
                        .with_hint(format!(
                            "já existe em {onde}; os nomes de componente são do app inteiro \
                             (a tela não tem espaço de nomes próprio) — dê outro nome"
                        )),
                );
            }
            componentes.push((nome, dono.to_string()));
        }
    }
    None
}

/// Monta o **corpo** de um componente a partir dos filhos escritos dentro dele:
/// o `props` (e qualquer outra declaração) desce como filho-declaração, o
/// layout vira a raiz, e vários irmãos viram um [`NodeType::Fragment`].
///
/// É a mesma regra que [`UiNode::parse_xml_with_source`] aplica ao arquivo
/// inteiro, extraída para os dois caminhos partilharem: é isso que faz um
/// `component(name = X)` declarado no `resources` e um `x.gv` produzirem a
/// **mesma** árvore, e portanto promover um ao outro ser recortar e colar.
///
/// Um corpo sem layout nenhum sai como `Fragment` vazio — não desenha nada, mas
/// não quebra; quem transforma esse caso em erro posicionado é o
/// `validate_define`, que roda antes e enxerga o arquivo do autor.
/// A raiz única de um template. Se ela carrega uma diretiva de fluxo (`if =`,
/// `else_if =`, `else`, `:for_each`), vai dentro de um `Fragment`: é na
/// expansão dos FILHOS que as diretivas são lidas, e a raiz avaliada direto
/// perdia a dela — `column(if = @aba == "logs")` sozinho num componente
/// aparecia sempre, sem erro nenhum (G14 do `PLANO_LINGUAGEM_GV_GSS.md`).
fn raiz_unica(raiz: UiNode) -> UiNode {
    let tem_diretiva = raiz.if_cond().is_some()
        || raiz.else_if_cond().is_some()
        || raiz.is_else
        || raiz.for_each().is_some();
    if tem_diretiva {
        empty_node(NodeType::Fragment, vec![raiz])
    } else {
        raiz
    }
}

pub(crate) fn corpo_de_componente(filhos: Vec<UiNode>) -> UiNode {
    let mut decls = Vec::new();
    let mut roots = Vec::new();
    for filho in filhos {
        match filho.kind {
            NodeType::Resources => decls.extend(filho.children.into_vec()),
            NodeType::Import { .. }
            | NodeType::Link { .. }
            | NodeType::Style { .. }
            | NodeType::Props(_)
            | NodeType::ViewModel { .. } => decls.push(filho),
            NodeType::Computed { decls: d, .. } => decls.push(empty_node(
                NodeType::Computed {
                    decls: d,
                    raiz: true,
                },
                Vec::new(),
            )),
            _ => roots.push(filho),
        }
    }
    let mut raiz = match roots.len() {
        1 => raiz_unica(roots.pop().expect("len checked")),
        _ => empty_node(NodeType::Fragment, roots),
    };
    raiz.children.to_mut().extend(decls);
    raiz
}

/// Raiz sintética que envolve o documento para permitir declarações irmãs da
/// raiz real (`import`/`link`/`style` antes do nó de layout). Fica **na
/// linha 1**, então só desloca a *coluna* dessa linha — o que [`xml_error`]
/// desconta ao traduzir a posição de volta para o arquivo original.
const FRAGMENT_OPEN: &str = "<__glacier_fragment__>";

/// Traduz um erro do roxmltree — cuja posição se refere ao documento
/// **preprocessado** — num [`Diagnostic`] posicionado no arquivo **original**,
/// com o trecho ofensor e, quando a causa é uma pegadinha conhecida, uma dica.
fn xml_error(err: roxmltree::Error, original: &str, file: Option<&str>) -> GlacierError {
    let pos = err.pos();
    // Só a linha 1 carrega o prefixo da raiz sintética; nas demais a coluna já
    // é a do arquivo. `saturating_sub` protege contra um erro reportado dentro
    // do próprio prefixo (não deveria acontecer, mas não vale um panic).
    let col = if pos.row == 1 {
        pos.col.saturating_sub(FRAGMENT_OPEN.len() as u32).max(1)
    } else {
        pos.col
    };

    let mut d = Diagnostic::new(pos.row, col, xml_message(&err));
    d = match file {
        Some(f) => d.in_file(f, original),
        None => d.with_source(original),
    };
    if let Some(hint) = xml_hint(&err) {
        d = d.with_hint(hint);
    }
    GlacierError::Xml(Box::new(d))
}

/// A mensagem do erro, em português, para os casos que o motor sabe nomear —
/// e o texto do roxmltree (em inglês) para o resto, que é raro. O `Display` do
/// roxmltree termina em " at linha:coluna"; esse sufixo é cortado porque a
/// posição agora é responsabilidade do [`Diagnostic`] (e a dele se referiria ao
/// documento pré-processado, não ao arquivo do autor).
fn xml_message(err: &roxmltree::Error) -> String {
    use roxmltree::Error as E;
    match err {
        E::UnexpectedCloseTag(expected, actual, _) => {
            format!("esperava a tag de fechamento '{expected}', encontrei '{actual}'")
        }
        E::UnknownEntityReference(name, _) => format!("entidade '&{name};' desconhecida"),
        E::MalformedEntityReference(_) => "referência de entidade mal formada".to_string(),
        E::DuplicatedAttribute(name, _) => format!("atributo '{name}' repetido na mesma tag"),
        E::UnclosedRootNode => "o elemento raiz nunca é fechado".to_string(),
        E::UnexpectedEndOfStream => "o documento termina no meio de uma tag".to_string(),
        E::InvalidName(..) => "nome de tag ou atributo inválido".to_string(),
        E::InvalidComment(_) => "comentário XML mal formado".to_string(),
        other => {
            let raw = other.to_string();
            raw.rsplit_once(" at ")
                .map_or(raw.as_str(), |(head, _)| head)
                .to_string()
        }
    }
}

/// A dica ("como saio disso") para os erros de XML que o motor sabe reconhecer.
/// São exatamente as pegadinhas que já custaram tempo de depuração de verdade —
/// um XML mal formado por um `&` solto ou por uma tag de fechamento trocada é o
/// que 90% dos erros de template são na prática.
fn xml_hint(err: &roxmltree::Error) -> Option<&'static str> {
    use roxmltree::Error as E;
    Some(match err {
        E::UnexpectedCloseTag { .. } => {
            "tag de fechamento trocada ou aninhamento errado — confira a grafia \
             (maiúsculas contam: Column fecha com ) e se nenhuma tag \
             ficou aberta antes desta"
        }
        E::UnknownEntityReference(..) | E::MalformedEntityReference(..) => {
            "o XML só conhece &amp; &lt; &gt; &quot; &apos; (e &nbsp;, que o glacier \
             traduz) — para um `&` literal num atributo, escreva `&amp;`"
        }
        E::InvalidName(..) | E::UnknownToken(..) => {
            "nome de tag/atributo inválido — um `<` solto no texto precisa virar `&lt;`"
        }
        E::UnclosedRootNode | E::UnexpectedEndOfStream => {
            "tag aberta e nunca fechada — todo elemento sem filhos precisa terminar em `/>`"
        }
        E::InvalidComment(..) => {
            "comentário XML mal formado — `--` não pode aparecer dentro de `<!-- ... -->`"
        }
        E::DuplicatedAttribute(..) => "o mesmo atributo aparece duas vezes na tag",
        _ => return None,
    })
}

/// Blinda o corpo de cada `style…` envolvendo-o em `<![CDATA[…]]>`,
/// para que o parser de XML **nunca** olhe dentro dele.
///
/// Sem isso, o corpo do `style` é XML como qualquer outro texto — e um `<` no
/// CSS, ou uma tag citada num comentário do CSS (`/* .card vira Text */`),
/// vira um elemento de verdade aos olhos do roxmltree. O erro que sai daí é
/// dos piores possíveis: aponta o `` (linha errada) e reclama de uma
/// tag que o autor nunca abriu ("expected 'Text' tag, not 'style'"). Como o
/// corpo do `style` não é XML — é `.gss`, uma outra linguagem — a correção
/// certa é tirá-lo do alcance do parser, não pedir ao autor que escape o CSS.
///
/// Não introduz quebras de linha (os marcadores são inline), então a contagem
/// de linhas do documento — e portanto toda posição de erro — fica intacta.
/// Blocos já em CDATA, ou cujo corpo contenha o terminador `]]>`, são deixados
/// como estão (não há como aninhar CDATA; o caso não ocorre em `.gss` real).
fn protect_style_bodies(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() + 32);
    let mut rest = xml;

    loop {
        // Pula comentários inteiros: um `style` citado dentro de `<!-- -->`
        // não é um bloco de verdade e não deve ser tocado.
        let comment = rest.find("<!--");
        let style = find_style_open(rest);

        let Some(open) = style else {
            out.push_str(rest);
            return out;
        };
        if let Some(c) = comment
            && c < open
        {
            let end = rest[c..]
                .find("-->")
                .map(|e| c + e + 3)
                .unwrap_or(rest.len());
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }

        // `style(...)` — o corpo começa depois do `>` da tag de abertura. Uma
        // tag vazia (`style(href = "...")`) não tem corpo a proteger.
        let Some(gt) = rest[open..].find('>').map(|i| open + i) else {
            out.push_str(rest);
            return out;
        };
        let body_start = gt + 1;
        if rest[open..gt].ends_with('/') {
            out.push_str(&rest[..body_start]);
            rest = &rest[body_start..];
            continue;
        }
        let Some(close) = find_style_close(&rest[body_start..]).map(|i| body_start + i) else {
            out.push_str(rest);
            return out;
        };

        let body = &rest[body_start..close];
        out.push_str(&rest[..body_start]);
        if body.contains("]]>") || body.trim_start().starts_with("<![CDATA[") {
            out.push_str(body);
        } else {
            out.push_str("<![CDATA[");
            out.push_str(body);
            out.push_str("]]>");
        }
        rest = &rest[close..];
    }
}

/// Índice do próximo `<style`/`<Style` que abre uma tag de verdade (seguido de
/// espaço, `>` ou `/`, para não casar um `styles` qualquer).
///
/// A comparação é feita em **bytes**, não fatiando o `&str`: o texto que vem
/// depois de um `<` pode começar no meio de um caractere multi-byte (um `─` de
/// régua num comentário, por exemplo), e `&tail[..5]` entraria em pânico ali.
fn find_style_open(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut from = 0;
    while let Some(i) = s[from..].find('<').map(|i| from + i) {
        let name = bytes.get(i + 1..i + 6);
        let is_style = name.is_some_and(|n| n.eq_ignore_ascii_case(b"style"));
        // O caractere logo após o nome tem de terminá-lo (senão é `styles`).
        let terminated = matches!(
            bytes.get(i + 6),
            Some(b' ' | b'\t' | b'\n' | b'\r' | b'>' | b'/')
        );
        if is_style && terminated {
            return Some(i);
        }
        from = i + 1;
    }
    None
}

/// Índice do `` que fecha o bloco corrente (case-insensitive). Compara
/// em bytes pelo mesmo motivo de [`find_style_open`].
fn find_style_close(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut from = 0;
    while let Some(i) = s[from..].find("</").map(|i| from + i) {
        if bytes
            .get(i + 2..i + 7)
            .is_some_and(|n| n.eq_ignore_ascii_case(b"style"))
        {
            return Some(i);
        }
        from = i + 2;
    }
    None
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    // A regressão que motivou `protect_style_bodies`: uma tag citada num
    // comentário do CSS fazia o XML parser reclamar de uma tag que o autor
    // nunca abriu, apontando o ``. Agora o corpo do style é opaco.
    #[test]
    fn tag_em_comentario_de_css_nao_quebra_o_parse() {
        let xml = "<column>\n  <style>\n    /* o card vira <text> aqui */\n    .card { padding: 8; }\n  </style>\n  <text content=\"oi\" />\n</column>";
        let root = UiNode::parse_xml(xml).expect("o corpo do <style> não é XML");
        let css = root.children.iter().find_map(|c| match &c.kind {
            NodeType::Style { css, .. } => Some(css.as_str()),
            _ => None,
        });
        assert!(css.is_some_and(|c| c.contains(".card") && c.contains("text")));
    }

    // Um `<` literal no CSS (seletor imaginário, expressão) idem: é CSS, não XML.
    #[test]
    fn menor_que_literal_no_css_nao_quebra_o_parse() {
        let xml =
            "<column><style>.a { width: 10; } /* a < b */</style><text content=\"x\"/></column>";
        assert!(UiNode::parse_xml(xml).is_ok());
    }

    // Regressão: a varredura por `<style` não pode fatiar o `&str` por byte —
    // o texto após um `<` pode começar no meio de um caractere multi-byte (uma
    // régua `──` num comentário é o caso real que quebrou), e o fatiamento
    // entrava em pânico. Agora a comparação é em bytes.
    #[test]
    fn caractere_multibyte_apos_menor_que_nao_entra_em_panico() {
        let xml =
            "<column>\n  <!-- ── separador ────── -->\n  <text content=\"ação\" />\n</column>";
        assert!(UiNode::parse_xml(xml).is_ok());
    }

    // `style(href = "...")` (auto-fechada, sem corpo) continua virando um Link.
    #[test]
    fn style_sem_corpo_segue_virando_link() {
        let xml = "<column><style href=\"a.gss\" /><text content=\"x\"/></column>";
        let root = UiNode::parse_xml(xml).unwrap();
        assert!(
            root.children
                .iter()
                .any(|c| matches!(&c.kind, NodeType::Link { href, .. } if href == "a.gss"))
        );
    }

    // O erro precisa apontar o arquivo, a linha REAL e a coluna, e trazer a
    // linha ofensora — é o contrato do ponto "falhar apontando o dedo certo".
    #[test]
    fn erro_de_xml_traz_arquivo_linha_e_trecho() {
        let xml = "<column>\n  <text content=\"a\" />\n</Colunm>\n";
        let err = UiNode::parse_xml_in(xml, Some("views/home.xml")).unwrap_err();
        let d = err.diagnostic().expect("erro de XML tem diagnóstico");
        assert_eq!(d.file.as_deref(), Some("views/home.xml"));
        assert_eq!(d.line, 3, "a linha do </Colunm>");
        assert!(d.snippet.as_deref().is_some_and(|s| s.contains("Colunm")));
        assert!(d.hint.is_some(), "tag de fechamento trocada tem dica");
    }

    // Um erro na PRIMEIRA linha não pode herdar a coluna da raiz sintética
    // (22 chars) — antes o caret apontava para o meio do nada.
    #[test]
    fn coluna_da_linha_1_desconta_a_raiz_sintetica() {
        let err = UiNode::parse_xml_in("<column></row>", Some("t.xml")).unwrap_err();
        let d = err.diagnostic().unwrap();
        assert_eq!(d.line, 1);
        assert!(d.col <= 14, "coluna {} saiu do tamanho da linha", d.col);
    }

    // Template sem nó de layout tem mensagem própria (e dica), não um erro
    // genérico de XML. Sem `file`, porque um ARQUIVO sem cabeçalho já erra
    // antes, com outra mensagem (ver `cabecalho_obrigatorio_tests`).
    #[test]
    fn template_sem_raiz_tem_mensagem_propria() {
        let err = UiNode::parse_xml("<link rel=\"stylesheet\" href=\"a.gss\" />").unwrap_err();
        let d = err.diagnostic().unwrap();
        assert!(d.message.contains("raiz"), "{}", d.message);
        assert!(d.hint.is_some());
    }
}

/// A obrigatoriedade do cabeçalho (0.61) e os meios-termos que ela fecha.
///
/// A regra distingue pela **origem**, não pelo conteúdo: um arquivo sempre tem
/// cabeçalho; markup inline (`Template::Inline`, como os builtins da própria
/// lib) nunca precisa, porque não há arquivo nem janela a que um cabeçalho se
/// aplique.
#[cfg(test)]
mod cabecalho_obrigatorio_tests {
    use super::*;

    #[test]
    fn arquivo_sem_cabecalho_erra_ensinando_a_forma() {
        let err = UiNode::parse_xml_in("<column><text>oi</text></column>", Some("tela.gv"))
            .expect_err("arquivo sem cabeçalho não passa mais");
        let d = err.diagnostic().unwrap();
        assert!(d.message.contains("sem cabeçalho"), "{}", d.message);
        let hint = d.hint.as_deref().expect("o erro ensina a forma");
        assert!(hint.contains("screen"), "{hint}");
        assert!(hint.contains("component"), "{hint}");
    }

    #[test]
    fn markup_inline_segue_sendo_fragmento() {
        // É por aqui que passam os builtins (`Badge`, `TimePicker`): XML
        // compilado no binário, sem arquivo nem janela.
        UiNode::parse_xml(r#"<container><text content="x" /></container>"#)
            .expect("inline não exige cabeçalho");
    }

    /// O meio-termo que passava calado até a 0.60: o `screen` escrito como
    /// IRMÃO do layout. Os metadados eram recolhidos (a janela abria com o
    /// título certo), mas o layout virava um `Fragment` e ganhava um `column!`
    /// implícito em `shrink` por volta — um `height: fill` na raiz mudava de
    /// comportamento sem uma linha de aviso.
    #[test]
    fn cabecalho_irmao_do_layout_erra() {
        let err = UiNode::parse_xml_in(
            r#"<screen title="X" /><column height="fill" />"#,
            Some("tela.gv"),
        )
        .expect_err("<screen> ao lado do layout não é cabeçalho de nada");
        let d = err.diagnostic().unwrap();
        assert!(
            d.message.contains("não é a raiz do arquivo"),
            "{}",
            d.message
        );
    }

    #[test]
    fn cabecalho_no_meio_do_layout_erra() {
        let err = UiNode::parse_xml_in(
            r#"<component><column><component><text>x</text></component></column></component>"#,
            Some("c.gv"),
        )
        .expect_err("cabeçalho aninhado não desenha nada");
        let d = err.diagnostic().unwrap();
        assert!(d.message.contains("dentro do layout"), "{}", d.message);
    }

    #[test]
    fn resources_no_meio_do_layout_erra() {
        let err = UiNode::parse_xml_in(
            r#"<component><column><resources><style>.a{}</style></resources></column></component>"#,
            Some("c.gv"),
        )
        .expect_err("<resources> fundo no layout era stripado em silêncio");
        let d = err.diagnostic().unwrap();
        assert!(d.message.contains("dentro do layout"), "{}", d.message);
    }

    /// As duas formas continuam convergindo na mesma árvore — é o que faz o
    /// resto do motor não precisar saber que um cabeçalho existiu.
    #[test]
    fn com_e_sem_cabecalho_dao_o_mesmo_layout() {
        let com = UiNode::parse_xml_in(
            r#"<component><column class="a"><text>oi</text></column></component>"#,
            Some("c.gv"),
        )
        .unwrap();
        let sem = UiNode::parse_xml(r#"<column class="a"><text>oi</text></column>"#).unwrap();
        assert_eq!(com.class, sem.class);
        assert_eq!(com.children.len(), sem.children.len());
        assert!(matches!(
            (&com.kind, &sem.kind),
            (NodeType::Column, NodeType::Column)
        ));
    }
}

/// O `props` — o contrato de um componente com quem o usa (0.61).
#[cfg(test)]
mod props_tests {
    use super::*;

    fn props_de(xml: &str) -> Vec<PropDecl> {
        let ast = UiNode::parse_xml_in(xml, Some("c.gv")).expect("parseia");
        ast.children
            .iter()
            .find_map(|c| match &c.kind {
                NodeType::Props(p) => Some(p.clone()),
                _ => None,
            })
            .expect("o <props> viaja como declaração da raiz")
    }

    #[test]
    fn le_nome_e_default() {
        let p = props_de(
            r#"<component>
                <props>
                    <prop name="label" />
                    <prop name="accent" default="0" />
                </props>
                <column />
            </component>"#,
        );
        assert_eq!(p.len(), 2);
        assert_eq!(p[0].name, "label");
        assert_eq!(p[0].default, None, "sem default é obrigatória");
        assert_eq!(p[1].default.as_deref(), Some("0"));
    }

    /// Um `props` vazio não é o mesmo que nenhum: ele declara que o
    /// componente não aceita prop nenhuma (e a checagem passa a valer).
    #[test]
    fn props_vazio_e_um_contrato() {
        assert!(props_de(r#"<component><props></props><column /></component>"#).is_empty());
    }

    #[test]
    fn prop_sem_nome_erra() {
        let err = UiNode::parse_xml_in(
            r#"<component><props><prop default="x" /></props><column /></component>"#,
            Some("c.gv"),
        )
        .expect_err("prop sem name");
        assert!(err.to_string().contains("prop sem name"), "{err}");
    }

    #[test]
    fn prop_repetida_erra() {
        let err = UiNode::parse_xml_in(
            r#"<component><props><prop name="a" /><prop name="a" /></props><column /></component>"#,
            Some("c.gv"),
        )
        .expect_err("prop repetida");
        assert!(err.to_string().contains("declarada duas vezes"), "{err}");
    }

    #[test]
    fn tag_estranha_no_props_erra() {
        let err = UiNode::parse_xml_in(
            r#"<component><props><text>oi</text></props><column /></component>"#,
            Some("c.gv"),
        )
        .expect_err("só <prop> entra no <props>");
        assert!(err.to_string().contains("não é um prop"), "{err}");
    }

    /// Uma janela não tem quem lhe passe props — ela é aberta, não usada.
    #[test]
    fn props_num_screen_erra() {
        let err = UiNode::parse_xml_in(
            r#"<screen title="X"><props><prop name="a" /></props><column /></screen>"#,
            Some("t.gv"),
        )
        .expect_err("<props> não faz sentido numa janela");
        assert!(err.to_string().contains("props num screen"), "{err}");
    }
}

#[cfg(test)]
mod loose_text_tests {
    use super::*;

    fn text_of(node: &UiNode) -> Option<&str> {
        match &node.kind {
            NodeType::Text { content, .. } => Some(content.as_str()),
            _ => None,
        }
    }

    // Bare text inside a layout node is wrapped in an implicit `Text` child,
    // with whitespace collapsed HTML-style.
    #[test]
    fn loose_text_becomes_implicit_text() {
        let root = UiNode::parse_xml("<column>  ola   mundo  </column>").unwrap();
        assert!(matches!(root.kind, NodeType::Column));
        assert_eq!(root.children.len(), 1);
        assert_eq!(text_of(&root.children[0]), Some("ola mundo"));
    }

    // Text interleaved with elements yields one implicit `Text` per run.
    #[test]
    fn loose_text_interleaved_with_elements() {
        let root = UiNode::parse_xml("<row>antes<text content=\"meio\"/>depois</row>").unwrap();
        let contents: Vec<_> = root.children.iter().filter_map(text_of).collect();
        assert_eq!(contents, vec!["antes", "meio", "depois"]);
    }

    // A real `Text`/`Span` still consumes its own text child; no duplicate
    // implicit node is inserted alongside the parsed `content`.
    #[test]
    fn text_node_does_not_double_wrap() {
        let root = UiNode::parse_xml("<text>ola</text>").unwrap();
        assert_eq!(text_of(&root), Some("ola"));
        assert!(
            root.children.is_empty(),
            "text child was consumed, not re-wrapped"
        );
    }

    // Whitespace-only text between elements is dropped, not turned into an
    // empty `Text`.
    #[test]
    fn whitespace_only_text_is_ignored() {
        let root = UiNode::parse_xml("<column>\n  <text content=\"a\"/>\n</column>").unwrap();
        assert_eq!(root.children.len(), 1);
        assert_eq!(text_of(&root.children[0]), Some("a"));
    }

    // `&nbsp;` becomes a literal space that survives trimming and collapsing.
    #[test]
    fn nbsp_is_a_hard_space_and_not_trimmed() {
        // Leading/trailing NBSP is preserved (not trimmed).
        let root = UiNode::parse_xml("<text>&nbsp;ola&nbsp;</text>").unwrap();
        assert_eq!(text_of(&root), Some(" ola "));

        // Multiple NBSP are all preserved as spaces (hard, non-collapsing).
        let root = UiNode::parse_xml("<text>a&nbsp;&nbsp;&nbsp;b</text>").unwrap();
        assert_eq!(text_of(&root), Some("a   b"));
    }

    // A NBSP absorbs adjacent collapsible whitespace so it stays a single space.
    #[test]
    fn nbsp_absorbs_adjacent_whitespace() {
        let root = UiNode::parse_xml("<text>a &nbsp; b</text>").unwrap();
        assert_eq!(text_of(&root), Some("a b"));
    }

    // `&nbsp;` also works in loose text wrapped into an implicit `Text`.
    #[test]
    fn nbsp_in_loose_text() {
        let root = UiNode::parse_xml("<column>&nbsp;ola&nbsp;mundo&nbsp;</column>").unwrap();
        assert_eq!(root.children.len(), 1);
        assert_eq!(text_of(&root.children[0]), Some(" ola mundo "));
    }
}

/// A bare [`UiNode`] of `kind` with the given `children` and every optional
/// field defaulted — used for synthetic nodes the parser inserts (e.g. the
/// `Fragment` wrapping multiple top-level nodes).
pub(crate) fn empty_node(kind: NodeType, children: Vec<UiNode>) -> UiNode {
    UiNode {
        node_id: next_node_id(),
        kind,
        children: children.into(),
        numeric_templates: Vec::new(),
        bool_templates: Vec::new(),
        width: None,
        height: None,
        padding: None,
        spacing: None,
        virtualize: None,
        background: None,
        border_radius: None,
        border_width: None,
        class: None,
        id: None,
        max_width: None,
        max_height: None,
        hidden: None,
        invisivel: false,
        disabled: None,
        direction_inline: false,
        columns_inline: false,
        on_app_event: None,
        if_empty: false,
        if_not_empty: false,
        is_else: false,
        drag_handle: false,
        area_segura: None,
        look: None,
        interact: None,
        pseudo: None,
        cond: None,
        drag: None,
        form: None,
    }
}

/// A forma **com cabeçalho** (`screen` + `resources`) e a forma solta, que
/// existe desde sempre, precisam terminar na mesma árvore — só o parse as
/// distingue. É o que estes testes fixam.
#[cfg(test)]
mod screen_tests {
    use super::*;

    /// Extrai a declaração de janela de uma raiz parseada.
    fn meta_of(root: &UiNode) -> Option<&ScreenMeta> {
        root.children.iter().find_map(|c| match &c.kind {
            NodeType::Screen(m) => Some(m),
            _ => None,
        })
    }

    #[test]
    fn screen_declara_metadados_da_janela() {
        let xml = r#"<screen title="Detalhe" size="960 700" min_size="640 480" resizable="false">
            <resources><style>.a { padding: 4; }</style></resources>
            <column><text content="oi" /></column>
        </screen>"#;
        let root = UiNode::parse_xml(xml).expect("parse");
        let meta = meta_of(&root).expect("o <screen> vira uma declaração na raiz");
        assert_eq!(meta.title.as_deref(), Some("Detalhe"));
        assert_eq!(meta.size, Some((960.0, 700.0)));
        assert_eq!(meta.min_size, Some((640.0, 480.0)));
        assert_eq!(meta.resizable, Some(false));
    }

    /// O ponto da mudança: o layout da raiz é o mesmo com e sem cabeçalho, e as
    /// declarações continuam penduradas onde o motor já as procura.
    #[test]
    fn com_e_sem_cabecalho_dao_o_mesmo_layout() {
        let solto = r#"<style>.a { padding: 4; }</style>
            <column><text content="oi" /></column>"#;
        let com_cabecalho = r#"<screen title="T">
            <resources><style>.a { padding: 4; }</style></resources>
            <column><text content="oi" /></column>
        </screen>"#;

        let a = UiNode::parse_xml(solto).expect("parse solto");
        let b = UiNode::parse_xml(com_cabecalho).expect("parse com cabeçalho");

        assert!(matches!(a.kind, NodeType::Column));
        assert!(matches!(b.kind, NodeType::Column), "o layout vira a raiz");
        assert_eq!(
            a.children.len(),
            b.children.len() - 1,
            "b tem o <screen> a mais"
        );

        let css = |n: &UiNode| {
            n.children.iter().find_map(|c| match &c.kind {
                NodeType::Style { css, .. } => Some(css.trim().to_string()),
                _ => None,
            })
        };
        assert_eq!(
            css(&a),
            css(&b),
            "o <style> chega igual pelos dois caminhos"
        );
        assert!(meta_of(&a).is_none(), "sem cabeçalho, sem metadados");
    }

    /// Vários nós de layout dentro do `screen` viram um `Fragment`, como já
    /// acontecia com vários nós soltos na raiz.
    #[test]
    fn varios_filhos_de_layout_viram_fragment() {
        let xml = r#"<screen><column /><column /></screen>"#;
        let root = UiNode::parse_xml(xml).expect("parse");
        assert!(matches!(root.kind, NodeType::Fragment));
        assert_eq!(root.children.len(), 3, "dois layouts + a declaração");
    }

    #[test]
    fn separadores_de_tamanho_aceitos() {
        for raw in ["960 700", "960x700", "960, 700", " 960  700 "] {
            assert_eq!(parse_size_pair(raw), Some((960.0, 700.0)), "'{raw}'");
        }
        for raw in ["960", "960 700 8", "largo alto", ""] {
            assert_eq!(parse_size_pair(raw), None, "'{raw}'");
        }
    }

    /// Um `screen` só com recursos não é uma tela — e o erro diz isso, em vez
    /// de repetir a mensagem genérica de template sem raiz.
    #[test]
    fn screen_sem_layout_erra_falando_do_screen() {
        let xml = r#"<screen title="T"><resources><style>.a { padding: 4; }</style></resources></screen>"#;
        let err = UiNode::parse_xml(xml).expect_err("um <screen> sem conteúdo não é uma tela");
        assert!(
            err.to_string().contains("screen não tem conteúdo"),
            "mensagem inesperada: {err}"
        );
    }

    /// `title` e `size` do `<screen>` viram metadado, e o `<resources>` se dissolve nas declarações da
    /// raiz. (Os apelidos em português — `tela`/`titulo`/`tamanho`/`recursos` — saíram na 0.149.0.)
    #[test]
    fn screen_com_title_size_e_resources() {
        let xml = r#"<screen title="Detalhe" size="800 600">
            <resources><style>.a { padding: 4; }</style></resources>
            <column />
        </screen>"#;
        let root = UiNode::parse_xml(xml).expect("parse");
        let meta = meta_of(&root).expect("declaração");
        assert_eq!(meta.title.as_deref(), Some("Detalhe"));
        assert_eq!(meta.size, Some((800.0, 600.0)));
        assert!(
            root.children
                .iter()
                .any(|c| matches!(c.kind, NodeType::Style { .. })),
            "o <resources> se dissolve nas declarações da raiz"
        );
    }

    /// O `screen` sem atributo nenhum é só uma casca de agrupamento: não vira
    /// metadado (`is_empty`), e o daemon não tem o que aplicar.
    #[test]
    fn screen_sem_atributos_nao_opina() {
        let xml = "<screen><column /></screen>";
        let root = UiNode::parse_xml(xml).expect("parse");
        assert!(meta_of(&root).is_some_and(|m| m.is_empty()));
    }
}

/// O cabeçalho é a parte do template que não desenha: um engano ali não produz
/// sintoma visual nenhum — a tela abre igual, só que sem o que o autor escreveu.
/// Estes testes fixam que cada engano vira erro, e não silêncio.
#[cfg(test)]
mod header_diagnostics_tests {
    use super::*;

    fn erro(xml: &str) -> String {
        UiNode::parse_xml(xml)
            .expect_err("o cabeçalho deveria ser recusado")
            .to_string()
    }

    #[test]
    fn atributo_desconhecido_no_screen() {
        let msg = erro(r#"<screen titel="Detalhe"><column /></screen>"#);
        assert!(msg.contains("atributo 'titel' desconhecido"), "{msg}");
        assert!(
            msg.contains("title, size, min_size, max_size, fixed_size"),
            "a dica lista os aceitos: {msg}"
        );
    }

    #[test]
    fn widget_dentro_do_resources() {
        let xml = r#"<screen title="T">
            <resources>
                <style>.a { padding: 4; }</style>
                <button text="oi" />
            </resources>
            <column />
        </screen>"#;
        let msg = erro(xml);
        assert!(msg.contains("button não é uma declaração"), "{msg}");
        assert!(
            msg.contains("depois do "),
            "a dica diz para onde mover: {msg}"
        );
    }

    /// A linha citada é a do arquivo do autor, não a do documento embrulhado na
    /// raiz sintética.
    #[test]
    fn erro_aponta_a_linha_do_autor() {
        let xml = "<screen title=\"T\">\n    <resources>\n        <text content=\"x\" />\n    </resources>\n    <column />\n</screen>";
        let msg = erro(xml);
        assert!(msg.contains("3:"), "esperava a linha 3: {msg}");
    }

    #[test]
    fn tamanho_pela_metade_ou_com_unidade() {
        for bad in ["960", "960px 700px", "largo alto"] {
            let msg = erro(&format!(r#"<screen size="{bad}"><column /></screen>"#));
            assert!(msg.contains("valor inválido"), "'{bad}': {msg}");
            assert!(msg.contains("par de números"), "'{bad}': {msg}");
        }
    }

    #[test]
    fn booleano_que_nao_e_booleano() {
        let msg = erro(r#"<screen resizable="talvez"><column /></screen>"#);
        assert!(msg.contains("valor inválido"), "{msg}");
        assert!(msg.contains("`true`/`false`"), "{msg}");
    }

    #[test]
    fn resources_fora_do_screen() {
        let msg = erro(r#"<resources><style>.a { padding: 4; }</style></resources><column />"#);
        assert!(msg.contains("fora de um cabeçalho"), "{msg}");
        assert!(
            msg.contains("component"),
            "a dica cita as duas raízes: {msg}"
        );
    }

    #[test]
    fn resources_nao_leva_atributo() {
        let msg = erro(
            r#"<screen><resources scoped="true"><style>.a { padding: 4; }</style></resources><column /></screen>"#,
        );
        assert!(
            msg.contains("atributo 'scoped' desconhecido no resources"),
            "{msg}"
        );
    }

    /// E o que é válido continua válido — inclusive as declarações soltas dentro
    /// do `screen`, sem `resources`, que é a forma curta para um arquivo
    /// pequeno.
    #[test]
    fn cabecalho_valido_passa() {
        let completo = r#"<screen title="T" size="960 700" min_size="640 480" resizable="false">
            <resources><style>.a { padding: 4; }</style></resources>
            <column />
        </screen>"#;
        UiNode::parse_xml(completo).expect("cabeçalho completo");

        let curto = r#"<screen title="T">
            <style>.a { padding: 4; }</style>
            <column />
        </screen>"#;
        let root = UiNode::parse_xml(curto).expect("declaração solta dentro do <screen>");
        assert!(
            root.children
                .iter()
                .any(|c| matches!(c.kind, NodeType::Style { .. })),
            "o <style> sem <resources> continua sendo declaração"
        );
    }
}

/// O `component`: a mesma casca do `screen` para um arquivo que não é
/// janela nenhuma. Agrupa igual e não promete metadados que não teriam efeito.
#[cfg(test)]
mod component_root_tests {
    use super::*;

    #[test]
    fn agrupa_declaracoes_como_o_screen() {
        let xml = r#"<component>
            <resources><style>.a { padding: 4; }</style></resources>
            <column><text content="oi" /></column>
        </component>"#;
        let root = UiNode::parse_xml(xml).expect("parse");
        assert!(
            matches!(root.kind, NodeType::Column),
            "o layout vira a raiz"
        );
        assert!(
            root.children
                .iter()
                .any(|c| matches!(c.kind, NodeType::Style { .. })),
            "o <resources> se dissolve nas declarações da raiz"
        );
    }

    /// A diferença que justifica a tag existir: um componente não tem janela, e
    /// não finge ter.
    #[test]
    fn nao_declara_metadados_de_janela() {
        let root = UiNode::parse_xml("<component><column /></component>").expect("parse");
        assert!(
            !root
                .children
                .iter()
                .any(|c| matches!(c.kind, NodeType::Screen(_))),
            "nada de ScreenMeta num <component>"
        );
    }

    #[test]
    fn title_no_component_erra_explicando_a_diferenca() {
        let err = UiNode::parse_xml(r#"<component title="Detalhe"><column /></component>"#)
            .expect_err("title num <component> não faz sentido")
            .to_string();
        assert!(err.contains("atributo 'title' no component"), "{err}");
        assert!(err.contains("quem é janela usa screen"), "{err}");
    }

    #[test]
    fn qualquer_outro_atributo_tambem_erra() {
        let err = UiNode::parse_xml(r#"<component class="card"><column /></component>"#)
            .expect_err("o <component> não leva atributos")
            .to_string();
        assert!(err.contains("atributo 'class' no component"), "{err}");
        assert!(err.contains("se declaram no props"), "{err}");
    }

    /// O `resources` é conferido nas duas raízes, não só no `screen`.
    #[test]
    fn widget_no_resources_de_um_component() {
        let xml = r#"<component>
            <resources><button text="oi" /></resources>
            <column />
        </component>"#;
        let err = UiNode::parse_xml(xml)
            .expect_err("widget não é declaração")
            .to_string();
        assert!(err.contains("button não é uma declaração"), "{err}");
    }

    #[test]
    fn component_sem_layout_erra_falando_do_component() {
        let err = UiNode::parse_xml(
            "<component><resources><style>.a { padding: 4; }</style></resources></component>",
        )
        .expect_err("um <component> sem conteúdo não é nada")
        .to_string();
        assert!(err.contains("component não tem conteúdo"), "{err}");
    }

    /// Um componente que é um par `if`/`else` (o caso do `nav_item`/`project_card`
    /// do rustploy) continua virando um `Fragment`, com ou sem a casca.
    #[test]
    fn par_if_else_continua_fragment() {
        let xml = r#"<component>
            <resources><style>.a { padding: 4; }</style></resources>
            <template if="{on}"><column /></template>
            <template else="true"><row /></template>
        </component>"#;
        let root = UiNode::parse_xml(xml).expect("parse");
        assert!(matches!(root.kind, NodeType::Fragment));
    }

    /// O `<resources>` de um `<component>` se dissolve e a raiz vira o filho de layout. Os apelidos em
    /// português (`componente`/`recursos`) saíram na 0.149.0 — só o vocabulário em inglês vale.
    #[test]
    fn component_com_resources_vira_a_raiz() {
        let xml = "<component><resources><style>.a { padding: 4; }</style></resources><column /></component>";
        let root = UiNode::parse_xml(xml).expect("parse");
        assert!(matches!(root.kind, NodeType::Column));
    }
}
