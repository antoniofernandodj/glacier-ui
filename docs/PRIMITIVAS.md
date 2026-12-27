# Primitivas do motor (`src/widget.rs` + `src/parser.rs` + `src/eval.rs`)

Guia prático — e registro de uma armadilha real — para quem for acrescentar
uma **primitiva** nova ao catálogo (ver a tabela de níveis em
[`BUILTINS.md`](BUILTINS.md) e o backlog em [`PLANO_WIDGETS.md`](PLANO_WIDGETS.md)).
Diferente de um builtin (`impl Component` sobre primitivas existentes), uma
primitiva é um nó **nativo** do motor, mapeado 1:1 a um widget do `iced` — e
por isso mexe nos três arquivos centrais do pipeline de avaliação/render.

Motivado pelo `progressbar` (0.53.0): a primitiva funcionou, mas sumiu da
tela na primeira vez que ganhou uma regra de estilo builtin — não por bug no
widget em si, mas por uma interação sutil com um mecanismo **compartilhado**
de `render_node` que toda primitiva nova herda sem saber. A seção
["A armadilha do `Length::Fill`"](#a-armadilha-do-lengthfill) abaixo é o
porquê; o resto do documento é o passo a passo geral.

## As três paradas de uma primitiva nova

1. **`src/parser.rs`** — um variante em `NodeType` (os campos que o nó
   guarda), um braço no `match` de tags que lê os atributos XML (`Self::get_attr`/
   `get_attr_bool`/`get_attr_num`) e uma entrada em `NodeType::tag_name()`
   (o nome — sempre minúsculo — que um seletor `.gss` de **tag** usa para
   casar o nó, ex.: `ProgressBar {}` == `progressbar {}`).
2. **`src/eval.rs`** — um braço espelhado no `match` gigante de `eval_owned`
   (perto de `NodeType::Select`/`NodeType::Checkbox`): resolve `{template}`
   nos campos string via `process_tpl`, aplica `namespace_action` em ações, e
   — se o widget tiver uma cor/campo próprio (como o `color` do `button`) —
   cai no fallback `.or_else(|| style.color.clone())` para herdar de uma
   classe `.gss`.
3. **`src/widget.rs`** — um braço no `match` de `render_node` que constrói o
   widget do `iced` de fato. É aqui que mora a armadilha abaixo.

Widgets **bindados a uma variável de contexto** (não um valor literal) seguem
a convenção de `textinput`/`checkbox`/`Select`: o atributo guarda o **nome da
chave** (`value="progresso"`), não o valor (`value="{progresso}"` — isso
bindaria contra o valor CRU de `progresso`, uma indireção a mais e quase
sempre um erro de quem está escrevendo o template).

## O mecanismo compartilhado: o wrap de background/borda

No fim de `render_node`, depois do `match` que constrói cada widget, existe um
bloco único que embrulha **qualquer** nó (exceto `container`) num `container()`
extra, se o nó tiver `background`, `border_radius` ou `border_width > 0`:

```rust
// src/widget.rs, perto do fim de render_node
if node.kind != NodeType::Container {
    let bg_opt = background_for(node);
    let br_opt = node.border_radius;
    let bw_opt = node.border_width.unwrap_or(0.0);
    // ...
    if bg_opt.is_some() || br_opt.is_some() || bw_opt > 0.0 {
        let mut c = container(element);
        c = c.width(parse_length(&node.width)).height(parse_length(&node.height));
        // ... pinta background/borda no `.style()` deste container extra
        element = c.into();
    }
}
```

É o que dá a **qualquer** widget (`checkbox`, `textinput`, `toggle`, …) a
capacidade de ganhar um fundo/borda via `.gss` sem cada `match` arm precisar
implementar isso por conta própria — um atalho genuinamente útil, usado o
tempo todo (é assim que uma classe `.card { background: #222; border_radius: 12; }`
funciona em qualquer coisa).

`node.background`/`node.border_radius`/`node.border_width`/`node.border_color()`
são campos **genéricos** do `UiNode` — resolvidos **uma vez por nó**, iguais
para todo `NodeType` (não são exclusivos de nenhum widget). Uma regra `.gss`
de **tag** (`ProgressBar { background: #ccc; border_radius: 3; }`) escreve
exatamente nesses campos genéricos — não existe um jeito de "escopar" essa
regra só para o `.style()` interno do widget, porque o resolvedor de
`.gss`/`eval.rs` não sabe (nem precisa saber) que tipo de nó está resolvendo.

## Campo direto ou acessor? (0.74)

Nem todo atributo genérico é um campo do `UiNode`. Os quentes — `width`,
`height`, `padding`, `background`, `class`, `id`, os numéricos — continuam
campos; os raros vivem em **grupos** alocados só quando usados
(`Look`, `Interact`, `Cond`, `Drag`, `FormBits`, `Pseudo`) e se leem por
**acessor**:

```rust
node.width.as_deref()      // campo:   width, height, padding, background, class, id, …
node.border_color()        // acessor: align_x, align_y, border_color, font, gradient,
                           //          text_align, text_color, text_size, text_bold,
                           //          slot_name                                  (Look)
node.on_press()            // acessor: on_press, on_double_click, cursor, tooltip,
                           //          tooltip_position                       (Interact)
node.set_tooltip(Some(s))  // escrita: sempre `set_<campo>`, aloca o grupo se preciso
```

A regra para escolher, ao acrescentar um atributo genérico novo: **se quase todo
nó de uma tela vai preenchê-lo, é campo; se quase nenhum, é grupo.** O motivo
está no CHANGELOG da 0.74 — cada `Option<String>` no corpo do nó custava 24
bytes em *todos* os nós da árvore, usados ou não.

## O que custa num quadro: caixas pintadas (0.87)

Numa GPU integrada antiga, **pintar** é o item mais caro de uma tela glacier — e
não tem relação com quantos nós ela tem.

Medido numa Intel HD 2500 (Ivy Bridge, 2012), no `examples/componentes_locais`:
**111 nós, 20 caixas pintadas**, janela de 900×720.

| | intervalo por quadro |
|---|---|
| Com pintura | 84–111 ms |
| Sem pintura (`GLACIER_NO_PAINT=1`) | 49–63 ms |
| Render do motor | **0,07 ms** |

As 20 caixas custam **~45 ms por quadro** — metade do total, e seiscentas vezes o
custo do motor inteiro. Uma tela de 300 nós **sem** fundo nenhum roda mais rápido
que uma de 111 nós pintada.

**Por que.** Toda caixa com fundo, borda ou canto arredondado vira um quad que o
`wgpu` sombreia **por pixel** — e canto arredondado é matemática de distância em
cada um deles. O custo é da **área**, não do número: uma caixa que cobre a janela
custa mais que vinte pequenas. E elas se somam por sobreposição: fundo da tela,
mais o do `groupbox`, mais o do `frame` dentro dele são três camadas no mesmo
pixel.

**O que fazer, em ordem de retorno:**

1. **Não pinte a janela inteira.** O tema já pinta o fundo; um
   `column(background = "…", width = fill, height = fill)` por cima é uma camada
   redobrada em cada pixel. Prefira `theme` ou `style` no `screen`.
2. **Menos camadas sobrepostas.** `groupbox` dentro de `frame` dentro de
   container pintado são três passadas na mesma área. Escolha uma.
3. **Canto arredondado só onde se vê.** Numa área grande ele custa o dobro de um
   canto reto e não se nota; guarde-o para as caixas pequenas.
4. **Área importa mais que quantidade.** Vinte crachás pequenos são baratos; um
   painel pintado do tamanho da tela, não.

O `glacier check` aponta a regra cujo `background` é a cor do tema. Quando é de
propósito — uma caixa recuada com o fundo da janela **dentro** de um cartão de
outra cor, onde o fundo é o que a separa —, diga isso na própria regra e o
aviso some (0.185):

```gss
.copy-row__value {
  /* glacier: fundo-proposital */
  background: var(--bg);
  border_width: 1;
}
```

Isto não é limitação do motor — o mesmo custo aparece em `iced` puro com o mesmo
estilo. Numa GPU moderna, some. Vale medir antes de reescrever estilo: os dois
interruptores abaixo dizem em trinta segundos se é este o seu caso.

## Descobrir onde o quadro está indo (0.78)

Antes de otimizar, meça — e meça **dentro do app**, porque o motor é só uma
parte do quadro. `GLACIER_PERF=1` liga um relatório por segundo no `stderr`:

```sh
GLACIER_PERF=1 ./meu-app
```

```text
[glacier perf] 58 quadros em 1.00s = 58.0 fps  |  render 0.43ms méd, 0.71ms p95
               nós 1682  |  motor 2.5% do quadro  |  fora do motor 16.8ms/quadro
```

O motor cronometra a parte dele (percorrer a árvore e montar os `Element`); o
que vem depois — medir o layout, moldar o texto, desenhar na GPU — acontece
dentro do `iced` e do `wgpu`, e sai **por diferença**, do intervalo entre duas
chamadas de `view`.

A linha que decide é **fora do motor**. Se ela come quase todo o quadro,
otimizar o glacier não vai adiantar: a saída é entregar menos nós ao `iced`
(`virtualize`, logo abaixo), reduzir o tamanho da tela, ou aceitar o hardware.

Duas ressalvas para não ler errado: num app folgado boa parte do "fora do motor"
é espera pelo vsync, não trabalho — compare rolando e parado; e com mais de uma
janela aberta as medidas se somam num relatório só.

Desligada, a instrumentação custa a leitura de um `bool` já resolvido por quadro.

### Dois interruptores para isolar a causa (0.87)

O relatório sozinho diz *quanto*, não *por quê*. Estes dois dizem por quê:

| Variável | O que faz | Para que serve |
|---|---|---|
| `GLACIER_PERF_STRESS=1` | pede um quadro por vsync | mede **capacidade**, não demanda. Sem ela, um app orientado a evento fica ocioso entre eventos e o relatório mede a espera — erro que já se cometeu aqui mais de uma vez |
| `GLACIER_NO_PAINT=1` | pula todo fundo, borda e canto arredondado | separa "lento por nós" de "lento por área pintada". A tela fica feia de propósito |

O procedimento que resolve em dois minutos: rode com `STRESS` ligado, anote o
`intervalo méd`; rode de novo com `NO_PAINT` junto e compare. Se o intervalo cair
bastante, o gargalo é rasterização — e a saída é a seção acima, não otimizar o
motor.

## Virtualizar uma lista longa (0.77)

Um `scrollable` entrega ao `iced` **todos** os filhos, e o `iced` mede e
desenha todos — inclusive os que estão fora da tela. Numa lista de 300 cartões
isso é o custo dominante de cada quadro, e nenhuma otimização do motor alcança
(o trabalho é do layout do `iced`, não do render do glacier).

`virtualize` na coluna resolve: o motor monta só os filhos visíveis.

```gv
scrollable(height = fill) {
  column(spacing = 12, virtualize = 300) {
    // 300 = altura de CADA cartão
    each @servicos as s {
      container("…", ...)
    }
  }
}
```

Três coisas para acertar:

1. **A altura é declarada, não medida.** Descobrir a altura real exige o layout,
   que é justamente o trabalho a evitar — a mesma troca do `uniformItemSizes` do
   `QListView`. Todo filho precisa ter a mesma altura, e o valor é a do
   **cartão**; o `spacing` da coluna o motor soma sozinho.
2. **A coluna precisa ser filha direta do `scrollable`.** É onde o motor
   procura, e é o que decide se ele pendura o aviso de rolagem.
3. **Errar a altura não quebra**, só desalinha a barra de rolagem: os vãos de
   cima e de baixo são calculados com o valor declarado.

### A grade que quebra linha (0.196)

No `flow`, a janela não pode ser decidida antes do layout: quantos itens cabem numa linha
depende da largura, e ela só existe depois. Por isso o `flow(virtualize = altura,
item_width = largura)` é outro widget (`src/fluxo.rs`), que monta os itens **dentro** do
layout, como o `responsive` do iced. Quando a área visível alcança uma linha não montada, ele
chama `invalidate_layout`, e o iced refaz o layout antes de desenhar, no mesmo quadro.

Isso dá três diferenças em relação à `column`: rolar não manda mensagem nem refaz a `view`; um
salto da barra de rolagem não mostra faixa em branco; e o `flow` pode estar em qualquer
profundidade dentro do `scrollable`. O preço é a largura declarada, e um item que não pode
passar do tamanho dele.

### Uma `image` de tamanho fixo é outro widget

Com `width` e `height` numéricos, sem `clip_circle` nem `zoom`, a `image` é o `src/imagem.rs`, e não
a do iced. Ele resolve dois custos de uma grade longa:

- **O layout abria cada arquivo** para saber o tamanho natural, que com as duas medidas fixas não
  entra na conta. No renderizador de software, que só guarda as imagens do último quadro, cada layout
  decodificava de novo todas as que estavam fora da tela.
- **Na GPU, uma só thread decodifica, em fila.** Numa rolagem rápida as imagens à vista esperavam as
  que já tinham passado. O motor decodifica com mais threads, e o pedido vale enquanto a imagem está
  na tela: o mais recente vai primeiro, e o que saiu é descartado.

As decodificadas ficam em até 128 MB. Até 64×64 a imagem é decodificada na hora, para um ícone não
aparecer um quadro depois do resto. Uma captura (`screenshot`) também decodifica na hora, porque não
tem um segundo quadro. No navegador, sem threads, quem decodifica continua sendo o iced.

Dê sempre as duas medidas às imagens de uma lista.

Sem `scrollable` acima, com `virtualize="0"` ou com a lista já cabendo inteira
na tela, o nó renderiza normalmente — a virtualização degrada para o
comportamento de sempre, nunca para uma tela vazia.

**Quanto vale** (`tests/perf_arvore.rs`, cartão de ~300px):

| Cartões | Sem | Com |
|---|---|---|
| 40 | 182 µs | 48 µs |
| 80 | 364 µs | 47 µs |
| 300 | 1,81 ms | **47 µs** |

O custo do render vira **constante**: 300 itens custam o mesmo que 10, porque só
10 são montados. E o ganho maior é o que não aparece nessa tabela — o `iced`
deixa de medir e desenhar 290 cartões.

## A armadilha do `Length::Fill`

> **Desde a 0.169**: `column`, `row`, `container` e o embrulho de fundo/borda **não
> forçam mais `Shrink`** quando o nó não declara `width`/`height` — fica o tamanho que
> o `iced` calcula dos filhos (`Column::push` faz `enclose`, o `container` nasce do
> filho). Um bloco cujos filhos são todos `fill` passa a encher, em vez de sumir. O que
> ainda sobrar das variações abaixo, o `glacier test --layout` acusa (layout sem janela,
> `src/medida.rs`).

O `container(element).width(parse_length(&node.width))` do wrap acima usa
`parse_length(&None) == Length::Shrink` quando o nó não tem `width` — o que é
inofensivo para um widget cujo tamanho **natural** já é `Shrink` (um `button`,
um `Select` sem `width` explícito: embrulhar um `Shrink` num `Shrink` não muda
nada). Mas o `progress_bar` do `iced` é **`Length::Fill` por padrão** — e um
`container` `Shrink` ao redor de um filho `Fill` não sabe quanto espaço lhe
dar (o `Fill` precisa de um pai com largura determinada para "encher"), e
colapsa o filho a quase-zero.

Foi exatamente isso que aconteceu: os quatro estilos builtin (`src/style.rs`)
declaram `ProgressBar { background: …; border_radius: … }` como regra de tag —
campos genéricos, então o wrap acima entrava em ação sempre que o app não
desse um `width` explícito à barra. O resultado: a barra "sumia" (colapsada a
1-2px), sobrando visível só o que estivesse ao lado dela (no caso, um
`spinner`) — o sintoma reportado foi "isso que foi colocado foi um spinner,
não um progress bar", quando na verdade os dois widgets estavam lá; um só
estava invisível.

**A correção** (`src/widget.rs`): excluir `NodeType::ProgressBar` da condição
do wrap, já que ele pinta o próprio trilho/borda no seu `.style()` (lendo os
MESMOS campos genéricos diretamente) — o wrap seria redundante de qualquer
forma, então tirá-lo do caminho não perde capacidade nenhuma, só evita o
colapso:

```rust
if node.kind != NodeType::Container && !matches!(&node.kind, NodeType::ProgressBar { .. }) {
    // ...
}
```

### A regra geral daqui pra frente

> **Toda primitiva nova cujo tamanho natural no `iced` seja `Length::Fill`
> (não `Shrink`) por padrão precisa ficar de fora do wrap genérico de
> background/borda** — do contrário, a primeira regra `.gss` de tag que
> declarar `background`/`border_radius`/`border_width` para ela (e é comum
> que um estilo builtin faça isso) a colapsa silenciosamente sempre que o
> template não fixar um `width`. Pinte o próprio background/borda dentro do
> `.style()` do widget (lendo `background_for(node)`/`node.border_radius`/
> `node.border_width`/`node.border_color` como o `progressbar` já faz) — é
> menos código no fim das contas, e evita a ambiguidade Shrink-ao-redor-de-Fill.
>
> São **três** casos hoje: `progressbar`, `slider` (0.66) e `reveal` (0.90).
> O terceiro entra por um motivo mais forte que o tamanho natural: a altura
> dele **é** a animação, e um `container` por fora mediria o filho por conta
> própria, desfazendo o recorte. Fundo e borda de um `reveal` vão no filho,
> que é onde precisam ser recortados junto. O `datetimeedit` (0.68), o `calendar` (0.84) e o
> `pagination`/`rating` (0.85) não entram na lista por outro motivo: eles não
> são widgets do `iced` embrulhados, são **composições montadas em Rust**
> (`row`/`column`/`button`), então já controlam o próprio tamanho — o wrap
> genérico nunca chega a decidir por eles. O `maskedinput` (0.85) é a exceção
> dentro da exceção: ele **é** um `text_input` embrulhado, e por isso repete a
> ressalva dele — só chama `.width()` quando o nó declara uma. O `slider`/`vertical_slider` do iced também nasce
> `Length::Fill` no eixo principal, então ele entrou na mesma exclusão do wrap
> e pinta trilho/cursor no próprio `.style()`, lendo `background_for(node)` e
> a `color` — exatamente o que esta seção mandava fazer.

### A gêmea, do outro lado do eixo: `Fill` dentro de um `scrollable` (0.92)

A armadilha acima é sobre **largura**: um `Shrink` ao redor de um `Fill`
colapsa o filho. Esta é sobre **altura**, e o sintoma é o oposto — nada colapsa,
tudo some.

Um `scrollable` vertical oferece aos filhos um teto de altura **infinito** (é
o que o torna rolável). Qualquer filho que se declare `height="fill"` mede,
então, infinito — e quem somar essa altura para posicionar o que vem depois
empurra tudo para fora da tela.

Foi o que aconteceu com a alça de arrasto do `tableheader` (Onda 6): um
`space` de 1px de largura com `height(Length::Fill)`, para a alça acompanhar a
altura do cabeçalho. Dentro do `scrollable` da tabela, a linha do cabeçalho
passou a medir infinito e o corpo inteiro saiu de vista. **A tabela aparecia
vazia, sem erro nenhum** — nem um `NaN`, nem um `panic`, nem um aviso.

Duas saídas, e as duas foram aplicadas:

1. **No widget:** altura **declarada**, nunca `Fill`, para um elemento que vive
   dentro de um contêiner de altura livre. É a mesma troca do `virtualize`
   (altura declarada em vez de medida) e pelo mesmo motivo.
2. **No layout:** o `src/grid.rs` **ignora altura não-finita** ao computar a
   altura de uma linha. Uma célula que meça infinito simplesmente não vota.

> **A regra, para a próxima primitiva de layout:** ao somar tamanhos de filhos
> para posicionar irmãos, filtre o que não for finito. O teto infinito é
> legítimo (é assim que um scrollable funciona); o que não pode é ele virar a
> altura de uma linha.

### A terceira forma: `fill` numa PROP de builtin (0.94)

As duas acima são de quem escreve a primitiva. Esta é de quem **usa** um
builtin, e é a mais fácil de cometer: a prop `width` de um widget composto quase
nunca é a largura do conjunto — é a de um filho lá dentro.

```gv
spinbox(:value = qtd, width = fill)  // o campo COLAPSA
spinbox(:value = qtd, width = 120)  // é isto
```

No `spinbox` o `width` desce para o `textinput`, e a `row` que segura
campo + degraus é `shrink`. Um `Fill` dentro de um `Shrink` não tem de que
encher, então o campo vira um risco entre os dois botões: os degraus continuam
funcionando, o número não cabe mais.

O sintoma engana porque **metade do widget continua certa** — foi assim que ele
passou por uma revisão e por um teste de árvore avaliada (a árvore estava
correta; o que estava errado era o número que ela carregava).

> **A regra para quem usa:** antes de escrever `width="fill"` numa tag de
> builtin, veja no template dele onde essa prop cai. Se cair num filho dentro de
> uma `row`/`column` sem largura, `fill` não é largura — é colapso. Para
> alinhar um widget desses com campos que preenchem a linha, envolva-o numa
> `Row(width = fill)` com um `Space(width = fill)` ao lado.

### A quarta forma: `Fill` sobrevive, mas do tamanho do IRMÃO (0.96)

As três acima colapsam a quase zero ou somam infinito — o sintoma é sempre
"sumiu" ou "estourou". Esta é mais traiçoeira: o widget **aparece**, do
tamanho errado, e passa por despercebido porque "tem alguma coisa ali".

Achado lendo o flex do `iced` ao caçar outro bug (o `splashscreen` da Onda
11, que no fim era conteúdo passando da janela sem `scrollable` — ver
abaixo): um `column`/`row` sem `width` (`Shrink`) contendo um filho
`height` **fixa** e `width="fill"` — e MAIS algum irmão de tamanho natural
(um `text`, um `button`). O algoritmo de
flex do `iced` (`iced_core::layout::flex::resolve`) mede um item destes numa
**quarta passagem**, condicional, que existe só para quem é fixo no eixo
principal e fluido no cruzado — e o teto que ela usa para o eixo cruzado é o
`cross` que a **primeira passagem** já tinha medido dos irmãos
não-fluidos, não o espaço realmente disponível do container. Na prática: o
filho `width="fill"` mede a largura do irmão mais largo da coluna, não a
largura do app.

```gv
column {
  // Shrink: sem width
  text("Rótulo qualquer")  // mede ~120px, e vira o teto
  button(text = Ação)  // mede ~90px
  splashscreen(height = 220)  // quer width=fill, largura=height fixa
}
// vira ~120px de largura, não a do app
```

O sintoma no ecrã: o widget renderiza, só que espremido na largura do texto ou
botão ao lado — fácil de descrever como "não funciona" sem pensar em largura,
porque a suspeita natural é lógica/estado, não layout.

> **A regra:** um filho `width="fill"` só mede pelo espaço de verdade quando
> TODO ancestral no caminho até um bound determinado (`Fixed` ou a janela) é
> `width="fill"` também — nunca `Shrink`. Não basta corrigir o widget; a
> `column`/`row` que o envolve também precisa de `width="fill"` quando ele
> não está sozinho ao lado de irmãos de tamanho natural.

### E a que não é de `Fill` nenhum: o widget que nasce abaixo da dobra (0.96)

Esta não é armadilha de layout do `iced` — é de quem escreve a TELA, e custou
**três rodadas de correção erradas** no `splashscreen` da Onda 11 antes de
alguém desconfiar dela. Vale escrita porque o sintoma é indistinguível de um
bug de widget:

> *"a splash não aparece — nem na entrada, nem no botão de reabrir."*

O widget estava certo o tempo todo. A árvore avaliada estava certa (o painel
lá, com fundo, na camada de cima, do tamanho certo — verificado com um dump
da árvore, que é exatamente o que o `CLAUDE.md` manda fazer antes de dizer que
funciona). O que estava errado era a **tela**: uma `column` sem
`scrollable` com mais conteúdo do que cabe na janela. O que passa da borda
inferior não some com erro nem com aviso — some em silêncio, e não há barra
para alcançá-lo. O widget defeituoso era o último elemento da coluna.

Duas lições, e a segunda é a cara:

1. **Toda tela cujo conteúdo pode crescer precisa de `scrollable`** — e a
   coluna de dentro dele **não** pode ter `height="fill"` (é a gêmea, logo
   acima). Se duas abas da mesma tela têm scrollable e a terceira não, isso é
   um bug esperando o texto certo para aparecer.
2. **Depurar "não aparece" começa medindo, não teorizando.** As duas primeiras
   tentativas foram hipóteses plausíveis sobre `Length::Fill` — cada uma
   consertava algo real e nenhuma consertava o sintoma. O dump da árvore
   avaliada (dez linhas de `eprintln!` atrás de um `GV_DEBUG_*`) respondeu em
   um minuto o que duas rodadas de leitura de código não responderam: o nó
   está lá, com o tamanho certo. A partir dali, a única pergunta que sobrava
   era *onde ele está desenhado*, não *por que ele não existe*.

### E uma do `iced`, que custa a última coluna (0.92)

A barra de rolagem de um `scrollable` **flutua sobre** o conteúdo por padrão:
ela só reserva espaço quando um `spacing` é declarado na direção
(`scrollable(x).spacing(0)` já basta). Sem isso, o filho é medido contra a
largura inteira e a barra cobre o que estiver na borda direita — numa tabela,
exatamente a última coluna.

`button`/`textinput`/`Select`/`checkbox`/`toggle` não precisam dessa exclusão:
o tamanho natural deles é `Shrink` (ou, no caso do `textinput`, `Fill` mas já
tratado à parte — ver o comentário "iced's own default for `text_input` é
`Length::Fill`" em `render_node`, que só chama `.width(...)` quando
`node.width.is_some()`, nunca deixando o wrap genérico decidir por ele).

## Nem toda primitiva embrulha um widget do `iced`

O passo 3 acima pergunta "qual o tamanho natural deste widget no `iced`?" e
pressupõe que exista um widget do `iced` por trás. Nem sempre existe.

O `datetimeedit` (`dateedit`/`timeedit`/`datetimeedit`, 0.68) é uma
primitiva que o `render_node` **compõe**: uma `row` de `button`s (as seções),
`text` (os separadores), uma `column` com as setas, tudo dentro de um
`container` que desenha a borda. Nada disso é um widget novo do `iced`.

O `calendar` (`calendar`/`monthyearpicker`/`daterangepicker`, 0.84) é o
segundo, e mais extremo: uma `column` de `row`s de `button` — a grade 7×6 — mais
o cabeçalho de navegação, tudo montado num laço. Ele é a demonstração prática do
sinal abaixo: o `PLANO_WIDGETS.md` listou o `grid` (`QGridLayout`) como
pré-requisito do calendário por três revisões, o que só faria sentido para um
**builtin** (cujo template é markup e precisaria de uma grade declarativa). Em
Rust, grade é um `for`, e o `grid` deixou de estar no caminho crítico.

Vale saber quando esse caminho é o certo, porque ele parece "coisa de builtin":

- Se dá para compor **em markup**, com props, é **builtin** — é mais barato e o
  app pode sobrescrever.
- Se a composição precisa de dados que o **template não consegue derivar**, é
  primitiva. Foi o caso aqui: para desenhar `13` e `45` em seções separadas, um
  template precisaria ler partes de uma chave cujo *nome* vem de uma prop — a
  indireção `{{value}}` que o interpolador não tem. Em Rust, partir a string é
  uma linha.

O sinal prático: **um builtin que só funcionaria se o interpolador tivesse mais
uma capacidade é, quase sempre, uma primitiva mal classificada.**

### Os três sinais, depois de seis casos (0.85)

O sinal acima é o primeiro de três, e o projeto já usou os três. Vale a lista,
porque ela **prevê** — o `grid` e o `flow` da Onda 6 caem no segundo antes de
alguém escrever uma linha deles:

1. **O template precisaria ler uma chave cujo *nome* vem de uma prop** — a
   indireção `{{value}}`. Casos: `timeedit` (0.68), `calendar` (0.84),
   `maskedinput` (0.85).
2. **A repetição é dirigida por um *número*, não por uma coleção.** O `for_each`
   do motor lê uma chave com um array JSON. A janela `4 5 6` de uma paginação e
   as cinco estrelas de uma nota não existem em array nenhum: são derivadas de
   `total` e de `max`. A alternativa de builtin — o app calcular o
   array e passá-lo por `items=` — é exatamente o trabalho que o widget existe
   para poupar. Casos: `pagination` e `rating` (0.85), `grid`
   (`columns="3"`) e `flow` (0.92) — os dois **previstos por escrito** por
   esta lista antes de alguém tocar neles, que é o que uma regra útil faz.
   Continua previsto: `pageindicator`.
3. **O widget precisa de um evento que o markup não expõe.** Há `on_press`,
   `on_double_click`, `cursor` e `tooltip` em qualquer nó — não há `on_enter`.
   Caso: o hover do `rating` (0.85), e o da faixa do `daterangepicker`
   (0.84).

Um **quarto** apareceu na Onda 5, e ele é de outra natureza: os três acima são
sobre o que o markup não sabe *dizer*; este é sobre o que ele não tem *onde*
pôr.

4. **O widget precisa de uma CAMADA, não de nós.** Um painel que sai do fluxo,
   se mede contra a janela e vira para o outro lado quando não cabe não é
   composição de `row`/`column` — é um `iced::advanced::Overlay`. Casos:
   `popover`, `popup`, `autocomplete` e o `calendar_popup` do `dateedit`
   (0.92), todos sobre `src/anchored.rs`.

   O sinal irmão, do lado do layout: **se a medida de um filho depende dos
   irmãos dele, é primitiva.** A largura de uma coluna é o máximo das células
   dela, e uma `row` de `column`s não consegue saber isso — cada coluna mede só
   os próprios filhos. Casos: `grid`, `tableview`, `tableheader` e
   `columnview` (0.92), todos sobre `src/grid.rs`.

O contrário também vale, e a Onda 4 tem o exemplo: `listview`, `accordion`,
`toolbox` e `buttonbox` são **builtins** porque nenhum dos três sinais aparece
neles — repetem sobre uma coleção de verdade, comparam com `equals`/`contains`
e reagem a clique.

## Uma primitiva que anima o **layout** (0.90)

O `reveal` (`src/reveal.rs` — o corpo de um `accordion`/`toolbox`
abrindo e fechando) é o primeiro nó cujo **tamanho** muda entre um quadro e
outro sem que a view seja reconstruída. Isso muda duas coisas no passo 3:

1. **O `layout()` lê o estado da animação**, e o `update()` precisa chamar
   `shell.invalidate_layout()` a cada quadro da transição — sem isso o `iced`
   reusa a medida do primeiro quadro e a tela fica parada. O padrão completo
   (as cinco peças) está em [`ANIMACOES.md`](ANIMACOES.md).
2. **O filho transborda**, e tem que ser contido em três frentes: desenho
   (`renderer.with_layer`), ponteiro (cursor mascarado fora da parte visível) e
   overlay (`None` enquanto a transição corre). A tabela em `ANIMACOES.md`
   lista o sintoma de cada uma.

O sinal para reconhecer o caso, quando aparecer o próximo: **se o widget
precisa de um relógio, é primitiva** — não importa o quanto o markup pareça
suficiente. Um builtin não tem onde guardar progresso entre rebuilds da view
nem como pedir o quadro seguinte.

`axis="x"` (0.92) anima a **largura** em vez da altura, para a gaveta lateral do
`drawer`: as três frentes de contenção acima valem iguais, só que contra a
faixa horizontal.

## Uma primitiva que vive numa camada de cima (0.92)

`src/anchored.rs` é a primeira do projeto a implementar
`iced::advanced::Overlay`, não só `Widget`. Ela tem **dois** filhos e os
renderiza em camadas diferentes: o gatilho fica no fluxo, o painel vai para uma
camada acima de tudo quando aberto.

Três coisas que só aparecem nessa posição, e que valem para a próxima:

1. **O overlay recebe os eventos ANTES da árvore normal**, e se ele consumir um,
   a árvore de baixo não o vê (`UserInterface::update` do `iced_runtime`). É o
   que faz ▲▼/Enter de um `autocomplete` ganharem do `text_input` focado sem
   listener global nenhum — e o que faz o clique que fecha um painel não chegar
   a mais nada.
2. **O `Widget::update` é a única forma de reagir a um clique no gatilho antes
   dele.** Um `button` **consome** o pressionar dentro dos limites dele, então
   um `mouse_area` por fora nunca dispararia. Quem manda na ordem é o widget que
   embrulha os dois.
3. **A âncora é `layout.bounds() + translation`.** Sem somar o `translation`, um
   painel dentro de uma lista rolada nasce onde o gatilho *estaria* sem rolagem.

## Uma primitiva que mede os filhos em duas passadas (0.92)

`src/grid.rs` é a primeira cujo `layout()` **mede cada filho duas vezes**: uma
com limites frouxos, para saber o tamanho natural dele; outra contra a largura
definitiva da coluna, que só existe depois de a primeira passada terminar.

É o preço de qualquer motor de layout de tabela, e ele é conhecido. O que **não**
se paga com ele é a virtualização: para uma grade longa, `virtualize` na coluna
de dentro de um `scrollable` continua sendo a saída (ver acima).

## Uma primitiva que **desenha** (0.93)

A Onda 7 pôs sete primitivas no `canvas` do `iced` — `dial`, `gauge`,
`lcdnumber`, `sparkline`, `linechart`, `barchart`, `piechart` — e a
caixa de ferramentas delas mora em `src/canvas.rs`. O que se aprendeu ali, e que
vale para a próxima:

### O `canvas` é capacidade, não tag

O `iced` tem `canvas`, e a tradução literal do `QGraphicsView` seria expor um
`canvas` com um callback de desenho em Rust. **Não foi feito**, e a razão é a
promessa da primeira linha do `README`: estrutura, estilo e comportamento
declarados. Uma superfície de desenho livre devolve ao app um bloco imperativo
que o `.gv` não lê, o `.gss` não estiliza e o Luau não alcança — três regressões
para ganhar uma. Se um dia sair um `canvas`, sai como **vocabulário
declarativo** (`<path>`, `arc`, `circle` interpolando o contexto).

### O `Program::State` não é estado do app

O `canvas::Program` do `iced` tem um `State` próprio, guardado na árvore de
widgets. Ele vale para o que **morre com o gesto** — se a alça de um `dial`
está presa agora —, nunca para o valor: o valor mora na chave que o markup
nomeia, como no `slider` e no `rating`. É o que faz N medidores conviverem
numa tela sem se ver, e é a terceira vez que um item catalogado como "exige
estado por instância" (`●`) desce para primitiva por esse motivo — depois do
`spinner` (0.66) e do `rating` (0.85).

### `Builder::arc` sempre começa um sub-caminho

A armadilha cara desta onda. O `arc` do `iced` chama `Builder::ellipse`, e essa
função faz `move_to` **sempre**. Ou seja: dois arcos no mesmo `Path` viram dois
sub-caminhos soltos, e o `close()` fecha coisa nenhuma. Um anel construído como
"arco externo de ida, arco interno de volta" preenche errado — as fatias de uma
pizza saem com pedaços faltando perto do centro e as faixas de um `gauge`
preenchem até o miolo em vez de ficarem no anel.

`crate::canvas::arco` e `crate::canvas::anel` desenham por **polilinha**, um
segmento por grau: um caminho só, e o `close()` fecha o que se espera. Um grau
num raio de 100px dá cordas de ~1,7px, invisíveis.

### O renderizador de software recortava errado na 0.14.0 (resolvido na 0.14.1)

Não é do motor, mas custa o mesmo tempo se não se souber: o `iced_tiny_skia`
0.14.0 aplica a transformação **duas vezes** ao recorte de um grupo de
primitivas. O sintoma é específico e enganoso: o primeiro canvas da tela sai
cortado em cima e à esquerda, **todos os seguintes somem**, e o texto de todos
eles continua aparecendo (o texto segue outro caminho). Só morde quem cai no
renderizador de software — numa GPU sã o `iced_wgpu` desenha certo.

**Resolvido na 0.14.1**, que traz essa correção e mais duas do mesmo tipo (a
ordem da multiplicação ao desenhar primitiva e texto). O repositório carregou uma
cópia corrigida em `vendor/iced_tiny_skia` entre a 0.93.0 e a 0.94.2; ela foi
apagada quando a 0.14.1 saiu. Se o sintoma aparecer, confira a versão resolvida
com `cargo tree -i iced_tiny_skia` — ver `TROUBLESHOOTING.md`.

### Um substantivo comum não vira tag

Um nome de tag comum **rouba o nome de todo componente** que o app der a ele —
o parser mapeia a tag antes de procurar componentes, então um `component(name =
...)` do app passava a ser ignorado em silêncio. Por isso uma tag nova usa o
nome do widget (`linechart`, `gauge`), nunca um substantivo que um app usaria
para um componente próprio. Há teste para isso.

**E há uma segunda metade da regra, que a Onda 9 descobriu pisando nela:** o
nome também não pode ser o de **outra tag**: o `match` casava no braço de cima e
o de baixo virava código morto. Esta metade é
barata porque o compilador a pega (`unreachable pattern`); a primeira, não, e é
por isso que ela custou mais.

## Uma primitiva que ARRASTA (0.95)

Duas famílias, e a diferença entre elas não é o gesto — é se o widget tem
**filhos**.

**Quem desenha a si mesmo num `canvas` já tem onde guardar o arrasto.** O
`Program::State` é por instância e o `iced` o entrega de graça: `dial` (0.93),
`rangeslider`, `tumbler` e `rubberband` (0.95) guardam ali *qual ponta
está presa*, *desde que y* — e **nunca o valor**, que é do app e mora na chave
(ver "O `Program::State` não é estado do app", acima).

**Quem tem filhos não tem esse luxo**, e é para isso que existe o `crate::grip`
(`src/grip.rs`): o arrasto acontece *entre* os filhos, num quadro em que o
widget já não existe como valor. Ele mora numa chave do motor (`__grip`), **uma
por app** — só se arrasta uma coisa por vez numa tela. O `splitter` e o
`swipeview` passam por ali, e a alça de coluna do `tableheader` (0.92)
passou a passar.

Duas armadilhas, as duas já resolvidas dentro do `grip` — mas saiba que existem
antes de escrever a próxima:

1. **O zero do arrasto não é o clique.** Enquanto não há alça presa o motor não
   escuta o mouse (`precisa_do_cursor`), então `last_cursor_pos` guarda a
   posição de um menu aberto meia hora atrás. Um `Arrasto` nasce com
   `origem: None` e é o **primeiro movimento** que a ancora: custa um quadro que
   ninguém vê e é exato daí em diante. Um `mouse_area::on_press` também não
   serve — ele só sabe a posição relativa aos próprios limites, que não mede um
   arrasto.
2. **O listener só existe entre o pressionar e o soltar.** Ligar o
   `listen_with` do movimento para sempre estrangula a rolagem do app inteiro: a
   medição está em `precisa_do_cursor`, e é 70 movimentos por segundo dando 65
   quadros contra 110 dando 10. A mesma economia condicional vale para o
   **ticker** do `delaybutton`, que só é registrado enquanto a chave `__hold`
   existe (`precisa_do_relogio`).

E o soltar é um só: `EngineMessage::DragEnd`, que já encerrava o arrasto de uma
lista reordenável. Não invente um segundo — o botão do mouse é um.

## Uma primitiva que faz a conta que o builtin não pode (0.94)

A `wizardnav` (`src/wizard.rs`) nasceu de uma contradição que apareceu ao
escrever o `wizard` da Onda 8, e o critério que saiu dela vale para o próximo
widget composto:

- um wizard **hospeda páginas**, e página é `slot` — mecanismo de
  **componente**. Uma primitiva não tem slots;
- mas um builtin é um **template**, e template **não calcula**. Dizer "este é o
  primeiro passo, então `Voltar` fica inerte" exige achar `active` dentro de
  `steps`, e não há como escrever isso em markup.

A saída é a mesma que o `tabs`/`tabbar` já usava sem nomear: **partir em
dois**. O `wizard` é o builtin que compõe; a `wizardnav` é a primitiva que
faz a conta e desenha os botões.

> **O critério:** slots pedem builtin, contas pedem primitiva — e um widget que
> precise dos dois **é dois widgets**.

Duas peças tornam isso barato, e as duas já existiam:

1. **`EngineMessage::ContextPatch`** deixa a primitiva **escrever a chave
   sozinha**, sem `update` de componente nenhum. É o caminho que a
   `pagination` (0.85) abriu, e é por isso que o `wizard` não tem um braço
   de `update` para "avançar".
2. **O botão inerte no limite.** Um builtin não consegue desabilitar um botão
   por condição — foi o limite conhecido que fez a `pagination` subir de nível
   na 0.85, e é o mesmo aqui: `Voltar` no primeiro passo fica inerte, não some.
   Sumir faria a fileira dançar a cada passo, com o `Avançar` mudando de lugar
   debaixo do cursor.

### Um `slot` atravessa a fronteira de um componente aninhado (0.170)

Até a 0.169 não atravessava, e falhava **em silêncio**: o `slot()` escrito entre
as tags de um componente usado **dentro** de outro não achava balde nenhum, e a
página saía em branco. Desde a 0.170 ele se resolve contra o conteúdo do
componente de fora — é o repasse, com a escrita do Vue:

```gv
// Externo.gv — repassa o que recebeu ao Interno
component {
  Interno {
    slot()                              // o anônimo de fora → o anônimo de dentro
    slot(name = rodape, slot = rodape)  // o `rodape` de fora → o `rodape` de dentro
  }
}
```

Duas regras que fecham o resto do silêncio:

- **slot nomeado que o componente não declara é avisado** na carga, com a lista
  dos que ele declara. Antes, `text("x", slot = rodap)` sumia calado (o conteúdo
  continua não aparecendo — o aviso diz por quê). Não vale
  quando o template escolhe o slot por valor (`slot(name = @active)`, o caso de
  `tabs`/`stackview`/`wizard`): aí qualquer etiqueta pode casar.
- **o conteúdo repassado chega sem etiqueta**: o `stackview` dentro de um
  `wizard` que fizesse `stackview { slot(name = @active) }` recebe a página
  ativa como conteúdo **anônimo** — o `slot(name = @active)` do template do
  `stackview` não a acha pelo nome. Repasse para o slot certo
  (`slot(name = @active, slot = …)`) ou monte a coluna, como o `wizard` faz.

## Quatro armadilhas que falham EM SILÊNCIO (0.94)

As quatro custaram um widget que aparecia vazio ou errado **sem erro nenhum**, e
nenhuma é específica de diálogos. Se um template seu desenha menos do que
deveria, comece por aqui.

> **Desde a 0.169** (`PLANO_LINGUAGEM_GV_GSS.md`): a 1 e a 2 não existem na forma
> nova — `@x is empty` entende texto, lista, objeto e ausente, e `in` aceita lista
> literal, array JSON ou texto separado por vírgula **ou** espaço. As formas antigas
> abaixo (`empty =`, `one_of =`) seguem com o comportamento descrito, depreciadas.
> A 3 (`value =` sem `:`) já era erro no `.gv` estrito.

**1. `empty`/`not_empty` são sobre arrays JSON, não sobre strings.**

```gv
template(if = @rotulo, not_empty = true) { … }   // NUNCA casa com um texto
if @rotulo != "" { … }          // é isto que se quer
```

`json_array_is_empty` tenta ler o valor como array; um texto comum não é um
array válido e conta como **vazio**. O teste existe para `listview(items)` e
companhia, e o nome dele engana.

**2. `one_of` separa por ESPAÇO, não por vírgula.**

```gv
template(if = @kind, one_of = "int,double") { … }   // um token só: "int,double"
template(if = @kind, one_of = "int double") { … }   // dois tokens
```

O simétrico dele, o `contains`, aceita vírgula **e** espaço — porque lá a lista é
montada por código de app. Aqui a lista está no markup, e o markup escreve
espaço.

**3. `value` de um widget de valor é NOME DE CHAVE, não interpolação.**

```gv
progressbar(value = @progresso)  // procura a chave chamada "42"
progressbar(:value = progresso)  // lê a chave `progresso`
```

O `:` é a marca de **ligação**: diz que o valor é o nome de uma chave, e não um
texto nem um dado interpolado. Antes de ler o XML, o motor troca `:value` por `bind_value` (dois atributos de
nome diferente; ele aceita os dois onde lê `value`), e o parser **avisa** (e o `.gv` **recusa**) uma ligação escrita sem
ele, com a linha — é o que tira esta armadilha do silêncio. A lista do que é
ligação está em `src/bindings.rs`; um primitivo novo com um campo `*_var` entra
lá.

Vale para `progressbar`, `slider`, `dial`, `textinput`, `colorwheel` —
todo widget cujo valor mora numa chave. A interpolação é para *mostrar* o valor
(`content="{progresso}%"`), não para ligá-lo.

**4. Nem todo atributo numérico aceita `{interpolação}`.**

Só os que entram no `numeric_templates` — `size`, `spacing`, `border_radius`,
`border_width`, `max_width`, `max_height`. O `min`/`max` de um `progressbar` ou
de um `slider` é lido com `parse_f32` **no parse**, então `max="{total}"` não
resolve e cai no default, calado.

Quando o limite precisa vir do dado, a saída é normalizar o valor: o
`progressbar` do `ProgressDialog` desenha numa escala fixa 0–100 e quem calcula
a porcentagem é o `progress_set`, onde o `max` está à mão.

**Como testar as quatro.** Nenhuma aparece num teste que escreve a chave e lê a
chave de volta. O que as pega é olhar a **árvore avaliada**: o ramo que deveria
existir está lá? O `value_var` do widget é o nome que você escreveu, ou o valor
interpolado? Ver `tests/onda8_dialogos.rs`, que passou a contar folhas e a
procurar tipos de nó em vez de confiar no contexto.

## Checklist para uma primitiva nova

1. `NodeType` em `parser.rs` + braço de parse + `tag_name()`.
2. Braço espelhado em `eval.rs` (`process_tpl`, `namespace_action`, fallback
   pra `style.*` se houver campo de cor/texto próprio).
3. Braço de render em `widget.rs`. Pergunte: **qual o tamanho natural deste
   widget no `iced` (`Length::Fill` ou `Shrink`)?** Se for `Fill`, exclua-o do
   wrap genérico de background/borda (ver acima) e pinte background/borda
   você mesmo no `.style()` do widget.
4. Se o widget aceitar uma cor/valor por classe `.gss`, teste com uma regra
   de **tag** (`MeuWidget { background: … }`) sem `width` no nó — é
   exatamente esse caso que expõe a armadilha acima; um teste só com `class`
   + `width` fixo (como os exemplos costumam escrever) não pega o bug.
5. Se o widget puder aparecer dentro de um `scrollable`, confira que **nenhum
   filho dele mede `height="fill"`** — o teto vertical ali é infinito, e o
   sintoma (tudo abaixo sai da tela) não produz erro nenhum. Ver a gêmea da
   armadilha do `Length::Fill`, acima.
6. Se a primitiva **desenha** (`canvas`), releia a seção acima: `arc` começa
   sub-caminho, o `Program::State` não é estado do app, e o nome
   não pode ser um substantivo que um app usaria para um componente dele — nem
   o de outra tag.
7. Se a primitiva **arrasta**, pergunte primeiro se ela tem filhos: sem filhos o
   arrasto vive no `Program::State`; com filhos, no `crate::grip`. Nos dois
   casos o **valor** vai para a chave que o markup nomeia, e o soltar é o
   `DragEnd` que já existe.
8. Exemplo em `examples/` + linha no catálogo do `PLANO_WIDGETS.md` (status
   ✅) + linha na tabela de tags do `README.md`.

## `surface`: a grade de células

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
| `on_move` | — | ao soltar noutra célula, o último argumento é `{ key, keys, column, row, columns, order, positions }`; `positions[key]` diz onde **cada** item está agora, e `keys` quem foi arrastado (ver abaixo). Sem ele, nada arrasta |
| `on_select` | — | o último argumento é `{ source, keys, ctrl, shift, order }`; `source` é `click`, `context` (botão direito num item fora da seleção), `rect` (o laço) ou `background`. Sem ele, não há seleção |
| `color` | `#2F81F7` | o laço e o destino do arrasto |

**Arrasto em grupo (0.192).** Arrastar um item `selected` leva junto os outros
selecionados que são `movable`. `key`/`column`/`row` continuam sendo do item que o mouse
segura; `keys` traz o grupo (só `key`, fora de um grupo). O app aplica a todos o mesmo
deslocamento, `column - positions[key].column` e `row - positions[key].row`; a `surface`
já o limitou para nenhum sair pelos lados ou pelo topo.

A `surface` não decide nada: nem a colisão (o arrastado pode cair em cima de outro)
nem a seleção. O app grava `items` de novo. Um item que não cabe mais (a janela
encolheu) ou que caiu numa célula ocupada é **desenhado** na primeira livre, sem tocar
na célula declarada. O arrasto só começa depois de 6 px, então o clique do conteúdo
continua valendo; com `on_select`, `Ctrl`/`Shift`+clique é da seleção e não chega a
ele. `Esc`, outro botão do mouse ou soltar fora da grade desistem. Dentro de um
`scrollable`, o vazio abaixo do último item também é fundo.

### `draggable` e `dropzone`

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

### Por que são assim (0.188)

1. **O gesto mora no widget.** Arrasto e laço ficam no estado da árvore do `iced`; o
   app ouve uma vez, ao soltar. A carga de um `draggable` fica numa célula da thread da
   interface, porque origem e destino não se conhecem.
2. **Uma camada que responde `mouse_interaction` esconde o ponteiro do que está
   embaixo** (`UserInterface::update` do `iced_runtime`). A etiqueta que segue o mouse é
   uma camada e por isso não responde; quem mostra o cursor é o próprio `draggable`.
3. **Quem recebe pode vir antes ou depois de quem solta na árvore.** A carga só é
   limpa no evento seguinte ao soltar.
