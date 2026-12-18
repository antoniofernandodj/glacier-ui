# Plano — layout responsivo: rearranjo no `.gss`, estrutura no `.gv`

**Estado:** implementado no motor (2026-12-17). As lacunas de ferramenta do §8
foram fechadas em 2026-12-18: os cinco avisos do `check` estão em
`verificar_media`, `media`/`app` têm tipo no `glacier.d.luau` do preset, e a
extensão do `.gv` realça o prefixo e leva o F12 dele para a referência. A
conferência em janela (item 5 do `PLANO_PENDENCIAS.md`) continua com o dono.
**Origem:** pedido do dono — a página se reorganizar em linhas e colunas conforme o
tamanho da tela, e poder dizer no próprio markup que uma faixa de tamanho tem outra
estrutura:

```gv
if @media.between(0, 600) {
  …
} else if @media.between(600, 1024) {
  …
} else {
  …
}
```

## 1. O que já existe

| Peça | Onde | O que faz |
|---|---|---|
| `@media (min/max-width, min/max-height)` | `src/stylesheet.rs` (`MediaCondition`, l. ~540) | regras do `.gss` que valem numa faixa de viewport; **as duas pontas são inclusivas** (`w >= min`, `w <= max`) |
| `display: none` | `src/stylesheet.rs` | esconder um nó numa faixa |
| `flow` / `wrap` | `src/parser.rs` (`NodeType::Flow`) | os filhos vão para a linha de baixo quando falta largura: cartões lado a lado viram pilha sem regra nenhuma |
| `grid(columns = …)` | `src/parser.rs`, `src/eval.rs` (`NodeType::Grid`) | `columns` já passa por `process_tpl`, então aceita expressão, mas **não** vem do `.gss` |
| o viewport no avaliador | `EvalStyles::viewport` (`src/eval.rs:2118`) | chega ao `resolve_classes`, só para o `@media` do estilo |
| invalidação por limiar | `RenderInputs::set_viewport` + `media_set_changes` (`src/render_inputs.rs`) | redimensionar só avança a época (e descarta o `EvalCache`) quando **o conjunto de `@media` que casam muda**, nunca a cada pixel |
| `glacier test --layout [LxA]` | `crates/glacier-cli/src/main.rs` | mede o layout sem janela num tamanho dado |

O que falta é que o **template** enxergue o viewport, e que o `.gss` troque a
**direção** de um `row`/`column` e o número de colunas de um `grid`.

## 2. A regra de uso: dois casos, duas ferramentas

1. **Mesma árvore, rearranjada.** Três cartões lado a lado viram pilha; uma grade de
   3 colunas vira 1; a barra lateral vai para baixo do conteúdo. **Isso é trabalho do
   `.gss`.** Duplicar o markup por faixa obriga a fazer cada correção em três lugares,
   e os ramos se separam com o tempo (é a família "passa no teste, aparece vazio" do
   `CLAUDE.md`).
2. **Estrutura diferente de verdade.** Barra lateral fixa no desktop × gaveta com
   hambúrguer no celular; mestre-detalhe lado a lado × navegação em pilha. **Isso é
   trabalho do `if` no `.gv`**, porque o `.gss` não troca a árvore.

A documentação (`docs/LINGUAGEM.md`, o `AGENTS.md` dos presets) ensina nessa ordem:
`flow` primeiro, `.gss` depois, `if @media` por último, e diz o porquê.

## 3. Parte A — rearranjo no `.gss`

### A1. `direction` em `row` e `column`

```gss
.shell { direction: row; }
@media (max-width: 720) {
  .shell { direction: column; }
}
```

- Valores: `row`, `column`. Vale em `row` e `column` (e só neles; noutro nó é aviso
  de propriedade ignorada, como hoje).
- No avaliador, depois de resolver o estilo do nó, `NodeType::Row`/`Column` troca
  pelo outro. Os atributos que dependem do eixo vão junto: `align_x` ⇄ `align_y` **não**
  são trocados (são absolutos, como no CSS); `spacing` vale para o eixo novo.
- Os filhos com `width: fill` num `row` que vira `column` passam a encher a altura?
  Não: `fill` continua dizendo a dimensão que diz. É o ponto que mais pede teste de
  árvore avaliada (ver §7).
- Entra em `KNOWN_PROPERTIES` e na sugestão "você quis dizer".

### A2. `columns` do `grid` pelo `.gss`

```gss
.cards { columns: 3; }
@media (max-width: 1024) { .cards { columns: 2; } }
@media (max-width: 600)  { .cards { columns: 1; } }
```

- A precedência é a de sempre: o atributo inline vence a classe. Um `grid` que quer
  ser responsivo não escreve `columns =` no markup.
- O `:columns = expr` que já funciona continua valendo; a forma do `.gss` é a
  recomendada.

### A3. Fora do escopo

`order`, `flex-wrap` e grid com áreas nomeadas (`grid-template-areas`). Se o caso
aparecer, a resposta é o `if` da Parte B ou um plano próprio.

