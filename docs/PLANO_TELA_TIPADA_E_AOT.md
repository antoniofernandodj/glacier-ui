# Plano — tela tipada, ferramentas para agentes e compilação no release

**Estado:** F1 a F7 implementadas, por publicar (glacier-ui 0.195.0, glacier-cli 0.44.0). Escrito em
2026-12-23, sobre a glacier-ui 0.194.0 e a glacier-cli 0.43.1.
**Origem:** o arquivo `next` da raiz (a mesma pergunta feita a várias IAs: como seria o
framework de GUI ideal?) e a discussão que o seguiu. Aqui fica só o que cabe no projeto.

O que o plano entrega, em uma frase cada:

- **tela tipada**: `@s.nmoe` vira erro do `glacier check`, e não um texto vazio na tela;
- **ferramentas que um agente lê sem olhar a janela**: achado em JSON, árvore semântica em
  texto, prévia em vários tamanhos e idiomas;
- **interpretado no debug, compilado no release**: o hot-reload fica como está, e o binário
  final leva o markup como código nativo.

## 1. De onde vem cada item

| # | Ideia aproveitada | Fase |
|---|---|---|
| 1 | Árvore semântica em texto | F2 |
| 2 | `check --json`, com a correção | F1 |
| 3 | Prévia em vários tamanhos e idiomas | F1 |
| 4 | Acessibilidade no `check` | F1 |
| 5 | Responder ao espaço do componente, não ao da janela | F7 |
| 6 | Consulta assíncrona declarativa | F4 |
| — | Tela tipada | F3 |
| — | Compilação AOT no release | F5 (medir e baratear) e F6 (compilar) |

As fases estão em ordem de execução. A F3 vem antes da F6 de propósito: ver §3.

## 2. Decisões

1. **`props` e `state` continuam blocos dentro do `component`, agora com anotação de tipo.**
   Descartados:
   - `component(state: State)`: o parser distinguiria `:` de `=`, mas quem lê confunde
     parâmetro com atributo;
   - `component[state: State]`: `[…]` já é lista, e cada sinal tem um significado só
     (`PLANO_SINAIS_UNICOS.md`);
   - `def Props = props { … }` com `component(state: State, props: Props)`: o cabeçalho seria
     igual em todo arquivo, e o nome só serviria para ligar duas pontas.
2. **Só a forma do dado ganha nome**: `type Servico = { … }`, no nível do arquivo.
3. **A leitura continua curta**: `@servicos`, sem `@props.` nem `@state.`. Um nome repetido
   entre `props` e `state` do mesmo componente vira erro do `check`.
4. **Cada tipo é declarado num lugar só**, no `.gv` ou no `.luau`; o outro lado importa ou
   recebe gerado.
5. **O tipo é conferido antes de rodar, não durante.** Dado de tempo de execução com a forma
   errada continua avisando, como hoje: derrubar a tela por ele seria pior.
6. **O código gerado produz a mesma `UiNode` do interpretador**, e não widgets do `iced`. O
   `.gss`, a acessibilidade, os testes e a prévia continuam lendo a mesma árvore, e as duas
   saídas podem ser comparadas.
7. **O interpretador não sai do release.** Ele atende o que só existe em execução
   (`prose(syntax = gv)`, componente por nome dinâmico) e o que o compilador não souber traduzir.

## 3. O que se sabe hoje (e o que não)

Lido no código e nas medições já registradas; nada foi medido de novo para este plano.

**O tipo existe, mas raso.** `prop(type = list)` vira `{ any }` no `ctx.d.luau`
(`tipo_luau_de_prop`, `src/ferramentas.rs`). `handlers::Tipo` só conhece texto, número,
booleano, tabela e "outro". Nada confere o caminho de `@s.nome`.

**O valor mora como texto.** `ContextMap` guarda `texto` + `tag` (`src/ctx_types.rs`); uma lista
é JSON em texto. Gerar código sobre isso só desenrolaria o interpretador: ele continuaria
buscando chave por texto. É por isso que o tipo vem antes do AOT.

**O tempo**, de `docs/MEDICOES.md` (linha de base da 0.174):

