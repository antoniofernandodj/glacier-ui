## Como escrever os scripts

O motor não importa o seu script nem instancia nada dele: ele carrega o arquivo
e depois **procura funções globais pelo nome**. Isso decide quase tudo sobre
como um script é escrito.

### A forma de um handler

```lua
--!strict
--!nolint FunctionUnused
-- (sem isto, o lsp acusa todo handler como código morto)

-- HANDLER: global, porque é o motor que chama, pelo nome da ação.
function salvar(): ()
    ctx.status = "salvo"
end

-- AUXILIAR: local, porque só este arquivo usa.
local function normalizar(t: string): string
    local sem_espaco = string.gsub(t, "^%s+", "")   -- gsub devolve DOIS valores
    return string.lower(sem_espaco)
end
```

**O erro mais comum, e ele é silencioso:** escrever `local function salvar()`.
O motor não acha a função, cai no passo 5 do ciclo de ações e grava
`ctx.salvar = …` (ou nada, se a ação não trouxer valor). O botão não faz nada,
e não há erro nenhum. Handler é `function nome()`; auxiliar é
`local function nome()`.

O `--!nolint FunctionUnused` existe porque o luau-lsp não enxerga a chamada
vinda do motor e reportaria todos os handlers como não usados — é o único aviso
falso que um projeto novo produz. Ele precisa ficar **sozinho na linha**: um
comentário depois dele (`--!nolint FunctionUnused -- porque…`) é lido como parte
do nome da regra, a diretiva deixa de valer e os avisos voltam.

**Ação com argumentos.** `on_click = nome(args)` entrega os argumentos ao
handler, separados e tipados: o literal chega com o tipo (`true` é booleano,
`3` é número), o que vem de uma chave chega como texto:

```gv
button("Exportar", on_click = exportar(@item.key, true))
button("CPU +10", on_click = ajusta_cpu(10))
button("↔", on_click = window.resize("nw"))   // embutido na forma de chamada
```

```lua
function exportar(chave: string, incluir_logs: boolean): ()
    -- chave é o valor de item.key (texto); incluir_logs é true (booleano)
end
```

A forma antiga `on_click = exportar:@id` (um argumento texto depois do `:`)
está depreciada — o `glacier fmt --migrate` a reescreve. Os prefixos do motor
(`window:drag`, `dialog:config`, `clipboard:{chave}`…) continuam valendo como
estão.

### `init` roda no registro, não ao aparecer a tela

```lua
function init(): ()
    ctx.view = "home"
    publicar()
end
```

`init` roda quando o componente é **registrado**, uma vez. Quando isso acontece
depende de quem registra:

- **Telas de um `app`** são registradas sob demanda: a `initial` no start, as
  outras na primeira navegação até elas (ou no `open_window`). O `init` de uma
  tela que ninguém abriu **não** roda.
- **Telas registradas à mão no `.main(|motor| …)`** rodam o `init` no start,
  todas, mesmo as que ninguém abriu ainda.
- Navegar de volta para uma tela **não** roda o `init` dela de novo. O que
  precisa acontecer toda vez que a tela aparece vai em `on_enter` (ver "Ciclo
  de vida"), não no `init`.

Semear no `init` toda chave que o markup lê é o hábito que evita telas com
buracos: um `{total}` que ninguém escreveu renderiza vazio, sem aviso.

`fetch`, `after` e `every` chamados no `init` **rodam**, mas só começam quando a janela
abre (o `init` roda ao registrar, antes de haver um loop de tarefas). O `fetch`
suspende o `init` até a resposta chegar; o que foi escrito no `ctx` antes dele já está
na tela. Carregar um arquivo de texto serve igual a uma API: `fetch("file://caminho")`
devolve o conteúdo no `res.body`.

### Ler e escrever o contexto

```lua
-- LER: o tipo que o SCRIPT gravou (number, boolean, tabela); texto se a chave veio
-- do markup, de um widget sem tipo ou de uma string; `nil` se nunca foi escrita.
local busca = ctx.busca or ""                 -- o `or ""` não é paranoia
local n     = tonumber(ctx.total) or 0        -- number se você o gravou; `tonumber`
                                              -- cobre o que veio do markup como texto

-- ESCREVER: texto, número, booleano ou tabela (o motor serializa).
ctx.total  = 12                                -- o markup lê "12"; você lê 12
ctx.itens  = json.encode(json.array(linhas))   -- a forma que os widgets leem
ctx.status = nil                               -- REMOVE a chave
```

Três coisas que mordem:

1. **Chave nunca escrita é `nil`, não `""`.** `string.lower(ctx.busca)` estoura
   se ninguém escreveu `busca`. Use `ctx.busca or ""`, ou semeie no `init`.
2. **Gravar `nil` apaga a chave** — e é assim que se desliga uma flag. Combina
   com o teste de verdade do markup: chave ausente, `""`, o bool `false` e o
   número `0` são falsos para um `if=` sem comparador — o **texto** `"false"` ou
   `"0"` não é.
3. **`json.array(t)` antes de encodar lista.** Sem ele, uma lista vazia vira
   `{}` (objeto) em vez de `[]`, e o widget de coleção não acha itens.

### Os dois ganchos opcionais

Além do `init` e dos seus handlers, o motor procura mais dois nomes — os dois
opcionais:

```lua
-- Chamado quando QUALQUER script deste componente estoura.
function on_error(msg: string): ()
    ctx.status = "erro interno"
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
function buscar(): ()
    ctx.status = "buscando…"        -- pinta ANTES de suspender: a tela atualiza
    local res = fetch(url)          -- a janela continua viva aqui
    ctx.status = if res.ok then "" else `falhou: {res.error}`
end
```

Duas regras práticas:

- **Escreva o estado "carregando" antes da chamada** e o resultado depois. Entre
  as duas, o usuário vê a tela normalmente e pode clicar em outras coisas.
- **Proteja contra a segunda chamada**, porque ela pode acontecer: um clique
  duplo no botão dispara dois `fetch`. Com `app(busy_buttons = true)` o motor
  faz isso por você (abaixo); sem ele, uma flag no módulo resolve —
  `if State.carregando then return end`.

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
- Não escreva `disabled = @busy_x` à mão: `glacier fmt --migrate` o tira.

### Módulos, e onde o estado tipado mora

`require` usa caminho relativo ao arquivo, sem extensão:

```lua
local Itens = require("models/itens")    -- views/scripts/models/itens.luau
local Nav = require("handlers/nav")      -- views/scripts/handlers/nav.luau
local Fmt = require("@ui-kit/formato")   -- de uma biblioteca (`glacier add`)
```

Um módulo devolve uma tabela (`return Dados`), e é onde ficam o estado tipado e
as funções que você chama de outros arquivos. Os **handlers continuam globais**,
mesmo dentro de um módulo — a tabela é para o seu código, os globais são para o
motor:

```lua
local Dados = {}

function Dados.publicar(): ()  …  end   -- chamada por outros arquivos
function alternar_item(id: string): () … end  -- chamada pelo MOTOR (on_click)

return Dados
```

### Hot-reload não cobre `.luau`

Salvar um `.gv`, um `.gss`, o `theme.json` ou um `link(rel = data)` aplica com
o app aberto. **Mudança em script pede reiniciar** — o motor troca a árvore do
template no lugar, mas não recria a VM do Luau nem roda o `init` de novo.

Se uma alteração de comportamento "não fez efeito", esta é a primeira coisa a
conferir.
