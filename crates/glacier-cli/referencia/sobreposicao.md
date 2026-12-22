### Sobreposição

**`stack`** — descrito em "Layout e estrutura": camadas no mesmo espaço, com
`anchor` ou `x`/`y` no filho.

**`popover(:value = menu)`** — conteúdo flutuante **ancorado ao gatilho**, que
vira de lado quando não cabe na janela. O gatilho é o filho com `slot="anchor"`;
o resto é o painel.

| atributo | default | valores |
|---|---|---|
| `value` | — | nome da chave que guarda aberto/fechado |
| `placement` | `bottom` | `top`, `bottom`, `left`, `right`, `center` |
| `align` | `start` | `start`, `center`, `end` — no eixo **transversal** ao `placement` |
| `offset` | `4` | folga em pixels entre gatilho e painel |
| `dismiss` | `true` | clicar fora fecha |
| `trigger` | `true` | `trigger="none"` faz o gatilho não abrir sozinho — o script controla |
| `panel_width` | natural | `anchor` copia a largura do gatilho, ou um número em pixels. **Não use `width`**: nele, `width` é a largura do gatilho, que é quem está no fluxo |
| `on_close` | — | — |

Sem nenhum filho marcado com `slot="anchor"`, o **primeiro** filho vira o
gatilho e o resto, o painel. Abrir, fechar por clique fora, por Esc e por novo
clique no gatilho já vêm prontos — não é preciso uma linha de script.

**`popup(value = modal)`** é a mesma primitiva com `placement="center"`: sem
âncora, centrado na janela.

**`NotificationDot(show = @tem_alerta)`** — pontinho num canto do que ele
embrulha. Props: `show` (verdade vem do tipo, default `true`), `anchor` (`top-right`), `size`
(10), `dot_class`.

**`SplashScreen(show = @carregando)`** — cobre o conteúdo principal. O
conteúdo normal é o `slot`; o painel de cima é o `slot="splash"`:

```gv
splashscreen(show = @carregando, background = #1e1e2e) {
  template(slot = splash) {
    column(align_x = center, spacing = 12) {
      spinner
      text("Carregando…")
    }
  }
  column("… o app …", class = tela)
}
```

`show` segue a verdade do tipo: `false`, `0`, vazio ou chave apagada desligam; o
texto `"false"` **liga**. A forma idiomática de fechar é `ctx.carregando = false`
(ou `nil`).

Este widget já falhou de um jeito que vale conhecer: a condição dele testava
`!= "false"`, e como o valor "desligado" é a string **vazia**, `"" != "false"`
era sempre verdadeiro e o painel nunca sumia. Condição de visibilidade se
escreve sem comparador — `if = @carregando`.

**`rubberband(items = caixas, :selection = marcados)`** — retângulo de seleção
arrastado sobre uma área. Cada alvo é `{ id, x, y, w, h }` (o `id` cai para o
índice quando falta), e `items` aceita chave **ou** JSON inline. A seleção sai
como conjunto separado por vírgula na chave de `selection`.

#### `surface` — a grade de células

A grade de **células** (área de trabalho, pasta de ícones): cada filho mora num
retângulo `(column, row, width, height)`, se arrasta para outra célula e se seleciona.

```gv
surface(
  ::items = @itens,
  cell_width = 96,
  cell_height = 96,
  spacing = 8,
  on_move = moveu(),
  on_select = selecionou(),
) {
  each @itens as item (key = item.key) {
    Icone(nome = @item.name, marcado = @item.selected)
  }
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | a lista, **na ordem dos filhos** (um item, um filho): `key`, `column`/`row` (a partir de 1; sem eles, a primeira célula livre), `width`/`height` em células (1), `selected`, `movable` (`true`) e `handle` (px do topo que arrastam; sem ele, o item todo) |
| `columns` | quantas couberem | número fixo de colunas |
| `cell_width`, `cell_height` | `96` | medida da célula; `cell_width = 0` reparte a largura (com `columns = 1`, uma lista) |
| `spacing`, `padding`, `height` | — | vão, recuo e altura. A largura é sempre a disponível |
| `on_move` | — | ao soltar noutra célula, o último argumento é `{ key, column, row, columns, order, positions }`; `positions[key]` diz onde **cada** item está agora. Sem ele, nada arrasta |
| `on_select` | — | o último argumento é `{ source, keys, ctrl, shift, order }`; `source` é `click`, `context` (botão direito num item fora da seleção), `rect` (o laço) ou `background`. Sem ele, não há seleção |
| `color` | `#2F81F7` | o laço e o destino do arrasto |