| Linhas | Nós | Reavaliação completa | Com cache | Render | `iced` à mão |
|---|---|---|---|---|---|
| 100 | 704 | 3,2 ms | 0,15 ms | 0,35 ms | 0,10 ms |
| 2000 | 14004 | 68 ms | 6,2 ms | 11,5 ms | 3,7 ms |

**Onde ele vai.** Dois registros do próprio código mandam na F5:

- o `EvalCache` **já** guarda a lista parseada enquanto o texto não muda (0.76). Logo, guardar
  valores estruturados ajuda quando a lista **muda**, e não na reavaliação completa em geral;
- o comentário do `EvalCache` diz que o grosso de avaliar um nó é **resolver o estilo e montar a
  `UiNode`**. É aí que a F5 e a F6 têm de mirar.

**A memória não é argumento para o AOT.** O painel de referência usa 35 MiB de PSS, e a árvore
de 704 nós ocupa 778 KB. A VM do Luau e o renderer continuam no binário compilado. Quanto cada
um pesa **não foi medido**.

---

## F1 — Ferramentas: JSON, prévia múltipla e acessibilidade no `check`

### `glacier check --json`

- [x] Um objeto por achado: `arquivo`, `linha`, `codigo` (estável, ex.: `classe-orfa`),
      `gravidade` (`erro`, `aviso`, `dica`), `msg` e, quando a troca for mecânica, `correcao` com `inicio`, `fim` e
      `texto`. `Achado` (`src/ferramentas.rs`) ganha os campos novos; a saída em texto não muda.
- [x] A `correcao` sai do mesmo código do `fmt --migrate` e é conferida: aplicada sozinha, o
      arquivo ainda parseia e a regra acusa menos. **Mudou do desenho:** a sugestão de nome
      (`handlers::sugerir`) fica só na mensagem. O nome parecido é um palpite.
- [x] O JSON sai sozinho no `stdout`. A saída do `cargo` e os avisos vão para o `stderr`.

### Acessibilidade no `check`

- [x] Botão sem texto e sem `aria_label`: achado.
- [x] `image`/`svg` com ação e sem `aria_label`: achado.
- [x] Campo sem `aria_label`, sem `placeholder` e fora de um `field`: achado.
- [x] Nome que vem de expressão conta como nome. `aria_hidden = true` tira o nó da conferência.
- [x] `tooltip` também dá nome, no `check` e no leitor de tela (`a11y::descreve`).
- [x] Com `--strict` reprova, como os outros. Nos exemplos: 9 botões e 6 campos; nos presets: 11
      botões. Todos verdadeiros (`-`, `+`, `✕`, campo sem rótulo) e corrigidos.
- [ ] Rodar no rustploy-gui **antes** de publicar.

### Dica de `virtualize`

- [x] `each` dentro de `scrollable` sem `virtualize`: dica, que **não** reprova no `--strict`. A
      lista pode ser curta, e a altura do item só o autor conhece. Nos exemplos: 1.

### `glacier preview` em matriz

- [x] `--size 360x640,1280x820 --locale pt-BR,en`: um PNG por combinação
      (`cartao.360x640.pt-BR.png`), numa execução só do app. O `glacier test --layout` já aceita
      a lista de tamanhos; usar a mesma leitura.

**Aceite:** `glacier check --json | jq` funciona num projeto recém-criado; um agente aplica uma
`correcao` e o achado some; a matriz 2×2 gera quatro imagens com uma compilação.

## F2 — `glacier tree`: a árvore semântica em texto

`a11y::descreve` (`src/a11y.rs`) já calcula papel, nome, valor e estado de um nó sem depender do
AccessKit. Falta percorrer a tela e imprimir.

```
$ glacier tree views/home.gv --size 1280x820
views/home.gv 1280x820
  heading 1 "Serviços ativos"
  textbox "Filtrar" valor=""
  button "Reiniciar" -> reiniciar:api
  button (sem nome) -> abrir_menu  <button.icone>

sem área (tem conteúdo e não aparece):
  column.painel > row.lista: largura zero (0×20.8)
```

- [x] Usa o `Pedido` da prévia (`src/previa.rs`): props, contexto, estado, tamanho e locale do
      `.preview.json`, sem rodar script a menos de `--run`.
