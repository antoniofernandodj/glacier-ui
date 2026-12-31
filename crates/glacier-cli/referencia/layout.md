### Layout e estrutura

**`column` / `row`** — empilham na vertical / horizontal. Sem atributo
nenhum são `shrink` nos dois eixos. `spacing` é o vão **entre** os filhos,
`padding` é a margem interna da caixa, `align_x`/`align_y` alinham o conteúdo no
eixo transversal.

**`container`** — embrulha **um** filho. É onde `background`, `border_*` e
`max_width` fazem efeito de verdade; uma `column` também aceita, mas o
container é o nó que existe para isso. Com mais de um filho, só o primeiro
aparece.

**`safearea(top = true, bottom = true)`** — um `container` cujo `padding` são os
**insets reais do sistema** (barra de status, botões ou gesto de navegação, recorte
do notch, teclado) nos lados nomeados. Existe porque o app android é desenhado **por
trás** das barras; a alternativa de antes — padding fixo escrito à mão — erra em
aparelho com notch, em rotação e com o teclado aberto.

| atributo | default | o que faz |
|---|---|---|
| `top` / `right` / `bottom` / `left` | `false` | **escolhe os lados** que recebem o inset. Nenhum ligado é nenhum padding: a tag fica um container neutro |

Fora do Android os insets são zero, então a tag é **inofensiva** — o mesmo markup
serve as três plataformas, e o `glacier test --layout` não vê diferença. No `.gss`
os mesmos valores aparecem como `--safe-top`, `--safe-right`, `--safe-bottom`,
`--safe-left`, já resolvidos (`padding: var(--safe-top)` sem declarar nada); uma
declaração sua no `:root` sobrepõe. Os dois acompanham o sistema com o app aberto: a
tela é reavaliada ao girar o aparelho e ao abrir o teclado.

**`grid(columns = "…")`** — grade real: a largura de uma coluna é medida em
**todas** as células dela, não só na primeira linha.

| atributo | valor |
|---|---|
| `columns` (default `"1"`) | ou um número (`"3"` = três colunas automáticas), ou uma **especificação de trilhas** |
| `row_spacing` | vão vertical; sem ele, usa o `spacing` |

A especificação de trilhas é uma lista separada por espaço, e vale também no
`splitter(sizes)` e no `tableview(columns)` quando não é JSON:

| token | o que faz |
|---|---|
| — | largura fixa em pixels |
| `fill` | divide o que sobrou, peso 1 (`flex` é apelido) |
| `fill2`, `fill-2`, `fill_2` | o mesmo, com peso 2 |
| `auto` ou `*` | o que o conteúdo pedir |

Um token que não é nenhum desses vira `auto`, em silêncio.

**A pegadinha do número solto:** num `columns=`, `"3"` sozinho quer dizer *três
colunas automáticas*; na chave de `widths` de um `tableview`, `"160"` quer
dizer *uma coluna de 160px*. É a mesma gramática lida de dois modos, porque as
duas leituras são o que cada lugar precisa.

```gv
grid("…", columns = "140 fill 80", spacing = 8, row_spacing = 4)
```

**`flow`** — como uma `row`, mas quebra a linha quando não cabe. `spacing`
horizontal, `row_spacing` vertical.

Numa grade longa (capas, fotos, produtos), declare o tamanho do item e só os visíveis são montados:

```gv
scrollable {
  flow(spacing = 25, row_spacing = 19, virtualize = 237, item_width = 134) {
    each @filmes as f (key = id) { Capa(item = @f) }
  }
}
```

`virtualize` é a altura e `item_width` a largura de **cada** item; ver "Listas longas" em
`glacier docs desempenho`.

**`scrollable(direction = vertical)`** — área rolável. `direction` aceita
`vertical` (default), `horizontal`/`h`/`x`, e `both`/`xy`.

| atributo | default | o que faz |
|---|---|---|
| `on_end` | — | ação disparada quando a rolagem chega perto do fim |
| `end_margin` | `600` | a quantos pixels do fim |
| `has_more` | `true` | se ainda há o que carregar; falso cala o `on_end` |
| `follow_end` | `false` | abre no fim e o acompanha enquanto o conteúdo cresce (conversa, log). Rolar para longe do fim solta; voltar a ele prende de novo |