## 4. Parte B — o viewport no template: `@media`

### B1. A superfície

| Escrita | Tipo | Sentido |
|---|---|---|
| `@media.width`, `@media.height` | número | o viewport em px lógicos |
| `@media.between(a, b)` | bool | `a <= largura < b` — **meio aberto**, ver B3 |
| `@media.is("mobile")` | bool | a largura está na faixa do breakpoint com esse nome (Parte C) |
| `@media.portrait` | bool | `altura > largura` |

```gv
if @media.is("mobile") {
  Gaveta { Menu() }
  Conteudo()
} else if @media.is("tablet") {
  row { MenuIcones()  Conteudo() }
} else {
  row { Menu()  Conteudo()  PainelDetalhe() }
}
```

E na forma curta e em atributo, como qualquer expressão:

```gv
PainelDetalhe(if = !@media.is("mobile"))
grid(:columns = @media.width < 600 ? 1 : 3) { … }
```

`media` passa a ser **prefixo reservado**, como o `app` de `@app.x`. Uma chave de
contexto chamada `media` (ou `media.qualquer`) é aviso no `check` e não é lida pelo
template.

### B2. Invalidação: o template entra no `media_set_changes`

Hoje redimensionar só reavalia a árvore quando **um `@media` do `.gss` troca de
lado**. O template precisa entrar na mesma conta, senão o `if @media…` fica com o
ramo velho até outra coisa reavaliar (o bug do accordion mínimo, de novo):

- na carga, o parser coleta os **limiares** de toda expressão que lê `@media`: as
  pontas de `between`, os breakpoints citados em `is(…)`, as constantes comparadas com
  `@media.width`/`height` (`@media.width < 600` → 600), e `portrait` (o limiar é a
  diagonal `w == h`);
- esses limiares viram `MediaCondition`s sintéticas no `RenderInputs`, ao lado das
  do `.gss`; `media_set_changes` passa a olhar as duas listas;
- **leitura crua fora de comparação** (`text("{@media.width} px")`,
  `@media.width * 2 > 900`) não tem limiar extraível. Ela marca o template como
  "depende do tamanho", e qualquer redimensionamento avança a época. Funciona, mas
  custa uma reavaliação por pixel arrastado; o `check` avisa com `arquivo:linha` e
  sugere `between`/`is`.

O `EvalCache` não precisa saber de nada: ele já se descarta quando a época avança.

### B3. Pontas: `[min, max)`

`between(600, 1024)` inclui 600 e exclui 1024, para que faixas encostadas
(`between(0, 600)`, `between(600, 1024)`) nunca casem as duas nem nenhuma na
fronteira.

O `@media (max-width: 600)` do `.gss` é **inclusivo** (CSS), então
`@media (max-width: 600)` e `@media.between(600, 1024)` casam os dois em 600 px. Não
mudar o `.gss` (é a semântica do CSS, e quebraria app). A saída é a Parte C: quem usa
breakpoint com nome dos dois lados não escreve número nenhum.

### B4. Trocar de ramo destrói o estado do widget

Quando a janela cruza a fronteira, o ramo inteiro sai da árvore: texto digitado num
`textinput` que não é ligado a chave, scroll, foco, aba aberta de um `tabs` sem
`::value`, tudo some. Não há como mover estado de widget do iced entre árvores
diferentes.

- Documentar em `LINGUAGEM.md` e no `TROUBLESHOOTING.md`: o que precisa sobreviver à
  troca mora numa chave (`::value = @x`, `state { … }`).
- O `check` avisa `textinput`/`textarea` sem `::value` dentro de um ramo de
  `if @media…`.
- Componentes que aparecem nos dois ramos com o mesmo nome **não** são a mesma
  instância (o `state` por instância usa o caminho do nó). Registrar como limitação;
  se doer, a resposta é dar `key` à instância, que é plano à parte.

## 5. Parte C — breakpoints com nome, uma fonte só

Os limites moram **num lugar só**, no `.gss` do app:

```gss
@breakpoints {
  mobile: 0 600;
  tablet: 600 1024;
  desktop: 1024;
}
```

- Cada faixa é `[min, max)`; sem `max`, vai até o infinito.
- Sem `@breakpoints` no app, valem esses três (`mobile`/`tablet`/`desktop`, 600 e
  1024). Declarar substitui o conjunto inteiro; nome não declarado em `is("x")` é erro
  no `check` e falso em tempo de execução (com aviso uma vez).
- No `.gss`, a mesma faixa por nome:

  ```gss
  @media (breakpoint: mobile) { .shell { direction: column; } }
  ```

  É a primeira feature de `@media` fora de `min/max-*`; usa a semântica `[min, max)`
  da faixa, não a do `max-width`. Assim `.gv` e `.gss` nunca discordam na fronteira.
