// Glacier View (.gv) language support.
//
// Two navigation providers, both driven by the same tag scanner (`iterTags`):
//
//   * DocumentLink — underlined, Ctrl/Cmd+clickable targets for every reference
//     a template makes to another file:
//       script(src = "app.luau")          -> the .luau file
//       on_click = "foo"                   -> `function foo()` inside that .luau
//                                           (or inside the inline script)
//       on_click = "MeuComp::salvar"       -> `function salvar()` (owner::action)
//       on_click = "dialog:editar"         -> the dialog(name = editar) it opens
//       dialog(buttons = "X:foo:accept")  -> `function foo()` for each button's
//                                           action token (label/role untouched)
//       link(rel = stylesheet, href = …)   -> the .gss sheet
//       style(href = "…")                 -> idem
//       class = "cartao destaque"          -> each class's `.cartao`/`.destaque`
//                                           rule, in a linked `.gss`, an inline
//                                           style, or (falling back) any
//                                           other sheet in the workspace
//       id = "unico"                       -> the matching `#unico` rule, same
//                                           search order
//       link(rel = import, href = …),
//       import(from = …), include(src = …) -> the imported template
//       href = "@ui-kit/x.gv"              -> the file inside that UI library
//       require("@ui-kit/x")               -> the library's Luau module
//       link(rel = "theme|data", href = …)   -> the JSON file
//       image(src = …), svg(src = …)       -> the asset
//       PerfilCard                    -> the .gv/.xml declaring the component
//       navigateTo = "perfil"              -> the screen's template
//       {sem_perguntas}, value = "nome"    -> where that context key is written
//       {c.titulo} under var = "c"         -> the loop variable's declaration
//
//     Anything backed by code resolves **script first**: a handler with no Lua
//     behind it (the template's behaviour lives in a Rust `Component`) falls
//     through to the `"foo" =>` arm of that component's `update`, and a context
//     key with no `ctx.key = …` in Lua to its `ctx.set("key", …)` in Rust.
//
//   * Definition (F12) — the same targets, plus the bundled syntax reference for
//     native/builtin tags.
//
// Intentionally simple and dependency-free (plain JS, no build step). Meant to
// grow: diagnostics for unknown handlers, `.gv` completion, etc.

const vscode = require("vscode");
const fs = require("fs");
const path = require("path");
const gvShadow = require("./gv-shadow");
const gvTyping = require("./gv-typing");
const gvTypes = require("./gv-types");
const gvPreview = require("./gv-preview");

// Canonical native tag -> all recognised spellings (from src/parser.rs). Used to
// tell a native/builtin widget apart from an app component, and to anchor the
// native tag into the bundled reference doc.
const NATIVE_TAGS = {
  Container: ["container"],
  // `safearea` é um container cujo padding são os insets do sistema (0.187).
  SafeArea: ["safearea"],
  Column: ["column"],
  Row: ["row"],
  Text: ["text", "span"],
  // Texto de leitura: `prose` (blocos + estilo inline) e `markdown`. As tags de
  // dentro do `prose` estão em `PROSE_TAGS`, logo abaixo da `TRAY_CHILD_TAGS`.
  Prose: ["prose"],
  Markdown: ["markdown", "md"],
  Audio: ["audio"],
  Video: ["video"],
  Seekbar: ["seekbar"],
  IdleArea: ["idlearea"],
  Flash: ["flash"],
  FileDrop: ["filedrop"],
  SubtitleSample: ["subtitlesample"],
  Button: ["button"],
  TextInput: ["textinput", "input"],
  TextArea: ["textarea", "texteditor", "editor"],
  Image: ["image"],
  Svg: ["svg", "icon"],
  Scrollable: ["scrollable", "scroll"],
  Checkbox: ["checkbox", "check"],
  Toggle: ["toggle", "toggler", "switch"],
  Rule: ["rule", "divider", "hr"],
  ProgressBar: ["progressbar", "progress"],
  Spinner: [
    "spinner", "busyindicator", "busy_indicator",
  ],
  Slider: ["slider"],
  Reveal: ["reveal", "collapse"],
  // Uma primitiva só; a tag decide quais seções o campo mostra.
  TimeEdit: ["timeedit", "timepicker"],
  DateEdit: ["dateedit", "datepicker"],
  DateTimeEdit: [
    "datetimeedit", "datetimepicker",
  ],
  // Idem: uma primitiva só (a grade), e a tag decide o que um clique grava.
  Calendar: ["calendar"],
  MonthYearPicker: ["monthyearpicker"],
  DateRangePicker: [
    "daterangepicker",
  ],
  MaskedInput: [
    "maskedinput",
  ],
  // Onda 5: o painel que flutua. Uma primitiva só — `popup` é ela sem
  // âncora, centrada na janela (ver `src/anchored.rs`).
  Popover: ["popover"],
  Popup: ["popup"],
  Autocomplete: ["autocomplete", "completer"],
  // Onda 6: a grade e a família que sai da medição de colunas
  // (`src/grid.rs`). O `flow` é o único que não passa por ela — é o
  // `Row::wrap()` do próprio iced.
  Grid: ["grid"],
  Flow: ["flow", "wrap"],
  TableView: ["tableview"],
  TableHeader: ["tableheader"],
  TableColumn: ["tablecolumn"],
  TreeView: ["treeview"],
  ColumnView: ["columnview", "miller"],
  // Onda 7: os sete que desenham no canvas (`src/canvas.rs` é a caixa de
  // ferramentas; `src/gauges.rs` e `src/charts.rs` os widgets).
  Dial: ["dial", "knob"],
  Gauge: ["gauge"],
  LcdNumber: ["lcdnumber", "lcd"],
  LineChart: [
    "linechart", "sparkline",
  ],
  BarChart: ["barchart"],
  PieChart: ["piechart", "donut"],
  // Onda 8: o diálogo que carrega markup. O `dialog` NÃO entra aqui — ele é
  // uma declaração do `resources`, como o `component(name)`, e não um
  // widget que se escreve no layout (ver a lista de declarações abaixo).
  //
  // `stack`/`pilha` NUNCA foram apelido de `StackView` de verdade — o motor só
  // registra o alias automático (`stackview`, minúsculo colado, via
  // `builtins::builtin_aliases`); os dois nomes ficaram aqui por engano desde
  // que este catálogo nasceu, e a Onda 11 os reclamou para uma tag genuína e
  // diferente (ver `Stack` abaixo). Corrigido junto.
  StackView: ["stackview"],
  Wizard: ["wizard"],
  WizardNav: ["wizardnav", "wizard_nav"],
  ColorWheel: ["colorwheel"],
  // Onda 9: o ponteiro preso (`src/grip.rs` é o arrasto; `src/panes.rs` os que
  // arrastam sobre FILHOS, `src/pointer.rs` os que desenham o próprio arrasto).
  Splitter: ["splitter", "panegrid"],
  SwipeView: ["swipeview"],
  RangeSlider: ["rangeslider"],
  Tumbler: ["tumbler"],
  DelayButton: ["delaybutton"],
  RubberBand: ["rubberband"],
  // `src/surface.rs` (a grade de células) e `src/arrasto.rs` (levar um dado).
  Surface: ["surface"],
  Draggable: ["draggable"],
  Dropzone: ["dropzone"],
  ShortcutInput: ["shortcutinput", "keysequenceedit"],
  // Fase gpui-kit (0.164): o código de uso único em caixinhas (src/otp.rs).
  OtpInput: ["otpinput"],
  // `shortcut` não desenha nada, mas é do LAYOUT e não do `resources`: quem
  // o encontra é o coletor que varre a árvore avaliada. Por isso ele fica aqui,
  // entre os widgets, e não com o `dialog` lá embaixo.
  Shortcut: ["shortcut", "action"],
  // Onda 11: o que fica por cima. `stack` empilha filhos no mesmo espaço —
  // `x`/`y` (pixels, via `pin`) ou `anchor` (um dos nove cantos) num FILHO
  // dele decidem a posição; nenhum dos dois é apelido de tag, são atributos
  // é substantivo comum, pela mesma regra da Onda 9 — e "pilha" não colide
  // com nada: nunca foi alias de verdade de `StackView` (ver a correção ali
  // em cima).
  Stack: ["stack"],
  // Janelas internas (`QMdiArea`): `mdiarea` empilha `mdisubwindow`s, cada
  // uma nomeando QUATRO chaves (posição/tamanho) — a forma preferida é
  // `x_var`/`y_var`/`w_var`(ou `width_var`)/`h_var`(ou `height_var`); `x`/`y`/
  // `w`/`h` também funcionam, mas colidem de NOME (não de efeito) com os
  // atributos `x`/`y` do `stack` acima, então ficam fora do binding de
  // Ctrl+clique — ver `BINDING_ATTRS`.
  MdiArea: ["mdiarea"],
  MdiSubWindow: ["mdisubwindow"],
  QrCode: ["qrcode", "qr"],
  // `pageindicator` é `pagination` com pontos — a MESMA primitiva, como
  // `sparkline` é `linechart` sem moldura.
  Pagination: [
    "pagination",
    "pageindicator",
  ],
  Rating: ["rating"],
  Radio: ["radio", "radiobutton"],
  Space: ["space", "spacer"],
  Select: ["select", "dropdown", "picklist", "combobox", "combo", "seletor"],
  ComboEdit: [
    "comboedit", "editablecombo", "editableselect",
  ],
  Form: ["form"],
  MenuBar: ["menubar"],
  Menu: ["menu"],
  MenuItem: ["menuitem"],
  MenuSeparator: ["menuseparator"],
  ContextMenu: ["contextmenu"],
  Include: ["include"],
  Import: ["import"],
  LazyImport: ["lazy_import"],
  ForEach: ["foreach", "for"],
  If: ["if"],
  ElseIf: [],
  Else: ["else"],
  Template: ["template"],
  // `render(component = @x)` — o componente cujo nome veio por prop.
  Render: ["render"],
  // `app`/`tray` no resources do template principal: o que é do
  // aplicativo (instância única, geometria, bandeja).
  App: ["app"],
  Tray: ["tray"],
  // Os itens do menu da `tray`. Não são `NodeType` nenhum — o parser os lê
  // como `TrayItemDecl` ali mesmo, do jeito que um `props` lê os `prop` —,
  // mas precisam estar aqui pelo mesmo motivo que o `prop` está: sem isso a
  // extensão os toma por componente do app, não acha arquivo nenhum e o
  // Ctrl+clique/F12 neles não vai a lugar nenhum. `check` já resolvia, só
  // que para o `checkbox` — ver `trayRanges`, que desfaz o engano.
  TrayItem: ["item"],
  TraySeparator: ["separator"],
  Link: ["link"],
  Style: ["style", "stylesheet"],
  Script: ["script"],
  Slot: ["slot"],
  // Builtins da lib (`src/builtins/`). Cada um é publicado sob o nome canônico
  // e sob a grafia minúscula colada — ver `builtins::builtin_aliases`.
  Accordion: ["accordion"],
  AccordionItem: ["accordionitem"],
  // Fase gpui-kit (0.161): o aviso que fica na tela.
  Alert: ["alert"],
  Avatar: ["avatar"],
  Badge: ["badge"],
  ButtonBox: ["buttonbox"],
  Card: ["card"],
  // Onda 11: `Badge` com um "×" que dispara `on_remove` — sem ele, o "×" nem
  // desenha.
  Chip: ["chip"],
  // Onda 11: título + descrição + seta, sobre o `button` com filhos.
  CommandLink: ["commandlink"],
  // Fase gpui-kit (0.161): a paleta de comandos e a ficha rótulo → valor.
  Command: ["command"],
  DescriptionList: ["descriptionlist"],
  Drawer: ["drawer"],
  // Fase gpui-kit (0.163): o split button sobre o `menu` do motor.
  DropdownButton: ["dropdownbutton"],
  // Fase gpui-kit (0.162): a casca de um campo de formulário.
  Field: ["field"],
  Frame: ["frame"],
  GroupBox: ["groupbox"],
  // Fase gpui-kit (0.163): o campo com acessórios numa moldura só.
  InputGroup: ["inputgroup"],
  // Fase gpui-kit (0.161): a tecla desenhada (fora do `prose`).
  Kbd: ["kbd"],
  ListView: ["listview"],
  // Onda 11: `stack` (a primeira camada é o `slot`) + `anchor` (a
  // segunda, o pontinho) — o primeiro consumidor do habilitador A.
  NotificationDot: ["notificationdot"],
  RadioGroup: ["radiogroup"],
  // Onda 11: `button` com `border_radius` total — a mesma conta do círculo
  // de iniciais do `avatar` (passar o LADO inteiro, não a metade).
  RoundButton: ["roundbutton"],
  // Onda 9, e o item mais barato dela: `window:resize:se` e `cursor="se"` já
  // existiam, então ele é builtin e não motor.
  SizeGrip: ["sizegrip"],
  // Onda 11: um `container` cinza do tamanho declarado. Sem pulsação
  // animada, de propósito.
  Skeleton: ["skeleton"],
  SpinBox: ["spinbox"],
  // Onda 11: cobre o `slot` principal com um `slot(name = splash)`
  // enquanto `show` for verdadeiro. Sem animação — ver o `PRIMITIVAS.md`
  // sobre a armadilha do `Length::Fill` dentro de um `reveal`.
  SplashScreen: ["splashscreen"],
  StatusBar: ["statusbar"],
  TabBar: ["tabbar"],
  Tabs: ["tabs"],
  ToolBar: ["toolbar"],
  ToolBox: ["toolbox"],
  ToolBoxItem: ["toolboxitem"],
  ToolButton: ["toolbutton"],
  Screen: ["screen"],
  ComponentRoot: ["component"],
  // Onda 8: a declaração de um modal com corpo em markup. Declaração, como
  // as três acima — nada desenha onde a tag está escrita.
  DialogDef: ["dialog"],
  Resources: ["resources"],
  Props: ["props"],
  Prop: ["prop"],
  Computed: ["computed"],
  ViewModel: ["viewmodel"],
};

// Lowercased spelling -> canonical name.
const NATIVE_LOOKUP = {};
for (const [canon, variants] of Object.entries(NATIVE_TAGS)) {
  NATIVE_LOOKUP[canon.toLowerCase()] = canon;
  for (const v of variants) NATIVE_LOOKUP[v.toLowerCase()] = canon;
}

// Canonical tag -> attributes whose value is a path to another file, in the
// order src/parser.rs reads them (`get_attr` takes the first one present).
const PATH_ATTRS = {
  ViewModel: ["src", "href"],
  Script: ["src", "from"],
  Link: ["href", "src", "from"],
  Style: ["href", "src", "from"],
  Import: ["from", "src", "path"],
  LazyImport: ["href", "src", "from"],
  Include: ["src"],
  Image: ["source", "src"],
  Svg: ["source", "src"],
  // Os `icon=` que SÃO caminho: o da bandeja e o da janela, os dois lidos pela
  // fonte de assets (`TRAY_ICON_ATTRS` e `SCREEN_ICON_ATTRS` em src/parser.rs,
  // e o `apply_window_icon` em src/daemon.rs).
  Tray: ["icon"],
  // `screen(name = log, src = "log_window.gv")` num `app(...)`: o `src` é o
  // template da tela (só `src`, como em `parse_screen_decl`); o `icon` fica por
  // compatibilidade com o `.gv` antigo, em que ele ainda era da `screen`.
  Screen: ["src", "icon"],
  // Caminho escrito na tag de um builtin, que lá dentro vira o `source` de um
  // `image`/`svg`.
  Avatar: ["src"],
  ToolButton: ["icon_src"],
};

// Os `icon=` que NÃO são caminho, e por isso ficam de fora da tabela acima —
// mesmo nome, outro significado, que é a família de bug mais cara deste motor:
//
//   dialog(icon = warning)   palavra-chave (`information`/`warning`/`error`/
//                             `question`/`none`) — ver `icone_de`, src/dialogs.rs
//   ToolButton(icon = "✂")     o GLIFO do botão; o caminho dele é o `icon_src`
//
// Um link neles abriria um arquivo que não existe — ou, pior, um homônimo.

// Every action attribute spelling from src/parser.rs. The value names the
// handler that runs it — a Lua function or a Rust `update` arm.
const ACTION_ATTRS = new Set(
  [
    "on_click",
    "on_press",
    "on_double_click",
    "on_change",
    "on_toggle",
    "on_select",
    "on_submit",
    "on_validation_error",
    "on_reorder",
    "on_release",
    "on_open",
    "on_message",
    "on_error",
    "on_close",
    "on_end",
    // `on_app_event = acao()` — escuta o `app.emit("acao")` da própria janela (0.187)
    "on_app_event",
  ].map((s) => s.toLowerCase())
);

// Atributos que o motor consome como **diretiva** em qualquer nó, inclusive no
// uso de um componente (`ServiceCard(for_each = r.cards, var = c)`). Eles
// entram no mapa de props junto com o resto, mas NÃO são props: quem os lê é o
// `expand_children`, antes de o componente ser inlinado, e a checagem do
// `props` os pula. Espelha `DIRECTIVE_ATTRS` de src/parser.rs — sem isto o
// diagnóstico acusava `for-each`/`var` de prop desconhecida em toda lista.
const DIRECTIVE_ATTRS = new Set(
  [
    // condicionais
    "if", "else", "else_if",
    "equals", "eq", "not_equals", "ne",
    "one_of", "equals_any",
    "contains", "has",
    "matches",
    "empty", "not_empty",
    "platform",
    // repetição
    "for_each", "foreach", "each", "repeat", "var",
    // destino num slot nomeado do componente (`template(slot = footer)`)
    "slot",
    // arrastar-e-soltar da lista repetida
    "on_reorder",
    "reorder_key",
    // botão ocupado (`busy = false`) e a identidade do item (`key`)
    "busy",
    "key",
  ].map((a) => a.toLowerCase())
);

// `class`/`id` (src/parser.rs's `class`/`classe` and `id`/`identificador`) —
// the attributes a `.gss` rule matches against. `class` holds a
// whitespace-separated list; `id` a single name.
/**
 * Os atributos cujo valor são classes do `.gss`: o `class` e todo `*_class` de um widget composto
 * (`field_class`, `label_class`, `tab_active_class`, `header_class`, `row_class`, `menu_class`…).
 */
const CLASS_ATTRS = { has: (nome) => /^(?:class|[a-z]+(?:[_-][a-z]+)*[_-]class)$/.test(nome) };
const ID_ATTRS = new Set(["id"]);

// `spread="{c}"` passa um objeto inteiro no lugar de um atributo por campo.
// Como as diretivas, ele entra no markup mas não é uma prop — e, diferente
// delas, ele também SUPRIME o diagnóstico de prop obrigatória: quem preenche as
// props é o dado em tempo de execução, que o editor não tem como ver. Espelha
// `SPREAD_ATTRS` de src/parser.rs.
const SPREAD_ATTRS = new Set(["spread"]);