- [x] Marca o nó **sem nome** e, reaproveitando `layout_collapses`, o que ficou **sem área**. O
      segundo é o "widget vazio na tela" do `CLAUDE.md`.
- [x] `--json` para a mesma árvore.
- [x] Nos testes Luau, `Criterio` ganha `role` e `name`:
      `tela:find({ role = "button", name = "Salvar" })`.
- [x] O percurso é o mesmo que monta a árvore do AT-SPI, tirado de trás da feature `a11y`. Dois
      percursos divergiriam.

**Mudou do desenho:** o nó sem nome sai com a tag e as classes, e não com a linha: a árvore
avaliada não guarda a linha do fonte (quem a dá é o `glacier check`). O nó sem área sai numa lista à
parte, porque quase sempre é um contêiner, que não aparece na árvore semântica.

**Corrigido no caminho:** o leitor de tela recebia também o que está com `hidden`/`display: none`;
o `placeholder` de uma `textarea` não virava nome; e o `test --layout` perdia as classes no
relatório quando a tela já tinha sido avaliada.

**Aceite:** a árvore da tela do exemplo `i18n` bate com a que `docs/ACESSIBILIDADE.md` registra
do barramento AT-SPI. **O que isto não prova:** que a tela está bonita ou no lugar. A conferência
visual continua sendo do dono.

## F3 — A tela tipada

### A escrita

```gv
type Servico = {
  id: number
  nome: string
  situacao: "live" | "stopped" | "failed"
}

component {
  props {
    servicos: {Servico}
    compacto: bool = false
    on_abrir: action
  }
  state {
    filtro: string = ""
    selecionado: Servico? = null
  }
  column {
    each @servicos as s (key = id) {
      text(@s.nome)
    }
  }
}
```

| Tipo | Significa |
|---|---|
| `string`, `number`, `bool` | os escalares (`boolean`, a grafia do Luau, também é lida) |
| `{T}` | lista de `T` |
| `{ campo: T }` | objeto com esses campos |
| `{ [string]: T }` | mapa |
| `T?` | pode faltar |
| `"a" \| "b"` | um destes textos |
| `action`, `component` | como hoje, só em `props` |
| `any` | não conferir |

- Prop sem padrão e sem `?` é obrigatória, como hoje. No `state`, o padrão é obrigatório.
- `prop(name = x, type = string)` e `state { aberto = false }` **continuam valendo**. A forma nova
  é um acréscimo; nada em `tests/sintaxe_estavel/` muda. O `fmt --migrate` pode converter
  `prop(…)`, mas a forma antiga não ganha aviso antes de a nova estar assentada.
- O `:` ganha um segundo papel, o de anotação, **só** dentro de `props`, `state` e `type`.
- `type` e `props` anotado são apagados no `desugar`: o XML interno leva `prop` com o tipo raso
  de sempre, e o tipo completo segue numa tabela à parte. O avaliador não muda.

### De onde vem o tipo

- [x] Declarado no `.gv`: vale no arquivo. `glacier check --tipos` o exporta para o `ctx.d.luau`.
- [x] Declarado no Luau: `type Servico from "../models/servicos.luau"` lê o `export type` (o
      exemplo `derivados` já tem um). O leitor aceita só o subconjunto da tabela acima; fora
      dele o tipo vira `any`, e o `--strict` diz qual e por quê.
- [x] Tela com ViewModel: os campos do `state` dele entram com o tipo do valor inicial.
      `json.array({})` não diz o tipo do item, então vale a anotação do Luau
      (`json.array({}) :: { Servico }`).
- [x] O mesmo nome declarado nos dois lados é erro.
- [x] Telas com lógica só em Rust usam o `type` do `.gv`. Gerar o `struct` fica para depois.

### O que o `check` passa a acusar

- [x] campo inexistente num caminho, com o nome mais próximo (`@s.nmoe`, "você quis dizer `nome`?");
- [x] `each` sobre o que não é lista, e `key` que não é campo do item;
- [x] prop de tipo incompatível no uso do componente, comparada pela **forma**;
- [x] comparação que nunca dá verdadeiro (`@s.situacao == "liv"`);
- [x] `match` sobre união que esquece um caso e não tem `else`;
- [x] argumento de ação contra a anotação do handler, agora com tipo nomeado;
- [x] nome repetido entre `props` e `state`.

