### Model/view: tabela e árvore

**`tableview(:items = linhas, :columns = colunas, :value = sel)`** — cabeçalho,
ordenação por clique, seleção e colunas arrastáveis.

`items` é o nome de uma chave com um array de **objetos**; cada coluna diz de
qual campo lê.

```lua
vm.linhas = json.array({
    { id = "1", servico = "api",   estado = "ok",    latencia = 42 },
    { id = "2", servico = "cache", estado = "alerta", latencia = 310 },
})
```

`columns` aceita as **duas** formas:

1. o nome de uma chave com um array JSON de colunas, que é a forma completa:

```lua
vm.colunas = json.array({
    { key = "servico",  label = "Serviço" },
    { key = "estado",   label = "Estado",   width = "120" },
    { key = "latencia", label = "ms",       width = "80", align = "right" },
})
```

| campo da coluna | apelidos | default |
|---|---|---|
| `key` | `id` | — o campo do item que a célula mostra |
| `label` | — | o próprio `key` |
| `width` | — | `auto` — aceita os mesmos tokens da especificação de trilhas |
| `align` | — | `start`; aceita `right`/`end` e `center` |

2. ou uma **especificação de trilhas** escrita direto (`columns="fill 120 80"`),
quando os cabeçalhos não importam.

| atributo do `tableview` | default |
|---|---|
| `value` | chave da linha selecionada (o `id` do item) |
| `mode="multi"` | seleção múltipla, guardada como conjunto separado por vírgula |
| `sort` | nome de chave onde a ordenação é gravada; sem ela o cabeçalho não ordena |
| `widths` | nome de chave onde as larguras arrastadas são gravadas |
| `row_height` | `0` (automático). A altura de **toda** linha do corpo; com `height`, só as visíveis são montadas (abaixo) |
| `virtualize` | o mesmo que `row_height` |
| `on_select` | — |
| `on_sort` | — a ação do clique no cabeçalho, com a ordenação nova como valor, **no lugar** de gravá-la em `sort`: para ordenar no servidor, ou em segundo plano. Quem grava a chave do `sort` passa a ser o seu código |
| `var` | `row` — o nome da linha no corpo de um `tablecolumn` (abaixo) |
| `row_key` | o campo que identifica a linha para `value`/`on_select`. Vazio = `id`, ou a primeira coluna, ou o índice |
| `header_class` / `row_class` | classes da faixa do cabeçalho e de cada linha (abaixo) |

#### `tablecolumn` — colunas no markup, com o modelo da célula

No lugar do `columns`, as colunas podem ser **filhas** da tabela, e cada uma
pode ter **corpo**: o modelo da célula, avaliado uma vez por linha (já na ordem
do `sort`) com a linha em `{var.campo}`. Qualquer nó serve — badge, botão,
componente. É o que dispensa montar a tabela à mão com `row`s quando a célula
não é só texto.

```gv
tableview(::items = @linhas, var = c, ::sort = @ordem, ::value = @sel, row_key = id, header_class = cab, row_class = lin, height = fill) {
  tablecolumn(key = nome, label = NOME, class = col_nome) {
    text("{c.nome}", class = nome)
  }
  // sem corpo: a célula é o texto do campo, no estilo da row_class
  tablecolumn(key = imagem, label = IMAGEM, width = fill)
  tablecolumn(key = tamanho, sort_key = tamanho_bytes, label = TAMANHO, width = 100, align = right)
  // sem key: a coluna não ordena; o clique no botão é dele, não da linha
  tablecolumn(label = AÇÃO, width = 120, align = right) {
    button("Remover", class = remover, on_click = remover(@c.id))
  }
  // filhos que NÃO são tablecolumn: o conteúdo de "sem linhas"
  text("Nenhum item.", class = vazio)
}
```

| atributo do `tablecolumn` | o que faz |
|---|---|
| `key` | o campo: o texto da célula sem corpo e o que o `sort` ordena. Sem `key` (nem `sort_key`), a coluna não ordena |
| `sort_key` | ordena por **outro** campo: mostra `"1.2 GB"`, ordena por `tamanho_bytes` |
| `label` | o rótulo do cabeçalho (vazio = o `key`) |
| `width` | a trilha: número fixa, `fill` reparte a sobra, ausente mede o conteúdo. Vale pela `class` também, inclusive em `@media` |
| `align` | `left` / `center` / `right`; vale para o corpo também |
| `hidden` | `true` (inline ou pela `class`) tira a coluna inteira — `@media (max-width: 800) { .col_dono { hidden: true; } }` |

`header_class` e `row_class` pintam a faixa **de ponta a ponta** pela grade:

- `background`, `border_radius` e o `:hover` da linha; `border_color`/`border_width`
  na `row_class` viram o **fio sob a linha**;
- o `padding` vale **para a linha** — à esquerda só na primeira coluna, à
  direita só na última —, e `spacing` é o vão entre colunas;
- `color`/`size`/`bold` estilizam os rótulos e as células **sem corpo**;
- o clique de seleção é da linha; um botão dentro da célula continua sendo dele.

Com `height` e alguma decoração (`tablecolumn` ou uma das classes), o
**cabeçalho fica preso no topo** enquanto o corpo rola. Um `tableview` sem
`tablecolumn` e sem as classes desenha exatamente como antes.

**Tabela longa:** `tableview(row_height = 44, height = fill)` monta só as linhas que aparecem, mais
três de cada lado. A altura vale para a linha inteira, com o `padding` da `row_class`; um texto que
não caiba nela é cortado. Sem `height` quem rola é o pai, e todas as linhas são montadas.

**`tableheader(columns = "…", widths = cols)`** — o mesmo cabeçalho **sem** o
corpo, para quem monta as linhas à mão com um `each`. Compartilhar a chave
de `widths` entre ele e as linhas é o que mantém tudo alinhado.

**`treeview(:items = arvore, :open = abertos)`** — árvore expansível. O item:

| campo | apelidos | default |
|---|---|---|
| `id` | — | um item sem `id` **e** sem `label` é descartado |
| `label` | — | o `id` |
| `items` | `children`, `filhos` | array de filhos, recursivo |

A identidade de um nó é o **caminho** — os `id` dos ancestrais unidos por `/`.
É isso que `open` guarda, como um conjunto:

```lua
vm.abertos = "raiz,raiz/src,raiz/src/widgets"
```

Aceita vírgula, ponto e vírgula ou espaço como separador na leitura. `value`
guarda o caminho do nó selecionado, `indent` (default `16`, entre 0 e 64) é o
recuo por nível.

**`columnview(:items = arvore, :value = sel)`** — navegação Miller (as colunas
do Finder), sobre a **mesma** forma de árvore do `treeview`. `column_width`
default `180` (entre 60 e 800); `path` é o nome de uma chave com o caminho
aberto.