// A component name paired with the template file it renders, as written on the
// Rust/Lua side. Nothing may sit between the two literals but plain expression
// text — no quote, no `;`, no brace — so the pair belongs to one statement.
const NAMED_TEMPLATE_RE = /"([A-Za-z_][\w-]*)"[^";{}]{0,160}"([^"]*\.(?:gv|xml))"/g;

// Attributes naming a screen to navigate to (src/parser.rs). The value is a
// registered component's name, so it resolves like a component tag.
const NAV_ATTRS = new Set(
  ["navigate_to"].map((s) =>
    s.toLowerCase()
  )
);

// Attributes whose value NAMES A COMPONENT, per native tag — each set mirrors
// the list src/parser.rs reads for that tag:
//   foreach(fallback = ListaVazia)                  FALLBACK_ATTRS
//   template(:foreach = "…", foreach_fallback = "…")     TEMPLATE_FALLBACK_ATTRS
//   render(component = Cabecalho)                   RENDER_COMPONENT_ATTRS
// Per tag, not global: `fallback` on a component tag is an ordinary prop, and a
// bare `fallback` on a template is a parse error, not a reference.
const FOREACH_FALLBACK_ATTRS = new Set(["fallback"]);
const TEMPLATE_FALLBACK_ATTRS = new Set([
  "foreach_fallback", "for_each_fallback",
]);
const RENDER_COMPONENT_ATTRS = new Set(["component", "is"]);
// What makes a template a repetition (src/parser.rs's TEMPLATE_FOREACH_ATTRS).
const TEMPLATE_FOREACH_ATTRS = new Set(
  ["for_each", "foreach", "each", "repeat", "items", "source"].map(
    (s) => s.toLowerCase()
  )
);

/** The component-naming attributes of native tag `canon`, or null. */
function componentRefAttrs(canon) {
  if (canon === "ForEach") return FOREACH_FALLBACK_ATTRS;
  if (canon === "Template") return TEMPLATE_FALLBACK_ATTRS;
  if (canon === "Render") return RENDER_COMPONENT_ATTRS;
  return null;
}

// Attributes whose bare value is a context key rather than a literal (from the
// `get_attr` lists in src/parser.rs). Everything else reaches the context
// through `{interpolation}`, which is matched separately.
const BINDING_ATTRS = new Set(
  [
    "value", "value_var", "selected",
    "checked",
    // `Radio(:group = plano)` — o NOME da chave que guarda a escolha do grupo,
    // não o valor dela (por isso sem `{}`).
    "group",
    "items", "options", "source",
    // `daterangepicker(start = entrada, end = saida, month = mes_visivel)` — os
    // três nomeiam chaves, como o `value` de qualquer outro widget bindado. O
    // `rangeslider(:start = preco_min, :end = preco_max)` da Onda 9 reusa o par.
    "start", "end", "month",
    // Onda 9. `splitter(:sizes = painel)` guarda as TRILHAS dos painéis numa
    // chave, e `rubberband(:selection = marcados)` o conjunto nomeado dos
    // alvos tocados — os dois são nome de chave, não valor.
    "sizes", "selection",
    // Onda 11. `mdisubwindow(x_var = "…", y_var = "…", w_var = "…", h_var = "…")` nomeia
    // QUATRO chaves — a forma longa, de propósito: a curta (`x`/`y`/`w`/`h`)
    // também funciona no motor, mas o NOME colide com `x`/`y` do `stack`
    // (ali um pixel literal, aqui o nome de uma chave) e o binding é por nome
    // de atributo, sem olhar a tag. Só a forma longa entra na lista — a curta
    // fica sem link de Ctrl+clique, o preço de reusar um nome tão comum.
    "x_var", "y_var", "w_var", "h_var", "width_var", "height_var",
    "if", "else_if",
    "foreach", "each", "repeat",
  ].map((a) => a.toLowerCase())
);

// `{chave}` / `{chave|default}` / `{chave.campo}` — the interpolation the eval
// engine resolves against the context. Only the key (first segment) is linked.
const INTERPOLATION_RE = /\{([A-Za-z_]\w*)((?:\.\w+)*)(\|[^{}]*)?\}/g;

// Actions the engine handles by itself in `GlacierUI::dispatch` — the word
// before the `:` is a namespace, never a function. `"key"` marks the ones whose
// suffix is a **context key** (so it links to where that key is written);
// `"engine"` marks the ones whose suffix is a command the engine interprets.
const BUILTIN_ACTIONS = {
  "clipboard:": "key",
  "open:": "key",
  "textarea_end:": "key",
  "textarea_top:": "key",
  "window:": "engine",
  "style:": "engine",
  "audio:": "engine",
  "video:": "engine",
};

// As ações que o **runner** (`Daemon::on_tray`, não o `dispatch` do motor)
// trata sozinho a partir de um item da `tray`. Lista FECHADA, e de propósito:
// qualquer outro `tray:…` desce ao script/`update` da tela principal como
// `tray(sufixo, value)` — igual a qualquer ação com `:` —, então tratar o
// prefixo inteiro como built-in roubaria o link de um handler de verdade.
const TRAY_ACTIONS = new Set(["tray:open", "tray:quit", "notifications:toggle"]);

/**
 * `{ prefix, kind, arg, heading }` when `value` is an engine built-in, else
 * null. `heading` is the reference doc section that explains it.
 */
/**
 * A ação com argumentos da 0.169 (`remover(@id)`, `window.resize("nw")`) →
 * o nome que ela chama (`remover`, `window:resize`). Os argumentos não mudam
 * para onde o link aponta. Qualquer outro valor volta como está.
 */
function callHead(value) {
  const m = /^([\p{L}_][\p{L}\p{N}_.:]*)\s*\(\s*(?:"([^"]*)"|'([^']*)')?/u.exec(value);
  if (!m) return value;
  // Os embutidos que o motor despacha pelo prefixo (`src/gv.rs`,
  // ACOES_EMBUTIDAS_COM_PREFIXO): `textarea_end("log")` é `textarea_end:log`.
  const arg = m[2] ?? m[3];
  if (arg !== undefined && ["textarea_end", "textarea_top", "clipboard", "open", "audio", "whatsthis"].includes(m[1])) {
    return `${m[1]}:${arg}`;
  }
  return m[1].replace(/^(window|style|audio|video)\./, "$1:");
}

function builtinAction(value) {
  if (TRAY_ACTIONS.has(value)) {
    return { prefix: value, kind: "engine", arg: "", heading: TRAY_ACTIONS_HEADING };
  }
  for (const [prefix, kind] of Object.entries(BUILTIN_ACTIONS)) {
    if (value.startsWith(prefix)) {
      return {
        prefix,
        kind,
        arg: value.slice(prefix.length),
        heading: BUILTIN_ACTIONS_HEADING,
      };
    }
  }
  return null;
}

// The reference doc heading that documents the built-in actions above.
const BUILTIN_ACTIONS_HEADING = /^##+\s*A(?:ç|c)(?:ões|oes) built-in/m;

// The reference doc heading listing the tray actions above.
const TRAY_ACTIONS_HEADING = /^####\s*A(?:ç|c)(?:ões|oes) da bandeja/m;

// The reference doc heading listing the `dialog(buttons = "…")` role keywords
// (see `DIALOG_BUTTON_ROLES` below).
const DIALOG_ROLE_HEADING = /^####\s*Pap(?:é|e)is do bot(?:ã|a)o/m;

// `__dialog.<campo>` — the two-way draft key a dialog field's `value`/
// `checked` and its matching `on_change`/`on_toggle` share (see DIALOGS.md's
// "chaves __dialog.*"). Not a handler: the widget writes the raw emitted
// value straight into this context key, so `on_change="__dialog.texto"` is
// the SAME key as `value="__dialog.texto"`, spelled a second time — trying to
// resolve it as a Lua/Rust function (like any other action) always fails.
const DIALOG_DRAFT_KEY_RE = /^__dialog\.[A-Za-z_]\w*$/;

// The reference doc heading explaining that convention.
const DIALOG_DRAFT_KEY_HEADING = /^####\s*Chaves de rascunho `__dialog/m;

// A referência do prefixo reservado `media` (`@media.width`, `@media.is("…")`):
// nada no app define essas chaves — quem as preenche é o motor, a cada turno.
const RESPONSIVO_HEADING = /^###\s*Responsivo: o tamanho da janela/m;
// `@media.width`, `@media.is("…")`, `media.is("…")`: exige o `@` (com ponto ou não)
// ou o ponto direto, senão a palavra "media" em texto comum (uma prop `media`, um
// rótulo) seria sequestrada. E exclui `@media (` — no `style { … }` embutido de um
// `.gv` isso é a at-rule do CSS, e o `embeddedRanges` só cobre a forma `<style>`.
// O `(?![\w-]*\/)` deixa de fora uma biblioteca chamada `@media-kit/…`.
const MEDIA_USE_RE = /@media(?!\s*\()(?![\w-]*\/)(?:\.\w+)?|\bmedia\.\w+|@container\.(?:width|height|portrait|is|between)\b/g;
const RESERVED_MEDIA = /^(?:media(?:\.|$)|container\.(?:width|height|portrait|is|between)$)/;

// `on*`/`ao*` attributes that name something other than a handler.
const NOT_ACTION_ATTRS = new Set(["oneof", "one_of"]);

/**
 * Whether `name` is an attribute whose value is a handler name. Beyond the
 * spellings the parser knows, any `on…`/`ao…` attribute counts: a component
 * takes its actions as plain props (`ToolButton(on_click = salvar)` forwards
 * `{on_click}` into a nested `on_click`), so the set is open-ended. A
 * false positive costs nothing — a name that resolves to no function is simply
 * not linked.
 */
function isActionAttr(name) {
  const lower = name.toLowerCase();
  if (ACTION_ATTRS.has(lower)) return true;
  if (NOT_ACTION_ATTRS.has(lower)) return false;
  return /^(?:on|ao)[_-]?[a-z][\w-]*$/.test(lower);
}

// What a workspace scan looks at, and what it never looks at.
const TEMPLATE_GLOB = "**/*.{gv,xml}";
const CODE_GLOB = "**/*.{rs,lua,luau}";
const STYLE_GLOB = "**/*.gss";
const EXCLUDE_GLOB = "**/{target,node_modules,.git,dist,out}/**";

function escapeRe(s) {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

// ---------------------------------------------------------------------------
// `.gv`: o mesmo markup, em outra grafia
// ---------------------------------------------------------------------------

// O XML gerado de cada `.gv` lido -> { orig, map, inv }. É pela chave (o texto
// do XML) que `offsetToPosition` reconhece que um deslocamento é do XML e não do
// arquivo, e o traduz de volta.
const SHADOWS = new Map();
const SHADOW_BY_SOURCE = new Map(); // texto do .gv -> o mesmo registro

/** `.gv` -> `{ xml, orig, map, inv }` (ver `gv-shadow.js`), memoizado. */
function shadowOf(orig) {
  let sh = SHADOW_BY_SOURCE.get(orig);
  if (sh) {
    // recém-usado vai para o fim (a ordem de um Map é a de inserção)
    SHADOW_BY_SOURCE.delete(orig);
    SHADOWS.delete(sh.xml);
  } else {
    const { xml, map } = gvShadow.toXml(orig);
    // origem -> XML: o primeiro caractere do XML que veio de cada posição; as
    // posições sem origem (espaço, `:`) herdam a seguinte.
    const inv = new Int32Array(orig.length + 2).fill(-1);
    for (let i = 0; i < map.length; i++) if (inv[map[i]] < 0) inv[map[i]] = i;
    for (let o = orig.length; o >= 0; o--) if (inv[o] < 0) inv[o] = inv[o + 1] < 0 ? xml.length : inv[o + 1];
    sh = { xml, orig, map, inv };
  }
  SHADOW_BY_SOURCE.set(orig, sh);
  SHADOWS.set(sh.xml, sh);
  // Tira o mais antigo, UM por vez. Limpar tudo de uma vez já deu errado: o XML
  // de um arquivo lido (`fileCache`) continua vivo, e sem o registro dele o
  // `offsetToPosition` tomaria um deslocamento do XML por um do arquivo — e a
  // linha do link sairia errada. Quem guarda o XML o re-registra (ver
  // `readFileCached`).
  while (SHADOW_BY_SOURCE.size > 512) {
    const [oldest, old] = SHADOW_BY_SOURCE.entries().next().value;
    SHADOW_BY_SOURCE.delete(oldest);
    SHADOWS.delete(old.xml);
  }
  return sh;
}

/**
 * O `document` com que os provedores trabalham: o de um outro idioma é ele mesmo; o de
 * um `.gv` é um que fala o XML interno (`getText`) e traduz os deslocamentos de ida
 * (`offsetAt`) e de volta (`positionAt`). Só esses três e `uri`/`languageId` são
 * usados pelos provedores.
 */
function adaptDocument(document) {
  if (document.languageId !== "glacier-view") return document;
  const sh = shadowOf(document.getText());
  const clamp = (o) => Math.max(0, Math.min(o, sh.map.length - 1));
  return {
    uri: document.uri,
    languageId: "glacier-view",
    getText: () => sh.xml,
    positionAt: (o) => document.positionAt(sh.map[clamp(o)]),
    offsetAt: (p) => sh.inv[Math.min(document.offsetAt(p), sh.orig.length)],
  };
}

/** Convert a char offset in `text` to a zero-based vscode.Position. */
function offsetToPosition(text, offset) {
  const sh = SHADOWS.get(text);
  if (sh) {
    offset = sh.map[Math.max(0, Math.min(offset, sh.map.length - 1))];
    text = sh.orig;
  }
  let line = 0;
  let last = 0;
  for (let i = 0; i < offset; i++) {
    if (text.charCodeAt(i) === 10) {
      line++;
      last = i + 1;
    }
  }
  return new vscode.Position(line, offset - last);
}

/**
 * A file URI carrying the position VS Code should reveal. The link opener reads
 * a `L<line>,<col>` fragment (1-based), so a DocumentLink can land on a precise
 * line the way a Location does.
 */
function uriAt(fsPath, position) {
  const uri = fsPath instanceof vscode.Uri ? fsPath : vscode.Uri.file(fsPath);
  if (!position) return uri;
  return uri.with({ fragment: `L${position.line + 1},${position.character + 1}` });
}

// ---------------------------------------------------------------------------
// File reading (cached by mtime — the providers run on every edit)
// ---------------------------------------------------------------------------

const fileCache = new Map(); // fsPath -> { mtimeMs, size, text }

/** Read a file as UTF-8, reusing the last read while its mtime/size hold. */
function readFileCached(fsPath) {
  let stat;
  try {
    stat = fs.statSync(fsPath);
  } catch (_) {
    fileCache.delete(fsPath);
    return null;
  }
  const hit = fileCache.get(fsPath);
  if (hit && hit.mtimeMs === stat.mtimeMs && hit.size === stat.size) {
    if (hit.shadow) SHADOWS.set(hit.text, hit.shadow); // pode ter sido despejado
    return hit.text;
  }
  let text;
  try {
    text = fs.readFileSync(fsPath, "utf8");
  } catch (_) {
    return null;
  }
  // Um `.gv` entra como o XML equivalente (ver `shadowOf`): todo scanner abaixo
  // lê o XML interno, e `offsetToPosition` devolve a posição no arquivo de verdade.
  let shadow = null;
  if (/\.gv$/i.test(fsPath)) {
    shadow = shadowOf(text);
    text = shadow.xml;
  }
  fileCache.set(fsPath, { mtimeMs: stat.mtimeMs, size: stat.size, text, shadow });
  return text;
}

// ---------------------------------------------------------------------------
// Path resolution
// ---------------------------------------------------------------------------

// --- Bibliotecas de UI (`@nome/…`) — espelha src/bibliotecas.rs -----------

const LIB_MANIFEST = "glacier-lib.toml";
const LIB_PATH_RE = /^@([a-z0-9_-]+)\/(.*)$/;

/** Os pares `chave = "texto"` do topo do `glacier-lib.toml` de `dir`, ou null. */
function libraryManifest(dir) {
  const text = readFileCached(path.join(dir, LIB_MANIFEST));
  if (text === null) return null;
  const out = {};
  for (const line of text.split("\n")) {
    if (line.trim().startsWith("[")) break;
    const m = /^\s*([\w-]+)\s*=\s*(?:"([^"]*)"|'([^']*)')/.exec(line);
    if (m) out[m[1]] = m[2] !== undefined ? m[2] : m[3];
  }
  return out;
}

/** `dir` e todos os diretórios acima dele, do mais próximo ao mais distante. */
function ancestors(dir) {
  const out = [];
  for (let atual = dir; ; atual = path.dirname(atual)) {
    out.push(atual);
    if (path.dirname(atual) === atual) return out;
  }
}

/**
 * A pasta da biblioteca `name` para um arquivo em `fromDir`: a cópia do
 * `glacier add` (`.glacier/libs/`) ou uma `libs/` (o uso comum do
 * `GlacierDaemon::libs`) de algum diretório acima, ou a própria biblioteca,
 * quando é o repositório dela que está aberto. Null se não foi baixada.
 */
function libraryDir(fromDir, name) {
  const dirs = fromDir ? ancestors(fromDir) : [];
  for (const folder of vscode.workspace.workspaceFolders || []) dirs.push(folder.uri.fsPath);
  for (const dir of dirs) {
    for (const libs of [path.join(".glacier", "libs"), "libs"]) {
      const candidate = path.join(dir, libs, name);
      if (libraryManifest(candidate)) return candidate;
    }
    const own = libraryManifest(dir);
    if (own && own.name === name) return dir;
  }
  return null;
}

/**
 * As pastas onde o resto de um `@nome/resto` é procurado — a que o manifesto diz
 * em `key` (`components` ou `luau`) e a raiz da biblioteca — ou null quando
 * `raw` não é de biblioteca ou ela não está no projeto.
 */
function libraryRoots(fromDir, raw, key) {
  const m = LIB_PATH_RE.exec(raw);
  const dir = m && libraryDir(fromDir, m[1]);
  if (!dir) return null;
  const sub = libraryManifest(dir)[key];
  return { dir, rest: m[2], roots: sub ? [path.join(dir, sub), dir] : [dir] };
}

/** `file` está dentro de `dir`? Um `..` não tira o caminho da biblioteca. */
function isInside(dir, file) {
  return file.startsWith(dir + path.sep);
}

/**
 * A raiz da biblioteca a que `fsPath` pertence, ou null. Um `Cargo.toml` no
 * caminho é um app (o de demonstração, no repositório dela), não a biblioteca.
 */
function owningLibrary(fsPath) {
  for (const dir of ancestors(path.dirname(fsPath))) {
    if (fs.existsSync(path.join(dir, LIB_MANIFEST))) return dir;
    if (fs.existsSync(path.join(dir, "Cargo.toml"))) return null;
  }
  return null;
}

/**
 * Tira de `hits` o que é interno a uma biblioteca que não é a do documento:
 * classe, componente e variável dela não alcançam o app nem outra biblioteca.
 */
function visibleHits(hits, documentUri) {
  if (!hits || !hits.length) return [];
  const mine = documentUri && documentUri.scheme === "file" ? owningLibrary(documentUri.fsPath) : null;
  return hits.filter((h) => {
    const lib = owningLibrary(h.fsPath);
    return !lib || lib === mine;
  });
}

/**
 * Resolve a path written in a template to a file on disk, mirroring the engine:
 * a relative path is tried against the declaring file's own directory first
 * (`GlacierUI::resolve_import_href`, and `script(src)` in `luau::resolve_script`)
 * and then against the asset root — in practice the workspace folder, since the
 * engine resolves the fallback against the process CWD. Returns null when the
 * path is interpolated, remote, or simply doesn't exist.
 */
function resolveAssetPath(documentUri, raw) {
  if (!raw) return null;
  const clean = raw.trim();
  if (!clean || clean.includes("{")) return null; // `src="{icone}.svg"` — dynamic
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(clean)) return null; // http://, file://…
  if (path.isAbsolute(clean)) return fs.existsSync(clean) ? clean : null;

  if (LIB_PATH_RE.test(clean)) {
    const from = documentUri && documentUri.scheme === "file" ? path.dirname(documentUri.fsPath) : "";
    const lib = libraryRoots(from, clean, "components");
    if (!lib) return null;
    const files = lib.roots.map((root) => path.resolve(root, lib.rest));
    return files.find((f) => isInside(lib.dir, f) && fs.existsSync(f)) || null;
  }

  const roots = [];
  if (documentUri && documentUri.scheme === "file") {
    const dir = path.dirname(documentUri.fsPath);
    roots.push(dir);
    // A raiz de assets do motor é a do PROJETO, não a da janela do editor: um
    // `tray(icon = "views/assets/icone.png")` é escrito a partir da pasta que
    // tem o `views/`, e o processo roda com ela de CWD. Sem isto, todo `.gv`
    // que não está na raiz do workspace — um template do `glacier new` dentro
    // deste repo, um app numa pasta de um monorepo — ficava com o caminho
    // certo e sem link.
    roots.push(...projectRoots(dir));
  }
  for (const folder of vscode.workspace.workspaceFolders || []) {
    roots.push(folder.uri.fsPath);
  }
  for (const root of roots) {
    const candidate = path.resolve(root, clean);
    if (fs.existsSync(candidate)) return candidate;
  }
  return null;
}

/**
 * Os diretórios acima de `dir` que têm cara de raiz de projeto Glacier — um
 * `views/` (a convenção do `glacier new`) ou um `Cargo.toml` —, do mais
 * próximo ao mais distante. É o palpite de onde o app roda, e portanto de
 * contra o que a fonte de assets resolve um caminho relativo.
 */
function projectRoots(dir) {
  const out = [];
  let atual = dir;
  for (let i = 0; i < 24; i++) {
    if (
      fs.existsSync(path.join(atual, "views")) ||
      fs.existsSync(path.join(atual, "Cargo.toml"))
    ) {
      out.push(atual);
    }
    const acima = path.dirname(atual);
    if (acima === atual) break; // raiz do filesystem
    atual = acima;
  }
  return out;
}

// ---------------------------------------------------------------------------
// Markup scanning
// ---------------------------------------------------------------------------

/** Char ranges covered by `<!-- … -->`, so tags quoted in a comment are ignored. */
function commentRanges(text) {
  const out = [];
  const re = /<!--[\s\S]*?-->/g;
  let m;
  while ((m = re.exec(text)) !== null) out.push([m.index, m.index + m[0].length]);
  return out;
}

function inRanges(ranges, offset) {
  for (const [start, end] of ranges) {
    if (offset >= start && offset < end) return true;
  }
  return false;
}

/**
 * Char ranges of embedded Lua/GSS bodies. A `{…}` in there is a Lua table or a
 * GSS block, never a context interpolation.
 */
function embeddedRanges(text) {
  const out = [];
  const re = /<(script|style)\b[^>]*>([\s\S]*?)<\/\1\s*>/gi;
  let m;
  while ((m = re.exec(text)) !== null) {
    const bodyStart = m.index + m[0].indexOf(">") + 1;
    out.push([bodyStart, bodyStart + m[2].length]);
  }
  return out;
}

/**
 * Char ranges of `tray…` bodies. Dentro deles, `item`, `check` e
 * `separator` são itens do menu da bandeja e nada mais — em particular o
 * `check`, que fora dali é apelido do `checkbox` e mandava o F12 para a
 * seção errada da referência.
 */
function trayRanges(text) {
  const out = [];
  const re = /<(tray|bandeja)\b[^>]*>([\s\S]*?)<\/\1\s*>/gi;
  let m;
  while ((m = re.exec(text)) !== null) {
    const bodyStart = m.index + m[0].indexOf(">") + 1;
    out.push([bodyStart, bodyStart + m[2].length]);
  }
  return out;
}

// Os filhos da `tray` cuja documentação é a seção da própria `tray`.
const TRAY_CHILD_TAGS = new Set([]);

// As tags que só existem DENTRO de um `prose` (src/prose.rs: `TAGS_BLOCO` e
// `TAGS_INLINE`). Ficam fora do `NATIVE_TAGS` de propósito: `b`, `i`, `p`, `a`…
// fora do `prose` não são do motor, e tratá-las como nativas em todo lugar
// calaria o aviso de componente desconhecido. O contexto é o `proseRanges`,
// o mesmo desenho do `trayRanges` acima. Cada canônico é só uma chave: o
// cabeçalho do `references/glacier-view.md` é achado pela primeira grafia que
// tiver um (ver `resolveNative`).
const PROSE_TAGS = {
  ProseParagraph: ["p"],
  ProseHeading: ["h1", "h2", "h3", "h4", "h5", "h6"],
  ProseQuote: ["blockquote", "footer", "cite"],
  ProseList: ["ul", "ol", "li"],
  ProseFigure: ["figure", "figcaption", "img"],
  ProsePre: ["pre"],
  ProseRule: ["hr"],
  ProseBold: ["b", "strong", "mark"],
  ProseItalic: ["i", "em"],
  ProseCode: ["code", "kbd", "samp"],
  ProseUnderline: ["u", "underline", "ins"],
  ProseStrike: ["s", "del", "strike"],
  ProseSpan: ["span", "small", "abbr", "var", "sub", "sup"],
  ProseLink: ["a"],
  ProseBreak: ["br"],
};
const PROSE_LOOKUP = {};
for (const [canon, variants] of Object.entries(PROSE_TAGS)) {
  for (const v of variants) PROSE_LOOKUP[v.toLowerCase()] = canon;
}

/**
 * Os corpos de `prose…` (um `prose(content = "…")` não tem corpo).
 * A busca respeita aspas nos atributos: um `>` dentro de `content="a > b"` não
 * fecha a tag de abertura.
 */
function proseRanges(text) {
  const out = [];
  const open = /<prose\b((?:"[^"]*"|'[^']*'|[^>"'])*)>/gi;
  let m;
  while ((m = open.exec(text)) !== null) {
    if (/\/\s*$/.test(m[1])) continue; // auto-fechada: sem corpo
    const start = m.index + m[0].length;
    const close = text.toLowerCase().indexOf("</prose", start);
    const end = close < 0 ? text.length : close;
    out.push([start, end]);
    open.lastIndex = end;
  }
  return out;
}

/**
 * O canônico da tag em `nameStart`: dentro de um `prose` vale a tabela de
 * texto (`span` ali é um trecho de estilo, não o `text`); fora dele, o
 * catálogo nativo.
 */
function canonicalAt(name, nameStart, proseRs) {
  const lower = name.toLowerCase();
  if (PROSE_LOOKUP[lower] && inRanges(proseRs, nameStart)) return PROSE_LOOKUP[lower];
  return NATIVE_LOOKUP[lower];
}

/**
 * Yield every element tag in `text` as
 * `{ name, nameStart, attrsText, attrsStart, attrsEnd, closing, selfClosing }`
 * (offsets are absolute char offsets into `text`).
 *
 * The body of `script`/`style` is skipped: Lua's `a < b` and GSS's `>` would
 * otherwise be scanned as markup.
 */
function* iterTags(text, comments) {
  const ranges = comments || commentRanges(text);
  const tagRe = /<(\/?)([A-Za-z_][\w.:-]*)((?:"[^"]*"|'[^']*'|[^>"'])*)>/g;
  let lowerText = null; // only built if an embedded body has to be skipped
  let m;
  let skipUntil = 0;
  while ((m = tagRe.exec(text)) !== null) {
    if (m.index < skipUntil || inRanges(ranges, m.index)) continue;
    const closing = m[1] === "/";
    const name = m[2];
    // The `/` of a self-closing tag lands at the end of the attribute chunk.
    const selfClosing = /\/\s*$/.test(m[3]);
    const attrsText = selfClosing ? m[3].replace(/\/\s*$/, "") : m[3];
    const attrsStart = m.index + 1 + m[1].length + name.length;

    yield {
      name,
      nameStart: m.index + 1 + m[1].length,
      attrsText,
      attrsStart,
      attrsEnd: attrsStart + attrsText.length,
      closing,
      selfClosing,
    };

    // Jump over an embedded Lua/GSS body.
    const lower = name.toLowerCase();
    if (!closing && !selfClosing && (lower === "script" || lower === "style")) {
      if (lowerText === null) lowerText = text.toLowerCase();
      const close = lowerText.indexOf(`</${lower}`, tagRe.lastIndex);
      if (close >= 0) skipUntil = close;
    }
  }
}

/**
 * Yield every `name="value"` of a tag's attribute chunk as
 * `{ name, value, start, end, bound }` (offsets absolute, given `attrsStart`).
 * `bound` is true for a binding attribute — `:value="chave"`, whose value is the
 * NAME of a context key (see `src/bindings.rs`); `name` comes without the `:`.
 */
function* iterAttrs(attrsText, attrsStart) {
  const re = /(?<![\w.:-])(:?)([A-Za-z_][\w.:-]*)\s*=\s*("[^"]*"|'[^']*')/g;
  let m;
  while ((m = re.exec(attrsText)) !== null) {
    const quoted = m[3];
    const start = attrsStart + m.index + m[0].length - quoted.length + 1;
    yield {
      name: m[2],
      nameStart: attrsStart + m.index + m[1].length,
      bound: m[1] === ":",
      value: quoted.slice(1, -1),
      start,
      end: start + quoted.length - 2,
    };
  }
}

/** The value of the first attribute of `tag` named in `names`, or undefined. */
function attrValue(tag, names) {
  const wanted = names.map((n) => n.toLowerCase());
  for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
    if (wanted.includes(attr.name.toLowerCase())) return attr.value;
  }
  return undefined;
}

/**
 * Yield `class="a b"`'s space-separated tokens as `{ name, start, end }`
 * (absolute doc offsets, given `valueStart` — the offset the value's first
 * character sits at, i.e. `attr.start`). A token holding `{…}` is a dynamic
 * class (`class="{estado}"`) and is skipped — there's no literal name to link.
 */
function* classTokens(value, valueStart) {
  const re = /\S+/g;
  let m;
  while ((m = re.exec(value)) !== null) {
    if (m[0].includes("{")) continue;
    yield { name: m[0], start: valueStart + m.index, end: valueStart + m.index + m[0].length };
  }
}

/**
 * The `.gss` selectors one attribute names, as `{ kind, name, start, end }`:
 * the tokens of `class`/`id`'s value, or the class written in the NAME of a
 * conditional class (`:class.ativa = expr`, formerly `class:ativa`).
 */
function* selectorTokens(attr) {
  const lower = attr.name.toLowerCase();
  const cond = /^class[.:]/.exec(lower);
  if (cond) {
    const name = attr.name.slice(cond[0].length);
    const start = attr.nameStart + cond[0].length;
    yield { kind: "class", name, start, end: start + name.length };
    return;
  }
  const kind = CLASS_ATTRS.has(lower) ? "class" : ID_ATTRS.has(lower) ? "id" : null;
  if (!kind) return;
  for (const t of classTokens(attr.value, attr.start)) yield { kind, ...t };
}

// ---------------------------------------------------------------------------
// Action handlers
// ---------------------------------------------------------------------------

/**
 * `text` with every Lua comment (`-- …` to end of line, `--[[ … ]]`/`--[=[ …
 * ]=]` with any `=`-level) blanked to same-length whitespace — newlines kept,
 * so every surviving character keeps its offset into the ORIGINAL text.
 * String and long-bracket literals (`"…"`, `'…'`, `[[ … ]]`) are copied
 * through untouched rather than blanked, both because their content is often
 * the very thing a caller is matching (`ctx.set("chave", …)`) and so a `--`
 * inside one is never mistaken for a comment start.
 *
 * Without this, a comment that mentions `ctx.foo = …` in prose — explaining
 * what the engine's own binding does, say — reads as a real write, and a
 * `value="foo"` Ctrl+click lands on the comment instead of the actual
 * assignment (or on nothing, if there is no real assignment at all).
 */
function maskLuaComments(text) {
  let out = "";
  let i = 0;
  const n = text.length;
  while (i < n) {
    const c = text[i];
    if (c === '"' || c === "'") {
      let j = i + 1;
      while (j < n && text[j] !== c) {
        if (text[j] === "\\") j++;
        j++;
      }
      j = Math.min(j + 1, n);
      out += text.slice(i, j);
      i = j;
      continue;
    }
    if (c === "[") {
      const open = /^\[(=*)\[/.exec(text.slice(i));
      if (open) {
        const closeRe = new RegExp("\\]" + open[1] + "\\]");
        const m = closeRe.exec(text.slice(i + open[0].length));
        const end = m ? i + open[0].length + m.index + m[0].length : n;
        out += text.slice(i, end);
        i = end;
        continue;
      }
    }
    if (c === "-" && text[i + 1] === "-") {
      const open = /^--(\[(=*)\[)/.exec(text.slice(i));
      let end;
      if (open) {
        const closeRe = new RegExp("\\]" + open[2] + "\\]");
        const m = closeRe.exec(text.slice(i + open[0].length));
        end = m ? i + open[0].length + m.index + m[0].length : n;
      } else {
        const nl = text.indexOf("\n", i);
        end = nl < 0 ? n : nl;
      }
      out += text.slice(i, end).replace(/[^\n]/g, " ");
      i = end;
      continue;
    }
    out += c;
    i++;
  }
  return out;
}

/** Find `function <name>(` inside `text`; return the char offset of `name` or -1. */
function findLuaFunctionOffset(text, name) {
  const code = maskLuaComments(text);
  const re = new RegExp("function\\s+(" + escapeRe(name) + ")\\s*\\(", "g");
  const m = re.exec(code);
  if (m) return m.index + m[0].indexOf(m[1]);
  // Also `foo = function(...)` style.
  const re2 = new RegExp(
    "(?:^|[^\\w.])(" + escapeRe(name) + ")\\s*=\\s*function\\b", "g"
  );
  const m2 = re2.exec(code);
  if (m2) return m2.index + m2[0].indexOf(m2[1]);
  return -1;
}

/** The `require("…")`s of a Luau chunk, as `{ name, start, end }` (of the name). */
function luauRequires(text) {
  const out = [];
  const re = /\brequire\s*\(\s*["']([^"']+)["']\s*\)/g;
  const code = maskLuaComments(text);
  let m;
  while ((m = re.exec(code)) !== null) {
    const start = m.index + m[0].indexOf(m[1], "require".length);
    out.push({ name: m[1], start, end: start + m[1].length });
  }
  return out;
}

/**
 * The `require("…")`s written in the document itself (inline `script` and
 * `viewmodel` bodies) that resolve to a file, as `{ fsPath, start, end }`.
 */
function inlineRequires(documentUri, text) {
  if (documentUri.scheme !== "file") return [];
  const out = [];
  const re = /<(script|viewmodel)\b[^>]*>([\s\S]*?)<\/\1\s*>/gi;
  let m;
  while ((m = re.exec(text)) !== null) {
    const body = m.index + m[0].indexOf(">") + 1;
    for (const r of luauRequires(m[2])) {
      const fsPath = resolveLuauModule(documentUri.fsPath, r.name);
      if (fsPath) out.push({ fsPath, start: body + r.start, end: body + r.end });
    }
  }
  return out;
}

/**
 * Resolve a `require("…")` to a file, mirroring `luau::resolve_module`: the
 * name takes `.` or `/` as the package separator (leading `./`/`../` kept as
 * navigation), and each root is tried as `rel.luau`, `rel/init.luau`, then the
 * same in `.lua`. Roots are the requiring file's directory, its `lib/`, and
 * whatever `GLACIER_LUAU_PATH` adds — the same list `luau::module_roots` builds.
 * A `@lib/module` is looked up in that UI library only.
 */
function resolveLuauModule(fromFsPath, modname) {
  const base = path.dirname(fromFsPath);
  let lib = null;
  if (LIB_PATH_RE.test(modname)) {
    lib = libraryRoots(base, modname, "luau");
    if (!lib) return null;
  }
  let prefix = "";
  let rest = lib ? lib.rest : modname;
  for (;;) {
    if (rest.startsWith("../")) {
      prefix += "../";
      rest = rest.slice(3);
    } else if (rest.startsWith("./")) {
      rest = rest.slice(2);
    } else break;
  }
  const rel = prefix + rest.replace(/\./g, "/");

  const roots = lib ? lib.roots : [base, path.join(base, "lib")];
  for (const extra of lib ? [] : (process.env.GLACIER_LUAU_PATH || "").split(":")) {
    if (extra) roots.push(extra);
  }
  const ok = (f) => (!lib || isInside(lib.dir, f)) && fs.existsSync(f);
  for (const ext of ["luau", "lua"]) {
    for (const root of roots) {
      const file = path.resolve(root, `${rel}.${ext}`);
      if (ok(file)) return file;
      const init = path.resolve(root, rel, `init.${ext}`);
      if (ok(init)) return init;
    }
  }
  return null;
}

// A pathological require graph shouldn't stall the provider.
const MAX_SCRIPT_SOURCES = 60;

/**
 * All the Lua a template can reach: the inline `script` bodies, the file of
 * every `script(src)`, and — breadth-first — every module those `require`,
 * transitively. A helper library is where a big app actually writes the context
 * (`E.erro()` doing `ctx.erro = …` from `lib/entrevista.luau`), so stopping at
 * the template's own script would miss most of it.
 *
 * Returns `[{ uri, text, bodyStart, full, anchor }]`, `bodyStart` being the
 * offset the body sits at inside `full` (0 for a file) and `anchor` the path a
 * `require` inside it resolves against. Nearest first: the template's own
 * script wins over anything it pulls in.
 */
function scriptSources(documentUri, text) {
  const out = [];
  const anchorPath = documentUri.scheme === "file" ? documentUri.fsPath : "";

  const inlineRe =
    /<script(?![^>]*\bsrc\s*=)(?![^>]*\bfrom\s*=)[^>]*>([\s\S]*?)<\/script>/gi;
  let m;
  while ((m = inlineRe.exec(text)) !== null) {
    out.push({
      uri: documentUri,
      text: m[1],
      bodyStart: m.index + m[0].indexOf(m[1]),
      full: text,
      // An inline script has no file of its own; the engine anchors its
      // `require`s on the template (see `LuauComponent::from_file`).
      anchor: anchorPath,
    });
  }

  for (const tag of iterTags(text)) {
    if (tag.closing || tag.name.toLowerCase() !== "script") continue;
    const p = resolveAssetPath(documentUri, attrValue(tag, PATH_ATTRS.Script));
    if (!p) continue;
    const content = readFileCached(p);
    if (content === null) continue;
    out.push({ uri: vscode.Uri.file(p), text: content, bodyStart: 0, full: content, anchor: p });
  }

  const seen = new Set(out.map((s) => s.anchor).filter(Boolean));
  for (let i = 0; i < out.length && out.length < MAX_SCRIPT_SOURCES; i++) {
    const src = out[i];
    if (!src.anchor) continue;
    for (const { name } of luauRequires(src.text)) {
      const p = resolveLuauModule(src.anchor, name);
      if (!p || seen.has(p)) continue;
      seen.add(p);
      const content = readFileCached(p);
      if (content === null) continue;
      out.push({ uri: vscode.Uri.file(p), text: content, bodyStart: 0, full: content, anchor: p });
    }
  }
  return out;
}

/**
 * Where the context key `key` is written on the Rust side —
 * `ctx.set("key", …)`, `motor.define_data("key", …)` — or, for a file that
 * mixes both, `ctx.key = …`. Returns the char offset of the key, or -1. (The
 * Lua side goes through `contextWritesIn`, which extracts every key at once.)
 */
function findContextKeyOffset(text, key) {
  const k = escapeRe(key);
  const re = new RegExp(
    "ctx\\s*\\.\\s*(" + k + ")\\s*=(?!=)" +
      "|ctx\\s*\\[\\s*[\"'](" + k + ")[\"']\\s*\\]\\s*=(?!=)" +
      "|(?:set|define_data)\\s*\\(\\s*\"(" + k + ")\"",
    "g"
  );
  const m = re.exec(text);
  if (!m) return -1;
  const name = m[1] || m[2] || m[3];
  return m.index + m[0].lastIndexOf(name);
}

/**
 * Every context key the template's Lua writes, mapped to where it writes it.
 * Built in one pass over the whole script graph — a template reads dozens of
 * keys, and scanning each source once beats scanning it once per key. Nearest
 * source and first write win, so the template's own script beats a module it
 * pulls in.
 */
function contextWritesIn(sources) {
  const map = new Map();
  for (const src of sources) {
    for (const hit of collectContextWrites(src.text, 0)) {
      if (map.has(hit.name)) continue;
      map.set(
        hit.name,
        new vscode.Location(src.uri, offsetToPosition(src.full, src.bodyStart + hit.offset))
      );
    }
  }
  return map;
}

/** The context key `key`, looked up in the template's own Lua. */
function resolveContextKeyInLua(sources, key) {
  return contextWritesIn(sources).get(key) || null;
}

/**
 * The handler names an action value can resolve to, each with the char offset
 * it sits at inside `value` (so a link underlines just that span), most
 * specific first:
 *   - the value as written (offset 0);
 *   - `owner::action` → `action` — the engine routes to `owner` and the
 *     function is the rest (`route_to_owner`), so the link belongs on `action`;
 *   - `nome:sufixo` → `nome` — `run_inner` calls `nome(sufixo, value)` when no
 *     `nome:sufixo` function exists, so the link belongs on `nome`.
 */
function handlerCandidates(value) {
  const out = [{ name: value, start: 0 }];
  const ns = value.indexOf("::");
  if (ns >= 0) {
    const rest = value.slice(ns + 2);
    out.push({ name: rest, start: ns + 2 });
    const colon = rest.indexOf(":");
    if (colon > 0) out.push({ name: rest.slice(0, colon), start: ns + 2 });
  } else {
    const colon = value.indexOf(":");
    if (colon > 0) out.push({ name: value.slice(0, colon), start: 0 });
  }
  const seen = new Set();
  return out.filter((c) => c.name && !seen.has(c.name) && seen.add(c.name));
}

// `dialog(buttons = "…")` spellings, and the role keywords `botao_de`
// (src/dialogs.rs) peels off the END of a button spec.
const DIALOG_BUTTONS_ATTRS = new Set(["buttons"]);
const DIALOG_BUTTON_ROLES = new Set([
  "accept",
  "neutral", "cancel",
  "destructive", "danger",
]);

/**
 * The action a `dialog:<name>` value chains to (the engine's
 * `DIALOG_ACTION_PREFIX` — a button that opens another dialog), or null. Used to
 * point such an action at the `dialog(name = "…")`/component it names instead of
 * hunting for a `function dialog()`.
 */
function dialogChainName(value) {
  const rest = value.startsWith("dialog:") ? value.slice(7).trim() : "";
  return /^[A-Za-z_][\w-]*$/.test(rest) ? rest : null;
}

/**
 * Parse a `dialog(buttons = "…")` value the way `botao_de` (src/dialogs.rs)
 * does, yielding `{ action, start, end }` for every button that carries a
 * non-empty action — `start`/`end` are offsets into the value string covering
 * just the action token (not the label, not the trailing role keyword).
 *
 * The label is split off the FIRST `:`; a known role keyword is peeled off the
 * LAST `:`; whatever sits between is the action, colons and all — which is what
 * makes `Voltar:dialog:editar:neutral` yield the chain action `dialog:editar`.
 * A close-only button (`Cancelar::`, `Cancelar:`, `Cancelar`) yields nothing.
 */
function* dialogButtonActions(value) {
  let base = 0;
  for (const bruto of value.split("|")) {
    const colon = bruto.indexOf(":");
    if (colon >= 0) {
      let rest = bruto.slice(colon + 1);
      // Drop trailing role/space separators (`Cancelar::`, `X: `).
      rest = rest.replace(/[\s:]+$/, "");
      // Peel a trailing role keyword off the last `:`.
      const lastColon = rest.lastIndexOf(":");
      if (lastColon >= 0 &&
          DIALOG_BUTTON_ROLES.has(rest.slice(lastColon + 1).trim().toLowerCase())) {
        rest = rest.slice(0, lastColon);
      }
      const lead = rest.length - rest.trimStart().length;
      const action = rest.trim();
      if (action) {
        const start = base + colon + 1 + lead;
        yield { action, start, end: start + action.length };
      }
    }
    base += bruto.length + 1; // + the `|`
  }
}

/**
 * Parse a `dialog(buttons = "…")` value the same way, yielding `{ role, start,
 * end }` for every button that carries an explicit, KNOWN role keyword —
 * `start`/`end` cover just that trailing word. A button with no third
 * segment, or whose last segment isn't one of `DIALOG_BUTTON_ROLES`, yields
 * nothing for it — a role only counts when it's the keyword `botao_de` (see
 * `dialogButtonActions` above) itself recognizes, never the label or the
 * action half.
 */
function* dialogButtonRoles(value) {
  let base = 0;
  for (const bruto of value.split("|")) {
    const colon = bruto.indexOf(":");
    if (colon >= 0) {
      const rest = bruto.slice(colon + 1);
      const trimmed = rest.replace(/[\s:]+$/, "");
      const lastColon = trimmed.lastIndexOf(":");
      if (lastColon >= 0) {
        const word = trimmed.slice(lastColon + 1);
        const role = word.trim();
        if (role && DIALOG_BUTTON_ROLES.has(role.toLowerCase())) {
          const lead = word.length - word.trimStart().length;
          const start = base + colon + 1 + lastColon + 1 + lead;
          yield { role, start, end: start + role.length };
        }
      }
    }
    base += bruto.length + 1; // + the `|`
  }
}

/**
 * Where the Lua handler `name` is defined, given the template's `sources` (see
 * `scriptSources`). Empty when the template has no such function — a Rust-side
 * handler, or a typo; see `workspaceIndex().handlers`.
 */
function resolveLuaHandler(sources, name) {
  const out = [];
  for (const src of sources) {
    const off = findLuaFunctionOffset(src.text, name);
    if (off < 0) continue;
    out.push(
      new vscode.Location(src.uri, offsetToPosition(src.full, src.bodyStart + off))
    );
  }
  return out;
}

/**
 * The `{ start, end }` char offsets of the `{ … }` body that begins at or after
 * `from`, matching braces while skipping string/char literals and comments.
 */
function braceBlock(text, from) {
  const open = text.indexOf("{", from);
  if (open < 0) return null;
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    const c = text[i];
    if (c === '"') {
      // Skip a string literal (a `{` inside `"{contador}"` must not count).
      i++;
      while (i < text.length && text[i] !== '"') {
        if (text[i] === "\\") i++;
        i++;
      }
      continue;
    }
    if (c === "'") {
      // A char literal is skipped; a lone tick is a lifetime, not a quote.
      const lit = /^'(?:\\.|[^\\'])'/.exec(text.slice(i, i + 6));
      if (lit) i += lit[0].length - 1;
      continue;
    }
    if (c === "/" && text[i + 1] === "/") {
      const nl = text.indexOf("\n", i);
      i = nl < 0 ? text.length : nl;
      continue;
    }
    if (c === "/" && text[i + 1] === "*") {
      const close = text.indexOf("*/", i + 2);
      i = close < 0 ? text.length : close + 1;
      continue;
    }
    if (c === "{") depth++;
    else if (c === "}" && --depth === 0) return { start: open, end: i + 1 };
  }
  return null;
}

/**
 * Action names dispatched by a Rust `Component::update` — the `"nome" =>` arms
 * of its `match action`. A template with no `script` gets its handlers from
 * Rust, and those are what an action attribute names there.
 *
 * Each hit carries the `Template::File("…")` of the `impl Component` block it
 * came from, so a handler can be tied to the template that actually declares it
 * instead of to any homonym elsewhere in the workspace (see `rustHandlerFor`).
 */
function collectRustHandlers(text) {
  const out = [];

  const scanArms = (body, bodyStart, template) => {
    const fnRe = /fn\s+update\s*\(/g;
    let f;
    while ((f = fnRe.exec(body)) !== null) {
      const block = braceBlock(body, f.index);
      if (!block) continue;
      // `"nome" =>` / `"a" | "b" =>` arms, the `if action == "nome"` form, and
      // the `nome:sufixo` convention as Rust reads it — `strip_prefix("nome:")`.
      const armRe =
        /"([A-Za-z_][\w-]*):?"\s*(?:\||=>)|==\s*"([A-Za-z_][\w-]*):?"|(?:starts_with|strip_prefix)\s*\(\s*"([A-Za-z_][\w-]*):"/g;
      const arms = body.slice(block.start, block.end);
      let a;
      while ((a = armRe.exec(arms)) !== null) {
        const name = a[1] || a[2] || a[3];
        const at = a.index + a[0].indexOf('"' + name) + 1;
        out.push({ name, offset: bodyStart + block.start + at, template });
      }
      fnRe.lastIndex = block.end;
    }
  };

  const implRe = /impl\b[^{;]*?\bComponent\s+for\s+[\w:<>]+/g;
  const covered = [];
  let m;
  while ((m = implRe.exec(text)) !== null) {
    const block = braceBlock(text, m.index);
    if (!block) continue;
    const body = text.slice(block.start, block.end);
    const tpl = /Template::File\s*\(\s*"([^"]+)"/.exec(body);
    scanArms(body, block.start, tpl ? tpl[1] : null);
    covered.push([block.start, block.end]);
    implRe.lastIndex = block.end;
  }

  // `fn update` outside an `impl Component` block (a helper, a macro body):
  // still indexed, just without a template to tie it to.
  const strayRe = /fn\s+update\s*\(/g;
  while ((m = strayRe.exec(text)) !== null) {
    if (covered.some(([s, e]) => m.index >= s && m.index < e)) continue;
    const block = braceBlock(text, m.index);
    if (!block) continue;
    scanArms(text.slice(m.index, block.end), m.index, null);
    strayRe.lastIndex = block.end;
  }

  return out;
}

// ---------------------------------------------------------------------------
// GSS selectors — where `class="…"` / `id="…"` point to
// ---------------------------------------------------------------------------

/** `.gss` text with every C-style comment blanked to same-length spaces (newlines kept). */
function maskGssComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, (m) => m.replace(/[^\n]/g, " "));
}

/**
 * Split a comma-separated selector list (the text right before a `{`) into its
 * `.classe`/`#id` parts, pushing `{ name, kind: "class"|"id", start, end }`
 * (offsets into the ORIGINAL `.gss` text, via `baseOffset`) onto `out` for each
 * one. A bare tag selector (`Button`), a pseudo-state on its own (`:root`), or
 * anything else with no `.`/`#` prefix is skipped — nothing in the markup's
 * `class`/`id` attribute could ever point at it.
 */
function collectSelectorsIn(selText, baseOffset, out) {
  let offset = 0;
  for (const part of selText.split(",")) {
    const partOffset = baseOffset + offset;
    offset += part.length + 1; // + the comma split() ate
    const m = /^(\s*)([.#]?)([^\s:]+)/.exec(part);
    if (!m) continue;
    const prefix = m[2];
    const name = m[3];
    if (prefix !== "." && prefix !== "#") continue;
    const start = partOffset + m[1].length + 1; // +1 skips the . or #
    out.push({ name, kind: prefix === "." ? "class" : "id", start, end: start + name.length });
  }
}

/**
 * Every class/id selector an `.gss` source declares, as
 * `{ name, kind: "class"|"id", start, end }` — `start`/`end` span just the
 * name, right after the `.`/`#`, so a link underlines only that.
 *
 * Walks brace depth like `src/stylesheet.rs::parse_gss_in` does: the text
 * before a `{` at depth 0 is a selector list, same one level deeper when the
 * enclosing block is `@media (…) { … }` or `@container` (real selectors live inside one), and
 * a plain declaration body otherwise — never scanned for selectors, so a
 * property named e.g. `content: ".card"` can't be mistaken for one.
 */
function gssSelectors(gssText) {
  const masked = maskGssComments(gssText);
  const out = [];
  const stack = []; // { isMedia } per open brace
  let selStart = 0;
  for (let i = 0; i < masked.length; i++) {
    const c = masked[i];
    if (c === "{") {
      const parentAllows = stack.length === 0 || stack[stack.length - 1].isMedia;
      const selText = masked.slice(selStart, i);
      if (parentAllows) collectSelectorsIn(selText, selStart, out);
      stack.push({ isMedia: parentAllows && /^\s*@(?:media|container)\b/.test(selText) });
      selStart = i + 1;
    } else if (c === "}") {
      stack.pop();
      selStart = i + 1;
    }
  }
  return out;
}

const VAR_USE_RE = /var\(\s*(--[A-Za-z0-9_-]+)/g;

/** Cada `var(--nome)` de `text` fora de comentário: `{ name, start, end }`, só o nome. */
function varUses(text) {
  const masked = maskGssComments(text);
  const comments = commentRanges(text);
  const out = [];
  VAR_USE_RE.lastIndex = 0;
  let m;
  while ((m = VAR_USE_RE.exec(masked)) !== null) {
    if (inRanges(comments, m.index)) continue;
    const start = m.index + m[0].length - m[1].length;
    out.push({ name: m[1], start, end: start + m[1].length });
  }
  return out;
}

/**
 * Cada declaração `--nome: valor` de um `.gss`: `{ name, offset, root }`, `root`
 * quando o bloco que a contém é um `:root`.
 */
function gssVarDecls(gssText) {
  const masked = maskGssComments(gssText);
  const re = /(^|[\s{;])(--[A-Za-z0-9_-]+)\s*:/g;
  const out = [];
  let m;
  while ((m = re.exec(masked)) !== null) {
    const offset = m.index + m[1].length;
    const abre = masked.lastIndexOf("{", offset);
    const seletor = abre < 0 ? "" : masked.slice(masked.lastIndexOf("}", abre) + 1, abre);
    out.push({ name: m[2], offset, root: /:root\s*$/.test(seletor) });
  }
  return out;
}

/** As declarações de `name` entre `sources` (ver `styleSources`), na ordem delas. */
function localVarDecls(sources, name) {
  const out = [];
  for (const src of sources) {
    for (const d of gssVarDecls(src.text)) {
      if (d.name !== name) continue;
      out.push({ uri: src.uri, position: offsetToPosition(src.full, src.bodyStart + d.offset), root: d.root });
    }
  }
  return out;
}

/**
 * Para onde `var(--nome)` leva, como `{ uri, position }`: o `:root` que o
 * documento alcança; senão um `:root` do workspace (o motor junta as folhas, e é
 * no `app.gss` que a paleta costuma morar); senão qualquer declaração.
 */
async function resolveCssVar(documentUri, sources, name) {
  const aqui = localVarDecls(sources, name);
  const raiz = aqui.find((d) => d.root);
  if (raiz) return raiz;
  const hits = visibleHits((await workspaceIndex()).cssVars.get(name), documentUri);
  const roots = hits.filter((h) => h.root);
  const hit = nearestHit(roots.length ? roots : aqui.length ? [] : hits, documentUri);
  if (hit) return { uri: vscode.Uri.file(hit.fsPath), position: hit.position };
  return aqui[0] || null;
}

/**
 * All the `.gss` a document can reach: every inline `style` body (scoped or
 * global — both style somewhere in this document's tree) and every external
 * sheet named by `link(rel = stylesheet, href)` / `style(href)` (`rel`
 * defaults to `stylesheet`, mirroring `localImports`; a `style(href)` is the
 * engine's own sugar for a linked sheet — see `PATH_ATTRS.Style`). Returns
 * `[{ uri, text, bodyStart, full }]`, `bodyStart` the offset the body sits at
 * inside `full` (0 for a file) — the same shape `scriptSources` returns, for
 * the same reason (translating an in-source offset back to a position).
 */
function styleSources(documentUri, text) {
  const out = [];

  const inlineRe =
    /<style(?![^>]*\b(?:href|src|from|caminho)\s*=)[^>]*>([\s\S]*?)<\/style\s*>/gi;
  let m;
  while ((m = inlineRe.exec(text)) !== null) {
    out.push({
      uri: documentUri,
      text: m[1],
      bodyStart: m.index + m[0].indexOf(m[1]),
      full: text,
    });
  }

  for (const tag of iterTags(text)) {
    if (tag.closing) continue;
    const canon = NATIVE_LOOKUP[tag.name.toLowerCase()];
    if (canon !== "Link" && canon !== "Style") continue;
    if (canon === "Link") {
      const rel = (attrValue(tag, ["rel"]) || "stylesheet").toLowerCase();
      if (rel !== "stylesheet") continue;
    }
    const p = resolveAssetPath(documentUri, attrValue(tag, PATH_ATTRS[canon]));
    if (!p) continue;
    const content = readFileCached(p);
    if (content === null) continue;
    out.push({ uri: vscode.Uri.file(p), text: content, bodyStart: 0, full: content });
  }

  return out;
}

/** The first `.name`/`#name` rule among `sources` (see `styleSources`), or null. */
function findGssSelector(sources, kind, name) {
  for (const src of sources) {
    const sel = gssSelectors(src.text).find((s) => s.kind === kind && s.name === name);
    if (sel) {
      return new vscode.Location(src.uri, offsetToPosition(src.full, src.bodyStart + sel.start));
    }
  }
  return null;
}

// ---------------------------------------------------------------------------
// Component resolution
// ---------------------------------------------------------------------------

/** `PerfilCard` -> the keys it may be indexed under (`perfilcard`, `perfil_card`). */
function componentKeys(name) {
  const lower = name.toLowerCase();
  const snake = name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
  return [...new Set([lower, snake, lower.replace(/[_-]/g, "")])];
}

/**
 * Components declared by the document itself: `import(name = X, from = "…")` and
 * `link(rel = import, href = "…", as = X)`, yielded as `{ name, fsPath }` with the
 * name as written (it defaults to the file stem, like the engine's `file_stem`
 * fallback in `process_links`).
 */
function* importDecls(documentUri, text) {
  for (const tag of iterTags(text)) {
    if (tag.closing) continue;
    const canon = NATIVE_LOOKUP[tag.name.toLowerCase()];
    let href;
    let name;
    if (canon === "Import") {
      href = attrValue(tag, PATH_ATTRS.Import);
      name = attrValue(tag, ["name", "as"]);
    } else if (canon === "LazyImport") {
      href = attrValue(tag, PATH_ATTRS.LazyImport);
      name = attrValue(tag, ["as", "name"]);
    } else if (canon === "Link") {
      const rel = (attrValue(tag, ["rel"]) || "stylesheet").toLowerCase();
      if (rel !== "import" && rel !== "component") continue;
      href = attrValue(tag, PATH_ATTRS.Link);
      name = attrValue(tag, ["as", "name"]);
    } else {
      continue;
    }
    const p = resolveAssetPath(documentUri, href);
    if (!p) continue;
    const declared = name || path.basename(p).replace(/\.[^.]+$/, "");
    if (declared) yield { name: declared, fsPath: p };
  }
}

/** `importDecls` as a Map of lowercased name -> fsPath. */
function localImports(documentUri, text) {
  const map = new Map();
  for (const d of importDecls(documentUri, text)) map.set(d.name.toLowerCase(), d.fsPath);
  return map;
}


// ---------------------------------------------------------------------------
// Props declaradas (props no cabeçalho de um component)
// ---------------------------------------------------------------------------

/** Onde um `computed` do documento declara `name` (deslocamento), ou -1. */
function computedDecl(text, name) {
  const raiz = name.split(".")[0].replace(/[^A-Za-z0-9_-]/g, "");
  for (const bloco of text.matchAll(/<computed\b[^>]*>([\s\S]*?)<\/computed\s*>/gi)) {
    const m = new RegExp(`\\bname\\s*=\\s*"(${raiz})"`).exec(bloco[0]);
    if (m) return bloco.index + m.index + m[0].indexOf(m[1]);
  }
  return -1;
}

/**
 * Onde o `.vm.luau` do documento declara `name` (campo do `state`, `computed`,
 * validador ou comando), como `{ fsPath, text, offset }`, ou `null`.
 */
/**
 * O `{ … }` que abre em `abre` (índice de uma `{`) em `source`: devolve o índice do `}` que o fecha.
 * Pula strings e comentários de linha (`--`); chega para achar as seções do ViewModel.
 */
function fechaChave(source, abre) {
  let prof = 0;
  for (let i = abre; i < source.length; i++) {
    const c = source[i];
    if (c === "-" && source[i + 1] === "-") {
      while (i < source.length && source[i] !== "\n") i++;
    } else if (c === '"' || c === "'" || c === "`") {
      for (i++; i < source.length && source[i] !== c; i++) if (source[i] === "\\") i++;
    } else if (c === "{") prof++;
    else if (c === "}" && --prof === 0) return i;
  }
  return source.length;
}

/**
 * Onde um módulo de ViewModel declara `raiz`, como o índice do nome, ou -1. A declaração é uma chave
 * das seções do `return { state, computed, queries, validate, commands }` — e não um `message = …` de um
 * `toast { … }` qualquer no corpo —, então procura por seção, na ordem em que o autor lê a tela.
 */
function membroDoViewModel(source, raiz) {
  const chave = new RegExp(`(^[ \\t]*|[{,][ \\t]*)(${raiz})\\s*=(?!=)`, "m");
  const ret = /\breturn\s+(?:viewmodel\s*)?\{/.exec(source);
  const base = ret ? ret.index + ret[0].length - 1 : 0;
  for (const secao of ["state", "computed", "queries", "validate", "commands"]) {
    const m = new RegExp(`(^|[{,\\s])${secao}\\s*=\\s*\\{`, "m").exec(source.slice(base));
    if (!m) continue;
    const abre = base + m.index + m[0].length - 1;
    const fim = fechaChave(source, abre);
    const dentro = chave.exec(source.slice(abre + 1, fim));
    if (dentro) return abre + 1 + dentro.index + dentro[1].length;
  }
  const solto = chave.exec(source.slice(base));
  return solto ? base + solto.index + solto[1].length : -1;
}

function viewModelMember(documentUri, text, name) {
  const raiz = name.split("(")[0].split(".")[0].replace(/[^A-Za-z0-9_]/g, "");
  if (!raiz) return null;
  // O ViewModel escrito no próprio `.gv` (`viewmodel { … }`): no XML interno é o texto do
  // `<viewmodel>` sem `src`, e o deslocamento volta ao arquivo pelo `offsetToPosition`.
  const inline = /<viewmodel\s*>([\s\S]*?)<\/viewmodel\s*>/i.exec(text);
  if (inline) {
    const at = membroDoViewModel(inline[1], raiz);
    if (at < 0) return null;
    const corpo = inline.index + inline[0].indexOf(">") + 1;
    return { fsPath: null, uri: documentUri, text, offset: corpo + at };
  }
  const decl = /<viewmodel\b[^>]*?\b(?:src|href)\s*=\s*"([^"]+)"/i.exec(text);
  if (!decl) return null;
  const fsPath = resolveAssetPath(documentUri, decl[1]);
  if (!fsPath) return null;
  let source;
  try {
    source = fs.readFileSync(fsPath, "utf8");
  } catch (_) {
    return null;
  }
  const at = membroDoViewModel(source, raiz);
  if (at < 0) return null;
  return { fsPath, text: source, offset: at };
}

function viewModelLocation(member) {
  return new vscode.Location(
    member.uri || vscode.Uri.file(member.fsPath),
    offsetToPosition(member.text, member.offset)
  );
}

const PROPS_BLOCK_RE = /<props\s*>([\s\S]*?)<\/props\s*>/i;

/**
 * O contrato de props de um `.gv`, ou `null` quando o arquivo não declara um.
 *
 * `null` e `[]` querem dizer coisas diferentes, e a distinção é a mesma do
 * motor: sem `props` nada é checado; um `props` vazio declara que o
 * componente não aceita prop nenhuma.
 */
function declaredProps(fsPath) {
  const text = readFileCached(fsPath);
  if (!text) return null;
  // Um `screen` é uma janela: ninguém o usa como tag, e ele não tem contrato
  // de props. Um `props` que apareça nele é de um `component(name)` declarado
  // no `resources` — lido aqui, faria `app` (que casa com `views/app.gv`
  // pelo nome do arquivo) herdar as props do primeiro componente local da tela.
  const raiz = iterTags(text).next().value;
  if (raiz && /^(screen|tela)$/i.test(raiz.name)) return null;
  return propsFromText(semComponentesLocais(text));
}

/**
 * `text` com cada `component(name = "…")…` apagado (trocado por
 * espaços do mesmo tamanho), para o `props` de um componente local não passar
 * pelo contrato do arquivo que o declara.
 */
function semComponentesLocais(text) {
  let out = text;
  for (const name of localDefineNames(text)) {
    const bloco = localDefine(text, name);
    if (bloco) {
      out = out.slice(0, bloco.start) + " ".repeat(bloco.end - bloco.start) + out.slice(bloco.end);
    }
  }
  return out;
}

/**
 * Os nomes, como escritos, de todo `component(name = X)` declarado no
 * documento — fora de comentário. É o que o autocompletar oferece e o que o
 * índice do workspace registra; o bloco em si é o [`localDefine`].
 */
function localDefineNames(text) {
  const out = [];
  for (const tag of iterTags(text)) {
    // Auto-fechado não tem corpo e não declara nada — a mesma regra do
    // `localDefine` abaixo.
    if (tag.closing || tag.selfClosing) continue;
    const lower = tag.name.toLowerCase();
    if (lower !== "component") continue;
    const name = attrValue(tag, ["name", "as"]);
    if (name && name.trim()) out.push(name.trim());
  }
  return out;
}

/**
 * O bloco de um componente **declarado no próprio documento** —
 * `component(name = X) … ` dentro do `resources`.
 *
 * Devolve `{ start, end, nameStart }` (deslocamentos no texto) ou `null`. O
 * casamento do fechamento conta os `component` aninhados, que na prática não
 * existem, mas custam três linhas a menos do que um parser de verdade e evitam
 * que um `` de dentro corte o bloco no lugar errado.
 */
function localDefine(text, tagName) {
  const alvo = tagName.toLowerCase();
  // Um `dialog(name = X)` (Onda 8) declara um template sob o nome dele,
  // exatamente como um `component(name = X)` — então "ir para a definição"
  // tem de achar os dois.
  const abre = /<(component|componente|dialog|dialogo|diálogo)\b([^>]*)>/gi;
  let m;
  while ((m = abre.exec(text)) !== null) {
    const selfClosing = /\/\s*>$/.test(m[0]);
    const isComponent = /^(component|componente)$/i.test(m[1]);
    // `component(name = X)` auto-fechado não tem corpo: não é declaração.
    // Mas `dialog(name = X)` auto-fechado É uma — a caixa de mensagem, sem
    // corpo em markup —, e `dialog:X` a abre igual, então tem de ser achada.
    if (selfClosing && isComponent) continue;
    let nome = null;
    for (const attr of iterAttrs(m[2], 0)) {
      const n = attr.name.toLowerCase();
      if (n === "name" || n === "as") nome = attr.value;
    }
    if (!nome || nome.toLowerCase() !== alvo) continue;

    // Um `dialog(...)` auto-fechado é o bloco inteiro — não há fechamento
    // para procurar.
    if (selfClosing) {
      return { start: m.index, end: m.index + m[0].length, nameStart: m.index + 1 };
    }

    // Fim do bloco, contando aninhamento — da MESMA família da tag que abriu.
    // Procurar `` num bloco aberto por `dialog` não acharia
    // fim nenhum, e o bloco se estenderia até o fim do arquivo.
    const familia = isComponent ? "component|componente" : "dialog|dialogo|diálogo";
    const dentro = new RegExp(`<(${familia})\\b[^>]*>|</(${familia})\\s*>`, "gi");
    dentro.lastIndex = m.index + m[0].length;
    let nivel = 1;
    let fim;
    while ((fim = dentro.exec(text)) !== null) {
      if (fim[0].startsWith("</")) {
        if (--nivel === 0) {
          return { start: m.index, end: fim.index + fim[0].length, nameStart: m.index + 1 };
        }
      } else if (!/\/\s*>$/.test(fim[0])) {
        nivel++;
      }
    }
    return { start: m.index, end: text.length, nameStart: m.index + 1 };
  }
  return null;
}

/**
 * As props de um `props` avulso, dado o texto que o contém. Partilhada entre
 * o componente de arquivo ([`declaredProps`]) e o declarado no próprio
 * documento ([`localDefine`]) — as duas formas escrevem o MESMO bloco, e ler
 * cada uma com o seu parser seria pedir para elas divergirem.
 */
function propsFromText(text) {
  const block = PROPS_BLOCK_RE.exec(text);
  if (!block) return null;
  const props = [];
  const re = /<prop\b([^>]*)>/gi;
  let m;
  while ((m = re.exec(block[1])) !== null) {
    const attrs = {};
    for (const attr of iterAttrs(m[1], 0)) attrs[attr.name.toLowerCase()] = attr.value;
    const name = attrs.name;
    if (!name) continue;
    const padrao = attrs.default;
    // `prop(component, name = vazio)`: o valor da prop é o NOME de um
    // componente. O marcador é um atributo sem valor (o motor o normaliza para
    // `component=""`), que `iterAttrs` não enxerga — daí a busca no texto da
    // tag, com os valores entre aspas apagados antes.
    const semValores = m[1].replace(/"[^"]*"|'[^']*'/g, '""');
    const component =
      "component" in attrs ||
      /(^|\s)component(?=[\s/>]|$)/i.test(semValores);
    props.push({ name, default: padrao, component });
  }
  return props;
}

/** As props declaradas pelo componente que a tag `name` referencia. */
async function propsForTag(document, tagName) {
  if (NATIVE_LOOKUP[tagName.toLowerCase()]) return null;
  // Um componente declarado no próprio documento (`component(name = X)` no
  // `resources`) vem primeiro: ele não tem arquivo, então o índice do
  // workspace nunca o encontraria — e sem isto a tag ficaria sem completação
  // nem diagnóstico de prop, que é metade do que o editor faz por um
  // componente importado.
  const texto = document.getText();
  const local = localDefine(texto, tagName);
  if (local) return propsFromText(texto.slice(local.start, local.end));

  const index = await workspaceIndex();
  const imports = localImports(document.uri, document.getText());
  const fsPath = lookupComponent(index, imports, tagName, document.uri);
  return fsPath ? declaredProps(fsPath) : null;
}

// ---------------------------------------------------------------------------
// Workspace index (component names + Rust action handlers)
// ---------------------------------------------------------------------------

let indexPromise = null;

/** The workspace index, built on first use and kept until a file changes. */
function workspaceIndex() {
  if (!indexPromise) indexPromise = buildWorkspaceIndex();
  return indexPromise;
}

function invalidateWorkspaceIndex() {
  indexPromise = null;
}

function indexAdd(map, key, value, front) {
  if (!key) return;
  const list = map.get(key) || [];
  if (!list.some((v) => v.fsPath === value.fsPath && v.offset === value.offset)) {
    if (front) list.unshift(value);
    else list.push(value);
  }
  map.set(key, list);
}

/**
 * Index what only a workspace-wide scan can answer:
 *
 * `components` — name key -> declaring file, from
 *   1. template file names (`perfil_card.gv` answers both `perfil_card` and
 *      `PerfilCard`);
 *   2. `import(name = X, from = "…")` / `link(rel = import, as = X)` in any
 *      template (a component registered by one screen is visible to all);
 *   3. a name paired with a template path on the Rust/Lua side, in whatever
 *      shape the registration takes (`register_component`, a struct literal,
 *      a constructor call).
 *
 * `handlers` — action name -> the `"nome" =>` arm of a Rust `update`.
 */
/** Every `ctx.key = …` / `ctx["key"] = …` written in a Luau chunk. */
function collectContextWrites(text, baseOffset) {
  const out = [];
  const code = maskLuaComments(text);
  const re =
    /ctx\s*\.\s*([A-Za-z_]\w*)\s*=(?!=)|ctx\s*\[\s*["']([A-Za-z_]\w*)["']\s*\]\s*=(?!=)/g;
  let m;
  while ((m = re.exec(code)) !== null) {
    const name = m[1] || m[2];
    out.push({ name, offset: baseOffset + m.index + m[0].lastIndexOf(name) });
  }
  return out;
}

/**
 * Every global function a Luau chunk defines at column 1 — `function nome(…)`
 * (with or without a type annotation) and `nome = function …` — which is exactly
 * what the engine exposes as an action. `local` functions and `function M.x`
 * are module-private/exported, never an action, so they stay out.
 */
function collectLuaFunctions(text) {
  const out = [];
  const code = maskLuaComments(text);
  const patterns = [/^function[ \t]+([A-Za-z_]\w*)[ \t]*[(<]/gm, /^([A-Za-z_]\w*)[ \t]*=[ \t]*function\b/gm];
  for (const re of patterns) {
    let m;
    while ((m = re.exec(code)) !== null) {
      out.push({ name: m[1], offset: m.index + m[0].indexOf(m[1]) });
    }
  }
  return out;
}

async function buildWorkspaceIndex() {
  const components = new Map();
  // Component names as WRITTEN (lowercased -> name), for completion: the keys
  // of `components` are normalized and can't be offered back to the user.
  const componentNames = new Map();
  const addName = (name) => {
    const key = name.toLowerCase();
    if (!componentNames.has(key)) componentNames.set(key, name);
  };
  const handlers = new Map();
  // Context keys written anywhere in the workspace's Lua. The engine keeps a
  // single context for the whole app, so a key a screen reads is often written
  // by a sibling screen's script.
  const luaKeys = new Map();
  // Global Luau functions (= actions) defined anywhere in the workspace. A
  // component imported by a screen carries no `script` of its own, but its
  // `on_click="salvar"` is answered by the script the SCREEN loads — which is
  // not in this template's own script graph.
  const luaFunctions = new Map();
  // `formControl = nome` anywhere in the templates, and the error prefixes the
  // forms declare: together they answer where an `erro_nome` key comes from.
  const formControls = new Map();
  const errorPrefixes = new Set([DEFAULT_FORM_ERROR_PREFIX]);
  // template fsPath -> the .rs files whose `impl Component` renders it, and
  // directory -> the .rs files sitting in it (the fallback when the template
  // path is built at runtime instead of written as a literal).
  const rustByTemplate = new Map();
  const rustByDir = new Map();
  // `.gss` selectors declared anywhere in the workspace — external sheets and
  // every template's inline `style` bodies. A linked sheet applies
  // globally in the engine, so a class used by a component that carries no
  // `link` of its own (the common case: only the app's root screen links
  // one) still needs to resolve somewhere.
  // `--nome: valor` declarado em qualquer `.gss` ou `style` do workspace.
  const cssVars = new Map();
  const gssRules = new Map(); // ".name" | "#name" -> [{ fsPath, offset, position }]

  const templates = await vscode.workspace.findFiles(TEMPLATE_GLOB, EXCLUDE_GLOB, 2000);
  const byBasename = new Map(); // "inicio.gv" -> its full paths
  for (const uri of templates) {
    const file = path.basename(uri.fsPath);
    const list = byBasename.get(file) || [];
    list.push(uri.fsPath);
    byBasename.set(file, list);
    for (const key of componentKeys(file.replace(/\.[^.]+$/, ""))) {
      indexAdd(components, key, { fsPath: uri.fsPath });
    }
  }
  const inlineScriptRe = /<script(?![^>]*\bsrc\s*=)[^>]*>([\s\S]*?)<\/script>/gi;
  const inlineStyleRe =
    /<style(?![^>]*\b(?:href|src|from|caminho)\s*=)[^>]*>([\s\S]*?)<\/style\s*>/gi;
  for (const uri of templates) {
    const text = readFileCached(uri.fsPath);
    if (text === null) continue;
    for (const c of formControlsIn(text)) {
      indexAdd(formControls, c.name, {
        fsPath: uri.fsPath,
        offset: c.offset,
        position: offsetToPosition(text, c.offset),
      });
    }
    for (const prefix of formErrorPrefixesIn(text)) errorPrefixes.add(prefix);
    if (/<\s*(import|importar|link)\b/i.test(text)) {
      for (const d of importDecls(uri, text)) {
        indexAdd(components, d.name.toLowerCase(), { fsPath: d.fsPath }, true);
        addName(d.name);
      }
    }
    // `component(name = X)` in a template's resources: the engine puts it in
    // the same namespace as any other component, so another screen may use it.
    if (/<\s*componente?\b/i.test(text)) {
      for (const name of localDefineNames(text)) {
        for (const key of componentKeys(name)) indexAdd(components, key, { fsPath: uri.fsPath });
        addName(name);
      }
    }
    inlineScriptRe.lastIndex = 0;
    let sc;
    while ((sc = inlineScriptRe.exec(text)) !== null) {
      const bodyStart = sc.index + sc[0].indexOf(sc[1]);
      for (const hit of collectContextWrites(sc[1], bodyStart)) {
        indexAdd(luaKeys, hit.name, {
          fsPath: uri.fsPath,
          offset: hit.offset,
          position: offsetToPosition(text, hit.offset),
        });
      }
    }
    inlineStyleRe.lastIndex = 0;
    let st;
    while ((st = inlineStyleRe.exec(text)) !== null) {
      const bodyStart = st.index + st[0].indexOf(st[1]);
      for (const sel of gssSelectors(st[1])) {
        indexAdd(gssRules, (sel.kind === "class" ? "." : "#") + sel.name, {
          fsPath: uri.fsPath,
          offset: bodyStart + sel.start,
          position: offsetToPosition(text, bodyStart + sel.start),
        });
      }
      for (const d of gssVarDecls(st[1])) {
        indexAdd(cssVars, d.name, {
          fsPath: uri.fsPath,
          position: offsetToPosition(text, bodyStart + d.offset),
          root: d.root,
        });
      }
    }
  }

  const styleFiles = await vscode.workspace.findFiles(STYLE_GLOB, EXCLUDE_GLOB, 2000);
  for (const uri of styleFiles) {
    const text = readFileCached(uri.fsPath);
    if (text === null) continue;
    for (const sel of gssSelectors(text)) {
      indexAdd(gssRules, (sel.kind === "class" ? "." : "#") + sel.name, {
        fsPath: uri.fsPath,
        offset: sel.start,
        position: offsetToPosition(text, sel.start),
      });
    }
    for (const d of gssVarDecls(text)) {
      indexAdd(cssVars, d.name, { fsPath: uri.fsPath, position: offsetToPosition(text, d.offset), root: d.root });
    }
  }

  const code = await vscode.workspace.findFiles(CODE_GLOB, EXCLUDE_GLOB, 500);
  for (const uri of code) {
    const text = readFileCached(uri.fsPath);
    if (text === null) continue;

    // A component name paired with the template it renders, in whatever shape
    // the registration takes: `register_component("Nome", "tela.gv")`,
    // `Tela { nome: "perfil", template: "nav_perfil.gv" }`, `new("x", "x.gv")`.
    // The two literals must sit in the same expression — the gap may not cross
    // a quote, a `;`, or a block boundary, which is what keeps an unrelated
    // string from being paired with a path further down the file.
    NAMED_TEMPLATE_RE.lastIndex = 0;
    let m;
    while ((m = NAMED_TEMPLATE_RE.exec(text)) !== null) {
      const p = resolveAssetPath(uri, m[2]);
      if (!p) continue;
      for (const key of componentKeys(m[1])) {
        indexAdd(components, key, { fsPath: p }, true);
      }
      addName(m[1]);
    }

    if (!uri.fsPath.endsWith(".rs")) {
      for (const hit of collectContextWrites(text, 0)) {
        indexAdd(luaKeys, hit.name, {
          fsPath: uri.fsPath,
          offset: hit.offset,
          position: offsetToPosition(text, hit.offset),
        });
      }
      for (const hit of collectLuaFunctions(text)) {
        indexAdd(luaFunctions, hit.name, {
          fsPath: uri.fsPath,
          offset: hit.offset,
          position: offsetToPosition(text, hit.offset),
        });
      }
      continue;
    }

    // Any template path written in the file ties it to that template —
    // `Template::File("ui/inicio.gv")`, `register_component("inicio", …)`, a
    // struct literal, anything. A file that names the template is the file
    // that stands behind it.
    const tplRe = /"([^"]*\.(?:gv|xml))"/g;
    let t;
    while ((t = tplRe.exec(text)) !== null) {
      const resolved = resolveAssetPath(uri, t[1]);
      // The literal is often just a file name, with the directory computed at
      // runtime (`ui_dir().join(file)`), so fall back to matching by name.
      const targets = resolved
        ? [resolved]
        : byBasename.get(path.basename(t[1])) || [];
      for (const target of targets) {
        indexAdd(rustByTemplate, target, { fsPath: uri.fsPath });
      }
    }
    indexAdd(rustByDir, path.dirname(uri.fsPath), { fsPath: uri.fsPath });

    if (text.includes("fn update")) {
      for (const hit of collectRustHandlers(text)) {
        indexAdd(handlers, hit.name, {
          fsPath: uri.fsPath,
          offset: hit.offset,
          position: offsetToPosition(text, hit.offset),
          template: hit.template,
        });
      }
    }
  }
  return { components, componentNames, handlers, luaKeys, luaFunctions, formControls, errorPrefixes, rustByTemplate, rustByDir, gssRules, cssVars };
}

/** The `.rs` files that back `documentUri` — its renderer, or its neighbours. */
function rustFilesFor(index, documentUri) {
  const tied = index.rustByTemplate.get(documentUri.fsPath);
  if (tied && tied.length) return tied.map((v) => v.fsPath);
  const near = index.rustByDir.get(path.dirname(documentUri.fsPath)) || [];
  return near.map((v) => v.fsPath);
}

// A `form` derives one context key per bound control: `{prefix}{formControl}`,
// where the prefix is the form's own `errorPrefix` or `erro_` by default
// (`hydrate_form_controls` in eval.rs). Nothing in Luau or Rust writes
// `erro_ss_email`; the engine does, when `ss_email` fails validation.
const FORM_CONTROL_RE =
  /\b(?:formControl|form_control|form-control|controleForm|controle_form)\s*=\s*"?([A-Za-z_]\w*)/g;
const FORM_ERROR_PREFIX_RE =
  /\b(?:errorPrefix|error_prefix|error-prefix|prefixoErro|prefixo_erro)\s*=\s*"?([A-Za-z_]\w*)/g;
const DEFAULT_FORM_ERROR_PREFIX = "erro_";

/** `[{ name, offset }]` for every `formControl = nome` in `text` (`.gv`). */
function formControlsIn(text) {
  const out = [];
  FORM_CONTROL_RE.lastIndex = 0;
  let m;
  while ((m = FORM_CONTROL_RE.exec(text)) !== null) {
    out.push({ name: m[1], offset: m.index + m[0].lastIndexOf(m[1]) });
  }
  return out;
}

/** The error prefixes in play: the default plus every form's own `errorPrefix`. */
function formErrorPrefixesIn(text) {
  const out = new Set([DEFAULT_FORM_ERROR_PREFIX]);
  FORM_ERROR_PREFIX_RE.lastIndex = 0;
  let m;
  while ((m = FORM_ERROR_PREFIX_RE.exec(text)) !== null) out.add(m[1]);
  return out;
}

/**
 * The `formControl = nome` behind an engine-derived error key such as
 * `erro_ss_email` — this document first (positions go through `document` so a
 * `.gv` shadow maps back to the source), then the nearest one in the workspace.
 * Returns `{ location, control }` or null.
 */
function resolveFormErrorKey(document, index, key) {
  const text = document.getText();
  const local = formControlsIn(text);
  for (const prefix of formErrorPrefixesIn(text)) {
    if (!key.startsWith(prefix) || key.length === prefix.length) continue;
    const control = key.slice(prefix.length);
    const hit = local.find((c) => c.name === control);
    if (hit) {
      return { location: new vscode.Location(document.uri, document.positionAt(hit.offset)), control };
    }
  }
  if (index) {
    for (const prefix of index.errorPrefixes) {
      if (!key.startsWith(prefix) || key.length === prefix.length) continue;
      const control = key.slice(prefix.length);
      const best = nearestHit(index.formControls.get(control), document.uri);
      if (best) {
        return { location: new vscode.Location(vscode.Uri.file(best.fsPath), best.position), control };
      }
    }
  }
  return null;
}

/**
 * The context key `key` as written by some **other** script in the workspace —
 * the engine keeps one context for the whole app, so a screen commonly reads a
 * key a sibling screen writes. Among candidates, the one sharing the most path
 * with the document wins.
 */
function resolveContextKeyInWorkspaceLua(index, documentUri, key) {
  const best = nearestHit(index.luaKeys.get(key), documentUri);
  return best ? new vscode.Location(vscode.Uri.file(best.fsPath), best.position) : null;
}

/**
 * The global Luau function `name` defined by some script in the workspace — how
 * an imported component's action finds the handler the screen's script defines.
 * Among repeats, the nearest to the document wins (the engine has one global
 * namespace for actions, so the closest declaration is the one most likely meant).
 */
function resolveLuaFunctionInWorkspace(index, documentUri, name) {
  const best = nearestHit(index.luaFunctions.get(name), documentUri);
  return best ? new vscode.Location(vscode.Uri.file(best.fsPath), best.position) : null;
}

/**
 * Among `hits` (each carrying an `fsPath`), the one sharing the most leading
 * path segments with `documentUri` — the tie-breaker every workspace-wide
 * lookup uses when a name repeats (a context key, a `.gss` class): the engine
 * has one global namespace for each, so the nearest declaration is the one
 * most likely meant. Returns null for an empty/missing list.
 */
function nearestHit(hits, documentUri) {
  hits = visibleHits(hits, documentUri);
  if (!hits.length) return null;
  const dir = documentUri.scheme === "file" ? path.dirname(documentUri.fsPath) : "";
  let best = hits[0];
  let bestDepth = -1;
  for (const hit of hits) {
    const depth = dir ? sharedPathDepth(dir, path.dirname(hit.fsPath)) : 0;
    if (depth > bestDepth) {
      best = hit;
      bestDepth = depth;
    }
  }
  return best;
}

/** The context key `key`, looked up in the Rust that backs this template. */
function resolveContextKeyInRust(index, documentUri, key) {
  for (const fsPath of rustFilesFor(index, documentUri)) {
    const text = readFileCached(fsPath);
    if (text === null) continue;
    const off = findContextKeyOffset(text, key);
    if (off < 0) continue;
    return new vscode.Location(vscode.Uri.file(fsPath), offsetToPosition(text, off));
  }
  return null;
}

/**
 * The Rust `update` arm that handles `name` **for this template**. Handler names
 * repeat across a workspace (every `contador` has an `incrementar`), so a hit
 * only counts when the `impl Component` block it came from declares this very
 * template, or at least lives beside it. An ambiguous name gets no link — a
 * wrong jump is worse than none.
 */
function rustHandlerFor(index, documentUri, name) {
  const hits = index.handlers.get(name) || [];
  if (!hits.length) return null;
  const target = documentUri.fsPath;
  const dir = path.dirname(target);

  const declares = hits.find((h) => {
    if (!h.template) return false;
    const p = resolveAssetPath(vscode.Uri.file(h.fsPath), h.template);
    return p === target;
  });
  if (declares) return declares;

  // No `Template::File` to go by: accept a neighbour, which is how the examples
  // (and most single-screen apps) are laid out.
  const untied = hits.filter((h) => !h.template);
  return untied.find((h) => path.dirname(h.fsPath) === dir) || null;
}

/** How many leading path segments `a` and `b` share. */
function sharedPathDepth(a, b) {
  const x = a.split(path.sep);
  const y = b.split(path.sep);
  let n = 0;
  while (n < x.length && n < y.length && x[n] === y[n]) n++;
  return n;
}

/**
 * The declaring file of component `tag`, or null. The document's own `import`
 * wins; then, among the workspace candidates, the nearest one — a name like
 * `perfil` can be both `examples/perfil/perfil.gv` and the screen registered as
 * `perfil` next door, and the one sharing the most path with the document is
 * the one that screen means.
 */
function lookupComponent(index, imports, tag, documentUri) {
  const direct = imports.get(tag.toLowerCase());
  if (direct) return direct;

  const candidates = [];
  for (const key of componentKeys(tag)) {
    for (const hit of visibleHits(index.components.get(key), documentUri)) {
      if (!candidates.includes(hit.fsPath)) candidates.push(hit.fsPath);
    }
  }
  if (!candidates.length) return null;
  if (candidates.length === 1 || !documentUri || documentUri.scheme !== "file") {
    return candidates[0];
  }

  const dir = path.dirname(documentUri.fsPath);
  let best = candidates[0];
  let bestDepth = -1;
  for (const candidate of candidates) {
    const depth = sharedPathDepth(dir, path.dirname(candidate));
    if (depth > bestDepth) {
      best = candidate;
      bestDepth = depth;
    }
  }
  return best;
}

// Set in `activate`: the providers need the bundled reference doc.
let extensionPath = "";

/** The bundled reference doc position matching `pattern`, or its first line. */
function referenceLocation(pattern) {
  const ref = path.join(extensionPath, "references", "glacier-view.md");
  const text = readFileCached(ref);
  if (text === null) return null;
  const m = pattern.exec(text);
  return new vscode.Location(
    vscode.Uri.file(ref),
    m ? offsetToPosition(text, m.index) : new vscode.Position(0, 0)
  );
}

/**
 * Jump a native tag to its heading in the bundled reference doc.
 *
 * Tenta o nome canônico e, se ele não tiver cabeçalho, cada apelido. Isso
 * importa para as tags cujo canônico é um nome INTERNO do motor que ninguém
 * escreve: `dialog` é `DialogDef`, `component` é `ComponentRoot`, e o doc
 * — corretamente — documenta a grafia que se escreve, não a do `NodeType`.
 * Sem a busca por apelido, essas duas caíam na linha 1 do arquivo.
 */
function resolveNative(canonical) {
  const ref = path.join(extensionPath, "references", "glacier-view.md");
  const text = readFileCached(ref);
  if (text === null) return [];
  const grafias = [canonical, ...(NATIVE_TAGS[canonical] || PROSE_TAGS[canonical] || [])];
  for (const nome of grafias) {
    // O cabeçalho que NOMEIA a tag, ou — para uma grafia documentada como
    // apelido, tipo `else` sob o título de `template` — o primeiro cabeçalho que
    // a menciona.
    const own = new RegExp("^#+\\s*`?<?" + escapeRe(nome) + "\\b", "mi");
    const alias = new RegExp("^#+.*`" + escapeRe(nome) + "`", "mi");
    const m = own.exec(text) || alias.exec(text);
    if (m) {
      return [
        new vscode.Location(vscode.Uri.file(ref), offsetToPosition(text, m.index)),
      ];
    }
  }
  return [new vscode.Location(vscode.Uri.file(ref), new vscode.Position(0, 0))];
}

// ---------------------------------------------------------------------------
// Providers
// ---------------------------------------------------------------------------

/** Tooltip for a link that opens a file, by what kind of file it is. */
function pathTooltip(fsPath) {
  switch (path.extname(fsPath).toLowerCase()) {
    case ".luau":
    case ".lua":
      return "Open Lua script";
    case ".gss":
    case ".css":
      return "Open GSS stylesheet";
    case ".gv":
    case ".xml":
      return "Open template";
    case ".json":
      return "Open JSON";
    default:
      return "Open " + path.basename(fsPath);
  }
}

/**
 * The loop variables a template declares: `ForEach(var = c)`, `<template
 * for-each="…" var="c">`. Returns `[{ name, start, end }]` in document order —
 * a `{c.titulo}` refers to one of these, not to a context key.
 */
function loopVars(text, comments) {
  const out = [];
  for (const tag of iterTags(text, comments)) {
    if (tag.closing) continue;
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      const lower = attr.name.toLowerCase();
      if (lower !== "var") continue;
      const name = attr.value.trim();
      if (!/^[A-Za-z_]\w*$/.test(name)) continue;
      const start = attr.start + attr.value.indexOf(name);
      out.push({ name, start, end: start + name.length });
    }
  }
  return out;
}

/** The declaration of loop variable `name` closest above `offset`, or null. */
function loopVarFor(vars, name, offset) {
  let best = null;
  for (const v of vars) {
    if (v.name !== name || v.start > offset) continue;
    if (!best || v.start > best.start) best = v;
  }
  return best;
}

/**
 * Every file reference the document makes, as an underlined Ctrl/Cmd+clickable
 * link: `script(src)`, action handlers, `link`/`style` sheets, imports and
 * includes, assets, and component tags. References that resolve to nothing (a
 * missing file, a handler that exists nowhere) are dropped rather than linked
 * to a wrong target — the absent underline is itself the hint.
 */
async function provideDocumentLinks(document) {
  const text = document.getText();
  const comments = commentRanges(text);
  const imports = localImports(document.uri, text);
  const scripts = scriptSources(document.uri, text);
  const styles = styleSources(document.uri, text);
  // Context keys the template's own Lua writes — one pass, reused below.
  const luaWrites = contextWritesIn(scripts);
  const links = [];
  // Resolved against the workspace index, which is only built if needed.
  const pendingComponents = [];
  const pendingHandlers = [];
  const pendingKeys = [];
  const pendingSelectors = [];

  const range = (start, end) =>
    new vscode.Range(document.positionAt(start), document.positionAt(end));

  // A literal component name in an attribute value -> its declaration. Only
  // the name is underlined. A `component(name)` declared in this file's
  // resources comes first — it has no file, so the workspace index would
  // never find it —, then `import`, then the index. `{vazio}` is left alone:
  // that name only exists at runtime.
  const linkComponentValue = (attr) => {
    const name = attr.value.trim();
    if (!name || name.includes("{")) return;
    const start = attr.start + attr.value.indexOf(name);
    const link = new vscode.DocumentLink(range(start, start + name.length));
    link.tooltip = `Open component ${name}`;
    const local = localDefine(text, name);
    const direct = imports.get(name.toLowerCase());
    if (local) link.target = uriAt(document.uri, document.positionAt(local.nameStart));
    else if (direct) link.target = uriAt(direct);
    else pendingComponents.push({ link, name });
    links.push(link);
  };

  for (const tag of iterTags(text, comments)) {
    if (tag.closing) continue;
    const canon = NATIVE_LOOKUP[tag.name.toLowerCase()];

    // 1. Path attributes: script(src), link(href), style(href), <import
    //    from>, Include(src), Image(src), Svg(src).
    const pathAttrs = canon ? PATH_ATTRS[canon] : undefined;
    if (pathAttrs) {
      const wanted = pathAttrs.map((n) => n.toLowerCase());
      for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
        if (!wanted.includes(attr.name.toLowerCase())) continue;
        const p = resolveAssetPath(document.uri, attr.value);
        if (p) {
          const link = new vscode.DocumentLink(range(attr.start, attr.end), uriAt(p));
          link.tooltip = pathTooltip(p);
          links.push(link);
        }
        break; // `get_attr` takes the first spelling present
      }
    }

    // 2. Action attributes. Three shapes, in order:
    //    - an engine built-in (`clipboard:chave`, `window:close`): the suffix
    //      is a context key, or the whole thing is a command the engine runs;
    //    - `foo:arg`: the engine calls `foo(arg, value)`, so the link goes on
    //      the `foo` half;
    //    - `foo`: a plain handler.
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      if (!isActionAttr(attr.name)) continue;
      const written = attr.value.trim();
      const value = callHead(written);
      if (!value || value.includes("{")) continue;
      const start = attr.start + attr.value.indexOf(written);

      // `dialog:nome` — the engine opens that dialog; point at its
      // `dialog(name = nome)` (or the component/screen of that name).
      const chain = dialogChainName(value);
      if (chain) {
        const link = new vscode.DocumentLink(range(start, start + value.length));
        link.tooltip = `Open dialog "${chain}"`;
        const local = localDefine(text, chain);
        if (local) link.target = uriAt(document.uri, document.positionAt(local.nameStart));
        else pendingComponents.push({ link, name: chain });
        links.push(link);
        continue;
      }

      const builtin = builtinAction(value);
      if (builtin) {
        // A command the engine interprets: nothing in the workspace defines it,
        // so the link explains it instead.
        if (builtin.kind !== "key" || !builtin.arg) {
          const doc = referenceLocation(builtin.heading);
          if (doc) {
            const link = new vscode.DocumentLink(
              range(start, start + value.length),
              uriAt(doc.uri, doc.range.start)
            );
            link.tooltip = "Built-in action — open the reference";
            links.push(link);
          }
          continue;
        }
        // `clipboard:obra_pasta` — the suffix names a context key.
        const keyStart = start + builtin.prefix.length;
        const link = new vscode.DocumentLink(
          range(keyStart, keyStart + builtin.arg.length)
        );
        const lua = luaWrites.get(builtin.arg);
        if (lua) {
          link.target = uriAt(lua.uri, lua.range.start);
          link.tooltip = `Go to context key "${builtin.arg}"`;
        } else {
          pendingKeys.push({ link, key: builtin.arg, builtin: { value, start, range } });
        }
        links.push(link);
        continue;
      }

      // `on_change="__dialog.texto"` — the SAME draft key as `value=`, not a
      // handler (see `DIALOG_DRAFT_KEY_RE`). Links like any other context key,
      // with the reference doc as a fallback when nothing writes it.
      if (DIALOG_DRAFT_KEY_RE.test(value)) {
        const link = new vscode.DocumentLink(range(start, start + value.length));
        link.tooltip = `Go to context key "${value}"`;
        const lua = luaWrites.get(value);
        if (lua) link.target = uriAt(lua.uri, lua.range.start);
        else pendingKeys.push({ link, key: value, dialogDraft: true });
        links.push(link);
        continue;
      }

      let link = null;
      for (const c of handlerCandidates(value)) {
        const [lua] = resolveLuaHandler(scripts, c.name);
        if (!lua) continue;
        link = new vscode.DocumentLink(
          range(start + c.start, start + c.start + c.name.length)
        );
        link.target = uriAt(lua.uri, lua.range.start);
        link.tooltip = `Go to function ${c.name}()`;
        break;
      }
      if (!link) {
        // No Lua function anywhere in the template's own script graph. Before
        // asking the workspace index about a Rust handler, try the engine's
        // OWN fallback for a 100%-script component with no matching
        // function: `LuauComponent::dispatch` writes the value straight into
        // a context key of the SAME name (the "binding legado" that makes
        // `on_change="qr_texto"` work with no `qr_texto()` anywhere).
        for (const c of handlerCandidates(value)) {
          const key = luaWrites.get(c.name);
          if (!key) continue;
          link = new vscode.DocumentLink(
            range(start + c.start, start + c.start + c.name.length)
          );
          link.target = uriAt(key.uri, key.range.start);
          link.tooltip = `Go to context key "${c.name}"`;
          break;
        }
      }
      if (!link) {
        // Nothing in Lua either way: let the workspace index try the Rust
        // side, then the same legacy-binding fallback workspace-wide.
        link = new vscode.DocumentLink(range(start, start + value.length));
        pendingHandlers.push({ link, value, start, range });
      }
      links.push(link);
    }

    // 2b. dialog(buttons = "Rótulo:ação:papel|…") — each button's action token
    //     links like an action attribute; a `dialog:nome` chain points at that
    //     dialog. The trailing role keyword (`accept`/`neutral`/`destructive`,
    //     see `dialogButtonRoles`) links to the reference doc's table of them.
    //     The label alone is left unlinked.
    if (canon === "DialogDef") {
      for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
        if (!DIALOG_BUTTONS_ATTRS.has(attr.name.toLowerCase())) continue;
        if (attr.value.includes("{")) break;
        for (const b of dialogButtonActions(attr.value)) {
          const start = attr.start + b.start;
          const end = attr.start + b.end;
          const chain = dialogChainName(b.action);
          if (chain) {
            const link = new vscode.DocumentLink(range(start, end));
            link.tooltip = `Open dialog "${chain}"`;
            const local = localDefine(text, chain);
            if (local) link.target = uriAt(document.uri, document.positionAt(local.nameStart));
            else pendingComponents.push({ link, name: chain });
            links.push(link);
            continue;
          }
          let link = null;
          for (const c of handlerCandidates(b.action)) {
            const [lua] = resolveLuaHandler(scripts, c.name);
            if (!lua) continue;
            link = new vscode.DocumentLink(
              range(start + c.start, start + c.start + c.name.length)
            );
            link.target = uriAt(lua.uri, lua.range.start);
            link.tooltip = `Go to function ${c.name}()`;
            break;
          }
          if (!link) {
            // Same legacy-binding fallback as an action attribute (see the
            // action-attributes loop above).
            for (const c of handlerCandidates(b.action)) {
              const key = luaWrites.get(c.name);
              if (!key) continue;
              link = new vscode.DocumentLink(
                range(start + c.start, start + c.start + c.name.length)
              );
              link.target = uriAt(key.uri, key.range.start);
              link.tooltip = `Go to context key "${c.name}"`;
              break;
            }
          }
          if (!link) {
            link = new vscode.DocumentLink(range(start, end));
            pendingHandlers.push({ link, value: b.action, start, range });
          }
          links.push(link);
        }
        const roleDoc = referenceLocation(DIALOG_ROLE_HEADING);
        if (roleDoc) {
          for (const r of dialogButtonRoles(attr.value)) {
            const start = attr.start + r.start;
            const end = attr.start + r.end;
            const link = new vscode.DocumentLink(
              range(start, end),
              uriAt(roleDoc.uri, roleDoc.range.start)
            );
            link.tooltip = `Button role "${r.role}" — open the reference`;
            links.push(link);
          }
        }
        break; // `get_attr` takes the first `buttons` spelling present
      }
    }

    // 3. Binding attributes: value="user_name", items="tarefas", … name a
    //    context key straight, without `{}`. `__dialog.campo` (a dialog
    //    field's draft key) counts too, dot and all — see `DIALOG_DRAFT_KEY_RE`.
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      if (!attr.bound && !BINDING_ATTRS.has(attr.name.toLowerCase())) continue;
      const key = attr.value.trim();
      const plain = /^[A-Za-z_]\w*$/.test(key);
      const draft = !plain && DIALOG_DRAFT_KEY_RE.test(key);
      if (!key || (!plain && !draft)) continue; // literal or `{…}`
      const start = attr.start + attr.value.indexOf(key);
      const link = new vscode.DocumentLink(range(start, start + key.length));
      link.tooltip = `Go to context key "${key}"`;
      const lua = luaWrites.get(key);
      if (lua) link.target = uriAt(lua.uri, lua.range.start);
      else pendingKeys.push({ link, key, dialogDraft: draft });
      links.push(link);
    }

    // 3b. class="cartao destaque" / id="unico": each name is a `.gss`
    //     selector. Local sheets (this document's `link`/`style`) are
    //     tried first; a class defined only in another sheet falls back to
    //     the workspace index — styles apply globally in the engine, so a
    //     screen with no `link` of its own commonly still uses classes an
    //     `app.gss` loaded elsewhere declares.
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      for (const t of selectorTokens(attr)) {
        const { kind } = t;
        const link = new vscode.DocumentLink(range(t.start, t.end));
        const prefix = kind === "class" ? "." : "#";
        link.tooltip = `Go to ${prefix}${t.name}`;
        const local = findGssSelector(styles, kind, t.name);
        if (local) link.target = uriAt(local.uri, local.range.start);
        else pendingSelectors.push({ link, kind, name: t.name });
        links.push(link);
      }
    }

    // 4. Navigation attributes: navigateTo="perfil" -> the screen's template.
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      if (!NAV_ATTRS.has(attr.name.toLowerCase())) continue;
      const name = attr.value.trim();
      if (!name || name.includes("{")) continue;
      const link = new vscode.DocumentLink(range(attr.start, attr.end));
      link.tooltip = "Open screen";
      const direct = imports.get(name.toLowerCase());
      if (direct) link.target = uriAt(direct);
      else pendingComponents.push({ link, name });
      links.push(link);
    }

    // 4b. A component named by value on a native tag: <foreach
    //     fallback="ListaVazia">, template(foreach_fallback = "…"), <render
    //     component="…">. See `linkComponentValue`.
    const refAttrs = componentRefAttrs(canon);
    if (refAttrs) {
      for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
        if (refAttrs.has(attr.name.toLowerCase())) linkComponentValue(attr);
      }
    }

    // 5. Component tag: PerfilCard -> the file declaring it.
    if (!canon) {
      const link = new vscode.DocumentLink(
        range(tag.nameStart, tag.nameStart + tag.name.length)
      );
      link.tooltip = "Open component";
      // Declarado no próprio arquivo primeiro — a mesma ordem do F12 e do
      // `linkComponentValue`. Sem isto, o índice do workspace (que também
      // registra `component(name)`) resolvia para o topo do arquivo, e não
      // para a linha da declaração.
      const local = localDefine(text, tag.name);
      const direct = imports.get(tag.name.toLowerCase());
      if (local) link.target = uriAt(document.uri, document.positionAt(local.nameStart));
      else if (direct) link.target = uriAt(direct);
      else pendingComponents.push({ link, name: tag.name });
      links.push(link);

      // 5b. A prop the component declares `prop(component, name = "…")`: its
      //     value names a component (Etapa(vazio = FilaVazia)). Which props
      //     those are is read from the component's own props.
      const props = await propsForTag(document, tag.name).catch(() => null);
      const componentProps = new Set(
        (props || []).filter((p) => p.component).map((p) => p.name.toLowerCase())
      );
      if (componentProps.size) {
        for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
          if (componentProps.has(attr.name.toLowerCase())) linkComponentValue(attr);
        }
      }
    }
  }

  // 6. `{chave}` / `{chave|default}` anywhere in the markup — the same context
  //    key, reached through interpolation. Lua and GSS bodies are skipped:
  //    their braces are code, not interpolation.
  const skip = comments.concat(embeddedRanges(text));
  const vars = loopVars(text, comments);
  INTERPOLATION_RE.lastIndex = 0;
  let interp;
  while ((interp = INTERPOLATION_RE.exec(text)) !== null) {
    if (inRanges(skip, interp.index)) continue;
    const key = interp[1];
    const start = interp.index + 1;
    const link = new vscode.DocumentLink(range(start, start + key.length));

    // A loop variable shadows the context inside its subtree, so it answers
    // first — and it answers within the template, not from a script.
    const loop = loopVarFor(vars, key, interp.index);
    if (loop) {
      link.tooltip = `Go to loop variable "${key}"`;
      link.target = uriAt(document.uri, document.positionAt(loop.start));
      links.push(link);
      continue;
    }

    link.tooltip = `Go to context key "${key}"`;
    const lua = luaWrites.get(key);
    if (lua) link.target = uriAt(lua.uri, lua.range.start);
    else pendingKeys.push({ link, key });
    links.push(link);
  }

  if (
    pendingComponents.length ||
    pendingHandlers.length ||
    pendingKeys.length ||
    pendingSelectors.length
  ) {
    const index = await workspaceIndex();
    for (const { link, name } of pendingComponents) {
      const p = lookupComponent(index, imports, name, document.uri);
      if (p) link.target = uriAt(p);
    }
    for (const { link, kind, name } of pendingSelectors) {
      const hit = nearestHit(index.gssRules.get((kind === "class" ? "." : "#") + name), document.uri);
      if (hit) link.target = uriAt(hit.fsPath, hit.position);
    }
    const rustKey = new Map(); // key -> Location | null, resolved once
    for (const { link, key, builtin, dialogDraft } of pendingKeys) {
      if (!rustKey.has(key)) {
        rustKey.set(
          key,
          resolveContextKeyInRust(index, document.uri, key) ||
            resolveContextKeyInWorkspaceLua(index, document.uri, key)
        );
      }
      const rust = rustKey.get(key);
      if (rust) {
        link.target = uriAt(rust.uri, rust.range.start);
        link.tooltip = `Go to context key "${key}"`;
        continue;
      }
      // Written by no script: the engine derives `erro_<control>` itself, from
      // the form's `formControl`.
      const derived = resolveFormErrorKey(document, index, key);
      if (derived) {
        link.target = uriAt(derived.location.uri, derived.location.range.start);
        link.tooltip = `Chave de erro do campo "${derived.control}" — ir ao formControl`;
        continue;
      }
      // Written nowhere we can see. A plain `{chave}` just stays unlinked; a
      // built-in action still has something to say, so it points at the doc —
      // same for a `__dialog.*` draft key nothing explicitly seeds.
      if (dialogDraft) {
        const doc = referenceLocation(DIALOG_DRAFT_KEY_HEADING);
        if (doc) {
          link.target = uriAt(doc.uri, doc.range.start);
          link.tooltip = "Chave de rascunho __dialog.* — abrir a referência";
        }
        continue;
      }
      if (!builtin) continue;
      const doc = referenceLocation(BUILTIN_ACTIONS_HEADING);
      if (!doc) continue;
      link.range = builtin.range(builtin.start, builtin.start + builtin.value.length);
      link.target = uriAt(doc.uri, doc.range.start);
      link.tooltip = "Built-in action — open the reference";
    }

    for (const pending of pendingHandlers) {
      let resolved = false;
      for (const c of handlerCandidates(pending.value)) {
        const hit = rustHandlerFor(index, document.uri, c.name);
        if (!hit) continue;
        pending.link.range = pending.range(
          pending.start + c.start,
          pending.start + c.start + c.name.length
        );
        pending.link.target = uriAt(hit.fsPath, hit.position);
        pending.link.tooltip = `Go to handler "${c.name}" (Rust)`;
        resolved = true;
        break;
      }
      if (resolved) continue;
      // Not a Rust arm: a global Luau function in another script of the
      // workspace (the case of any component imported by a screen).
      for (const c of handlerCandidates(pending.value)) {
        const lua = resolveLuaFunctionInWorkspace(index, document.uri, c.name);
        if (!lua) continue;
        pending.link.range = pending.range(
          pending.start + c.start,
          pending.start + c.start + c.name.length
        );
        pending.link.target = uriAt(lua.uri, lua.range.start);
        pending.link.tooltip = `Go to function ${c.name}()`;
        resolved = true;
        break;
      }
      if (resolved) continue;
      // No handler anywhere in the workspace either: the same legacy-binding
      // fallback, now against every Rust/Lua source the index knows about.
      for (const c of handlerCandidates(pending.value)) {
        const found =
          resolveContextKeyInRust(index, document.uri, c.name) ||
          resolveContextKeyInWorkspaceLua(index, document.uri, c.name);
        if (!found) continue;
        pending.link.range = pending.range(
          pending.start + c.start,
          pending.start + c.start + c.name.length
        );
        pending.link.target = uriAt(found.uri, found.range.start);
        pending.link.tooltip = `Go to context key "${c.name}"`;
        break;
      }
    }
  }

  // `require("@ui-kit/x")`, `require("lib/x")` → o módulo Luau.
  for (const r of inlineRequires(document.uri, text)) {
    const link = new vscode.DocumentLink(range(r.start, r.end), uriAt(r.fsPath));
    link.tooltip = pathTooltip(r.fsPath);
    links.push(link);
  }

  // `var(--nome)` → a declaração `--nome:`.
  for (const use of varUses(text)) {
    const decl = await resolveCssVar(document.uri, styles, use.name);
    if (!decl) continue;
    const link = new vscode.DocumentLink(range(use.start, use.end), uriAt(decl.uri, decl.position));
    link.tooltip = `Go to ${use.name}`;
    links.push(link);
  }

  return links.filter((link) => link.target);
}

/**
 * Classify what the cursor is on:
 *   { kind: "action", name }         — an action attribute's value
 *   { kind: "key", name }            — a context key: `{chave}` or a binding
 *   { kind: "path", value }          — a path attribute's value
 *   { kind: "tag", name, canonical } — a tag name
 *   { kind: "class"|"styleId", name } — a token in class="…" / id="…"
 *   { kind: "cssVar", name }         — o `--nome` de um `var(--nome)`
 *   { kind: "media", name }          — `@media` / `media.width`: prefixo reservado do motor
 * or null.
 */
function classify(document, position) {
  const text = document.getText();
  const offset = document.offsetAt(position);

  const cssVar = varUses(text).find((u) => offset >= u.start && offset <= u.end);
  if (cssVar) return { kind: "cssVar", name: cssVar.name };

  const req = inlineRequires(document.uri, text).find((r) => offset >= r.start && offset <= r.end);
  if (req) return { kind: "file", fsPath: req.fsPath };

  // `{chave}` wins wherever it sits — attribute value or loose text.
  const skip = commentRanges(text).concat(embeddedRanges(text));
  INTERPOLATION_RE.lastIndex = 0;
  let interp;
  while ((interp = INTERPOLATION_RE.exec(text)) !== null) {
    if (inRanges(skip, interp.index)) continue;
    if (offset > interp.index && offset < interp.index + interp[0].length) {
      return { kind: "key", name: interp[1], offset: interp.index };
    }
  }

  // `@media.width`, `@media.is("mobile")`: nomes do motor, não do app. O laço de
  // interpolação acima não os vê (exige letra depois do `{`), e um atributo
  // `if = @media…` nem é classified como chave — sem esta regra o F12 respondia
  // "nenhuma definição", como se a escrita estivesse errada. O `@` também é parte
  // do símbolo: clicar nele não pode cair na resolução genérica de chave.
  MEDIA_USE_RE.lastIndex = 0;
  let media;
  while ((media = MEDIA_USE_RE.exec(text)) !== null) {
    if (inRanges(skip, media.index)) continue;
    if (offset >= media.index && offset < media.index + media[0].length) {
      return { kind: "media", name: media[0] };
    }
  }

  const proseRs = proseRanges(text);
  for (const tag of iterTags(text)) {
    if (offset < tag.nameStart) break; // tags come in document order
    const canon = canonicalAt(tag.name, tag.nameStart, proseRs);

    if (offset >= tag.nameStart && offset <= tag.nameStart + tag.name.length) {
      const naBandeja = TRAY_CHILD_TAGS.has(canon) && inRanges(trayRanges(text), tag.nameStart);
      return { kind: "tag", name: tag.name, canonical: naBandeja ? "Tray" : canon };
    }
    if (offset < tag.attrsStart || offset > tag.attrsEnd) continue;

    const pathAttrs = (canon ? PATH_ATTRS[canon] : undefined) || [];
    const wanted = pathAttrs.map((n) => n.toLowerCase());
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      // A class/id token wins, wherever it sits: a conditional class keeps
      // its name in the attribute NAME, outside the value checked below.
      for (const t of selectorTokens(attr)) {
        if (offset >= t.start && offset <= t.end) {
          return { kind: t.kind === "class" ? "class" : "styleId", name: t.name };
        }
      }
      if (offset < attr.start || offset > attr.end) continue;
      const lower = attr.name.toLowerCase();
      if (isActionAttr(lower)) {
        const name = callHead(attr.value.trim());
        if (!name) return null;
        // `on_change="__dialog.texto"` names a draft KEY, not a handler —
        // see `DIALOG_DRAFT_KEY_RE`.
        if (DIALOG_DRAFT_KEY_RE.test(name)) return { kind: "key", name };
        return { kind: "action", name };
      }
      if (attr.bound || BINDING_ATTRS.has(lower)) {
        const key = attr.value.trim();
        if (/^[A-Za-z_]\w*$/.test(key) || DIALOG_DRAFT_KEY_RE.test(key)) {
          return { kind: "key", name: key };
        }
        return null;
      }
      if (NAV_ATTRS.has(lower)) {
        const name = attr.value.trim();
        return name ? { kind: "tag", name, canonical: undefined } : null;
      }
      // `fallback`/`foreach_fallback`/`component` — see `componentRefAttrs`.
      // Resolves like a component tag, local `component(name)` first.
      if (componentRefAttrs(canon)?.has(lower)) {
        const name = attr.value.trim();
        if (!name || name.includes("{")) return null;
        return { kind: "tag", name, canonical: undefined };
      }
      // Inside a dialog(buttons = "…") value: which button's action — or role
      // keyword — is under the cursor? (The label classifies as nothing.)
      if (canon === "DialogDef" && DIALOG_BUTTONS_ATTRS.has(lower)) {
        const rel = offset - attr.start;
        for (const b of dialogButtonActions(attr.value)) {
          if (rel >= b.start && rel <= b.end) return { kind: "action", name: b.action };
        }
        for (const r of dialogButtonRoles(attr.value)) {
          if (rel >= r.start && rel <= r.end) return { kind: "dialogRole", name: r.role };
        }
        return null;
      }
      // Inside class="a b" / id="unico", but between the tokens.
      if (CLASS_ATTRS.has(lower) || ID_ATTRS.has(lower)) return null;
      if (wanted.includes(lower)) return { kind: "path", value: attr.value };
      // Any other attribute of a component tag may be a `prop(component)`.
      // Whether it is depends on the component's props, which only the
      // (async) definition resolver reads — see "componentProp" there.
      if (!canon) {
        const name = attr.value.trim();
        if (name && !name.includes("{")) {
          return { kind: "componentProp", tagName: tag.name, attrName: attr.name, name };
        }
      }
      return null;
    }
  }
  return null;
}

