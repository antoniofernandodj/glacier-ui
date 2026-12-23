# Glacier View — VS Code extension

Language support for **Glacier View**, the markup of `glacier-ui` (`.gv`): blocks —
`tag(class = nome) { filhos }`, no closing tags.

Highlighting, links, go-to-definition and the props diagnostics all work on `.gv`.
The engine reads a `.gv` by desugaring it to an internal XML; the extension does the
same (see `gv-shadow.js`), with every position mapped back to the file you see — so
`on_click = salvar`, `:value = preco`, `class = nome` and `script(src = "…")` link to
what they name. The reading is tolerant of half-typed code. Tag completion and
auto-closing are gone with the XML spelling they served.

## Features

- **`viewmodel { … }`** — a lógica (ViewModel) de um componente, em Luau normal, com chaves como delimitador:
  highlighted as Luau, read raw by the extension, F12 on `@name` / `::value = @name` jumps to its declaration inside the block, and `viewmodel(src = "x.vm.luau")` links and F12 to the file.

- **The 0.169 language** — expressions in `if`, in any attribute and inside `{…}`
  (`&&`, `||`, `!`, comparisons, `in`, `is empty`, ternary), `if`/`else if`/`else`
  and `each … as` blocks next to the short `if =`/`each =` forms, `class:name = expr`,
  actions with arguments and typed `prop(type = …)` are highlighted and read
  correctly by links, F12 and the props diagnostics. The bundled reference (hover
  on a tag) has a section on each.
- **Syntax highlighting** for Glacier View markup:
  - Tags (primitives, builtins, and app components), attributes, `{interpolation}`
    with `{key|default}`, and hex colors.
  - Action attributes (`on_click`, `on_change`, `on_toggle`, …) are highlighted
    distinctly, and their handler names are scoped as functions.
  - **Embedded Lua** inside `script """…"""`.
  - **Embedded GSS** inside `style {…}` (needs the *Glacier GSS* extension
    for full GSS colors).
