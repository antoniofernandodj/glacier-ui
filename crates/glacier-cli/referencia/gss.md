## A folha de estilo (`.gss`), por inteiro

O `.gss` é CSS **de propósito reduzido**: não há herança de propriedade (a
cor de um `column` não desce para os `text` dele) nem shorthand. Uma regra casa
um nó e aplica as propriedades que esse nó entende.

### Os seletores

As três formas simples:

| forma | casa |
|---|---|
| `.cartao { }` | qualquer nó com `class="cartao"` (o atributo aceita várias, separadas por espaço) |
| `#salvar { }` | o nó com `id="salvar"` |
| `button { }` | o **tipo** do nó: uma primitiva (`column`, `text`, `button`) ou o nome de um componente no uso (`card`) |

E elas se **combinam** como no CSS (0.122):

| forma | casa |
|---|---|
| `row.p-2`, `.a.b`, `button#ok` | **composto**: o nó que tem tudo isso ao mesmo tempo |
| `row > text` | um `text` **filho direto** de um `row` |
| `.lista text` | um `text` em **qualquer profundidade** dentro de `.lista` |
| `*` | qualquer nó |

```gss
row.servico > text.nome          { bold: true; }
row.servico.parado > text.nome   { color: var(--fraco); }
.compacta .lista > row.servico   { padding: 4 10; }
```

É o que dispensa a classe "de cola" em cada nó: o markup dá papéis
(`servico`, `nome`) e o lugar na árvore escolhe a regra. A classe de um
ancestral pode ser **dinâmica** (`class="tela {densidade}"`) — trocar o valor
reestiliza a subárvore inteira, inclusive itens de `foreach`. Exemplo completo:
`examples/seletores` (e `_luau`, e as versões `gv`).

Duas regras de árvore que não são óbvias:

- a **raiz de um componente** responde pelo tipo do template e pelo uso: com
  `Card(class = destaque)` cuja raiz é um `column`, tanto `Card > text` quanto
  `column > text` alcançam os filhos, e `.lista > Card.destaque` alcança a raiz;
- o **conteúdo de slot** tem o **uso** como pai: em `Caixa(class = c) { text }`,
  `.c > text` casa.

Fora da gramática — e **erro de parse com o motivo e a alternativa**, não regra
ignorada: os combinadores de irmão (`+`, `~`), `[atributo]`, `::pseudo-elemento`
e `:estado` num **ancestral** (o estado vem do widget no desenho; para o vizinho
reagir ao hover de um cartão, use classe condicional `class:x--on = …` no `.gv`,
ou faça do cartão um `button`). Uma lista separada por vírgula vale
(`.a, .b { }`) e é expandida em regras independentes.

Mais três famílias de seletor (0.169):

| forma | casa |
|---|---|
| `:not(.a, button)` | o composto que **não** casa nenhum dos argumentos |
| `:is(.a, .b) > text` | qualquer um dos argumentos — o atalho da vírgula no meio do seletor |
| `:first-child`, `:last-child`, `:only-child`, `:nth-child(an+b)` | a posição do nó entre os irmãos |

No `:nth-child` valem `odd`, `even`, um número (`3`) e `an+b` (`2n+1`, `-n+3`).

E **aninhamento** com `&`, como no CSS moderno — o `&` é o seletor do bloco de
fora:

```gss
.btn {
  padding: 8 15;
  &:hover    { background: var(--hover); }   /* .btn:hover */
  &--primary { background: var(--green); }   /* .btn--primary (BEM) */
  .icone     { size: 12; }                   /* .btn .icone */
}
```

**A ordem de especificidade**, do mais fraco ao mais forte:

```
*  <  tag  <  composto só de tags  <  classe  <  composto com classe
   <  id  <  composto com id  <  atributo inline no .gv
```

Por dentro de cada degrau vale a conta do CSS — `(ids, classes + estados,
tags)` —, então `row.servico.parado > text.nome` (0,3,2) vence
`row.servico > text.nome` (0,2,2), que vence `.nome` (0,1,0). Um `#salvar` fora
de `@media` ainda vence uma `.botao` dentro de `@media` — o degrau mais alto
ganha, a `@media` só desempata dentro do mesmo degrau. E o atributo escrito no
markup vence tudo, o que é a razão de a convenção deste projeto tirar estilo do
`.gv`: um `size = 12` inline torna a classe inalcançável.

Regras de mesmo seletor **mesclam**, não se sobrescrevem: um segundo bloco
`.cartao { }` acrescenta o que declara e preserva o resto.

### Todas as propriedades

