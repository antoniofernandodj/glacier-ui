# Glacier View (`.gv`) — referência de sintaxe

O markup do glacier-ui. Uma tela é uma árvore de tags; atributos configuram cada
widget; `{var}` interpola o contexto; `script` carrega o comportamento em Luau;
`style` carrega GSS.

## Estrutura

```gv
screen(title = "Olá", size = [480, 320]) {
  resources {
    style {
      .tela { padding: 24; spacing: 16; align_x: center; }
      .titulo { size: 22; }
    }
    script """
      function fazer_algo(): ()
        ctx.nome = "mundo"
      end
    """
  }
  column(class = tela) {
    text("Olá {@nome ?? 'visitante'}", class = titulo)
    button("Clique", on_click = fazer_algo())
  }
}
```

- **Convenção**: tags e atributos do motor em minúsculas `snake_case`; o texto de `text`/`button` é o primeiro argumento; estilo numa classe do `.gss`, não inline (ver o `CLAUDE.md` do repositório).
- **Interpolação**: `text("Valor: {contador}")` — lê `ctx.contador`. `{k|default}` usa `default` quando a chave falta. `@chave` é o valor da chave; `:atributo = chave` passa o **nome** da chave.
- **Ações**: `on_click`, `on_change`, `on_toggle`, `on_submit`, `on_select`, `on_close`, `on_complete`, `on_reorder`, `on_open`/`on_message`/`on_error`. O valor é o **nome de uma função** definida no `script` (inline ou `src=`). Só a grafia em inglês com sublinhado existe.
- **Comportamento**: `script """…"""` (Lua inline) ou `script(src = "arquivo.luau")` (externo, relativo ao template).
- **Estilo**: `style {…}` (GSS inline) ou `link(rel = stylesheet, href = "app.gss")`. Ver a extensão *Glacier GSS*.
- **Cabeçalho** (obrigatório em arquivo, desde a 0.61): `screen(title = "…", size = "960 700")` (uma janela) ou `component` (o resto) como raiz, envolvendo o arquivo inteiro — um `resources` agrupando `style`/`script`/`link`/`import`, um `props` opcional e o layout depois. Ver `screen` abaixo.


## A linguagem (0.169)

A gramática inteira em um lugar; a versão longa, com o porquê de cada decisão, está em `docs/LINGUAGEM.md` do glacier-ui.

### Valores e sigilos

| Escrita | Significa |
|---|---|
| `"texto"` | texto literal, com `@x` e `{expr}` interpolados (`@@` é o `@` literal) |
| `nome` sem aspas | identificador: classe, handler, enum (`center`, `fill`) |
| `@x` | o valor da chave `x` |
| `{expr}` | expressão dentro de um texto; `{x\|padrão}` quando a chave falta |
| `:attr = chave` | **liga** o widget à chave, nos dois sentidos (passa o *nome*) |
| valor começando por `@`, `!`, `(`, `[`, `t(`, `len(`… | expressão, em qualquer atributo (exceto `on_*` e `:attr`) |
| `on_x = nome(args)` | ação com argumentos |

### Expressões

```text
expr := cond ? a : b            (sem o ": b", falso dá "")
      | a || b | a && b | !a
      | a == b | a != b | a < b | a <= b | a > b | a >= b
      | item in lista | x is empty | x is not empty
      | @chave | "texto" | 'texto' | 12 | true | false | null | [a, b] | (expr)
      | t(…) num(…) date(…) len(…) lower(…) upper(…) trim(…) json(…)
      | duration(…) percent(…) value_of(…)
```

- **Verdade vem do tipo**: falso é o bool `false`, o número `0`, `null`/ausente, a lista ou o objeto vazio e o texto `""`. Todo outro texto é verdadeiro, inclusive `"0"` e `"false"`.
- `==` compara texto, ou número quando os dois lados são número (`"1.0" == 1`). `<`/`>` só com número.
- `is empty` cobre ausente, `""`, `null`, `[]` e `{}`.
- Texto entre aspas interpola `@chave` também dentro da expressão: `@atual == "@alvo"` compara com o valor de `alvo`. `@@` é o `@` literal. `in` aceita lista literal, array JSON da chave ou texto separado por vírgula/espaço.

```gv
button("Salvar", if = @sujo && !@ocupado, on_click = salvar())
text("{@total > 9 ? '9+' : @total}", if = @total > 0)
text("nenhum item", if = @itens is empty)
button("Rede", :class.aba--ativa = @aba == "rede", on_click = ir("rede"))
svg(:src = @maximizada ? "restaurar.svg" : "maximizar.svg")
```

### Condicional e laço — duas formas, uma semântica

| | Curta (um nó) | Bloco |
|---|---|---|
| Condição | `button("Salvar", if = @sujo)` | `if @sujo { … } else if @x { … } else { … }` |
| Senão de um nó | `text("B", else)` **logo depois** do irmão com `if =` | o `else` do bloco |
| Laço | `Linha(each = @servicos as s, nome = @s.nome)` | `each @servicos as s (key = id, fallback = Vazio) { … }` |

- Um `else` (curto ou de bloco) que não vem logo depois de um `if` é **erro de parse**, com a posição — nunca some calado.
- `if =` na raiz de um componente vale.
- `matches = @busca` (filtro por palavras, sem caixa) continua sendo atributo ao lado de um `if =`: a expressão não tem equivalente.

### Responsivo: o tamanho da janela (0.187)

`media` é **prefixo reservado** (como o `app` de `@app.x`) e entra em qualquer expressão:

| escrita | valor |
|---|---|
| `@media.width` / `@media.height` | a janela, em px lógicos |
| `@media.between(a, b)` | bool; faixa **meio aberta** `[a, b)` — aos 600, `between(0,600)` é falso |
| `@media.is("mobile")` | bool; a faixa nomeada do `@breakpoints` do `.gss` |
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

**A ordem de uso é a regra:** rearranjo da **mesma árvore** é do `.gss` — `flow` (que
quebra linha sozinho), `direction: row|column` e `columns: 3` no `@media` da folha. O
`if @media` do `.gv` é só para quando a **estrutura** muda de verdade (barra lateral ×
gaveta, mestre-detalhe × pilha), porque a folha não troca a árvore. Um ramo por faixa de
tamanho é fabricar três cópias de cada correção.

- **As faixas moram num lugar só**, no `.gss`: `@breakpoints { mobile: 0 600; tablet: 600 1024; desktop: 1024; }`. Sem o bloco valem esses três; declarar substitui o conjunto inteiro. Alimentam `@media.is("…")`, `@media (breakpoint: mobile)` e o Luau `media.is("…")`. Nome não declarado é falso, e o `glacier check` acusa.
- **Trocar de ramo destrói estado**: o ramo sai da árvore inteira, então texto digitado num campo sem vínculo, scroll, foco e aba aberta somem. O que precisa sobreviver mora numa chave (`::value = @x`, `state { … }`). Componente de mesmo nome nos dois ramos **não** é a mesma instância — dê `key`.
- **Leitura crua custa**: `@media.width` fora de comparação (`<`, `>`, `between`, `is`) reavalia a cada pixel arrastado; o `check` acusa com a linha. Dentro de comparação o motor só invalida ao cruzar o limiar.
- **O espaço do componente, e não o da janela**: `@container.width`, `.height`, `.portrait`, `.between(a, b)` e `.is("…")` leem o nó `container: true` mais próximo acima (no `.gss`, `@container (max-width: 480) { … }`). O container precisa de `width: fill` ou de um número; o `check` acusa. `container` não é reservado: uma chave do app com esse nome vence.
- **Plataforma não é tamanho**: `@media.platform` e `platform = "…"` (em qualquer nó, e a folha com `@media (platform: android)`) decidem o que é da plataforma — gaveta nativa, área segura, cromo de janela. Tablet Android e janela estreita no desktop são casos de tamanho.
- **Conferir sem janela**: `glacier test --layout 400x800,768x900,1280x820` (várias medidas numa corrida; `--strict` reprova o nó colapsado).

### Classe condicional

`class:nome = expr` acrescenta a classe `nome` quando a expressão é verdadeira; convive com o `class =` fixo:

```gv
button(class = nav_item, :class.nav_item--active = @view in @alvo, on_click = @acao)
```

### Ações com argumentos

```gv
on_click = salvar                       // handler sem argumento
on_click = exportar(@item.key, true)    // exportar(chave, true): literal chega com o tipo
on_click = window.resize("nw")          // embutido (era window:resize:nw)
```

O que vem de `@chave` chega como texto. A forma antiga `on_click = "remover:{i.id}"` está depreciada.

### i18n

`text(t("comum.salvar"))` e `button(t("svc.nome", nome = @n), …)`, sem aspas nem chaves. Dentro de um texto composto: `"Olá, {t('saudacao')}"`.

### Props com tipo

```gv
props {
  prop(name = rotulo, type = string)
  prop(name = ativo, type = bool, default = false)
  prop(name = total, type = number, default = 0)
  prop(name = itens, type = list, default = [])
}
```

Tipos: `string`, `number`, `bool`, `list`, `object`, `action`, `component`. Literal do tipo errado no uso (`ativo = talvez`) é erro, mostrado na janela e no terminal; um valor do contexto do tipo errado avisa uma vez.

### Botão ocupado automático

Com `app(busy_buttons = true)`, um `button` fica desabilitado enquanto o handler do próprio `on_click` está suspenso (num `fetch`, num `dialog.confirm`…); o `button(type = submit)` de um `form` é ocupado pelo `on_submit`. Dois botões com o mesmo handler ficam ocupados juntos, e um segundo clique na ação em curso é descartado. O estado é a chave bool `__busy.<handler>`; `busy = false` desliga num nó e `busy = @x` troca a condição. `app(busy_release = toast)` libera no primeiro `toast` da ação, e `busy.release()` no Luau libera na hora.

### Formas depreciadas

