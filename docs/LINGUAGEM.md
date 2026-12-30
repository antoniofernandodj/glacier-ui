# A linguagem do `.gv` e do `.gss` — referência

Um lugar só para a gramática das duas linguagens. A convenção de **escrita** (caixa,
indentação, o que vai no `.gss`) está no `CLAUDE.md`; o porquê de cada decisão, no
`docs/PLANO_LINGUAGEM_GV_GSS.md`.

## `.gv`

### Estrutura

```gv
tag(atributo = valor, outro = valor) { filhos }
```

Parênteses e chaves são opcionais; a vírgula final é opcional; a quebra de linha não
significa nada. `CamelCase` é componente do app, minúscula é widget do motor.

### Valores e sigilos

| Escrita | Significa | Onde |
|---|---|---|
| `"texto"` | texto literal (com `@x` e `{expr}` interpolados) | qualquer lugar |
| `nome` sem aspas | identificador: classe, handler, enum (`center`, `fill`), símbolo (`+`) | atributos de nome |
| `@x` | lê a chave `x`; dentro de texto, atalho de `{@x}` | qualquer lugar |
| `{expr}` | expressão dentro de um texto | qualquer texto |
| `:attr = chave` | **liga** o widget à chave, nos dois sentidos. `:attr = @x` / `"{x}"` é a ligação **dinâmica** (o nome da chave vem de `x`) | widgets de valor |
| valor começando por `@`, `!`, `(`, `[` ou `t(`, `len(`… | expressão | qualquer atributo (exceto `on_*` e `:attr`) |
| `on_x = nome(args)` | ação com argumentos | atributos de ação |

### Expressões

```text
expr    := cond ? expr : expr      (o `: expr` é opcional; falso dá "")
         | a || b | a && b | !a
         | a == b | a != b | a < b | a <= b | a > b | a >= b
         | item in lista | x is empty | x is not empty
         | @chave | chave | "texto" | 'texto' | 12 | true | false | null
         | [a, b, c] | (expr) | função(args, nome = expr)
funções := t num date len lower upper trim json
```