São estas, e só estas. Qualquer outra é **ignorada com um aviso** que diz o
arquivo, a linha e — quando o engano é hífen vs. sublinhado (`border-radius`)
— o nome certo. Com `app(gss_strict = true)` o aviso vira **erro**.
`border-bottom` e `margin` não existem.

Numa forma de `canvas` (Onda 13), `fill` é apelido de `background`, `stroke`
de `border_color` e `stroke_width` de `border_width` — não são propriedades
novas, é o mesmo campo com o nome do domínio.

| propriedade | apelidos | valor |
|---|---|---|
| `width` | `w` | `fill`, `fill 2`, `shrink`, número |
| `height` | `h` | idem |
| `padding` | — | 1, 2 ou 4 números |
| `spacing` | — | número |
| `align_x` | `align_x` | `start`, `center`, `end` |
| `align_y` | `align_y` | idem |
| `background` | `bg` | `#rrggbb`, `#rrggbbaa` |
| `gradient` | — | `"180 #a #b"` — ângulo opcional + 2 ou mais cores; vale também em `button` |
| `border_radius` | `border_radius` | número, ou 2/4 por canto: `border_radius: 0 6 6 0;` (a ordem do CSS) |
| `border_width` | `border_width` | número |
| `border_color` | `border_color` | cor |
| `color` | — | cor do conteúdo (texto, ícone…) — **mas, no padrão `legacy`, num `button` é a cor de FUNDO**; ver "Cor" abaixo |
| `text_color` | `text_color` | cor do rótulo de um `button` no modo `legacy` (default branco) |
| `size` | — | corpo da fonte (num `button`, o do rótulo) |
| `bold` | — | `true`/`false` — atalho do peso 700, **mantém a família da regra** (0.169; antes caía na sans do sistema) |
| `font_weight` | — | `100`…`900`, `normal` (400) ou `bold` (700) |
| `font_style` | — | `italic`, `normal`, `oblique` |
| `font` | `font_family` | nome da família carregada; `mono` resolve a do app (`app(mono_font = "…")`) ou a do sistema |
| `line_height` | — | `1.4` (múltiplo do `size`) ou `20px` |
| `text_align` | `text_align` | `start`, `center`, `end` |
| `box_shadow` | — | `x y desfoque cor`: `box_shadow: 0 2 8 #00000066;` |
| `opacity` | — | `0`–`1` ou `%` |
| `transition` | — | `background 400ms ease-out` — ver `docs/GSS_MODERNO.md` |
| `display` | — | `none` esconde; qualquer outro valor mostra (`hidden: true` é a forma depreciada) |
| `visibility` | — | `hidden` não pinta nem recebe o mouse, e guarda o lugar e o estado (a rolagem, o texto de um campo); `visible` traz de volta |
| `cursor` | `cursor_icon` | ver a tabela de `cursor` acima |
| `max_width` | `max_width` | número |
| `max_height` | `max_height` | número |
| `direction` | — | `row` \| `column` — **troca o eixo** de um `row`/`column` (0.187). Só nessas duas tags; noutro nó é propriedade ignorada. Os atributos do eixo **não** acompanham: `align_x` continua `align_x`. Escrever `direction =` no nó trava a prop para a folha |
| `container` | — | `true`/`false` — mede este nó para o `@container` do que está dentro dele. Pede `width: fill` ou um número (ver `@container`) |
| `columns` | — | número ou trilha — o `columns` de um `grid` (0.187). O atributo inline no nó **vence** a folha: um grid responsivo não escreve `columns =` no markup |
| `hidden` | — | `true`/`false` — **depreciado**, use `display: none`/`display: flex` |

`letter_spacing` é **erro com o motivo**: o iced 0.14 não desenha espaçamento
entre letras.

O motor só aceita a forma com sublinhado, a mesma dos atributos do `.gv`.

### Pseudo-estados

Cinco de interação, pendurados no **último** seletor — `.botao:hover`,
`row > button:hover`. Num **ancestral** valem `:hover` e `:active`
(`.cartao:hover .cartao__titulo`, `.cartao:active .cartao__titulo`): o motor
rastreia o ponteiro sobre o nó do cartão (só quando existe uma regra assim) e
recolore os filhos. O aperto sobre um `button` de dentro é do botão, não do
cartão. `:focus` num ancestral é erro de parse, com a alternativa na mensagem (classe condicional,
`:class.x--on = …`):

