## Como escrever os scripts

O motor não importa o seu script nem instancia nada dele: ele carrega o arquivo
e depois **procura funções globais pelo nome**. Isso decide quase tudo sobre
como um script é escrito.

### Onde vai cada código

| o código é… | mora em |
|---|---|
| a reação a um clique, a um campo, a uma escolha | um **comando** do ViewModel do componente |
| dados e regras (rede, contas, arquivos) | um módulo em `views/scripts/models/` |
| o que várias telas leem | um `app_store`, em `views/scripts/stores.luau` |
| um gancho do motor (`init`, `on_enter`, `on_back`, `on_broadcast`, `on_error`, `on_theme_change`) | o `script` da tela, como função global |

O ViewModel está em `glacier docs viewmodel`. O script da tela existe pelos ganchos, e num app em MVVM
costuma ter só eles:

```lua
--!strict
--!nolint FunctionUnused
-- (sem isto, o lsp acusa todo gancho como código morto)
local Stores = require("stores")
local Servicos = require("models/servicos")

-- GANCHO: global, porque é o motor que chama, pelo nome.
function init(): ()
    Stores.servicos.set("lista", Servicos.listar())
end

function on_back(): boolean
    if Stores.navegacao.painel == "" then
        return false            -- nada a fechar: o motor sai do app
    end
    Stores.navegacao.set("painel", "")
    return true
end
```

O `--!nolint FunctionUnused` existe porque o luau-lsp não enxerga a chamada
vinda do motor. Ele precisa ficar **sozinho na linha**: um comentário depois dele
(`--!nolint FunctionUnused -- porque…`) é lido como parte do nome da regra, a
diretiva deixa de valer e os avisos voltam.

### Quem atende uma ação

`on_click = salvar()` procura o comando `salvar` do ViewModel do componente e,
se não houver, uma **função global** `salvar` no script da tela. Essa segunda
forma, o *handler global*, ainda vale, e é a que uma `screen` sem componente usa:

```lua
function salvar(): ()                       -- HANDLER: global, chamado pelo motor
    toast("salvo")
end

local function normalizar(t: string): string   -- AUXILIAR: local
    local sem_espaco = string.gsub(t, "^%s+", "")   -- gsub devolve DOIS valores
    return string.lower(sem_espaco)
end
```

**O erro mais comum, e ele é silencioso:** escrever `local function salvar()`.
O motor não acha a função e o botão não faz nada, sem erro nenhum (se a ação
trouxer um valor, ele é gravado numa chave `salvar`).

**Ação com argumentos.** `on_click = nome(args)` entrega os argumentos ao
comando ou ao handler, separados e tipados: o literal chega com o tipo (`true` é
booleano, `3` é número), o que vem de uma chave chega como texto:

```gv
button("Exportar", on_click = exportar(@item.key, true))
button("CPU +10", on_click = ajusta_cpu(10))
button("↔", on_click = window.resize("nw"))   // embutido na forma de chamada
```

```lua
commands = {
  exportar = function(vm: ItensVm, chave: string, incluir_logs: boolean)
    -- chave é o valor de item.key (texto); incluir_logs é true (booleano)
  end,
}
```

A forma antiga `on_click = exportar:@id` (um argumento texto depois do `:`)
está depreciada — o `glacier fmt --migrate` a reescreve. Os prefixos do motor
(`window:drag`, `dialog:config`, `clipboard:{chave}`…) continuam valendo como
estão.

### `init` roda no registro, não ao aparecer a tela

```lua
function init(): ()
    Stores.navegacao.set("view", "home")
end
```

O `init(vm)` de um **ViewModel** é outro: roda uma vez por instância, depois de ela
aparecer. O global, do script da tela, roda quando a tela é **registrada**, uma vez. Quando isso acontece
depende de quem registra:

- **Telas de um `app`** são registradas sob demanda: a `initial` no start, as
  outras na primeira navegação até elas (ou no `open_window`). O `init` de uma
  tela que ninguém abriu **não** roda.
- **Telas registradas à mão no `.main(|motor| …)`** rodam o `init` no start,
  todas, mesmo as que ninguém abriu ainda.