- **Tipos.** Cada valor tem tipo (o que o `ctx` gravou). `==` compara texto
  igual ou, se os dois lados são número, o número (`"1.0" == 1`, `"0" == 0`). `<`/`>` só
  com número (texto dá falso). A verdade vem do tipo — ver [Verdade](#verdade-com-tipo).
- **`is empty`**: ausente, `null`, `""`, lista ou objeto vazio.
- **`in`**: lista literal, array JSON do contexto ou texto separado por vírgula/espaço.
- **`{chave|padrão}`**: o padrão (texto livre) quando a chave está ausente.
- **Texto entre aspas interpola** também dentro da expressão: `if @atual == "@alvo"` compara
  com o valor de `alvo`; `"v@versao"` junta. `@@` é o `@` literal.

### Condicional e laço — duas formas por conceito

| | Curta (um nó) | Bloco |
|---|---|---|
| Condição | `button("Salvar", if = @sujo && !@ocupado)` | `if expr { … } else if expr { … } else { … }` |
| Senão de um nó | `text("B", else)` **logo depois** do irmão com `if =` (senão é erro) | o `else` do bloco |
| Laço | `PickerRow(each = @servicos as s, title = @s.name)` | `each @servicos as s (key = id, fallback = Vazio) { … }` |

`if =` na raiz de um componente vale (a raiz é embrulhada num `Fragment`).

`key = campo` num `each` (nas duas formas) dá a cada item uma identidade estável:
a coluna em volta casa os widgets pela chave (também a virtualizada), o `state` dos
componentes é o do item e o cache da avaliação o acompanha. Inserir, remover ou
reordenar não leva nada de um item para o vizinho. A chave pode ser texto ou número;
repetida na mesma lista, é avisada no terminal e distinguida pela ordem. Numa `row`
o `state` segue o item, mas o foco continua na posição (o iced não tem linha com chave).

### `match`

```gv
match @service.status {
  "live" { badge("no ar") }
  "building", "deploying" { spinner }
  else { text("parado") }
}
```

Os padrões são literais (texto entre aspas, número, `true`/`false`); o `else` é
opcional e vem por último. É a cadeia `if`/`else if`/`else` escrita uma vez só.

### `computed`: estado derivado

```gv
component {
  computed {
    total = len(@services)
    vazio = @total == 0
    titulo = @vazio ? "Nenhum serviço" : "@total serviços"
  }
  column {
    text(@titulo)
  }
}
```

Uma entrada por linha (ou separadas por vírgula; para quebrar uma expressão, use
parênteses), e uma pode ler as anteriores. Vale no bloco onde está escrito, para os
irmãos e descendentes; no nível do `component`/`screen`, também para os atributos da
raiz. É recalculado quando o que ele lê muda, e é **só da view**: o script não lê
`ctx.total`. Ligar um widget pelo nome (`::value = @total`) é erro de parse.

### Classe e atributo condicionais

```gv
button(class = nav-item, class:nav-item--active = @view in @alvo, on_click = @acao)
svg(src = @maximizada ? "restaurar.svg" : "maximizar.svg")
```

### Ações

```gv
on_click = salvar()                     // handler sem argumento
on_click = exportar(@item.key, true)    // handler(chave, true) — tipados no Luau
on_click = window.resize("nw")          // embutido: vira window:resize:nw
on_click = copiar:@id                   // forma antiga — erro desde a 0.171
```

O argumento literal chega com o tipo (`true` é booleano, `3` é número); o que vem de uma
chave chega como texto.

### i18n

`text(t("comum.salvar"))`, `button(t("svc.nome", nome = @n), …)`; dentro de um texto
composto, `"{t('k')}"`.

### Props

```gv
props {
  rotulo: string
  ativo: bool = false
  itens: {Item} = []
}
```

A forma por extenso, `prop(name = ativo, type = bool, default = false)`, continua valendo, e as
duas podem conviver no mesmo bloco. Os tipos com nome e com campos estão em "Tipos na tela".

Tipos de `prop(type = …)`: `string`, `number`, `bool`, `list`, `object`, `action`, `component`. Literal do
tipo errado no uso é erro; valor do contexto do tipo errado avisa uma vez. Prop sem
`default` é obrigatória; prop não declarada é erro.

### Tipos na tela (0.196)

```gv
type Servico = {
  id: number
  nome: string
  situacao: "live" | "stopped" | "failed"
}
type Usuario from "models/usuarios.luau"

component {
  props {
    servicos: {Servico}
    compacto: bool = false
    ao_abrir: action
  }
  state {
    filtro: string = ""
    escolhido: Servico? = null
  }
  column {
    each @servicos as s (key = id) { text(@s.nome) }
  }
}
```

| Tipo | Significa |
|---|---|
| `string`, `number`, `bool` | os escalares (`boolean` também é lido) |
| `{T}` | lista de `T` |
| `{ campo: T }` | objeto com esses campos |
| `{ [string]: T }` | mapa |
| `T?` | pode faltar |
| `"a" \| "b"` | um destes textos |
| `action`, `component` | só em `props` |
| `any` | não conferir |

- `type` fica no nível do arquivo, começa com maiúscula e vale naquele arquivo. O `:` é anotação
  só dentro de `type`, `props` e `state`.
- `type X from "arquivo.luau"` usa um `export type` do módulo. É o caminho quando o script também
  usa o tipo: uma cópia do tipo nos dois lados é acusada, e também o mesmo nome num módulo que a
  tela usa. O leitor entende a tabela acima; o
  que está fora dela (função, genérico) vira `any`, e o `--strict` diz o quê.
- Uma prop sem padrão e sem `?` é obrigatória. No `state`, o valor inicial é obrigatório.
- **`T? = null`** é "existe e não tem valor": o `if` não entra, `is empty` vale, `??` cede, o texto
  sai vazio. No Luau é `nil`, e `ctx.escolhido = nil` volta a deixá-lo sem valor.
- Num ViewModel, um campo do `state` tem o tipo do valor inicial. Uma lista vazia não diz o que
  guarda: anote (`servicos = json.array({}) :: { Servico }`).
  Num campo de `app_store`, a anotação vai no módulo que declara o store.
- Os tipos não mudam a execução; quem os usa é o `glacier check` e o editor.

O que o `check` acusa, com o `codigo` do `--json`:

| `codigo` | Quando |
|---|---|
| `campo-inexistente` | `@s.nmoe`, ou `key` que não é campo do item; sugere o nome mais próximo |
| `each-sem-lista` | `each` sobre o que não é lista |
| `tipo-incompativel` | prop, ou valor inicial, de outro tipo; objetos são comparados **pela forma** |
| `comparacao-impossivel` | `@s.situacao == "liv"` |
| `match-incompleto` | `match` sobre uma união que esquece um caso e não tem `else` |
| `argumento-incompativel` | o argumento de uma ação contra a anotação do handler |
| `nome-repetido` | o mesmo nome em `props` e em `state` (é erro) |
| `tipo-desconhecido`, `tipo-importado`, `tipo-repetido` | tipo que não existe, que o módulo não exporta, ou declarado nos dois lados |
| `tipo-fora-do-subconjunto` | só no `--strict`: o que virou `any`, e por quê |

O que não tem tipo não é conferido, então dá para adotar um componente por vez. Um caminho através
de `T?` não é acusado. `glacier check --tipos` leva estes tipos para o `ctx.d.luau`. Exemplo:
[`examples/tela_tipada`](../examples/tela_tipada).

### Botão ocupado

`app(busy_buttons = true)`: o botão fica desabilitado enquanto o handler do próprio
`on_click` está suspenso (num `fetch`, num diálogo). A chave é `__busy.<handler>`.
`busy = false` desliga num nó; `busy = @x` usa outra condição.


## ViewModel: estado, derivados, validação e comandos por instância

Um `component` de arquivo pode ter a sua lógica num ViewModel. **Escreva-o no próprio `.gv`**, no nível do `component` (ao lado do `resources`, que é só de recursos), dentro de
`viewmodel { … }`: é Luau normal (um módulo que devolve a tabela do ViewModel), com chaves como delimitador. A View
lê `@dominio` e a lógica declara o `state`, então os dois se editam juntos, e o arquivo continua um só (sem
uma pasta por tela):

```gv
component {
  viewmodel {
    --!strict
    return {
      state = { dominio = "", dominios = json.array({}) },
      reset_on = { "servico" },
      computed = {
        resumo = function(vm) return `{#vm.dominios} em {vm.props.servico}` end,
      },
      validate = {
        dominio = function(vm)
          if vm.dominio == "" then return "Informe o domínio" end
          return nil
        end,
      },
      commands = {
        adicionar = {
          validate = true,
          run = function(vm)
            local lista = vm.dominios
            table.insert(lista, vm.dominio)
            vm.dominios = lista
            vm:reset("dominio")
          end,
        },
      },
    }
  }
  props {
    prop(name = servico, type = string)
  }
  column {
    textinput(::value = @dominio)
    if @errors.dominio {
      text("@errors.dominio")
    }
    button("Adicionar", on_click = adicionar())
    text(@resumo)
  }
}
```

**Inline ou arquivo?** O padrão é o `viewmodel { … }` dentro do `.gv`, e serve para a maioria (até umas 60 linhas). Quando o
ViewModel cresce a ponto de afogar o markup (centenas de linhas), extraia-o para `dominios.vm.luau` ao lado e
ligue com `viewmodel(src = "dominios.vm.luau")`; a semântica é a mesma (`return viewmodel { … }` num arquivo
continua aceito). Um componente tem um ou outro, não os
dois. O corpo inline é Luau comum: o `require` é relativo ao `.gv`, o erro aponta a linha do `.gv`, e o
`glacier check` confere comandos, aridade e escritas no `ctx` como confere um `.vm.luau`.

- **Estado** é de cada instância (como o `state { }`; um componente não leva os dois). `vm.x` lê e grava,
  também depois de `fetch` ou `confirm`; campo não declarado é erro. Uma lista se altera e se atribui de novo
  (`table.clone` não copia a tabela do `ctx`).
- **Props**: `vm.props.x`, só leitura. `reset_on = { "x" }` volta o estado ao padrão e roda o `init` quando muda.
- **`init(vm)`** roda uma vez por instância, depois de ela aparecer; pode usar `fetch`.
- **`computed`**: funções puras, lidas por `@nome`. Não gravam nem chamam `fetch`/`confirm`/`toast`.
  O motor anota o que cada `computed`, `can` e `validate` leu pelo `vm` e **só recalcula a instância cujas
  leituras mudaram** (digitar num campo que nenhum cálculo lê não custa nada). Por isso leia só pelo `vm`: um
  módulo que usa `ctx` fora de comentário é recalculado sempre (correto, mas sem o ganho).
- **Comandos**: função, ou `{ run, can, validate }`. Um nome que não é comando cai no handler da tela.
  `can` (função ou nome de um derivado) desabilita sozinho o botão do comando e bloqueia o despacho; um
  `disabled =` no nó vence. Com `app(busy_buttons = true)` a trava é por instância e comando
  (`@busy.adicionar`).
- **Validação**: um validador por campo. `@errors.campo` só aparece depois que um comando com `validate` (`true`
  ou a lista de campos) tentou aquele campo, e daí em diante acompanha a digitação. `vm:valid()` confere sem
  marcar. `vm:reset()` limpa estado e tentativa; `vm:reset("a", "b")` só esses campos — é o que um comando faz
  depois de enviar o formulário.
- **A tela dona precisa de `script`** (pode ser quase vazio): o módulo roda na VM dela, para os `require` serem os
  mesmos dos handlers. O topo do ViewModel é puro: `require` e a tabela.

### Estado de mais de uma tela: `app_store`

O que mais de uma parte do app lê ou grava é um `app_store`, num módulo só deles
(`views/scripts/stores.luau`). Cada campo tem nome, padrão e tipo; o `ctx` global não é lugar de estado.

```luau
local Stores = {}
Stores.sessao = app_store("sessao", { usuario = "", itens = json.array({}) :: { Item } })
return table.freeze(Stores)
```

```gv
viewmodel {
  local Stores = require("../scripts/stores")
  return {
    store = Stores.sessao,      // @usuario e @itens na tela; vários: uma lista de stores
    commands = {
      sair = function(vm) Stores.sessao.reset() end,
    },
  }
}
```

- Ler: `Stores.sessao.usuario`. Gravar: `.set("usuario", u)`, `.set({ … })`, `.reset()` ou `.reset("usuario")`.
  `Stores.sessao.usuario = u` e um campo não declarado são erro.
- `::value = @usuario` grava no store. No Luau, `vm.usuario` é só leitura, e uma lista chega ao `vm` como o JSON
  em texto: leia `Stores.sessao.itens`.
- Os valores são da janela. Outra janela os recebe pelo `data` do `open_window` (`["store.sessao.usuario"]`)
  ou por `broadcast`.
- `glacier check --sem-ctx` acusa todo uso do `ctx` no Luau das telas e toda leitura sem dono no `.gv`.
- `app_reset()` (fim de sessão) devolve todos os stores e ViewModels ao padrão.

### Consultas: `queries`

Uma leitura do servidor mora em `queries`. O motor a faz quando o componente aparece e a refaz quando o valor
de uma das `keys` muda:

```luau
queries = {
  produtos = {
    keys = { "termo" },   -- campo do state, computed ou prop
    debounce = 200,       -- ms depois da última mudança (a montagem e o reload não esperam)
    run = function(vm, signal): { Produto }
      return api:get("/produtos", { query = { q = vm.termo }, signal = signal })
    end,
  },
},
```

```gv
match @produtos.status {
  "loading" { spinner }
  "error" { button("Tentar de novo", on_click = produtos.reload()) }
  "ready" { each @produtos.data as p (key = id) { text(@p.nome) } }
}
```

- `@produtos` tem `status` (`"loading"`, `"error"` ou `"ready"`), `data`, `error` (a mensagem, ou `""`) e
  `refreshing`: há um pedido em voo e o dado anterior continua na tela. Só a primeira carga, e a que vem
  depois de um erro, passam por `"loading"`.
- **A resposta velha não vale.** Um pedido novo cancela o anterior pelo `signal` (repasse-o ao `fetch` ou ao
  `http`) e, mesmo sem ele, a resposta que chega tarde é descartada. O mesmo quando o componente sai da tela;
  ao voltar, a consulta é refeita com o último dado à vista.
- `run` devolve o dado, ou a resposta de um `fetch`/`http`: vale o corpo decodificado, e sem `ok` é erro. Um
  `error("…", 0)` ou `return nil, "mensagem"` também é erro. Ele **não escreve no estado**.
- Depois de gravar, um comando pede de novo com `vm:reload("produtos")`. Um `computed` pode ler `vm.produtos`.
- O retorno anotado do `run` dá o tipo de `@produtos.data`, e o `glacier check` cobra os três casos do
  `match`.

### Dividir a tela: `component(scope = parent)`

Um pedaço de um formulário grande (uma sub-aba, um bloco usado em duas telas) vai para outro arquivo sem
ganhar ViewModel próprio:

```gv
component(scope = parent) {
  column {
    textinput(::value = @dominio)
    button("Adicionar", on_click = adicionar())
  }
}
```

`::value`, `::checked`, `::options` e as ações dele são os da instância do componente com ViewModel que o
usa; um nome que o pai não declara continua sendo a chave global, e um nome que não é comando cai no handler
da tela. Fora de um ViewModel, tudo é global. Sem o `scope`, nada muda. Limites: não leva `state` nem
`viewmodel`, e o `can` do comando não desabilita o botão sozinho (escreva `:disabled = !@can.nome`).

### Testar

```luau
function test_dominios()
    local vm = viewmodel_test("views/dominios.component.gv", { servico = "api" })
    vm:call("adicionar")
    assert_eq(vm:errors().dominio, "Informe o domínio")
    vm:set("dominio", "a.br")
    vm:call("adicionar")
    assert_eq(vm:get("resumo"), "1 em api")
