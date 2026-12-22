### Escolha em lista

**`select(:options = regioes, :value = regiao)`** — dropdown fechado.

`options` é o nome de uma chave com um array JSON. Cada elemento pode ser uma
**string** (rótulo e valor iguais) ou um **objeto**:

```lua
ctx.regioes = json.encode(json.array({ "sa-east-1", "us-east-1" }))
-- ou
ctx.regioes = json.encode(json.array({
    { label = "São Paulo",   value = "sa-east-1" },
    { label = "N. Virginia", value = "us-east-1" },
}))
```

`label_field` (default `"label"`) e `value_field` (default `"value"`) renomeiam os
campos quando o JSON vem de fora com outros nomes:

```gv
select(::options = @paises, ::value = @pais, label_field = nome, value_field = sigla)
```

Um objeto sem o campo de valor usa o rótulo como valor. Um valor não-string
(número, booleano) é convertido para texto.

**`comboedit(:options = servidores, :value = host)`** — dropdown **editável**:
`on_change` dispara a cada tecla, `on_select` só quando o usuário escolhe um
item existente. Mesmos `options`/`label_field`/`value_field` do `select`.

**`autocomplete(:value = cidade, :items = cidades)`** — sugestões enquanto
digita, num painel ancorado ao campo. Ignora acento e caixa; ▲▼ navegam, Enter
aceita, Esc desiste.

| atributo | default |
|---|---|
| `items` | nome da chave com a lista (mesma forma do `select`) |
| `min_chars` | `1` — quantas letras antes de sugerir |
| `max_items` | `8` (entre 1 e 50) |
| `filter` | `true`; `filter="false"` mostra a lista inteira, para quando o filtro é do servidor |
| `placeholder`, `on_change`, `on_select` | — |

**`ListView(:items = servicos, :value = servico)`** — lista vertical com
seleção. Cada item é `{ id, label, sub }` — `sub` é a segunda linha, opcional.

| prop | default |
|---|---|
| `mode` | `single`; `multi` guarda um **conjunto** separado por vírgula na mesma chave |
| `height` | `240` |
| `virtualize` | `0` (desligado); ver "Listas longas" |
| `list_class`, `item_class`, `selected_class`, `label_class`, `sub_class` | ganchos de `.gss` |

**`fontselect(:value = fonte, selected = @fonte)`** — a lista de famílias de
fonte, **cada uma desenhada nela mesma** (`QFontComboBox`). Lê `__fonts` por
padrão (a chave que o motor semeia com as famílias que o app registrou —
`GlacierDaemon::font_named`), ou o `items` que você der.

| atributo | default |
|---|---|
| `value` + `selected` | o par de sempre: **nome** da chave, e o valor atual |
| `items` | `__fonts` |
| `preview` | ausente — um texto de amostra abaixo da lista, na fonte selecionada |
| `height`, `width` | `220`, `fill` |

**`tumbler(:value = mes, items = meses)`** — roleta. Guarda o **texto** do item,
não o índice. O `items` aceita as três formas: nome de chave, JSON literal, ou
uma lista separada por vírgula (`items="jan,fev,mar"`).

| atributo | default |
|---|---|
| `visible` | `3` — quantos itens aparecem; forçado a ímpar (uma roleta par não tem centro) |
| `row` | `34` (altura de um item) |
| `size` | `120` (largura) |

**`pagination(:value = pagina, total = 20)`** — `« ‹ 1 … 4 [5] 6 … 20 › »`.

| atributo | default |
|---|---|
| `total` | interpola: `total="{n_paginas}"` funciona |
| `window` | `5` — quantos números ao redor do atual; forçado a ímpar, entre 1 e 21 |
| `ends` | `true` — as setas `«`/`»` para a primeira e última |

`pageindicator(…)` é a **outra tag**, com os mesmos atributos: desenha
bolinhas em vez de números. Não é um `dots="true"`.

**`rating(:value = nota, max = 5)`** — descrito em "Entrada de dados"; `max`
interpola e fica preso entre 1 e 20.

**`command(::items = @comandos, ::value = @busca, filter = @busca, on_select = executar())`**
— a **paleta de comandos** (o Ctrl+Shift+P do VS Code): um campo que filtra uma
lista de ações enquanto se digita. É o par `value` + `active` do `tabbar`:
`value` é o nome da chave que a digitação grava (o widget grava sozinho),
`filter` é o valor dela, que o markup lê para filtrar.

```gv
shortcut(key = ctrl+k, on_press = alternar_paleta())
shortcut(key = escape, on_press = fechar_paleta())
column(class = paleta, if = @paleta) {
  command(::items = @comandos, ::value = @busca, filter = @busca, on_select = executar())
}
```

```lua
ctx.comandos = json.encode(json.array({
    { id = "novo",  label = "Novo projeto",  hint = "do zero", shortcut = "Ctrl+N" },
    { id = "tema",  label = "Alternar tema", keywords = "escuro claro" },
}))

function executar(id: string): ()   -- on_select: o id chega como argumento
    ctx.paleta = false
    ctx.busca = ""
end
```

| prop | default |
|---|---|
| `items` | **nome da chave** com `[{id, label, hint?, shortcut?, keywords?}]` |
| `value` | **nome da chave** do texto digitado |
| `filter` | o **valor** dessa chave (`@busca`); sem ele, a lista não filtra |
| `on_select` | ação da tela; recebe o `id` |
| `placeholder` | `Digite um comando…` |
| `max_height` | `320` — a lista rola além disso |
| `input_class`, `item_class`, `label_class`, `hint_class` | classes de dentro |

O filtro casa cada palavra digitada, sem caixa, no `label`, no `hint` ou nas
`keywords` (que só entram na busca, não aparecem); `shortcut` sai num `kbd` à
direita. **Sem setas nem Enter**: a escolha é por clique (ou Tab + Espaço) — o
campo nasce com `autofocus`. O widget não fecha nada nem limpa a busca: quem
abriu a paleta fecha, no `on_select`.