/** Definition(s) for what the cursor is on — the F12 side of the same links. */
async function resolveDefinition(document, position) {
  const hit = classify(document, position);
  if (!hit) return undefined;
  const text = document.getText();

  if (hit.kind === "cssVar") {
    const decl = await resolveCssVar(document.uri, styleSources(document.uri, text), hit.name);
    return decl ? [new vscode.Location(decl.uri, decl.position)] : undefined;
  }

  if (hit.kind === "media") {
    const doc = referenceLocation(RESPONSIVO_HEADING);
    return doc ? [doc] : undefined;
  }

  if (hit.kind === "action" || hit.kind === "key") {
    // `{media}` e `media.is(…)` usam um prefixo reservado (o check acusa), e não
    // uma chave/ação normal. Resolver antes faria o editor navegar para um
    // `ctx.media = …` que o template nunca vai ler.
    if (RESERVED_MEDIA.test(hit.name)) {
      const doc = referenceLocation(RESPONSIVO_HEADING);
      return doc ? [doc] : undefined;
    }
    const member = viewModelMember(document.uri, text, hit.name);
    if (member) return [viewModelLocation(member)];
  }

  if (hit.kind === "action") {
    const sources = scriptSources(document.uri, text);

    // `dialog:nome` opens another dialog — jump to its `dialog(name = nome)`
    // (or the component/screen registered under that name).
    const chain = dialogChainName(hit.name);
    if (chain) {
      const local = localDefine(text, chain);
      if (local) return [new vscode.Location(document.uri, document.positionAt(local.nameStart))];
      const index = await workspaceIndex();
      const p = lookupComponent(index, localImports(document.uri, text), chain, document.uri);
      return p ? [new vscode.Location(vscode.Uri.file(p), new vscode.Position(0, 0))] : undefined;
    }

    const builtin = builtinAction(hit.name);
    if (builtin) {
      if (builtin.kind === "key" && builtin.arg) {
        const lua = resolveContextKeyInLua(sources, builtin.arg);
        if (lua) return [lua];
        const index = await workspaceIndex();
        const rust = resolveContextKeyInRust(index, document.uri, builtin.arg);
        if (rust) return [rust];
      }
      const doc = referenceLocation(builtin.heading);
      return doc ? [doc] : undefined;
    }
    for (const c of handlerCandidates(hit.name)) {
      const lua = resolveLuaHandler(sources, c.name);
      if (lua.length) return lua;
    }
    const index = await workspaceIndex();
    for (const c of handlerCandidates(hit.name)) {
      const rust = rustHandlerFor(index, document.uri, c.name);
      if (rust) return [new vscode.Location(vscode.Uri.file(rust.fsPath), rust.position)];
    }
    for (const c of handlerCandidates(hit.name)) {
      const lua = resolveLuaFunctionInWorkspace(index, document.uri, c.name);
      if (lua) return [lua];
    }
    // No handler anywhere: the engine's own fallback for a 100%-script
    // component with no matching function (`LuauComponent::dispatch`'s
    // "binding legado") writes the value straight into a context key of the
    // SAME name — try that before giving up (this is what makes
    // `on_change="qr_texto"` resolve to `ctx.qr_texto = …` with no
    // `qr_texto()` anywhere).
    for (const c of handlerCandidates(hit.name)) {
      const found =
        resolveContextKeyInLua(sources, c.name) ||
        resolveContextKeyInRust(index, document.uri, c.name) ||
        resolveContextKeyInWorkspaceLua(index, document.uri, c.name);
      if (found) return [found];
    }
    return undefined;
  }

  if (hit.kind === "key") {
    if (hit.offset !== undefined) {
      const loop = loopVarFor(loopVars(text), hit.name, hit.offset);
      if (loop) {
        return [new vscode.Location(document.uri, document.positionAt(loop.start))];
      }
    }
    const derivado = computedDecl(text, hit.name);
    if (derivado >= 0) {
      return [new vscode.Location(document.uri, document.positionAt(derivado))];
    }
    const lua = resolveContextKeyInLua(scriptSources(document.uri, text), hit.name);
    if (lua) return [lua];
    const index = await workspaceIndex();
    const found =
      resolveContextKeyInRust(index, document.uri, hit.name) ||
      resolveContextKeyInWorkspaceLua(index, document.uri, hit.name);
    if (found) return [found];
    const derived = resolveFormErrorKey(document, index, hit.name);
    if (derived) return [derived.location];
    // A `__dialog.*` draft key that nothing explicitly seeds (the common
    // case: the widget alone writes it) has nowhere real to jump to — the
    // reference doc's explanation is the next best thing.
    if (DIALOG_DRAFT_KEY_RE.test(hit.name)) {
      const doc = referenceLocation(DIALOG_DRAFT_KEY_HEADING);
      return doc ? [doc] : undefined;
    }
    return undefined;
  }

  if (hit.kind === "dialogRole") {
    const doc = referenceLocation(DIALOG_ROLE_HEADING);
    return doc ? [doc] : undefined;
  }

  if (hit.kind === "class" || hit.kind === "styleId") {
    const selKind = hit.kind === "class" ? "class" : "id";
    const local = findGssSelector(styleSources(document.uri, text), selKind, hit.name);
    if (local) return [local];
    const index = await workspaceIndex();
    const nearest = nearestHit(
      index.gssRules.get((selKind === "class" ? "." : "#") + hit.name),
      document.uri
    );
    return nearest
      ? [new vscode.Location(vscode.Uri.file(nearest.fsPath), nearest.position)]
      : undefined;
  }

  if (hit.kind === "file") {
    return [new vscode.Location(vscode.Uri.file(hit.fsPath), new vscode.Position(0, 0))];
  }

  if (hit.kind === "path") {
    const p = resolveAssetPath(document.uri, hit.value);
    return p ? [new vscode.Location(vscode.Uri.file(p), new vscode.Position(0, 0))] : undefined;
  }

  // Etapa(vazio = FilaVazia): only a prop declared `prop(component)` names
  // a component; any other prop value is plain text, with nothing to open.
  if (hit.kind === "componentProp") {
    const props = await propsForTag(document, hit.tagName);
    const lower = hit.attrName.toLowerCase();
    const prop = (props || []).find((p) => p.name.toLowerCase() === lower);
    if (!prop || !prop.component) return undefined;
  }

  // tag
  if (hit.canonical) return resolveNative(hit.canonical);
  // Declarado no próprio arquivo (`component(name = X)` no `resources`):
  // o destino é o bloco, algumas linhas acima — não há arquivo para abrir, e
  // sem este ramo o F12 numa tag local simplesmente não faria nada.
  const local = localDefine(text, hit.name);
  if (local) {
    return [new vscode.Location(document.uri, document.positionAt(local.nameStart))];
  }
  const index = await workspaceIndex();
  const p = lookupComponent(index, localImports(document.uri, text), hit.name, document.uri);
  return p ? [new vscode.Location(vscode.Uri.file(p), new vscode.Position(0, 0))] : undefined;
}