end
```

`viewmodel_test` aceita o `.gv` com o ViewModel inline ou o `.vm.luau`. `vm` também tem `:set_prop`, `:can`, `:answer` e `:toasts`. Numa tela, `new():vm("Dominios", 2)` devolve a
segunda instância montada, e `tela:store("sessao")` um store, com `:get`, `:set` e `:reset`. Exemplo completo em
`examples/viewmodel/`; a API de testes inteira, em `glacier docs testes`.

Uma consulta se testa sem rede: `vm:resolve("produtos", dados)` e `vm:reject("produtos", "HTTP 500")` fazem o papel
da resposta, e `vm:reload("produtos")` é o botão. Exemplo com servidor local em `examples/consulta/`.

## A linguagem das frentes (`TODO.md`, 0.170)

### O `:` decide o que o valor é

```gv
textinput(::value = @form.nome)      // vínculo nos dois sentidos: a CHAVE
badge(:text = @ativo ? "on" : "off") // uma via: o atributo recebe a expressão
text(:count = @{n} + 1)              //   (e só aqui o valor é expressão)
text("oi", class = [btn, btn--lg, @extra])   // lista de classes
row(size = [1280, 820])              // par numérico como lista
row(:class.ativa = @view == @alvo)   // classe condicional
text("{@total ?? 'nenhum'}")       // `??` no lugar de `{total|nenhum}`
```

Sem `:` o valor é literal ou interpolação (`"texto com @{n}"`), como sempre; `@x`
sozinho é o valor da chave. A forma antiga de ligação (`:value = nome`, com o nome
nu) é **erro desde a 0.171** — `glacier fmt --migrate` escreve `::value = @nome`
quando o atributo é uma ligação do widget, e `value = nome` quando não é (o `:` ali
só marcava; `:value = @nome` entregaria o **valor** onde o widget lê o **nome**).

### Ação é sempre chamada

```gv
button("Salvar", on_click = salvar())              // a forma canônica
button("Exportar", on_click = exportar(@item.key, true))
button("_", on_click = window.minimize())          // embutidos, mesma regra
button("Ir", on_click = "app:ir(@destino)")        // escapa do dono do componente
```

`on_click = salvar` e `on_click = ir:painel` são **erro de parse desde a 0.171** num
arquivo `.gv` (o `fmt --migrate` reescreve). O embutido do motor com alvo
(`window:minimize`, `"audio:play:x"`) segue aceito, com aviso. `salvar()` e `salvar`
são a mesma ação no despacho: o `()` vazio não chega ao handler, e um componente
Rust recebe `exportar(@id)` como `exportar:<id>`. O `glacier check` lê as
assinaturas `--!strict` dos `.luau` da árvore e acusa handler inexistente (com o
nome mais próximo), aridade errada e argumento do tipo errado.

### `state` e o global explícito

```gv
component(name = Cartao) {
  props {
    prop(name = titulo, type = string)
    prop(name = on_abrir, type = action, default = "")
  }
  state {                       // local ao componente, tipado, com default
    aberto = false,
    toques = 0,
  }
  column(if = @aberto) { text("{@app.contagem}") }   // @app. é o global, dito
}
```

`state` declara a chave, o tipo e o valor inicial, **por instância**: dois `Cartao`
na mesma tela (ou um por item de um `each`) têm cada um o seu `aberto`. Dentro do
componente, `@aberto` lê o da instância; o vínculo (`::checked = @aberto`) grava
nele; e no script, `ctx.aberto` de um handler disparado pela instância é o dela —
inclusive depois de um `fetch`/`confirm` no meio do handler. Fora do componente a
chave não existe (`@app.aberto` é outra coisa).

Um `after`/`every` e um stream (`sse`/`websocket`) pedidos pelo handler herdam a
instância. A identidade é a posição na árvore; dentro de um `each … (key = id)` é o
**item** — reordenar a lista leva o estado junto dele. Sem `key`, o estado fica com a
posição.

### Alcançar o estado de uma instância de fora: `app.emit` / `on_app_event`

Um `state { … }` é da instância, e um handler global não tem como escrever nele — a
ponte é um evento da própria janela: **quem tem o estado escuta, quem quer mexer
nele emite.** O pai não precisa conhecer as chaves internas do filho.

```gv
component(name = Painel) {
  state { aberto = true }
  script """
    function fechar() ctx.aberto = false end
  """
  column(class = painel, on_app_event = fechar()) {
    text("Painel", if = @aberto)
  }
}
```

```lua
app.emit("fechar")                        -- só nesta janela; para as outras, broadcast()
app.emit("selecionar", { id = "42" })     -- tabela vira JSON, e volta tabela
```

- `on_app_event = acao()` vale em **qualquer nó**, e só nos do ramo avaliado: um nó
  fora do `if` ativo não escuta nada. A ação vai para o **dono do nó** que a
  escreveu — o mesmo roteamento de `on_click` — com o payload como valor
  (`comp.update("acao", Some(payload), ctx)`). Vários nós escutando a mesma ação
  recebem todos.
- O script pode preferir o gancho, que conhece o evento pelo nome:
  `function on_app_event(event, payload)`. Em Rust é `Component::on_app_event`.
  Um componente que só implementa `on_broadcast` continua a receber o evento
  (compatibilidade com a 0.185).
- `app.emit` é da janela; `broadcast` é das **outras** janelas. Os dois cedem o
  pedido ao motor e retomam no mesmo turno.

### Import local ao arquivo

**Local é o padrão** (quebra do comportamento antigo): o nome dado por `link(rel = import, href = …, as = X)` vale
**só no arquivo que importou** — duas telas podem importar arquivos diferentes com o
mesmo nome, e um arquivo que usa `X` sem importar não carrega (a mensagem diz o
`link` que falta). Nome do app inteiro só com `global = true`, e só no `resources`
do `app.gv`; um import do `app.gv` sem a marca vale para as telas escritas **dentro**
dele. Componente declarado no arquivo (`component(name = X) { … }`) e builtin não
mudam.

```gv
app(id = painel, imports = local) {
  resources {
    link(rel = import, href = "comum/stat_card.gv", as = StatCard, global = true)
    link(rel = import, href = "comum/rodape.gv", as = Rodape)   // só neste arquivo
  }
  screen(name = home, src = "home.gv")   // usa StatCard; Rodape não
}
```

`app(imports = global)` é o opt-out depreciado do registro de sempre (o nome é do
app, vence quem importou primeiro). Um nome de componente passado como **valor**
(`render(component = @x)`, prop `component`) continua podendo precisar de
`global = true`.

### Import preguiçoso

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

- `import_component(alias)` suspende o handler e devolve `ok, message`; repetir com o
  componente já carregado é sucesso imediato. `import_component(caminho, alias)` dispensa
  a declaração. Arquivo que falta ou não parseia volta como `false, message`.
- `unload_component(alias)` solta markup, estilos e VM; a declaração fica.
- O `glacier check` confere os caminhos e os nomes pedidos; o hot-reload recarrega só o
  que já foi carregado.

### Verdade com tipo

A verdade vem do **tipo** do valor (desde a 0.172, sem opção):

| Valor | Falso quando |
|---|---|
| bool | `false` |
| número | `0` |
| nulo / chave ausente | sempre |
| lista / objeto | vazio |
| texto | **só** `""` (`"0"`, `"false"`, `"null"`, `"[]"`, `"não"` são verdadeiros) |

O tipo acompanha o valor: item e campo de `each`, caminho (`@cfg.ligado`), prop,
`spread`, `default`, `state`, `open_window{ data = … }` e o `value` de um
checkbox/toggle/slider no handler. Um **literal escrito no markup** (`ativo = false`,
`{x|0}`, `default = false`) é bool ou número; num `prop(type = string)` é texto.

No Luau grave o bool, não a palavra: `ctx.aberto = false` (o texto `"false"` **liga**
um `if = @aberto`; o `glacier check` aponta o teste nu numa chave que algum script
grava assim). No Rust: `ctx.set_bool`, `ctx.set_value`, `motor.define_value`.
Repassar o valor do evento (`ctx.set(acao, valor)`) mantém o tipo.

`app(truthy = …)` saiu da API; o `glacier fmt --migrate` tira a linha.

### Botão ocupado

`app(busy_buttons = true, busy_release = toast)`: o botão de um handler suspenso
fica desabilitado, um segundo disparo da mesma ação é descartado, o `type = submit`
é ocupado pelo `on_submit` do form, e o primeiro `toast` da corrotina (ou um
`busy.release()` explícito) libera antes de ela terminar. `spinner(if =
@__busy.salvar)` lê o bool tipado. `busy = false` num nó desliga a guarda dele.

## Responsivo: o tamanho decide o layout

A ordem de uso é `flow` primeiro, `.gss` depois, `if @media` por último: rearranjo
da **mesma árvore** não é motivo para duplicar markup.

### Estrutura no `.gv`

O viewport entra nas expressões pelo prefixo reservado `@media`:

| Escrita | Valor |
|---|---|
| `@media.width` / `@media.height` | viewport em px lógicos |
| `@media.between(a, b)` | bool; `[min, max)` — em 600, `between(0,600)` é falso |
| `@media.is("mobile")` | bool; faixa nomeada de `@breakpoints` |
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
```