```gss
.botao          { background: #313244; }
.botao:hover    { background: #45475A; }
.botao:active   { background: #585B70; }   /* `:pressed` é apelido */
.botao:focus    { border_color: #89B4FA; }
.botao:disabled { color: #6C7086; }
.campo:invalid  { border_color: #F38BA8; } /* controle de form reprovado */
```

Um estado declara só o que **muda**; o resto vem da regra base.

`:hover`/`:focus`/`:active`/`:disabled` são estados nativos do widget. `:invalid`
é do motor: acende num `form_control` enquanto o `{erro_campo}` dele estiver
preenchido (ver "Validação declarada no próprio `form`"). Hoje pega em campos
de texto (`input`, `maskedinput`) e no campo de um `spinbox`; o
`checkbox` não tem gancho de estilo — ele se destaca só pelo `{erro_campo}`.

### Variáveis

`:root` é o único seletor que não casa nó nenhum: ele declara tokens.

```gss
:root {
  --fundo:  #1E1E2E;
  --texto:  #CDD6F4;
  --acento: #89B4FA;
  --fraco:  #7F849C;
}

.rotulo { color: var(--fraco); size: 12; }
.cta    { background: var(--acento); color: var(--fundo); }
```

`var(--nome, #fallback)` aceita um valor de reserva. Os tokens de **todas** as
folhas ativas são juntados antes da substituição, então uma paleta declarada uma
vez no `app.gss` global resolve `var()` dentro de um `style { … }` ou de um
`link(…, scoped = true)` de componente.

### Onde a folha vale

| forma | alcance |
|---|---|
| `link(rel = stylesheet, href = "app.gss")` | o app inteiro |
| `link(rel = stylesheet, href = "cartao.gss", scoped = true)` | só o componente ou a tela que a declarou; `href` ao lado do `.gv` |
| `style { … }` | só o arquivo |
| `style(global = true) { … }` | o app inteiro |
| qualquer uma, num arquivo de biblioteca (`@nome/…`) | só ele; o que é comum a ela vai na pasta `styles` (`glacier docs bibliotecas`) |

Um componente importado não herda a folha escopada de quem o usa. `scoped = true` no
`resources` do `app`, em outro `rel` ou com `global = true` é erro na carga.

### `@theme`

A paleta do motor (o que os widgets sem classe pintam) pode ser declarada no
próprio `.gss`, sem `theme.json`:

```gss
:root  { --bg: #0A0E14; --tx: #E6EDF3; }
@theme {
  background: var(--bg);  text: var(--tx);
  primary: #58A6FF;  success: #3FB950;  danger: #F85149;
}
```

Um `@theme` **vence** um `link(rel = theme)` — que passa a ser ignorado, com
aviso. É o caminho para uma paleta só, sem duplicar cores entre o JSON e a
folha.

### `@media`

```gss
@media (max-width: 720) {
  .painel { width: fill; }
  .lateral { hidden: true; }
}

@media (min-width: 900) and (min-height: 600) { … }
```

As features são **sete**: `min-width`, `max-width`, `min-height`, `max-height`,
`breakpoint`, `platform` e `portrait`, medidas em pixels da **janela** (o sufixo
`px` é tolerado e ignorado). Todas as condições de uma consulta são combinadas com
E — o `and` é opcional na escrita, e não existe `or`, `not` nem `only screen`. Uma
feature fora dessas sete é erro de parse, com o nome dela na mensagem.

**Dentro de `@media` só a forma com hífen é aceita** nas features numéricas de
CSS — `max_width` ali é **erro de parse** (`Unsupported @media feature`), porque o
nome é uma feature de CSS, não uma propriedade do motor. É a única exceção à regra
do sublinhado neste projeto.

**As pontas diferem de propósito.** `min/max-*` são as do CSS: **inclusivas**
(`@media (max-width: 600)` casa aos 600). `breakpoint` é a faixa nomeada, e as
faixas são `[min, max)`: quem usa `@breakpoints` dos dois lados não escreve número
nenhum e não discorda do `.gv` na fronteira.

Breakpoints com nome:

```gss
@breakpoints {
  mobile: 0 600;
  tablet: 600 1024;
  desktop: 1024;
}

@media (breakpoint: mobile) {
  .shell   { direction: column; }   /* a barra lateral desce: mesma árvore */
  .cartoes { columns: 1; }          /* a grade 3→2→1 */
}

@media (platform: android) { .titulo { size: 20; } }
```

Sem o bloco valem `mobile: 0 600`, `tablet: 600 1024` e `desktop: 1024`. Declarar
**substitui o conjunto inteiro**. As faixas são `[min, max)`, e o mesmo conjunto
alimenta `@media.is("mobile")` no `.gv` e `media.is("mobile")` no Luau; nome não
declarado é falso, e o `glacier check` acusa. `platform` aceita `desktop`, `web` e
`android`.