Um caminho através de `T?` **não** é erro nesta versão: exigiria estreitar o tipo dentro do `if`,
e um falso positivo aqui faria todo mundo desligar a conferência. Sem tipo declarado, nada é
conferido: a adoção é por componente.

### Cuidados

- [x] `state` com `null`: hoje chave ausente e `null` são a mesma coisa na expressão. Decidir, com
      teste, como distinguir "declarado e sem valor" de "não existe" antes de aceitar `T? = null`.
- [x] `.luaurc`: um nome listado em `globals` é tratado como `any` pelo luau-lsp, e o `declare` do
      `glacier.d.luau` não vale. Conferir os tipos exportados com um `analyze` de verdade.
- [x] As duas extensões de VS Code: realce de `type`, hover com o tipo, F12 até a declaração e
      completar campos depois de `@s.`.

**Como ficou:** `src/tipos.rs` (os tipos e os leitores), `src/gv.rs` (a escrita) e
`src/gv/tipagem.rs` (a conferência). `T? = null` é um valor próprio no avaliador (falso, vazio,
cede no `??`), e `nil` no Luau. O valor inicial do ViewModel só dá tipo quando é seguro: `""`, `{}`
e lista vazia ficam sem tipo até serem anotados. O `fmt --migrate` ainda não converte `prop(…)`.

**Aceite:** cada item da lista acima tem um `.gv` errado que é acusado na linha certa e um certo
que não é; `check --strict` sem falso positivo nos exemplos e presets; `ctx.d.luau` exportado
passa no `luau-lsp analyze`.

## F4 — Consulta assíncrona no ViewModel

Hoje `fetch`, `abort_controller` e `match` existem separados, e cada tela refaz à mão o
carregando, o erro e o descarte da resposta velha.

```luau
queries = {
  produtos = {
    keys = { "termo" },       -- refaz quando muda
    debounce = 200,
    run = function(vm, signal)
      return api:get("/produtos?q=" .. vm.termo, { signal = signal })
    end,
  },
}
```

```gv
match @produtos.status {
  "loading" { spinner }
  "error"   { button("Tentar de novo", on_click = produtos.reload()) }
  "ready"   { each @produtos.data as p (key = id) { text(@p.nome) } }
}
```

- [x] `status` é `"loading" | "error" | "ready"`; também `data`, `error` e `refreshing` (recarga com
      o dado anterior ainda na tela).
- [x] Mudou uma chave: cancela o pedido em voo. Uma resposta que ainda assim chegue tarde é
      **descartada** por número de sequência, porque cancelar não garante nada sozinho.
- [x] Componente desmontado cancela e não grava.
- [x] Com a F3, esquecer o `"error"` no `match` é achado do `check`, sem regra especial.
- [x] Testável sem rede: `vm:resolve("produtos", dados)` e `vm:reject("produtos", erro)`.

**Como ficou:** a máquina é do prelúdio (`Consultas`, em `src/luau/prelude.luau`), disparada pela
passada de montagem do ViewModel. O pedido novo aborta o `signal` e avança um número de sequência;
quem termina com o número velho não grava. O dado anterior fica na tela também quando a chave muda, e
não só no `reload()`. O `run` só lê o `vm`, porque um pedido descartado que escrevesse no estado
furaria o descarte. Ao voltar à tela a consulta é refeita, ao contrário do `init`, que roda uma vez
só. Além do pedido: `vm:reload("x")` nos comandos, e o tipo do `data` tirado do retorno do `run`.

**Aceite:** duas buscas em que a primeira responde por último terminam com o dado da segunda, em
teste; exemplo novo em `examples/` com servidor local.

## F5 — Medir e baratear a avaliação, sem gerar código

Esta fase decide quanto resta para o AOT ganhar.

- [x] **Perfil** da reavaliação completa nas telas do `tests/perf_arvore.rs`: quanto é estilo,
      montagem da `UiNode`, interpolação, leitura de contexto. Registrar em `docs/MEDICOES.md`.
- [x] **Primeira tela**: quanto dos 110 ms é ler e parsear `.gv`/`.gss`, quanto é a VM do Luau,
      quanto é o resto.