Continuam funcionando. O `glacier fmt --migrate` reescreve todas (inclusive os blocos ```` ```gv ```` de um `.md`); as marcadas com **aviso** também saem no terminal e no `glacier check`:

| Antiga | Atual | Aviso |
|---|---|---|
| `if = @x, equals = y` / `not_equals` / `one_of` / `contains` / `empty` / `not_empty` | `if = @x == "y"` / `!=` / `in [..]` / `"y" in @x` / `is empty` / `is not empty` | sim |
| `template(if = …)` / `template(else)` | `if … { … } else { … }` | sim |
| `template(:for_each = xs, var = x)` | `each @xs as x { … }` | sim |
| `:for_each = xs, var = x` num nó | `each = @xs as x` | sim |
| `hidden: true` no `.gss` | `display: none` | sim |
| `on_click = "f:{x}"` | `on_click = f(@x)` | não |
| `text("{t('k')}")` | `text(t("k"))` | não |

A tag `foreach(items, var)` e a `elseif` continuam aceitas sem aviso; a forma canônica é o `each` e o `else if`.

---

## Widgets primitivos

### `container`
Caixa única com padding/fundo/borda. Aceita um filho. Atributos: `padding`, `background`, `width`, `height`, `align_x`, `align_y`, `border_radius`, `border_width`, `border_color`.

`border_radius` aceita um valor só ou **um por canto** (0.164), na ordem do CSS —
superior-esquerdo, superior-direito, inferior-direito, inferior-esquerdo:
`"0 6 6 0"`, ou `"6 0"` (diagonais). Vale no atributo e no `.gss`, em qualquer
caixa, no `button` e nos campos de texto.

### `safearea`
Um `container` cujo `padding` são os **insets reais do sistema** — barra de status, botões ou gesto de navegação, recorte do notch, teclado — nos lados nomeados (0.187). Existe porque o app android é desenhado *por trás* das barras; o padding fixo escrito à mão erra em aparelho com notch, em rotação e com o teclado aberto.

```gv
safearea(top = true, bottom = true) {
  column(class = shell) { … }
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `top` / `right` / `bottom` / `left` | `false` | **escolhe os lados** que recebem o inset. Nenhum ligado é nenhum padding: a tag fica um container neutro |

- **Fora do Android os insets são zero**, então a tag é inofensiva e o mesmo markup serve as três plataformas (`glacier test --layout` não vê diferença).
- No `.gss`, os mesmos valores saem como `--safe-top`, `--safe-right`, `--safe-bottom`, `--safe-left` — `padding: var(--safe-top)` funciona sem declarar a variável; uma declaração sua no `:root` sobrepõe.
- Em rotação e com o teclado o inset muda, e o próximo `safearea` já lê o novo.

### `column`
Empilha filhos na vertical. Atributos: `spacing`, `align` (eixo cruzado = X), `width`, `height`.

### `row`
Empilha filhos na horizontal. Atributos: `spacing`, `align` (eixo cruzado = Y).

**As duas trocam de eixo pelo `.gss`** (0.187): `direction: row|column` dentro de um
`@media` rearranja a mesma árvore sem duplicar markup — é o caso "três cartões viram
pilha". Vale só nessas duas tags, os atributos presos ao eixo **não** acompanham
(`align_x` continua `align_x`), e escrever `direction =` no nó trava a prop para a
folha. Para quebrar a linha quando falta largura sem regra nenhuma, o `flow`.

### `text` (`span`)
Texto. Conteúdo via `content="…"` ou filho `Text("…")`. Atributos: `size`, `bold`, `color`.

### `prose`
Texto de leitura em **blocos**, com estilo dentro do parágrafo. É o único lugar onde
existem `b`, `i`, `code`, `u`, `s`, `span`, `a` e `p`: num `text` eles
dão erro na avaliação. Os filhos são só os blocos (`p`, `h1`…`h6`, `blockquote`,
`ul`/`ol`, `figure`, `img`, `pre`, `hr`); texto solto direto no `prose` é erro
de carga. Atributos: `size`, `color`. Com `content="{chave}"` (e `syntax="gv|html|markdown"`)
não tem filhos: o texto vem do contexto e é tratado como **não-confiável** (só links
`http`/`https`/`mailto`, sem `on_click`/`navigate_to`, imagem só local).
No `.gv`: `prose(class = corpo) { p { span("Olá, ") b("{usuario}") } }`.
Ver `docs/TEXTO.md`.

### `audio`
Arquivo de áudio **local** (MP3, WAV, OGG, FLAC) com player: botão ▶/⏸, barra de posição (clicar
ou arrastar faz *seek*) e `m:ss / m:ss`. Precisa da feature `audio` do `glacier-ui`. Atributos:
`src` (caminho), `name` (identifica a fonte; sem ele vale o `src`), `controls="false"` (só a
fonte, sem player), `autoplay`, `loop`, `volume` (0 a 1), `on_ended`, `on_error`. Controle de
fora: `on_click="audio:play:NOME"` (`pause`, `toggle`, `stop`) ou o global Luau `audio`.
Ver `docs/AUDIO.md`.

### `video`
A imagem de um vídeo, com som, legenda e faixas; os botões são do app. Precisa da feature `video` do
`glacier-ui` e da libmpv na máquina. Atributos: `src` (arquivo ou endereço), `name`, `autoplay`, `start`
(segundos), `loop`, `volume` (1 é o normal), `muted`, `speed`, `subtitle`, `subtitle_lang`, `audio_lang`,
`fit` (`contain`, `cover`, `fill`, `none`), `poster`, `max_render_height`, `network`, `on_ready`, `on_ended`,
`on_error`, `on_tracks`. Vínculos: `::state` (um `VideoState`: `status`, `position`, `duration`, `buffered`,
`seekable`, `volume`, `muted`, `speed`, `subtitle_delay`, `error`, `notice`) e `::tracks` (um `VideoTracks`: `audio`, `subtitles`, `video`,
`chapters`). Controle: `video.toggle("NOME")`, `play`, `pause`, `stop`, `toggle_mute`, `skip`, `seek`, `volume`,
`speed`, ou o global Luau `video`. Ver `docs/VIDEO.md`.

O `gestures = true` faz a imagem reagir ao ponteiro e ao dedo (ou uma lista: `click`, `double_click`, `wheel`,
`touch`), e `fullscreen_target` é o `id` que o duplo clique leva à tela cheia. `keep_awake = false` deixa a tela
apagar. Legendas: `subtitles` (`auto`, `forced`, `off`), `subtitle_sidecar`, `subtitle_encoding`, `subtitle_delay`,
`subtitle_inset` (pontos do pé cobertos pelos controles) e `subtitle_style` (um registro `{ size, color, font, bold,
outline, outline_color, background, position, override }`). O player pronto, com barra e atalhos, é o `videoplayer`.

### `videoplayer`
O player pronto sobre o `video`. Aceita os atributos dele e `title`, `features` (a lista dos controles: `play`,
`volume`, `time`, `speed`, `audio`, `subtitles`, `settings`, `fullscreen`), `on_subtitle_style`, `shortcuts = false` e `hide_after` (ms). Cores pelos
`--player-*` no `:root`. Slots: `top`, `start`, `end`, `controls` e o sem nome.

### `seekbar`
Uma barra de posição. Atributos: `position`, `duration`, `buffered`, `on_seek` (recebe o valor ao soltar), `live`
(também durante o arrasto), `::hover` (o valor sob o ponteiro). As partes são os filhos, pelo `slot`: `track`,
`buffered`, `played`, `thumb`, `tip`. Sem filhos, desenha-se sozinha com `color` e `background`.

### `idlearea`
Sabe quando a pessoa parou de mexer: `::idle` liga depois de `after` ms (padrão 2500) e desliga ao mexer. Esconde o
ponteiro (`hide_cursor = false` deixa). `hold` segura. Ações: `on_idle`, `on_active`.

### `flash`
Mostra os filhos por `duration` ms (padrão 1200) quando o `value` muda. O primeiro valor e o vazio não contam.

### `filedrop`
Recebe um arquivo arrastado de fora do app. Atributos: `accepts` (as extensões; vazio aceita qualquer um), `on_drop`
(recebe o caminho), `::over` (há um arquivo sobre a janela). A área é a janela inteira. No Linux, só no X11.

### `subtitlestyle`
O painel que edita um `subtitle_style`, com amostra. Atributos: `::value` (o registro), `on_change`, `sample` (a frase, ou
`false`), `fonts` (nomes de fonte a mais).

### `subtitlesample`
Uma frase desenhada com um `subtitle_style`: `subtitlesample("Assim fica", :subtitle_style = @legenda)`.

### `markdown` (`md`)
CommonMark: títulos, ênfase, listas, citação, código, links, imagens **locais** e tabelas.
O texto é o filho (indentação comum removida) ou `content`. Atributo: `size`.

### `p`
Parágrafo do `prose`: texto e as tags inline (`b`, `i`, `code`, `u`, `s`, `span`, `a`, `br`).
Um `p` não entra em outro `p`. `{interpolação}` vale em cada trecho. Só existe dentro de `prose`.

### `h1` … `h6`
Título do `prose`, do maior ao menor. Conteúdo: texto e tags inline. Só dentro de `prose`.

### `blockquote` (`footer`, `cite`)
Citação do `prose`. Contém `p`s e, opcional, um `footer` (ou `cite`) com a autoria.
Só dentro de `prose`.

### `ul` (`ol`, `li`)
Lista do `prose`: `ul` com marcadores, `ol` numerada. Cada `li` leva texto e tags inline.
Lista aninhada ainda não é suportada. Só dentro de `prose`.

### `figure` (`figcaption`, `img`)
Figura do `prose`: um `img(src = "…", alt = "…")` (caminho **local**, relativo, sem `..`) e,
opcional, um `figcaption` com a legenda (aceita tags inline). Um `img` sozinho é uma
imagem sem legenda.

### `pre`
Texto cru do `prose`, em fonte monoespaçada. Só dentro de `prose`.

### `hr` (no `prose`)
Régua horizontal entre blocos do `prose`. Fora dele, `hr` é a `rule`.

### `b` (`strong`)
Negrito dentro de um `prose`; aninha (`b { i("…") }`). `mark` também vira negrito.
Aceita `color` como qualquer tag inline. Só dentro de `prose`.

### `i` (`em`)
Itálico dentro de um `prose`. Só dentro de `prose`.

### `code` (`kbd`, `samp`)
Trecho em fonte monoespaçada dentro de um `prose`. Só dentro de `prose`.

### `u` (`underline`)
Sublinhado dentro de um `prose`. Só dentro de `prose`.

### `s` (`del`, `strike`)
Tachado dentro de um `prose`. Só dentro de `prose`.

### `span` (no `prose`)
Trecho sem estilo próprio dentro de um `prose`, para pôr `color = "#…"` e, opcional,
`bold="true"` só nele. É o jeito de escrever texto puro no `.gv` (`span("Olá, ")`).
`small`, `abbr`, `var`, `sub` e `sup` são aceitos mas ainda não mudam o aspecto.
Fora do `prose`, `span` é o `text`.

### `a`
Link dentro de um `prose`, com hover e foco de teclado (Tab/Enter/Espaço). Atributos:
`href` (abre no navegador do SO; só `http`, `https` e `mailto`), `navigate_to` (vai para outra
tela) ou `on_click` (um handler). O texto do link é o conteúdo. Só dentro de `prose`.

### `br`
Quebra de linha dentro de um parágrafo do `prose`.

### `button`
Botão. O texto é o primeiro argumento (`button("Salvar", on_click = salvar)`).
Atributos: `text`, `on_click`, `navigate_to`, `navigate_back`, `color`, `type`.
Sem `color`, usa as cores do tema e ainda assim respeita `border_radius` (0.164;
antes só o caminho com cor o aplicava).
`type="submit"`/`"reset"` (dentro de um `form`): o clique dispara o envio /
o reset do formulário, sem `on_click` — ver `form`.

### `textinput` (`input`)
Campo de texto de uma linha. Atributos: `value`, `placeholder`, `on_change`,
`secure`, `readonly` (seleciona e copia, não edita), `form_control`, `rules`,
`msg`, `pattern` (os três últimos só valem com `form_control` dentro de um `form`
— ver `form`), `on_blur` (ação ao sair do campo) e `commit_on_blur` (sair do campo
envia como o Enter). O sair vem **antes** do clique que o causou; `Esc` e um Enter que
enviou não contam como sair. Os dois não valem num campo `secure`.

### `textarea` (`editor`)
Editor multilinha. Atributos: `value`, `placeholder`, `on_change`, `readonly`, `autofocus` e
`on_submit` (o Enter envia, e o Shift+Enter quebra a linha). Desenha a
PRÓPRIA barra de rolagem à direita (arraste o thumb, clique na trilha para rolar
uma página; a roda e o teclado seguem valendo); só aparece quando o texto não
cabe. O `textinput` de uma linha não tem barra.

### `image`
Imagem. Atributos: `source`/`src`, `clip="Circle"`.

### `svg` (`icon`)
Ícone/SVG. Atributos: `source`/`src`, `color`.

### `scrollable` (`scroll`)
Área rolável. Atributos: `direction` (`vertical`/`horizontal`), `on_end` (ação disparada perto do
fim, para carregar mais), `end_margin` (a quantos pixels do fim; 600) e `has_more` (falso cala o
`on_end`: use `:has_more = @tem_mais && !@carregando && @erro == ""`). `follow_end = true` acompanha o
fim enquanto o conteúdo cresce, até o usuário rolar para longe dele.

### `checkbox` (`check`)
Caixa de seleção. Atributos: `label`, `checked`, `on_toggle`, `form_control`,
`rules`, `msg`. `form_control` sem `checked`/`on_toggle` liga os dois ao nome do
controle (a regra `accepted` valida "aceito os termos").

### `toggle` (`switch`)
Interruptor. Atributos: `label`, `checked`, `on_toggle`.

### `rule` (`divider`)
Divisória. Atributos: `direction`.

### `progressbar` (`progress`)
Barra de progresso. Atributos: `value` (chave de contexto com o valor), `min` (0), `max` (100), `vertical`, `show_value`, `color`.

### `spinner` (`busyindicator`)
Indicador de atividade indeterminada. Atributo: `color`.

### `reveal` (`collapse`)
Conteúdo que **abre e fecha animando a altura** (o que transborda é recortado). É o que o `accordion`/`toolbox` usa por dentro, e serve solto para qualquer coisa dobrável.

```gv
reveal(open = @mostrar, duration = 180) {
  column("…", padding = 12, spacing = 8)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `open` | `false` | o **valor** (`true`/`false` ou um `{var}`), não o nome de uma chave |
| `duration` | `180` | duração do abre/fecha em ms; `0` desliga a animação |

- **O filho existe fechado também** — é de onde a altura encolhe ao fechar. Ele não é desenhado nem recebe clique/foco, mas é montado e medido; para um corpo caro, use `virtualize` na lista lá dentro.
- **Fundo e borda vão no filho**, não no `reveal`: é lá que eles são recortados junto com o conteúdo.

### `slider`
Cursor arrastável numa faixa — o `QSlider`. Como o `textinput`, **não grava a chave sozinho**: dispara `on_change` com o valor novo e quem grava é o app.

```gv
slider(::value = @volume, min = 0, max = 100, on_change = ajustar(), width = 320)
slider(::value = @brilho, min = 0, max = 1, step = 0.05, on_change = mudar())
slider(::value = @graves, min = -10, max = 10, default = 0, on_change = eq())
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave de contexto com o número |
| `min` / `max` | `0` / `100` | a faixa |
| `step` | `1` | granularidade do arraste. As **casas decimais da saída saem daqui**: `step="0.05"` grava `0.60`, não `0.6000000238418579` |
| `default` | — | valor para onde o **duplo clique** devolve o cursor |
| `on_release` | — | ação disparada só ao SOLTAR, para quem não quer efeito colateral por pixel arrastado |
| `shift_step` | — | passo fino com Shift segurado |
| `vertical` | `false` | usa o `vertical_slider` (peça uma `height`) |
| `color` | — | cor do trilho preenchido e do cursor |

- **`disabled` deixa inerte, mas não esmaece**: o `slider::Status` do iced 0.14 não tem `Disabled`. O cursor não se move porque a chave não muda.

### `radio` (`radiobutton`)
Uma opção de um grupo mutuamente exclusivo — o `QRadioButton`. O grupo **é a chave**, não um nó pai: `group` é o **nome** da chave (como o `checked` do `checkbox`), e a opção fica marcada quando o valor guardado ali é igual ao `value` dela.

```gv
radio(label = Grátis, value = free, ::group = @plano, on_change = escolher())
radio(label = Pro, value = pro, ::group = @plano, on_change = escolher())
```

| prop | o que faz |
| --- | --- |
| `label` | o rótulo ao lado da bolinha |
| `value` | o valor que **esta** opção representa |
| `group` | **nome** da chave que guarda a escolha. Sem `{}`: escrever `group="{plano}"` passa o *valor* no lugar do nome, e aí nenhuma opção casa e o grupo inteiro aparece desmarcado |
| `on_change` | ação disparada no clique, com o `value` da opção junto |

- Como o `checkbox`, **não grava sozinho** — quem grava é o app. Para o caso comum sem handler nenhum, use o builtin `radiogroup`.

### `dateedit` · `timeedit` · `datetimeedit`
Os três campos de data/hora do Qt (`QDateEdit`, `QTimeEdit`, `QDateTimeEdit`) — **uma primitiva só**; a tag decide quais seções aparecem.

Edição por **seções**: clique numa (ano, mês, dia, hora, minuto, segundo) e ela ganha o realce da paleta; as setas ▴▾ passam a mexer **naquela** seção. Um controle cobre o valor inteiro — não há prop de passo.

```gv
dateedit(::value = @nascimento, format = br)
timeedit(::value = @alarme, seconds = true)
datetimeedit(::value = @agendado, on_change = validar())
```

| tag | seções | o que grava na chave |
| --- | --- | --- |
| `timeedit` (`timepicker`) | hora, minuto \[, segundo\] | `HH:MM[:SS]` |
| `dateedit` (`datepicker`) | ano, mês, dia | `YYYY-MM-DD` |
| `datetimeedit` | as duas | `YYYY-MM-DD HH:MM[:SS]` |

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave de contexto com o valor |
| `seconds` | `false` | acrescenta a seção de segundos |
| `format` | `iso` | `br` exibe `DD/MM/YYYY`. **Só a exibição** — a chave continua ISO |
| `on_change` | — | ver abaixo |
| `width` | natural | largura do campo |

- **A chave é sempre ISO**, mesmo com `format="br"`. É o que um backend espera — e o que faz `a < b` entre duas chaves ser a comparação cronológica, sem parse.
- **Sem `on_change`, o widget grava a chave sozinho** (nenhuma linha do lado do app). **Com `on_change`, ele só avisa** e quem grava é o handler — o mesmo contrato do `textinput`, e é o que permite validar ou recusar um valor. Ver `examples/data_hora_luau`.
- **Cada seção vira dentro de si**: mexer no minuto não empurra a hora (o `wrapping` do `QAbstractSpinBox`). O ano satura em vez de virar.
- **Teclado** (0.70), com uma seção selecionada: `▲`/`▼` dão o passo, `←`/`→` trocam de seção, e `0`–`9` digitam nela. Digitar `0930` numa hora atravessa hora e minuto sozinho — a seção avança quando enche ou quando nenhum próximo algarismo caberia. Um `textinput` focado captura os algarismos e o `←`/`→`, que por isso não chegam ao widget; `▲`/`▼`, que o campo de texto não usa, ainda alcançam uma seção selecionada e não largada por um clique.
- **O calendário é respeitado**: 31/01 subindo o mês vira 28/02, ou 29 em ano bissexto.
- **Não dá para digitar** no campo: a interação é clicar na seção + setas.

### `calendar` · `monthyearpicker` · `daterangepicker`
A **grade** do Qt (`QCalendarWidget`) — e, pelas mesmas linhas de render, o seletor de mês/ano e o de intervalo. **Uma primitiva só**; a tag decide o que um clique grava.

```gv
calendar(::value = @entrada, today = @hoje)
calendar(::value = @entrada, on_change = validar_entrada(), min = @hoje)
monthyearpicker(value = competencia)
daterangepicker(start = entrada, end = saida, months = 2, today = @hoje)
```

| tag | o que grava | chave |
| --- | --- | --- |
| `calendar` | um dia | `YYYY-MM-DD` |
| `monthyearpicker` | um mês | `YYYY-MM` |
| `daterangepicker` | duas datas, em **duas chaves** | `start` e `end` |

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o dia (ou o **início**, no intervalo) |
| `end` | — | nome da chave com o fim. Só no intervalo |
| `on_change` | — | vazio = o widget grava sozinho; preenchido = delega. No intervalo, o valor entregue é `"<início> <fim>"` (o fim vem vazio no primeiro clique) |
| `today` | — | a data de hoje, para o realce. **Prop, não relógio**: é `date.today()` numa linha de Luau. Sem ela, nenhum dia fica destacado |
| `min` / `max` | — | limites; os dias fora saem inertes |
| `mode` | `day` | `day` · `month` · `year` — onde o clique **para de navegar e passa a gravar** |
| `month` | — | chave que dirige o mês visível. Sem ela, ele mora em `__cal_<chave>`, do motor, e o app não configura nada |
| `first_day` | `sunday` | `monday` gira o cabeçalho de sete iniciais |
| `months` | `1` | quantas grades desenhar lado a lado |
| `month_names` / `day_names` | pt-BR | rótulos, separados por espaço (12 e 7). Os dias vão **sempre a partir de domingo**; `first_day` gira a lista sozinho |

- **A escada de drill-up**: clicar no **título** sobe um degrau (dia → mês → ano), como o `QCalendarWidget`. Descer escolhe o mês/ano **visível**, sem tocar na chave — `mode` é que diz onde o clique passa a gravar.
- **O intervalo grava duas chaves separadas**, não `"a/b"` numa só: é o que deixa o `date.diff` do Luau ler as duas direto. O primeiro clique marca o início; o segundo fecha. Entre um e outro, a faixa sob o cursor é pintada (chave global `__cal_hover`).
- **As células dos meses vizinhos são inertes** — as setas `‹ ›` navegam.
- **Nenhuma dependência de datas**: dia da semana é `days_from_civil`, oito linhas ao lado do `dias_no_mes`.

### `maskedinput`
`QLineEdit` com `setInputMask`: guarda o valor **cru** na chave e exibe mascarado — a mesma separação valor/exibição do `dateedit`.

```gv
maskedinput(::value = @cpf, mask = cpf)
maskedinput(::value = @placa, mask = "AAA#*##")
```

| símbolo | aceita |
| --- | --- |
| `#` | dígito |
| `A` | letra |
| `*` | letra ou dígito |

Qualquer outro caractere é **literal**. Presets: `cpf`, `cnpj`, `telefone`/`phone`, `cep`, `placa`, `date`/`data`/`card`.

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o valor cru |
| `mask` | — | a máscara, ou um preset |
| `on_change` | — | vazio = grava sozinho; preenchido = delega, **com o cru** |
| `placeholder` | a máscara com `_` | a dica |

- **A chave guarda `"12345678901"`**, não `"123.456.789-01"`: é o que um backend espera e o que compara sem surpresa.
- **Limite conhecido**: apagar um separador do **meio** da string não faz nada visível (a tecla seguinte remove o dígito). Corrigir exigiria a posição do cursor, que o `on_input` do iced não entrega. No fim da string — onde se digita — apagar funciona sempre.

### `pagination`
`« ‹ 1 … 4 [5] 6 … 20 › »`. A janela de números anda com a página e gruda nas pontas; as setas ficam **inertes** no limite.

```gv
pagination(::value = @pagina, total = @total_paginas)
pagination(::value = @pagina, total = @total_paginas, window = 3, ends = false, on_change = repaginar())
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com a página atual (base 1) |
| `total` | `0` | total de **páginas**. `0` ou `1` esconde o widget |
| `window` | `5` | quantos números aparecem em volta do atual |
| `ends` | `true` | mostra `«`/`»` (primeira/última) |
| `on_change` | — | vazio = grava sozinho; preenchido = delega |

O widget conta **páginas**, não itens: recortar a lista é do app, porque só o app sabe o que é um item.

### `rating`
A nota por estrelas, com pré-visualização ao passar o mouse.

```gv
rating(::value = @nota)
rating(::value = @nota, max = 10, size = 15, color = #F9E2AF)
rating(::value = @nota, read_only = true)  // a média de uma lista; nunca `@media` — o prefixo é reservado pelo viewport
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com a nota |
| `max` | `5` | quantos alvos desenhar (preso em 1–20) |
| `filled` / `empty_icon` | `★` / `☆` | os glifos |
| `size` | `20` | corpo do glifo |
| `color` | primária do tema | cor do glifo cheio |
| — | `false` | desenha e não aceita clique nem hover — o `rating` de uma **lista** |
| `on_change` | — | vazio = grava sozinho; preenchido = delega |

Clicar na estrela já marcada **zera** a nota.

### `popover` · `popup`
O painel que **flutua sobre a tela**, ancorado a um gatilho — ou, no `popup`, centrado na janela. **Uma primitiva só**; a tag decide se há âncora.

```gv
popover(::value = @menu_usuario, placement = bottom, align = end) {
  button(slot = anchor, text = "Antônio ▾")
  column("…", class = painel)
}
popup(value = atalhos) {
  button(slot = anchor, text = "Mostrar atalhos")
  column("…", class = painel)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o aberto/fechado |
| `placement` | `bottom` | `bottom` · `top` · `left` · `right`. `popup` força `center` |
| `align` | `start` | encosto no eixo transversal: `start` · `center` · `end` |
| `offset` | `4` | folga entre o gatilho e o painel |
| `panel_width` | natural | um número, ou `anchor` (copia a largura do gatilho) |
| `dismiss` | `true` | `false` deixa o fechamento inteiramente com o app |
| `trigger` | `true` | `none` desliga a abertura automática pelo gatilho |
| `on_close` | — | vazio = o motor zera a chave; preenchido = delega |

- **Os filhos se dividem pelo `slot`**: o marcado `slot="anchor"` (ou `trigger`) é o gatilho e fica no fluxo; o resto é o painel. Sem nenhum marcado, o **primeiro** é o gatilho — e num `popup` centrado, todos são painel.
- **Quem abre e fecha é o widget, sem uma linha de app**: pressionar o gatilho abre, clicar fora fecha, Esc fecha. Abrir **não** consome o evento (o botão continua disparando o `on_click` dele); fechar consome — é o que impede um gatilho de alternância de reabrir o painel no mesmo quadro, e é o comportamento de um menu de sistema.
- **A âncora é o layout do gatilho**, não a posição do cursor: o painel acompanha o botão quando a tela rola, e é medido contra a janela **antes** de ser posicionado — então virar para o outro lado quando não cabe é uma conta, não um chute.
- **Não é modal.** Um `dialog` bloqueia a tela atrás; este só está por cima. É a diferença entre `QDialog` e `QMenu`.

### `autocomplete` (`completer`)
O campo que **filtra enquanto se digita** (`QCompleter`), com a lista num painel ancorado.

```gv
autocomplete(::value = @cidade, ::items = @cidades, placeholder = "Cidade…")
autocomplete(::value = @servico, ::items = @servicos, on_select = escolher_servico())
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o texto digitado |
| `items` | — | **nome** da chave com o array de candidatos (strings ou `{id,label}`) |
| `placeholder` | — | a dica |
| `min_chars` | `1` | caracteres antes de abrir. `0` abre a lista inteira ao focar |
| `max_items` | `8` | teto de sugestões desenhadas |
| `filter` | `true` | `false` = quem recorta é o app (busca no servidor) |
| `on_change` | — | disparada a cada tecla, com o texto novo |
| `on_select` | — | disparada ao aceitar, com o **`id`**. Vazio = grava o rótulo na chave |

- **O recorte é sem acento e sem caixa**: `"sao paulo"` acha `"São Paulo"`.
- **▲▼ navegam, Enter aceita, Esc desiste** — e as três **ganham do campo focado**, porque quem as recebe é o overlay, que vem antes na ordem de eventos do iced. Não há listener global envolvido.
- **O realce mora em `__ac_<chave>`**, do motor, derivada da chave editada — duas buscas na mesma tela navegam sozinhas.

### `grid`
A grade com **colunas medidas** (`QGridLayout`): a largura de uma coluna é o **máximo das células dela**.

```gv
grid("…", columns = 3, spacing = 8)
grid("…", columns = "140 fill 80", spacing = 12, row_spacing = 6, width = fill)
```

| prop | default | o que faz |
| --- | --- | --- |
| `columns` | `1` | um inteiro (N colunas medidas) ou **uma trilha por palavra**: um número (px), `fill`, `fill2`, `auto` |
| `spacing` | `0` | vão horizontal |
| `row_spacing` | o `spacing` | vão vertical |
| `align_y` | `start` | alinhamento da célula dentro da linha |

- **Uma `row` de `column`s não resolve**: cada coluna mede só os próprios filhos, e a segunda linha sai desalinhada da primeira no primeiro texto longo. A medição precisa ser bidimensional.
- Uma coluna medida cujas células declarem `width="fill"` vira flexível sozinha.
- **Sem `colspan`** — o consumidor que a motivou (a tabela) não usa.
- **`columns` também vem do `.gss`** (0.187): `columns: 2` dentro de um `@media` rearranja a grade pelo viewport (o grid 3→2→1 clássico). Um grid responsivo **não** escreve `columns =` no markup — o inline vence a folha.

### `flow` (`wrap`)
A fileira que **quebra linha** quando não cabe — o campo de tags, a nuvem de chips.

```gv
flow("…", spacing = 8, row_spacing = 8, width = fill)
```

Props: `spacing`, `row_spacing` (sem ele, o `spacing`), `align_y`. Não passa pela medição do `grid`: é o `Row::wrap()` do próprio iced.

**Grade longa** (0.196): com `virtualize` (a altura do item) e `item_width` (a largura), só os itens visíveis são montados. As colunas saem da largura do `flow`, que aqui enche o pai. Não precisa ser filho direto do `scrollable`.

```gv
flow(spacing = 25, row_spacing = 19, virtualize = 237, item_width = 134) {
  each @filmes as f (key = id) { Capa(item = @f) }
}
```

### `tableview` · `tableheader`
A tabela (`QTableView`/`QHeaderView`). **Uma primitiva só**: o cabeçalho é a tabela **sem o corpo**, para quem monta as linhas à mão.

```gv
tableview(::items = @linhas, ::columns = @colunas, ::value = @escolhida, ::sort = @ordem, ::widths = @larguras, height = 320, width = fill)
tableheader(columns = colunas, sort = ordem, width = fill)
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | **nome** da chave com o array de linhas |
| `columns` | — | **nome** da chave com o array de `{key, label, width, align}` — ou uma spec de trilhas (`"140 fill 80"`), e aí os rótulos ficam vazios |
| `value` | — | nome da chave com a linha escolhida. Vazio = tabela sem seleção |
| `mode` | simples | `multi` guarda um **conjunto** na chave, como o `listview` |
| `sort` | — | nome da chave com `"<coluna> asc"` / `"<coluna> desc"`. Vazio = não ordenável |
| `widths` | — | nome da chave com as larguras arrastadas. **A presença dela põe as alças** |
| `height` | shrink | a altura da **janela de rolagem**, não a da grade |
| `on_select` / `on_sort` | — | vazio = grava sozinho; preenchido = delega |

- **Cabeçalho e corpo são a MESMA grade** — é o que os mantém alinhados sem ninguém combinar nada.
- **A ordenação é numérica** quando os dois lados parseiam como número, textual (sem caixa, sem acento) quando não. Sem isso, uma coluna de contagem coloca `"10"` antes de `"9"`.
- **Clicar num cabeçalho ordena; de novo inverte.** Trocar de coluna sempre recomeça crescente.
- **A alça de arrasto converte a trilha em fixa** e escreve na chave de `widths`, no mesmo formato de `columns` — o que permite ao app salvar e restaurar o layout do usuário. O arrasto mora em `__colgrip`, do motor, e é o único momento em que ele escuta o movimento do mouse.

#### Colunas no markup: `tablecolumn`

No lugar do `columns`, as colunas podem ser filhas da tabela — e aí cada uma pode ter **corpo**, o modelo da célula, avaliado uma vez por linha com a linha em `@var.<campo>`. Qualquer nó serve: badge, botão, componente.

```gv
tableview(::items = @containers, ::sort = @ordem, var = c, row_key = id,
          header_class = "thead th", row_class = "trow td", height = fill) {
  tablecolumn(key = name, label = NOME, class = col_nome) {
    text(class = td_key, content = "@c.name")
  }
  tablecolumn(key = image, label = IMAGEM, width = fill)   // sem corpo: o texto do campo
  tablecolumn(label = "AÇÃO", width = 120) {
    button(on_click = remover(@c.id), text = Remover)
  }
}
```

| prop | onde | o que faz |
| --- | --- | --- |
| `key` | coluna | o campo: o texto da célula sem corpo e o que `sort` ordena. Sem `key`, a coluna não ordena |
| `sort_key` | coluna | ordena por **outro** campo: a coluna mostra `"1.2 GB"` e ordena por `size_bytes` |
| `label` | coluna | o rótulo do cabeçalho (vazio = o `key`) |
| `align` | coluna | `left` / `center` / `right` |
| `width` | coluna | a trilha: número fixa, `fill` reparte a sobra, ausente mede o conteúdo. Vale pela `class` também, inclusive em `@media` |
| `hidden` | coluna | `true` (inline ou pela `class`) tira a coluna inteira |
| `var` | tabela | o nome da linha no corpo das colunas. Default `row` |
| `row_key` | tabela | o campo que identifica a linha para `value`/`on_select`. Vazio = `id`, ou a primeira coluna |
| `header_class` | tabela | a faixa do cabeçalho: `background`, `border_radius`, `padding` e o texto dos rótulos (`color`, `size`, `bold`) |
| `row_class` | tabela | cada linha: `background` e `:hover`, `padding`, o texto das células sem corpo e — `border_color`/`border_width` — o fio sob a linha. `spacing` = o vão entre colunas |

- O `padding` da faixa vale **para a linha**: à esquerda só na primeira coluna, à direita só na última.
- A faixa é pintada **de ponta a ponta** pela grade, e é ela que recebe o clique de seleção — um botão dentro da célula continua sendo dele.
- Com `height`, o **cabeçalho fica preso no topo** enquanto o corpo rola.
- Os filhos que **não** são `tablecolumn` são o conteúdo de **"sem linhas"**, sob o cabeçalho: `if @carregando { LoadingRow } else { text(content = "Nenhum item.") }`.
- **A identidade de uma linha** é o `id` dela, ou o valor da primeira coluna, ou o índice — nessa ordem.

### `treeview`
A árvore (`QTreeView`), com nós que abrem e fecham.

```gv
treeview(::items = @arvore, ::value = @no, ::open = @abertos, indent = 18, height = 280)
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | nome da chave com o array JSON **aninhado** (`{id, label, items}`) |
| `value` | — | nome da chave com o nó escolhido — o **caminho** dele |
| `open` | — | nome da chave com o **conjunto** de caminhos abertos (`"raiz,raiz/src"`) |
| `indent` | `16` | recuo por nível |
| `on_select` | — | vazio = grava sozinho; preenchido = delega (o caminho) |

- **A identidade de um nó é o caminho**, não o `id`: um `id` repetido em ramos diferentes não colide, e o conjunto de abertos é legível a olho.
- **O triângulo é um botão separado do rótulo**: abrir um nó e escolhê-lo são duas ações, e um clique só não pode significar as duas.
- Nunca esteve preso ao "estado por instância": o conjunto de abertos é nomeado, como as seções de um `accordion`.

### `columnview` (`miller`)
A navegação Miller do Finder: uma lista por nível.

```gv
columnview(::items = @arvore, ::value = @caminho, column_width = 190, height = 240)
```

Props: `items` (a mesma árvore do `treeview`), `value` (o caminho escolhido), `column_width` (default `180`), `on_select`.

A trilha **inteira** fica acesa até a folha, não só a ponta — é metade do que uma navegação Miller comunica.

### `dial` (`knob`)
O knob rotativo (`QDial`). Arrasta o anel, clica num ponto dele ou rola a roda — e o valor vai para a chave que o markup nomeia, como num `slider`.

```gv
dial(::value = @volume, min = 0, max = 11, step = 1, notches = 11, show_value = true)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o valor. Obrigatória: é onde ele grava |
| `min` / `max` | `0` / `100` | a faixa |
| `step` | `1` | `0` = contínuo |
| `size` | `96` | diâmetro em pixels |
| `notches` | `0` | traços de escala em volta |
| `color` | tema | vazio = a primária; vazio **e** com `class`, a cor da classe `.gss` |
| `show_value` | `false` | escreve o valor no miolo |
| — | `false` | desenha e não aceita gesto |
| `on_change` / `on_release` | — | vazio = grava a chave sozinho; preenchido = delega |

### `gauge`
O medidor de arco. **Apresentacional**: não escreve nada e não recebe clique — por isso `value` aceita também um número escrito à mão.

```gv
gauge(::value = @cpu, max = 100, unit = "%", label = CPU, needle = true, bands = "[{\"to\":60,\"color\":\"#A6E3A1\"},{\"to\":85,\"color\":\"#F9E2AF\"},{\"to\":100,\"color\":\"#F38BA8\"}]")
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | nome da chave, **ou** um número |
| `min` / `max` | `0` / `100` | a faixa |
| `size` / `thickness` | `132` / `14` | lado do quadrado e espessura do anel |
| `start` / `sweep` | `135` / `270` | em graus, 0° às 3 horas — `180`/`180` faz meio-arco |
| `bands` | — | faixas coloridas: **nome de chave** ou o JSON no atributo |
| `needle` | `false` | desenha a agulha |
| `show_value` / `decimals` | `true` / `0` | o número no meio |
| `unit` / `label` | — | sufixo colado no número, e a legenda embaixo |

### `lcdnumber` (`lcd`)
Dígitos de sete segmentos (`QLCDNumber`). O valor é lido como **texto** e só vira número formatado quando parseia como tal — é o que deixa um `12:34` de relógio passar inteiro.

```gv
lcdnumber(::value = @relogio, size = 52)
lcdnumber(::value = @volume, digits = 3, pad = true, color = #F9E2AF)
```

Props: `value`, `digits` (o `setDigitCount`; `0` = o que vier), `size` (altura do dígito, default `44`), `color`, `decimals`, `pad` (enche com `0` em vez de espaço), `ghost` (default `true`: desenha os segmentos apagados num tom fraco).

`.`, `,` e `:` ocupam **menos** que um dígito, como num mostrador de verdade.

### `linechart` · `sparkline` · `barchart` · `piechart` (`donut`)
Os gráficos. `items` é a convenção de sempre — o **nome** de uma chave com um array JSON —, em duas formas:

```json
[12, 19, 7, 24]
[{"label": "Jan", "value": 12}, {"label": "Fev", "value": 19}]
```

```gv
sparkline(items = latencia, width = 180, height = 30)
linechart(::items = @vendas, min = 0, area = true, points = true)
barchart(::items = @vendas, colorful = true)
piechart(::items = @fatias, size = 190, percentages = true)
donut(::items = @fatias, size = 190, colors = "#89B4FA,#A6E3A1")
```

| prop | vale para | o que faz |
| --- | --- | --- |
| `items` | todos | nome da chave com a série |
| `min` / `max` | linha, barra | vazio = automático; escrito, **fixa** a escala |
| `color` | linha, barra | vazio = a primária do tema (ou a da classe `.gss`) |
| `area` / `points` | linha | preenche sob a linha; marca cada ponto (até 40) |
| `axes` / `grid` | linha, barra | `sparkline` é `linechart(axes = false)` |
| `colorful` | barra | uma cor por categoria, ciclando a paleta do tema |
| `donut` | pizza | buraco como fração do raio; `donut` já vem com `0.6` |
| `percentages` | pizza | escreve o % sobre cada fatia com espaço para ele |
| `colors` | pizza | chave, JSON de hex, ou lista por vírgula |
| `series` | **linha** | nome da chave com **várias** séries (ver abaixo). Presente, vence `items` |

- **`width`/`height`** passam pelo `parse_length` do motor: `width="fill"` vale num gráfico como vale numa `row`.
- **A barra nasce do ZERO** quando `min` não é declarado — começar em 40 exagera a diferença entre 41 e 42.
- **Série vazia escreve "sem dados"**, não desenha nada: um gráfico em branco é indistinguível de um quebrado.
- **Série múltipla (só `linechart`/`sparkline`, e portanto `area=`/`points=`):** `series="chave"`, onde a chave guarda um array de objetos `{ name, points, color? }`. `points` aceita as mesmas duas formas de `items`. Sem `color`, cada linha recebe uma cor do ciclo do tema, e uma legenda aparece no canto (só com `axes`). `barchart`/`piechart` seguem série única.

```json
[{"name": "API", "points": [12, 19, 7], "color": "#89B4FA"},
 {"name": "DB",  "points": [{"label": "Jan", "value": 8}]}]
```

```gv
linechart(::series = @carga, min = 0, grid = true)
```

### `space` (`spacer`)
Espaço vazio — o `QSpacerItem`. Sem `width`/`height` é `Fill` nos dois eixos (o espaçador **flexível**, que empurra o resto para a borda); com eles, um vão fixo.

```gv
row {
  text(content = esquerda)
  space
  text(content = direita)
}
row {
  text(content = a)
  space(width = 80)
  text(content = b)
}
```

### `select` (`dropdown`, `combobox`)
Seletor. Atributos: `options`, `value`, `on_change`, `placeholder`, `label_field`, `value_field`, `color`, `form_control`, `rules`, `msg`.
`form_control` sem `value`/`on_change` liga os dois ao nome do controle (ver `form`).

### `comboedit` (`editablecombo`)
Combo editável: campo de texto com lista de sugestões. Atributos: `options`, `value`, `placeholder`, `on_change`, `on_select`.

### `form`

Agrupa `form_control`s. Renderiza como uma `column` (aceita `spacing`,
`width`, …). Dá a cada controle um id de foco estável e liga o **Enter** de
qualquer campo ao envio (e avança o foco para o próximo, Tab-like).

```gv
form(name = cadastro, on_submit = salvar(), on_validation_error = apontar()) {
  input(form_control = nome, rules = "required|minlen:3", msg = "informe o nome")
  maskedinput(form_control = cpf, rules = "required|digits:11", mask = cpf)
  spinbox(form_control = idade, ::value = @idade, rules = "gte:18", min = 14, max = 90)
  select(form_control = uf, ::options = @ufs, rules = required)
  checkbox(form_control = aceite, rules = accepted, label = "Aceito os termos")
  button(type = reset, text = Limpar, on_click = limpar())
  button(type = submit, text = Salvar)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `on_submit` (`on_submit`) | — | ação roteada para `on_form_submit` quando o envio **passa** nas regras. Sem regras em nenhum controle, sempre dispara (contrato antigo). |
| `on_validation_error` (`on_validation_error`) | — | ação roteada para `on_form_validation_error` quando o envio **falha**. Recebe as falhas como JSON: `[{"campo":"nome","msg":"…"}]`. |
| `validate_on` (`validate_on`) | `submit` | `submit`: regras só rodam no envio; um campo editado tem seu erro **apagado**. `change`: cada campo editado revalida a si mesmo na hora. |
| `error_prefix` (`error_prefix`) | `erro_` | prefixo das chaves de contexto onde as mensagens por campo são publicadas — `{erro_nome}` etc. |
| `name` (`nome`) | `""` | desambigua dois `form` na mesma tela. |

**As regras (`rules`) num `form_control`** — uma string estilo Laravel, `|`
separando, `:` para o argumento:

| regra | falha quando |
| --- | --- |
| `required` | vazio (após trim) |
| `minlen:N` / `maxlen:N` | menos / mais de N caracteres |
| `digits:N` ou `digits:MIN,MAX` | fora dessa contagem de **dígitos** (ignora pontuação — CPF, telefone) |
| `gte:N` / `lte:N` | número fora do limite (não-número também falha) |
| `email` | não parece um e-mail (vazio passa) |
| `accepted` | não é `true`/`on`/`1`/`yes` (para `checkbox`) |
| `fn:NOME` | a função global Luau `NOME(valor)` devolve uma string (mensagem); `nil`/`""` = ok |

- **`pattern="regex"`** é atributo à parte (uma regex tem `|` e `:`). **`msg="…"`**
  é a mensagem única do campo, no lugar do texto-padrão do motor.
- **`:invalid` no `.gss`** — o motor acende esse pseudo-estado no controle
  enquanto o `{erro_<campo>}` dele estiver preenchido. Não é uma classe que o
  script liga: `.campo:invalid { border_color: var(--erro); }`.
- **Regra malformada** (`rules="minlen"` sem argumento, regra desconhecida) sai
  no stderr e é ignorada — não trava o envio.
- **`button(type = submit)`** dispara o envio; **`type="reset"`** apaga os
  `{erro_<campo>}` (e o `:invalid`) e então roteia o próprio `on_click`.

---

## Menus (`src/menu.rs`)

Uma **camada de overlay própria**, acima de tudo — inclusive dos diálogos e dos
toasts, que é a ordem de um SO desktop de verdade. Só um menu (ou uma cascata)
fica aberto por vez no app inteiro.

Os itens vêm de duas formas, e as duas se misturam livremente: **filhos
escritos** no markup, ou **`items` apontando para uma chave** com um array JSON
— a mesma convenção do `options` de um `select` e do `items` de uma
`listview`.

### `menubar`

A faixa de menus da janela, ancorada onde o markup a escreveu. Filhos: `menu`.

```gv
row(class = barra) {
  menubar {
    menu(label = Arquivo) {
      menuitem(label = Novo, on_click = novo())
      menuitem(label = Abrir, on_click = abrir())
      menu(label = Recentes) {
        menuitem(label = "projeto-a.gv", on_click = abrir_recente("a"))
      }
      menuseparator
      menuitem(label = Sair, on_click = sair())
    }
    menu(label = Editar) {
      menuitem(label = Copiar, on_click = copiar())
    }
  }
}
```

Não leva props: a aparência da faixa é da `row`/classe em volta dela.

### `menu`

Um menu — no primeiro nível de uma `menubar` ele é o título clicável; aninhado
dentro de outro `menu`, é um **submenu**, com profundidade arbitrária.

| prop | default | o que faz |
| --- | --- | --- |
| `label` | `""` | o texto do título |
| `icon` | — | glifo ou caminho de `.svg` à esquerda |
| `disabled` | `false` | inerte, esmaecido, não abre; aceita `@chave` (vale também no `menuitem`) |
| `items` | — | **nome da chave** com os itens em JSON, em vez de filhos escritos |
| `variant` | — | `primary`/`secondary`: o gatilho com o estilo de botão do tema (fora de uma `menubar`) |
| `on_click` | — | fora de uma `menubar`: o gatilho vira split button (o rótulo dispara a ação, o "▾" abre o menu; as metades se tocam, com um traço de 1 px entre elas) |
| `color` / `class` | — | fora de uma `menubar` (0.166): com `color` no atributo, ou `color`/`gradient` na classe, o gatilho se pinta como um `button` do app — fundo, `text_color`, `:hover`/`:active`/`:disabled`, `padding`, `size`, `bold`, `border_radius`. Sem cor, o botão do tema |

A forma dinâmica aceita a árvore inteira, submenus incluídos:

```lua
ctx.menu_dinamico = [[
  [ { "label": "Item 1", "action": "dyn_item_1" },
    { "separator": true },
    { "label": "Item 2", "items": [
        { "label": "Sub A", "action": "dyn_sub_a" },
        { "label": "Sub B", "action": "dyn_sub_b", "disabled": true } ] } ]
]]
```

```gv
menu(label = Dinâmico, ::items = @menu_dinamico)
```

### `menuitem`

A folha: o que se clica.

| prop | default | o que faz |
| --- | --- | --- |
| `label` | `""` | o texto |
| `icon` | — | glifo ou `.svg` à esquerda |
| `on_click` | — | a ação despachada; sem ela o item não faz nada |
| `checked` | — | **nome de uma chave**: quando ela é verdadeira, o item mostra ✓ |
| `disabled` | `false` | inerte e esmaecido; aceita `@chave` (0.165) — o item acompanha o `busy_*` de uma ação em curso |

Clicar fecha a cascata inteira e roteia `on_click` como um `button` comum —
inclusive com o sufixo (`on_click="abrir_recente:a"` chama
`abrir_recente("a")`).

### `menuseparator`

Uma linha entre grupos de itens. Sem props. Na forma dinâmica é
`{ "separator": true }`.

### `contextmenu`

O menu de botão direito. O **primeiro filho** é o conteúdo que fica na tela; os
`menu`/`menuitem` seguintes são o que aparece ao clicar com o botão direito
sobre ele.

```gv
contextmenu {
  container(class = cartao) {
    text("Clique com o botão direito aqui")
  }
  menuitem(label = Renomear, on_click = renomear())
  menuseparator
  menuitem(label = Excluir, on_click = excluir())
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | nome da chave com os itens, em vez dos filhos escritos |

Com um menu aberto, outro clique direito fora dele o troca pelo do novo lugar.

O menu abre **na posição do cursor**, e não ancorado ao layout — é a diferença
entre ele e o `popover`, que é ancorado de propósito (ver a seção do
`popover`).

## Controle de fluxo e composição

### `each` (`foreach`, `for`)
Repete por item. Forma curta (um nó): `row(each = @servicos as s, class = linha)`. Bloco: `each @servicos as s { … }`, com os atributos do laço entre parênteses depois da variável — `key`/`reorder_key` (identidade do item), `fallback` (componente desenhado quando a lista é vazia) e `on_reorder` (arrastar para reordenar). Dentro do corpo, `@s.campo` lê o item, e `@itens.0.nome` desce por índice. A tag `foreach(items, var)` (`for`) continua aceita; o atributo `:for_each = x, var = v` num nó está depreciado.

### `if` / `else if` (`elseif`) / `else`
Condição por [expressão](#expressões). Forma curta: `if = expr` em qualquer nó, e `else` (marcador) no irmão **imediatamente seguinte**. Bloco: `if expr { … } else if expr { … } else { … }`. `else` fora de posição é erro de parse.

- `matches = @busca` — **busca de texto**: ao lado de um `if =`, casa quando cada palavra do valor aparece, sem diferenciar maiúsculas, no valor da condição. Agulha vazia casa sempre. `text("{s.nome}", if = @s.nome, matches = @busca)` filtra uma lista sem uma linha de script; é o que o `command` usa por dentro.
- Os comparadores antigos (`equals`, `not_equals`, `one_of`/`equals_any`, `contains`/`has`, `empty`/`not_empty`) ainda são aceitos, com aviso de depreciação (a tag `elseif` também é aceita, sem aviso); ver [Formas depreciadas](#formas-depreciadas).

### `computed`
Estado derivado do bloco: `computed { total = len(@itens) }`. Uma entrada por linha (ou separadas por vírgula), cada uma uma expressão que pode ler as anteriores; vale para os irmãos e descendentes (no nível do `component`/`screen`, também para a raiz) e é recalculada quando o que lê muda. Só a view enxerga. Ligar um widget pelo nome (`::value = @total`) é erro de parse.

### `match`
`match @x { "a" { … } "b", "c" { … } else { … } }`: a cadeia `if`/`else if`/`else` sobre o mesmo valor. Padrões literais; `else` opcional, por último.

### `template`
Agrupa nós sem desenhar caixa: o uso que resta é `template(slot = nome) { … }`, para mandar vários nós a um slot nomeado. Como condição ou laço (`template(if = …)`, `template(:for_each = …)`) está depreciado — use o `if`/`each` de bloco.

### `slot`
O buraco que o conteúdo escrito **entre as tags** de um componente preenche: `groupbox("…")` renderiza esse `…` onde o template do `groupbox` escreveu `slot`. Dentro de um componente que usa outro, `Interno { slot() }` **repassa** o conteúdo recebido, e `slot(name = x, slot = y)` repassa o `x` para o `y` do de dentro (0.170). Conteúdo etiquetado para um slot que o componente não declara é avisado.

```gv
// no template do componente
container {
  column {
    slot
  }
}
```

- O conteúdo é avaliado no contexto e com o **dono de quem escreveu**: um `on_click="salvar"` escrito dentro de um `groupbox` chega no handler da **tela**, não do widget. Não escreva `app:` nele.
- Os filhos do próprio `slot` são o **conteúdo de reserva**, usado quando quem chama não escreve nada dentro da tag. Esses são do componente e enxergam as props dele.

**Mais de um buraco:** `slot(name = footer)` no template, e o atributo `slot` no uso. O que não for etiquetado vai para o `slot` anônimo.

```gv
card(title = Servidor) {
  text(content = "uptime 31 dias")
  template(slot = footer) {
    button(text = Reiniciar, on_click = reiniciar())
  }
}
```

- `template(slot = "…")` agrupa vários nós; para um nó só, o atributo direto (`button(slot = footer, …)`) evita o embrulho.
- Vários blocos com o mesmo nome se concatenam na ordem escrita; o conteúdo anônimo preserva a ordem de documento mesmo com um bloco nomeado no meio dele.
- Dentro do componente, `{slot_<nome>}` vale `true` quando aquele slot foi preenchido — é o que permite decorar uma região opcional (a linha divisória que só existe quando existe rodapé).
- O nome é **fixo**, resolvido no template: `slot(name = @aba)` (nome vindo do contexto) ainda não existe.

### `render`
Desenha o componente cujo **nome** está num atributo: `render(component = @cartao, titulo = Oi)`. O `component` (ou `is`) leva o nome, literal ou vindo de uma prop/chave. Os demais atributos são as props dele, os filhos viram o conteúdo do `slot` e `class`/`id` viram overlay, como numa tag escrita à mão. Nome vazio não desenha nada; nome não registrado é `UnknownComponent`. É o par de `prop(component, name = "…")`, que declara uma prop que recebe o nome de um componente.

### `include`
Inclui outro template. Atributo: `src`; demais atributos viram props.

### `import`
Registra um componente por nome. Atributos: `name`/`as`, `from`.

### `lazy_import`
Declara um componente **sem carregá-lo**: o arquivo não é lido, e não há AST nem VM do
script dele, até um script chamar `import_component`. Atributos: `href` e `as` (o nome
vale no app inteiro e não pode ser o de outro componente).

```gv
resources {
  lazy_import(href = "relatorio.component.gv", as = Relatorio)
}
if @relatorio_pronto {
  render(component = "Relatorio")
}
```

```lua
local ok, message = import_component("Relatorio")
```

Um `link(rel = import)` dentro de um `if` falso **carrega**: só não desenha. Use o
`lazy_import` para o que a maioria das sessões não abre.

---

### `viewmodel`

A lógica de um `component` de arquivo, no nível dele (ao lado do `resources`, não dentro): `viewmodel { return { state = {…}, commands = {…} } }`
(o padrão: Luau normal no próprio `.gv`, com chaves como delimitador), ou `viewmodel(src = "dominios.vm.luau")` para uma lógica
grande em arquivo ao lado. O estado, os derivados, a validação e os comandos são de cada
instância. Na view, `@nome` lê estado, derivado e prop; `::value = @nome` vincula um campo do estado;
`on_click = adicionar()` chama o comando desta instância; `@errors.campo`, `@can.comando` e `@busy.comando` dão o
status. Com `src`, F12 e o hover em `@nome` e `comando()` vão ao `.vm.luau`.
A referência completa está em `docs/LINGUAGEM.md`, "ViewModel".

## Recursos externos

### `script`
Comportamento em Lua: `script """…"""` (inline) ou `script(src = "arquivo.luau")` (externo, resolvido relativo ao template). O valor de cada ação é o nome de uma função definida aqui.

### `link`
Recurso externo declarado no próprio template. `rel` escolhe o tipo: `stylesheet` (padrão, um `.gss` global; com `scoped = true`, só do componente que o declarou), `import`/`component` (outro template, nomeado por `as`/`name`), `data` (JSON no contexto, sob a chave `as`/`name`) e `theme` (paleta JSON). Atributo do caminho: `href`; `@nome/arquivo.gv` é um arquivo de uma biblioteca de UI (`glacier add`), em `.glacier/libs/nome/`.

### `style`
`style {…}` é GSS inline — local ao arquivo por padrão, do app inteiro com `global = true`. `style(href = "…")` equivale a `link(rel = stylesheet)`, inclusive no `scoped = true`.

---

## Cabeçalho da tela

### `screen`
Raiz que declara o título (e, num arquivo avulso, os metadados da **janela**) e separa o que não desenha do que desenha. Num app com `app` raiz, a `screen` filha é só conteúdo — ver [`app`](#app-aplicativo--a-raiz-de-um-app-com-telas). Atributos: `title`, `size` (`"960 700"`, `"960x700"`), `min_size`, `max_size`, `fixed_size`, `resizable`, `decorations`/`decoracoes` e `icon`. O `fixed_size` é tamanho, mínimo e máximo de uma vez, e não convive com `size`/`min_size`/`max_size`/`resizable` (erro de parse). O template ganha do builder Rust; o título acompanha a navegação entre telas; o tamanho só é reaplicado no hot-reload quando o número muda no arquivo. Um `.gv` que é pedaço de tela usa `component`, não este. O `icon` é o ícone da **janela**, e é um caminho lido pela fonte de assets — como o `source` de um `image`, e como o `icon` da [`tray`](#tray-bandeja--item--check--separator), que é o da bandeja e outro atributo. Arquivo que falta ou não decodifica avisa no terminal e deixa a janela sem ícone; nunca impede de abrir.

### `component`
A mesma casca do `screen` para um `.gv` que é pedaço de tela (importado por outro template), não janela. Agrupa declarações igual e **não leva atributo nenhum** — `title`/`size` ali seriam promessa sem efeito, e viram erro de parse com a explicação.

`state { aberto = false, toques = 0 }` declara o estado **de cada instância** do componente (0.170): `@aberto` lê o da instância, `::checked = @aberto` grava nele e o `ctx.aberto` do script do componente é o dela. Num `each … (key = id)` a identidade é o item. `@app.x` lê o global.

**Alcançar esse estado de fora: `on_app_event` (0.187).** Um handler global não escreve num `state` de instância — a ponte é um evento da própria janela, em que **quem tem o estado escuta**: um nó do componente declara `on_app_event = fechar()` e qualquer script da janela faz `app.emit("fechar")`. O pai não precisa conhecer as chaves internas do filho.

```gv
column(class = painel, on_app_event = fechar()) { … }
```
```lua
app.emit("fechar")                      -- só ESTA janela; broadcast() vai às outras
app.emit("selecionar", { id = "42" })   -- tabela vira JSON, e volta tabela
```

A ação vai para o **dono do nó** que a escreveu, como um `on_click` (o payload chega como o `value`); só escuta quem está no ramo avaliado, e todas as instâncias com a mesma ação recebem. Um script que prefira o gancho define `function on_app_event(evento, carga)` — sem ele cai no `on_broadcast` (compatibilidade). Em Rust, `Component::on_app_event`. É o avesso de `prop(type = action)`, que é o pai passando um comando para dentro.

### `resources`
Dentro do cabeçalho, agrupa o que a tela precisa e não aparece: `style`, `script`, `link`, `import` e `component(name = "…")`. O que estiver fora dele (ainda dentro do cabeçalho) é o layout. É opcional — com uma ou duas declarações, elas podem ficar soltas dentro do cabeçalho.

### `app` — a raiz de um app com telas
É a **raiz do arquivo** (a única tag no topo) e descreve o aplicativo; as telas são filhas dele. Atributos: `id` (obrigatório), `single_instance`, `remember_geometry`, `antialiasing` (booleanos), `toast_period` e `reload_period` (ms), `font` (a família padrão), `mono_font` (a família do `font: mono` do `.gss`), `busy_buttons` (o [botão ocupado automático](#botão-ocupado-automático)) e `busy_release = toast`, `imports = local` (o `as` de um import vale só no arquivo que importou; global só com `link(…, global = true)` no `resources` do app), `gss_strict` (propriedade desconhecida no `.gss` vira erro), `gss_color` (`css`, o padrão desde a 0.171: `color` é sempre a cor do conteúdo; ou `legacy`, depreciado: o `color` de um `button` é o fundo), `application_id` (Linux) e os da **janela principal** — `size`, `min_size`, `max_size`, `fixed_size`, `resizable`, `decorations`, `icon`. O `id` dá nome ao diretório de dados (`$XDG_DATA_HOME/<id>`, `%APPDATA%\<id>`, `~/Library/Application Support/<id>`), onde a geometria lembrada e o `storage` gravam e que o markup lê como `{__data_dir}`, e é a chave da instância única. Por isso só aceita letras, dígitos, `-`, `_` e `.`. Filhos: um `resources` (declarações **globais**: `link` de tema/`.gss`/dados, `component(name)`, `import`, `dialog`, `font(src, family)` — uma fonte embutida — e a `tray`) e as `screen`. `app` e `tray` **só existem na raiz**: dentro do `resources` de uma tela são erro de parse. É lido antes do boot, e o builder Rust (`.single_instance(…)`, `.storage_dir(…)`) vence o markup onde é usado.

Cada `screen(name = "…")` filha leva `name` (o de `navigate_to`/`open_window`), `initial` (no máximo uma; sem nenhuma vale a primeira), `title` e `src`. Inline (corpo escrito ali), por arquivo (`src="views/ajustes.gv"`, raiz `screen`/`component` de sempre) ou **sem corpo e sem `src`** — servida por um `impl Component` que o `.main` do `main.rs` registra com esse nome. `size`/`icon`/… numa `screen` sob o `app` são erro: a janela é do app, e o tamanho de uma filha vai em `open_window("tela", { size = "420 300" })`. Os nomes de componente são do app inteiro (repetir um é erro).

```gv
app(id = meu_app, single_instance = true, remember_geometry = true, size = [980, 640]) {
  resources {
    link(rel = stylesheet, href = "views/app.gss")
    tray("…", icon = "views/assets/icone.png")
  }
  screen("…", name = home, initial = true, title = Início)
  screen(name = ajustes, title = Ajustes, src = "views/ajustes.gv")
}
```

### `tray` · `item` · `check` · `separator`
O ícone de bandeja, no `resources` do `app` raiz. Atributos: `icon` (obrigatório) e `tooltip`. O menu são os filhos: `item(id, label, on_click)`, `check(id, label, checked, on_click)` e `separator`; `label` e `checked` aceitam `{chave}` e acompanham o contexto. As ações `tray:open`, `tray:quit` e `notifications:toggle` são tratadas pelo runner, e qualquer outra vai ao script da tela principal — ver [Ações da bandeja](#ações-da-bandeja-tray). No máximo uma por aplicativo. A bandeja só aparece com a feature `tray` do glacier-ui.

```gv
tray(icon = "views/assets/icone.png", tooltip = "Meu App") {
  item(label = Abrir, on_click = "tray:open")
  check(label = Avisos, :checked = "{avisos}", on_click = alternar_avisos())
  separator
  item(label = Sair, on_click = "tray:quit")
}
```

### `component(name = "…")` — declarar um componente na própria tela
A **terceira forma** de ter um componente. As outras duas trazem de um arquivo (`import`, `link(rel = component)`); esta declara ali mesmo, dentro do `resources`.

```gv
screen(title = Serviços) {
  resources {
    component(name = LinhaLog) {
      props {
        prop(name = hora)
        prop(name = texto)
        prop(name = nivel, default = info)
      }
      row(spacing = 12, align_y = center) {
        text(content = @hora, size = 11)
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

- **A casca é a mesma de um arquivo, de propósito**: `props` e depois o layout. A única diferença é o `name` — no arquivo o nome vem do `import`; aqui ele precisa ser dito. Promover a declaração a arquivo (ou o contrário) é recortar e colar.
- **Para que serve**: a maior parte dos componentes de uma tela é pequena e só serve àquela tela. É a mesma razão de existir um `style` inline ao lado do `link(rel = stylesheet)`.
- **Sem `script` próprio** (não há arquivo contra o qual resolver `src`/`require`): as ações escritas dentro dele caem no `update` da **tela que o declarou**. O id do item viaja como argumento da ação — `on_click = detalhar(@s.id)`.
- **Mesmo espaço de nomes** que `import`/builtins/`register`, com a mesma regra: declara se o nome está livre ou se hoje ele guarda um builtin. Um componente registrado pelo app vence.
- Componentes locais **se compõem** entre si e convivem com `import` no mesmo `resources`.
- Na **raiz** do arquivo, `component` é o cabeçalho e não leva atributo nenhum; no `resources`, leva só o `name` — e sem ele é erro.

### `props` / `prop`
O contrato de um `component`: quais props ele aceita. `prop(name = label)` é obrigatória; `prop(name = cor, default = #89B4FA)` é opcional e o default entra quando quem chama omite. `type = string | number | bool | list | object | action | component` confere o valor (ver [Props com tipo](#props-com-tipo)). Passar uma prop não declarada é erro (a extensão marca no editor e completa os nomes ao digitar dentro da tag). Declarar é opcional: sem `props` nada é checado. Um `props` vazio é um contrato — "não aceito prop nenhuma". Não vale num `screen`: ninguém *usa* uma janela, ela é aberta.

O cabeçalho não desenha nada, então engano ali vira **erro de parse** (com linha/coluna) em vez de silêncio: arquivo sem cabeçalho, cabeçalho que não envolve o arquivo inteiro (irmão do layout ou aninhado nele), atributo desconhecido, `size`/`min_size` que não seja par de números, `resizable` não booleano, widget dentro do `resources`, `resources`/`props` fora de um cabeçalho, `prop` sem `name` ou repetido.

---

## Ações built-in

Ações tratadas pelo próprio motor (`GlacierUI::dispatch`), sem código no
componente. O que vem depois do `:` é uma **chave de contexto** nas quatro
primeiras, e um comando nas demais.

| Ação | Efeito |
| --- | --- |
| `clipboard:<chave>` | copia o valor de contexto `<chave>` para a área de transferência |
| `open:<alvo>` | abre no navegador do SO — `<alvo>` é uma chave de contexto ou, se ela não existir, a própria URL |
| `textarea_end:<binding>` | rola o `textarea` de `binding` até o fim (e leva o cursor pro fim) |
| `textarea_top:<binding>` | o par do anterior: rola até o topo |
| `window:minimize` / `window:maximize` / `window:close` | controles da janela (`window:toggle_maximize` é alias de `maximize`); o estado fica em `@glacier_window_maximized` |
| `window.fullscreen()` / `window.exit_fullscreen()` / `window.toggle_fullscreen()` | tela cheia; com um `id`, só aquele nó; o estado fica em `@glacier_window_fullscreen` |
| `audio.toggle("nome")` / `video.toggle("nome")` | controlam o `audio` ou o `video` de nome `nome` (também `play`, `pause`, `stop`, `seek`, `volume`; no vídeo, `skip`, `speed`, `toggle_mute`, `volume_by`, `speed_by`, `next_audio`, `toggle_subtitles` e `select`) |
| `window:drag` | inicia o arraste — use no `on_press` de uma região da barra de título |
| `window:resize:<dir>` | inicia o redimensionamento; `dir` ∈ `n,s,e,w,ne,nw,se,sw` |
| `style:<nome>` | troca o estilo builtin ativo (ver `src/style.rs`); `style:set` é reservado para a forma `Select(onChange = "style:set")` |
| `dialog:<nome>` | abre o `dialog(name = "<nome>")` declarado no `resources` |
| `dialog:close` | fecha o diálogo em exibição (`dialog:fechar` é alias) |
| `whatsthis:on` / `off` / `toggle` | liga/desliga o modo pegajoso do `whats_this=` (chave `__whatsthis`) |

Qualquer outro valor de ação é o nome de uma função: exata, ou `nome:sufixo` —
sem uma função `nome:sufixo`, o motor chama `nome(sufixo, value)`.

#### Ações da bandeja (`tray:`)

Estas três **não** passam pelo `dispatch` do motor: quem as trata é o runner
(`Daemon::on_tray`), porque o efeito é do aplicativo inteiro e não da janela —
e a bandeja segue viva com a janela principal recolhida. Valem no `on_click` de
um `item`/`check` da [`tray`](#tray-bandeja--item--check--separator).

| Ação | Efeito |
| --- | --- |
| `tray:open` | reabre a janela principal (ou traz para a frente, se já visível). É o mesmo do clique esquerdo no ícone da bandeja, no Windows |
| `tray:quit` | desliga a bandeja e encerra o aplicativo — o único jeito de sair quando a janela foi recolhida |
| `notifications:toggle` | inverte o interruptor global das notificações do SO (`glacier_ui::notifications_enabled`). Combina com o `checked` de um `check`, lido da chave especial `{__notifications}` |

A lista é **fechada**. Qualquer outro `on_click` de item da bandeja vai ao
script/`update` da **tela principal**, como um clique qualquer — inclusive um
que comece com `tray:`, que ali vira a chamada `tray(sufixo, value)` da regra
acima. É assim que um item da bandeja chama uma função sua.

```gv
tray(icon = "views/assets/icone.png", tooltip = "Meu App") {
  item(label = Abrir, on_click = "tray:open")
  check(label = Notificações, :checked = "{__notifications}", on_click = "notifications:toggle")
  separator
  item(label = Sincronizar, on_click = sincronizar())
  // vai ao script da principal
  item(label = Sair, on_click = "tray:quit")
}
```

- **`{__notifications}` não mora no contexto de motor nenhum**: é a chave que o
  runner interpola nos rótulos e marcações da bandeja, lendo o interruptor
  global. Escrever nela pelo script não faz nada — quem a inverte é
  `notifications:toggle`.
- **`icon` é obrigatório** e passa pela fonte de assets, como o `src` de
  um `image`: relativo à raiz de assets (na prática, o diretório do projeto).
  Sem o arquivo, o app avisa no stderr e **fica sem bandeja** — e sem bandeja,
  um app que se recolhe não tem como voltar.
- Tudo isso só existe com a feature `tray` do glacier-ui, e no macOS a bandeja
  não sobe (exige a thread principal).

---

## Builtins (registrados pela lib)

> **`class` num componente** (0.69). Escrever `class` na tag de um componente —
> builtin da lib ou do seu app — estiliza a **raiz expandida** do template dele.
> Antes da 0.69 isso era um **no-op silencioso**: a classe era lida, viajava no
> mapa de props e não pintava nada, sem erro nem aviso.
>
> A escada de especificidade, do mais fraco ao mais forte:
>
> ```
> seletor de tag do componente  <  tag builtin  <  classe do template  <
> classe do USO  <  id do template  <  inline do template
> ```
>
> Em uma frase: **a classe escrita no uso vence as classes do template, e perde
> para os atributos inline do template.** É a intuição do CSS — classe é
> default do autor, inline é decisão dele.
>
> Para um seletor composto ou combinado do `.gss` (0.122), a raiz responde
> pelos **dois** nomes: o tipo do template e o uso, com a classe e o id
> escritos nele. `Card > text` e `column > text` alcançam os mesmos filhos, e
> `.lista > Card.destaque` alcança a raiz. O conteúdo de slot tem o **uso** como
> pai: em `Caixa(class = c) { text }`, `.c > text` casa.
>
> Ela aplica **só na raiz**. Estilizar um nó específico lá dentro é uma prop com
> nome próprio, e **todo builtin da lib tem as suas** desde a 0.89 — o
> `field_class` do `spinbox` foi o primeiro, hoje é o padrão da biblioteca.

### Injetar classe nos nós de dentro de um builtin

Toda prop de classe termina em `_class` e o prefixo nomeia o alvo. A classe
injetada é aplicada **depois** da classe da lib no mesmo nó, então ela redefine
o que quiser do default e herda o resto — inclusive os `:hover`.

| widget | props de classe |
| --- | --- |
| `badge` | `text_class` |
| `avatar` | `image_class`, `fallback_class`, `initials_class` |
| `accordionitem` / `toolboxitem` | `head_class`, `mark_class`, `title_class`, `sub_class`, `body_class` |
| `buttonbox` | `accept_class`, `reject_class`, `destructive_class` |
| `card` | `header_class`, `title_class`, `subtitle_class`, `body_class`, `footer_class` |
| `frame` | `box_class`, `content_class` |
| `groupbox` | `frame_class`, `header_class`, `title_class`, `actions_class`, `content_class` |
| `listview` | `list_class`, `item_class`, `selected_class`, `label_class`, `sub_class` |
| `radiogroup` | `option_class`, `options_class` |
| `spinbox` | `field_class`, `step_class`, `glyph_class` |
| `statusbar` | `bar_class`, `message_class`, `content_class` |
| `tabbar` | `tab_class`, `tab_active_class`, `label_class` |
| `toolbar` | `bar_class`, `content_class` |
| `toolbutton` | `icon_class`, `label_class`, `content_class` |
| `alert` | `title_class`, `description_class` |
| `kbd` | `text_class` |
| `descriptionlist` | `row_class`, `label_class`, `value_class` |
| `field` | `label_class`, `description_class`, `error_class` |
| `dropdownbutton` | `button_class` |
| `inputgroup` | `addon_class`, `action_class` |
| `command` | `input_class`, `item_class`, `label_class`, `hint_class` |

Onde há um par base/refinamento (`item_class` + `selected_class`, `tab_class` +
`tab_active_class`), o segundo vence o primeiro. A raiz de cada widget não tem
prop: `class` no uso já a alcança.

```gv
listview(::items = @servicos, ::value = @qual, selected = @qual, item_class = linha, selected_class = linha_ativa)
```

### `badge`
Rótulo/etiqueta ("pílula") embutido. Props: `badge_text` (`badge`), `badge_bg`, `badge_fg`, `badge_size` (`13`), `text_class`. As duas cores têm default numa classe da lib (`.badge-pill` / `.badge-text`), não no atributo — é o que deixa uma classe injetada pintar. Ver `BUILTINS.md` para estender.

### `spinbox`
Campo numérico com os degraus de somar/subtrair — o `QSpinBox` do Qt. Clicar soma ou subtrai `step`, saturando em `min`/`max`; a aritmética roda no widget, em Rust, **sem código do lado do app**.

```gv
spinbox(::value = @quantidade, min = 1, max = 99)
spinbox(::value = @preco, min = 0, max = 10, step = 0.25, width = 90)
spinbox(::value = @zoom, min = 25, max = 400, step = 25, layout = inline)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — (**obrigatória**) | **nome** da chave de contexto onde o número mora. É o que torna duas instâncias independentes: o widget não guarda estado, escreve na chave que o app nomeia |
| `min` / `max` | `0` / `100` | limites; o clique satura neles (a faixa padrão do Qt) |
| `step` | `1` | passo de cada clique |
| `decimals` | do `step` | casas decimais da saída — é o que fecha o `QDoubleSpinBox`. **Sem ela** as casas saem do `step` como escrito (`step="0.25"` → 2 casas), o que acerta quase sempre e erra em `step="1"` sobre um preço: `10`, não `10.00` |
| `layout` | `stacked` | `stacked`: as setinhas `▴▾` empilhadas e coladas à direita do campo (o `QSpinBox` clássico). `inline`: `−  campo  +`, degraus nas pontas (o `spinbox` do Qt Quick Controls) |
| `width` | `72` | largura do campo |
| `placeholder` | vazio | dica quando a chave está vazia |
| `field_class` | vazio | classe aplicada **ao campo de dentro**, não ao widget inteiro. Ver a nota abaixo sobre por que não se chama `class` |
| `step_class` / `glyph_class` | vazio | classe dos botões de degrau e do glifo dentro deles |
| `form_control` | vazio | repassado ao campo de dentro: dá a ele um id de foco estável e liga o **Enter** da `form` que o envolve (submeter + avançar para o próximo controle). **Tab não depende disto** — a travessia por Tab é um listener global do motor e já alcança qualquer widget focável |
| `rules` / `msg` | vazio | repassados ao mesmo `textinput` de dentro — dentro de um `form`, o campo entra na validação declarativa (`rules="gte:18"`, ver `form`). O `value=` segue obrigatório. |
| `dec_text` / `inc_text` | `▾`/`▴` (stacked), `−`/`+` (inline) | glifos dos degraus |
| `glyph_size` | `11` (stacked), `15` (inline) | corpo do glifo |

- **Chave vazia**: o primeiro clique inicializa no `min` (não em `min + step`).
- **Digitação** entra filtrada (só dígitos, um `-` à frente e um `.`) e **sem saturar** — como o `QSpinBox`, que só valida ao terminar a edição; o clique seguinte satura.
- **Sem `on_change` para o app**: o `on_change` do campo interno é usado pelo próprio widget para filtrar a digitação. Quem precisa reagir lê a chave de `value`.
- **Aparência**: os degraus são pintados por uma folha GSS que o próprio widget declara, na classe `.spinbox-step` (com `:hover`/`:active`). Ela é instalada antes de qualquer `.gss` do app, então redefinir `.spinbox-step` numa folha sua vence e repinta os degraus.
- **`class` × `field_class`** (0.69): `class` estiliza a **raiz do widget** — a `row` inteira, campo mais degraus, que é o que estilizar um `QSpinBox` significa no Qt. `field_class` estiliza **só o `textinput` de dentro**. As duas são legítimas e diferentes; por isso têm nomes diferentes, em vez de um só ambíguo.

```gv
<SpinBox value="qtd" min="1" max="9"
         class="moldura"          <!-- a Row: campo + degraus -->
         field_class="campo_num"  <!-- só o campo -->
         form_control="qtd" />    <!-- só o campo -->
```


### `avatar`
Foto circular com as **iniciais como reserva** quando não há imagem — ocupa o mesmo espaço nos dois casos, para não quebrar o alinhamento de uma lista.

```gv
avatar(src = "fotos/ana.png", size = 56)
avatar(initials = AF, bg = #89B4FA, fg = #11111B)
```

| prop | default | o que faz |
| --- | --- | --- |
| `src` | — | caminho/URL da imagem; presente, vence as iniciais |
| `initials` | `?` | 1–2 letras da reserva |
| `size` | `40` | diâmetro em px |
| `bg` / `fg` | `#8080803d` / `#cdd6f4` | cores do círculo de iniciais |

### `radiogroup`
Um grupo de opções exclusivas montado de uma coleção do contexto — o `QButtonGroup`. Ao contrário da primitiva `radio`, ele **grava a chave sozinho**: nenhum handler no app.

```gv
radiogroup(::value = @plano, ::items = @planos)
radiogroup(::value = @plano, ::items = @planos, layout = row)
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — (**obrigatória**) | **nome** da chave com o array de `{id, label}` |
| `value` | — (**obrigatória**) | **nome** da chave que guarda o `id` escolhido — lida para marcar, escrita no clique |
| `layout` | `column` | `column` ou `row` (o `Qt::Orientation` do grupo) |
| `spacing` | `8` | espaço entre as opções |

- Não precisa de um `active` como o `tabbar`: aqui quem resolve a marcação é a primitiva `radio`, em Rust, onde ler a chave cujo nome está numa prop é uma linha.

---

## Builtins que embrulham conteúdo (`slot`)

Os cinco abaixo renderizam o que se escreve **entre as tags** deles. A ação de dentro pertence a quem a escreveu — um `on_click="salvar"` dentro de um `groupbox` chega no handler da tela.

### `groupbox`
Moldura com título — o `QGroupBox`.

```gv
groupbox(title = Rede) {
  checkbox(label = "Usar proxy", ::checked = @usar_proxy)
  button(text = Salvar, on_click = salvar())
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `title` | vazio | rótulo do grupo; vazio = sem cabeçalho (sobra a moldura pura) |
| `slot="actions"` | — | controles à direita da linha do título — onde vai o `checkbox` que faz o papel do `QGroupBox::setCheckable` |
| `flat` | `false` | `true` = título + linha, sem caixa (o `QGroupBox::flat`) |
| `padding` / `spacing` | `12` / `8` | espaço interno e entre os filhos |
| `title_size` | `13` | corpo do título |
| `width` | `fill` | largura do conjunto |

- **Aparência**: classes `.groupbox-frame` e `.groupbox-title`, redefiníveis numa `.gss` do app.

### `frame`
A moldura sozinha, sem título — o `QFrame`.

| prop | default | o que faz |
| --- | --- | --- |
| `shape` | `box` | `box` (contorno), `filled` (contraste, o `QFrame::Panel`) ou `none` |
| `background` | — | cor do `filled` por instância; omitida, vem da classe `.frame-filled` |
| `padding` / `spacing` | `12` / `8` | idem `groupbox` |

- Sem `Raised`/`Sunken`: o motor não tem campo de sombra.

### `card`
Superfície de um item, com cabeçalho de título e subtítulo independentes.

```gv
card(title = Servidor, subtitle = produção, width = 250) {
  text(content = "uptime 31 dias")
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `title` / `subtitle` | vazio | o cabeçalho aparece se **um dos dois** existir |
| `slot="footer"` | — | faixa de ações no pé, com linha divisória; só se paga quando preenchida |
| `padding` / `spacing` | `16` / `12` | espaço interno e entre os filhos |
| `width` | `fill` | numa grade, dê uma largura fixa a cada cartão |

```gv
card(title = Servidor) {
  text(content = "uptime 31 dias")
  template(slot = footer) {
    button(text = Reiniciar, on_click = reiniciar())
  }
}
```

### `toolbar` e `toolbutton`
A faixa de ações e o botão-ícone dela — o `QToolBar` e o `QToolButton`.

```gv
toolbar {
  toolbutton(icon = "📄", text = Novo, layout = beside, tooltip = Novo, on_click = novo())
  rule(direction = vertical)
  toolbutton(icon = "🗑", tooltip = Excluir, on_click = excluir())
}
```

| prop de `toolbutton` | default | o que faz |
| --- | --- | --- |
| `on_click` | — | **ação do app** (o widget delega) |
| `icon` / `icon_src` | `●` | glifo, ou caminho de um `.svg` (que vence o glifo) |
| `text` | vazio | rótulo, usado por `layout="beside"`/`"under"` |
| `layout` | `icon` | as três formas do `Qt::ToolButtonStyle` |
| `icon_size` / `text_size` | `16` / `12` | corpos |
| `tooltip` | vazio | num botão só-ícone, é ela que diz o que ele faz |

`toolbar` aceita `padding` (`6 8`), `spacing` (`4`), `divider` (`true`) e `width` (`fill`).

### `statusbar`
O rodapé de status — o `QStatusBar`. A prop `message` é a zona da **esquerda** (o `showMessage`); o conteúdo do slot são os permanentes da **direita** (o `addPermanentWidget`).

```gv
statusbar(message = @status) {
  badge(badge_text = "3 erros", badge_bg = #F38BA8)
}
```

Props: `message`, `padding` (`4 10`), `spacing` (`10`), `size` (`12`), `divider` (`true`), `width` (`fill`).

### `listview`
`QListWidget`: a lista rolável cujo item escolhido mora numa chave — o `tabbar` na vertical, com scroll.

```gv
listview(::items = @servicos, ::value = @servico, selected = @servico, height = 240)
listview(::items = @servicos, ::value = @marcados, selected = @marcados, mode = multi)
```

| `mode` | a chave guarda | o destaque testa |
| --- | --- | --- |
| `single` (default) | um id (`"api"`) | `@id == @valor` |
| `multi` | um **conjunto** (`"api,db"`) | `@id in @valor` |

Props: `items` (chave com o array de `{id, label, sub?}`), `value` (nome da chave), `selected` (valor atual), `mode`, `height` (default `240`), `width`, `spacing`, `padding`, `size`, `virtualize` (altura declarada da linha, para listas longas).

`value` e `selected` andam em par pelo mesmo motivo do `tabbar`: o template não lê a chave cujo *nome* está numa prop.

### `accordion` / `accordionitem` · `toolbox` / `toolboxitem`
Os dois modos do mesmo widget: o accordion guarda um **conjunto** de seções abertas, o tool box guarda **uma**.

```gv
accordion {
  accordionitem(title = Rede, value = abertas, open = @abertas, id = rede) {
    input(::value = @host)
  }
  accordionitem("…", title = Disco, value = abertas, open = @abertas, id = disco)
}
toolbox {
  toolboxitem("…", title = Medidas, value = secao, open = @secao, id = medidas)
}
```

Props do item: `title`, `sub` (segunda linha, opcional), `value` (**nome** da chave), `open` (valor atual), `id` (esta seção), `padding`, `spacing`.

- **Uma tag por seção**, e não uma coleção, porque o **conteúdo** de cada uma é diferente — e nomes de slot são fixos no template do componente. É a mesma forma do `QToolBox::addItem(widget, "Título")`.
- No `toolboxitem`, clicar na seção já aberta a **fecha** (a chave vira vazia).
- A moldura de fora (`accordion`/`toolbox`) é só uma `column`: o item funciona sozinho.

### `buttonbox`
`QDialogButtonBox`: a fileira de botões de um formulário, com **papéis** e a ordem decidida pela plataforma.

```gv
buttonbox(accept = Salvar, on_accept = salvar(), reject = Cancelar, on_reject = cancelar(), destructive = Excluir, on_destructive = excluir()) {
  button(text = Ajuda, on_click = ajuda(), padding = "8 16")
}
```

| papel | quando | aparência |
| --- | --- | --- |
| `accept` | OK, Salvar, Sim | destaque |
| `reject` | Cancelar, Não, Fechar | discreto |
| `destructive` | Excluir, Descartar | perigo, e **longe** dos outros |

- **A ordem é da plataforma**: GNOME/macOS põem o afirmativo por último, Windows primeiro. O widget escolhe em Rust, por alvo de compilação; `order="gnome"`/`"windows"` força.
- **Um botão sem rótulo não aparece** — uma caixa só com `accept` é um botão só.
- O `slot` e o destrutivo ficam à **esquerda**, separados das ações por um `space`.

### `tabbar`
A fileira de abas — o `QTabBar`. Só a **barra**; para a barra **mais a página**, ver o `tabs` logo abaixo.

```gv
tabbar(::value = @aba, active = @aba, ::items = @abas)
if @aba == "geral" { … }
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — (**obrigatória**) | **nome** da chave com o array de `{id, label}` |
| `value` | — (**obrigatória**) | **nome** da chave que recebe o `id` clicado |
| `active` | — | o **valor atual** dessa chave, para o destaque. Sem ele a barra aparece inteira apagada |
| `padding` / `spacing` / `size` | `7 14` / `2` / `13` | área de clique, vão entre abas, corpo do rótulo |

- `value` e `active` andam em par porque quem decide o destaque aqui é o **template**, que não consegue ler o valor da chave cujo nome está numa prop.

### `tabs`
O `QTabWidget` inteiro: a barra **mais** a página. `addTab(widget, "Geral")` do Qt é um `template(slot = geral)`.

```gv
tabs(::value = @aba, active = @aba, ::items = @abas) {
  template("… a página Geral …", slot = geral)
  template("… a página Rede …", slot = rede)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — (**obrigatória**) | **nome** da chave com o array de `{id, label}` |
| `value` | — (**obrigatória**) | **nome** da chave que recebe o `id` clicado |
| `active` | — | o valor atual dessa chave. Aqui ele paga dobrado: além do destaque, é ele que **escolhe a página** (`slot(name = @active)`) |
| `spacing` / `padding` | `14` / `0` | vão entre a barra e a página, espaço interno da página |
| `page_class` / `page_spacing` | — / `12` | a coluna da página |

As props de aparência da barra passam direto: `tab_class`, `tab_active_class`, `label_class`, `tab_padding`, `size`.

- **O que faltava não era estado por instância**, como o catálogo dizia desde a 0.65: era **interpolar o nome de um slot**, uma linha no `eval`.
- **O preço, que não é escondido**: o conteúdo de **todas** as abas é avaliado (a partição de slot acontece uma vez, na fronteira do componente); só a ativa é **renderizada**. Para uma aba cara de avaliar, a `tabbar` sozinha com `senão` continua correta.
- Uma aba sem página escrita cai no conteúdo de reserva do slot — vazio, que é melhor do que mostrar a página anterior.

### `drawer`
A gaveta lateral: um painel que **desliza** para dentro e para fora, **empurrando** o conteúdo ao lado.

```gv
row(width = fill, height = fill) {
  drawer("…", ::value = @menu, open = @menu, size = 260)
  column("… o conteúdo da tela …", width = fill)
}
button(text = "☰", on_click = drawer(":toggle:menu"))
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — (**obrigatória**) | **nome** da chave com o aberto/fechado |
| `open` | — | o valor atual dessa chave |
| `size` | `240` | largura da gaveta aberta |
| `duration` | `180` | duração do deslize em ms; `0` desliga |
| `padding` / `spacing` | `12` / `8` | espaço interno, vão entre os filhos |
| `panel_class` | — | classe no painel de dentro |

- **Empurra, não cobre.** Uma gaveta que cobre a tela é um `popover` colado na borda, e o motor já tem um. A `row` que segura a gaveta e o conteúdo é do **app** — sem ela, a gaveta abre empurrando para baixo.
- **Não há prop `side`**: a gaveta fica do lado em que o markup a escreveu na `row`.
- **O widget não desenha o gatilho.** Quem abre escreve `on_click="drawer::toggle:<chave>"` — de qualquer lugar da tela, porque o nome da chave viaja na ação.

---

---

## O diálogo com corpo (Onda 8)

### `dialog(name = "…")` — o QDialog

Uma **declaração** do `resources`, ao lado do `component(name = "…")`: nada
desenha onde a tag está escrita. O corpo dela vira um template comum sob o mesmo
nome, e o que a faz aparecer é a ação `dialog:<nome>`.

```gv
resources {
  dialog(name = editar, title = "Editar serviço") {
    column(spacing = 10, width = fill) {
      textinput(:value = "__dialog.nome", placeholder = api-gateway, width = fill)
      spinbox(:value = "__dialog.replicas", min = 1, max = 32)
    }
    actions {
      button("Cancelar")
      button("Salvar", on_click = salvar())
    }
  }
}
button(text = Editar, on_click = "dialog:editar")
```

| prop | default | o que faz |
| --- | --- | --- |
| `name` | — (**obrigatória**) | como o diálogo é aberto (`dialog:<name>`) |
| `title` | — | título do cartão; vazio esconde o cabeçalho |
| `message` | — | texto acima do corpo; vazio some (não vira linha em branco) |
| `icon` | — | `information`, `warning`, `error`, `question` |
| `buttons` | um `Fechar` | lista `Rótulo:ação:papel` separada por `\|` (forma antiga; prefira o bloco `actions { button("…", on_click = …, role = …) }`, cujos botões quebram linha) |
| `dismissible` | `true` | clicar fora fecha |

Largura do cartão: 380 px sem corpo, 480 com corpo, e ele **alarga até 600 px**
para os botões caberem numa linha (0.167; a largura do rótulo é estimada no pior
caso). A quebra de linha dos botões fica como último recurso. Vale também para
o `confirm{}`/`alert{}` do Luau.

- **`buttons`**: o rótulo sai do **primeiro** `:`, o papel (quando é palavra-chave
  conhecida) do **último**, e o meio é a ação inteira — `:` inclusive, então
  `Voltar:dialog:editar:neutral` encadeia para `dialog:editar`. Ação vazia
  (`Cancelar::`, `Cancelar:` ou `Cancelar`) = o botão **só fecha**, sem despachar
  nada. Papel ausente = `accept` se há ação, `neutral` se não há — a lista de
  papéis está na tabela abaixo.
- Um botão pode abrir **outro** diálogo (`buttons="Voltar:dialog:outro:neutral"`),
  como qualquer `on_click="dialog:outro"`. No editor, Ctrl+clique na ação dentro
  do `buttons=` (ou num `on_click="dialog:…"`) leva ao `dialog` ou à função.

#### Papéis do botão

O papel muda só o **estilo** do botão, nunca o comportamento — é a ação vazia
(`Cancelar::`), não o papel, que faz um botão simplesmente fechar.

| papel | apelidos | estilo |
| --- | --- | --- |
| `accept` | — | ação principal/afirmativa (OK, Salvar) — cor primária, em destaque |
| `neutral` | `cancel` | ação neutra ou de cancelamento (Cancelar, Fechar) — tom discreto |
| `destructive` | `danger` | ação destrutiva (Descartar, Apagar) — tom de perigo |

No editor, Ctrl+clique no papel dentro do `buttons=` leva a esta tabela.

#### Chaves de rascunho `__dialog.*`

O corpo de um `dialog` é avaliado no contexto do **app** — ele não tem
contexto próprio — então cada campo guarda a resposta numa chave com o
prefixo `__dialog.` (`dialogs::DIALOG_KEY_PREFIX`), e o motor **apaga todas**
quando o diálogo fecha; sem isso, a segunda abertura viria preenchida com a
resposta da primeira.

```gv
textinput(:value = "__dialog.nome", on_change = "__dialog.nome", placeholder = ana)
```

`on_change="__dialog.nome"` **não é o nome de uma função** — é a MESMA chave
do `value`, escrita de novo. O widget grava o valor digitado direto nessa
chave; é o par repetido que faz o campo ler e escrever a mesma coisa, sem
handler nenhum no `script`. Tentar achar uma função Lua ou Rust chamada
`__dialog.nome` sempre falha, porque não existe uma — não é um bug do campo
ficar sem handler.

No editor, Ctrl+clique numa chave `__dialog.*` (em `value=`/`checked=`, ou num
`on_change=`/`on_toggle=` que a repete) tenta achar onde ela é escrita
explicitamente (um `ctx.set("__dialog.nome", …)` semeando um valor inicial,
por exemplo); um campo só populado pelo próprio widget, como o exemplo acima,
não tem onde ir, e o Ctrl+clique volta para esta seção.

### `stackview` — o QStackedWidget

`tabs` sem a barra: a página é escolhida por **nome**.

```gv
stackview(active = @painel) {
  template("…", slot = resumo)
  template("…", slot = detalhe)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `active` | — | o valor que escolhe a página (o `slot` dela) |
| `width` / `padding` / `spacing` | `fill` / `0` / `12` | do container da página |

Ele **não grava nada** — não há nele em que clicar. Quem troca de página é quem
escreve a chave.

### `wizard` — o QWizard

Páginas, cabeçalho de passo e a fileira de botões.

```gv
wizard(::value = @passo, active = @passo, steps = "plano,dominio,revisao", titles = "Plano,Domínio,Revisão", valid = @passo_valido, on_finish = criar()) {
  template("…", slot = plano)
  template("…", slot = dominio)
  template("…", slot = revisao)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — (**obrigatória**) | **nome** da chave com o passo atual |
| `active` | — | o valor atual dessa chave |
| `steps` | — (**obrigatória**) | ids dos passos, por vírgula — casam com os `slot=` |
| `titles` | os ids | rótulos do cabeçalho, na mesma ordem |
| `valid` | sempre válido | enquanto falso, `Avançar`/`Finalizar` fica inerte |
| `on_finish` | — | ação do botão do último passo |
| `on_cancel` | — | ação do Cancelar; sem ela, não há Cancelar |
| `back_label` / `next_label` / `finish_label` / `cancel_label` | `Avançar` / `Finalizar` | rótulos |
| `header` | `true` | mostra o "Passo 2 de 3 — Domínio" |

- **`Voltar` fica inerte no primeiro passo, não some** — sumir faria a fileira
  dançar e o `Avançar` mudar de lugar debaixo do cursor.
- **Avançar no último satura**: dar a volta pareceria ter perdido o preenchido.
- A chave do passo **não precisa ser semeada**: vazia = passo zero.

### `wizardnav` — a navegação sozinha

O cabeçalho de passo e a fileira de botões do `wizard`, sem as páginas. Use-a
direto quando quiser um layout próprio para as páginas (numa `row` ao lado de
uma barra lateral, por exemplo) e só aproveitar a aritmética.

```gv
column(width = fill) {
  stackview(active = @passo) {
    template("…", slot = plano)
    template("…", slot = revisao)
  }
  wizardnav(::value = @passo, active = @passo, steps = "plano,revisao", titles = "Plano,Revisão", on_finish = criar(), header = false)
}
```

Aceita as mesmas props do `wizard` (`value`, `steps`, `titles`, `valid`,
`on_finish`, `on_cancel`, os quatro rótulos e `header`), porque é ela quem as
implementa — o `wizard` só as repassa.

**Por que existe como tag separada:** um `wizard` hospeda páginas, e página é
`slot` — mecanismo de componente, que uma primitiva não tem. Mas achar o passo
atual dentro de `steps` é uma **conta**, e um template não calcula. Então o
composto é builtin e a aritmética é primitiva. É a mesma divisão de
`tabs`/`tabbar`.

### Os corpos internos de diálogo (`__InputDialog`, `__ProgressDialog`, `__ColorDialog`)

Não são tags: começam com `__` porque são peças internas, montadas pelo motor
como corpo de um `prompt{}`, `progress{}` ou `pick_color{}` da camada Luau. Não
há uso de tag onde pendurar props, então eles se configuram por **chaves de
contexto** com o prefixo `__dialog.` — e o motor apaga todas quando o diálogo
fecha.

Para um modal seu, escreva um `dialog(name = "…")` (ver a seção acima).

### `colorwheel` — a roda de cor

Anel de matiz mais o quadrado saturação × valor. Escreve `#rrggbb` na chave.

```gv
colorwheel(::value = @cor, size = 230)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — (**obrigatória**) | **nome** da chave com a cor, em `#rrggbb` |
| `size` | `220` | lado do quadrado que contém a roda |
| `on_change` | — | vazio = a roda grava a chave sozinha |
| — | `false` | mostra sem responder ao gesto |


## O ponteiro preso (Onda 9)

Nove tags e um mecanismo: o ponteiro apertado ao longo do tempo, escrevendo num
valor que o app nomeia. O que sobra do arrasto — *estou arrastando? desde onde?*
— é do motor, e é global: só se arrasta uma coisa por vez numa tela.

### `splitter` (`panegrid`)
Painéis com uma alça arrastável entre cada par (`QSplitter`). É a **mesma alça**
do `tableheader`, aplicada a um container em vez de a um cabeçalho: mesma
chave de trilhas, mesmo formato do `columns` do `grid`.

```gv
splitter(::sizes = @painel) {
  column("…", class = lateral)
  column("…", class = conteudo)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `sizes` | — | **nome** da chave com as trilhas (`"260 fill"`). Vazia = repartem igual e nada arrasta |
| `direction` / `vertical` | `h` | `v` empilha, e a alça anda em `y` |
| `handle` | `6` | espessura da alça em pixels |
| `min` | `60` | piso de um painel. Abaixo dele o painel some **junto com a alça** |

Os painéis são os **filhos**. Arrastar converte a trilha tocada em fixa — é o
que a pessoa acabou de pedir ao arrastá-la. Dois `splitter` na mesma tela
nomeiam duas chaves e não se veem.

### `swipeview`
Páginas trocadas arrastando (`QML SwipeView`). É `stackview` escolhendo por
**posição** em vez de nome de slot, porque é a posição que um arrasto move.

```gv
swipeview(::value = @pagina, threshold = 140) {
  column("… página 0 …")
  column("… página 1 …")
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave com o índice, base **0** (o `current_index` do QML) |
| `threshold` | `120` | pixels de arrasto para virar uma página |
| `on_change` | — | vazio = grava a chave sozinho; preenchido = delega |

O conteúdo segue o dedo: puxar para a esquerda anda para **trás**. Satura nas
pontas. Só a página ativa renderiza.

### `rangeslider`
A faixa com dois cursores. **Duas** chaves nomeadas — a mesma forma do
`daterangepicker(range)`.

```gv
rangeslider(::start = @preco_min, ::end = @preco_max, min = 0, max = 1000, step = 10, size = 300)
```

| prop | default | o que faz |
| --- | --- | --- |
| `start` / `end` | — | os **nomes** das duas chaves |
| `min` / `max` | `0` / `100` | a faixa |
| `step` | `1` | `0` = contínuo |
| `size` | `240` | **comprimento da barra** (não largura de caixa: fica inline, não no `.gss`) |
| `color` | tema | vazio = a primária |
| — | `false` | desenha e não aceita gesto |
| `on_change` | — | vazio = grava as duas chaves sozinho |
| `on_release` | — | ao soltar, com a faixa inteira (`"120,780"`) por valor |

As pontas não se cruzam: empurrar o início além do fim encosta e para. Com as
duas juntas o clique pega o **fim** — senão a faixa de largura zero, que é o
estado inicial de um filtro, travaria.

### `tumbler`
A roleta de valores (`QML Tumbler`) — o `dial` desenrolado numa linha. Arrasta
na vertical ou rola a roda.

```gv
tumbler(::value = @mes, items = meses, visible = 5, size = 150)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave, que guarda o **texto** escolhido (não o índice) |
| `items` | — | a coleção: nome de chave, JSON, ou lista com vírgula |
| `visible` | `3` | itens visíveis; um número par vira ímpar (senão não há item do meio) |
| `row` | `34` | altura de um item em pixels |
| `size` | `120` | largura da roleta |
| `on_change` | — | vazio = grava a chave sozinho |

Ela **vira dentro de si** (o `wrapping` do `QAbstractSpinBox`): de dezembro para
janeiro sem parar na ponta. Guardar o texto, e não o índice, é o que faz
reordenar a coleção não mover a escolha de lugar.

### `delaybutton`
O botão que só dispara depois de segurado — a metade do arrasto em que **o que
anda é o tempo, não o pixel**.

```gv
delaybutton(text = Apagar, on_press = apagar_tudo(), delay = 1400, size = 96)
```

| prop | default | o que faz |
| --- | --- | --- |
| `text` | — | rótulo no miolo do anel |
| `on_press` | — | a ação, disparada **só** quando o anel fecha |
| `delay` | `1200` | milissegundos a segurar |
| `size` | `84` | diâmetro em pixels |
| `color` | tema | vazio = a de perigo (`danger`) |

Soltar antes do fim **desiste**, sem disparar nada: é um botão para a ação que
não se quer por engano. O relógio é de parede, então a fração anda igual num app
que está engasgando e num que não está.

### `rubberband`
O retângulo de seleção arrastado sobre uma área (`QRubberBand`).

```gv
rubberband(items = caixas, ::selection = @marcados, on_select = lacou(), height = 200)
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | os alvos: `[{"id","x","y","w","h"}]`, por chave ou JSON. Vazio = só publica a geometria |
| `selection` | — | **nome** da chave que recebe o conjunto dos `id` tocados |
| `on_select` | — | ao soltar, com `"x,y,w,h"` por valor |
| `color` | tema | vazio = a primária |

O conjunto sai separado por **vírgula**, que é a grafia que o `contains` do
condicional lê e a mesma do `listview(mode = multi)` — o que o laço escreveu já
se consulta sem conversão:

```gv
template("…", if = "api" in @marcados)
```

Ele **desenha os alvos** que conhece, e não só a faixa. O `QRubberBand` não faz
isso (lá a faixa é um widget solto sobre uma view) — aqui, na Onda 9, não havia
"por baixo": o motor ainda não tinha `stack` no markup (chegou só na Onda 11),
e a geometria ele já tinha desde sempre.

### `surface`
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

### `pageindicator`
Os pontinhos de página (`QML PageIndicator`). É **a mesma primitiva** do
`pagination` com `dots` — uma tag a menos no motor, como `sparkline` é
`linechart` sem moldura.

```gv
swipeview("…", ::value = @pagina)
pageindicator(value = pagina, total = 3)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave; aqui ela conta do **zero**, para casar com o `swipeview` |
| `total` | — | quantas páginas (texto, para poder interpolar) |
| `on_change` | — | vazio = grava a chave sozinho |

A diferença de base é a única de comportamento: o `pagination` numera páginas
para gente ler (a primeira é a 1), este marca um `currentIndex`.

### `shortcut` (`action`)
Um atalho global de teclado (`QShortcut`/`QAction`). **Não desenha nada** e não
ocupa lugar — mas vai no **layout**, não no `resources`: quem o encontra é o
coletor que varre a árvore avaliada, e o `resources` não é árvore.

```gv
column(class = tela) {
  shortcut(key = ctrl+s, on_press = salvar())
  shortcut(key = ctrl+shift+p, on_press = buscar())
  …
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `key` | — | a combinação: `"ctrl+s"`, `"ctrl+shift+p"`, `"f5"`, `"escape"`. A ordem dos modificadores não importa |
| `on_press` | — | a ação despachada, como a de um `button` |

É o que faz o atalho pertencer à **tela**: a que sai de cena leva os dela junto,
sem ninguém desregistrar nada.

Um atalho **sem modificador** não rouba a tecla de um campo focado — digitar `s`
num `textinput` não dispara `shortcut(key = s)`. Um **com** modificador
atravessa, porque nenhum campo de texto consome `Ctrl+S`.

### `otpinput`
O código de uso único em caixinhas (SMS, e-mail, autenticador). Um widget, um
valor: digitar acrescenta, Backspace apaga o último, Ctrl+V cola o código
inteiro.

```gv
otpinput(::value = @codigo, length = 6, on_complete = verificar())
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome da chave** do código |
| `length` | `6` | quantas caixas (1 a 12) |
| `mode` | `digits` | `alnum`: letras e dígitos, letra em maiúscula |
| `secure` | `false` | desenha `•` |
| `size` | `44` | largura de cada caixa |
| `spacing` | `8` | entre as caixas |
| `on_change` | — | vazio = grava a chave sozinho |
| `on_complete` | — | recebe o código inteiro quando a última caixa enche |

Entra na ordem de Tab; Esc ou clicar fora tira o foco.

### `shortcutinput` (`keysequenceedit`)
O campo que captura uma combinação (`QKeySequenceEdit`).

```gv
shortcutinput(::value = @atalho_salvar)
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave que recebe a combinação (`"ctrl+shift+s"`) |
| `placeholder` | `Clique e tecle` | texto com a chave vazia |
| `on_change` | — | vazio = grava a chave sozinho |

Clique para armar e tecle. **Esc** desiste, **Backspace** limpa, e clicar no
campo já armado o desarma. Com ele armado a tecla é **dado**, inclusive uma que
casaria com um `shortcut` da tela — é o que deixa gravar `Ctrl+S` ali sem
salvar o arquivo no caminho.

É um botão, e não um `textinput`: um campo de texto de verdade consumiria as
teclas antes de o listener global as ver.

### `sizegrip`
O canto que redimensiona a janela (`QSizeGrip`), para apps que desenham a
própria titlebar (`decorations="false"`). Builtin.

```gv
row(class = rodape) {
  text("Pronto", class = status)
  space
  sizegrip
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `corner` | `se` | de qual canto puxa (`sw`, `ne`, `nw`, …) |
| `size` | `14` | lado do quadrado em pixels |

Com a decoração do SO ligada a borda da janela já redimensiona e ele é
decorativo — ele existe para quando essa borda não existe.

## O que fica por cima (Onda 11)

`stack` empilha filhos no mesmo espaço — o primeiro embaixo — e dois
atributos **num filho dele** decidem a posição: `anchor` (um dos nove cantos,
sem coordenada) ou `x`/`y` (pixels livres). Os dois só têm efeito dentro de um
`stack`; fora dele, são ignorados.

### `stack`
```gv
stack(width = 300, height = 160) {
  container(width = fill, height = fill)
  // camada 0
  text("novo", anchor = top-right)
  // canto, sem pixel
  text("14,10", x = 20, y = 20)
  // posição livre
}
```

| atributo (no `stack`) | default | o que faz |
| --- | --- | --- |
| `width` / `height` | `shrink` | como `container`: sem eles, mede pela camada 0 |

| atributo (num FILHO do `stack`) | o que faz |
| --- | --- |
| `anchor` | `top_left` / `top` / `top_right` / `left` / `center` / `right` / `bottom_left` / `bottom` / `bottom_right` — gruda o filho nesse canto, `container` `Fill` alinhado |
| `x` / `y` | posição livre em pixels (`pin`); vence `anchor` se os dois aparecerem |

Sem `x`/`y` nem `anchor`, um filho ocupa a camada inteira — é o caso comum
para o fundo (a camada 0).

### `mdiarea` / `mdisubwindow`
Janelas internas (`QMdiArea`). Cada `mdisubwindow` nomeia QUATRO chaves —
posição e tamanho — e se arrasta (barra de título) ou redimensiona (canto)
escrevendo nelas.

```gv
mdiarea {
  mdisubwindow(title = Editor, x_var = ed_x, y_var = ed_y, w_var = ed_w, h_var = ed_h) {
    textarea(::value = @doc)
  }
}
```

| prop (`mdisubwindow`) | default | o que faz |
| --- | --- | --- |
| `title` | vazio | texto da barra |
| `x_var` / `y_var` | — | **nome** das chaves de posição, em pixels |
| `w_var` / `h_var` | — | **nome** das chaves de tamanho |
| `default_w` / `default_h` | `220` | tamanho quando a chave ainda não tem valor |

Use a forma **longa** (`x_var`/`y_var`/`w_var`/`h_var`) e não a curta (`x`/`y`/
`w`/`h`, que também funciona no motor): as duas nomeiam uma chave aqui, mas a
curta tem o MESMO nome do `x`/`y` de pixel livre do `stack` acima — mesmo
atributo, dois significados, dependendo da tag em que está. O Ctrl+clique
desta extensão só reconhece a forma longa como referência de chave.

Sem seed nenhum, uma janela nasce num cascade (20px + 24px por janela) — não
empilhada exatamente sobre a anterior. Sem reordenação por clique: a pilha
(z-order) é a ordem do markup.

### `notificationdot`
Um pontinho sobre um ícone (`slot`), ancorado a um canto por dentro —
`stack` + `anchor="top-right"` já embrulhados.

```gv
notificationdot(show = @tem_alerta) {
  svg(source = "sino.svg", size = 24)
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `show` | `true` | `false`/vazio esconde o pontinho, sem remover o ícone |
| `color` | `#F38BA8` | cor do pontinho |
| `size` | `10` | diâmetro em px |
| `anchor` | `top_right` | qual canto |

### `splashscreen`
Cobre o `slot` principal com um `slot(name = splash)` enquanto `show` for
verdadeiro — some, sem animação, quando vira falso.

```gv
splashscreen(show = @carregando) {
  ColumnConteudoReal
  template(slot = splash) {
    text("Carregando…")
  }
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `show` | `true` | mostra o painel de cima |
| `width` / `height` | `fill` / `fill` | tamanho do `stack` raiz. Dê um `height` fixo para um preview contido (não é box style — é o que evita a armadilha do `Length::Fill` de um lado ou do outro, ver o doc do widget) |
| `background` | `.splash-panel` | fundo do painel |

### `qrcode`
O `qr_code` nativo do `iced`.

```gv
qrcode(content = @url, width = 120, height = 120)
```

| prop | default | o que faz |
| --- | --- | --- |
| `content` | vazio | o texto codificado. Vazio = não desenha nada |
| `color` | tema | cor dos módulos escuros |
| `width` / `height` | `cell_size` do iced (4px/módulo) | o **lado renderizado** (o QR é sempre quadrado — o primeiro que vier um número decide). Não é a caixa ao redor, é o próprio tamanho — a mesma convenção do `svg`/`image`, então fica inline, não no `.gss` |

Sem `value` como apelido de `content`, de propósito: em todo widget bindado
deste motor `value` é o NOME de uma chave (sem `{}`); aqui seria um texto
literal — os dois com o mesmo nome e sentido oposto confundiria os dois lados.

### `chip`
`badge` com um "×" que remove.

```gv
chip(label = produção, on_remove = remover_tag("producao"))
```

| prop | default | o que faz |
| --- | --- | --- |
| `label` | vazio | o texto |
| `on_remove` | — | ação ao clicar no "×". Ausente = "×" não desenha |

### `skeleton`
Placeholder de carregamento — um retângulo do tamanho declarado.

```gv
skeleton(width = 200, height = 16)
```

| prop | default | o que faz |
| --- | --- | --- |
| `width` / `height` | `fill` / `16` | dimensões |
| `radius` | `4` | `border_radius` |

### `commandlink`
Botão de duas linhas — título forte, descrição apagada — com uma seta.

```gv
commandlink(title = "Instalação típica", description = Recomendado, on_click = ir())
```

| prop | default | o que faz |
| --- | --- | --- |
| `title` | vazio | linha forte |
| `description` | ausente | linha apagada; ausente = só o título |
| `on_click` | — | ação ao soltar |

### `roundbutton`
Um `button` com `border_radius` total — um círculo.

```gv
roundbutton(text = +, color = #89B4FA, on_click = novo(), size = 48)
```

| prop | default | o que faz |
| --- | --- | --- |
| `text` | vazio | o glifo/ícone |
| `color` | `#45475A` | fundo do círculo |
| `size` | `40` | diâmetro em px |

## A fonte que o motor sabe nomear (Onda 10)

O motor conhece de fábrica só `mono` e `bold`. Um app registra suas famílias no
lado Rust — `GlacierDaemon::font_named("Inter", bytes)` — e a partir daí
`font="Inter"` no `.gv` (e `font_family: Inter` no `.gss`) as resolvem. Um nome
que ninguém registrou cai na fonte padrão, **em silêncio**. Com a feature de
Cargo `system-fonts`, as famílias do SO também entram na lista.

- **`font="…"` em `text` / `span` / `texteditor` / `select` / `combo`**
  — o `texteditor(font = "JetBrains Mono")` é o `QPlainTextEdit`: texto simples,
  fonte declarável.
- **Chave de contexto `__fonts`** — o motor a semeia com a lista de famílias
  registradas (array JSON de strings). `combo(items = __fonts)` a consome.

### `fontselect`
A lista de famílias, **cada uma desenhada nela mesma** — o `QFontComboBox`.

```gv
fontselect(::value = @fonte, selected = @fonte, preview = "Sphinx of black quartz")
```

| prop | default | o que faz |
| --- | --- | --- |
| `value` | — | **nome** da chave que recebe a família clicada |
| `selected` | — | valor atual dessa chave, para o destaque |
| `items` | `__fonts` | chave com o array de nomes |
| `preview` | ausente | texto de amostra abaixo da lista, na fonte selecionada |
| `height` / `width` | `220` / `fill` | área rolável |

O diálogo equivalente é o Luau `pick_font{}` — corpo em markup, devolve a
família.

## O painel acoplável (Onda 12)

### `dock` (`dockwidget`)
`QDockWidget`: um painel + um centro, e uma chave que diz onde o painel está.
**Dois filhos**: o painel (0) e o centro (1). N painéis = `dock` aninhados.

```gv
dock(::mode = @lado, edge = left, ::size = @tam, ::float_x = @px, ::float_y = @py, title = Explorador, on_change = salvar_layout()) {
  tree(items = arvore, value = no, abertos = @abertos)
  // painel
  texteditor(::value = @doc)
  // centro
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `mode` | — | **nome** da chave com o estado: `left`/`right`/`top`/`bottom` (acoplado), `float`, `hidden`. Vazio = fixo em `edge` |
| `edge` | `left` | borda default quando a chave está vazia |
| `size` | vazio | **nome** da chave da trilha do `splitter` quando acoplado (`"240 fill"`). Vazio = repartem igual, sem alça |
| `float_x` / `float_y` | `__dock_<mode>_x`/`_y` | **nome** das chaves de posição flutuante |
| `title` | vazio | texto do cabeçalho |
| `on_change` | vazio | ação disparada **depois** de cada mudança (botão ou arrasto) — o gancho de persistência |
| `min` / `handle` | `120` / `6` | piso do painel acoplado; espessura da alça |
| `float_w` / `float_h` | `280` / `220` | tamanho do painel flutuante |

O cabeçalho traz `❒`/`▣` (flutua / reacopla, guardando o modo em
`<mode>__prev`), `✕` (esconde) e é **arrastável**: puxar para uma borda
reancora **na soltura** (um movimento pequeno é clique e não muda nada). Um
painel `hidden` deixa uma aba `▸` na borda que o traz de volta ao último modo.

## O desenho que o `.gv` escreve (Onda 13)

### `canvas`
Uma superfície de desenho declarativa. **Filhos são formas**, desenhadas na
ordem do markup (a de cima primeiro). Sem `width`/`height`, é `300`×`200`.

```gv
canvas(class = tela-desenho) {
  rect(x = 10, y = 10, w = 150, h = 70, rx = 8, class = solido)
  circle(cx = 220, cy = 45, r = 30, class = contorno)
  line(x1 = 10, y1 = 110, x2 = 270, y2 = 110, class = regua)
  polyline(points = "20,180 60,150 100,190", class = contorno)
  polygon(points = "220,150 270,150 245,195", class = solido)
  arc(cx = 80, cy = 255, r = 34, start = 150, sweep = 240, class = solido)
  path(d = "M140 290 Q 180 210 220 290 T 300 290", class = contorno)
  text("rótulo", x = 16, y = 315, class = rotulo)
}
```

| forma | atributos de geometria |
| --- | --- |
| `<path>` | `d` — subconjunto SVG: `M L H V Z` + `C` `Q` (maiúsculo absoluto, minúsculo relativo). **Sem `A`** — use `arc` |
| `arc` | `cx` `cy` `r` `start` `sweep` — graus, `start=0` à direita, `sweep` horário. Com `fill`, é um setor; só com traço, a curva aberta |
| `circle` | `cx` `cy` `r` |
| `rect` | `x` `y` `w` `h` (`rx` para cantos) |
| `line` | `x1` `y1` `x2` `y2` |
| `polyline` / `polygon` | `points="x,y x,y …"` — a segunda fecha |
| `text` | `x` `y` + o texto como filho. Continua um `text` normal (interpola, `size` da classe) |

- **Geometria é dado** — `cx="{x}"`, `d="{traçado}"`, `points="{serie}"` —, então **inline no `.gv`**.
- **Traço e preenchimento são estilo** — `fill` / `stroke` / `stroke_width` —, então vêm de uma **classe `.gss`** (são apelidos de `background` / `border_color` / `border_width`; `.forma { fill: var(--realce); stroke: var(--linha) }`).
- **Sem `on_click`/hover numa forma** e sem animação — um alvo de clique dentro de um canvas é geometria que o `.gv` não descreve.

### `tooltip_delay="…"` — o atraso do balão
Atributo universal, junto do `tooltip=`: quanto o ponteiro fica parado antes de
o balão aparecer. `"600ms"`, `"1.5s"` ou um número puro em milissegundos;
interpola (`tooltip_delay = "{atraso}"`). Sem ele, o balão é imediato.

```gv
button("?", tooltip = "Abre a ajuda", tooltip_delay = "800ms")
```

### `whats_this="…"` — o `QWhatsThis`
Um **atributo universal** (como `tooltip=`), num nó qualquer. A ação
`whatsthis:on` / `off` / `toggle` liga a chave do motor `__whatsthis`; com o
modo ligado, pairar sobre um nó com `whats_this=` mostra essa ajuda **no lugar**
do `tooltip=`.

```gv
button(text = "?", on_click = "whatsthis:toggle")
slider(::value = @v, whats_this = "Arrasta para ajustar o volume.")
```

## A fase gpui-kit (0.161–0.166)

Widgets que a comparação com o [gpui-kit](https://gpui-kit.com) mostrou que
faltavam: `alert`, `kbd`, `descriptionlist`, `command` (0.161), `field`
(0.162), `dropdownbutton`, `inputgroup` (0.163) — todos builtins, sem estado
— e a primitiva `otpinput` (0.164, documentada junto das outras primitivas).
Vieram com eles a condição `matches=` (ver `if`), o `tooltip_delay=`, o
`border_radius` por canto (ver `container`), o `textinput(readonly)` e o
`disabled = @chave` no `menu`/`menuitem`.

### `alert`
O aviso que **fica** na tela (o `toast()` passa sozinho; o `dialog`
interrompe). Ícone, título, descrição, e o que se escreve dentro entra sob a
descrição (`slot`).

```gv
alert("Backup atrasado", variant = warning, description = "O último rodou há 3 dias.")
alert("{aviso}", variant = @aviso_tipo, on_close = fechar_aviso(), if = @aviso) {
  button("Ver logs", on_click = ver_logs())
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `title` | vazio | o título; é o texto sem nome (`alert("…")`) |
| `description` | vazio | a linha de baixo |
| `variant` | `info` | `info`, `success`, `warning`, `error` (as do `toast()`) |
| `icon` | da variante | troca o glifo (`ℹ`/`✓`/`⚠`/`✕`); `none` tira |
| `on_close` | — | ação **da tela** no "×". Ausente = sem "×" |
| `width` | `fill` | largura |
| `title_class` / `description_class` | — | classes dos dois textos |

Classes da lib: `.alert`, `.alert-<variante>`, `.alert-icon-<variante>`.

### `kbd`
A tecla desenhada — o atalho como uma tampinha. Fora de um `prose` é este
builtin; dentro, `kbd` segue sendo código inline.

```gv
row {
  text("Abrir a paleta:")
  kbd("Ctrl+K")
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `keys` | vazio | o texto da tecla; é o texto sem nome (`kbd("Esc")`) |
| `size` | `12` | corpo do texto |
| `text_class` | — | classe do texto de dentro |

Uma tampinha por combinação; para uma por tecla, escreva uma por tecla.

### `descriptionlist`
Pares rótulo → valor (a "ficha" de um item), com a coluna de rótulos de
largura fixa.

```gv
descriptionlist(::items = @ficha)
descriptionlist(::items = @ficha, layout = vertical)
```

```lua
ctx.ficha = json.encode(json.array({
    { label = "Imagem", value = "nginx:1.27" },
    { label = "Porta",  value = "8080" },
}))
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | **nome da chave** com o array de `{label, value}` |
| `layout` | `horizontal` | `vertical` põe o rótulo em cima do valor |
| `label_width` | `140` | largura da coluna de rótulos |
| `spacing` | `8` | espaço entre as linhas |
| `size` | `13` | corpo do texto |
| `width` | `fill` | largura |
| `row_class` / `label_class` / `value_class` | — | classes de dentro |

Valor ausente ou vazio aparece como `—`.

### `field`
A casca de um campo de formulário: rótulo, `*` de obrigatório, o controle (dentro),
a ajuda e o erro.

```gv
form(on_submit = salvar()) {
  field(label = Nome, required = true, error = @erro_nome) {
    input(form_control = nome, rules = required)
  }
  field(label = Porta, label_position = left, description = "1 a 65535") {
    spinbox(form_control = porta, ::value = @porta)
  }
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `label` | vazio | o rótulo |
| `required` | `false` | desenha o `*` (a regra fica no controle) |
| `description` | vazio | ajuda sob o controle |
| `error` | vazio | `@erro_<campo>`; com texto, aparece no lugar da ajuda |
| `label_position` | `top` | `left`: rótulo ao lado, em `label_width` |
| `label_width` | `140` | largura da coluna do rótulo com `label_position = left` |
| `spacing` | `6` | entre as partes |
| `width` | `fill` | largura |
| `label_class` / `description_class` / `error_class` | — | classes de dentro |

O erro do `form` vem em `erro_<form_control>` (o `error_prefix` padrão é `erro_`,
não `error_`) e é string: `error = @erro_nome` basta, sem `if`.

`template(slot = aside)` põe algo à direita do rótulo. Classes da lib:
`.field-label`, `.field-required`, `.field-description`, `.field-error`.

### `dropdownbutton`
O botão com menu. Com `on_click`, *split button* (ação principal + "▾"); sem,
o botão inteiro abre o menu.

```gv
dropdownbutton(label = Deploy, on_click = deploy(), ::items = @deploy_extras) {
  menuitem(label = Reverter, on_click = reverter())
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `label` | vazio | o texto |
| `on_click` | — | a ação principal; presente = split button |
| `items` | — | **nome da chave** com o JSON do `menu` |
| `variant` | `primary` | `flat` = transparente |
| `caret` | `▾` | a seta do botão-menu (sem `on_click`); no split button é sempre `▾` |
| `disabled` | `false` | desliga o botão inteiro (ação principal e seta); aceita `@chave`, como o `busy_*` de uma ação em curso |
| `tooltip` / `tooltip_delay` | — | o balão do botão, como em qualquer tag |
| `button_class` | — | classe do botão (as duas metades); com `color`/`gradient` pinta como um `button` do app (fundo, rótulo, `:hover`, `:disabled`, `padding`, `size`, `border_radius`). `class` no uso segue pintando a raiz |

```gv
dropdownbutton(label = Deploy, on_click = deploy(), button_class = "btn btn--primary", disabled = @busy_deploy) {
  menuitem(label = Reverter, on_click = reverter(), disabled = @busy_deploy)
}
```

`menuitem`/`menuseparator`/`menu` (submenu) dentro somam-se ao JSON; as ações
são da tela. Abre no ponto do clique (é o `menu` do motor por baixo). As duas
metades do split button se tocam, com um traço de 1 px entre elas.

### `inputgroup`
O campo com acessórios numa moldura só.

```gv
inputgroup(prefix = "https://", action = Copiar, on_action = "clipboard:dominio") {
  input(::value = @dominio, on_change = dominio())
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `prefix` / `suffix` | vazio | texto antes / depois; os slots de mesmo nome (para ícone) vencem |
| `action` / `on_action` | — | o botão colado no fim, com a altura do campo; ocupa o lugar do `suffix` |
| `width` | `fill` | largura |
| `addon_class` | — | classe dos textos |
| `action_class` | — | repinta o botão de `action`; um campo com `padding` vertical próprio pede o mesmo `padding` aqui, ou as alturas desencontram |

`prefix`/`suffix` são **rótulo, não valor**: ficam ao lado do campo, sempre
visíveis (não é placeholder), e não entram na chave — com `prefix = "R$"` e
`150` digitado, a chave guarda `"150"`. Precisa do valor completo (a URL
inteira)? Junte prefixo e chave no script.

Tira a borda do `textinput`/`maskedinput`/`comboedit` de dentro (uma classe sua
com `border_width` no campo vence isso). Sem anel de foco nem `:invalid` no
campo — mostre o erro com um `field`.

### `command`
A paleta de comandos: um campo que filtra uma lista de ações enquanto se
digita. O clique num item chama `on_select` **na tela** com o `id`.

```gv
shortcut(key = ctrl+k, on_press = abrir_paleta())
command(::items = @comandos, ::value = @busca, filter = @busca, on_select = executar(), if = @paleta)
```

```lua
ctx.comandos = json.encode(json.array({
    { id = "novo",  label = "Novo projeto", hint = "do zero", shortcut = "Ctrl+N" },
    { id = "tema",  label = "Alternar tema", keywords = "escuro claro" },
}))
function executar(id: string): () ctx.busca = "" end
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | **nome da chave** com `{id, label, hint?, shortcut?, keywords?}` |
| `value` | — | **nome da chave** do texto digitado (o widget grava sozinho) |
| `filter` | — | o **valor** dessa chave (`filter = @busca`); sem ele, não filtra |
| `on_select` | — | ação da tela; recebe o `id` |
| `placeholder` | `Digite um comando…` | dica do campo |
| `max_height` | `320` | altura da lista, que rola além dela |
| `width` | `fill` | largura |
| `input_class` / `item_class` / `label_class` / `hint_class` | — | classes de dentro |

O filtro casa cada palavra digitada, sem caixa, em `label`, `hint` ou
`keywords` (a condição `matches=`). `shortcut` sai num `kbd` à direita. Sem
setas nem Enter: a escolha é por clique ou Tab + Espaço; o campo nasce com
`autofocus`.

---

Componentes do **app** são qualquer tag desconhecida (ex.: `PerfilCard`),
resolvida pelo nome — declarada em outro `.gv`, por `import(from)`, ou por
`register_component("Nome", "caminho")` no Rust.
