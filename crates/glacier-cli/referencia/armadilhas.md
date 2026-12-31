## Armadilhas que já custaram tempo

Todas já custaram diagnósticos errados — algumas ainda são silenciosas:

- **`fill` dentro de `shrink` DECLARADO colapsa.** Desde 0.169, uma
  `column`/`row`/`container` **sem** `width` com filho `fill` **enche** — o
  colapso silencioso de sempre (o bloco some e fica o buraco) não existe mais
  nesse caso. A armadilha que resta é o ancestral com `width = shrink`
  explícito: um filho `width="fill"` só mede o espaço real se **todo**
  ancestral até um limite determinado também for `fill`. O
  `glacier test --layout` acusa qualquer nó que ficou com área zero.
- **`fill` dentro de `scrollable` some.** O scrollable oferece altura
  infinita; um `height="fill"` ali mede infinito e empurra o resto para fora.
  Dentro de um scrollable, altura **declarada**.
- **`fill` numa prop de builtin não é largura de caixa.** No `spinbox` o
  `width` desce para o campo, dentro de uma `row` `shrink` — `fill` ali vira
  um risco entre os dois botões.
- **`padding` com três números vira zero.** O motor aceita 1, 2 ou 4; três é
  descartado em silêncio.
- **`align_x="left"` não existe.** Os valores são `start`, `center`, `end`;
  qualquer outra coisa cai no default sem aviso.
- **Uma propriedade de `.gss` que o motor não conhece não derruba o arquivo.**
  Ela é ignorada com aviso de `arquivo:linha` e o nome certo quando o engano é
  hífen vs. sublinhado — e vira **erro** com `app(gss_strict = true)` ou
  `glacier check --strict`. `border-bottom` e `margin` não existem;
  `box_shadow` (com sublinhado) existe.
- **Um atributo de estilo inline vence a classe.** Um `size="12"` esquecido no
  `.gv` torna `.rotulo { size: 14 }` inalcançável — e a busca começa no `.gss`,
  que é o lugar errado.
- **Desligar uma chave é gravar vazio nela.** Por isso a condição de
  visibilidade não leva comparador: `if = @x` testa a verdade do **tipo** — texto
  só é falso quando vazio. Com `if = @x != "false"`, o vazio passa — e o painel abre e nunca
  fecha. Foi exatamente esse o bug que deixou o `splashscreen` visível para
  sempre.
- **Uma lista de store chega ao `vm` como texto.** Com `store = Stores.x`, `#vm.lista` conta letras do
  JSON. No Luau leia `Stores.x.lista`; no markup, `@lista` é a lista (`is empty`, `each`, `len`).
- **`table.insert` numa lista que ninguém gravou muda o padrão.** `Stores.x.lista` devolve a tabela da
  declaração enquanto não há valor, e depois disso nem o `reset()` a esvazia. Grave uma cópia
  (`table.move`, em `glacier docs app_store`). O `table.clone` recusa uma lista do contexto.
- **Um `computed` que devolve tabela nunca assenta**: ela é "outra" a cada passada, e o motor avisa que o
  ViewModel não estabiliza. Devolva `json.encode(…)`.
- **Um ViewModel não roda** quando a tela que usa o componente não tem `script`: declare um, ainda que vazio.
- **Um componente que recebe uma ação por prop não a dispara.** O comando é procurado no componente errado:
  falta o `component(scope = parent)` (`glacier docs template`).
- **`is empty` cobre ausente, `null`, `""`, lista e objeto vazios** — texto e lista
  JSON. Os atributos antigos `empty`/`not_empty` (depreciados) testavam só
  array JSON: num valor que não parseava como array, `empty` era sempre
  verdadeiro.
- **Nome de componente que já é uma tag nunca é alcançado.** O motor mapeia a
  tag antes de procurar componentes: um `component(name = popover)` é ignorado e
  `popover` vira a primitiva. Componentes do app usam `CamelCase`, e por isso não
  colidem.
- **`pageindicator` é uma tag, não um `dots="true"`.**
- **Conteúdo que passa da janela some sem barra.** Se a tela pode crescer, ela
  precisa de `scrollable` — e a coluna dentro dele **não** pode ter
  `height="fill"`.
- **Uma classe de biblioteca não vale no app, e não há aviso ao abrir.** O estilo de um
  `@ui-kit/…` é local a ela. Se um componente seu "perdeu" o estilo ao trocar uma cópia local
  pela biblioteca, ele dependia de uma classe que vazava: declare a classe no `app.gss` ou use o
  componente dela. O `glacier check --strict` acusa a classe órfã. Ver `bibliotecas`.
- **`link(rel = theme)` e `.gss` são hot-reload; `.luau` não é.** Mudança de
  comportamento pede reiniciar o app.
- **Um `TestComponent` sem anotação, passado por um `any`, trava o type-check do
  Luau** com "esperado exatamente `TestComponent`, obtido `TestComponent`" — o
  erro parece bug, mas a cura é anotar o parâmetro do helper
  (`local function nomes(tela: TestComponent)`). Vale para os tipos que o
  `glacier.d.luau` exporta; não se resolve tirando o tipo.

Antes de dizer que um widget está quebrado, olhe a **árvore avaliada**: o ramo
existe? O `value` é o nome da chave ou o valor já interpolado? A largura é um
número, ou um `fill` dentro de um `shrink`?