- [x] **Estilo reaproveitado**: nós com a mesma classe, tag, ancestrais e posição têm o mesmo
      estilo. Numa lista, as 100 linhas resolvem a mesma coisa 100 vezes. Guardar o resultado por
      essa chave, dentro do `EvalCache`, invalidado pela mesma época.
- [x] **Valor estruturado no `ctx`**: `Entrada` guarda o valor, e o texto só é montado quando
      alguém lê como texto. Alvos: lista que muda, a ponte com o Luau e o vínculo dentro de `each`
      (`insert_no_caminho` parseia e serializa a lista inteira a cada tecla).
      `ContextMap::get` devolve `&String` e é API pública: manter, com o texto montado sob demanda.
- [x] Medir de novo, com as mesmas telas e a mesma máquina.

**Aceite:** a reavaliação completa cai de forma mensurável nas quatro telas, a coluna "com cache"
não piora, e o perfil está escrito. A meta é a metade do tempo; **é meta, não previsão**.

**Como ficou:** a meta foi passada em instruções (−60% sem `.gss`, −82% com), e a coluna "com cache"
melhorou. Os números e o perfil estão em `docs/MEDICOES.md`. O estilo guardado (`estilo_de`, em
`src/eval.rs`) respondeu pela maior parte. O valor estruturado (`Entrada`, em `src/ctx_types.rs`) quase
não mexe na reavaliação completa, como o plano previa: o ganho dele está em mudar **um** item. O teste
é `tests/linguagem_avaliacao_incremental.rs`, que compara, depois de cada mudança, a árvore
reaproveitada com a refeita do zero.

Para a F6: o que sobrou é montar e descartar a `UiNode`, alocar e interpolar. Na primeira tela, o
maior pedaço do motor é registrar os componentes embutidos, que o AOT também pode compilar.

## F6 — Interpretado no debug, compilado no release

### Como fica para quem usa

| | Debug | Release |
|---|---|---|
| Markup e estilo | lidos do disco, interpretados | compilados no binário |
| Hot-reload | igual a hoje | não há, como hoje com assets embutidos |
| Luau | interpretado | interpretado, com a fonte embutida |
| `GLACIER_AOT` | `1` liga o compilado, para depurar | `0` volta ao interpretador |

O autor não escreve nada diferente. O `build.rs` olha o `PROFILE`, como o `sync_deps` do
`glacier-build` já faz.

**Decisão do dono (2026-12-23): o release compila as telas sempre**, desde a primeira versão, sem
protótipo que decida antes e sem opção para ligar. A equivalência da F6.2 é, por isso, condição
para publicar.

### F6.1 — O compilador

- [x] **Separar o front-end num crate** (`glacier-markup`): `gv`, `expr`, `parser` e
      `stylesheet`. Nenhum deles usa o `iced`, mas há laços a desfazer: `gv` ↔ `eval`, `parser` →
      `prose`/`anchored`, e `ContextMap`. O `glacier-build` passa a depender dele, e não do motor.
- [x] **Ligação no app:** o `glacier-build` escreve um módulo no `OUT_DIR`, e uma macro o entrega
      ao daemon. Cada componente vira uma função que devolve a `UiNode` avaliada.
- [x] **Traduzir em ordem:** subárvore estática → expressões (`Expr`) → `if`/`match` → `each` →
      componentes, slots e props. A cada etapa, o que não é traduzido usa o interpretador.
- [ ] **O tipo da F3 entra aqui** (não feito, ver "Como ficou"): caminho tipado vira acesso direto ao campo. Sem tipo, o código
      gerado lê como o interpretador lê.
- [x] **O cache continua valendo.** A função gerada informa as chaves que leu
      (`expr::chaves_lidas` dá as estáticas). Dependência esquecida é tela que para de atualizar.
- [x] **ViewModel:** conhecer `state` e `computed` exige executar o módulo Luau
      (`viewmodel::declaracoes`). Decidir entre levar o Luau ao `build.rs` ou deixar esses
      componentes no interpretador na primeira versão. **Recomendado: a segunda.**
- [x] **Hash do fonte:** cada função leva o hash do `.gv` que a gerou. Se o asset carregado for
      outro, vale o interpretador, com aviso.