Trocar de ramo destrói o estado de widget que não está numa chave (`::value = @x`,
`state { … }`); campo solto em ramo que aparece nos dois lados não é a mesma
instância — dê `key` à instância se ela precisa sobreviver. O `glacier check` acusa
texto cru de `@media.width`/`height` (a comparação extrai o limiar, o texto não),
faixa vazia (`between(a, b)` com `a >= b`), breakpoint não declarado, campo de texto
sem vínculo dentro de ramo que depende do viewport, e chave de contexto chamada
`media` — o prefixo é reservado, como o `app` de `@app.x`.

Fora de comparação, a leitura do tamanho não tem limiar a vigiar, então
redimensionar reavalia a cada pixel. É correto e caro — `text("{@media.width} px")`
num rodapé é o caso bom; num app inteiro, não.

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
mostram o resultado corrigido. Exemplo: [`examples/container`](../examples/container).

### Breakpoints com nome

```gss
@breakpoints {
  mobile: 0 600;
  tablet: 600 1024;
  desktop: 1024;
}
```

Sem o bloco valem esses três. O mesmo conjunto alimenta `@media.is("…")`, o Luau
(`media.is("…")`) e `@media (breakpoint: mobile)`. As faixas são `[min, max)`;
declarar substitui o conjunto inteiro. Nome desconhecido é falso (com aviso no
check).

