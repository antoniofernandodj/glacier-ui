### Navegação e agrupadores

Os itens de `tabbar` e `tabs` são `{ id, label }`; o `id` é o que a chave
recebe e o que o `template(slot = "…")` casa.

```lua
ctx.abas = json.encode(json.array({
    { id = "geral", label = "Geral" },
    { id = "rede",  label = "Rede" },
}))
```

**`TabBar(:items = abas, :value = aba, active = @aba)`** — só a barra. Props de
estilo: `tab_class`, `tab_active_class`, `label_class`, `padding` (`7 14`),
`size` (13), `spacing` (2).

**`Tabs(:items = abas, :value = aba, active = @aba)`** — a barra **e** a página.
Cada página é um `template(slot = id_da_aba)` no corpo:

```gv
tabs(::items = @abas, ::value = @aba, active = @aba) {
  template("…", slot = geral)
  template("…", slot = rede)
}
```

Props extras: `page_class`, `page_spacing` (12), `tab_padding` (`7 14`).

**`StackView(active = @passo)`** — as páginas **sem** a barra; escolhe pelo
nome do slot, igual ao `tabs`. É o que se usa quando a navegação está noutro
lugar da tela.

**`swipeview(:value = pagina)`** — páginas trocadas **arrastando**; escolhe por
**posição** (a chave guarda o índice, começando em 0), não por nome.
`threshold` default `120` px é a distância mínima para virar a página.

**`Wizard(steps = "dados,rede", :value = passo)`** — assistente completo: cabeçalho
com os títulos, navegação e validação.

| prop | o que é |
|---|---|
| `steps` | lista de ids separada por vírgula, na ordem |
| `titles` | os rótulos, na mesma ordem |
| `value` | nome da chave com o passo atual |
| `valid` | **interpolado** (`valid="{form_ok}"`); falso trava o botão "avançar" |
| `on_finish`, `on_cancel` | ações |
| `back_label`, `next_label`, `finish_label`, `cancel_label` | textos dos botões |
| `header="false"` | esconde o cabeçalho de passos |

Cada passo é um `template(slot = id_do_passo)`, como no `tabs`.

**`wizardnav(steps = "…", :value = passo, valid = @ok)`** — só a barra de botões
(voltar inerte no primeiro, "finalizar" no último), para quem monta o resto à
mão.

**`accordion` + `accordionitem`** — **várias** seções abertas ao mesmo
tempo, guardadas num conjunto numa chave só:

```gv
accordion {
  accordionitem("…", value = abertas, id = rede, title = Rede)
  accordionitem("…", value = abertas, id = disco, title = Disco)
}
```

Props do item: `id`, `title`, `sub`, `value` (a chave do conjunto), `duration`
(180), `padding` (12), e as classes `head_class`, `body_class`, `title_class`,
`sub_class`, `mark_class`.

**`toolbox` + `toolboxitem`** — o mesmo, com **uma** aberta por vez (a chave
guarda um id, não um conjunto).

**`GroupBox(title = Rede)`** — moldura com título. `slot="actions"` põe
controles na linha do título; `flat="true"` tira a borda. Props: `padding` (12),
`spacing` (8), `title_size` (13), `frame_class`, `header_class`,
`content_class`, `actions_class`.

**`Frame(shape = box)`** — a moldura sozinha: `box` (default), `filled` ou
`none`. `background`, `padding` (12), `spacing` (8).

**`Card(title = Servidor, subtitle = produção)`** — superfície de um item.
`slot="footer"` só é desenhado quando preenchido. Props: `padding` (16),
`spacing` (12), `title_size` (16), `subtitle_size` (13), `header_class`,
`body_class`, `footer_class`.

**`Drawer(:value = menu, open = @menu)`** — painel lateral que **empurra** o
conteúdo (quem cobre é um `popover`). Props: `size` (240), `duration` (180),
`padding` (12), `panel_class`.