- Navegar de volta para uma tela **não** roda o `init` dela de novo. O que
  precisa acontecer toda vez que a tela aparece vai em `on_enter` (ver "Ciclo
  de vida"), não no `init`.

O valor inicial de cada campo mora na declaração (o `state` do ViewModel, o padrão
do store), não no `init`: uma chave que ninguém escreveu renderiza vazio, sem aviso.

`fetch`, `after` e `every` chamados no `init` **rodam**, mas só começam quando a janela
abre (o `init` roda ao registrar, antes de haver um loop de tarefas). O `fetch`
suspende o `init` até a resposta chegar; o que foi gravado antes dele já está na
tela. Carregar um arquivo de texto serve igual a uma API: `fetch("file://caminho")`
devolve o conteúdo no `res.body`.

### Tipos, listas e `nil`

O que o Luau grava volta com o mesmo tipo (número, booleano, tabela); o markup
mostra o texto. Três coisas que mordem:

1. **Grave o booleano, não o texto.** `vm.aberto = false` desliga um `if = @aberto`;
   `"false"` e `"0"` são textos cheios, e **ligam**.
2. **`json.array(t)` numa lista.** Sem ele, uma lista vazia vira `{}` (objeto) em
   vez de `[]`, e o widget de coleção não acha itens.
3. **Uma lista se altera e se grava de novo**: `vm.itens = lista`, `Stores.x.set("itens", lista)`.

Um campo não declarado no `state` ou no store é erro na hora, com o nome mais
próximo na mensagem.

**O `ctx`.** Por baixo, tudo mora num dicionário por janela, e o script o alcança
como `ctx`: `ctx.busca = "x"` grava, `ctx.busca` lê (`nil` se ninguém gravou),
`ctx.busca = nil` apaga. É a forma de antes dos stores, e continua valendo para um
app que já a usa. Num app novo ela perde o que a declaração dá (dono, tipo, valor
inicial, erro no nome trocado), e o `glacier check --sem-ctx` a acusa. O que ainda
se lê de lá são as chaves do próprio motor, e do markup: `@__data_dir`, `@__locale`,
`@__route.id`. Passe-as ao comando como argumento.

### Os dois ganchos opcionais

Além do `init` e dos seus handlers, o motor procura mais dois nomes — os dois
opcionais:

```lua
-- Chamado quando QUALQUER script deste componente estoura.
function on_error(msg: string): ()
    toast { message = "Algo deu errado", kind = "error" }
end

-- Chamado quando outra janela fez `broadcast("evento", carga)`.
function on_broadcast(evento: string, carga: string): ()
    if evento == "config_mudou" then recarregar() end
end
```

### Quando um script quebra

O app **não** morre. O motor sempre escreve o erro no terminal (com o nome do
componente e da função) e, além disso:

- se você definiu `on_error`, chama ele;
- senão, mostra um **toast de erro** na tela.

Isso é a rede de segurança, não o método de trabalho: rode `make luau` (o
type-check do luau-lsp) antes de considerar um script pronto. Para inspecionar
algo no meio da execução, `print(...)` vai para o terminal como em Lua comum.

### O que suspende, e o que isso significa

`fetch`, `confirm`, `prompt`, `pick_color`, `open_file` e afins **suspendem**: o
motor pausa a corrotina do script e a retoma quando a resposta chega. O código
parece síncrono e a janela continua respondendo:

```lua
buscar = function(vm: BuscaVm)
    vm.status = "buscando…"         -- pinta ANTES de suspender: a tela atualiza
    local res = fetch(url)          -- a janela continua viva aqui
    vm.status = if res.ok then "" else `falhou: {res.error}`
end,
```

Uma leitura que só depende de campos não precisa disso: é uma `queries` do
ViewModel, que já traz `status`, erro e o cancelamento da resposta velha.

Duas regras práticas:

- **Escreva o estado "carregando" antes da chamada** e o resultado depois. Entre
  as duas, o usuário vê a tela normalmente e pode clicar em outras coisas.
- **Proteja contra a segunda chamada**, porque ela pode acontecer: um clique
  duplo no botão dispara dois `fetch`. Com `app(busy_buttons = true)` o motor
  faz isso por você (abaixo); sem ele, uma flag no módulo resolve —
  `if vm.carregando then return end`.

Já `progress{}` **não** suspende: ele acompanha um trabalho que continua. Você
abre, vai chamando `progress_set(n)` e fecha com `progress_close()`.

### Botão ocupado automático

Com `app(busy_buttons = true)`, todo `button` com `on_click` fica
**desabilitado enquanto o handler do próprio clique está suspenso** — num
`fetch`, num `confirm`, num `open_file`. O clique duplo que disparava dois
`fetch` deixa de existir sem uma linha de script:

```gv
app(id = meu-app, busy_buttons = true, busy_release = toast) { … }

button("Salvar", on_click = salvar())          // desabilita sozinho durante o salvar
button("Baixar", on_click = baixar(@url))      // o nome do handler é o que vem antes do (
button("Sempre ativo", on_click = salvar(), busy = false)  // desliga num nó
form(on_submit = criar()) {
  button("Criar", type = submit)               // ocupado pelo on_submit do form
}
```

- O motor grava a chave **`__busy.<handler>`** (`true`/`false`) enquanto a
  corrotina vive — o script pode lê-la para um spinner ou um texto de estado.
- `busy = false` desliga num nó; `busy = @x` (ou uma expressão) manda mais que
  o automático.
- Botões que chamam o **mesmo** handler ficam ocupados juntos — é a mesma
  ação em curso.
- Um segundo clique na mesma ação enquanto ela roda é **descartado** (não só
  desenhado como desabilitado).
- O botão volta ao normal quando o handler termina, com sucesso ou erro — ou
  antes: no primeiro `toast` da ação com `busy_release = toast`, ou quando o
  handler chama `busy.release()` (a resposta chegou; o resto é releitura).
- Num ViewModel a trava é por instância e comando: `@busy.salvar`.
- Não escreva `disabled = @busy_x` à mão: `glacier fmt --migrate` o tira.

### Módulos, e onde o estado tipado mora

`require` usa caminho relativo ao arquivo, sem extensão:

```lua
local Itens = require("models/itens")    -- views/scripts/models/itens.luau
local Stores = require("stores")         -- views/scripts/stores.luau
local Fmt = require("@ui-kit/formato")   -- de uma biblioteca (`glacier add`)
```

Um módulo devolve uma tabela (`return Itens`), e é onde ficam os dados tipados e
as funções chamadas de outros arquivos. Um model não escreve na tela, não abre
toast nem diálogo: devolve o resultado, e o comando decide o que mostrar.

```lua
local Itens = {}
function Itens.salvar(item: Item): (boolean, string?) … end
return Itens
```

### Hot-reload não cobre `.luau`

Salvar um `.gv`, um `.gss`, o `theme.json` ou um `link(rel = data)` aplica com
o app aberto. **Mudança em script pede reiniciar** — o motor troca a árvore do
template no lugar, mas não recria a VM do Luau nem roda o `init` de novo.

Se uma alteração de comportamento "não fez efeito", esta é a primeira coisa a
conferir.