**Onde rearranjar pelo `.gss`, onde trocar a árvore no `.gv`:** mesma árvore em
ordem diferente é folha de estilo (`direction`, `columns`, `display: none`, ou o
`flow` que quebra sozinho); estrutura de verdade diferente — barra lateral ×
gaveta, mestre-detalhe × pilha — é `if @media.is("mobile")` no `.gv`, porque o
`.gss` não troca a árvore. Duplicar markup por faixa de tamanho é o caminho para
fazer cada correção três vezes. Ver *Responsivo: o tamanho decide*.

### O espaço do componente: `@container`

O `@media` só enxerga a janela. Um cartão numa coluna de 300 px de uma janela de 1600
responde ao espaço dele com `@container`:

```gss
.painel { container: true; width: fill; }

@container (max-width: 480) {
  .cartao { direction: column; }
}
```

`container: true` marca o nó que é medido, e a regra vale para o que está **dentro** dele. O
container que decide é o mais próximo acima do nó, e o próprio container responde ao de fora,
nunca a si mesmo. Fora de qualquer container, `@container` responde à janela. As features são as
do `@media`, também com hífen, menos `platform`. Um não vai dentro do outro.

Quando a **estrutura** muda, a mesma medida entra nas expressões do `.gv`:
`@container.width`, `@container.height`, `@container.portrait`, `@container.between(a, b)` e
`@container.is("mobile")`. O nome não é reservado: uma variável ou chave do app chamada
`container` vence.

**O container precisa de um tamanho que não venha do conteúdo**: `width: fill` ou um número. Se o
conteúdo define a largura, trocar o conteúdo troca a largura, e a tela ficaria alternando entre as
duas. O `glacier check` acusa, e o motor para na segunda volta, com um aviso no terminal. Quem
consulta a altura precisa do mesmo na altura, e isso o `check` não confere.

O motor só reavalia quando a medida cruza um limiar, e só o que depende daquele container. A
medida é a da caixa inteira, com o `padding`. O primeiro quadro é avaliado com o tamanho da
janela e corrigido antes de ser desenhado. O `glacier test --layout`, o `preview` e o `tree` já
mostram o resultado corrigido. Exemplo: `examples/container`.

### Cor: a regra do CSS

Desde a 0.171 vale a regra do CSS em **todo** widget, inclusive `button`,
`select`, `comboedit` e `menu`: `background` é o fundo e `color` é a cor do
**conteúdo** (texto, ícone, traço do spinner, preenchimento do progressbar).
Os estilos e os componentes embutidos já são escritos assim.

```gss
.btn       { background: var(--acento); color: var(--texto); }
.btn:hover { background: var(--acento-forte); }
```

Um app escrito no sentido antigo (o `color` de um botão era o fundo e o rótulo
era `text_color`) pode pedir `app(gss_color = legacy)` — depreciado, sai numa
versão seguinte. `glacier fmt --migrate-color` converte o app inteiro: o
`.gss`, os `style` dos `.gv`, a cor inline desses quatro widgets e as classes
que um builtin aplica num botão (`tab_class`, `button_class`…); uma classe usada
em botão e em outro nó ganha um comentário `TODO glacier-migrate` para revisão.

### Modo estrito

`app(gss_strict = true)`: propriedade desconhecida no `.gss` é **erro** (com a
sugestão do nome certo), não aviso. É o equivalente, na folha, ao contrato de
`props`. O `glacier check --strict` aplica a mesma regra no projeto inteiro,
sem abrir janela.

### O que o `.gss` **não** faz

- **Não pinta a janela.** O fundo da janela vem do tema (`@theme` ou
  `theme.json`); um `background` numa `column` raiz `fill` desenha um retângulo
  do tamanho da janela a cada quadro, por cima do que o tema já pintou. (Desde
  0.169 o motor **não repinta** um fundo opaco igual ao do ancestral sem borda,
  raio nem sombra — a redundância mais comum já não custa; o `glacier check`
  avisa. Se for de propósito, uma caixa recuada dentro de um cartão de outra cor,
  escreva `/* glacier: fundo-proposital */` na regra.)
- **Não herda.** Um `color` numa `column` não desce para os `text` dentro
  dela; a classe vai no `text`.
- **Não tem margem.** O espaço entre irmãos é o `spacing` do pai; a margem
  interna é o `padding` do próprio nó.
- **Não tem borda por lado.** A borda do motor é dos quatro lados.