// ---------------------------------------------------------------------------
// Diagnosticar props
// ---------------------------------------------------------------------------

/**
 * Marca no editor as mesmas violações que o motor recusaria no parse: prop
 * passada que o `props` não declara, e prop obrigatória faltando.
 */
async function refreshDiagnostics(document, collection) {
  if (document.languageId !== "glacier-view") return;
  const text = document.getText();
  const out = [];
  for (const tag of iterTags(text)) {
    if (tag.closing) continue;
    let props;
    try {
      props = await propsForTag(document, tag.name);
    } catch {
      continue;
    }
    if (!props) continue;
    const nomes = new Set(props.map((p) => p.name.toLowerCase()));
    const passadas = new Set();
    let temSpread = false;
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      const nome = attr.name.toLowerCase();
      if (SPREAD_ATTRS.has(nome)) {
        temSpread = true;
        continue;
      }
      // Conta como passada ANTES de pular as diretivas, como o motor: o
      // `MissingProp` dele olha todo atributo escrito, e só a checagem de prop
      // desconhecida ignora diretivas. Sem isto, uma prop cujo nome também é
      // apelido de diretiva (`vazio`, de `empty`) aparecia como faltando.
      passadas.add(nome);
      if (DIRECTIVE_ATTRS.has(nome)) continue;
      // `class:nome = expr` (0.169) é classe condicional do uso, como o `class`.
      if (nome.startsWith("class:")) continue;
      if (nomes.has(nome)) continue;
      const range = new vscode.Range(
        document.positionAt(attr.start - attr.name.length - 2),
        document.positionAt(attr.end + 1)
      );
      const lista = props.map((p) => p.name).join(", ") || "nenhuma";
      out.push(
        new vscode.Diagnostic(
          range,
          `${tag.name} não aceita a prop '${attr.name}' — o props dele declara: ${lista}`,
          vscode.DiagnosticSeverity.Error
        )
      );
    }
    // Com um spread em jogo, qualquer prop pode estar vindo do objeto; marcar
    // as que faltam seria um mar de erro falso sobre markup correto.
    if (temSpread) continue;
    for (const p of props) {
      if (p.default !== undefined || passadas.has(p.name.toLowerCase())) continue;
      out.push(
        new vscode.Diagnostic(
          new vscode.Range(
            document.positionAt(tag.nameStart),
            document.positionAt(tag.nameStart + tag.name.length)
          ),
          `${tag.name} precisa da prop '${p.name}': declarada sem default, então é obrigatória`,
          vscode.DiagnosticSeverity.Error
        )
      );
    }
  }
  await componentRefDiagnostics(document, text, out);
  pathDiagnostics(document, text, out);
  collection.set(document.uri, out);
}