- [x] `cargo build --release -vv` lista o que foi compilado e o que ficou interpretado, com o
      motivo. Cobertura baixa não pode ser silenciosa.

### F6.2 — A defesa contra os dois executores divergirem

O risco é o pior do projeto: funciona em debug, aparece vazio no release, sem erro.

- [x] **Teste de equivalência na CI**, desde a primeira subárvore traduzida: todo `.gv` de
      exemplos, presets e builtins, avaliado dos dois jeitos com o mesmo contexto. Comparar a
      `UiNode` (fora o `node_id`) **e** as dependências.
- [x] Em **sequência**, e não só na primeira avaliação: mudar chave, inserir, remover e reordenar
      item, cruzar um `@media`. O cache só erra na segunda passada.
- [x] Expressões geradas ao acaso, comparando os dois resultados: coerção, `??`, vazio, tipos
      misturados.
- [x] `glacier test --aot`: a suíte Luau do app rodando sobre o código compilado.
- [ ] Rustploy-gui com `GLACIER_AOT=1` numa cópia de trabalho, e as telas conferidas pelo dono,
      antes de publicar.

### F6.3 — Medir e contar

- [x] Reavaliação, primeira tela, PSS, tamanho do binário e **tempo do build de release**, antes e
      depois. Código gerado engorda o binário e o build; se o custo for alto, reduzir o que se
      gera por nó.

**Como ficou:** o compilado cobre textos, expressões e condições, e **não** a montagem do nó. É um
desvio do primeiro desenho ("cada componente vira uma função"), pedido pelo perfil da F5: perto de 40%
da reavaliação é alocar e copiar, o que uma função gerada também faria, e interpretar textos e
condições é menos de 10%. Gerar a montagem duplicaria o `eval` para ganhar quase nada, e é nele que
os dois modos poderiam divergir. Com um `eval` só, a divergência possível fica no que foi traduzido.

- **A chave é o próprio texto.** `"Olá, {usuario}"` é achado na tabela pelo texto, em qualquer
  arquivo. Isso dispensa o hash do fonte: um `.gv` mudado depois do build não está na tabela, e o
  interpretador o avalia (sem aviso, porque o resultado é o mesmo). Também dispensa tratar o ViewModel
  à parte: o `build.rs` não o executa, e os textos do componente são compilados assim mesmo.
- **O tipo da F3 não gera acesso direto.** O `ctx` é dinâmico (o Luau grava nele), e a leitura não
  aparece no perfil a ponto de pagar um segundo caminho.
- **A subárvore estática** virou melhoria do motor, nos dois modos: um nó que não leu nada é guardado
  por inteiro. Os embutidos passaram a ser parseados só no primeiro uso.
- **Equivalência:** `crates/glacier-equivalencia`, na CI. Três erros plantados no lado compilado
  (padrão do `??` perdido, comparação invertida, guarda estática sem a posição) são reprovados. Ela
  achou um defeito de verdade antes disso: a subárvore guardada ignorava a posição do item num
  `::value` dentro de um `each`.
- **Números** em `docs/MEDICOES.md`: o compilado em si tira de 2% a 3% das instruções da
  reavaliação. O que mais se sente vem das melhorias dos dois modos.
- **Falta, e é do dono:** o rustploy-gui com `GLACIER_AOT=1`, antes de publicar.

**Fora desta fase:** compilar Luau para nativo, gerar widgets `iced` direto, IR pública. O
bytecode do Luau embutido no release pode valer a pena se a F5 mostrar que compilar os scripts
pesa na primeira tela.

## F7 — Responder ao espaço do componente

Um cartão pode estar numa coluna de 300 px numa janela de 1600; o `@media` só enxerga a janela.

```gss
.painel { container: true; }
@container (max-width: 480) {
  .cartao { direction: column; }
}
```

A dificuldade é a ordem: a árvore é avaliada **antes** do layout, e a largura só existe depois.

- [x] Um widget sensor mede o container no layout e só avisa o motor quando um **limiar** é
      cruzado, como o `@media` faz com a janela. Nada por pixel.
- [x] **Oscilação:** se o conteúdo define a largura do container, trocar o conteúdo troca a
      largura, e a tela pisca para sempre. O container precisa ter largura fixa ou `fill`; o
      `check` acusa o resto, e o motor para depois de duas voltas, com aviso.
