### Menus, barras e janela

**`menubar`** contém `menu(label = Arquivo)`, que contém `menuitem`,
`menuseparator` e outros `menu` (submenus, a profundidade arbitrária).

| tag | atributos |
|---|---|
| `menu` | `label`, `icon`, `disabled` (aceita `@chave`, como o `busy_*` de uma ação em curso), `items`, `variant` (`primary`/`secondary`: o gatilho com o estilo de botão do tema; vazio = chapado, como numa `menubar`), `on_click` (fora da `menubar`: vira split button — o rótulo dispara a ação, o "▾" abre o menu) |
| `menuitem` | `label`, `icon`, `on_click`, `checked` (nome de chave), `disabled` |
| `menuseparator` | — |
| `contextmenu(:items = acoes)` | botão direito no **primeiro** filho; o resto é o menu |

`items`, nos três que o aceitam, é o **nome de uma chave** com um array JSON que
o motor mescla ao menu estático:

```lua
ctx.acoes = json.encode(json.array({
    { label = "Abrir",   action = "abrir" },
    { separator = true },
    { label = "Recentes", items = { { label = "app.gv", action = "abrir_recente" } } },
}))
```

| campo | apelidos |
|---|---|
| `label` | `text` |
| `action` | `on_click`, `on_click` |
| `icon`, `disabled`, `checked` | — |
| `separator` | `is_separator` — sozinho já basta, vira uma linha |
| `items` | submenu, recursivo |

O `checked` de um `menuitem` só **mostra** o check: quem o alterna é o handler
do `on_click`.

Um detalhe que só morde dentro de um componente: a `action` vinda do **JSON**
não recebe o prefixo do componente que o `on_click` escrito no markup recebe.
Na prática funciona, porque uma ação sem prefixo cai de volta na tela ativa;
para um menu que pertence a outro componente, escreva o prefixo à mão
(`action = "OutroComponente::acao"`).

Um `menu` **fora** de uma `menubar` também funciona: é um botão que abre o
menu (no ponto do clique), e que fecha sozinho quando se escolhe um item.

**`dropdownbutton(label = Deploy, on_click = deploy(), ::items = @acoes)`** — o
botão com menu. Com `on_click` é o *split button*: a ação principal à esquerda e
um "▾" colado com as alternativas. Sem `on_click`, o botão inteiro abre o menu.

```gv
dropdownbutton(label = Deploy, on_click = deploy(), ::items = @deploy_extras) {
  menuseparator
  menuitem(label = "Reverter", on_click = reverter())
}
dropdownbutton(label = Exportar, variant = flat) {
  menuitem(label = CSV, on_click = exportar_csv())
  menuitem(label = JSON, on_click = exportar_json())
}
```

| prop | default |
|---|---|
| `label` | o texto do botão |
| `on_click` | a ação principal; presente = split button |
| `items` | **nome da chave** com o JSON do `menu` (`{label, action, separator, items, …}`) |
| `variant` | `primary` (o botão do tema) ou `flat` (transparente, para barra de ferramentas) |
| `caret` | `▾` — a seta do botão-menu (sem `on_click`) |
| `button_class` | — a classe do **botão**: com `color`/`gradient`, ele se pinta como um `button` do app (fundo, `text_color`, `:hover`, `:disabled`, `padding`, `size`, `border_radius`) em vez do primário do tema |

Para o split button casar com os botões vizinhos, dê a ele a mesma classe deles:

```gv
row {
  dropdownbutton(label = Deploy, on_click = deploy(), button_class = "btn btn--primary") { … }
  button("Stop", class = [btn, btn--danger], on_click = parar())
}
```

As opções vêm do markup (`menuitem`, `menuseparator`, `menu` para submenu), do
JSON, ou dos dois somados — e todas as ações são da **tela**. Por baixo é o
`menu` do motor: o painel tem a cor do tema e fecha ao escolher, mas abre no
ponto do clique, não alinhado à borda do botão. No split button as duas metades
têm a mesma altura e só os cantos de fora arredondados.

**`toolbar` + `toolbutton`** — faixa de ações.

| prop do `toolbutton` | default |
|---|---|
| `icon` | `●` — um caractere ou emoji |
| `icon_src` | um `.svg`, no lugar do `icon` |
| `icon_size` | `16` |
| `icon_color` | tema |
| `text` | o rótulo |
| `layout` | `icon` (só o ícone), `beside` (ao lado), `under` (embaixo) |
| `on_click`, `tooltip` | — |

`toolbar` tem `divider` (default `true`), `padding` (`6 8`), `spacing` (4),
`align_y` (`center`).

**`StatusBar(message = @status)`** — mensagem à esquerda, permanentes à direita
pelo `slot`. Props: `divider` (true), `size` (12), `padding` (`4 10`).

**`ButtonBox(accept = Salvar, on_accept = "…", reject = Cancelar)`** — os três
papéis, na ordem da plataforma.

| papel | rótulo | ação | classe | aparência |
|---|---|---|---|---|
| aceitar | `accept` | `on_accept` | `accept_class` | destaque, cor primária |
| recusar | `reject` | `on_reject` | `reject_class` | discreto |
| destrutivo | `destructive` | `on_destructive` | `destructive_class` | vermelho, à esquerda |

**Um botão sem rótulo não aparece** — uma caixa só com `accept` é um botão só.
`order` (`gnome` ou `windows`) força a ordem; sem ele, vale a do alvo de
compilação. `class` no uso pinta a `row` inteira, não os botões.

**`CommandLink(title = "Instalação típica", description = "…", on_click = "…")`** —
botão de duas linhas com seta, o "próximo passo" de um assistente.

**`RoundButton(text = +, color = #89B4FA, size = 48, on_click = "…")`** — botão
circular. Props `text`, `color` (default `#45475A`), `size`, `on_click`. Desde a
0.164 um `button` sem `color` também respeita o `border_radius` (com as cores do
tema).

**`sizegrip`** — canto de redimensionar, para apps com titlebar própria.
`corner` default `size` (14).

**`mdiarea` / `mdisubwindow`** — descritos em "Layout e estrutura".

**`shortcut(key = ctrl+s, on_press = salvar)`** — atalho global, no layout.
