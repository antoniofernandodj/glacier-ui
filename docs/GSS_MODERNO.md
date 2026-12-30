# `.gss` moderno: `opacity`, `transition`, `calc()` e `var()` numérico

Fase 4 do `PLANO_SUBSTITUIBILIDADE.md`. Exemplo: `examples/css_moderno`.

## `var()` em campos numéricos

Antes só os campos de texto aceitavam `var(--x)`; `spacing: var(--gap)` era erro. Agora
todos os numéricos aceitam (`spacing`, `border_radius`, `border_width`, `size`,
`max_width`, `max_height`, `opacity`):

```gss
:root { --gap: 12; --raio: 8; }
.card { spacing: var(--gap); border_radius: var(--raio); }
```

O valor espera as variáveis serem lidas e é resolvido junto com as de texto. Se o resultado
não for um número, o motor avisa no `stderr` e ignora a declaração.

## `calc()`

Aritmética de **números**: `+ - * /`, parênteses, `calc()` aninhado e o sufixo `px`.

```gss
.caixa { width: calc(300 - 2 * 20); border_radius: calc(var(--raio) * 2); }
.tela  { padding: calc(var(--gap) * 2); }
```

Não há `%` do pai nem `em`: o `.gss` não mede o pai, e `calc(100% - 20px)` ficaria sem
significado. Unidade que não seja `px`, divisão por zero ou parêntese aberto deixam o valor
como está, e o erro do número aparece na declaração.

## `opacity`

`opacity: 0.5` (ou `50%`) multiplica o alfa das cores do **próprio** nó: fundo, borda, texto
e a `color` do tipo (fundo de `button`, cor de `text`). **Os filhos não são afetados** —
o `iced` não compõe um grupo com opacidade —, então num contêiner sem cor própria ela não faz
nada visível. Um gradiente não é alterado.

## `transition`

```gss
.botao        { color: #5865F2; }
.botao:hover  { background: #E07A5F; }
.botao        { transition: background 400ms ease-out; }
```

Só em `button`, e só com `color` (ou `gradient`) definido — no botão, o fundo de repouso é
`color` e o dos estados é `background`. Anima a troca entre repouso, hover e pressionado.

- **Propriedades:** `background`, `color`/`text_color` (o rótulo), `border_color`, `opacity` e
  `all`.
- **Duração:** `150ms` ou `0.2s`. **Uma duração só** vale para todas as propriedades (a
  primeira que aparecer).
- **Curva:** `linear`, `ease` (padrão), `ease-in`, `ease-out`, `ease-in-out`.
- Espessura e raio da borda trocam de uma vez. Um fundo em gradiente de verdade (cores
  diferentes) também troca de uma vez; um gradiente de paradas iguais — como o botão monta o
  fundo de um estado — anima como cor sólida.

Como funciona: o estado da animação mora na árvore de widgets (um embrulho, `Transicionado`),
e o embrulho pede um quadro enquanto ela anda. Ver `src/transition.rs` e `docs/ANIMACOES.md`.

### Como foi verificado — e o que não foi

`tools/transition_check` (`cd tools/transition_check && cargo run`) roda a lógica sem janela,
com o `button` do iced e um renderizador nulo: a cor sobe em rampa, o embrulho pede quadros
enquanto anima e para depois, e na saída volta animando. **Não foi medida numa janela real**:
a medição por captura de tela precisa do ponteiro, e nesta sessão o ponteiro injetado deixou
de se mover. Quem rodar `css_moderno` deve ver o botão "Com transition" clarear/escurecer
em ~400 ms, e o "Sem transition" saltar.

## Seletores estruturais

`:first-child`, `:last-child`, `:only-child` e `:nth-child(an+b)` (`odd`, `even`, `3`, `2n+1`,
`-n+3`). Valem em qualquer composto (`li:first-child > a`) e contam como uma classe na
especificidade.

```gss
.linha                 { background: #3B3E45; }
.linha:nth-child(odd)  { background: #4A4E57; }   /* listras */
.linha:first-child     { border_radius: 8; }
.linha:last-child      { background: #E07A5F; }
```

**A posição que o motor usa:** num `foreach`, é a do item **na lista** (e o total entra na
chave do cache, então acrescentar um item muda quem é o último). Fora dele, é a do filho entre
os escritos no markup do pai. Dois limites: um `foreach` cujo corpo tem **mais de um nó** por
item usa a posição entre esses nós, não na lista; e `if`/`else` no meio dos irmãos não são
descontados da contagem.

Verificado sem janela por `cargo run --example css_estrutural_check` (6, 4 e 1 itens) e numa
janela em `css_moderno`.

## Fora desta fase

`@keyframes` não foi feito. `@font-face` já é coberto pelo `font` no markup do `app`.

## 0.169: aninhamento, `:not`/`:is`, tipografia, sombra, `@theme`

Do `PLANO_LINGUAGEM_GV_GSS.md` (a referência completa está em `docs/LINGUAGEM.md`):

- **Aninhamento**: `.btn { &:hover { … } &--primary { … } .icone { … } }`. `&` é o
  seletor de fora (cada parte, se ele tem vírgula); sem `&`, descendente. Açúcar puro:
  sai como regras planas, e um erro dentro do bloco aponta a linha dele.