- No Luau: `media.width`, `media.height`, `media.is("mobile")`, só leitura, para o
  handler que precisa decidir pelo tamanho (abrir gaveta × painel). Entra no
  `glacier.d.luau`.

## 6. A plataforma no mesmo lugar

O item "Android: plataforma no `.gss`" do
[`PLANO_PENDENCIAS.md`](PLANO_PENDENCIAS.md) propõe `@media (platform: android)`.
Fica coerente com este plano usar o mesmo namespace no template:
`@media.platform == "android"`. A regra de uso é a de §2: plataforma decide o que é
**da plataforma** (gaveta nativa, área segura, cromo de janela); tamanho decide o
rearranjo. Um tablet Android e uma janela estreita no desktop são casos de tamanho,
não de plataforma.

## 7. Testes (árvore avaliada, não chave lida de volta)

- `direction`: um `row` com classe que vira `column` em `@media`, avaliado em 800 e
  em 400 px; conferir o `NodeType` do nó e a largura dos filhos `fill`.
- `columns` do `.gss`: `grid` sem atributo, com classe; conferir o `columns` avaliado
  nas três faixas; atributo inline vencendo a classe.
- `if @media.between`: a escada de três ramos avaliada em 599, 600, 1023, 1024 —
  **exatamente um** ramo presente em cada.
- Invalidação: `set_viewport` atravessando um limiar só do template (nenhum `@media`
  no `.gss`) devolve `true` e a árvore troca de ramo; um passo dentro da faixa
  devolve `false`.
- Leitura crua: `text("{@media.width}")` reavalia a cada `set_viewport`.
- `@breakpoints`: padrão, substituição, nome desconhecido; `@media (breakpoint: x)`
  e `@media.is("x")` concordando nas fronteiras.
- `glacier test --layout 400x800` num exemplo responsivo: nada colapsado em nenhuma
  das três larguras.

## 8. Ferramentas e documentação

- [x] `glacier check` (`verificar_media`, em `src/ferramentas.rs`): os cinco —
  leitura crua de `@media.width`/`height`, `between` com `a >= b`, breakpoint
  desconhecido, **chave de contexto chamada `media`** (bare `@media`, `{media}`,
  `ctx.media` no `.gv` e nos `.luau`, `@media.<campo>` que não existe) e **campo de
  texto sem vínculo dentro de ramo de `@media`** (inclusive na forma curta
  `textinput(if = @media…)`). Os blocos `style { … }` do `.gv` ficam fora da varredura
  do prefixo: ali dentro `@media (max-width: 600)` é a at-rule do CSS, e acusá-la era
  o falso positivo que faria o aviso apontar a linha errada.
  Testes: `media_check_acusa_faixa_vazia_breakpoint_desconhecido_e_leitura_crua`,
  `media_check_acusa_media_reservado_e_campo_solto_em_ramo` (com os negativos: campo
  ligado por `::value` e at-rule dentro de `style`).
- [x] `glacier test --layout 400x800,1280x820` — várias medidas numa corrida
  (`src/luau/testing.rs`, `spec.split(',')`).
- [x] Extensões do VS Code. A do `.gss` levou `@breakpoints`, `direction`, `columns` e
  as features novas na gramática. A do `.gv` não tem provider de completions — só
  gramática, F12 e hover —, então o plano se cumpriu assim: `@media` ganha escopo
  próprio em `glacier-view.tmLanguage.json` e o Ctrl+Clique/hover dele apontam para a
  seção *Responsivo* da referência embutida (sem isso o F12 procurava `ctx.media.width`
  no workspace e não achava nada, como se a escrita estivesse errada). Registrar a tag
  no doc da extensão exige `NATIVE_TAGS`: `safearea` entrou lá, `on_app_event` em
  `ACTION_ATTRS` — conferido por `tests/extensao_doc.rs`.
- [x] `docs/LINGUAGEM.md` (seção *Responsivo*), `docs/GSS_MODERNO.md` (0.187), o
  `AGENTS.md` dos presets, `README.md`, a referência da extensão e o CHANGELOG. As
  tabelas fechadas do `AGENTS.md` (propriedades, "vale em qualquer tag", catálogo)
  precisavam de `direction`/`columns`/`platform`/`on_app_event`/`safearea`: ditas
  exaustivas, elas instruíam quem lê a tratar feature válida como erro.
- [x] Exemplo `examples/responsivo/`.

## 9. Ordem

1. **Parte A** (`direction` e `columns` no `.gss`): pequena, sem sintaxe nova no
   `.gv`, e resolve a maior parte dos casos.
2. **Parte C** (`@breakpoints` e `@media (breakpoint: …)`): antes da B, para o
   template nascer usando nome em vez de número.
3. **Parte B** (`@media` no template, com a invalidação por limiar).
4. A plataforma (§6), junto do item Android do `PLANO_PENDENCIAS.md`.

Nenhuma das partes quebra app existente: é tudo acréscimo. O único risco de
compatibilidade é o prefixo reservado `media` (B1), que o `check` acusa antes.
