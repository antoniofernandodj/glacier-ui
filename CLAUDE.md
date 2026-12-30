# CLAUDE.md

Instruções para quem trabalha neste repositório — pessoa ou agente.

O `docs/arquivados/PLANO_WIDGETS.md` (os planos concluídos moram em `docs/arquivados/`) é o planejamento de longo prazo; `BUILTINS.md` e
`PRIMITIVAS.md` dizem como escrever um widget; `DIALOGS.md`, `ANIMACOES.md` e
`TROUBLESHOOTING.md` cobrem os assuntos que o nome anuncia. Este arquivo é só a
convenção de escrita, e ela vale para **todo `.gv` e todo `.gss`** do
repositório — os que já existem e os que vierem.

## A convenção de markup (`.gv`)

### 1. Tags do motor em minúsculas; componentes do app com o nome registrado

```gv
// não
column(spacing = 10) {
  textinput(on_change = salvar(), min_size = [200, 100])
}
// sim
column {
  textinput(on_change = salvar(), min_size = [200, 100])
}
```

Vale para **primitivas e builtins**: o motor só conhece a grafia em minúsculas
(`textinput`, `min_size`); qualquer outra é `UnknownComponent` ou um atributo
ignorado com aviso.

**A exceção é obrigatória, não estilística:** a tag de um componente do app é
resolvida pelo **nome com que ele foi registrado**, e a busca é sensível a
caixa. `MeuCartao` funciona; `meucartao` é `UnknownComponent`.

Isso dá à convenção uma propriedade que vale de graça: numa tela, **`CamelCase`
significa "componente deste app"** e minúscula significa "widget do motor". Dá
para saber o que é seu só de olhar.

```gv
column(class = lista) {  // motor
  CartaoServico(nome = api)  // do app
}
```

### 2. O texto de um `text` é o primeiro argumento, não o atributo `content`

```gv
// não
text(content = "Serviços ativos")
// sim
text("Serviços ativos")
```

Interpolação continua valendo (`text("Olá, {usuario}")`). O
atributo `content` segue funcionando e não vai sumir; só não é a forma que se
escreve aqui.

### 3. Estilo mora no `.gss`, markup é estrutura

Cor, tamanho, espaçamento, padding e largura de caixa saem do `.gv`. No lugar
deles, uma **classe com nome de papel**:

```gv
// não
text("Último salvamento", size = 12, color = #7F849C)
// sim
text("Último salvamento", class = rotulo)
```

```gss
.rotulo { size: 12; color: var(--fraco); }
```

**Três coisas continuam inline, porque não são estilo:**

- **valor dirigido por dado** — `background = @cor` é o dado sendo mostrado, não
  decoração;
- **medida com significado de widget** — o `size` de um `colorwheel` é o
  diâmetro da roda, o `width` de um `spinbox` é a largura do **campo** (ver a
  armadilha no `PRIMITIVAS.md`). Movê-los para o `.gss` os confunde com largura
  de caixa;
- **estrutura e ação** — `value`, `items`, `slot`, `on_click`, `steps`.

### 4. Indentação de dois espaços

Nos dois arquivos, `.gv` e `.gss`.

## A mesma regra no `.gss`

Propriedades em `snake_case`: `border_radius`, `border_width`, `border_color`,
`align_x`, `align_y`, `text_align`, `text_color`, `max_width`, `max_height`,
`font_family`. O motor só aceita a forma com sublinhado, a mesma dos atributos do `.gv`.

Uma exceção, e ela é obrigatória: dentro de `@media` e `@container` o nome é uma **feature do
CSS**, não uma propriedade do motor, e só a forma com hífen é aceita.

```gss
@media (max-width: 720) { … }   /* sim */
@media (max_width: 720) { … }   /* erro: Unsupported @media feature */
```

Cores nomeadas em `:root`, usadas por `var(--nome)` — nunca um hexadecimal
repetido em cinco regras.

## A linguagem: expressões, duas formas, cor (0.169+)

### Desde a 0.170 (as frentes do `TODO.md`)
- **O `:` decide o valor** (0.170): `:attr = expr` é uma via, `::attr = @chave` é
  o vínculo nos dois sentidos (não escreva o trio `form_control` + `:value` +
  `on_change = field:x`), `:class.ativa = expr` é a classe condicional,
  `class = [a, b]` e `size = [1280, 820]` são listas, `@x ?? "padrão"` substitui
  `{x|padrão}`. **Desde a 0.171 a forma antiga é erro de parse** num `.gv` (só
  `@x == "true"` e o embutido com alvo entre aspas seguem avisados);
  `glacier fmt --migrate` reescreve, e `GLACIER_FORMAS_ANTIGAS=aviso` carrega
  enquanto isso. Fora da tabela de ligações, `:x = nome` vira `x = nome` — nunca
  `:x = @nome`, que entrega o valor onde o widget lê o nome.
