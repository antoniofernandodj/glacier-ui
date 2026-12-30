# glacier-ui

**Glacier** é um motor de UI declarativa para Rust: você descreve a interface em
**`.gv`** (blocos, sem tag de fechamento) e o motor a renderiza com [`iced`](https://iced.rs). O comportamento pode
morar em **Rust** (o trait `Component`) ou **dentro do próprio template**, num
bloco `script` em **[Luau](https://luau.org)** interpretado em tempo de execução
— com **hot-reload**, **data binding**, **componentes**, **navegação**,
**formulários reativos**, **stylesheets `.gss`** (CSS-like), **rede assíncrona**
(`fetch`/SSE/WebSocket), **toasts** e **diálogos**.

```gv
// examples/contador/contador.gv
container(padding = 20, align_x = Center, align_y = Center, width = fill, height = fill, background = #2E3440) {
  column(spacing = 20, align_x = Center) {
    text(content = "Valor do Contador: {contador}", size = 28, bold = true, color = #ECEFF4)
    row(spacing = 15, align_y = Center) {
      button("Diminuir", on_click = decrementar(), background = #BF616A, padding = "10 20")
      button("Aumentar", on_click = incrementar(), background = #A3BE8C, padding = "10 20")
    }
  }
}
```

Duas formas de dar comportamento a essa tela — escolha por caso de uso:

```rust
// 1) Em Rust: um Component tipado, com estado próprio.
impl Component for Contador {
    fn name(&self) -> &str { "contador" }
    fn template(&self) -> Template { Template::File("examples/contador/contador.gv".into()) }
    fn init(&mut self, ctx: &mut Context) { ctx.set("contador", self.valor.to_string()); }
    fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
        match action {
            "incrementar" => self.valor += 1,
            "decrementar" => self.valor -= 1,
            _ => return,
        }
        ctx.set("contador", self.valor.to_string());
    }
}
```

```lua
-- 2) No próprio template, num `script` Luau (sem recompilar):
function init()        ctx.contador = ctx.contador or 0 end
function incrementar() ctx.contador = ctx.contador + 1 end
function decrementar() ctx.contador = ctx.contador - 1 end
```

---

## Sumário

- [glacier-ui](#glacier-ui)
  - [Sumário](#sumário)
  - [Por que Glacier](#por-que-glacier)
  - [Instalação](#instalação)
    - [Começando do zero: `glacier new`](#começando-do-zero-glacier-new)
    - [Como dependência](#como-dependência)
    - [No navegador (WebAssembly)](#no-navegador-webassembly)
  - [Conceitos e arquitetura](#conceitos-e-arquitetura)
  - [Início rápido](#início-rápido)
    - [Ligando ao `iced`: `GlacierApp::bootstrap`](#ligando-ao-iced-glacierappbootstrap)
  - [Referência de tags](#referência-de-tags)
    - [Layout](#layout)
    - [Conteúdo e controles](#conteúdo-e-controles)
    - [Estruturais (composição, fluxo, recursos)](#estruturais-composição-fluxo-recursos)
  - [Cabeçalho: `screen`, `component` e `resources`](#cabeçalho-screen-component-e-resources)
    - [`props`: o contrato do componente](#props-o-contrato-do-componente)
    - [`spread`: o objeto inteiro de uma vez](#spread-o-objeto-inteiro-de-uma-vez)
  - [Atributos de layout e estilo](#atributos-de-layout-e-estilo)
  - [Data binding](#data-binding)
  - [Controle de fluxo](#controle-de-fluxo)
    - [Expressões](#expressões)
    - [Laço](#laço)
    - [Formas antigas](#formas-antigas)
  - [Inputs de texto](#inputs-de-texto)
  - [Formulários (Reactive Forms)](#formulários-reactive-forms)
  - [Navegação entre telas](#navegação-entre-telas)
    - [O `script` do app](#o-script-do-app)
  - [Componentes e composição](#componentes-e-composição)
  - [ViewModel](#viewmodel-estado-derivados-validação-e-comandos-por-instância)
  - [Comportamento em `script` Luau](#comportamento-em-script-luau)
    - [`fetch`: rede async via corrotina](#fetch-rede-async-via-corrotina)
    - [`require`: módulos Luau](#require-módulos-luau)
    - [Timers: `after` e `every`](#timers-after-e-every)
    - [`storage`: persistência local](#storage-persistência-local)
    - [`viewport`, `toast`, `confirm`, `navigate`](#viewport-toast-confirm-navigate)
    - [Erros visíveis: `on_error`](#erros-visíveis-on_error)
    - [Streams: SSE e WebSocket](#streams-sse-e-websocket)
  - [Internacionalização e acessibilidade](#internacionalização-e-acessibilidade)
  - [Estilos `.gss`](#estilos-gss)
    - [Pseudo-estados: `:hover` / `:focus` / `:active` / `:disabled`](#pseudo-estados-hover--focus--active--disabled)
    - [Aninhamento, `@theme` e modo estrito (0.169)](#aninhamento-theme-e-modo-estrito-0169)
  - [Responsivo: a tela se reorganiza](#responsivo-a-tela-se-reorganiza)
    - [Rearranjo no `.gss`](#rearranjo-no-gss)
    - [Faixas com nome: `@breakpoints`](#faixas-com-nome-breakpoints)
    - [Estrutura no `.gv`: `@media`](#estrutura-no-gv-media)
    - [Plataforma e área segura](#plataforma-e-área-segura)
  - [`link(rel = "…")` e temas](#link-rel-e-temas)
  - [Toasts e diálogos (em Rust)](#toasts-e-diálogos-em-rust)
  - [Drag-and-drop: listas reordenáveis](#drag-and-drop-listas-reordenáveis)
  - [Ações built-in](#ações-built-in)
  - [Hot-reload](#hot-reload)
  - [Prévia (`glacier preview`)](#prévia-glacier-preview)
  - [Rede e async em Rust](#rede-e-async-em-rust)
  - [Referência da API](#referência-da-api)
    - [`GlacierUI`](#glacierui)
    - [`EngineMessage`](#enginemessage)
    - [Tipos de apoio (re-exportados na raiz do crate)](#tipos-de-apoio-re-exportados-na-raiz-do-crate)
    - [Globais da camada Luau](#globais-da-camada-luau)
  - [Exemplos](#exemplos)
  - [Publicação no crates.io](#publicação-no-cratesio)
  - [Licença](#licença)

---

## Por que Glacier

- **Declarativo de verdade** — a UI é um arquivo `.gv`, não uma árvore de chamadas Rust.
- **Comportamento onde couber melhor** — em Rust (tipado, com estado forte) ou em Luau dentro do `script` (interpretado, sem recompilar).
- **Hot-reload** — edite o `.gv`, os estilos `.gss`, os dados JSON, o tema ou a lógica Luau com a app rodando e veja a mudança na hora; só a lógica em Rust exige recompilar.
- **Data binding por placeholders** — `{chave}` em qualquer atributo, resolvido contra um contexto de estado compartilhado.
- **Componentes** — encapsulam UI + comportamento + estado num único tipo Rust, compostos por `import`, referência por nome ou `children()`.
- **Assíncrono sem travar a UI** — `fetch` (HTTP), `sse`/`websocket` (streams) na camada Luau; `ctx.perform` e `Component::subscription` na camada Rust.
- **Estilos reutilizáveis** — classes `.gss` (CSS-like) globais ou com escopo por componente, com a precedência do CSS e pseudo-estados (`:hover`/`:focus`/`:active`/`:disabled`).
- **Responsivo** — `direction` e `columns` rearranjam a mesma árvore pelo `.gss`, `@breakpoints` nomeia as faixas uma vez, e `if @media.is("mobile")` troca a estrutura quando ela é outra de verdade. Ver [Responsivo](#responsivo-a-tela-se-reorganiza).
- **Renderiza com `iced`** — widgets nativos, multiplataforma, tema configurável.

---

## Instalação

### Começando do zero: `glacier new`

Um projeto glacier tem um `Cargo.toml`, um `src/main.rs`, um `.gv` com
cabeçalho, um `.gss`, um `.luaurc` e uma árvore de scripts Luau. Montar isso à
mão, lendo este README arquivo por arquivo, é a parte mais chata de começar — a
CLI faz um questionário e entrega tudo já ligado e rodando:

```bash
cargo install glacier-cli
glacier new
```

```
? Nome do projeto (meu-app) painel
? Qual preset?
  ↑/↓ move · Enter escolhe · Esc cancela
❯ App completo
  Mínimo
  Multi-janela + bandeja
  Componente em Rust
  Catálogo de widgets
  Painel de dados
  Formulário validado
  Lista editável (model/view)
    Janela sem decoração com titlebar própria, tema + .gss, componentes, …
```

O questionário é navegável pelas setas (a descrição é a do item destacado);
sem um `stty` no sistema, cai num menu numerado.

Ele mostra um resumo e **só então** escreve: até a confirmação, nada foi criado.
`glacier install-extensions` instala só as extensões de VS Code (sem precisar de
Node — o `.vsix` é empacotado na hora). Ver
[`crates/glacier-cli`](crates/glacier-cli).

Para aprender a lib sem sair do terminal (e para o agente de código do seu app),
`glacier docs` traz a referência embutida: `glacier docs button`,
`glacier docs buscar padding`. O `AGENTS.md` de um projeto novo aponta para ela.

### Como dependência

O motor é um crate só, **`glacier-ui`**.

```bash
cargo add glacier-ui
```

As dependências vêm junto: `iced 0.14`, `roxmltree`, `image`, `serde_json`,
`regex`, `mlua` (com **Luau** vendorizado — compilado do fonte, sem precisar de
Lua/Luau no sistema), `hyper` + `rustls` para `fetch`, e `tokio-tungstenite` para
WebSocket. O `iced` é re-exportado em `glacier_ui::iced`, então a sua `main`
pode nem listar `iced` como dependência direta. Requer Rust **edition 2024**
(≥ 1.85).

**Features opcionais** (todas desligadas por padrão):

| Feature | O que liga | Custo |
|---|---|---|
| `audio` | o `audio` (MP3/WAV/OGG/FLAC pelo `rodio`) — [`docs/AUDIO.md`](docs/AUDIO.md) | `libasound2-dev` para compilar no Linux |
| `video` | o `video`, com som, legenda e faixas, pela libmpv — [`docs/VIDEO.md`](docs/VIDEO.md) | nada para compilar; a libmpv na máquina de quem roda |
| `a11y` | a árvore de acessibilidade no AT-SPI (Orca & cia.), só Linux — [`docs/ACESSIBILIDADE.md`](docs/ACESSIBILIDADE.md) | o `accesskit_unix` |
| `tray` | ícone de bandeja | GTK/`libappindicator` no Linux |
| `system_fonts` | lista as fontes instaladas no SO em `__fonts` | `fontdb` |
| `web_gpu` | WebGPU/WebGL2 no build para o navegador | — |

Os exemplos do repositório (`examples/`) não são compilados por padrão: são 31,
cada um linka o motor inteiro, e juntos passavam de 15 GiB em `target/`. Para
rodar um deles, comente o `autoexamples = false` do `Cargo.toml` da raiz:

```bash
cargo run --example contador
```

Cada exemplo mora em `examples/nome/`, com o `main.rs` dele declarado no
`Cargo.toml` pelo mesmo nome:

```bash
WGPU_BACKEND=gl cargo run --example contador
```

Os que não dependem de Rust do app (os `*_luau` e as telas estáticas) também
abrem pelo `gv_run`: `cargo run --example gv_run -- examples/onda9_luau/app.gv`.

---

### No navegador (WebAssembly)

O mesmo app (`GlacierDaemon`, `Component`s Rust, `.gv` e `.gss`) compila para
`wasm32-unknown-unknown` e roda num `canvas`. Os assets entram no binário por
`embed_assets!`, e a camada `script` Luau não existe no navegador. O exemplo
completo está em `examples/web_contador`:

```sh
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.128   # mesma versão do Cargo.lock
make web-contador                         # http://localhost:8080
```

Pré-requisitos, limitações e diagnóstico em [`docs/WEB.md`](docs/WEB.md).

## Conceitos e arquitetura

| Peça | Papel |
|---|---|
| **Template `.gv`** | descreve a árvore de UI (layout, texto, botões, imagens, …). |
| **Contexto** | mapa `String -> String` com o estado; templates leem dele via `{chave}`. |
| **`GlacierUI`** | o motor: registra templates/componentes/estilos, avalia o contexto e renderiza para `iced`. |
| **`Component`** | tipo Rust que junta **UI** (template) + **comportamento** (reação a ações) + **estado** próprio. |
| **`script` Luau** | comportamento embutido no template, alternativa interpretada ao `Component`. |
| **`EngineMessage`** | mensagens que o `iced` entrega ao motor (cliques, inputs, navegação, reload, efeitos). |
| **Stylesheet `.gss`** | classes de estilo reutilizáveis (CSS-like), globais ou por componente. |

O fluxo de cada frame de estado:

```
.gv ──dessugara+parse──▶  AST  ──avalia (contexto + estilos + includes + if/for-each)──▶  AST resolvido  ──render──▶  widgets iced
                                                   ▲                                                            │
                                                   └────────── ação vira EngineMessage, roteada ao Component ◀──┘
```

A integração com o `iced` segue o padrão `application(init, update, view)`: o
`update` da app só repassa a mensagem para `motor.dispatch(...)`, e o `view`
chama `motor.render_current()`.

---

## Início rápido

Um app é uma casca fina em volta de um `GlacierUI`: registra os componentes,
repassa mensagens a `dispatch` e renderiza com `render_current`. Toda a lógica
vive nos componentes (Rust) ou nos `script` (Luau).

```rust
use glacier_ui::{GlacierUI, EngineMessage, Component, Context, Template};
use iced::{Element, Task, widget::text, Color};

struct Contador { valor: i32 }

impl Component for Contador {
    fn name(&self) -> &str { "contador" }
    fn template(&self) -> Template { Template::File("examples/contador/contador.gv".into()) }
    fn init(&mut self, ctx: &mut Context) { ctx.set("contador", self.valor.to_string()); }
    fn update(&mut self, action: &str, _value: Option<&str>, ctx: &mut Context) {
        match action {
            "incrementar" => self.valor += 1,
            "decrementar" => self.valor -= 1,
            _ => return,
        }
        ctx.set("contador", self.valor.to_string());
    }
}

struct App { motor: GlacierUI }

impl App {
    fn new() -> (Self, Task<EngineMessage>) {
        let mut motor = GlacierUI::new();
        motor.register(Box::new(Contador { valor: 0 })).unwrap();
        motor.set_initial_screen("contador");
        (Self { motor }, Task::none())
    }
    fn update(&mut self, msg: EngineMessage) -> Task<EngineMessage> { self.motor.dispatch(&msg) }
    fn view(&self) -> Element<'_, EngineMessage> {
        self.motor.render_current()
            .unwrap_or_else(|e| text(e).color(Color::from_rgb(1.0, 0.0, 0.0)).into())
    }
    fn subscription(&self) -> iced::Subscription<EngineMessage> {
        GlacierUI::reload_subscription(std::time::Duration::from_millis(500))
    }
}

fn main() -> iced::Result {
    iced::application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .title("Contador")
        .run()
}
```

Para um comportamento embutido no template, troque `register(Box::new(...))` por
`register_component("contador", "caminho/para/contador.gv")`: se o template tiver
um `script`, o motor liga a lógica **Luau** automaticamente (ver
[`examples/contador_macro`](examples/contador_macro)).

### Ligando ao `iced`: `GlacierApp::bootstrap`

Para não repetir `iced::application(App::init, App::update, App::view).subscription(...)`
na mão, implemente o trait `GlacierApp` e chame `App::bootstrap()` — ele pré-liga
os quatro métodos e devolve o builder do `iced` (ainda aceita `.title`, `.theme`,
`.window`, …):

```rust
use glacier_ui::{EngineMessage, GlacierUI, GlacierApp};
use iced::{Element, Subscription, Task};

struct App { motor: GlacierUI }

impl GlacierApp for App {
    type Message = EngineMessage;
    fn init() -> (Self, Task<EngineMessage>) { /* ... */ }
    fn update(&mut self, msg: EngineMessage) -> Task<EngineMessage> { self.motor.dispatch(&msg) }
    fn view(&self) -> Element<'_, EngineMessage> { /* ... */ }
    fn subscription(&self) -> Subscription<EngineMessage> {
        GlacierUI::reload_subscription(std::time::Duration::from_millis(500))
    }
}

fn main() -> iced::Result {
    App::bootstrap().title("Glacier - navegação via script Lua").run()
}
```

Veja [`examples/navegacao_luau`](examples/navegacao_luau).

---

## Referência de tags

Todas as tags e atributos se escrevem em `snake_case`, em minúsculas.

### Layout

| Tag | Aliases | Descrição |
|---|---|---|
| `container` | — | caixa única (1 filho lógico); base para cartões/painéis. |
| `safearea` | — | `container` cujo padding são os **insets reais do sistema** nos lados nomeados (`top`/`right`/`bottom`/`left`); zero fora do Android. Ver [Plataforma e área segura](#plataforma-e-área-segura). |
| `column` | — | empilha os filhos verticalmente. |
| `row` | — | dispõe os filhos horizontalmente. |
| `scrollable` | `scroll` | viewport rolável de 1 filho; `direction`: `vertical` (padrão), `horizontal`, `both`. `on_end = acao()` dispara perto do fim (`end_margin`, 600 px) enquanto `has_more` valer: é a rolagem infinita. |
| `rule` | `divider` | linha separadora; `direction`: `horizontal` (padrão) ou `vertical`. |

### Conteúdo e controles

| Tag | Aliases | Atributos próprios |
|---|---|---|
| `text` | — | `content`, `size`, `bold`, `color`, `text_align` |
| `button` | — | `text`, `on_click`, `navigate_to`, `navigate_back`, `color` |
| `textinput` | `input` | `placeholder`, `value`, `on_change`, `secure`/`password` (mascara), `readonly` (seleciona e copia, não edita — o valor que se mostra para copiar), `autofocus` (o campo de uma linha pega o foco **ao aparecer**, uma vez por instância, com o texto selecionado — para a edição no lugar), `form_control` (liga a um `FormControl`) |
| `textarea` | `texteditor`, `editor` | `placeholder`, `value`, `on_change` (editor multilinha) |
| `audio` | — | `src`, `name`, `controls`, `autoplay`, `loop`, `volume`, `on_ended`, `on_error` — player de áudio **local** (feature `audio`); ver [`docs/AUDIO.md`](docs/AUDIO.md) |
| `video` | — | `src`, `name`, `::state`, `::tracks`, `autoplay`, `start`, `loop`, `volume`, `muted`, `speed`, `subtitle`, `subtitle_lang`, `subtitles`, `subtitle_style`, `subtitle_encoding`, `subtitle_delay`, `subtitle_inset`, `subtitle_sidecar`, `audio_lang`, `fit`, `poster`, `max_render_height`, `network`, `on_ready`, `on_ended`, `on_error`, `on_tracks` — vídeo na janela, pela libmpv (feature `video`); ver [`docs/VIDEO.md`](docs/VIDEO.md) |
| `videoplayer` | — | o player pronto sobre o `video`: `title`, `features`, `shortcuts`, `hide_after` e os atributos do `video`; slots `top`, `start`, `end`, `controls` — [`docs/VIDEO.md`](docs/VIDEO.md) |
| `seekbar` | — | uma barra de posição: `position`, `duration`, `buffered`, `on_seek` (ao soltar), `live`, `::hover`; as partes são os filhos com `slot = track/buffered/played/thumb/tip` |
| `idlearea` | — | `::idle` depois de `after` ms sem movimento, e esconde o ponteiro; `hold`, `hide_cursor`, `on_idle`, `on_active` |
| `flash` | — | mostra os filhos por `duration` ms quando o `value` muda |
| `filedrop` | — | recebe um arquivo arrastado de fora do app: `accepts`, `on_drop` (o caminho), `::over`; vale a janela inteira (no Linux, só X11) |
| `subtitlestyle` | — | o painel de estilo da legenda, com amostra: `::value` (o registro), `on_change`, `sample`, `fonts` — [`docs/VIDEO.md`](docs/VIDEO.md#legendas) |
| `subtitlesample` | — | só a amostra: o texto e `:subtitle_style` |
| `prose` | — | blocos de leitura (`p`, `h1`–`h6`, `blockquote`, `ul`/`ol`, `figure`, `pre`) com estilo inline (`b`, `i`, `code`, `u`, `s`, `span`, `a`); `syntax`+`content` lê o texto de uma chave — [`docs/TEXTO.md`](docs/TEXTO.md) |
| `markdown` | `markdown`, `md` | CommonMark (tabelas, imagens locais), `content`, `size` — [`docs/TEXTO.md`](docs/TEXTO.md) |
| `form` | — | `on_submit`, `name` — renderiza como `column` |
| `dropdownbutton` | — | o botão com menu: `label`, `on_click` (presente = *split button*, ação principal + "▾"; ausente = o botão inteiro abre o menu), `items` (chave com o JSON do `menu`), `variant` (`primary` · `flat`), `caret`, `button_class` (a classe do botão: com `color`/`gradient` ele se pinta como os `button`s do app); `menuitem`/`menuseparator` dentro somam-se ao JSON. Sobre o `menu` do motor, que com `on_click` desenha as duas metades com a mesma altura e só os cantos de fora redondos. Builtin, fase gpui-kit |
| `inputgroup` | — | o campo com acessórios numa moldura só: `prefix`/`suffix` (texto) ou os slots nomeados `prefix`/`suffix` (ícone); `action`/`on_action` desenham o botão **colado** no fim (altura do campo, cantos redondos só por fora); tira a borda do `textinput`/`maskedinput`/`comboedit` de dentro. Builtin, fase gpui-kit |
| `field` | — | a casca de um campo de formulário: `label`, `required` (só o `*`), `description` (ajuda), `error` (`@erro_<campo>`; no lugar da ajuda), `label_position` (`top` · `left`), `label_width`; o controle vai dentro, e `template(slot = aside)` põe algo ao lado do rótulo. Builtin, fase gpui-kit |
| `select` | `dropdown`, `picklist`, `combobox`, `seletor` | `options`/`items` (chave com array JSON), `value`, `on_change`/`on_select`, `placeholder`, `label_field` (padrão `label`), `value_field` (padrão `value`) |
| `image` | — | `source`/`src`, `clip="Circle"` (corte circular) |
| `svg` | `icon` | `source`/`src`, `color` (tinge o ícone vetorial) |
| `checkbox` | `check` | `label`, `checked`/`value` (chave de contexto), `on_toggle`/`on_change` (cicla `false → mixed → true`, como o `Qt::CheckState`) |
| `toggle` | `toggler`, `switch` | `label`, `checked`/`value`, `on_toggle`/`on_change` — a bolinha desliza animada (200ms) |
| `progressbar` | `progress` | `value` (chave de contexto numérica), `min`/`max` (padrão `0`/`100`), `vertical`, `show_value` (percentual centralizado), `color` (preenchimento; o `background` genérico é o trilho) |
| `spinner` | `busyindicator` | indicador **indeterminado** (`QProgressBar` com `setRange(0,0)`); `color` (padrão: `primary` do tema); `width`/`height` define o diâmetro (padrão 24px). Gira sozinho — nenhum estado no contexto |
| `reveal` | `collapse` | abre e fecha o conteúdo **animando a altura** (o que transborda é recortado): `open` (valor, não chave: `true`/`false` ou um `{var}`), `duration` em ms (padrão `180`; `0` desliga), `axis="x"` (anima a **largura** em vez da altura — é o que a gaveta do `drawer` usa). O filho fica na árvore fechado ou aberto — é o que o `accordion`/`toolbox` usa por dentro |
| `dateedit` · `timeedit` · `datetimeedit` | `datepicker`, `timepicker` | edição por **seções** (`QDateTimeEdit`): `value` (chave), `on_change` (vazio = o widget grava sozinho), `seconds`, `format="br"` (só a exibição — a chave é sempre ISO), `calendarPopup="true"` (põe um botão 📅 que abre a grade do `calendar` **ancorada ao campo**, com `today`/`min`/`max` repassados a ela). A tag decide quais seções aparecem |
| `calendar` · `monthyearpicker` · `daterangepicker` | — | a **grade** (`QCalendarWidget`): `value` (chave; `start`/`end` no intervalo), `on_change`, `today` (realce — **prop, não relógio**: `date.today()`), `min`/`max`, `mode` (`day`/`month`/`year`, a escada de drill-up), `first_day="monday"`, `months="2"`, `month` (chave que dirige o mês visível), `month_names`/`day_names`. A tag decide o que um clique grava |
| `maskedinput` | — | `QLineEdit` com `set_input_mask`: guarda **cru** na chave e exibe mascarado. `value`, `mask` (gramática `#` dígito · `A` letra · `*` alfanumérico + literais, ou um preset: `cpf`, `cnpj`, `telefone`, `cep`, `placa`, `date`), `on_change` (recebe o **cru**), `placeholder` (default: a máscara com `_`) |
| `pagination` | — | `« ‹ 1 … 4 [5] 6 … 20 › »`: `value` (chave com a página, base 1), `total`, `window` (quantos números, default `5`), `ends="false"` (esconde `«`/`»`), `on_change`. Um total de 0 ou 1 esconde o widget |
| `popover` · `popup` | — | um painel que **flutua sobre a tela**: `value` (chave do aberto/fechado), `placement` (`bottom` default · `top` · `left` · `right`), `align` (`start` · `center` · `end`), `offset`, `panel_width` (um número ou `anchor`), `dismiss="false"`, `trigger="none"`, `on_close`. O filho marcado `slot="anchor"` é o **gatilho** (fica no fluxo); o resto é o painel. `popup` é a mesma primitiva **sem âncora**, centrada na janela. Abre no clique do gatilho, fecha no clique fora e no Esc — sem uma linha de app |
| `autocomplete` | `completer` | o campo que **filtra enquanto se digita** (`QCompleter`): `value` (chave com o texto), `items` (chave com o array de candidatos — strings ou `{id,label}`), `placeholder`, `min_chars` (default `1`; `0` abre ao focar), `max_items` (default `8`), `filter="false"` (quem filtra é o app), `on_change`, `on_select` (recebe o `id`). Recorta sem acento e sem caixa; ▲▼ navegam, Enter aceita, Esc desiste |
| `grid` | — | a grade com **colunas medidas** (`QGridLayout`): `columns` — um número (`"3"`, três colunas medidas) ou uma trilha por palavra (`"140 fill 80"`) —, `spacing` (vão horizontal) e `row_spacing` (vertical; sem ele, o `spacing`). A largura de uma coluna é o **máximo das células dela** |
| `flow` | `wrap` | a fileira que **quebra linha** quando não cabe: `spacing`, `row_spacing`, `align_y`. É o que um campo de tags/chips pede. Numa grade longa, `virtualize` (altura do item) e `item_width` montam só os itens visíveis. Exemplo: `examples/grade_virtual` |
| `tableview` · `tableheader` | — | a tabela (`QTableView`/`QHeaderView`): `items` (chave com o array), `columns` (chave com `{key,label,width,align}` — ou uma spec de trilhas), `value` (linha escolhida), `mode="multi"`, `sort` (chave com `"coluna asc"`), `widths` (chave; a presença dela põe as **alças de arrasto**), `height` (a janela de rolagem), `on_select`, `on_sort`. Cabeçalho e corpo são a **mesma grade**, e a ordenação é numérica quando os dois lados são número. As colunas também podem ser filhas `tablecolumn(key, label, width, align)` com **corpo** — o modelo da célula, avaliado por linha com `@var.campo` (`var`, default `row`) —, e `header_class`/`row_class` estilizam a faixa do cabeçalho e cada linha (fundo, `:hover`, `padding`, fio); com `height`, o cabeçalho fica preso no topo. `sort_key` numa coluna ordena por outro campo, e os filhos que não são coluna aparecem quando não há linhas. Exemplo: `examples/tabela_colunas` |
| `treeview` | — | a árvore (`QTreeView`): `items` (array JSON aninhado com `{id,label,items}`), `value` (o nó escolhido — o **caminho** dele), `open` (o **conjunto** de caminhos abertos, `"raiz,raiz/src"`), `indent`, `on_select` |
| `columnview` | `miller` | a navegação Miller do Finder: `items` (a mesma árvore), `value`, `column_width`, `on_select` |
| `dial` | `knob` | o knob rotativo (`QDial`): `value` (chave), `min`/`max`/`step`, `size`, `notches`, `color`, `show_value`, `decimals`, `on_change`/`on_release`. Arrasta, clica no arco ou rola a roda |
| `gauge` | — | o medidor de arco: `value` (chave **ou** número), `min`/`max`, `size`/`thickness`, `start`/`sweep` (graus), `bands` (faixas coloridas: chave ou JSON), `needle`, `show_value`, `decimals`, `unit`, `label`. Apresentacional |
| `lcdnumber` | `lcd` | dígitos de sete segmentos (`QLCDNumber`): `value` (lido como **texto** — um `12:34` passa inteiro), `digits`, `size`, `color`, `decimals`, `pad`, `ghost` |
| `linechart` | `sparkline` | a linha: `items` (chave com `[1,2,3]` ou `[{label,value}]`), `min`/`max` (vazio = automático), `color`, `area`, `points`, `axes`, `grid`, `thickness`. `sparkline` é esta tag com `axes="false"` |
| `barchart` | — | barras: `items`, `min`/`max`, `color`, `colorful` (uma cor por categoria), `axes`, `grid`. A base é sempre o **zero** quando `min` não é declarado |
| `piechart` | `donut` | setores: `items`, `size`, `donut` (buraco como fração do raio), `percentages`, `colors`. `donut` é esta tag com o buraco já aberto |
| `rating` | — | a nota por estrelas: `value` (chave), `max` (default `5`), `filled`/`empty_icon` (glifos, default `★`/`☆`), `size`, `color`, `on_change`. Prévia no hover; clicar na estrela já marcada zera |
| `splitter` | `panegrid` | painéis com alça arrastável entre cada par (`QSplitter`): `sizes` (chave com trilhas, no formato do `columns` do `grid`), `direction`/`vertical`, `handle` (espessura), `min` (piso de um painel). É a alça de coluna do `tableheader` aplicada a um container |
| `swipeview` | — | páginas trocadas arrastando (`QML SwipeView`): `value` (chave com o índice, base **0**), `threshold` (pixels para virar), `on_change`. Cada filho é uma página; o conteúdo segue o dedo e satura nas pontas |
| `rangeslider` | — | faixa com **dois** cursores: `start`/`end` (duas chaves), `min`/`max`/`step`, `size` (comprimento da barra), `color`, `on_change`, `on_release`. As pontas não se cruzam |
| `tumbler` | — | a roleta de valores (`QML Tumbler`): `value` (chave com o **texto** escolhido), `items`, `visible` (ímpar), `row` (altura do item), `size`, `on_change`. Arrasta e rola; vira dentro de si |
| `delaybutton` | — | o botão que só dispara depois de segurado: `text`, `on_press`, `delay` (ms), `size`, `color`. Soltar antes do fim desiste |
| `rubberband` | — | retângulo de seleção arrastado sobre uma área: `items` (alvos `[{id,x,y,w,h}]`), `selection` (chave que recebe o conjunto nomeado), `on_select` (recebe `"x,y,w,h"`), `color`. Desenha os alvos que conhece |
| `pageindicator` | — | os pontinhos de página: `value` (chave, base **0**), `total`, `on_change`. É `pagination` com pontos, e lê a mesma chave de um `swipeview` |
| `shortcut` | `action` | atalho global de teclado, **declarado no layout** (não desenha nada): `key` (`"ctrl+s"`, `"f5"`; a ordem dos modificadores não importa) e `on_press`. Vale enquanto a tela estiver montada |
| `otpinput` | — | o código de uso único em caixinhas: `value` (chave), `length` (6), `mode` (`digits` · `alnum`, que grava maiúscula), `secure`, `size` (largura da caixa), `spacing`, `on_change` (vazio = grava sozinho), `on_complete` (recebe o código quando a última caixa enche). Digitar acrescenta, Backspace apaga, Ctrl+V cola o código inteiro; entra na ordem de Tab. Fase gpui-kit |
| `surface` | — | a grade de **células** com arrasto e seleção por laço: `items` (na ordem dos filhos: `key`, `column`, `row`, `width`, `height`, `selected`, `movable`, `handle`), `columns`, `cell_width`, `cell_height`, `on_move`, `on_select`, `color`. Ver [`docs/PRIMITIVAS.md`](docs/PRIMITIVAS.md#surface-a-grade-de-células) |
| `draggable` | — | leva um dado até um `dropzone`: `kind`, `data`, `label` |
| `dropzone` | — | recebe o dado de um `draggable`: `accepts` (tipos), `on_drop` (a carga é o último argumento), `color` |
| `shortcutinput` | `keysequenceedit` | o campo que captura uma combinação (`QKeySequenceEdit`): `value` (chave), `placeholder`, `on_change`. Clique e tecle; Esc desiste, Backspace limpa |
| `sizegrip` | — | o canto que redimensiona a janela (`QSizeGrip`), para apps com titlebar própria: `corner` (default `se`, sudeste), `size`. Builtin |
| `alert` | — | o aviso que **fica** na tela (o `toast()` passa, o `dialog` interrompe): `title` (o texto sem nome — `alert("Salvo")`), `description`, `variant` (`info` · `success` · `warning` · `error`), `icon` (`none` tira), `on_close` (ação da tela no "×"; sem ela, sem "×"). O que vai dentro entra sob a descrição (`slot`). Builtin, fase gpui-kit |
| `kbd` | — | a tecla desenhada, como uma tampinha: `keys` (o texto sem nome — `kbd("Ctrl+K")`), `size`. Dentro de um `prose`, `kbd` segue sendo código inline. Builtin, fase gpui-kit |
| `descriptionlist` | — | pares rótulo → valor (a ficha de um item): `items` (chave com `[{label, value}]`), `layout` (`horizontal` · `vertical`), `label_width` (default `140`), `spacing`, `size`. Valor vazio vira `—`. Builtin, fase gpui-kit |
| `command` | — | a **paleta de comandos**: `items` (chave com `[{id, label, hint?, shortcut?, keywords?}]`), `value` (chave da busca — o widget grava sozinho), `filter` (o valor dela: `filter = @busca`), `on_select` (ação da tela, recebe o `id`), `placeholder`, `max_height`. Filtra por palavras, sem caixa (`matches=`); `shortcut` sai num `kbd`. Builtin, fase gpui-kit |

### Estruturais (composição, fluxo, recursos)

| Tag | Aliases | Descrição |
|---|---|---|
| `import` | — | declara um componente carregado de um arquivo: `name`/`as`, `from`/`de`/`src`. |
| `include` | — | inclui outro template: `src`; demais atributos viram props. |
| `NomeDoComponente(...)` | — | qualquer tag desconhecida referencia um componente por nome; atributos viram props. |
| `foreach` | `for` | repete os filhos por item: `items`, `var`. |
| `else` | — | renderiza quando o `if` imediatamente anterior foi falso. |
| `template` | — | agrupa nós para um slot nomeado (`template(slot = footer) { … }`). Como condição/laço está depreciado: use o bloco `if`/`each` (ver "Controle de fluxo"). |
| `screen` | — | cabeçalho da tela: metadados da janela (`title`, `size`, `min_size`, `resizable`) com os recursos e o layout dentro. Ver "Cabeçalho". |
| `props` / `prop` | — | contrato de props de um `component`. Ver "Cabeçalho". |
| `component` | `Component` | mesma casca do `screen` para um `.gv` que é **pedaço** de tela (importado por outro), sem os atributos de janela. |
| `resources` | — | dentro do `screen`/`component`, agrupa o que não desenha: `style`, `script`, `link`, `import` e `component(name = "…")`. |
| `component(name = "…")` | — | **dentro do `resources`**, declara um componente na própria tela, sem arquivo: `props` + layout, a mesma casca de um `.gv`. Ver "Cabeçalho". |
| `link` | — | carrega um recurso: stylesheet, componente, dados ou tema. |
| `style` | — | classes `.gss` inline (global por padrão ou `scoped="true"`), ou externa com `href`. |
| `script` | — | comportamento Luau embutido (inline ou `src="arquivo.luau"`). |

---

## Cabeçalho: `screen`, `component` e `resources`

Um template pode declarar, no próprio arquivo, **o que a janela é** — e separar
o que não desenha do que desenha:

```gv
screen(title = "Detalhe do serviço", size = [960, 700], min_size = [640, 480]) {
  resources {
    style(scoped = true) {
            .card { padding: 18; background: #161B22; }
        }
    script(src = "detalhe.luau")
  }
  container(class = card) {
    text(content = @servico)
  }
}
```

Dentro do `screen`, o `resources` guarda o que a tela **precisa** (estilo,
script, `link`, `import`) e o resto é o layout. Sem ele, um `style` fica
lado a lado com os widgets, no mesmo nível de indentação de algo que aparece na
tela — que é justamente o que este cabeçalho existe para evitar.

O `resources` é **opcional**: num arquivo com uma ou duas declarações, elas
podem ficar soltas dentro do `screen` mesmo, que o efeito é o mesmo.

```gv
screen(title = Sobre, size = [480, 320]) {
  style(scoped = true) { … }
  column("…")
}
```

| Atributo | Aliases | O que faz |
|---|---|---|
| `title` | — | título da barra da janela |
| `size` | — | tamanho inicial: `"960 700"`, `"960x700"` ou `"960, 700"` |
| `min_size` | `min_size`, `min_size` | tamanho mínimo |
| `resizable` | — | `"false"` trava o redimensionamento |

`size` usa um par de números (como o `padding`) em vez de `width`/`height`
separados porque esses dois nomes já querem dizer outra coisa no vocabulário de
layout (`fill`, `shrink`, `fill 2`).

As regras:

- **O cabeçalho é obrigatório num arquivo** (desde a 0.61). Todo `.gv` começa com
  `screen` (uma janela) ou `component` (o resto), e ele envolve o arquivo
  inteiro — `resources`, `props` e o layout vão dentro. Um arquivo sem
  cabeçalho não carrega, e o erro ensina a forma. A exceção é markup **inline**
  (`Template::Inline`, o que os builtins da própria lib usam): ali não há arquivo
  nem janela a que um cabeçalho se aplique, e ele segue sendo um fragmento — a
  regra distingue pela origem, não pelo conteúdo.
- **O template ganha do builder.** `GlacierDaemon::title()`/`main_size()` passam
  a ser o valor de quando o `.gv` não diz nada. Um campo não declarado não
  opina: só o que está escrito no arquivo sobrepõe.
- **O título acompanha a navegação.** Ir para uma tela que declara `title` troca
  o título da janela; ir para uma que não declara devolve o título base.
- **O tamanho é de quem abre a janela.** Navegar nunca redimensiona, e salvar o
  arquivo (hot-reload) só redimensiona quando o número mudou no `screen` — do
  contrário cada `Ctrl+S` desfaria o arrasto que você acabou de dar no canto da
  janela.
- **A geometria lembrada ganha do `size`.** Num app com
  `remember_window_geometry`, o tamanho declarado é o de *primeira* abertura: o
  tamanho em que o usuário deixou a janela vence, senão abrir o app desfaria o
  redimensionamento dele todo boot. O `min_size` do template continua valendo
  como piso dessa geometria.
- **Janela-filha herda do arquivo.** `open_window({ file = "detalhe.gv" })` usa o
  título e o tamanho declarados lá dentro, sem repeti-los na chamada — que
  continua podendo sobrepor os dois quando sabe algo que o arquivo não sabe
  (`title = "Editando nginx"`).
- **Componente importado usa `component`.** Um `.gv` trazido por `import` é
  um pedaço de tela, não uma janela; `title`/`size` ali não teriam a quem se
  aplicar, e o `component` os recusa em vez de ignorá-los.

### `component`: a mesma casca para quem não é janela

Nem todo `.gv` é uma tela. Um arquivo importado por outro (`import`) é um
pedaço de tela — um card, um item de menu, um badge — e ali `title`/`size` não
teriam a quem se aplicar. Para esses, a raiz é `component`:

```gv
component {
  resources {
    style {
            .stat_card { background: #161B22; padding: 16 22; }
        }
  }
  column(class = stat_card) {
    text(class = stat_num, content = @value)
  }
}
```

É o mesmo agrupamento do `screen`, com uma diferença deliberada: **o
`component` não leva atributo nenhum**. Escrever `title=` nele é erro de
parse, com a explicação junto (`title/size descrevem uma JANELA, e um
component não é uma`) — em vez de aceitar em silêncio um atributo que nunca
teria efeito. As props de um componente continuam vindo de quem o usa
(`MeuCard(prop = "…")`), não do arquivo.

E, porque o cabeçalho é a parte do template que **não desenha nada**, um engano
nele não teria sintoma nenhum — a tela abriria igual, só que sem o que você
escreveu. Por isso ele erra alto, com linha, coluna e o trecho ofensor:

```
erro — views/detalhe.gv:1:9: atributo 'titel' desconhecido no screen
  |
1 | screen(titel = Detalhe, size = "960 700") {
  |        ^
  = dica: o cabeçalho aceita title, size, min-size e resizable (apelidos: titulo, tamanho, tamanho-minimo, redimensionavel)
```

São erros de parse (o template não carrega): arquivo sem cabeçalho; cabeçalho
que não envolve o arquivo inteiro (escrito como *irmão* do layout, ou aninhado
no meio dele); atributo desconhecido no `screen` ou no `resources`; qualquer
atributo no `component` de raiz (o declarado no `resources` aceita só o
`name`, e sem ele é erro); `size`/`min_size` que não seja um par de números;
`resizable` que não seja booleano; um widget dentro do `resources`; um
`resources`/`props` fora de um cabeçalho; um `props` num `screen` (uma
janela não tem quem lhe passe props); `prop` sem `name` ou repetido.

### `component(name = "…")`: declarar um componente na própria tela

A terceira forma de ter um componente. As outras duas trazem de um arquivo:

```gv
import(name = LinhaLog, from = "linha_log.gv")
link(rel = component, href = "linha_log.gv", as = LinhaLog)
```

Esta declara ali mesmo, dentro do `resources` — o componente **é** o que está
escrito entre as tags:

```gv
screen(title = Serviços, size = [900, 700]) {
  resources {
    component(name = LinhaLog) {
      props {
        prop(name = hora)
        prop(name = texto)
        prop(name = nivel, default = info)
      }
      row(spacing = 12, align_y = center) {
        text(content = @hora, color = #6C7086, size = 11)
        badge(badge_text = @nivel)
        text(content = @texto)
      }
    }
  }
  column {
    LinhaLog(each = @log as l, hora = @l.hora, texto = @l.texto, nivel = @l.nivel)
  }
}
```

**Por que ela existe:** a maior parte dos componentes de uma tela é pequena e só
serve àquela tela — a linha de um item, o cabeçalho de um cartão, um rótulo com
um `badge` do lado. Obrigar cada um a virar arquivo troca três linhas de
markup por um arquivo, um caminho relativo e um `import`, e espalha por seis
arquivos o que se lê melhor num. É a mesma razão de existir um `style` inline
ao lado do `link(rel = stylesheet)`: a forma curta para o que é local, o
arquivo para o que é compartilhado.

**A casca é a mesma, de propósito.** O que vai entre `component(name = X)` e
`component` é *byte a byte* o que iria num `.gv` próprio: `props` e depois
o layout. A única diferença é o `name` — no arquivo o nome vem do `import` que
o traz; aqui ele precisa ser dito. Promover uma declaração a arquivo (ou o
contrário) é recortar e colar, sem reescrever uma linha.

O que ele **não** tem:

- **`script` próprio.** Não há arquivo contra o qual resolver um
  `src`/`require` — a mesma limitação do markup inline dos builtins. Na prática
  é o comportamento desejado: as ações escritas dentro de um componente local
  caem no `update` da **tela que o declarou**, que é de quem elas são. O id do
  item viaja dentro da ação, como no `spinbox`: `on_click="detalhar:{s.id}"`.
- **Escopo.** O nome entra no mesmo espaço de nomes de tudo o mais
  (`import`, builtins, `register`), com a mesma regra: declara se o nome está
  livre **ou** se hoje ele guarda um builtin da lib. Um componente registrado
  pelo app vence a declaração local.

Componentes locais se compõem entre si e convivem com `import` no mesmo
`resources`. Ver [`examples/componentes_locais`](examples/componentes_locais),
que põe as duas formas lado a lado no mesmo arquivo.

### Dividir uma tela grande em arquivos

Um `component` importado serve também para fatiar uma tela que cresceu: o
arquivo grande fica com o cabeçalho e o roteador (`if @view == …` /
`if @tab == …`), e cada ramo vira um arquivo com a mesma casca. O componente é
instanciado **sem props** e lê o estado global como o resto da tela — foi assim
que um `shell.gv` de 904 linhas virou ~200 e um `service.gv` de 1860 virou
~330, sem mudar a árvore avaliada. As regras que valem conferir:

- **A condição vai na chamada, não na raiz do componente.** Um `if=` no nó raiz
  do `component` **não é aplicado** (o conteúdo aparece sempre, sem erro). Use
  o atributo no ponto de uso:

  ```
  ServiceLogsTab(if = @tab == "logs")
  ```

  Para o corpo de um `if @x == "y" { … }` com vários filhos, extraia o **corpo**:
  um `component` pode ter várias raízes.
- **O `href` do `import`/`link(rel = import)` é relativo ao arquivo que
  importa.** De dentro de `service/general.gv`, o vizinho é `"general_git.gv"`,
  não `"service/general_git.gv"`.
- **Os nomes importados e o `style` inline são globais** (só `scoped="true"`
  restringe o estilo): o arquivo extraído usa os componentes já importados sem
  reimportar, e o CSS pode ficar no arquivo-mãe.
- **O prefixo de dono das ações muda** (`Pai::acao` → `Filho::acao`). O dispatch
  só o trata como dono se for um componente registrado com script; senão a ação
  cai na tela atual — então é inócuo.
- **Prove a equivalência pela árvore avaliada.** `render().is_ok()` não pega
  conteúdo que sumiu ou apareceu na aba errada. Compare `{:#?}` de
  `GlacierUI::evaluated(..)` antes e depois, normalizando `node_id` (contador
  global) e o prefixo `Dono::`.

### `props`: o contrato do componente

Um `component` pode declarar as props que aceita, e a declaração passa a ser
verificada no ponto de **uso**:

```gv
component {
  props {
    prop(name = nome, type = string)
    prop(name = cor, default = #89B4FA)
    prop(name = ativo, type = bool, default = false)
  }
  text(content = @nome, color = @cor, if = @ativo)
}
```

- prop passada e não declarada é erro, citando as que existem;
- prop declarada **sem** `default` é obrigatória; com `default`, o valor entra
  quando quem chama omite;
- um `props` vazio é um contrato ("não aceito prop nenhuma"), não a ausência
  de um;
- **sem `props`, nada é checado** — declarar é opcional;
- `type = string | number | bool | list | object | action | component` (0.169)
  confere o valor: um literal do tipo errado no uso (`ativo = talvez`) é erro,
  mostrado na janela e no terminal; um valor do contexto do tipo errado avisa
  uma vez. Exemplo: [`examples/linguagem_props`](examples/linguagem_props).

A forma curta diz também os **campos**, e o `glacier check` confere cada `@s.campo`:

```gv
type Servico = { id: number, nome: string, situacao: "live" | "stopped" }

component {
  props {
    servicos: {Servico}
    compacto: bool = false
  }
  state { escolhido: Servico? = null }
  each @servicos as s (key = id) { text(@s.nome) }
}
```

`@s.nmoe` é acusado na linha dele, com "você quis dizer `nome`?". O tipo pode vir do Luau
(`type Servico from "models/servicos.luau"`). Ver "Tipos na tela" em
[`docs/LINGUAGEM.md`](docs/LINGUAGEM.md) e [`examples/tela_tipada`](examples/tela_tipada).

O motivo de isto ser uma feature e não um comentário no topo do arquivo: as props
entram como uma **camada** sobre o contexto de quem usa, e um lookup que falha na
camada cai para o contexto de baixo. Sem contrato, `Cartao(nomee = Alice)` não
renderiza vazio — renderiza o `nome` que existir no contexto global, e o typo
fica invisível até alguém reparar no valor errado na tela.

#### `spread`: o objeto inteiro de uma vez

Um card em lista costuma receber um atributo por campo, e **todos** são
mapeamentos identidade — o nome à esquerda igual ao campo à direita:

```gv
ServiceCard(each = @linhas as c, id = @c.id, nome = @c.nome, porta = @c.porta, cpu = @c.cpu, mem = @c.mem)
```

`spread` passa o item inteiro no lugar dessa parede:

```gv
ServiceCard(each = @linhas as c, spread = @c)
```

Cada campo do objeto cai na prop declarada de mesmo nome. **Dentro do componente
nada muda** — continua `{id}`, `{nome}`, `{porta}` —, e é isso que preserva o
contrato: não existe uma prop-objeto `card` cujo `{card.nmae}` renderizaria vazio
em silêncio. As regras:

- só as props que o `props` **declara** entram; campo sobrando no objeto é
  ignorado (o dado quase sempre carrega mais do que o componente usa);
- atributo escrito à mão **ganha** do spread — `spread="{c}" cor="#F00"` sobrepõe
  aquele campo;
- campo ausente cai no `default` do `prop`; sem default, é `MissingProp` —
  o contrato ganha alcance, pegando também a obrigatória que o **dado** não
  trouxe, não só a que o markup esqueceu;
- sem `props`, não há o que filtrar: todo campo do objeto entra na camada;
- valor **vazio** (a chave ainda não carregou) vale como "nenhum campo"; um
  escalar ou uma lista, aí sim, é erro;
- uma lista aninhada atravessa como JSON e volta a ser lista num `each` de
  dentro (`spread="{c}"` com `c.tags` → `text(:for-each = tags, var = t)`).


---

## Atributos de layout e estilo

Disponíveis em **qualquer** tag:

| Atributo | Aliases | Valores |
|---|---|---|
| `width` | `w` | `fill`, `shrink` ou número (px) |
| `height` | `h` | `fill`, `shrink` ou número (px) |
| `padding` | — | `"10"`, `"10 20"` (vert. horiz.) ou `"10 20 30 40"` (top right bottom left) |
| `align_x` | `align_x`, `align` | `start`, `center`, `end` |
| `align_y` | — | `start`, `center`, `end` |
| `spacing` | — | número (espaço entre filhos de `row`/`column`) |
| `background` | `bg` | cor hex |
| `gradient` | — | `"#a #b"` (cima→baixo) ou `"<ângulo> #a #b [#c …]"`; vence `background`; em `button` pinta o fundo do botão (hover/pressed derivam das paradas, `disabled` corta o alfa) |
| `border_radius` | — | número, ou um por canto: `"0 6 6 0"` (sup.-esq., sup.-dir., inf.-dir., inf.-esq.) ou `"6 0"` — também no `.gss` |
| `border_width` | — | número |
| `border_color` | — | cor hex |
| `class` | — | classes `.gss` separadas por espaço |
| `font` | `font_family` | `mono`/`monospace`/`code` ou `bold` — em `text`/`button` |
| `on_press` | — | ação no **pressionar** (envolve em `mouse_area`); viabiliza `onPress="window:drag"` |
| `on_double_click` | `ao_clicar_duplo` | ação no **duplo-clique** (ex.: `window:maximize` na barra de título) |
| `cursor` | `cursor_icon` | `pointer`, `text`, `grab`, `grabbing`, `move`, `crosshair`, `wait`, `not_allowed`, `resize-h/v/ne/nw`, … |
| `tooltip` | `title` | texto do balão ao pairar o mouse; interpola (`tooltip = "{dica}"`) |
| `tooltip_position` | — | `right` (default), `top`, `bottom`, `left`, `follow` (segue o cursor) |
| `tooltip_delay` | — | atraso até o balão aparecer: `"600ms"`, `"1.5s"` ou número puro em ms. Sem ele, imediato |
| `hidden` | — | `true`/`false` — remove do layout (não ocupa espaço) |
| `disabled` | — | `true`/`false` — desativa a interação de `button`/`textinput`/`checkbox`/`toggle` |

- **Eixos:** o eixo cruzado de uma `column` é o `align_x`; o de uma `row` é o `align_y`.
- **Cores:** hex `#RRGGBB` ou `#RRGGBBAA`.
- **Rótulo do `button`:** `size` e `bold` do `.gss` valem no texto do botão (um `font` explícito vence o `bold`); `color` é a cor do texto, e `background` é o fundo.
- **`fill` só "enche"** se todo container pai até ele também for `width=fill` (o default da maioria dos widgets é `shrink`).

---

## Data binding

Qualquer valor de atributo pode conter placeholders `{chave}`, substituídos pelos
valores do contexto durante a avaliação:

```gv
text(content = "Olá, {user_name}!", color = @cor_texto)
container("...", background = @painel_bg)
```

O componente publica valores com `ctx.set("user_name", "Clara")` (Rust) ou
`ctx.user_name = "Clara"` (Luau) — ou `motor.define_data("user_name", "Clara")`
por fora. Sempre que o contexto muda, o motor reavalia os templates e a UI
reflete o novo valor. **Chaves ausentes viram string vazia.** O estado é
compartilhado entre todas as telas.

---

## Controle de fluxo

Desde a 0.169 a condição é uma **expressão** e cada conceito tem **duas formas
com a mesma semântica**: a curta, num nó só, e a de bloco, para vários. A
gramática inteira está em [`docs/LINGUAGEM.md`](docs/LINGUAGEM.md).

| | Curta (um nó) | Bloco |
|---|---|---|
| Condição | `button("Salvar", if = @sujo && !@ocupado)` | `if @logado { … } else if @x { … } else { … }` |
| Senão de um nó | `text("B", else)` **logo depois** do irmão com `if =` | o `else` do bloco |
| Laço | `Cartao(each = @usuarios as u, nome = @u.nome)` | `each @usuarios as u (key = id, fallback = Vazio) { … }` |

```gv
if @logado {
  text("Bem-vindo!")
  button("Sair", on_click = sair())
} else {
  text("Por favor, conecte-se.")
}
text("Painel Admin", if = @papel == "admin")
text("Acesso Comum", else)
```

Um `else` que não vem logo depois de um `if` é **erro de parse**, com a linha —
nunca um ramo que some calado. `if =` na raiz de um componente vale.

### Expressões

Valem em `if`, em **qualquer atributo** (um valor que começa por `@`, `!`, `(`,
`[` ou uma função) e dentro de `{…}` num texto:

| Escrita | Significa |
|---|---|
| `@a && @b`, `@a \|\| @b`, `!@a` | e, ou, não |
| `@x == "y"`, `!=`, `<`, `<=`, `>`, `>=` | comparação (`<`/`>` só entre números) |
| `"rede" in @abertas`, `@aba in ["a", "b"]` | pertence (lista literal, array JSON ou texto separado por vírgula/espaço) |
| `@itens is empty`, `is not empty` | ausente, `null`, `""`, lista ou objeto vazio |
| `@n > 9 ? "9+" : @n` | ternário (sem o `: b`, falso dá `""`) |
| `len(@x)`, `num(@x)`, `lower`, `upper`, `trim`, `t("chave")`, `duration(@s)` (`1:02:03`), `percent(@v)` (`80%`), `value_of(@qual, "campo")` (a chave cujo nome está num dado) | funções |

A **verdade vem do tipo**: falso é o bool `false`, o número `0`, `null`/ausente,
a lista ou o objeto vazio e o texto `""`. Todo outro texto é verdadeiro, inclusive
`"0"` e `"false"` — no script, grave o bool (`ctx.aberto = false`). Ver
[`docs/LINGUAGEM.md`](docs/LINGUAGEM.md#verdade-com-tipo).

```gv
text("{@total > 9 ? '9+' : @total}", if = @total > 0)
button("Rede", class = aba, :class.aba--ativa = @aba == "rede", on_click = ir("rede"))
svg(:src = @maximizada ? "restaurar.svg" : "maximizar.svg")
text(@s.titulo, each = @secoes as s, if = @s.id in @abertas)
```

`class:nome = expr` acrescenta a classe quando a expressão é verdadeira e
convive com o `class =` fixo. O **conjunto nomeado** (várias seções de um
accordion abertas, uma seleção múltipla, um filtro por tags) é uma chave de
texto `"rede,disco"` testada com `in`.

**Busca de texto** — `matches` continua sendo atributo, porque a expressão não
tem equivalente: casa quando cada palavra do valor aparece, sem diferenciar
maiúsculas, no valor do `if`. Vazio casa sempre:
`text("{s.nome}", if = @s.nome, matches = @busca)` filtra uma lista enquanto se
digita.

### Laço

`each` itera sobre um **array JSON** do contexto. Objetos viram `@u.campo`;
escalares ficam em `@u`; `@itens.0.nome` desce por índice:

```gv
CartaoUsuario(each = @usuarios as u, nome = @u.nome, cargo = @u.cargo, cor = @u.cor)

each @itens as i (key = id) {
  text(@i.nome)
  text(@i.detalhe)
}
```

```rust
ctx.set("usuarios", serde_json::json!([
    { "nome": "Clara",  "cargo": "Engenheira", "cor": "#89B4FA" },
    { "nome": "Sophia", "cargo": "Designer",   "cor": "#F5C2E7" },
]).to_string());
```

Na forma curta, `each` e `if` no mesmo nó: o laço desenrola primeiro e o `if`
filtra cada item. O bloco (`if`/`each`) não desenha caixa nenhuma: os filhos
saem como irmãos diretos do pai. Veja
[`examples/linguagem_expressoes`](examples/linguagem_expressoes),
[`examples/condicional`](examples/condicional) e [`examples/lista`](examples/lista).

### `match` e `computed`

```gv
computed {
  total = len(@servicos)
  vazio = @total == 0
}

each @servicos as s (key = id) {
  match @s.situacao {
    "live" { text("no ar") }
    "building", "deploying" { spinner }
    else { text("parado") }
  }
}
```

`computed` é o estado derivado de um bloco (só da view, recalculado quando o que lê
muda) e `match` é a cadeia de `if` sobre um valor só. Com `key`, o `state`, o foco e o
cache de cada item acompanham o item. Ver
[`examples/derivados`](examples/derivados) e [`docs/LINGUAGEM.md`](docs/LINGUAGEM.md).

### Formas antigas

Continuam funcionando, e o `glacier fmt --migrate` reescreve todas (inclusive os
blocos ```` ```gv ```` de um `.md`). As de condição e laço avisam no terminal e
no `glacier check`:

| Antiga | Atual |
|---|---|
| `if = @x, equals = y` (e `not_equals`, `one_of`, `contains`, `empty`, `not_empty`) | `if = @x == "y"`, `!=`, `in [..]`, `"y" in @x`, `is empty`, `is not empty` |
| `template(if = …)` / `template(else_if = …)` / `template(else)` | `if … { … } else if … { … } else { … }` |
| `template(:for_each = xs, var = x)` / `:for_each = xs, var = x` | `each @xs as x { … }` / `each = @xs as x` |
| `on_click = "remover:{i.id}"` | `on_click = remover(@i.id)` |
| `text("{t('k')}")` | `text(t("k"))` |

---

## Inputs de texto

`textinput` faz binding bidirecional: `value` aponta para a chave exibida e
`on_change` dispara uma ação com o novo texto a cada tecla. No `update`, o texto
chega em `value: Option<&str>`:

```gv
textinput(placeholder = "Seu nome...", ::value = @user_name, on_change = mudar_nome(), width = fill, padding = 10)
```

```rust
fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
    if action == "mudar_nome" {
        if let Some(v) = value { ctx.set("user_name", v); }
    }
}
```

Veja [`examples/perfil`](examples/perfil) e [`examples/navegacao`](examples/navegacao).

---

## Formulários (Reactive Forms)

Inspirado no Angular Reactive Forms: `FormBuilder` declara os `FormControl`s
(nome, valor inicial, validadores) do lado Rust; o componente guarda o `Form` no
seu estado; e o template liga cada input a um controle pelo atributo `form_control`
— o motor cuida do resto (o texto vai para o controle certo, Enter submete e
avança para o próximo campo).

```rust
let form = FormBuilder::new("login")
    .control(FormControl::new("username", "").required().min_length(3))
    .control(FormControl::new("password", "").required().min_length(6))
    // A lógica de submissão fica junto dos controles.
    .on_submit(|form, ctx| {
        if form.is_valid() {
            ctx.set("status", format!("Bem-vindo, {}!", form.value("username")));
        } else {
            form.validate();                 // marca também campos não tocados
            form.errors_to_context(ctx, "erro_");
        }
    })
    .build();
```

```gv
form(on_submit = entrar(), name = login, width = fill) {
  textinput(form_control = username, placeholder = usuário, width = fill)
  textinput(form_control = password, placeholder = senha, secure = true, width = fill)
  button("Entrar", type = submit)
}
```

### Como o envio funciona (e o que não repetir)

O `form(on_submit = entrar)` tem **um** caminho de envio, e há duas formas de
disparar esse caminho:

1. **Enter** em qualquer campo do formulário;
2. um **`button(type = submit)`** dentro do `form` (o botão de enviar).

Os dois chegam ao mesmo lugar: o motor roda as regras (se houver `rules=` nos
campos) e chama o `on_submit` — ou o `on_validation_error`, se alguma falhou.
O botão de enviar **não** leva `on_click`: o `type = submit` já é o "enviar".

- **Sem `type`, o botão não é o envio.** `button("Entrar", on_click = entrar)`
  dentro de `form(on_submit = entrar)` chama o handler **direto**, **pulando a
  validação** das regras, enquanto o Enter passaria por ela — o mesmo formulário
  valida ou não conforme o jeito de enviar, e o handler fica duplicado em dois
  lugares. É o erro mais comum; use `type = submit`.
- **Com `type = submit`, o `on_click` é ignorado** (o envio do formulário tem
  prioridade): escrevê-lo é código morto.
- `button(type = reset)` apaga os erros dos campos e roteia o próprio `on_click`
  (o handler devolve os valores ao estado inicial). Aqui o `on_click` faz sentido:
  o `reset` não é o envio.
- O `type` só vale **dentro** do `form`. Um `button(type = submit)` fora dele cai no
  `on_click` que tiver — para enviar, o botão precisa estar dentro do `form`.
- `disabled = @ocupado` num `type = submit` funciona como em qualquer botão:
  desabilitado, o clique não faz nada. O Enter num campo não passa pelo botão, então
  se o envio em andamento não pode repetir, o handler deve conferir o estado.
- Regras, `validate_on`, `:invalid` e `rules="…"` estão na referência completa do
  `AGENTS.md` (seção "Validação declarada no próprio `form`").

`TextInput formControl="username"` sem `value`/`on_change` usa o nome do controle
para os dois. No `update`, `Form::has_control` reconhece a ação de campo sem um
`match` por campo — e a **submissão** vai por um método próprio, `on_form_submit`,
então atualização de campo e submissão nunca competem pelo mesmo `match`:

```rust
fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context) {
    if self.form.has_control(action) {
        self.form.set_value(action, value.unwrap_or_default());
        self.form.sync_to_context(ctx);
    }
}
fn on_form_submit(&mut self, _action: &str, ctx: &mut Context) {
    self.form.submit(ctx);   // roda a closure registrada em .on_submit(...)
}
```

Validadores: `.required()`, `.min_length(n)`, `.max_length(n)`,
`.pattern(regex)`, `.validator(|v| Ok(()) | Err(msg))`. `Form::errors_to_context`
publica o primeiro erro de cada campo (`"{prefixo}{nome}"`) para exibir inline com
`Text "{erro_username}"`. Enter em qualquer campo dispara o `on_submit` **e** avança
o foco — dá para preencher e enviar o formulário sem tocar no mouse. Veja
[`examples/formulario_login`](examples/formulario_login).

---

## Diálogos (modais)

Um diálogo é um cartão que flutua sobre a tela, escurece o fundo e pede uma
resposta. O motor tem **dois tipos**, e escolher o certo é metade do trabalho:

| Preciso de… | Use | Como a resposta volta |
|---|---|---|
| sim/não (confirmar uma ação) | `confirm{}` | `boolean` — o handler **espera** |
| um texto, número ou item digitado/escolhido | `prompt{}` | `string?` — o handler espera |
| uma cor / uma fonte | `pick_color{}` / `pick_font{}` | `string?` — o handler espera |
| **um formulário** com vários campos que salva ao clicar | `dialog` + `button(on_click)` | uma **ação** (outro handler roda) |
| **escolher entre N opções** e seguir o fluxo no mesmo handler | `dialog` + `choice` + `open_dialog` | `string?` — o handler espera |

Os quatro primeiros "suspensivos" (`confirm`, `prompt`, `pick_*`) já vêm prontos.
O que segue é o `dialog` declarado no markup, para tudo que eles não cobrem.

### Anatomia: corpo + botões

```gv
dialog(name = editar_servico, title = "Editar serviço", icon = question) {
  // 1. O CORPO: markup comum, avaliado no contexto do app.
  column(spacing = 10, width = fill) {
    textinput(:value = "__dialog.nome", on_change = "__dialog.nome", placeholder = api-gateway)
    spinbox(:value = "__dialog.replicas", min = 1, max = 32)
  }

  // 2. Os BOTÕES: o rodapé. Dois tipos de filho, e cada botão é UM dos dois.
  actions {
    button("Cancelar")                              // só fecha
    button("Salvar", on_click = salvar_servico())     // dispara uma AÇÃO
  }
}
```

- O `dialog` é uma **declaração**: nada desenha onde ele está escrito. Vive no
  `resources` da tela (ou de um componente) e só aparece quando alguém o **abre**
  pelo `name`, que é único no app inteiro.
- O **corpo** é um template como qualquer tela: enxerga o contexto, aceita
  componentes, `if`, `each`.
- O **`actions`** são os botões do rodapé, na ordem escrita, alinhados à direita;
  quando não cabem numa linha, **quebram de linha** em vez de vazar do cartão.
  Rótulos, `title` e `message` aceitam `{chave}` e `{t('…')}`, resolvidos **na
  abertura**.

### Os dois tipos de botão: `button` e `choice`

O markup diz, só de olhar, **o que o clique faz**:

| escrita | o clique… |
|---|---|
| `button("Cancelar")` | fecha o diálogo e mais nada |
| `button("Salvar", on_click = salvar)` | fecha e **dispara a ação** `salvar` (um handler) |
| `choice("Aceitar", value = aceitar)` | fecha e **devolve o valor** `"aceitar"` a quem abriu o diálogo |

`button` decide uma ação por conta própria; `choice` só **responde** a quem
perguntou. Os dois não se misturam: `choice` com `on_click`, `choice` sem `value`
e `button` com `value` são **erros de carga**, com linha e coluna. Ambos aceitam
`role = accept | neutral | destructive` (só a cor): com `on_click`, o padrão é
`accept`; sem ação, `neutral`.

### Como abrir

| de onde | como |
|---|---|
| um botão/menu do markup | `on_click = "dialog:editar_servico"` |
| um handler Luau | `open_dialog("editar_servico")` ou `open_dialog("editar_servico", { nome = "api" })` (o 2º argumento são os dados do diálogo) |
| Rust | `ctx.open_dialog("editar_servico")` ou `ctx.show_dialog(DialogSpec…)` |

`dialog:close` (ou `fechar`) fecha o que estiver aberto; um nome inexistente é
ignorado em silêncio.

### Fluxo A — o formulário que salva (`button` + `on_click`)

Use quando o diálogo **edita algo** e o resultado é "gravar". O botão dispara uma
ação, e o handler lê o que o corpo preencheu:

```gv
button("Editar", on_click = "dialog:editar_servico")
```
```lua
function salvar_servico()
  -- No clique, o rascunho AINDA está no contexto: leia aqui.
  local nome = ctx["__dialog.nome"] or ""
  local replicas = tonumber(ctx["__dialog.replicas"]) or 1
  ctx.ultimo = nome .. " · " .. replicas
end
```

O corpo escreve em chaves `__dialog.*` (o prefixo é a convenção). O motor as
**apaga quando o diálogo fecha**, depois de o handler rodar — por isso a
segunda abertura vem limpa, e não preenchida com o que sobrou da primeira. Para
abrir **já preenchido** (editar um item existente), passe os dados no segundo
argumento do `open_dialog`: `open_dialog("editar_servico", { nome = item.nome })`.
Cada par vira a chave `__dialog.<nome>`, que o corpo, o `title`, o `message` e os
rótulos leem como `{__dialog.nome}`. (De um `on_click = "dialog:…"`, que não passa
pelo `open_dialog`, escreva as chaves `ctx["__dialog.nome"] = …` antes de abrir.)

### Fluxo B — a decisão que volta como valor (`choice` + `open_dialog`)

Use quando o handler precisa de **uma escolha para continuar**: ele faz um
trabalho, mostra opções, e o que fazer depois depende da resposta. `open_dialog`
**suspende** o handler até o clique, e devolve o `value` do `choice` escolhido —
sempre `string?`, um tipo só:

```gv
dialog(name = deploy_plan, title = "Deploy com dependências", icon = question) {
  column(spacing = 8, width = fill) {
    text("Ordem em que entram na fila:", class = rotulo)
    text("{__dialog.plano}")
  }

  actions {
    button("Rejeitar")                                  // fecha → nil
    choice("Só o serviço", value = so, role = neutral)  // → "so"
    choice("Aceitar", value = aceitar)                  // → "aceitar"
  }
}
```
```lua
function iniciar_deploy(): ()
  local servico = ctx.selecionado
  local plano = calcular_plano(servico)         -- um RPC, por exemplo

  -- O 2º argumento são os dados do diálogo: o corpo os lê como {__dialog.plano}.
  local escolha = open_dialog("deploy_plan", { plano = plano })   -- ⏸ espera o usuário

  if escolha == "aceitar" then
    deploy_com_dependencias(servico)
  elseif escolha == "so" then
    deploy_simples(servico)
  end                                            -- nil: rejeitou, clicou fora ou Esc
end
```

Por que isto é melhor do que `button(on_click)` para esse caso: o `servico` e o
`plano` continuam **variáveis locais** do mesmo handler. Com `on_click`, a
resposta chegaria a *outro* handler, que não sabe de qual serviço se trata — e
você teria de guardar o alvo no contexto e dividir o fluxo em três funções.

O que `open_dialog` devolve:

| o usuário… | retorno |
|---|---|
| clica num `choice` | o `value` dele (string) |
| clica num `button` (o que só fecha) | `nil` |
| clica no fundo escurecido (se o diálogo é `dismissible`, o padrão) | `nil` |
| (o nome não existe) | `nil`, na hora |

Duas regras para não se perder:

- **`choice` só devolve valor em `open_dialog`.** Num diálogo aberto por
  `dialog:nome` (do markup) não há ninguém esperando, então o `choice` apenas
  fecha. E num diálogo aberto por `open_dialog`, um `button(on_click = …)` não
  dispara a ação: ele fecha e devolve `nil`. Escolha o fluxo A ou o B por diálogo.
- **O handler lê o rascunho depois do retorno.** Os dados que você passou e os
  campos que o corpo preencheu (`__dialog.*`) ainda estão no contexto quando
  `open_dialog` volta; o motor só os apaga depois que o handler termina.

### Dispensar, `dismissible` e `message`

Clicar no fundo escurecido fecha o diálogo (devolvendo `nil` em `open_dialog`).
`dismissible = false` obriga a escolher um botão — use em decisões que não podem
ser abandonadas por um clique perdido. `message = "…"` põe um texto acima do corpo;
um diálogo sem corpo e só com `message` é uma caixa de mensagem.

### Armadilhas

- **Nome único.** Os diálogos vivem num mapa global e só um fica aberto por vez.
  Dois que usem a mesma chave `__dialog.nome` colidem.
- **`dialog` fora do `resources`.** A tag é só uma declaração; fora do `resources`
  ela não abre nada.
- **Largura.** O cartão tem 380 px (só texto) ou 480 px (com corpo), e alarga
  até 600 px para os botões caberem numa linha (0.167). Só além disso eles
  quebram de linha; um corpo largo demais não cabe.
- **Rótulos reavaliam?** Não: `{chave}` e `{t('…')}` são resolvidos uma vez, na
  abertura. Mudar o idioma com o diálogo aberto só aparece na próxima abertura.
- **Lista antiga.** `buttons = "Cancelar::|Salvar:salvar:accept"` ainda funciona,
  mas o `actions` é a forma recomendada (e a única com `choice`).

Veja [`examples/onda8`](examples/onda8) (diálogo declarado, encadeado, sem corpo) e
[`examples/onda8_luau`](examples/onda8_luau) (`prompt`, `pick_color`, `confirm`).
A referência completa de atributos está em [`docs/DIALOGS.md`](docs/DIALOGS.md).

---

## Navegação entre telas

Cada tela é um componente registrado. Há três formas de trocar de tela:

**1. Declarativa (atributos no `.gv`):**

```gv
button("Ver perfil", navigate_to = perfil)
button("Voltar", navigate_back = true)
```

**2. Imperativa (Rust):** de dentro do `update`, via `ctx.navigate_to(...)` /
`ctx.navigate_back()`; ou no motor, `motor.navigate_to(...)`.

**3. Decidida por script (Luau):** `navigate(tela)` / `navigate_back()` — o
script decide se navega (ex.: só depois de validar o login):

```lua
function entrar()
    if ctx.usuario == "admin" and ctx.senha == "123" then
        navigate("dashboard_luau")
    else
        ctx.erro = "Usuário ou senha inválidos."
    end
end
```

O motor mantém uma **pilha de histórico**: `navigate_to` empilha a tela atual;
`navigate_back` volta. O estado de contexto é compartilhado entre telas. Veja
[`examples/navegacao`](examples/navegacao) (declarativa) e
[`examples/navegacao_luau`](examples/navegacao_luau) (via script).

### O `script` do app

Um app com várias telas (`app` na raiz) pode ter **um** `script` no `resources`
do próprio app, para o estado e a lógica que vivem o app inteiro:

```gv
app(id = meu_app) {
  resources {
    script """
      function init()                 -- antes do init de qualquer tela
        ctx.usuario = "Ana"
        ctx.visitas = 0
      end

      function registrar_visita()
        ctx.visitas = ctx.visitas + 1
      end
    """
  }

  screen(name = home, initial = true) {
    text("Olá, {usuario} — {visitas} visitas")
    button("Contar", on_click = "app::registrar_visita")
  }
}
```

- Roda **uma vez por janela**, antes das telas: o `init` do app antecede o da primeira
  tela e navegar não o roda de novo. Uma janela aberta por `open_window` roda o script
  do app outra vez, no contexto dela.
- O `ctx` é o mesmo das telas — o que o app escreve, toda tela lê.
- `app::nome` chama `function nome()` do script do app, com qualquer tela ativa. Uma
  ação sem prefixo continua indo para a tela ativa.
- Mudar o texto do script no hot-reload recria a VM do app e roda o `init` de novo.

Exemplo: [`examples/app_script`](examples/app_script).

---

## Componentes e composição

**Composição a nível de template** — duas formas equivalentes; os atributos viram
**props** interpoladas no contexto local do filho:

```gv
import(name = PerfilCard, from = "examples/perfil/perfil_card.gv")
PerfilCard(nome = @user_name, cargo = @user_role)
// ou
include(src = "perfil_card.gv", nome = @user_name)
```

**O trait `Component`** — encapsula UI + comportamento + estado:

```rust
pub trait Component {
    fn name(&self) -> &str;                  // nome (registro + roteamento)
    fn template(&self) -> Template;          // Template::File(path) | Template::Inline(xml interno)
    fn init(&mut self, ctx: &mut Context) {} // estado inicial (opcional)
    fn children(&self) -> Vec<Box<dyn Component>> { Vec::new() } // sub-componentes (opcional)
    fn update(&mut self, action: &str, value: Option<&str>, ctx: &mut Context);
    fn on_form_submit(&mut self, action: &str, ctx: &mut Context) {} // on_submit de um form
    fn subscription(&self) -> iced::Subscription<EngineMessage> { /* streams/rede */ }
}
```

**Componentes aninhados e roteamento** — um `Component` pode **possuir** outros
via `children()`. Ao registrar o pai, o motor registra os filhos em cascata, e as
ações que saem da UI de um filho são roteadas para o `update` **do filho**. O motor
prefixa as ações da subárvore com o nome do componente
(`incrementar` → `CartaoContador::incrementar`); no `dispatch`:

- prefixo de um componente com comportamento → vai para ele;
- ação sem prefixo, ou prefixo só de UI → cai na **tela ativa** (fallback) — é o
  que mantém includes puramente visuais funcionando.

> **Limite conhecido:** um filho referenciado N vezes (ex.: dentro de `foreach`)
> compartilha um único objeto e um único `update`.

**`ContextVar`** — açúcar para declarar variáveis legíveis em vez de chaves soltas:

```rust
ctx.set_var(&ContextVar::new("user_name", "Clara Silva"));
```

Veja [`examples/aninhado`](examples/aninhado), [`examples/lista`](examples/lista)
e [`examples/perfil`](examples/perfil).

---

### Bibliotecas de UI

Uma biblioteca é um repositório do GitHub com `.gv`, `.gss` e `.luau`, sem Rust, e um
`glacier-lib.toml` na raiz:

```toml
name = "ui-kit"              # o @ui-kit/… de quem usa
glacier = ">=0.193"          # opcional: a versão mínima do motor
components = "components"    # opcional: a raiz dos href
luau = "luau"                # opcional: a raiz dos require
locales = "locales"          # opcional: as traduções, locales/pt-BR.json
styles = "styles"            # opcional: os .gss que valem em todos os componentes dela
```

```bash
glacier add usuario/ui-kit.git          # a maior tag de versão; `@v1.2.0` escolhe outra
```

```gv
resources {
  link(rel = import, href = "@ui-kit/stat_card.gv", as = StatCard)
  script """
    local formato = require("@ui-kit/formato")
  """
}
```

- O comando copia o markup para `.glacier/libs/ui-kit/`, declara em `deps` no `glacier.jsonc`
  e fixa o commit em `.glacier/glacier.lock`. **Commite os três**: a diferença de uma versão
  para outra aparece no PR, e o build não usa a rede.
- As folhas e os componentes da biblioteca valem só dentro dela. Do app ela enxerga o que é
  global (`var(--…)` e classes do `app.gss`), e é erro ela usar `global = true`, `rel = theme`
  ou `rel = data`.
- As folhas da pasta `styles` valem em todos os componentes dela, sem `link`, e em nenhum do
  app. Um token no `:root` de uma biblioteca é só o padrão: o do app, se houver, manda.
- As traduções dela carregam junto, sob o nome dela: `t("ui-kit.salvar")`. Para trocar uma
  frase, ponha `{ "ui-kit": { "salvar": "Gravar" } }` no catálogo do app.
- O `glacier check` do app confere as bibliotecas instaladas e aponta o arquivo dela que
  quebraria ou alcançaria o app. Quem escreve uma roda `glacier check caminho/da/lib` a partir
  de qualquer app (o de demonstração, numa subpasta, serve: ele não é copiado).
- Sem a cópia, um app em debug abre e mostra um aviso no lugar do componente. Em release é erro.
- Num binário com assets embutidos, embuta a pasta junto de `views/`:
  `embed_dirs! { "views/" => "$CARGO_MANIFEST_DIR/views", ".glacier/libs/" => "$CARGO_MANIFEST_DIR/.glacier/libs" }`.
  Num pacote que lê do disco, leve `.glacier/libs/` ao lado de `views/`.
- Para baixar sozinho num clone sem a pasta, chame `glacier_build::sync_deps()` no `build.rs`
  (o `glacier serve` já faz isso). Se a cópia já é a do lock, nada é baixado.

O exemplo é [`examples/biblioteca`](examples/biblioteca).

## ViewModel: estado, derivados, validação e comandos por instância

Um `component` de arquivo pode ter a sua lógica num ViewModel. **Escreva-o no próprio `.gv`**, no nível do `component` (ao lado do `resources`, que é só de recursos), dentro de
`viewmodel { … }`: é Luau normal (um módulo que devolve a tabela do ViewModel), com chaves como delimitador. A View
lê `@dominio` e a lógica declara o `state`, então os dois se editam juntos, e o arquivo continua um só (sem
uma pasta por tela):

```gv
component {
  viewmodel {
    --!strict
    return {
      state = { dominio = "", dominios = json.array({}) },
      reset_on = { "servico" },
      computed = {
        resumo = function(vm) return `{#vm.dominios} em {vm.props.servico}` end,
      },
      validate = {
        dominio = function(vm)
          if vm.dominio == "" then return "Informe o domínio" end
          return nil
        end,
      },
      commands = {
        adicionar = {
          validate = true,
          run = function(vm)
            local lista = vm.dominios
            table.insert(lista, vm.dominio)
            vm.dominios = lista
            vm:reset("dominio")
          end,
        },
      },
    }
  }
  props {
    prop(name = servico, type = string)
  }
  column {
    textinput(::value = @dominio)
    if @errors.dominio {
      text("@errors.dominio")
    }
    button("Adicionar", on_click = adicionar())
    text(@resumo)
  }
}
```

**Inline ou arquivo?** O padrão é o `viewmodel { … }` dentro do `.gv`, e serve para a maioria (até umas 60 linhas). Quando o
ViewModel cresce a ponto de afogar o markup (centenas de linhas), extraia-o para `dominios.vm.luau` ao lado e
ligue com `viewmodel(src = "dominios.vm.luau")`; a semântica é a mesma (`return viewmodel { … }` num arquivo
continua aceito). Um componente tem um ou outro, não os
dois. O corpo inline é Luau comum: o `require` é relativo ao `.gv`, o erro aponta a linha do `.gv`, e o
`glacier check` confere comandos, aridade e escritas no `ctx` como confere um `.vm.luau`.

- **Estado** é de cada instância (como o `state { }`; um componente não leva os dois). `vm.x` lê e grava,
  também depois de `fetch` ou `confirm`; campo não declarado é erro. Uma lista se altera e se atribui de novo
  (`table.clone` não copia a tabela do `ctx`).
- **Props**: `vm.props.x`, só leitura. `reset_on = { "x" }` volta o estado ao padrão e roda o `init` quando muda.
- **`init(vm)`** roda uma vez por instância, depois de ela aparecer; pode usar `fetch`.
- **`computed`**: funções puras, lidas por `@nome`. Não gravam nem chamam `fetch`/`confirm`/`toast`.
- **Comandos**: função, ou `{ run, can, validate }`. Um nome que não é comando cai no handler da tela.
  `can` (função ou nome de um derivado) desabilita sozinho o botão do comando e bloqueia o despacho; um
  `disabled =` no nó vence. Com `app(busy_buttons = true)` a trava é por instância e comando
  (`@busy.adicionar`).
- **Validação**: um validador por campo. `@errors.campo` só aparece depois que um comando com `validate` (`true`
  ou a lista de campos) tentou aquele campo, e daí em diante acompanha a digitação. `vm:valid()` confere sem
  marcar. `vm:reset()` limpa estado e tentativa; `vm:reset("a", "b")` só esses campos — é o que um comando faz
  depois de enviar o formulário.
- **A tela dona precisa de `script`** (pode ser quase vazio): o módulo roda na VM dela, para os `require` serem os
  mesmos dos handlers. O topo do ViewModel é puro: `require` e a tabela.

### Consultas: `queries`

Uma leitura do servidor mora em `queries`. O motor a faz quando o componente aparece e a refaz quando o valor
de uma das `keys` muda:

```luau
queries = {
  produtos = {
    keys = { "termo" },   -- campo do state, computed ou prop
    debounce = 200,       -- ms depois da última mudança (a montagem e o reload não esperam)
    run = function(vm, signal): { Produto }
      return api:get("/produtos", { query = { q = vm.termo }, signal = signal })
    end,
  },
},
```

```gv
match @produtos.status {
  "loading" { spinner }
  "error" { button("Tentar de novo", on_click = produtos.reload()) }
  "ready" { each @produtos.data as p (key = id) { text(@p.nome) } }
}
```

- `@produtos` tem `status` (`"loading"`, `"error"` ou `"ready"`), `data`, `error` (a mensagem, ou `""`) e
  `refreshing`: há um pedido em voo e o dado anterior continua na tela. Só a primeira carga, e a que vem
  depois de um erro, passam por `"loading"`.
- **A resposta velha não vale.** Um pedido novo cancela o anterior pelo `signal` (repasse-o ao `fetch` ou ao
  `http`) e, mesmo sem ele, a resposta que chega tarde é descartada. O mesmo quando o componente sai da tela;
  ao voltar, a consulta é refeita com o último dado à vista.
- `run` devolve o dado, ou a resposta de um `fetch`/`http`: vale o corpo decodificado, e sem `ok` é erro. Um
  `error("…", 0)` ou `return nil, "mensagem"` também é erro. Ele **não escreve no estado**.
- Depois de gravar, um comando pede de novo com `vm:reload("produtos")`. Um `computed` pode ler `vm.produtos`.
- O retorno anotado do `run` dá o tipo de `@produtos.data`, e o `glacier check` cobra os três casos do
  `match`.

### Testar

```luau
function test_dominios()
    local vm = viewmodel_test("views/dominios.component.gv", { servico = "api" })
    vm:call("adicionar")
    assert_eq(vm:errors().dominio, "Informe o domínio")
    vm:set("dominio", "a.br")
    vm:call("adicionar")
    assert_eq(vm:get("resumo"), "1 em api")
end
```

`viewmodel_test` aceita o `.gv` com o ViewModel inline ou o `.vm.luau`. `vm` também tem `:set_prop`, `:can`, `:answer` e `:toasts`. Numa tela, `component(app):vm("Dominios", 2)` devolve a
segunda instância montada. Exemplo completo em `examples/viewmodel/`.

Uma consulta se testa sem rede: `vm:resolve("produtos", dados)` e `vm:reject("produtos", "HTTP 500")` fazem o papel
da resposta, e `vm:reload("produtos")` é o botão. Exemplo com servidor local em `examples/consulta/`.

## Comportamento em `script` Luau

Dá para colocar o comportamento **dentro do próprio template**, num bloco
`script` com funções **Luau**. Ao registrar com `register_component`, o motor
detecta o `script`, carrega o script e roteia cada ação
(`on_click`/`on_change`/`on_submit`) para a função de mesmo nome — tudo
**interpretado em tempo de execução**, sem recompilar.

```gv
button("+", on_click = incrementar())
button("-", on_click = decrementar())

script """
  function init()        ctx.contador = ctx.contador or 0 end
  function incrementar() ctx.contador = ctx.contador + 1 end
  function decrementar() ctx.contador = ctx.contador - 1 end
"""
```

```rust
motor.register_component("contador", "examples/contador_macro/contador_macro.gv")?;
```

Como funciona:

- cada função Luau vira uma ação homônima (casada com `on_click`/`on_change`/`on_submit`);
- o **contexto** do motor é a tabela global `ctx`: ler `ctx.contador` devolve o valor atual, atribuir grava de volta. Luau coage strings numéricas, então `ctx.contador + 1` sobre `"0"` volta `"1"`. Atribuir `ctx.x = nil` **remove** a chave;
- atribuir uma **tabela** a `ctx.x` serializa via `json.encode` automaticamente;
- ações de `on_change` recebem o texto digitado como 1º argumento **e** na global `value`;
- `init()` (opcional) semeia o estado inicial.

**Arquivo externo** — aponte para um `.luau` separado com `src` (resolvido
relativo ao diretório do template):

```gv
script(src = "contador_externo.luau")
```

Veja [`examples/contador_macro`](examples/contador_macro) (inline) e
[`examples/contador_externo`](examples/contador_externo) (externo).

### `fetch`: rede async via corrotina

`fetch(url, opts)` faz HTTP/HTTPS (via `hyper` + `rustls`). Ela **suspende a
corrotina** da ação e retoma quando a resposta chega — a UI **não trava**, mas o
código fica com cara de `await`, linear:

```lua
function buscar()
    ctx.status = "carregando..."                     -- já aparece na tela
    local res = fetch("https://api.ipify.org?format=json") -- suspende aqui
    if res.ok then
        ctx.resultado = res.body                     -- retomou com a resposta
        ctx.status = "ok (" .. res.status .. ")"
    else
        ctx.status = "falhou"
    end
end
```

O retorno é `{ ok, status, body, error }`. O 2º argumento `opts` é opcional:
`{ method = "POST", body = "...", headers = { ["Authorization"] = "..." } }`.
Veja [`examples/fetch_luau`](examples/fetch_luau).

**Botão ocupado automático (0.169).** Com `app(busy_buttons = true)`, um
`button` fica desabilitado enquanto o handler do próprio `on_click` está
suspenso — num `fetch`, num `confirm`, num diálogo —, sem chave `ocupado` nem
`disabled` escritos à mão. Dois botões com o mesmo handler ficam ocupados
juntos. O estado é a chave `__busy.<handler>`; `busy = false` desliga num nó e
`busy = @x` troca a condição. Exemplo:
[`examples/linguagem_ocupado`](examples/linguagem_ocupado).

### `require`: módulos Luau

Extraia lógica em **bibliotecas** `.luau` e importe com `require` — encapsuladas e
reutilizáveis entre componentes:

```lua
-- net/http_client.luau
local Client = {}
Client.__index = Client
function Client.new(base) return setmetatable({ base = base, headers = {} }, Client) end
function Client:get(path) return fetch(self.base .. path, { headers = self.headers }) end
return Client
```

```lua
local http = require("net/http_client")
local api  = http.new("https://api.exemplo")
function carregar() local res = api:get("/dados"); if res.ok then ctx.dados = res.body end end
```

`require("a/b")` procura `a/b.luau` (e `a/b/init.luau`) **nesta ordem**: (1) o
diretório do template; (2) um subdir `lib/`; (3) cada caminho em
`GLACIER_LUAU_PATH` (separados por `:`). O módulo roda no **mesmo** interpretador,
então enxerga `fetch` e as globais; é carregado **uma vez** e cacheado. Veja
[`examples/imports_luau`](examples/imports_luau).

### Timers: `after` e `every`

- **`after(ms, fn)`** — temporizador de **disparo único** (setTimeout). Não suspende: agenda `fn` (função ou nome de global) e devolve um handle cancelável.
- **`every(ms, fn)`** — temporizador **repetitivo** (setInterval), construído sobre `after`: reagenda a si mesmo a cada disparo, com `:cancel()` estável entre repetições.

```lua
-- dispara uma vez após 3s, cancelável antes disso
local t = after(3000, "tempo_esgotado")
t:cancel()

-- repete a cada 1s até cancelar
cronometro = every(1000, "tique")
function tique() ctx.tiques = ctx.tiques + 1 end
function parar() cronometro:cancel() end
```

Veja [`examples/robustez_luau`](examples/robustez_luau).

### `storage`: persistência local

`storage.get/set/remove` guardam JSON em disco por componente, sobrevivendo a
reiniciar o processo:

```lua
function init()   ctx.rascunho = storage.get("rascunho") or "" end
function salvar() storage.set("rascunho", ctx.rascunho) end
```

### `date`: data e hora sobre strings ISO

Os campos `dateedit`/`timeedit`/`datetimeedit` e as grades
`calendar`/`monthyearpicker`/`daterangepicker` gravam **sempre em ISO** —
`YYYY-MM-DD`, `HH:MM[:SS]`, ou os dois separados por espaço. O global `date`
opera nesse mesmo formato: recebe string, devolve string, e por isso nada de
"objeto data" vaza para uma chave de contexto (que é sempre texto).

Não há dependência nova no motor: `today`/`now`/`time` saem do `os.date` que o
próprio Luau já tem (hora **local**), e o resto é aritmética civil.

```lua
function init()
    ctx.entrada = date.today()                          -- "2026-09-01"
    ctx.saida   = date.add(ctx.entrada, { days = 2 })   -- "2026-09-03"
    ctx.aviso   = date.now()                            -- "2026-09-01 14:30"
end

function recalcular()
    -- Dias de CALENDÁRIO (a hora não entra) — a conta de uma diária, um prazo.
    ctx.noites = date.diff(ctx.saida, ctx.entrada)
    -- A chave continua ISO; isto é só o que vai para a tela.
    ctx.rotulo = date.format(ctx.entrada, "DD/MM/YYYY")
end
```

| Função | Devolve |
|---|---|
| `date.today()` | hoje, `YYYY-MM-DD` |
| `date.now(segundos?)` | agora, `YYYY-MM-DD HH:MM[:SS]` |
| `date.time(segundos?)` | hora do relógio, `HH:MM[:SS]` |
| `date.parse(iso)` | `{ year, month, day, hour, min, sec }` ou `nil` |
| `date.valid(iso)` | booleano |
| `date.weekday(iso)` | `1`–`7`, **1 = domingo** (a base do `os.date("*t").wday`) |
| `date.date_of(iso)` / `date.time_of(iso)` | uma seção do valor, ou `nil` se ela não existe |
| `date.days_in_month(ano, mes)` | `28`–`31`, com bissexto |
| `date.compare(a, b)` | `-1` / `0` / `1` |
| `date.is_before(a, b)` / `date.is_after(a, b)` | booleano |
| `date.add(iso, delta)` | ISO na **mesma forma** da entrada |
| `date.diff(a, b)` / `date.diff_seconds(a, b)` | dias de calendário / segundos |
| `date.format(iso, fmt)` | texto (`YYYY` `YY` `MM` `DD` `HH` `mm` `SS`) |
| `date.epoch(iso)` | segundos desde 1970 |
| `date.from_epoch(secs, utc?)` | `YYYY-MM-DD HH:MM:SS` |
| `date.to_local(iso)` / `date.to_utc(iso)` | o mesmo instante na outra hora de parede |

Três detalhes que economizam bugs:

- **Comparar é pelo instante, não pelo texto.** ISO ordena como string, mas só
  entre valores da **mesma forma**: `"2026-09-10 08:00" > "2026-09-10"` é
  verdadeiro só porque a string é mais longa, ainda que os dois sejam o mesmo
  dia. `date.is_after` e `date.compare` tiram essa pegadinha da frente — uma
  data pura vale a meia-noite dela.
- **`add` preserva a forma.** Somar um dia a um `YYYY-MM-DD` não inventa um
  `00:00` no fim; somar uma hora a um `HH:MM` vira dentro do dia, porque não há
  data para onde transbordar. `months`/`years` andam pelo **calendário** e
  grudam no fim do mês (31/01 + 1 mês = 28/02, como o `QDateEdit` ao trocar a
  seção do mês); `days`/`hours`/`minutes`/`seconds` são duração pura.
- **O parse aqui é estrito.** Entrada inválida — inclusive uma data que não
  existe, como `2026-02-31` — devolve `nil`. É o oposto do parse do widget, que
  é tolerante de propósito para não renderizar quebrado enquanto a pessoa
  digita; um script pode escolher o que fazer com o `nil`, um widget no meio de
  um quadro não pode.

O relógio é lido **na chamada**: uma tela que precisa andar sozinha combina com
`every` — `every(1000, function() ctx.agora = date.now(true) end)`.

#### Fuso: RFC 3339 na entrada, hora local na tela

Um valor **sem** fuso é hora local — é o que `today`/`now` devolvem e o que os
campos de edição guardam. Um valor **com** fuso é aceito em toda entrada:
`2026-07-06T12:34:56Z`, `...-03:00`, `...-0300`, com fração de segundo opcional
(aceita e descartada). O offset viaja junto com o valor, então `add` o preserva
e `format` desenha as componentes como estão escritas.

Deslocar o instante é **explícito** — só `to_local` e `to_utc` fazem isso:

```lua
-- o que o backend mandou -> o que a tela mostra
ctx.inicio = date.format(date.to_local(dep.started_at), "DD/MM HH:mm")

-- e a volta, para mandar de novo
local agora_utc = date.format(date.to_utc(date.now(true)), "YYYY-MM-DDTHH:mm:SSZ")
```

A exceção é a comparação: `compare`/`diff`/`diff_seconds` trazem um valor com
fuso para a hora local antes de comparar, para que um `...Z` do backend e um
`date.today()` da tela sejam comparáveis direto. Isso lê o instante, não muda
nenhum valor.

> **`os.time` do Luau não é o do Lua.** Ele usa `timegm`, e não `mktime`: uma
> tabela de componentes é lida como **UTC**. Por isso o truque clássico de achar
> o offset local — `os.difftime(t, os.time(os.date("!*t", t)))` — devolve
> **zero** aqui, sem erro nenhum. O que funciona é `os.time(os.date("*t", t)) - t`,
> e é o que o `date` usa por dentro. Se você tem código que faz a conta na mão,
> vale conferir.

Veja [`examples/data_hora_luau`](examples/data_hora_luau).

### `viewport`, `toast`, `confirm`, `navigate`

- **`viewport()`** → `{ width, height }` em px lógicos (tamanho atual da janela).
- **`toast(opts)`** — notificação efêmera; `opts` = string ou `{ message, kind?, title? }` (kind: `info`/`success`/`warning`/`error`).
- **`confirm(opts)`** — diálogo modal; o botão de confirmação despacha `opts.confirm_action`.
- **`navigate(tela)` / `navigate_back()`** — navegação (ver [Navegação](#navegação-entre-telas)).

Nenhuma delas suspende a corrotina — o motor aplica o efeito e retoma na hora.

### Múltiplas janelas: `open_window`, `broadcast`, `close_window`

No modelo multi-janela (runner `GlacierDaemon`, sobre `iced::daemon`) cada
janela é um `GlacierUI` **independente** — contexto e estado isolados. Estas três
funções do prelúdio coordenam janelas (nenhuma suspende a corrotina):

- **`open_window(opts)`** — abre uma janela nova. `opts` = string (caminho de
  template) ou tabela:
  ```lua
  open_window("telas/detalhe.gv")
  open_window({
      file = "telas/detalhe.gv",   -- ou component = "nome_registrado"
      title = "Detalhe", width = 460, height = 340,
      data = { url = ctx.api_url, token = ctx.api_token },  -- semeia o contexto da nova janela
  })
  ```
  Os pares de `data` são gravados no contexto do motor da nova janela **antes**
  do `init` — é como passar parâmetros para ela.

- **`broadcast(event, payload)`** — envia uma mensagem para as **outras** janelas
  (não para a própria). `payload` é opcional; uma tabela é serializada em JSON. A
  janela receptora trata em `on_broadcast(event, payload)` (função global), com o
  `payload` já decodificado de volta numa tabela:
  ```lua
  -- janela A (emissora):
  broadcast("project_created", { id = "42", name = "api" })
  -- janela B (receptora):
  function on_broadcast(event, payload)
      if event == "project_created" then ctx.ultimo = payload.name end
  end
  ```
- **`app.emit(event, payload)`** — entrega um evento a **esta** janela (o
  `broadcast` vai às outras). Serve para alcançar o estado **de uma instância** de fora
  dela: um `state { … }` é da instância e um handler global não escreve nele, então quem
  tem o estado **escuta** e quem quer mexer nele emite.
  ```gv
  component(name = Painel) {
    state { aberto = true }
    script """
      function fechar() ctx.aberto = false end
    """
    column(class = painel, on_app_event = fechar()) { … }
  }
  ```
  ```lua
  app.emit("fechar")           -- de qualquer script da janela, sem o pai conhecer o state
  ```
  Só escuta um nó do ramo avaliado; várias instâncias que declaram a mesma ação recebem
  todas, e o `payload` chega como o `value` da ação. Um script que prefira o gancho
  define `function on_app_event(event, payload)`. Em Rust, `Component::on_app_event`.
- **`close_window()`** — fecha a **própria** janela (o motor isolado não conhece
  o próprio `window::Id`; quem fecha é o daemon). Comum logo após um `broadcast`,
  no padrão "janela auxiliar devolve um resultado e some".

- **`minimize_window()` / `restore_window()` / `toggle_minimize_window()`** —
  minimiza, restaura ou alterna a **própria** janela. Para agir sobre outra, mande um
  `broadcast` e chame a função no `on_broadcast` dela. No Wayland, restaurar depende
  de o compositor aceitar `xdg_activation_v1` e de o pedido vir de um clique.

Do lado Rust, os equivalentes são `Context::open_window` / `Context::broadcast`
/ `Context::close_window` / `Context::minimize_window` e o método `Component::on_broadcast`. Veja
[`examples/janelas_glacier`](examples/janelas_glacier).

Quando a janela principal é só um `.gv`, `main_template` poupa o `setup`: ele
registra o arquivo com o nome sem extensão (`views/app.gv` → `app`) e o torna a
tela inicial. `load_stylesheet` e mais componentes não pedem `.main`: são
`link(rel = stylesheet)` e `link(rel = import)` no `resources` (a tabela do que
cada chamada do builder vira no markup está em [`docs/DAEMON.md`](docs/DAEMON.md)).
Sem nenhum dos dois, o `run` abre `./views/app.gv` ou, se ele não
existir, `app.gv`.

```rust
GlacierDaemon::new()
    .main_template("views/app.gv")
    .run()
```

### Erros visíveis: `on_error`

Um erro de runtime no script vira **visível** em vez de sumir num `eprintln!`.
Defina `on_error(msg)` opcional para controlar a mensagem ao usuário (e guardar o
erro técnico); sem ele, o motor promove a mensagem crua a um **toast** automático:

```lua
function on_error(msg)
    ctx.ultimo_erro = msg
    toast({ title = "Erro no script", message = "Algo deu errado.", kind = "error" })
end
```

### Streams: SSE e WebSocket

Ao contrário do `fetch` (one-shot), `sse` e `websocket` são streams de **vida
longa**: NÃO suspendem — registram o stream e devolvem um handle na hora. Cada
evento chama o callback correspondente em `opts` (`on_open`, `on_message`,
`on_error`, `on_close`), que escreve em `ctx` como qualquer ação:

```lua
sse_conn = sse("https://sse.dev/test", {
    on_open    = function() ctx.sse_status = "aberto" end,
    on_message = function(data) ctx.sse_msg = data end,
    on_close   = function() sse_conn = nil end,
})
function fechar() sse_conn:close() end

ws_conn = websocket("wss://echo.websocket.org", {
    on_message = function(data) ctx.ws_msg = data end,
})
ws_conn:send("ping")   -- envia pela conexão viva
```

O callback é uma **função** — closure, upvalue e método de tabela funcionam, e
o handler não precisa ser global nem ter nome:

```lua
local function assinar(canal, destino)
    return sse("https://ex/" .. canal, {
        -- `destino` é um upvalue: a mesma função serve a vários canais.
        on_message = function(data) ctx[destino] = data end,
    })
end
```

Um **nome de função global** (`on_message = "sse_recebeu"`) também é aceito,
como atalho. Prefira a função: o nome obriga o handler a ser global, não fecha
sobre nada, e um nome errado falha em silêncio — o evento chega e não chama
ninguém.

**Encerrando.** `conn:close()` fecha o stream e chama `on_close`. Ao fechar a
janela, os streams caem junto com o motor; para agir na saída (avisar o servidor,
limpar estado), defina a função global `on_destroy()`:

```lua
function on_destroy()
    if sse_conn then sse_conn:close() end
end
```

Roda só quando a janela é descartada de verdade (não ao recolher para a bandeja)
e só para a tela atual; `ctx` não é mais desenhado, mas `fetch` ainda vale, e um
`broadcast(…)` chega às outras janelas (0.185.2).

**Ciclo de vida de tela.** Por padrão um stream vive até a janela fechar, mesmo
que o usuário saia da tela que o abriu. Para prendê-lo à tela, `scope = "screen"`,
abrindo em `on_enter` — o motor o fecha (com `on_close`) ao sair:

```lua
function on_enter()
    conn = sse(ctx.url, { scope = "screen", on_message = function(d) ctx.msg = d end })
end
function on_leave() end   -- opcional; roda ANTES de os streams da tela fecharem
```

`on_enter`/`on_leave` rodam em toda navegação — `navigate`/`navigate_back` do
script e `navigate_to=`/`navigate_back` do markup; não rodam para a tela inicial
(use `init()`). Exemplos: `ciclo_vida_luau` e
`ciclo_vida_rust`.

**Importante:** os streams viram `iced::Subscription`s produzidas por
`GlacierUI::subscription`. O `subscription()` do app precisa incluir
`self.motor.subscription()` — sem isso, nenhuma conexão é aberta. Veja
[`examples/stream_lua`](examples/stream_lua).

---

## Internacionalização e acessibilidade

**i18n.** `{t("chave")}` no markup troca a chave pelo texto do catálogo JSON da **locale ativa**
(a chave `__locale`); escrevê-la troca o idioma ao vivo. O motor **não traduz** — você escreve
um JSON por idioma. Plural (`{t("itens", n=contagem)}`), número (`{num(v, 2)}`) e data
(`{date(v)}`) seguem a locale. Carregue com `GlacierDaemon::locales_dir("locales")` ou
`.locale_json("en", include_str!(…))`; em Luau, o global `i18n`. Ver
[`docs/I18N.md`](docs/I18N.md) — inclusive o que não existe (RTL espelhado, hora, moeda).

**Acessibilidade.** Três atributos em qualquer tag — `role`, `aria_label`, `aria_hidden` —; o
`button` entra na ordem de Tab com anel de foco e Enter/Espaço o acionam; o `.gss` avisa
contraste abaixo do WCAG AA; a feature `a11y` publica a árvore no AT-SPI (só Linux). **Parcial:**
o Orca não foi testado e só o botão ganhou teclado. Ver [`docs/ACESSIBILIDADE.md`](docs/ACESSIBILIDADE.md).

## Estilos `.gss`

Um `.gss` (*glacier stylesheet*) é um arquivo CSS-like que tira estilos repetidos
da markup e os agrupa em **classes**. Aplique com `class="..."`:

```gss
/* Comentários // de linha e de bloco. '#' nunca é comentário (cores ficam intactas). */
.card  { padding: 24; background: #1E1E2E; border_radius: 16; border_width: 1; border_color: #313244; align_x: Center; }
.title { size: 26; bold: true; color: #CDD6F4; }
```

```gv
container(class = card) {
  text(class = title, content = Olá)
}
```

**Precedência (igual à do CSS):**

1. um **atributo inline** no nó sempre vence tudo;
2. um seletor de **id** (`#nome`) vence a classe;
3. classes aplicam da **esquerda para a direita** (`class="a b"` → `b` sobrepõe `a`);
4. um seletor de **tag** (`button`, `card`) é o de **menor** especificidade — abaixo de classe/id/inline;
5. um seletor **composto ou combinado** (`row.x`, `row > text`) fica logo acima
   do tier simples correspondente — ver "Seletores compostos e combinadores" abaixo;
6. estilos **globais** primeiro, depois os **com escopo** do componente.

Especificidade, do mais fraco ao mais forte: **tag < classe < id < inline**, com
cada composto logo acima do seu tier (`row > text` acima de `text`, `row.x`
acima de `.x`).

**Seletor de id.** Além de `.classe`, um bloco `#nome { }` casa o atributo
`id="nome"` do nó e é aplicado **por cima** das classes (mas ainda por baixo do
inline). Bom para estilizar *um* elemento sem inventar uma classe descartável.
Aceita pseudo-estados (`#salvar:hover { }`) e vale dentro de `@media`. A
unicidade não é exigida — vários nós podem compartilhar o mesmo `id`.

```gss
.title  { color: #CDD6F4; }
#hero   { color: #F38BA8; }   /* vence a .title onde id="hero" */
```

```gv
text(id = hero, class = title, content = Olá)
```

**Seletor de tag.** Um bloco `Tag { }` casa elementos pela **tag da markup**, com
a **menor** especificidade (abaixo de classe/id/inline) — bom para *defaults*.
Casa por dois caminhos: o **tipo builtin** do nó (`button`, `column`, `text`, …)
e o **nome de um componente** no seu uso (`card`). Como o componente é
inlinado, um `Card {}` é aplicado como base na **raiz** do template dele. O nome
é normalizado para minúsculo (`Button {}` == `button {}`) e aceita pseudo-estados
(`Button:hover { }`) e `@media`.

```gss
Button { border_radius: 8; }   /* default de todo Button (builtin) */
Card   { padding: 24; }        /* default de todo uso de Card (componente) */
```

> Cuidado com o alcance: uma regra de tag **global** atinge o elemento em
> **todos** os componentes (não é opt-in como a classe). Prefira id/classe quando
> quiser mirar um caso específico. Um componente de template **multi-raiz**
> (`Fragment`) não recebe o underlay de `Card {}` — use uma raiz única.

**Seletores compostos e combinadores.** Os seletores se combinam como no CSS:

| Seletor | Casa |
|---|---|
| `row.p-2` | um `row` com a classe `p-2` |
| `.a.b`, `button#ok` | um nó com as duas classes / um `button` com `id="ok"` |
| `row > text` | um `text` **filho direto** de um `row` |
| `.lista text` | um `text` em **qualquer profundidade** dentro de `.lista` |
| `*` | qualquer nó (especificidade zero, abaixo da tag) |

```gss
row.p-2 > text.r_text { color: var(--fraco); }
.lista > row:hover    { background: var(--realce); }
Card > text           { size: 12; }
```

A especificidade é a do CSS (ids, depois classes e estados, depois tags), e a
regra composta entra na escada logo **acima** do tier simples correspondente:
`row.x` vence `.x`, `row > text` vence `text`, e `#id` simples ainda vence os
dois. O inline continua vencendo tudo. Valem `:estado` (só no **último**
seletor: `row > button:hover`), `@media` e vírgula.

A raiz de um componente responde pelos dois nomes: o do builtin do template e o
do uso, com a classe e o id escritos nele. Então `Card > text` alcança os filhos
da raiz do `card`, e `.lista > Card.destaque` alcança a própria raiz. O
conteúdo de slot tem o **uso** como pai (`Caixa(class = c) { text }` →
`.c > text`).

**Seletores estruturais e funcionais (0.169):** `:first-child`, `:last-child`,
`:only-child`, `:nth-child(an+b)`, `:not(composto, …)` e `:is(a, b)`.

**`@media` no `.gss`.** As sete features aceitas são `min-width`, `max-width`,
`min-height`, `max-height`, `breakpoint`, `platform` e `portrait`; as condições de uma
consulta se combinam com E (o `and` é opcional), e não há `or`, `not` nem
`only screen`. Dentro de `@media` **só a forma com hífen** vale nas numéricas —
`max_width` ali é erro de parse, porque o nome é feature de CSS, não propriedade do
motor. `breakpoint` exige o bloco `@breakpoints`, e `platform` aceita `desktop`, `web`
e `android` (o Android era `"desktop"` até a 0.186). As propriedades que uma folha pode
mudar por faixa incluem `direction` e `columns` — ver
[Responsivo: a tela se reorganiza](#responsivo-a-tela-se-reorganiza).

Fora da gramática, e **erro** de parse em vez de regra ignorada, com o motivo e
a alternativa: os combinadores de irmão (`+`, `~`), `[atributo]` (use uma
classe condicional no `.gv`), `::pseudo-elemento` e `:focus` num ancestral
(`:hover` e `:active` num ancestral valem: `.cartao:hover .titulo`).

Exemplo: uma lista de serviços estilizada só pelo lugar de cada nó, com uma
classe vinda do dado e outra dinâmica num ancestral, em
`examples/seletores` (`cargo run --example seletores`), na versão Luau
(`seletores_luau`) e em `.gv` (`seletores`, `seletores_luau`).

#### `class` no **uso** de um componente (0.69)

O outro extremo da escada. `Card {}` acima é o *default* de todo uso; a `class`
escrita **num** uso mira só aquele, e também aplica na **raiz** expandida:

```gv
card(class = destaque)
```

```gss
.destaque { background: #3B1F1F; }
```

A escada completa, do mais fraco ao mais forte:

```
tag de componente (Card {})  <  tag builtin  <  classe do template  <
classe do USO  <  id do template  <  inline do template
```

Ou seja: **a classe escrita no uso vence as classes do template, e perde para os
atributos inline do template.** É a intuição do CSS — a classe do autor do
componente é um *default*, o atributo que ele cravou inline é uma *decisão*.

> Antes da 0.69 escrever `class` num componente era um **no-op silencioso**: a
> classe era lida, viajava no mapa de props e não pintava nada, sem erro nem
> aviso. Se você contornou isso embrulhando o componente numa `column`, o embrulho pode sair.

Ela aplica **só na raiz**. Para estilizar um nó específico lá dentro, o
componente expõe uma prop com nome próprio — e **todo builtin da lib tem as
suas** desde a 0.89:

```gv
listview(
  ::items = @servicos, ::value = @qual, :selected = @qual,
  item_class = linha, selected_class = linha_ativa,
)

card(title = Servidor, class = destaque, title_class = titulo_card)
```

O sufixo é sempre `_class` e o prefixo nomeia o alvo (`field_class`,
`item_class`, `title_class`, `bar_class`, `head_class`…). Três regras que a
biblioteca inteira segue, e que valem para um componente seu:

1. **A classe injetada entra depois da classe da lib no mesmo nó**, então ela
   redefine o que declara e herda o resto — inclusive os `:hover`.
2. **Num par base/refinamento, o refinamento vem por último**:
   `item_class` primeiro, `selected_class` depois, e o segundo vence no item
   selecionado.
3. **Nó de raiz não ganha prop** — o `class` do uso já o alcança. É por isso que
   o `toolbutton`, cuja raiz *é* o `button`, não tem `button_class`.

A tabela por widget está em [`BUILTINS.md`](BUILTINS.md).

> **Um atributo inline que resolve para vazio cai na classe** (0.89). Um
> `background="{bg}"` no template de um componente vencia a classe mesmo quando
> a prop não vinha — o campo virava `Some("")` e o widget saía sem fundo nenhum.
> É o que permite um template aceitar a cor por prop **e** ter um default por
> classe; o corolário para quem escreve um componente é que o default de uma cor
> vai numa classe, não num `{prop|#aabbcc}` (que resolve sempre, e resolvendo
> sempre vence toda classe).

**Propriedades reconhecidas:** `width`/`w`, `height`/`h`, `padding`, `spacing`,
`align_x`/`align_y`, `background`/`bg`, `border_radius`, `border_width`,
`border_color`, `color`, `text_color`, `size`, `bold`, `hidden`.

Carregue por código (`motor.load_stylesheet("styles/app.gss")` — sempre **global**)
ou declare no template. Um `style` inline é **local ao arquivo** por padrão, e
`style(global = true)` o leva para o app inteiro. Um `link(rel = stylesheet)` é o
contrário: **global**, ou só do componente que o declarou com `scoped = true`:

```gv
link(rel = stylesheet, href = "app.gss")                  // o app inteiro
link(rel = stylesheet, href = "card.gss", scoped = true)  // só este componente
style {
    .only_here { color: red; }
}
style(global = true) {
    .card  { padding: 24; background: #1E1E2E; border_radius: 16; }
}
```

Veja [`examples/estilos`](examples/estilos) (arquivo + `link`),
[`examples/estilos_escopados`](examples/estilos_escopados) (`link` com `scoped`) e
[`examples/estilos_inline`](examples/estilos_inline) (bloco `style`).

### Pseudo-estados: `:hover` / `:focus` / `:active` / `:disabled`

Uma classe pode declarar overlays por pseudo-estado — cada bloco sobrescreve só os
campos que declara, por cima da regra base (igual ao CSS):

```gss
.btn          { background: #313244; color: #CDD6F4; border_radius: 8; }
.btn:hover    { background: #45475A; }
.btn:active   { background: #1E1E2E; }
.btn:disabled { background: #181825; color: #6C7086; }
```

Cada pseudo-estado é mapeado para o `Status` nativo do widget do iced — nada de
rastrear hover manualmente. **Cobertura atual:**

- **`button`** — `:hover`/`:active`/`:disabled` completos (requer uma `color` base na classe).
- **`textinput`** — `:hover`/`:focus`/`:disabled` completos.
- **`Select`** — só `:hover` (o `pick_list` do iced não tem `Status::Disabled`).
- **`checkbox`/`toggle`** — só o atributo `disabled` (usam o visual padrão do tema).

Veja [`examples/pseudo_estados`](examples/pseudo_estados).

### Aninhamento, `@theme` e modo estrito (0.169)

```gss
:root { --bg: #0A0E14; --tx: #E6EDF3; --hover: #1F2630; }
@theme { background: var(--bg); text: var(--tx); primary: #58A6FF; danger: #F85149; }

.btn {
  padding: 8 15;
  font_weight: 600;
  box_shadow: 0 2 8 #00000055;
  &:hover    { background: var(--hover); }   /* .btn:hover */
  &--primary { background: #238636; }        /* .btn--primary (BEM) */
  .icone     { size: 12; }                   /* .btn .icone */
}
```

- **Propriedades novas:** `box_shadow`, `font_weight`, `font_style`,
  `line_height` (fator ou `px`), `display: none` (no lugar do `hidden`,
  depreciado) e `visibility: hidden` (some, mas guarda o lugar e o estado). `bold`/`font_weight` mudam só o peso, mantendo a família; `font:
  mono` usa a `app(mono_font = "…")`.
- **`@theme`** tira a paleta do tema do próprio `.gss` e vence um
  `link(rel = theme)`.
- **Propriedade desconhecida** é ignorada com aviso `arquivo:linha` e a grafia
  certa quando o engano é hífen × sublinhado; com `app(gss_strict = true)` (ou
  `glacier check --strict`) é erro.
- **Cor (padrão desde a 0.171):** `color` é a cor do conteúdo em todo widget, e
  `background` o fundo — inclusive no `button`, onde o `color` antigo era o fundo.
  `app(gss_color = legacy)` (depreciado) volta ao sentido antigo;
  `glacier fmt --migrate-color` converte.

Exemplo: [`examples/linguagem_gss`](examples/linguagem_gss).

---

## Responsivo: a tela se reorganiza

Desde a 0.187 a janela muda o layout, e há **duas ferramentas para dois casos**.
Usar a errada é o que faz um app responsivo ter três cópias do mesmo conteúdo.

| caso | ferramenta | onde |
|---|---|---|
| **mesma árvore, rearranjada** — cartões lado a lado viram pilha, a barra lateral desce, uma grade 3→2→1 | `flow`, `direction`, `columns`, `display: none` | `.gss` |
| **o espaço do componente**, e não o da janela — um cartão numa coluna estreita de uma janela larga | `container: true` e `@container (max-width: 480)` | `.gss` |
| **estrutura diferente de verdade** — barra lateral × gaveta com hambúrguer, mestre-detalhe × pilha | `if @media.is("mobile")` | `.gv` |

A ordem de uso é essa: **`flow` primeiro, o `.gss` depois, o `if` por último.** O
`.gss` não troca a árvore — quem precisa de outra árvore escreve no `.gv`; quem
precisa só de outra ordem duplica markup à toa, e os ramos se separam com o tempo.

### Rearranjo no `.gss`

```gss
.shell   { direction: row; spacing: 16; }
.cartoes { columns: 3; spacing: 12; }

@media (max-width: 720)  { .shell { direction: column; } }
@media (max-width: 1024) { .cartoes { columns: 2; } }
@media (max-width: 600)  { .cartoes { columns: 1; } }
```

`direction: row|column` troca o eixo de um `row`/`column` (só neles). `columns` é o
`columns` de um `grid`. **O atributo inline no nó vence a folha**, então um grid que
quer ser responsivo não escreve `columns =` no markup — e os atributos presos ao eixo
não acompanham a troca: `align_x` continua `align_x`, como no CSS.

### Faixas com nome: `@breakpoints`

Os limites moram num lugar só, e não se repetem em cada `if`:

```gss
@breakpoints {
  mobile:  0 600;
  tablet:  600 1024;
  desktop: 1024;
}

@media (breakpoint: mobile) { .shell { direction: column; } }
```

Sem o bloco, valem esses três (`mobile`/`tablet`/`desktop`, 600 e 1024). Declarar
**substitui** o conjunto inteiro. As faixas são `[min, max)` — 600 pertence ao
`tablet`, nunca aos dois. O mesmo conjunto alimenta o `.gv`, o Luau e a folha, então
`.gv` e `.gss` não discordam na fronteira.

### Estrutura no `.gv`: `@media`

`media` é prefixo reservado (como o `app` de `@app.x`), e entra em qualquer expressão:

| escrita | valor |
|---|---|
| `@media.width` / `@media.height` | a janela, em px lógicos |
| `@media.between(a, b)` | bool; faixa `[a, b)` |
| `@media.is("mobile")` | bool; a faixa do `@breakpoints` |
| `@media.portrait` | bool; altura maior que largura |
| `@media.platform` | `"desktop"`, `"web"` ou `"android"` |

```gv
if @media.is("mobile") {
  column { Menu() Conteudo() }
} else if @media.is("tablet") {
  row { MenuIcones() Conteudo() }
} else {
  row { Menu() Conteudo() Painel() }
}

PainelDetalhe(if = !@media.is("mobile"))
grid(:columns = @media.width < 600 ? 1 : 3) { … }
```

Redimensionar **não** reavalia a cada pixel: o motor só refaz a árvore quando a
mudança cruza um limiar — os do `.gss` e os extraídos das expressões do próprio
`.gv`. Uma leitura crua (`text("{@media.width} px")`) não tem limiar a vigiar, então
reavalia a cada resize; o `glacier check` acusa com `arquivo:linha` e sugere
`between`/`is`.

Duas coisas que a troca de ramo leva embora:

- **Estado de widget solto.** O ramo sai da árvore inteira: texto digitado num campo
  sem vínculo, scroll, foco, aba aberta. O que precisa sobreviver mora numa chave
  (`::value = @x`, `state { … }`).
- **Identidade de instância.** Um componente que aparece nos dois ramos com o mesmo
  nome **não** é a mesma instância — o `state` é por caminho do nó. Dê `key`.

### O espaço do componente: `@container`

```gss
.painel { container: true; width: fill; }
@container (max-width: 480) { .cartao { direction: column; } }
```

O mesmo cartão empilha no painel estreito e se deita no largo, na mesma janela. No `.gv`, para
quando a estrutura muda, `@container.width` e `@container.between(a, b)`. O container precisa de
`width: fill` ou de um número. Ver [`docs/LINGUAGEM.md`](docs/LINGUAGEM.md) e
[`examples/container`](examples/container).

### Plataforma e área segura

Plataforma decide o que é **da plataforma**; tamanho decide o rearranjo. Um tablet
Android e uma janela estreita no desktop são casos de tamanho.

```gss
@media (platform: android) { .titulo { size: 20; } }
```

`platform = "desktop"|"web"|"android"` vale em qualquer nó do `.gv`, e `@media.platform`
vale em expressão; no Luau, `media.platform`. Antes da 0.187 o Android caía em
`"desktop"` e herdava o cromo de desktop.

O app android é desenhado **por trás** das barras do sistema. A tag resolve isso com
os insets reais (status, navegação ou gesto, notch, teclado — atualizados em rotação):

```gv
safearea(top = true, bottom = true) {
  column(class = shell) { … }
}
```

`top`/`right`/`bottom`/`left` escolhem os lados que recebem o inset; nenhum ligado é
nenhum padding. Fora do Android os insets são zero, então a tag é inofensiva e o mesmo
markup serve as três plataformas. No `.gss`, os mesmos valores saem de
`--safe-top`/`--safe-right`/`--safe-bottom`/`--safe-left` sem declarar nada.

**Conferir sem abrir janela** — várias medidas numa corrida só:

```bash
glacier test --layout 400x800,768x900,1280x820
```

Para **ver** a tela numa largura, `glacier preview views/app.gv --size 400x800` grava um PNG
(ver [Prévia](#prévia-glacier-preview)).

Exemplo completo (shell que empilha, grade 3→2→1, `safearea`, um campo ligado que
sobrevive à troca): [`examples/responsivo`](examples/responsivo). A referência da
linguagem está em [`docs/LINGUAGEM.md`](docs/LINGUAGEM.md), seção *Responsivo*.

---

## `link(rel = "…")` e temas

O `link` declara um recurso externo; `rel` escolhe o tipo:

| `rel` | O que faz | Atributos |
|---|---|---|
| `stylesheet` (padrão) | carrega um `.gss` **global**, ou só do componente com `scoped = true` | `href`, `scoped` |
| `import` / `component` | carrega outro template (igual a `import`); `href = "@lib/…"` vem de uma [biblioteca](#bibliotecas-de-ui) | `href`, `as`/`name` |
| `data` | faz merge de um JSON no contexto | `href`, `as`/`name` |
| `theme` | aplica uma paleta como `iced::Theme` | `href` |

```gv
link(rel = stylesheet, href = "styles/estilos.gss")
link(rel = import, href = "templates/perfil_card.gv", as = PerfilCard)
link(rel = data, href = "data/equipe.json", as = app)  // {app.campo}, each @app.lista as item
link(rel = theme, href = "styles/theme.json")
```

**Tema** — um JSON de cores hex aplicado como `iced::Theme`:

```json
{ "name": "Mocha", "background": "#181825", "text": "#CDD6F4",
  "primary": "#89B4FA", "success": "#A6E3A1", "danger": "#F38BA8" }
```

Ligue-o na `application` via `motor.theme()` (devolve `Theme::Dark` se nenhum foi
carregado) — também resolve o "fundo branco" padrão do `iced`:

```rust
iced::application(App::new, App::update, App::view)
    .theme(|app| app.motor.theme())
    .run()
```

Como os `import`, os `link`/`style`/`script` podem ficar no topo do
arquivo, como irmãos da raiz, e não renderizam nada.

---

## Estilos builtin (QStyle-like)

Quatro estilos prontos em [`glacier_ui::style`](src/style.rs) — o análogo dos
`QStyle` do Qt (`Fusion`, `windowsvista`, …): **`FROST`** (claro nativo),
**`FUSION`** (claro cinza), **`FUSION_DARK`** (escuro azul) e **`PHANTOM`**
(escuro grafite). Cada um é uma `const Style` com **paleta** (vira o
`iced::Theme` do app) + **GSS de regras de tag** (`Button { }`, `Select { }`,
com pseudo-estados), instalado como *underlay* — abaixo de qualquer `.gss` do
app, então classes, ids, atributos inline e `link(rel = theme)` continuam
vencendo, exatamente como um stylesheet vence o QStyle no Qt.

```rust
use glacier_ui::{style, GlacierDaemon};

GlacierDaemon::new()
    .style(style::FUSION_DARK)   // default de TODAS as janelas (QApplication::setStyle)
    .main(|motor| { /* como sempre */ })
    .run()
```

Num app de janela única, `motor.set_style(&style::FUSION)?`. Para trocar em
runtime (o combo "Style:" do Widget Gallery do Qt), duas ações builtin — nenhum
código de componente envolvido:

```gv
button("Escuro", on_click = "style:fusion-dark")
select(::options = @estilos, ::value = @glacier_style, on_change = "style:set")
```

O nome do estilo ativo fica no contexto em `glacier_style`
(`style::CONTEXT_KEY`), e o GSS de cada estilo publica a paleta como variáveis
(`var(--primary)`, `var(--surface)`, `var(--border)`, …) para o `.gss` do app.
Um app também pode declarar o próprio `const Style { … }` e passá-lo aos mesmos
pontos. Demo completa: `cargo run --example galeria_estilos`.

---

## Toasts e diálogos (em Rust)

**Toasts** — notificações efêmeras empilhadas no canto, dispensadas sozinhas após
alguns segundos (ou pelo "×"):

```rust
ctx.show_toast(ToastSpec::success("Serviço publicado."));
ctx.show_toast(ToastSpec::warning("Fica 10s.").with_title("Custom").with_duration(Duration::from_secs(10)));
```

Requer `GlacierUI::toast_subscription(...)` no `subscription()` do app — sem ele,
os toasts só fecham no "×". Veja [`examples/toasts`](examples/toasts).

**Diálogos** — modais estilo `QMessageBox` (informação, aviso, erro, pergunta,
confirmação), sobrepostos pelo motor:

```rust
ctx.show_dialog(DialogSpec::error("Falha no deploy", "Porta 8080 já em uso."));
ctx.show_dialog(
    DialogSpec::confirm("Excluir projeto", "Essa ação não pode ser desfeita.")
        .with_detail("3 serviços serão removidos.")
        .with_button(DialogButton::discard("excluir_confirmado")),
);
```

Os botões despacham ações (`"ok"`, `"yes"`, `"no"`, `"cancel"`, ou a ação
customizada) roteadas ao `update` — o motor já fechou o diálogo antes. Veja
[`examples/dialogs`](examples/dialogs). (Da camada Luau, use `confirm(opts)`.)

---

## Drag-and-drop: listas reordenáveis

Um `each` com `on_reorder` + `reorder_key` vira uma lista reordenável por
arrasto: arraste pelo elemento marcado `dragHandle="true"`. Ao soltar, `on_reorder`
entrega a nova ordem (array JSON dos valores de `reorder_key`). Durante o arrasto,
o item agarrado recebe `{t.__dragging} = "true"` para destacá-lo:

```gv
each @tarefas as t (on_reorder = reordenar(), reorder_key = id) {
  row(if = @t.__dragging, background = #434C5E, border_color = #88C0D0, ...) {
    text(content = "⋮⋮", drag_handle = true, cursor = grabbing)
    text(content = @t.nome, width = fill)
  }
  row(else, background = #3B4252, ...) {
    text(content = "⋮⋮", drag_handle = true, cursor = grab)
    text(content = @t.nome, width = fill)
  }
}
```

Requer `self.motor.subscription()` no `subscription()` do app (carrega o listener
global de "soltar o mouse" que encerra o drag). Veja
[`examples/lista_reordenavel`](examples/lista_reordenavel).

---

## Ações built-in

Algumas ações de `on_click`/`on_press` são tratadas pelo motor, sem código no
componente:

| Ação | Efeito |
|---|---|
| `clipboard:chave` | copia o valor de contexto `chave` para a área de transferência |
| `window:minimize` | minimiza a janela |
| `window:maximize` | alterna maximizar/restaurar (alias `window:toggle_maximize`) |
| `window:close` | fecha a janela |
| `window:drag` | inicia o arraste — use em `on_press` de uma região da barra de título |
| `window:resize:dir` | inicia o redimensionamento — `dir` ∈ `n,s,e,w,ne,nw,se,sw` |
| `audio:toggle:nome` | toca/pausa o `audio(name = "nome")` (também `audio:play:`, `audio:pause:`, `audio:stop:`) |
| `video.toggle("nome")` | toca/pausa o `video(name = nome)` (também `play`, `pause`, `stop`, `toggle_mute`, `skip`, `seek`, `volume`, `volume_by`, `speed`, `speed_by`, `select`, `next_audio`, `toggle_subtitles`) |
| `window.toggle_fullscreen()` | entra e sai da tela cheia (também `window.fullscreen()` e `window.exit_fullscreen()`); o estado fica em `@glacier_window_fullscreen` |

Permitem montar uma barra de título customizada para uma janela sem decorações
(`decorations: false` nas `window::Settings`):

```gv
row(width = fill, on_press = "window:drag") {
  text(content = "Meu App")
}
button("—", on_click = "window:minimize")
button("✕", on_click = "window:close")
```

O `window:maximize` só **alterna**; para o botão refletir o estado, o daemon mantém
`glacier_window_maximized` (`"true"`/`"false"`) no contexto de cada janela,
atualizado a cada resize — inclusive quando a WM maximiza (Super+↑, snap):

```
if @glacier_window_maximized {
  button("❐", on_click = window:maximize)
} else {
  button("▢", on_click = window:maximize)
}
```

---

## Hot-reload

Recursos carregados de arquivo são recarregados quando mudam em disco: **templates**
(inclusive `import`/`link` novos), **stylesheets `.gss`**, **dados**
(`link(rel = data)`), **tema** e a **lógica Luau** de um `script(src)`. Ligue a
subscription:

```rust
fn subscription(&self) -> iced::Subscription<EngineMessage> {
    GlacierUI::reload_subscription(std::time::Duration::from_millis(500))
}
```

Edite o `.gv`, o `.gss`, o JSON, o tema ou o `.luau` e veja a UI atualizar sem
recompilar. Só a lógica em Rust exige um novo build.

---

## Prévia (`glacier preview`)

Desenha uma tela ou um componente num PNG, sem abrir janela, com as folhas, o tema, as fontes
e as bibliotecas do app:

```bash
glacier preview views/components/cartao.gv --prop titulo="Vendas" --size 360x240
glacier preview views/app.gv --screen login --cursor 200,140   # com o mouse no botão
glacier preview views/app.gv --size 360x640,1280x820 --locale pt-BR,en   # quatro imagens
```

`glacier tree`, com as mesmas opções, escreve em texto (ou `--json`) o que a tela oferece: papel,
nome, valor e ação de cada nó, o que ficou sem nome e o que ficou sem área.

Os dados de exemplo podem ficar em `cartao.preview.json`, ao lado do `.gv`:

```json
{ "size": [360, 240], "props": { "titulo": "Vendas" }, "ctx": {}, "state": { "aberto": true } }
```

Os scripts do app **não rodam**, a menos de `--run`: uma prévia refeita a cada salvamento não
pode conectar num servidor nem gravar arquivo. É um quadro só, do renderizador de software; não
mostra animação, menus nem diálogos abertos. As opções estão em `glacier docs previa`.

No VS Code, o botão **Abrir prévia** na barra de um `.gv` mostra a imagem ao lado e a refaz ao
salvar. Em Rust, `GlacierUI::screenshot` devolve os pixels de qualquer tela registrada.

---

## Rede e async em Rust

Além da camada Luau, um `Component` pode disparar I/O por **efeitos** e receber
fluxos por **subscriptions**.

**Efeitos pontuais** — dentro do `update`, `ctx.perform(future)`. Ao completar,
os pares `(chave, valor)` são mesclados no contexto e a UI reavalia. O
`EffectOutcome` também carrega um **toast** opcional:

```rust
fn update(&mut self, action: &str, _v: Option<&str>, ctx: &mut Context) {
    if action == "salvar" {
        ctx.perform(async {
            match salvar_no_servidor().await {
                Ok(_)  => EffectOutcome::data(vec![("salvo".into(), "true".into())])
                    .with_toast(ToastSpec::success("Salvo.")),
                Err(e) => EffectOutcome::toast(ToastSpec::error(format!("Falha: {e}"))),
            }
        });
    }
}
```

Para isso, `dispatch` devolve `iced::TaskEngineMessage` — repasse-a no `update`
da app (`self.motor.dispatch(&msg)`).

**Fluxos contínuos** — implemente `Component::subscription` devolvendo uma
`iced::Subscription` que emita `EngineMessage::ContextPatch(pares)`. O motor agrega
tudo em `GlacierUI::subscription`, que você liga à app. Cada item recebido mescla
no contexto e reavalia — sem escrever `match` de mensagens.

```rust
fn subscription(&self) -> iced::Subscription<EngineMessage> {
    Subscription::batch([
        self.motor.subscription(),                                    // rede/streams dos componentes
        GlacierUI::reload_subscription(Duration::from_millis(500)),   // hot-reload
    ])
}
```

---

## Referência da API

### `GlacierUI`

| Método | Descrição |
|---|---|
| `new()` | cria um motor vazio. |
| `register(Box<dyn Component>)` | registra um componente (UI + comportamento + `children()` em cascata). |
| `register_component(name, path)` | registra de um arquivo; liga o comportamento Luau se houver `script`. |
| `load_stylesheet(path)` | carrega/recarrega um `.gss` **global** e reavalia tudo. |
| `theme()` | o `iced::Theme` do `link(rel = theme)`, ou `Theme::Dark`. |
| `dispatch(&EngineMessage)` | roteia a mensagem, aplica navegação/reload/patch e devolve uma `iced::Task` com os efeitos. |
| `subscription()` | agrega as `Component::subscription` (rede, streams, drag) numa `iced::Subscription`. |
| `set_initial_screen(name)` | define a tela ativa inicial e limpa o histórico. |
| `navigate_to(name)` / `navigate_back()` | navegação imperativa. |
| `render_current()` / `render(name)` | renderiza a tela ativa / um componente. |
| `define_data(k, v)` / `get_data(k)` | manipulam o contexto por fora. |
| `reevaluate_all()` / `check_reload()` | reavalia tudo / recarrega arquivos alterados. |
| `reload_subscription(period)` / `toast_subscription(period)` | subscriptions de hot-reload / expiração de toasts. |

### `EngineMessage`

```rust
pub enum EngineMessage {
    UiClick(String),                                   // on_click
    UiInputChanged { action: String, value: String },  // onChange
    Navigate(String),                                  // navigateTo
    NavigateBack,                                      // navigateBack
    FileChanged(String),                               // tick do hot-reload
    ContextPatch(Vec<(String, String)>),               // subscriptions -> contexto
    EffectOutcome(EffectOutcome),                      // efeito async: patch + toast
    UiSubmit { action: String, next_focus: Option<String> }, // Enter num formControl
    // ... DragStart/DragHover/DragEnd (drag-and-drop), UiEditorAction (TextArea),
    //     LuauStream / LuauTimer (streams e timers da camada Luau)
}
```

### Tipos de apoio (re-exportados na raiz do crate)

- `GlacierApp` — trait com `bootstrap()` (atalho para `iced::application`).
- `Template::File(String)` | `Template::Inline(String)`.
- `Context` — `get`, `set`, `set_var`, `navigate_to`, `navigate_back`, `perform`, `show_toast`, `show_dialog`, `close_dialog`.
- `EffectOutcome` — `::data(...)` / `::toast(...)` / `.with_toast(...)`.
- `ContextVar::new(key, value)` · `Nav::To(String)` | `Nav::Back`.
- `FormBuilder` / `Form` / `FormControl` / `Validator` (ver [Formulários](#formulários-reactive-forms)).
- `DialogSpec` / `DialogButton` / `DialogIcon` / `ButtonRole` (ver [Diálogos](#toasts-e-diálogos-em-rust)).
- `ToastSpec` / `ToastKind`.
- `iced` re-exportado como `glacier_ui::iced` (e `Element`, `Task`, `Subscription`, `font`, `Point`, `Size`, `window`).

### Globais da camada Luau

| Global | Assinatura | Suspende? |
|---|---|---|
| `ctx` | tabela = contexto do motor (ler/escrever `{chave}`) | — |
| `value` | texto do `on_change` (1º arg das ações de input) | — |
| `fetch(url, opts?)` | HTTP → `{ ok, status, body, error }` | **sim** |
| `sse(url, opts)` | abre SSE, devolve handle `{ :close() }` | não |
| `websocket(url, opts)` | abre WS, devolve handle `{ :send(t), :close() }` | não |
| `after(ms, fn)` | timer único, devolve handle `{ :cancel() }` | não |
| `every(ms, fn)` | timer repetitivo, devolve handle `{ :cancel() }` | não |
| `viewport()` | `{ width, height }` | não |
| `media.width` / `.height` / `.platform` / `media.is(nome)` / `.breakpoints` | o viewport e as faixas do `@breakpoints` — a mesma fonte do `@media` do `.gv` (só leitura) | — |
| `app.emit(evento, carga?)` | entrega a **esta** janela; um nó escuta com `on_app_event = acao()` | não |
| `toast(opts)` | notificação efêmera | não |
| `confirm(opts)` | diálogo modal | não |
| `navigate(tela)` / `navigate_back()` | navegação | não |
| `storage.get/set/remove` | persistência local em JSON | não |
| `date.today/now/add/diff/format/…` | data e hora sobre strings ISO | não |
| `json.encode/decode/array` | (de)serialização JSON | não |
| `i18n.t/num/date/set_locale/locale/available/load` | traduz, formata e troca a locale ativa (`__locale`) — [`docs/I18N.md`](docs/I18N.md) | não |
| `audio.play/pause/toggle/stop/seek/volume/position/duration/playing/error` | controla um `audio(name = "…")` (feature `audio`) | não |
| `video.play/pause/toggle/stop/seek/set/select/add_subtitle/state/tracks/available` | controla um `video(name = "…")` (feature `video`) | não |
| `fullscreen_window(on?)` | tela cheia da própria janela: `true` entra, `false` sai, sem argumento alterna | não |
| `require(mod)` | importa uma biblioteca `.luau` | não |
| `on_error(msg)` | hook opcional de erro de script | — |

#### Estender a camada Luau com funções Rust

O motor não traz banco de dados, cofre de segredos nem SDK — cada app quer o
seu. A ponte é `GlacierDaemon::lua_extension` (ou `glacier_ui::register_lua_extension`):
um closure `Fn(&mlua::Lua) -> mlua::Result<()>` que roda em **cada VM Luau
nova** (uma por componente com `script`, em qualquer janela), depois dos
globais do motor e antes do script do usuário. O `mlua` é re-exportado como
`glacier_ui::mlua`, então o app não precisa fixar uma versão própria.

```rust
GlacierDaemon::new()
    .lua_extension(|lua: &glacier_ui::mlua::Lua| {
        let agora = lua.create_function(|_, ()| {
            Ok(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs())
        })?;
        lua.globals().set("agora_unix", agora)   // → `agora_unix()` no `script`
    })
```

O exemplo [`sqlite_crud`](examples/sqlite_crud) leva isso ao fim: um global
`sqlite` com `connect(path)` devolvendo uma conexão (`:execute`, `:query`,
`:begin`/`:commit`/`:rollback`, `:last_insert_id`, `:close`), e um CRUD de
tarefas escrito só no `script`.

---

## Exemplos

Todos em [`examples/`](examples), rodáveis com `cargo run --example nome`.

| Exemplo | Demonstra |
|---|---|
| `contador` | `Component` básico com estado e cliques (Rust). |
| `contador_macro` | comportamento embutido via `script` Luau + `style` inline. |
| `contador_externo` | `script(src = "...luau")` externo; `on_change` num input define o passo. |
| `perfil` | inputs, `import` de um cartão, `image` circular e `ContextVar`. |
| `lista` | `foreach` sobre JSON com um componente (`import`) por item. |
| `lista_reordenavel` | drag-and-drop: `on_reorder`/`reorder_key`/`drag_handle`. |
| `condicional` | `if`/`else` (verdade pelo tipo e comparação). |
| `verdade_pelo_tipo` | a regra de verdade da 0.172: texto digitado (`0`, `false`) é verdadeiro, bool/número/lista pelo tipo, e a armadilha de gravar a palavra. |
| `aninhado` | componente dentro de outro via `children()`, roteamento por namespace. |
| `navegacao` | múltiplas telas, histórico e `navigate_to`/`navigate_back` declarativos. |
| `navegacao_luau` | navegação decidida pelo script (`navigate` após validar); `GlacierApp::bootstrap`. |
| `formulario_login` | `FormBuilder`/`FormControl`: validação, Enter para submeter/avançar. |
| `estilos` | `.gss` de arquivo (global + escopado via `link`), classes e tema. |
| `estilos_inline` | classes `.gss` inline e escopadas via bloco `style`. |
| `biblioteca` | uma biblioteca de UI só de markup, importada por `@ui-kit/…`; apague `libs/ui-kit` para ver o aviso no lugar do componente. |
| `estilos_escopados` | `link(rel = stylesheet, …, scoped = true)`: dois componentes com a mesma classe `titulo`, cada um com a sua folha ao lado do `.gv`. |
| `pseudo_estados` | `:hover`/`:focus`/`:active`/`:disabled` em Button/TextInput/Select. |
| `galeria_estilos` | estilos builtin (`style::FUSION`, …) com troca em runtime via `style:set`. |
| `dialogs` | diálogos modais estilo QMessageBox (Rust). |
| `toasts` | toasts info/sucesso/aviso/erro, com título e duração customizados. |
| `fetch_luau` | chamada HTTP (`fetch`) do Luau, async via corrotina. |
| `imports_luau` | `require` de bibliotecas Luau (client de rede + utilitários). |
| `robustez_luau` | timers (`after`/`every`), `storage`, `viewport`, tabelas em `ctx`, `on_error`. |
| `stream_lua` | streams de vida longa: SSE + WebSocket a partir do Luau. |
| `sqlite_crud` | **o app registra funções Rust na camada Lua** (`GlacierDaemon::lua_extension`): uma ponte SQLite completa (`connect`/`execute`/`query`/`begin`/`commit`/`close`) e um mini-CRUD que a usa inteiramente do `script`. |
| `spinbox` | o builtin `spinbox`: campo numérico com degraus, nas duas formas do Qt. |
| `timepicker` | `dateedit`/`timeedit`/`datetimeedit`: edição por seções, sem uma linha de código do app. |
| `data_hora_luau` | os mesmos campos com `on_change`, **inteiramente controlados por Luau** — validação e regras no script (sobre o global `date`), zero lógica em Rust. |
| `componentes_locais` | `component(name = "…")` no `resources`: declarar um componente na própria tela, com a forma de arquivo (`import`) ao lado para comparar. |
| `area_de_trabalho` | `surface` (ícones e um bloco na mesma grade, laço, `Ctrl`+clique), `draggable`/`dropzone`, `commit_on_blur` e `lazy_import`. |
| `onda9` | o ponteiro preso: `splitter` (a alça de coluna aplicada a um container), `rangeslider`, `tumbler`, `swipeview`/`pageindicator`, `delaybutton`, `rubberband`, `sizegrip` e os dois do teclado — `shortcut` e `shortcutinput`. Um habilitador (`src/grip.rs`) e nove widgets. |
| `onda9_luau` | a **mesma tela** em Luau, e o que ela mostra é uma ausência: nenhuma API nova. A Onda 8 custou quatro globais ao script porque um diálogo *suspende*; um arrasto escreve numa chave, e o Luau já escrevia chaves. |
| `onda7` | o canvas e os sete que saem dele: `dial`, `gauge`, `lcdnumber`, `sparkline`, `linechart`, `barchart` e `piechart`/`donut`. O `canvas` ficou como **capacidade** do motor, não como tag — o app continua escrevendo markup. |
| `onda7_luau` | a **mesma tela** em Luau, e com uma diferença que só ela mostra: um `every(1000, …)` faz o painel andar sozinho — relógio, CPU e latência — sem que nenhum dos sete widgets saiba que existe um temporizador. |
| `grade_virtual` | cinco mil cartões num `flow(virtualize = …, item_width = …)`: só os visíveis são montados, e as colunas seguem a largura |
| `onda6` | a grade: `grid` (colunas medidas), `flow`, `tableview`/`tableheader` (ordenação, seleção simples e múltipla, colunas arrastáveis), `treeview` e `columnview`. Uma medição, seis widgets. |
| `onda6_luau` | a **mesma tela** em Luau — e é onde a diferença entre as duas linguagens mais aparece: as três estruturas que a tela passa aos widgets (linhas, colunas e uma árvore de três níveis) são tabelas literais aqui e `serde_json::json!` do outro lado. |
| `onda5` | o conteúdo que sai da tela e entra no widget: `tabs` (barra **mais** página), `popover`/`popup`, `autocomplete`, `drawer` e o `calendar_popup` do `dateedit`. |
| `onda5_luau` | a **mesma tela** sem `impl Component`. Mostra que nenhum dos seis widgets pede script — e que `date.today()` é uma linha onde o Rust precisa de vinte. |
| `onda4` | os widgets que têm **função**: `pagination`, `listview` (seleção simples e múltipla), `accordion`/`toolbox`, `buttonbox`, `maskedinput`, `rating` e o `decimals` do `spinbox`. O `.gv` não tem uma cor — tudo em `app.gss`, inclusive os nós de dentro dos builtins. |
| `onda4_luau` | a **mesma tela**, sem `impl Component`: o `main.rs` só registra o `.gv` e todo o comportamento vive em `scripts/app.luau`. Lado a lado com o `onda4`, mostra que nenhum dos sete widgets pede script. |
| `onda3` | o calendário: `calendar`, `monthyearpicker` e `daterangepicker` são a **mesma** primitiva — e a prop `today` saindo de `date.today()`. |
| `onda2` | os recipientes que o `slot` destrancou: `groupbox`, `frame`, `card`, `toolbutton`, `toolbar`/`statusbar` e `tabbar`. |
| `onda1` | `slider`, `space`, `radio`/`radiogroup` e `avatar` — e a diferença entre primitiva (o app grava a chave) e builtin (o widget grava). |
| `linguagem_expressoes` | a linguagem de expressão da 0.169: `&&`/`\|\|`/`!`, comparação numérica, `in`, `is empty`, ternário, `class:x = expr` e `if`/`else` curto e de bloco. |
| `linguagem_props` | props com tipo (`string`, `bool`, `number`, `list`); troque um literal para ver o erro de tipo na janela. |
| `linguagem_ocupado` | `app(busy_buttons = true)`: o botão desabilita sozinho durante um diálogo e um `fetch`; `busy = false` num nó. |
| `tela_tipada` | `type`, `nome: T` em `props` e `state`, `T? = null` e um tipo que vem do Luau. |
| `players` | o `videoplayer` e três players de outra personalidade, feitos com as mesmas peças (`--features video`). |
| `consulta` | `queries` no ViewModel: carregando, erro, recarga e descarte da resposta velha, contra um servidor local. |
| `video` | um vídeo na janela, com faixas, legenda, volume e tela cheia (`--features video`, pede a libmpv). |
| `derivados` | `each … (key = id)` com `state` por item, `match` e `computed`. |
| `linguagem_frentes` | a linguagem da 0.170: `:`/`::` (uma via e vínculo), ação sempre chamada, `state` por instância num componente importado, slot com reserva, botão ocupado com `submit` e `busy_release = toast`, contexto tipado. |
| `linguagem_gss` | GSS da 0.169: aninhamento com `&`, `:not()`/`:is()`, `font_weight`, `line_height`, `box_shadow`, `@theme` e `gss_strict`. |
| `container` | `@container`: o mesmo cartão em dois painéis da mesma janela, cada um com o arranjo do espaço que tem. |
| `responsivo` | a 0.187 inteira: shell que empilha pelo `direction` do `.gss`, grade 3→2→1 por `@breakpoints`, `if @media.is(…)` com estrutura diferente por faixa, `safearea`, e um campo ligado que sobrevive à troca de ramo. |
| `gpui_kit_luau` | a fase gpui-kit em Luau: `command` (paleta com Ctrl+K, filtro por palavras, `on_select`), `alert` dirigido pelo script com "×", `descriptionlist` da ficha do serviço e `kbd` nos atalhos. |

---

## Publicação no crates.io

```bash
cargo login             # token de https://crates.io/settings/tokens
cargo publish --dry-run # valida o empacotamento
cargo publish           # publica glacier-ui
```

---

## Licença

Licenciado sob **MIT OR Apache-2.0**, à sua escolha.