/** Why `raw` resolved to nothing, saying where it was looked for. */
function missingPathMessage(documentUri, raw) {
  const m = LIB_PATH_RE.exec(raw);
  if (!m) {
    return (
      `arquivo não encontrado: "${raw}" — procurado a partir da pasta deste ` +
      `arquivo e da raiz do projeto (a pasta com views/ ou Cargo.toml)`
    );
  }
  const from = documentUri.scheme === "file" ? path.dirname(documentUri.fsPath) : "";
  return libraryDir(from, m[1])
    ? `a biblioteca \`${m[1]}\` não tem o arquivo "${m[2]}"`
    : `a biblioteca \`${m[1]}\` não está em .glacier/libs/${m[1]}; rode \`glacier deps sync\``;
}

/**
 * Path attributes (`PATH_ATTRS`) that point at a file nobody can find — the
 * same lookup the DocumentLink uses, so "no link" and "warning" always agree.
 * Without this, a wrong `src` in `screen(src = "…")` or `script(src = "…")`
 * just shows no underline, which reads as "the extension doesn't link this"
 * rather than "this path is wrong" — and the engine only says so at runtime.
 *
 * Warning, not error: an app can serve assets from somewhere the editor can't
 * see (`.assets(…)` with embedded bytes). Interpolated (`{…}`) and remote
 * paths are skipped, as in `resolveAssetPath`.
 */