### Plataforma e área segura

`@media.platform` (e `platform = "desktop"|"web"|"android"` em qualquer nó) decide
o que é **da plataforma**; tamanho decide rearranjo. Um tablet Android e uma janela
estreita no desktop são casos de **tamanho**. No `.gss`, a mesma porta é
`@media (platform: android) { … }`; no Luau, `media.platform`. Não há apelido
`mobile` — os três valores são esses, e `mobile` é nome de breakpoint. O gate é por
omissão: um `platform` que não bate faz o nó **desaparecer** da árvore (como um
`import` ausente), sem aviso.

Em Android, `safearea { … }` reserva os insets reais do sistema — status, navegação
(botões ou gesto), recorte do notch e teclado, atualizados em rotação. `top`,
`right`, `bottom` e `left` **escolhem os lados**: nenhum ligado é nenhum padding.
Fora do Android os insets são zero, então é um container neutro e o mesmo markup
serve as três plataformas. As variáveis de nível (`--safe-top` e companheiras) já
podem ser usadas por `padding: var(--safe-top)` sem declarar nada; uma declaração
sua no `:root` sobrepõe.

## `.gss`

### Dentro de um `.gv`: `style { … }`

```gv
screen {
  resources {
    style {
      .cartao { padding: 12; &:hover { background: var(--hover); } }
    }
    style(global = true) { .titulo { size: 18; } }
  }
}
```