- **`:not(composto, …)`** no composto (só compostos simples dentro) e **`:is(a, b)`**,
  que vira um seletor por argumento (`.campo:is(:hover, :focus)`).
- **`font_weight`** (100…900, `normal`, `bold`), **`font_style: italic`**,
  **`line_height`** (`1.4` ou `20px`). `bold` e `font_weight` mudam só o peso da
  família da regra (antes o negrito caía na sans do sistema).
- **`box_shadow: x y desfoque cor`** — atenção ao `TROUBLESHOOTING.md`: em drivers
  Vulkan incompletos a sombra pode acumular.
- **`@theme { background: var(--bg); text: …; primary: …; success: …; danger: … }`** —
  a paleta do tema tirada dos tokens do próprio `.gss`.
- **`letter_spacing`** é erro com motivo: o iced 0.14 não o desenha.
- **`display: none`** é a forma; `hidden: true` está depreciado.
- **`visibility: hidden`** (0.201) não pinta nem recebe eventos, e guarda o lugar e o estado do nó (a rolagem, o
  texto de um campo). `display: none` tira o nó da árvore.
- **Modo estrito** (`app(gss_strict = true)`): propriedade desconhecida é erro.
- **Cor CSS** (o padrão desde a 0.171; `app(gss_color = legacy)` volta ao antigo): `background` é fundo e `color` é conteúdo em
  todo widget, inclusive `button`/`select`/`comboedit`/`menu`.

## 0.187: o `.gss` rearranja a tela (direção, colunas, faixas com nome)

Do `PLANO_LAYOUT_RESPONSIVO.md` (a referência completa está em `docs/LINGUAGEM.md`, seção *Responsivo*):

- **`direction: row|column`** — troca o eixo de um `row`/`column` pela folha, dentro
  de um `@media`. É o caso "três cartões lado a lado viram pilha", sem duplicar
  markup e sem trocar a árvore. Vale só nessas duas tags — noutro nó é propriedade
  ignorada com aviso. Os atributos presos ao eixo **não** acompanham: `align_x`
  continua `align_x` (como no CSS). Escrever `direction =` no nó trava a prop, e a
  folha não passa mais por cima.
- **`columns: N`** — o `columns` de um `grid` pelo `.gss`, para a grade 3→2→1. O
  atributo inline no nó vence a folha, então um grid responsivo **não** declara
  `columns =` no markup.
- **`@breakpoints { mobile: 0 600; tablet: 600 1024; desktop: 1024; }`** — as faixas
  moram num lugar só e alimentam as três superfícies: `@media (breakpoint: mobile)` na
  folha, `@media.is("mobile")` no `.gv` e `media.is("mobile")` no Luau. Sem o bloco
  valem esses três; **declarar substitui o conjunto inteiro**; nome não declarado é
  falso no runtime e aviso no `glacier check`.
- **As duas pontas, e por que são diferentes.** `min-width`/`max-width`/`min-height`/
  `max-height` são o CSS: **inclusivas** nas duas pontas. Uma faixa de `@breakpoints` é
  `[min, max)`: aos 600 px o `mobile` (`0 600`) solta e o `tablet` (`600 1024`) pega.
  Não mudamos o `max-width` — é a semântica do CSS, e quebraria app. A consequência é
  que `@media (max-width: 600)` e `@media.is("mobile")` discordam exatamente aos 600;
  quem usa breakpoint com nome dos dois lados não escreve número nenhum e não tem como
  discordar.
- **`@media (platform: android)`** e **`@media (portrait: …)`** — as duas features que
  faltavam além das numéricas. As sete aceitas são `min-width`, `max-width`,
  `min-height`, `max-height`, `breakpoint`, `platform`, `portrait`; dentro de `@media`
  **só a forma com hífen vale** nas numéricas (`max_width` ali é erro de parse, porque
  o nome é feature de CSS, não propriedade do motor).
- **Os tokens da área segura já vêm resolvidos**: `--safe-top`, `--safe-right`,
  `--safe-bottom`, `--safe-left` existem sem declarar nada, com os insets reais no
  Android e zero fora dele — `padding: var(--safe-top)` funciona num `.gss` que nunca
  viu o `safearea { … }`. Uma declaração sua no `:root` sobrepõe.
- **Invalidação por limiar, não por pixel**: redimensionar só reavalia quando o
  conjunto de `@media` que casam **muda** (`RenderInputs::set_viewport` +
  `media_set_changes`), e os limiares do `.gv` entram na mesma conta. Uma leitura crua
  (`text("{@media.width}")`) não tem limiar extraível e reavalia a cada resize — o
  `check` acusa com a linha.

Verificado na árvore avaliada, não em chave lida de volta
(`tests/linguagem_responsivo.rs`): `direction_do_gss_troca_row_column`,
`columns_do_gss_vao_ao_grid_e_o_inline_vence`, `breakpoint_tambem_vale_no_gss`,
`exemplo_empilha_a_shell_pelo_direction_do_gss`, `media_no_template_invalida_sem_gss`,
`leitura_crua_reavalia_todo_resize`. Exemplo rodável: `examples/responsivo`
(`WGPU_BACKEND=gl cargo run --example responsivo`), e
`glacier test --layout 400x800,768x900,1280x820` mede as faixas sem abrir janela.