function pathDiagnostics(document, text, out) {
  const comments = commentRanges(text);
  for (const tag of iterTags(text, comments)) {
    if (tag.closing) continue;
    const canon = NATIVE_LOOKUP[tag.name.toLowerCase()];
    const pathAttrs = canon ? PATH_ATTRS[canon] : undefined;
    if (!pathAttrs) continue;
    const wanted = pathAttrs.map((n) => n.toLowerCase());
    for (const attr of iterAttrs(tag.attrsText, tag.attrsStart)) {
      if (!wanted.includes(attr.name.toLowerCase())) continue;
      const raw = attr.value.trim();
      const checkable =
        raw && !raw.includes("{") && !/^[a-z][a-z0-9+.-]*:\/\//i.test(raw);
      if (checkable && !resolveAssetPath(document.uri, raw)) {
        out.push(
          new vscode.Diagnostic(
            new vscode.Range(document.positionAt(attr.start), document.positionAt(attr.end)),
            missingPathMessage(document.uri, raw),
            vscode.DiagnosticSeverity.Warning
          )
        );
      }
      break; // `get_attr` takes the first spelling present
    }
  }
}

/**
 * Component names written as values — `foreach(fallback)`, `<template
 * foreach_fallback>`, `render(component)` and the props a component declares
 * `prop(component)` — that resolve to nothing this editor can see.
 *
 * Warning, not error: a component registered from Rust in a shape the workspace
 * index doesn't recognize is still valid, and only the engine knows for sure.
 * The two `template` mistakes the parser refuses outright are errors.
 */