O bloco `style` é **local ao arquivo** (quebra). `style(global = true)` é o opt-out
para o comportamento antigo; `scoped = true` segue aceito, só redundante.

O CSS vai num bloco, lido cru (sem `@nome`, sem escape). O bloco termina no `}` que
equilibra o seu `{`; chaves em comentário ou em string não contam. Um `}` esquecido
é apontado na linha da regra que ficou aberta. A forma antiga, `style """ … """`, é
erro desde a 0.173 (`glacier fmt --migrate` reescreve). O `script` continua em
`""" … """`.

### Folha em arquivo, só para um componente: `link(…, scoped = true)`

```gv
component {
  resources {
    link(rel = stylesheet, href = "calmo.gss", scoped = true)
  }
  text("Olá", class = titulo)
}
```

Um `link(rel = stylesheet)` é **global**. Com `scoped = true` a folha vale só para o
componente ou a tela que a declarou, como um `style { … }`: entra por cima das globais,
enxerga os tokens do `:root` delas e segue a ordem do arquivo em relação aos `style`
vizinhos. O `href` é procurado primeiro ao lado do próprio `.gv` (como o de um `import`)
e depois a partir do diretório de onde o app roda. `style(href = "…", scoped = true)` é
o mesmo.

Um componente importado **não** herda a folha escopada da tela que o usa; ele declara a
dele. Isso inclui um `component(name = X)` escrito no mesmo arquivo. É erro na carga usar
`scoped = true` no `resources` do `app`, em outro `rel` ou junto de `global = true`. Um
`@theme` numa folha escopada é ignorado com aviso.