- **Ação é sempre chamada**: `on_click = salvar()`, `window.minimize()`,
  `field("nome")`. `salvar` sem parênteses é erro (0.171); o `check` confere nome,
  aridade e tipo contra o `--!strict` do `.luau`.
- **Tipos de verdade**: `ctx.x = true` é lido como bool pelo template (`if @x`,
  `@n > 3`, `@lista is empty`) — não escreva `@x == "true"` nem `json.encode`
  para falar com a view. A verdade vem do tipo (0.172): texto só é falso quando
  `""` — `ctx.x = "false"` **liga** o `if`; grave o bool.
- **`state { … }`** declara o estado local de um `component`; `@app.x` é o global
  dito com todas as letras. Um componente usado num arquivo precisa de `link(rel =
  import, …)` naquele arquivo.
- **Botão ocupado**: `app(busy_buttons = true, busy_release = toast)` cobre submit,
  reentrada e `busy.release()`; `spinner(if = @__busy.salvar)`.
- **Import local** (`app(imports = local)`): o `as = X` vale só no arquivo que
  importou; nome do app inteiro só com `global = true` no `app.gv`. Antes de ligar,
  `glacier fmt --migrate` acrescenta os imports que cada arquivo usava de carona.
- **`glacier fmt` reindenta** (2 espaços, comentários e o `"""` do `script` intactos,
  idempotente) e `fmt --check` é porta de CI.


A gramática inteira está em **`docs/LINGUAGEM.md`**; o porquê, em
`docs/PLANO_LINGUAGEM_GV_GSS.md`. O que muda a escrita do dia a dia:

- **Condição é expressão**: `if @a && !@b`, `if = @n > 0`, `@tipo in ["a", "b"]`,
  `@lista is empty`. Não escreva `equals =`/`not_equals =`/`one_of =` (depreciados;
  `glacier fmt --migrate` reescreve).
- **Duas formas por conceito**, cada uma com seu papel: a curta num nó (`if =`,
  `each = @l as v`, e `else` **logo depois** do irmão com `if =` — senão é erro) e a de
  bloco (`if … { } else { }`, `each @l as v { }`). `template(if/:for_each)` saiu.
- **Classe condicional** `class:x--on = expr` em vez de repetir o nó para trocar uma
  classe; **atributo com ternário** (`src = @a ? "x" : "y"`).
- **Ação com argumentos**: `on_click = salvar(@item.id, true)`. O `handler:arg` está
  depreciado (fica para os embutidos: `window:drag`, `field:x`).
- **i18n curto**: `text(t("tela.chave"))`.
- **Tipos na tela** (0.196): `props { servicos: {Servico}, ativo: bool = false }`,
  `state { escolhido: Servico? = null }`, com `type Servico = { … }` no arquivo ou
  `type Servico from "models/x.luau"` quando o script também o usa. O `check` confere campo, `each`,
  prop, comparação, `match` e argumento de ação. `prop(name = ativo, type = bool, default = false)`
  continua valendo.
- **Consulta no ViewModel** (0.196): leitura do servidor em `queries = { x = { keys, debounce, run } }`,
  com `match @x.status` (`"loading"`, `"error"`, `"ready"`), `@x.data`, `@x.refreshing` e
  `on_click = x.reload()`. Não refaça à mão o carregando, o erro e o descarte da resposta velha.
- **`.gss`**: aninhamento com `&` (`&:hover`, `&--primario`), `:not()`, `:is()`,
  `font_weight`, `line_height`, `box_shadow`, `@theme` (a paleta num lugar só),
  `display: none` (não `hidden`). Propriedade em `snake_case`; variável e `@media` com
  hífen.
- **Bibliotecas de UI** (0.193): `link(rel = import, href = "@ui-kit/x.gv", as = X)` lê de
  `.glacier/libs/` (posto lá pelo `glacier add`; não edite a cópia). O estilo dela é local; do app
  para ela passam os `--tokens`. Folha em arquivo só de um componente:
  `link(rel = stylesheet, href = "x.gss", scoped = true)`.
