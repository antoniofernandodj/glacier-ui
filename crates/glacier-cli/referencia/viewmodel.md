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
- **`init(vm)`** roda uma vez por instância, depois de ela aparecer; pode usar `fetch`. É nele que se lê o `storage`: a tabela `state`
  é avaliada à parte, e lá o `storage.get` não acha o que os comandos gravaram.
- **`computed`**: funções puras, lidas por `@nome`. Não gravam nem chamam `fetch`/`confirm`/`toast`.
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
- **O motor só recalcula o que leu.** Um `computed`, um `can` ou um validador roda de novo quando muda uma chave
  que ele leu na última vez.
- **`@can.adicionar`** é o resultado do `can` de um comando, para o markup (`:disabled = !@can.adicionar`).
- **O tipo do `vm`.** `glacier check --tipos` escreve no `ctx.d.luau` um tipo por ViewModel, com `state`, stores,
  `computed` e `props`; o nome vem do caminho (`components/dominios.gv` → `ComponentsDominiosVm`). Anote o parâmetro:
  `run = function(vm: ComponentsDominiosVm)`. Para o luau-lsp ver o corpo inline, `glacier check --vm-inline <pasta>`.
- Uma tela grande se divide em arquivos com `component(scope = parent)`: ver `glacier docs template`.

### O que várias telas leem: `app_store`

O `state` é de uma instância. O que duas telas leem ou gravam (a sessão, os ajustes, uma lista carregada) mora num
**store**: um conjunto nomeado de campos, declarado num módulo, com o padrão de cada um. É o que substitui o `ctx`
global: o campo tem dono, tipo e valor inicial, e um nome errado é erro.

```lua
-- views/scripts/stores.luau: todos os stores do app
--!strict
export type Servico = { id: string, nome: string }

local Stores = {}

Stores.sessao = app_store("sessao", { usuario = "", admin = false })
Stores.servicos = app_store("servicos", {
    lista = json.array({}) :: { Servico },   -- a anotação dá o tipo do item
    carregando = false,
})

-- Para um ViewModel que lê mais de um: os stores têm tipos diferentes, e a lista precisa de `unknown`.
function Stores.of(...: unknown): { unknown }
    return { ... }
end

return table.freeze(Stores)
```

#### `app_store(nome, padroes) -> store`

- **Ler:** `Stores.sessao.usuario`. Sem valor gravado, vem o padrão. Lido dentro de um `computed`, ele o recalcula
  quando muda.
- **Gravar:** `Stores.sessao.set("usuario", "ana")` ou, vários de uma vez,
  `Stores.sessao.set { usuario = "ana", admin = true }`. Com **ponto**, não com `:`. A atribuição
  (`Stores.sessao.usuario = …`) é erro.
- **Voltar ao padrão:** `Stores.sessao.reset("usuario")`, ou `reset()` para todos. `set("usuario", nil)` faz o mesmo;
  na forma de tabela, um `nil` simplesmente não está lá.
- Um campo não declarado é erro ao ler e ao gravar, e um lote com um nome errado não grava nada. `set` e `reset` são
  nomes reservados.
- O padrão de um booleano fica na declaração. `Stores.x.ligado or true` nunca é falso.
- Um store é **de cada janela**. O que outra janela precisa saber vai num `broadcast`, e o `on_broadcast` dela grava
  no próprio store.

**Na tela**, o ViewModel declara de que stores lê, e cada campo vira um derivado de mesmo nome:

```gv
component {
  viewmodel {
    local Stores = require("../scripts/stores")
    return {
      store = Stores.of(Stores.sessao, Stores.servicos),   -- um só: store = Stores.sessao
      commands = {
        sair = function(vm) Stores.sessao.reset() end,
      },
    }
  }
  column {
    textinput(::value = @usuario)                          // grava direto no store
    text("carregando…", if = @carregando)
    text(each = @lista as s, "{s.nome}")
    button("Sair", on_click = sair())
  }
}
```

- Um ViewModel só com `store` é válido. O mesmo nome no `state` e no store é erro; entre dois stores da mesma lista,
  vale o primeiro.
- `::value = @campo` grava no store. No Luau, `vm.campo` é só leitura: grave com `Stores.x.set`.
- **Uma lista ou tabela se lê do store, não do `vm`.** `Stores.servicos.lista` é a tabela; `vm.lista` é o **texto
  JSON** dela, que é o que faz o derivado não mudar a cada passada. O markup lê os dois do mesmo jeito.
- **Para mudar uma lista, grave uma cópia.** Sem nada gravado, o que se lê é a própria tabela do padrão, e um
  `table.insert` nela muda o padrão. O `table.clone` recusa uma lista do contexto; o `table.move` copia:

  ```lua
  local atual = Stores.servicos.lista
  local nova = table.move(atual, 1, #atual, 1, json.array({}) :: { Servico })
  table.insert(nova, servico)
  Stores.servicos.set("lista", nova)
  ```
- Pela mesma razão, um `computed` que devolve tabela nunca assenta. Devolva `json.encode(json.array(t))`, ou ponha a
  lista pronta no `state` ou no store.

#### `app_reset()`

Fim de sessão: todos os stores voltam ao padrão, o `state` de cada ViewModel some, as consultas em voo são canceladas
e o `init` de cada ViewModel roda de novo na próxima montagem. O que precisa sobreviver (o tema, o servidor escolhido)
se grava logo depois da chamada.

**Garantir que nada volte ao `ctx`:** `glacier check --sem-ctx` acusa todo uso de `ctx` no Luau das telas e toda chave
do markup que não é prop, `state`, campo de ViewModel ou store, nem variável de `each`. Exemplo completo: o preset
`completo` (`glacier new app -p completo`).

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
segunda instância montada. Exemplo completo em `examples/viewmodel/`.

Um store se testa por `tela:store("sessao")` (ou `vm:store("sessao")`), com `:get(campo)`, `:set(campo, valor)` e
`:reset()`; `new({ stores = { sessao = { usuario = "ana" } } })` o semeia antes do `init`.

Uma consulta se testa sem rede: `vm:resolve("produtos", dados)` e `vm:reject("produtos", "HTTP 500")` fazem o papel
da resposta, e `vm:reload("produtos")` é o botão. Exemplo com servidor local em `examples/consulta/`.