A `surface` não decide nada: nem a colisão (o arrastado pode cair em cima de outro)
nem a seleção. O app grava `items` de novo. Um item que não cabe mais (a janela
encolheu) ou que caiu numa célula ocupada é **desenhado** na primeira livre, sem tocar
na célula declarada. O arrasto só começa depois de 6 px, então o clique do conteúdo
continua valendo; com `on_select`, `Ctrl`/`Shift`+clique é da seleção e não chega a
ele. `Esc`, outro botão do mouse ou soltar fora da grade desistem. Dentro de um
`scrollable`, o vazio abaixo do último item também é fundo.

#### `draggable` e `dropzone`

Arrasto com **significado**: leva um dado de um lugar da tela a outro que o aceita,
mesmo em ramos distantes da árvore. (Rearranjar itens é da `surface`.)

```gv
draggable(kind = banco, data = @item, label = @item.name) {
  text("@item.name")
}

dropzone(accepts = "banco fila", on_drop = soltou(@projeto.id)) {
  text("@projeto.name")
}
```

| prop | onde | o que faz |
| --- | --- | --- |
| `kind` | `draggable` | o tipo da carga |
| `data` | `draggable` | a carga; uma tabela chega como tabela |
| `label` | `draggable` | o texto que segue o ponteiro |
| `accepts` | `dropzone` | os tipos aceitos, separados por espaço; vazio aceita todos |
| `on_drop` | `dropzone` | recebe a carga como **último argumento** |
| `color` | `dropzone` | o contorno do destino válido |

Os dois embrulham o conteúdo sem mudar o tamanho dele: classe e medida vão no filho.
Num `dropzone` dentro de outro, o de dentro que aceita leva a carga. `Esc` desiste.

**`dock(:mode = lado, edge = left)`** — o `QDockWidget`: um painel + um centro.
**Dois filhos** — o painel (0) e o centro (1). N painéis = `dock` aninhados.

```gv
dock(::mode = @lado, edge = left, ::size = @tam_painel, ::float_x = @px, ::float_y = @py, title = Explorador, on_change = salvar_layout()) {
  tree(items = arvore, value = no, abertos = @abertos)
  texteditor(::value = @doc)
}
```

| atributo | default | o que faz |
|---|---|---|
| `mode` | — | **nome** da chave: `left`/`right`/`top`/`bottom` (acoplado), `float`, `hidden`. Vazio = fixo em `edge`, sem cabeçalho interativo |
| `edge` | `left` | borda quando a chave está vazia |
| `size` | vazio | **nome** da chave com a trilha do `splitter` (`"240 fill"`). Vazio = repartem igual, sem alça |
| `float_x` / `float_y` | `__dock_mode_x`/`_y` | **nome** das chaves de posição flutuante |
| `title` | vazio | texto do cabeçalho |
| `on_change` | vazio | ação disparada **depois** de cada mudança (botão ou arrasto) — o gancho de persistência |
| `min` / `handle` / `float_w` / `float_h` | `120` / `6` / `280` / `220` | piso e alça do acoplado; tamanho do flutuante |

O cabeçalho tem `❒`/`▣` (flutua / reacopla, guardando o modo em `mode__prev`),
`✕` (esconde), e é **arrastável**: puxar para uma borda reancora **na soltura**.
Um painel `hidden` deixa uma aba `▸` que o traz de volta. Persistir o layout:
declare `on_change` e no handler grave as chaves (`storage.set` no Luau).