**Carregar mais ao rolar** (glacier-ui 0.197): ponha esqueletos do tamanho do item na própria lista enquanto a página
nova não vem. Ela entra no lugar deles, e a rolagem não pula.

```gv
scrollable(
  height = fill,
  on_end = carregar_mais(),
  :has_more = @tem_mais && !@carregando && @erro == "",
) {
  flow(spacing = 25, row_spacing = 19, virtualize = 237, item_width = 134) {
    each @filmes as f (key = id) { Capa(item = @f) }
    each @esqueletos as e (key = id) { skeleton(width = 134, height = 237) }
  }
}
```

- O `on_end` sai **uma vez** por chegada, inclusive quando o conteúdo nem enche a janela. Arma de
  novo quando a rolagem se afasta, quando o conteúdo muda de tamanho ou quando o `has_more` volta a
  ser verdadeiro.
- Ponha o carregando **e** o erro no `has_more`. Sem o erro, uma rede fora do ar vira um pedido
  atrás do outro: a mensagem de erro muda o tamanho do conteúdo, e isso arma o `on_end`.

**`space`** — espaço vazio. Sem `width`/`height` é o empurrador flexível: dentro
de uma `row` enche só a **largura** (joga o resto para a direita) e dentro de uma
`column` só a **altura**. O eixo transversal é `shrink` — antes da 0.182.4 era
`fill` nos dois, e uma `row` com `space` ao lado de um `scrollable(height = fill)`
ficava com a metade da tela de altura. `width`/`height` declarados sempre vencem.

**`rule`** — linha divisória. `direction="v"` (ou `vertical`) para vertical;
qualquer outra coisa é horizontal.

**`splitter(:sizes = paineis)`** — painéis com alça arrastável entre cada par.
Cada filho direto é um painel.

| atributo | valor |
|---|---|
| `sizes` | **nome da chave** que guarda a especificação de trilhas (`"240 fill"`); o arrasto reescreve a chave |
| `vertical="true"` ou `direction="v"` | empilha na vertical |
| `handle` (default `6`, entre 2 e 24) | espessura da alça |
| `min` (default `60`) | tamanho mínimo de um painel, em pixels |
| `max` | teto de cada painel, na ordem deles (`"360 - 640"`, `-` = sem teto); um número só vale para todos |

A alça redimensiona o painel da esquerda. Quando ele é o flexível e o da direita tem
medida fixa (`"240 fill 400"`), é o da direita que ela redimensiona.

**`stack`** — empilha os filhos **no mesmo espaço**, o primeiro embaixo. É a
única tag em que `x`, `y` e `anchor` de um filho significam alguma coisa:

```gv
stack(width = fill, height = fill) {
  image(source = "fundo.png")  // camada de baixo
  text("v1.2", anchor = bottom-right, class = marca)
  container(x = 20, y = 14, class = etiqueta) {
    text("beta")
  }
}
```

`anchor` aceita os nove cantos: `top-left` (o default de qualquer grafia
desconhecida), `top`, `top-right`, `left`, `center`, `right`, `bottom-left`,
`bottom`, `bottom-right`. Hífen ou sublinhado, tanto faz. `x`/`y` são pixels a
partir do canto superior esquerdo e **ignoram** o `anchor`.

`stack` não pinta fundo por si; o motor insere uma camada base para o
`background` funcionar, mas a caixa que você quer colorida ainda é um
`container` dentro dele.

**`mdiarea` + `mdisubwindow`** — janelas internas, arrastáveis pela barra de
título e redimensionáveis pelo canto inferior direito.

| atributo do `mdisubwindow` | valor |
|---|---|
| `title` | texto da barra |
| `x_var`, `y_var` | **nomes de chave** onde a posição é gravada durante o arrasto |
| `w_var`, `h_var` | idem para o tamanho |
| `default_w` (320), `default_h` (220) | tamanho inicial, enquanto a chave ainda está vazia |

Sem as chaves, a janela não se move: o arrasto grava no contexto, e é do
contexto que a posição é lida no próximo quadro. Sem `x_var`, o `mdiarea` dá a
cada janela uma posição em cascata (`20 + i·24`).