### O `href` de uma biblioteca: `@nome/…`

`href = "@ui-kit/stat_card.gv"` é um arquivo da biblioteca `ui-kit`, em
`.glacier/libs/ui-kit/` (posta lá pelo `glacier add`). Vale em `link`, `import` e
`style(href)`, e em `require("@ui-kit/formato")` no script. O nome não é interpolado:
`@ui-kit` ali não é uma chave do contexto.

Nos arquivos de uma biblioteca, todo `link(rel = stylesheet)` é escopado e todo nome
importado ou declarado é local, sem precisar escrever. `global = true`, `rel = theme` e
`rel = data` são erro nela.

### Seletores

`.classe`, `#id`, `tag`, `*`, compostos (`row.a`, `.a.b`), `>` (filho), espaço
(descendente), vírgula (lista), `:hover :focus :active :disabled :invalid` (só no
último), `:first-child :last-child :only-child :nth-child(an+b)`, `:not(composto, …)`,
`:is(a, b)`.

`:hover` num ancestral (`.cartao:hover .cartao__titulo`) recolore os filhos quando o
ponteiro está sobre o cartão; `:active` num ancestral (`.cartao:active .cartao__titulo`),
enquanto o botão está apertado sobre ele (0.171). Só o nó que casa o composto do
ancestral tem o ponteiro rastreado — sem regra assim, custo nenhum. O aperto sobre um
widget interativo de dentro (um `button`) é dele, não do ancestral.

Fora, com o motivo no erro: `+`/`~`, `:focus`/`:disabled`/`:invalid` num ancestral
(vêm do widget no desenho), `[attr]` (use classe condicional no `.gv`), `::pseudo`.

### Aninhamento

```gss
.btn {
  padding: 8 15;
  &:hover    { background: var(--hover); }   /* .btn:hover */
  &--primary { background: var(--green); }   /* .btn--primary (BEM) */
  .icone     { size: 12; }                   /* .btn .icone */
}
```

### Propriedades

Layout: `width height padding spacing align_x align_y max_width max_height direction columns`.
Caixa: `background gradient border_radius border_width border_color box_shadow opacity`.
Texto: `color size font font_family bold font_weight font_style line_height text_align`.
Outros: `cursor transition display` (e `hidden`, depreciado).

- Nomes em `snake_case` (os mesmos dos atributos do `.gv`); variáveis `--com-hifen` e
  features de `@media` e `@container` com hífen (sintaxe do CSS).
- `font: mono` é a mono do app (`app(mono_font = "…")`) ou, sem ela, a do sistema.
- `bold`/`font_weight` mudam só o peso da família da regra.
- `line_height: 1.4` (fator) ou `20px`. `box_shadow: x y desfoque cor`.
- `direction: row|column` troca o eixo de um `row`/`column` pela folha; os
  atributos que dependem do eixo não são trocados (`align_x` continua `align_x`).
  `columns: 3` controla um `grid` (o inline vence).
- `letter_spacing` é erro: o iced 0.14 não o desenha.

### Cor

`background` é o fundo e `color` a cor do conteúdo em **todo** widget — o padrão desde a
0.171. `app(gss_color = legacy)` (depreciado, sai numa versão seguinte) volta ao sentido
antigo: o `color` de `button`, `select`, `comboedit` e `menu` é o fundo e o rótulo é
`text_color`. `glacier fmt --migrate-color` converte (o `.gss`, os `style` dos `.gv` e a
cor inline desses quatro) e tira o `gss_color` do `app`.

### Tema

```gss
:root { --bg: #0A0E14; --tx: #E6EDF3; }
@theme { background: var(--bg); text: var(--tx); primary: #58A6FF; success: #3FB950; danger: #F85149; }
```

O `@theme` vence um `link(rel = theme)`, que é ignorado com aviso.

### Modo estrito

`app(gss_strict = true)` (e `glacier check --strict`): propriedade desconhecida é erro.

## Ferramentas

`glacier check` acusa, um por linha, `arquivo:linha: mensagem`; com `--strict`, qualquer achado
reprova, menos o que começa com `dica:`. `glacier check --json` escreve os mesmos achados num
array, sozinho no `stdout`:

```json
[{ "arquivo": "views/app.gv", "linha": 12, "codigo": "forma-depreciada", "gravidade": "aviso",
   "msg": "…", "correcao": { "inicio": 310, "fim": 316, "texto": "salvar()" } }]
```

`codigo` é o nome estável da regra e `gravidade` é `erro`, `aviso` ou `dica`. A `correcao` só
aparece quando a troca é mecânica: troque os **bytes** `inicio..fim` do arquivo por `texto`, do
fim para o começo quando houver várias.

O `check` também pede um nome para o leitor de tela (ver `docs/ACESSIBILIDADE.md`) e sugere
`virtualize` numa coluna de `scrollable` cheia por um `each`.

`glacier check --tipos` escreve `views/scripts/ctx.d.luau`: o `ctx` declarado com o
tipo de cada chave que a árvore conhece — `boolean` do que um `.luau` gravou como
bool, `string` de um `prop(type = string)`, `table` de uma lista, o tipo inteiro do que
foi anotado com `nome: T`, `any` do que só o markup lê. É o que faz o editor saber o que o motor injeta; a reserva
`[string]: any` no fim pode ser tirada para fechar o contrato.