- **Cor** (0.171+): `background` é fundo e `color` é conteúdo em todo widget,
  inclusive no `button` — é o padrão. `app(gss_color = legacy)` (depreciado) volta ao
  sentido antigo (o `color` de um `button` é o fundo); `glacier fmt --migrate-color`
  converte.
- **Espaço do componente** (0.196): `container: true` no `.gss` e `@container (max-width: 480) { … }`
  respondem à largura do painel, não à da janela; no `.gv`, `@container.width` e
  `@container.between(a, b)`. O container precisa de `width: fill` ou de um número (o `check` acusa).
- **Nome para o leitor de tela** (0.196): botão só com ícone ou símbolo leva `aria_label`; campo de
  texto, `aria_label`, `placeholder` ou um `field(label = …)`. O `check --strict` reprova sem.

- **Compilado no release** (0.196): `glacier_build::compile_views` traduz os textos e as expressões dos
  `.gv`; no debug a tela é interpretada. Mudou `expr`, `eval` ou o `glacier-markup`? Rode
  `cargo test -p glacier-equivalencia`: os dois modos têm de dar a mesma árvore. Mudou o template de um
  embutido? Regere `src/builtins/compilado.rs` (ver `docs/BUILTINS.md`).

Antes de dizer que um `.gv`/`.gss` está certo: `glacier check --strict`; antes de dizer
que uma tela desenha: `glacier test --layout`.

## Onde mora o estado: MVVM com `app_store`, sem `ctx`

O padrão recomendado para todo app, e o que os presets, as `glacier docs` e os exemplos novos
seguem:

- **`state` do `viewmodel`** para o que é de um pedaço da tela; **`app_store`** (num
  `scripts/stores.luau`) para o que mais de uma parte usa; **`queries`** para leitura de servidor;
  **`computed`** para o que se calcula; dados e regras em `scripts/models/`.
- **O `ctx` global não se usa.** `glacier check --strict --sem-ctx` é a porta: preset e exemplo novo
  passam nela. Função global no script da tela só para o que o motor chama pelo nome (`init`,
  `on_back`, `on_broadcast`…).
- **Telas tipadas**: `props { item: Item }`, `type Item from "…"`, `function(vm: XxxVm)` com o tipo
  que o `glacier check --tipos` gera.
- **Os testes usam `new()`**, `tela:has("classe")`, `tela:click(…)`, `tela:store(…)` e
  `tela:vm(…)`; `component()` e `eval` são para o que eles não alcançam.
- O `ctx` continua funcionando e documentado onde o motor o publica (`__busy`, `__dialog.*`, chaves
  de um `impl Component`).

Uma API nova entra em `crates/glacier-cli/referencia/` (é o que a `glacier docs` mostra) e no
`templates/_comum/views/scripts/glacier.d.luau` no mesmo commit. O tópico `convencoes` diz como.

## O que essa convenção protege

Uma propriedade de estilo que o motor não conhece é **ignorada com aviso**, não
é erro. Um `border-bottom:` (que não existe — a borda do `UiNode` é dos quatro
lados) some em silêncio no meio de um `.gss` grande. Concentrar o estilo num
arquivo só, com nomes de papel, é o que torna esse aviso fácil de ver e a
correção fácil de fazer num lugar só.

O mesmo vale do lado do markup: quanto menos atributo por tag, mais óbvio fica
quando um deles **não é** o que parece — que é a família de bugs mais cara deste
motor (ver "Quatro armadilhas que falham EM SILÊNCIO" no `PRIMITIVAS.md`).

## Antes de dizer que funciona

Este repositório já produziu, mais de uma vez, um widget que passava em todos os
testes e aparecia **vazio na tela**. O padrão é sempre o mesmo: o teste escreve
uma chave de contexto e lê a mesma chave de volta, o que passa mesmo com o
widget quebrado.

Um teste de widget precisa olhar a **árvore avaliada**:

- o ramo que deveria existir está lá? (uma escada de `if`/`else` que não casa
  não é erro, é um buraco);
- o `value_var` do nó é o **nome de chave** que você escreveu, ou o valor já
  interpolado? (`value = @x` num `progressbar` faz o widget procurar uma
  chave chamada "42");
- a largura declarada é um número, ou um `fill` dentro de um pai `shrink`?

E, quando der, rode o exemplo: `cargo run --example <nome>`. Nesta máquina o
Vulkan da GPU integrada está quebrado — use `WGPU_BACKEND=gl` antes de culpar o
código.