async function componentRefDiagnostics(document, text, out) {
  const imports = localImports(document.uri, text);
  let index = null;
  const conhecido = async (name) => {
    const lower = name.toLowerCase();
    if (NATIVE_LOOKUP[lower] || imports.has(lower) || localDefine(text, name)) return true;
    if (!index) index = await workspaceIndex();
    return !!lookupComponent(index, imports, name, document.uri);
  };
  const erroNoAtributo = (attr, message) =>
    out.push(
      new vscode.Diagnostic(
        new vscode.Range(
          document.positionAt(attr.start - attr.name.length - 2),
          document.positionAt(attr.end + 1)
        ),
        message,
        vscode.DiagnosticSeverity.Error
      )
    );

  for (const tag of iterTags(text)) {
    if (tag.closing) continue;
    const canon = NATIVE_LOOKUP[tag.name.toLowerCase()];
    const attrs = [...iterAttrs(tag.attrsText, tag.attrsStart)];

    if (canon === "Template") {
      const temForeach = attrs.some((a) => TEMPLATE_FOREACH_ATTRS.has(a.name.toLowerCase()));
      for (const a of attrs) {
        const lower = a.name.toLowerCase();
        if (FOREACH_FALLBACK_ATTRS.has(lower)) {
          erroNoAtributo(
            a,
            `\`${a.name}\` num template: use \`foreach_fallback\` — o template também é if/else, e ali \`fallback\` leria como um senão`
          );
        } else if (TEMPLATE_FALLBACK_ATTRS.has(lower) && !temForeach) {
          erroNoAtributo(
            a,
            `\`${a.name}\` num template sem \`foreach\`: não há lista para estar vazia (para um else, use template(else))`
          );
        }
      }
    }

    let refs = canon ? componentRefAttrs(canon) : null;
    if (!canon) {
      const props = await propsForTag(document, tag.name).catch(() => null);
      const nomes = (props || []).filter((p) => p.component).map((p) => p.name.toLowerCase());
      if (nomes.length) refs = new Set(nomes);
    }
    if (!refs) continue;
    for (const a of attrs) {
      if (!refs.has(a.name.toLowerCase())) continue;
      const name = a.value.trim();
      if (!name || name.includes("{") || (await conhecido(name))) continue;
      const start = a.start + a.value.indexOf(name);
      out.push(
        new vscode.Diagnostic(
          new vscode.Range(document.positionAt(start), document.positionAt(start + name.length)),
          `'${name}' não é um componente conhecido: declare-o no resources, importe-o ou registre-o (o motor erra ao avaliar se ele não existir)`,
          vscode.DiagnosticSeverity.Warning
        )
      );
    }
  }
}

