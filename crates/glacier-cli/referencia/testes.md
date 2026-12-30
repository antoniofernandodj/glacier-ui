### Testes (`glacier test`)

Arquivos `*.test.luau` (ou `*_test.luau`) em `tests/` ou `views/` rodam com
`glacier test`; `glacier test tests/x.test.luau` roda um só, `-t trecho` filtra
pelo nome do teste. O app sobe em modo de teste (sem janela), então os testes
enxergam os globais do motor e as extensões Rust do app. Cada preset já traz um
`tests/*.test.luau` pequeno: copie o formato dele. Release e pastas extras do
`require` se fixam em `test` no `glacier.jsonc`.

**Um teste é uma função global `test_*`**, descoberta pelo nome e rodada na ordem
do arquivo. As asserções são `assert_*(obtido, esperado)`. O comentário `---`
logo acima da função é a documentação do teste:

```lua
--- Incrementar soma um e não avisa ninguém.
--- (A segunda linha só aparece quando o teste falha, ou com `-vv`.)
function test_incrementa()
    local tela = new()                    -- views/app.gv, com o `init` do script já rodado
    tela:click({ text = "Somar" })        -- o que o clique no botão faz
    local vm = tela:vm("Contador")        -- a 1ª instância; ("Contador", 2) é a segunda
    assert_eq(vm:get("n"), 1)             -- com o tipo do `state`
    vm:call("incrementar")                -- o comando direto; se ele falha, LANÇA o erro
    assert_true(tela:has("zerar"))        -- há um nó com a classe `zerar`
    assert_has_text(tela, "1")            -- o que a tela mostra
    assert_eq(tela:toasts(), {})
end

function test_modulo_puro()
    local fmt = require("util/fmt")
    assert_eq(fmt.bytes(2048), "2 KB")
    assert_fails(function() fmt.bytes(nil) end, "nil")
end
```

| asserção | passa quando |
|---|---|
| `assert_eq(a, b)` / `assert_ne(a, b)` | `a` é (não é) igual a `b`, comparando tabelas por conteúdo |
| `assert_nil(v)` / `assert_not_nil(v)` | `v` é (não é) `nil` |
| `assert_true(v)` / `assert_false(v)` | `v` é verdadeiro / falso (só `nil` e `false` são falsos) |
| `assert_has(t, x)` | a tabela contém `x`, ou a string contém o trecho `x` |
| `assert_match(s, padrão)` | a string casa com o padrão Luau |
| `assert_fails(fn, trecho?)` | `fn` lança, e a mensagem contém o trecho |
| `assert_complete(tela, esperadas?)` | `tela:missing()` é **exatamente** `esperadas` (padrão `{}`) |
| `assert_renders(caminho)` | o app/tela carrega com **todos** os `import`s e a tela inicial avalia |
| `assert_has_text(tela, t)` / `assert_no_text(tela, t)` | há (não há) um `text` **visível** com esse conteúdo exato |
| `assert_has_button(tela, r)` / `assert_no_button(tela, r)` | idem, para o rótulo de um `button` |
| `fail(msg)` | nunca: falha o teste |

- **`each(casos, fn)`** roda `fn` em cada linha de uma tabela; a falha diz **qual**
  linha foi (`caso #2 { 2, 9 }`):

  ```lua
  function test_rotulo_de_recorrencia()
      each({
          { nil,                    "manual" },
          { { IntervalHours = 6 },  "a cada 6h" },
      }, function(entrada, esperado)
          assert_eq(Jobs.recurrence_label(entrada), esperado)
      end)
  end
  ```

- **`setup()`**, se existir, roda antes de cada `test_*` do arquivo.
- **`grupo__caso`**: o que vem antes de `__` no nome é o grupo
  (`test_nav__abas_gravam_a_chave` aparece como `nav › abas gravam a chave`).
- Um helper **não** começa com `test_` (seria executado como teste). Definir o
  mesmo `test_x` duas vezes é avisado: só a última roda.

**Verbosidade e logs.** O `print` e o `console.*` de dentro de um teste aparecem
por padrão, sob o nome do teste que os escreveu.

| flag | mostra |
|---|---|
| (nenhuma) | uma linha por arquivo (`N ✓  M ✗`); cada falha por inteiro |
| `-v` | o nome de cada teste, `✓`/`✗` |
| `-vv` | + a documentação (primeiro parágrafo do `---`) de cada teste |
| `-vvv` | + o tempo de cada teste e o stacktrace das falhas |
| `-s` | esconde os logs (`print`, `console.*`) |

As letras se combinam: `glacier test -svvv` é "sem logs, com tudo o mais".

Uma falha **sempre** mostra, qualquer que seja o nível, a linha do teste, a
documentação inteira e o que a asserção viu:

```
  ✗ filtrar deixa so o trecho   tests/itens.test.luau:12
      Filtrar por "API" deixa só o serviço que contém o trecho.

      assert_eq (linha 15)
        obtido:   { "api-gateway", "fila-jobs" }
        esperado: { "api-gateway" }
```

#### `new(caminho?, opções?) -> tela`

Abre a tela como o app a abre: carrega o arquivo (`views/app.gv`, se faltar), dá o tamanho da
janela, semeia e roda o `init` do script dela, se houver um.

```lua
new()                                                  -- views/app.gv
new({ viewport = { 390, 844 } })                       -- num celular
new("views/detalhe.gv", { stores = { sessao = { usuario = "ana" } } })
```

| opção | o que faz |
|---|---|
| `viewport` | `{ largura, altura }` da janela, para as `@media` e o `@container` |
| `stores` | campos de `app_store` gravados **antes** do `init`: `{ nome = { campo = valor } }` |
| `data` | chaves que a tela já encontra, como o `data` do `open_window` |
| `init = false` | não roda o `init`: o teste o chama com `tela:call("init")` quando quiser |

Uma opção com o nome errado é erro. `component(caminho, data?)` é a forma crua, que só carrega:
nem `init`, nem tamanho.

#### `tela:has(consulta)`, `:count`, `:find`, `:find_all`

As quatro procuram na tela avaliada, com a mesma consulta. O caso comum é um texto: `"aba"` é a
**classe**, `"#raiz"` é o **id**. A tabela aceita `kind`, `text`, `class`, `id`, `role` e `name`,
e todo campo dado precisa casar.

```lua
assert_true(tela:has("aba"))
assert_eq(tela:count("cartao"), 3)
tela:find({ kind = "button", text = "Exportar" })     -- o 1º nó, ou nil
tela:find_all("cartao")                               -- todos
```

#### `tela:click(consulta)`

Faz o que o clique no primeiro nó achado faria: a ação do `on_click` (ou do `on_press` de uma
caixa), com os argumentos, no comando da instância a que ele pertence. Lança se não há nó, se ele
está desabilitado ou se não tem ação.

```lua
tela:click("salvar")
tela:click({ class = "aba", text = "Filmes" })
```

#### `tela:store(nome) -> store`

O `app_store` da tela, com `:get(campo)`, `:set(campo, valor)`, `:set({ … })` e
`:reset(campo?)`. `vm:store(nome)` é o mesmo, para um teste de `viewmodel_test`.

```lua
tela:store("sessao"):set("usuario", "ana")
assert_eq(tela:store("carrinho"):get("itens"), { { id = 1 } })
```

#### `tela:call(função, …)`

Chama uma **função global** do script da tela, como o motor faria (`init`, `on_back`,
`on_broadcast`). Um texto só é o valor de um evento; com vários argumentos, cada um chega com o
seu tipo: `tela:call("on_broadcast", "salvou", { id = 7 })`. Um comando é do ViewModel:
`tela:vm("Lista"):call("remover", 7)`.

**Dados de exemplo são tabelas, não JSON em string.** O `vm:set`, o `store:set` e as opções do
`new` aceitam o mesmo que um script: texto, número, booleano e **tabela**. Lista vazia:
`json.array({})` (um `{}` sozinho é objeto). Um valor que não cabe (uma função) falha o teste em
vez de sumir.

**`tela:eval(código)` roda um trecho Luau dentro da VM do componente.** Cada
tela tem a **sua** VM, separada da do arquivo de teste: um
`require("state")` do teste devolve outra tabela, diferente da que os handlers
usam. O `eval` entra na VM certa — mesmos stores, mesmos globais, e o `require`
devolve o **mesmo** módulo (o cache é por arquivo) — e é como um teste injeta o
que o handler consome e que não alcança de fora, tipicamente um cliente de rede
falso:

```lua
local function com_api(): TestComponent
    local tela = new({ stores = { sessao = { usuario = "ana" } } })
    -- O `require` aqui é o da VM da tela, não o do teste.
    tela:eval([[
        local State = require("state")
        State.enviados = {}
        State.api = { rpc_checked = function(_, cmd)
            table.insert(State.enviados, next(cmd))
            return true, { DeployBatch = {} }
        end }
    ]])
    return tela
end
```

O que o trecho **devolve** volta ao teste com o tipo, tabela inclusive:
`assert_eq(tela:eval('return require("state").enviados'), { "Listar" })`. Um erro no trecho lança no teste, com o prefixo `eval:`. Como um handler, o trecho **pode
suspender** (e então para ali, como no resto do harness).

**`tela:answer(valor)` responde o diálogo em que o handler suspendeu.** Um
handler que chama `confirm{}`, `prompt{}` ou `open_dialog(…)` **para** ali; o
teste olha o que ficou pronto até aí (o estado, o que *não* foi enviado
ainda) e então responde, e o handler continua de onde parou:

```lua
function test_aceitar_deploya_com_dependencias()
    local tela = com_api()
    tela:click({ text = "Publicar" })         -- o comando para em open_dialog("deploy_plan")
    assert_eq(enviados(tela), "DeployWithDependenciesPlan")   -- nada deployado ainda
    tela:answer("aceitar")                    -- o `value` do choice clicado
    assert_eq(enviados(tela), "DeployWithDependenciesPlan,DeployWithDependencies")
end
```

| `answer(...)` | equivale a | o handler recebe |
|---|---|---|
| `"aceitar"` | clicar o `choice(value = aceitar)` / digitar num `prompt` | a string |
| `nil` | rejeitar, clicar no fundo, desistir | `nil` |
| `true` / `false` | os botões de um `confirm{}` | o booleano |

Sem diálogo pendente, `answer` **lança** (o handler não suspendeu em lugar
nenhum); um valor de outro tipo também. Se o handler retomado abre **outro**
diálogo, ele fica pendente para o próximo `answer`. O harness não renderiza o
diálogo: ele responde pelo valor, sem conferir qual botão o produziria — isso é o
contrato do `dialog`/`choice`, testado no motor.

**`tela:missing()` é o teste que pega a tela vazia.** Um comando que escreve
`vm.total` passa em todo teste de comando, e o `.gv` que lê `{totall}` aparece
vazio, sem erro. `missing()` carrega o template como o motor o carrega, avalia
contra o estado de agora e devolve as chaves que o **markup lê e ninguém
publicou** (`{chave}`, `@chave`, `if`, `each`, `::value`). Afirme a lista inteira
com `assert_complete`:

```lua
function test_toda_chave_que_a_tela_le_e_publicada()
    assert_complete(new())
end
```

Nem toda ausência é bug: `{k|padrão}` e `if="{erro_nome}"` leem chaves que só
passam a existir depois (o valor padrão; o erro que o `form` publica ao
enviar). Essas se **nomeiam** no `assert_complete(tela, { "erro_nome" })`, com um
comentário dizendo por quê — o que sobrar é a falha, e ela diz quais chaves
sobraram e quais faltaram. Fica de fora o que o motor publica sozinho (`__*`) e
as variáveis locais de um `each`. `missing()` só olha as
chaves; o que a tela **mostra** e o estilo declarado se conferem pela árvore
avaliada (abaixo). O que nenhum teste alcançava era a **geometria real** (a
largura que um `fill` dentro de um pai `shrink` acaba ocupando): desde 0.169,
`glacier test --layout` mede o layout sem janela a cada `:render()` e acusa
todo nó com área zero (`--strict` reprova); o desenho pixel a pixel continua
sendo com `make run`, ou numa imagem com `glacier preview` (`glacier docs previa`).

**A árvore avaliada.** `assert_renders("views/app.gv")` falha com a mensagem do
parser (arquivo e linha) se **qualquer** view importada estiver quebrada, mesmo
uma que nenhum outro teste carrega. Para olhar o que a tela *mostra*:

```lua
local tela = new("views/exportar.gv", { data = { servico = "api" } })

tela:texts()      -- { "Exportar serviço", "api" }  — só os visíveis, em ordem
tela:buttons()    -- { "Cancelar", "Exportar" }
local b = tela:find({ kind = "button", text = "Exportar" })   -- 1º que casa, ou nil
b.attrs.on_click  -- "exportar"
tela:find_all("card")                   -- todos
tela:find({ role = "button", name = "Salvar" })   -- pelo que o leitor de tela anuncia
tela:render()     -- a árvore inteira, aninhada
```

Um nó é `{ kind, text, class, id, hidden, attrs, style, children }`. `attrs` é o
que o autor escreveu e o widget usa (`on_click`, `value_var`, `checked_var`,
`placeholder`, `source`, `disabled`), com `{chave}` já resolvido; `style` são as
propriedades **depois** de seletor, combinador e `@media` (`width`, `padding`,
`background`, `color`, `size`…). Um campo ausente é `nil`. Nó `hidden` leva a
subárvore junto em `texts()`/`buttons()`.

Para conferir o estilo numa largura, mude o viewport (padrão: o do motor) e leia
o estilo de volta — cada chamada reavalia a tela do zero:

```lua
tela:set_viewport(400, 800)
assert_eq(tela:style(tela:find("#nav")).width, "100")   -- ou tela:style("nav")
```

Não confere pixels, fontes nem posição.

`require` num teste também enxerga `views/scripts` e `views/`. O `fetch` não é
resolvido: o handler para na suspensão. Um diálogo (`confirm`, `prompt`,
`open_dialog`) também para o handler, mas se responde com `tela:answer(valor)`.