`glacier test --layout [LxA]` mede o layout sem janela, a cada render, e avisa o
nó colapsado; com `--strict` o colapso reprova. Aceita **várias medidas de uma
vez**, separadas por vírgula — é assim que um teste exercita as faixas do
responsivo:

```bash
glacier test --layout 400x800,768x900,1280x820
```

O viewport de cada medida entra no `.gv` também: um `if @media.between(…)` é
avaliado em cada uma das larguras pedidas.

No release, os textos, as expressões e as condições dos `.gv` são compilados
(`glacier_build::compile_views`); no debug, interpretados. O resultado é o mesmo, e
`glacier test --aot` roda os testes sobre o compilado. Ver `glacier docs rust`.

`glacier preview arquivo.gv` desenha uma tela ou um componente num PNG, com o estilo do app e
sem rodar os scripts dele. Com listas (`--size 360x640,1280x820 --locale pt-BR,en`), uma imagem
por combinação. As props e o contexto de exemplo vêm da linha de comando ou de um
`arquivo.preview.json` ao lado. Ver `glacier docs previa`.

`glacier tree arquivo.gv` escreve o que a mesma tela oferece, em texto ou `--json`: papel, nome,
valor e ação de cada nó, o controle sem nome e o que ficou sem área. Serve a quem não vê a janela.

## Formas antigas: erro desde a 0.171

Num arquivo `.gv`, as formas que a 0.170 só avisava são **erro de parse**, com a linha e
a dica do `glacier fmt --migrate`: ação sem parênteses, `:attr = nome`, `class:x = …`,
`{x|padrão}`, `template(if/:for_each)`, `equals =`/`not_equals =`/`one_of =`,
`:for_each` num nó e a expressão composta sem `:` (`disabled = @a && @b`). Seguem só
avisados `@x == "true"` (é uma comparação válida de texto) e o embutido do motor com
alvo entre aspas. Para carregar um app enquanto ele não foi migrado:
`GLACIER_FORMAS_ANTIGAS=aviso` (ou `glacier_ui::gv::set_formas_antigas_erro(false)`).
Os templates embutidos em Rust (`Template::Inline`) não passam pela regra.

## Estabilidade da sintaxe (0.185)

A sintaxe do `.gv` mudou muito entre a 0.150 e a 0.184 — cada mudança veio com
migração, mas um app grande pagava o retrabalho a cada rodada. Desde a 0.185, a
escrita de hoje tem uma régua e uma regra:

- **A régua.** Os `.gv` de `tests/sintaxe_estavel/` (ações, expressões, laço com
  vínculo no item) estão na escrita atual. O teste `sintaxe_estavel` da CI os
  parseia e confere que o `glacier fmt --migrate` não reescreve nada neles. Uma
  mudança que quebre um deles é quebra de sintaxe.
- **A regra.** Quebra de sintaxe só com: (1) uma versão menor **inteira** em que a
  forma velha é aviso do `glacier check`, com a escrita nova na mensagem; (2) o
  `glacier fmt --migrate` reescrevendo a forma velha; (3) nota em **Quebras** no
  CHANGELOG. Só na versão menor seguinte o aviso vira erro de parse.

O que está no período de aviso agora (vira erro na 0.186):

| Aviso do `glacier check` | Escrita nova | `fmt --migrate` |
|---|---|---|
| `NavItem(action = nav_docker)` numa prop `type = action` | `action = nav_docker()` | sim |
| nome solto numa expressão: `t("k", n = contagem)`, `if = aberto`, `:text = ligado ? …`, `if visivel {` | `@contagem`, `@aberto`… | não (o nome pode ser literal; conferir à mão) |

### Vínculo dentro de `each` (0.185)

`::value = @linha.nome` dentro de `each @linhas as linha` grava **no item** da lista:
o motor reescreve o vínculo para `linhas.<i>.nome` (a chave real da lista, a do
`state` da instância quando ela é de um ViewModel) e a escrita entra no JSON da
lista. Vale para `textinput`, `textarea`, `checkbox`/`toggle` e os demais widgets
de `::value`/`::checked`. A lista precisa já estar gravada (o padrão do `state`
semeado na montagem conta); um índice que não existe não grava nada.

### `glacier check --vm-inline <pasta>` (0.185)

O `viewmodel { … }` escrito dentro do `.gv` não é arquivo `.luau`, então o
luau-lsp não o via. `--vm-inline` o escreve em `<pasta>/<caminho do .gv>.vm.luau`,
com as linhas de antes em branco (o erro aponta a linha do `.gv`) e o `require`
relativo reapontado para o arquivo de verdade. Rode o luau-lsp na pasta depois.

### O tipo de cada ViewModel no `ctx.d.luau` (0.185)

`glacier check --tipos` também escreve, para cada ViewModel (arquivo `.vm.luau` ou
`viewmodel { … }`), um `export type <Caminho>Vm` com o `state`, os campos das
stores, os `computed`, as `props` (com o tipo declarado no `.gv`) e `reset`/
`valid`. Anote o parâmetro: `function(vm: ServiceDadosVm)`. O nome vem do caminho
(`service/dados/dados.vm.luau` → `ServiceDadosVm`).
