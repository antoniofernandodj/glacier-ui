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

`viewmodel_test` aceita o `.gv` com o ViewModel inline ou o `.vm.luau`. `vm` também tem `:set_prop`, `:can`, `:answer` e `:toasts`. Numa tela, `component(app):vm("Dominios", 2)` devolve a
segunda instância montada. Exemplo completo em `examples/viewmodel/`.

Uma consulta se testa sem rede: `vm:resolve("produtos", dados)` e `vm:reject("produtos", "HTTP 500")` fazem o papel
da resposta, e `vm:reload("produtos")` é o botão. Exemplo com servidor local em `examples/consulta/`.