/**
 * A aspa dupla no `.gv` — ver `gv-typing.js`. O comando `type` é o que o
 * editor chama a cada tecla; aqui só a `"` num `.gv` é tratada, e todo o resto
 * segue para o `default:type`.
 */
function typeQuote(args) {
  const editor = vscode.window.activeTextEditor;
  const delegate = () => vscode.commands.executeCommand("default:type", args);
  if (
    !editor ||
    !args ||
    args.text !== '"' ||
    editor.document.languageId !== "glacier-view" ||
    editor.selections.length !== 1 ||
    !editor.selection.isEmpty
  ) {
    return delegate();
  }
  const doc = editor.document;
  const offset = doc.offsetAt(editor.selection.active);
  const edit = gvTyping.quoteEdit(gvTyping.decideQuote(doc.getText(), offset), offset);
  if (!edit) return delegate();
  const place = () => {
    const p = doc.positionAt(edit.cursor);
    editor.selection = new vscode.Selection(p, p);
  };
  if (!edit.insert) {
    place();
    return undefined;
  }
  return editor.edit((b) => b.insert(doc.positionAt(edit.at), edit.insert)).then(place);
}

// ---------------------------------------------------------------------------
// Hover — o mesmo destino do F12, mostrado sem sair do arquivo
// ---------------------------------------------------------------------------

const HOVER_LANG = { ".luau": "lua", ".lua": "lua", ".rs": "rust", ".gss": "css", ".gv": "xml", ".json": "json" };
const HOVER_LINHAS = 8;

/**
 * O trecho do arquivo de destino que o hover mostra: a partir da linha do
 * destino, até `HOVER_LINHAS` linhas ou até o `end` que fecha uma função Lua.
 * Num `.md` (a referência embutida), a seção inteira até o próximo título.
 */
function trechoDoDestino(fsPath, linha) {
  let texto;
  try {
    texto = fs.readFileSync(fsPath, "utf8");
  } catch (_) {
    return null;
  }
  const linhas = texto.split("\n");
  const ext = path.extname(fsPath).toLowerCase();
  const out = [];
  if (ext === ".md") {
    const nivel = /^(#+)\s/.exec(linhas[linha] || "");
    for (let i = linha; i < linhas.length && out.length < HOVER_LINHAS * 2; i++) {
      const t = /^(#+)\s/.exec(linhas[i]);
      if (i > linha && t && nivel && t[1].length <= nivel[1].length) break;
      out.push(linhas[i]);
    }
    return { lang: "", texto: out.join("\n").trim() };
  }
  const lang = HOVER_LANG[ext] || "";
  // Uma função mostra o corpo; qualquer outro destino (`ctx.x = …`, uma regra
  // `.gss`) já se explica na própria linha e nas vizinhas.
  const corpo = /\bfunction\b|\bfn\b|\{\s*$/.test(linhas[linha] || "");
  const limite = corpo ? HOVER_LINHAS : 2;
  for (let i = linha; i < linhas.length && out.length < limite; i++) {
    out.push(linhas[i]);
    if (ext.startsWith(".lua") && i > linha && /^end\b/.test(linhas[i])) break;
  }
  return { lang, texto: out.join("\n").replace(/\s+$/, "") };
}

// As props que o componente sob o cursor declara, em markdown — ou "" quando a
// tag não é um componente com contrato. `default` ausente = obrigatória.
async function propsMarkdown(document, position) {
  const adaptado = adaptDocument(document);
  const hit = classify(adaptado, position);
  if (!hit || hit.kind !== "tag" || hit.canonical) return "";
  const props = await propsForTag(adaptado, hit.name).catch(() => null);
  if (!props || !props.length) return "";
  const linhas = props.map((p) => {
    const tipo = p.component ? " *(componente)*" : "";
    const padrao = p.default === undefined ? " — obrigatória" : ` = \`${p.default}\``;
    return `- \`${p.name}\`${tipo}${padrao}`;
  });
  return `**Props** de \`${hit.name}\`\n\n${linhas.join("\n")}`;
}

/**
 * O `@nome` sob o cursor num `.gv` que a leitura em XML não reconheceu como
 * chave: o conteúdo posicional (`text(@x)`) e a condição (`if @x`).
 */
async function resolveAtName(document, position) {
  if (document.languageId !== "glacier-view") return undefined;
  const range = document.getWordRangeAtPosition(position, /@[A-Za-z_][\w]*(\.[\w]+)*/);
  if (!range) return undefined;
  // `"@ui-kit/x.gv"`: o `@ui` é parte do nome da biblioteca, não uma chave.
  const antes = document.lineAt(range.start.line).text.slice(0, range.start.character);
  const depois = document.lineAt(range.end.line).text.slice(range.end.character);
  if (/["']$/.test(antes) && /^[\w-]*\//.test(depois)) return undefined;
  const name = document.getText(range).slice(1);
  if (RESERVED_MEDIA.test(name)) {
    const doc = referenceLocation(RESPONSIVO_HEADING);
    return doc ? [doc] : undefined;
  }
  const xml = adaptDocument(document).getText();
  const member = viewModelMember(document.uri, xml, name);
  if (member) return [viewModelLocation(member)];
  const derivado = computedDecl(xml, name);
  if (derivado >= 0) return [new vscode.Location(document.uri, offsetToPosition(xml, derivado))];
  const lua = resolveContextKeyInLua(scriptSources(document.uri, xml), name);
  if (lua) return [lua];
  const index = await workspaceIndex();
  const found = resolveContextKeyInWorkspaceLua(index, document.uri, name);
  return found ? [found] : undefined;
}

// ---------- Tipos (`type`, `nome: T`): hover, F12 e completar ----------

/** Um módulo Luau pedido por um `.gv` (`from`) ou por outro módulo (`require`). */
function moduloDe(document) {
  return (href, deArquivo) => {
    const pasta = path.dirname(deArquivo || document.uri.fsPath);
    const nome = /\.luau?$/.test(href) ? href : `${href}.luau`;
    const alvo =
      [path.join(pasta, nome), path.join(pasta, "lib", nome), path.join(pasta, href, "init.luau")].find((p) =>
        fs.existsSync(p)
      ) || (deArquivo ? null : resolveAssetPath(document.uri, href));
    const src = alvo && readFileCached(alvo);
    return src ? { arquivo: alvo, src } : null;
  };
}

function lugarDoTipo(document, r) {
  if (!r) return undefined;
  const arquivo = r.arquivo || (r.amb && r.amb.arquivo);
  if (!arquivo) return new vscode.Location(document.uri, document.positionAt(r.off));
  return new vscode.Location(vscode.Uri.file(arquivo), offsetToPosition(readFileCached(arquivo) || "", r.off));
}

/** O tipo sob o cursor, num `@a.b` ou no nome de um tipo: `{ titulo, forma, lugar }`. */
function tipoEm(document, position) {
  if (document.languageId !== "glacier-view") return undefined;
  const src = document.getText();
  if (!/^[ \t]*type\s|\b(?:props|state|viewmodel)\s*\{/m.test(src)) return undefined;
  const lido = gvTypes.ler(src);
  const modulo = moduloDe(document);
  const caminho = document.getWordRangeAtPosition(position, /@[A-Za-z_]\w*(\.\w+)*/);
  if (caminho) {
    // Só até o segmento sob o cursor: em `@s.dono.nome`, `dono` é o `@s.dono`.
    const texto = document.getText(caminho);
    const em = position.character - caminho.start.character;
    const fim = texto.indexOf(".", Math.max(em, 1));
    const nome = texto.slice(1, fim < 0 ? undefined : fim);
    const r = gvTypes.resolve(lido, nome, document.offsetAt(caminho.start), modulo);
    if (!r) return undefined;
    // Quem declarou o campo é `arquivo`; `amb` é onde o tipo dele se resolve.
    const lugar = r.arquivo || !/\./.test(nome) ? lugarDoTipo(document, { off: r.off, arquivo: r.arquivo }) : lugarDoTipo(document, r);
    if (!r.tipo) return { lugar };
    const aberto = r.tipo.k === "nome" && gvTypes.abreTipo(r.tipo, r.amb, modulo);
    return { titulo: `@${nome}: ${gvTypes.mostra(r.tipo)}`, forma: aberto && gvTypes.mostra(aberto.tipo), lugar };
  }
  const palavra = document.getWordRangeAtPosition(position, /[A-Za-z_]\w*/);
  const nome = palavra && document.getText(palavra);
  if (!nome || !lido.tipos.has(nome)) return undefined;
  const linha = document.lineAt(position.line).text;
  // O nome de um tipo só é um tipo depois de `type` ou de um `:` de anotação.
  if (!/^\s*type\s/.test(linha) && !/^\s*[A-Za-z_]\w*\s*:/.test(linha)) return undefined;
  const d = gvTypes.declaracao(nome, { tipos: lido.tipos, src }, modulo);
  if (!d) return undefined;
  return { titulo: `type ${nome}`, forma: d.tipo && gvTypes.mostra(d.tipo), lugar: lugarDoTipo(document, d) };
}

const completaTipos = {
  provideCompletionItems(document, position) {
    const antes = document.lineAt(position.line).text.slice(0, position.character);
    const m = /@([A-Za-z_][\w.]*)?$/.exec(antes);
    if (!m) return undefined;
    const src = document.getText();
    const off = document.offsetAt(position);
    const lido = gvTypes.ler(src);
    const escrito = m[1] || "";
    const ponto = escrito.lastIndexOf(".");
    const achados =
      ponto >= 0
        ? gvTypes.campos(lido, escrito.slice(0, ponto), off, moduloDe(document))
        : gvTypes.nomesEm(lido, off);
    return achados.map((c) => {
      const item = new vscode.CompletionItem(c.nome, vscode.CompletionItemKind[ponto >= 0 ? "Field" : "Variable"]);
      if (c.tipo) item.detail = gvTypes.mostra(c.tipo);
      return item;
    });
  },
};

async function resolveEverything(document, position) {
  const tipado = tipoEm(document, position);
  if (tipado && tipado.lugar) return [tipado.lugar];
  const found = await resolveDefinition(adaptDocument(document), position);
  return found && found.length ? found : resolveAtName(document, position);
}

async function provideHover(document, position) {
  let locs;
  try {
    locs = await resolveEverything(document, position);
  } catch (_) {
    locs = undefined;
  }
  const md = new vscode.MarkdownString();
  const tipado = tipoEm(document, position);
  if (tipado && tipado.titulo) {
    md.appendCodeblock(tipado.titulo + (tipado.forma ? `\n-- ${tipado.forma}` : ""), "lua");
  }
  const propsMd = await propsMarkdown(document, position).catch(() => "");
  if (propsMd) md.appendMarkdown(propsMd + "\n\n---\n\n");
  const loc = locs && locs[0];
  if (loc && loc.uri && loc.range && loc.uri.scheme === "file") {
    const aqui = loc.uri.fsPath === document.uri.fsPath && loc.range.start.line === position.line;
    const trecho = aqui ? null : trechoDoDestino(loc.uri.fsPath, loc.range.start.line);
    if (trecho && trecho.texto) {
      md.appendMarkdown(`*${vscode.workspace.asRelativePath(loc.uri)}:${loc.range.start.line + 1}*\n\n`);
      md.appendCodeblock(trecho.texto, trecho.lang || "text");
    }
  }
  if (!md.value.trim()) return undefined;
  if (propsMd && !tipado && !md.value.includes("```")) md.value = md.value.replace(/\n\n---\n\n$/, "");
  return new vscode.Hover(md);
}

// ---------- i18n: Ctrl+clique / hover em `t('tela.chave')` ----------

// A chave sob o cursor numa chamada `t('...')`, ou undefined.
function chaveI18nEm(document, position) {
  const linha = document.lineAt(position.line).text;
  const re = /\bt\(\s*(['"])([^'"\n]+)\1/g;
  let m;
  while ((m = re.exec(linha))) {
    const ini = m.index + m[0].indexOf(m[1]) + 1;
    const fim = ini + m[2].length;
    if (position.character >= ini && position.character <= fim) {
      return { chave: m[2], range: new vscode.Range(position.line, ini, position.line, fim) };
    }
  }
  return undefined;
}

// Os catálogos `locales/*.json` do projeto: o `locales/` mais próximo subindo
// a partir do arquivo; se não houver, os do workspace.
async function catalogosI18n(document) {
  const fs = require("fs");
  const path = require("path");
  let dir = path.dirname(document.uri.fsPath);
  for (let i = 0; i < 8; i++) {
    const loc = path.join(dir, "locales");
    try {
      if (fs.statSync(loc).isDirectory()) {
        return fs
          .readdirSync(loc)
          .filter((f) => f.endsWith(".json"))
          .sort()
          .map((f) => path.join(loc, f));
      }
    } catch (_) {}
    const pai = path.dirname(dir);
    if (pai === dir) break;
    dir = pai;
  }
  const uris = await vscode.workspace.findFiles("**/locales/*.json", "**/{node_modules,target}/**", 20);
  return uris.map((u) => u.fsPath);
}

// Onde a chave é definida num catálogo: { linha, valor } ou undefined.
function entradaI18n(arquivo, chave) {
  const fs = require("fs");
  let texto;
  try {
    texto = fs.readFileSync(arquivo, "utf8");
  } catch (_) {
    return undefined;
  }
  const alvo = JSON.stringify(chave);
  const linhas = texto.split("\n");
  for (let i = 0; i < linhas.length; i++) {
    const l = linhas[i];
    const t = l.trimStart();
    if (t.startsWith(alvo + ":") || t.startsWith(alvo + " :")) {
      let valor = "";
      try {
        valor = JSON.parse("{" + l.trim().replace(/,$/, "") + "}")[chave];
      } catch (_) {}
      return { linha: i, col: l.indexOf(alvo), valor: typeof valor === "string" ? valor : "" };
    }
  }
  return undefined;
}

const i18nDefinition = {
  async provideDefinition(document, position) {
    const alvo = chaveI18nEm(document, position);
    if (!alvo) return undefined;
    const out = [];
    for (const arq of await catalogosI18n(document)) {
      const e = entradaI18n(arq, alvo.chave);
      if (e) out.push(new vscode.Location(vscode.Uri.file(arq), new vscode.Position(e.linha, e.col)));
    }
    return out;
  },
};

const i18nHover = {
  async provideHover(document, position) {
    const alvo = chaveI18nEm(document, position);
    if (!alvo) return undefined;
    const path = require("path");
    const md = new vscode.MarkdownString();
    let achou = false;
    for (const arq of await catalogosI18n(document)) {
      const e = entradaI18n(arq, alvo.chave);
      if (!e) continue;
      achou = true;
      md.appendMarkdown(`**${path.basename(arq, ".json")}** — ${e.valor.replace(/\n/g, " ⏎ ")}\n\n`);
    }
    if (!achou) md.appendMarkdown(`⚠️ chave \`${alvo.chave}\` não existe em nenhum catálogo`);
    return new vscode.Hover(md, alvo.range);
  },
};

function activate(context) {
  const selector = [{ language: "glacier-view" }];

  extensionPath = context.extensionPath;
  const definitionProvider = {
    provideDefinition: resolveEverything,
  };

  const watcher = vscode.workspace.createFileSystemWatcher("**/*.{gv,xml,rs,lua,luau,gss}");
  watcher.onDidCreate(invalidateWorkspaceIndex);
  watcher.onDidDelete(invalidateWorkspaceIndex);
  watcher.onDidChange(invalidateWorkspaceIndex);

  const props = vscode.languages.createDiagnosticCollection("glacier-view-props");
  const revalida = (doc) => refreshDiagnostics(adaptDocument(doc), props).catch(() => {});
  vscode.workspace.textDocuments.forEach(revalida);

  try {
    context.subscriptions.push(vscode.commands.registerCommand("type", typeQuote));
  } catch (_) {
    // Outra extensão (o Vim, por exemplo) já é dona do `type`: sem a aspa
    // inteligente, o resto da extensão continua igual.
  }

  context.subscriptions.push(
    ...gvPreview.register(),
    vscode.languages.registerDefinitionProvider(selector, definitionProvider),
    vscode.languages.registerHoverProvider(selector, { provideHover }),
    vscode.languages.registerDefinitionProvider(selector, i18nDefinition),
    vscode.languages.registerHoverProvider(selector, i18nHover),
    vscode.languages.registerDocumentLinkProvider(selector, {
      provideDocumentLinks: (document) => provideDocumentLinks(adaptDocument(document)),
    }),
    vscode.languages.registerCompletionItemProvider(selector, completaTipos, "@", "."),
    props,
    vscode.workspace.onDidOpenTextDocument(revalida),
    vscode.workspace.onDidChangeTextDocument((e) => revalida(e.document)),
    vscode.workspace.onDidCloseTextDocument((doc) => props.delete(doc.uri)),
    watcher,
    vscode.workspace.onDidChangeWorkspaceFolders(invalidateWorkspaceIndex)
  );
}

function deactivate() {}

module.exports = { activate, deactivate };