- [x] O primeiro quadro usa a largura da janela. Medir se a correção no segundo é visível.
- [x] `glacier test --layout`, `preview` e `tree` repetem avaliação e layout até estabilizar.
- [x] Só depois do `.gss`: `@container.between(…)` no `.gv`, para quando a estrutura muda.
- [x] A F6 já existe quando esta chega: a equivalência cobre o `@container` desde o início.

**Aceite:** o mesmo componente em duas larguras na mesma janela aparece de dois jeitos, em teste
de árvore e na captura do dono. **É a fase de maior risco**; se o sensor não couber bem no
`iced`, ela vira um plano próprio e não segura as outras.

**Como ficou:**

- **O sensor coube no `iced`.** É um widget transparente em volta do nó `container: true`. Ele mede
  no layout e, se um limiar foi cruzado, deixa a medida numa fila que o motor recolhe. Só reavalia o
  que leu aquele container.
- **Sem container, vale a janela.** O `@container` fora de um `container: true` responde ao tamanho da
  janela, então não é erro.
- **O primeiro quadro não chega à tela.** Numa janela de verdade (Xvfb, desenho por software), com um
  registro em cada desenho, o arranjo provisório não foi pintado nenhuma vez: o `iced` processa a
  mensagem antes de desenhar.
- **Oscilação:** o motor compara as medidas. Os mesmos dois tamanhos alternados em menos de um segundo
  param na segunda volta, com um aviso só no terminal. Um painel que abre e fecha devagar não conta.
- **O `check`** acusa `column`, `row`, `container` e `stack` com `container: true` sem largura, ou com
  `shrink`. A altura e a largura herdada de um pai que encolhe ficam de fora.
- **Conteúdo de `slot`** responde ao container do componente que o recebe.
- **Defeito achado pela equivalência**, que passou a fazer layout: `size = 0` num texto derrubava o app.
- **Falta, e é do dono:** olhar o `examples/container` na máquina dele.
---

## 4. Ordem e dependências

```
F1 ferramentas ─→ F2 árvore semântica
F3 tipos ─→ F4 consulta
F3 tipos ─┐
F5 medir ─┴─→ F6 AOT ─→ F7 container
```

A F1 e a F2 são pequenas e ajudam a conferir todo o resto. A F3 vale sozinha. Cada fase é uma versão publicável.

Na sintaxe nada quebra. Em Rust, `Achado` é `pub` e ganha campos (F1), e a F6.1 move módulos de
crate: a glacier-ui reexporta os caminhos de hoje, e o que não der entra em **Quebras**.

## 5. Fora do plano

| Ideia do `next` | Por que não |
|---|---|
| Renderer próprio, atlas de fontes, regiões sujas | é trabalho do `iced`/`wgpu`, e consumiria o projeto |
| Árvore em arena ou nós compactos | 778 KB numa tela de 704 nós: não é onde a memória está |
| Interface enviada por servidor ou agente | nada remoto além de dados (`PLANO_SUBSTITUIBILIDADE.md`, §5) |
| API de modo imediato, segunda sintaxe em JSON ou XML | uma forma por conceito |
| Bare-metal, widgets nativos do SO, build hermético | outros produtos |
| Migrador de Electron e React | converter JavaScript arbitrário não é viável aqui |

**Ligado, mas em outro plano:** teclado nos controles além do `button`, teste com o Orca e
acessibilidade fora do Linux seguem na Fase 2 do `PLANO_SUBSTITUIBILIDADE.md`. A F2 ajuda a
auditá-los, não os resolve.

## 6. Em toda fase

- Teste sobre a **árvore avaliada**, só os relacionados à mudança; a bateria completa é da CI.
- O que aparece na tela é conferido pelo dono, numa janela, antes de "pronto".
- `docs/LINGUAGEM.md`, `CLAUDE.md`, o `AGENTS.md` dos presets, as extensões e o CHANGELOG na mesma
  entrega.
- Exemplo novo para sintaxe nova.

**Higiene:** o `next` está na raiz e fora do `exclude` do `Cargo.toml`, então iria no pacote do
próximo `cargo publish`. Movê-lo para `docs/arquivados/` ou excluí-lo.