- **Links** — every file a template names is underlined and Ctrl/Cmd+clickable,
  and answers **Go to Definition** (F12) too:

  | in the `.gv` | jumps to |
  | --- | --- |
  | `script(src = "app.luau")` | the `.luau` file |
  | `on_click="salvar"` | `function salvar()` in that `.luau`, or in the inline `script` |
  | `on_click = remover(@i.id)`, `on_click = salvar(true)` | `function remover(…)` — an action with arguments (glacier-ui 0.169) links on the name |
  | `on_toggle = "escolher_tipo:roadmap"` | `function escolher_tipo(…)` — the older `nome:sufixo` form (deprecated) links on the name half |
  | `on_click="MeuComp::salvar"` | `function salvar()` — the `owner::action` convention links on the action half |
  | `on_click="clipboard:obra_pasta"` | where that context key is written (`ctx.obra_pasta = …`, `ctx.set("obra_pasta", …)`) — same for `open:`, `textarea_end:`, `textarea_top:` |
  | `on_click="window:close"`, `window.resize("nw")`, `style:…` | the built-in actions table in the bundled reference |
  | `hidden="{sem_perguntas}"`, `{status}`, `{modelo\|padrão}` | where that context key is written |
  | `value = "user_name"`, `items = "tarefas"`, `checked = "marcado"`, `cond=…` | idem: a binding attribute names a context key |
  | `{c.titulo}` under `each @itens as c { … }` | the `c` that declares the loop variable |
  | `on_click = "salvar"` with no `script` | the `"salvar" =>` arm of the Rust `Component::update` |
  | `on_click = "dialog:editar"` | the `dialog(name = editar)` (or component/screen) it opens |
  | `dialog(buttons = "Salvar:salvar:accept\\|Voltar:dialog:editar:neutral")` | each button's action token — the `function`, or the chained `dialog` (the label and role keyword aren't linked) |
  | `link(rel = stylesheet, href = "app.gss")`, `style(href = …)` | the GSS sheet |
  | `class = "cartao destaque"` | each class's `.cartao`/`.destaque` rule — in a linked sheet, an inline `style`, or (falling back) any other `.gss`/`style` in the workspace |
  | `@name` of a `computed` (attribute form) | its entry in the `computed { … }` block |
  | `var(--text)` | the `--text:` declaration — the `:root` this document reaches, else a `:root` anywhere in the workspace (usually `app.gss`) |
  | `id = "unico"` | the matching `#unico` rule, same search order |
  | `link(rel = import, href = …)`, `import(from = …)`, `include(src = …)` | the imported template |
  | `href = "@ui-kit/stat_card.gv"` (`link`, `import`, `lazy_import`, `style`, `screen(src)`) | that file in the UI library: `.glacier/libs/ui-kit/` (or a `libs/` folder), honouring `components` in its `glacier-lib.toml` |
  | `require("@ui-kit/formato")`, `require("lib/x")` in an inline `script`/`viewmodel` | the Luau module |
  | `link(rel = theme)` / `link(rel = data)` | the JSON file |
  | `image(src = …)`, `svg(src = …)` | the asset |
  | `screen(name = log, src = "views/log.gv")` in an `app(...)` | the screen's template |
  | `PerfilCard` | the `.gv`/`.xml` declaring the component |
  | `navigateTo="perfil"` | the screen's template |
  | `button`, `badge`, … (native/builtin) | the bundled syntax reference |

  Context keys resolve **script first**, following the same chain the engine
  builds: the template's own `script` (inline or `src`), then every module it
  `require`s — transitively, resolved like `luau::resolve_module`, so a
  `ctx.erro = …` inside `lib/entrevista.luau` is found. Only a key written
  nowhere in that graph falls through to the Rust behind the template, and then
  to any other script in the workspace (one app, one context: a screen commonly
  reads what a sibling screen wrote). Paths resolve the way the engine resolves
  them: relative to the declaring file first, then to the project root (the
  folder with `views/` or `Cargo.toml`) and the workspace root. A reference that
  resolves to nothing — a missing file, a handler defined nowhere — is
  deliberately left unlinked, so a typo shows up as a missing underline. A
  **file path** that resolves to nothing also gets a **warning** on the value
  (`arquivo não encontrado`), so a wrong `screen(src = …)` or `script(src = …)`
  doesn't pass for "the extension doesn't link this". Interpolated (`{…}`) and
  remote (`https://…`) paths are left alone. An `@lib/…` whose library was not
  downloaded says so, and suggests `glacier deps sync`.

  What a UI library declares (classes, components, `--vars`) stays inside it, as in
  the engine: a `class = titulo` of the app never links to the library's `.titulo`.

  `class`/`id` resolve the same way: this document's own `link(rel = stylesheet)`/`style` first, then — since a linked sheet styles the
  **whole app**, not just the file that links it (see `CLAUDE.md`'s markup
  convention) — any other `.gss` file or `style` block anywhere in the
  workspace, nearest one winning when a name repeats.

- **Hover** — over anything F12 resolves (a handler, a context key, a class, a native tag), shows the
  target's first lines in place: the `function` body, the `ctx.x = …` line, the `.gss` rule, the
  reference section.

- **Types** — with `type`, `props { x: T }` and `state { x: T = v }`: hover on `@s.nome` shows its
  type, F12 goes to where the field was declared (also inside the `.luau` of a
  `type T from "…"`), and typing `@s.` completes the fields. `glacier check` reports the mistakes.
- **Preview** — the *Abrir prévia* button in the editor title of a `.gv` (also in the explorer's
  context menu) draws the screen or component beside the editor and redraws it when a file of the
  project is saved. It runs `glacier preview`, so it needs the CLI (`cargo install glacier-cli`,
  0.43 or newer) and glacier-ui 0.194 in the project; the first run compiles the project. Sample
  props, context and size go in `<file>.preview.json` next to the `.gv`. App scripts don't run
  unless the *Rodar os scripts do app* box in the panel is ticked.
  A component is cropped to its own size unless the JSON sets `size`. The first preview compiles
  the whole app, which can take minutes; the panel shows the progress.
  Since it builds and executes the project, it is disabled in restricted mode. `glacier.cliPath`
  (user settings only) points at the CLI when it is not in the `PATH`.

Starts simple, meant to grow (unknown-handler diagnostics, `.gv` completion).

## Install (local)

```bash
cd editors/vscode-gv
make install     # packages the .vsix and installs it into VS Code
```

Then open any `.gv` file. To try it on the existing `.xml` templates, either
rename them to `.gv` or right-click → *Change Language Mode* → *Glacier View*.
