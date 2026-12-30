### Estrutura de template

Estas não desenham nada — decidem o que existe.

**Condicional.** A expressão (gramática em "Condicional e repetição: duas
formas, uma semântica") vale no bloco e no atributo curto, em **qualquer** tag:

| forma | testa |
|---|---|
| `if = @erro` / `if @erro { … }` | verdade do tipo: falso é `false`, `0`, ausente, lista/objeto vazio e o texto `""` |
| `if = @aba == "rede"` | igualdade (número dos dois lados compara como número: `"1.0" == 1`) |
| `if = @estado != "ok"` | diferença |
| `if = @papel in ["admin", "editor"]` | pertence à lista (literal, array JSON da chave ou texto separado por vírgula/espaço) |
| `if = @itens is empty` / `is not empty` | ausente, `null`, `""`, lista ou objeto vazio |
| `if = @a && !@b` | combina (`&&`, `||`, `!`, ternário) |
| `platform="desktop"` | `desktop`, `web` ou `android` — não são nomes de sistema operacional |

`else_if` e `else` encadeiam com o `if` **imediatamente anterior**, no mesmo
nível — no bloco e na forma curta. Na curta, um irmão sem `if =` no meio é
**erro de parse** (antes mudava o sentido em silêncio):

```gv
if @estado == "ok" {
  text("no ar", class = ok)
}
else if @estado == "lento" {
  text("lento", class = alerta)
}
else {
  text("fora", class = erro)
}
```

Uma escada que não casa nenhum ramo não é erro — é um buraco na tela, sem aviso.
Termine sempre com um `else` quando o valor puder ser inesperado.

As formas antigas — `template(if = …)`, os comparadores como atributo
(`equals`, `not_equals`, `one_of`, `contains`, `empty`, `not_empty`) — são
**erro de parse desde a 0.171**: o `glacier fmt --migrate` reescreve para a
expressão. O `matches` (busca por palavras) fica.

**Repetição.** O laço curto repete a própria tag; o bloco repete vários nós:

```gv
Card(each = @servicos as s, title = @s.nome, estado = @s.estado)
each @servicos as s(fallback = NenhumServico) {
  text("{s.nome}", class = nome)
  badge(badge_text = @s.estado)
}
```

Dentro do corpo:

| forma | quando |
|---|---|
| `{s.campo}` | o item é um objeto |
| `{s}` | o item é um escalar (string ou número na lista) |
| `{s.__dragging}` | `"true"` enquanto **este** item está sendo arrastado |

**O que aparece quando a lista está vazia.** O `fallback` é um **nome de
componente** — declarado no `resources`, importado ou registrado — desenhado
no lugar da lista quando a chave guarda um array vazio ou ainda não guarda array
nenhum. Ele entra sem props, no contexto de quem escreveu a repetição, e
enxerga as chaves da tela: um `SemResultado` pode mostrar
`nada casa com “{busca}”`. Vai entre parênteses depois da variável do bloco
`each`; na forma curta (`each = @x as v` num nó) não existe — ali `fallback`
seria uma prop do componente repetido.

O nome interpola (`fallback="{vazio}"`, que é como um componente repassa o que
recebeu por prop) e é conferido **a cada avaliação**, com a lista cheia ou não:
um typo erra na primeira vez que a tela aparece, e não no dia em que a lista
esvazia. Vazio depois de interpolar é "sem fallback".

Prefira o fallback a um `text(if = @itens is empty)` ao lado da lista quando o
"vazio" tem cara própria (título, dica, um botão): ele mora num componente, e a
lista não precisa de condicional em volta.

Para reordenar arrastando, o par é `on_reorder` (a ação) + `key` (o campo que
identifica o item; `reorder_key` é o nome antigo, ainda vale); `drag_handle`
restringe o arrasto a um filho. O `:for_each = x, var = v` e o
`template(:for_each = …)` são erro desde a 0.171 — o `fmt --migrate` os reescreve
para `each`.

**Slots.**

| forma | lado |
|---|---|
| `slot` | dentro do componente: o buraco padrão |
| `slot(name = footer)` | dentro do componente: um buraco nomeado |
| `template(slot = footer)` | no uso: etiqueta o conteúdo para aquele buraco |

Conteúdo sem `slot` vai para o `slot` sem nome. Um `slot(name = x)` que
ninguém preencheu desenha a reserva escrita dentro dele (ou nada). Conteúdo
etiquetado para um slot que o componente **não declara** é avisado na carga.

Um componente que usa outro **repassa** o que recebeu: `Interno { slot() }` dá
ao de dentro o conteúdo de quem usou o de fora, e `slot(name = x, slot = y)`
repassa o `x` de fora para o `y` de dentro.

**Estado do componente.** `state { aberto = false, toques = 0 }` dentro de um
`component` declara o estado **de cada instância**: dois cartões na mesma tela (ou
um por item de `each`) têm cada um o seu. Dentro do componente, `@aberto` lê o da
instância, `toggle(::checked = @aberto)` grava nele e o `ctx.aberto` do script do
componente é o dela — também depois de um `fetch` no meio do handler. `@app.x` lê
o global. Num `each @l as v (key = id) { … }` a identidade é o item: reordenar a
lista leva o estado junto (e a coluna mantém foco e texto digitado de cada item).

**Vínculo no item da lista.** Dentro de um `each`, `::value = @linha.nome` (e `::checked`) grava **no
item**: o motor reescreve o vínculo para `linhas.<i>.nome`, a chave real da lista, também quando ela
é o `state` de um ViewModel ou um campo de store. A lista precisa já estar gravada (o padrão do
`state` conta).

```gv
each @linhas as linha (key = id) {
  textinput(::value = @linha.nome)
}
```

**Dividir a tela: `component(scope = parent)`.** Um pedaço de uma tela grande vai para outro arquivo
sem ganhar ViewModel próprio: lê, grava e chama os comandos do componente que o usa.

```gv
component(scope = parent) {
  row {
    textinput(::value = @dominio)
    button("Adicionar", on_click = adicionar())
  }
}
```

Pode ter `props`; não leva `state` nem `viewmodel`. Um nome que o pai não declara é a chave global,
e um que não é comando cai no handler da tela. O `can` do comando não desabilita o botão sozinho
aqui: escreva `:disabled = !@can.adicionar`. É também a forma de um componente que recebe uma ação do
pai por prop (`acao: action`, usado como `Icone(acao = salvar())`): sem o `scope`, o comando seria
procurado no componente errado.

**Recursos.**

| tag | onde |
|---|---|
| `link(rel = stylesheet, href = "app.gss")` | `resources`; a folha vale **globalmente** |
| `link(rel = stylesheet, href = "cartao.gss", scoped = true)` | `resources` de um componente ou tela; a folha vale **só ali**, e o `href` é ao lado do `.gv` |
| `link(rel = theme, href = "theme.json")` | `resources` |
| `link(rel = import, href = "views/cartao.gv")` | `resources` |
| `link(rel = import, href = "@ui-kit/cartao.gv", as = Cartao)` | `resources`; de uma biblioteca trazida com `glacier add` |
| `link(rel = data, as = paises, href = "paises.json")` | `resources`; `as` é obrigatório |
| `script(src = "scripts/app.luau")` | `resources` |
| `style { … }` | folha embutida; **local ao arquivo** por default, `global = true` a leva para o app |
| `dialog(name = config)` | `resources`; abre com a ação `dialog:config` |

Os dois padrões são opostos: o `style` é local e o `link` é global. Um componente
importado não herda a folha local da tela que o usa.

### O `lazy_import` — o componente que só carrega quando pedido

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

### O `render` — o componente cujo nome é um valor

É uma tag de componente em que o **nome vem de um valor**, e não do markup.
Estas duas linhas fazem a mesma coisa:

```gv
TituloGrande(titulo = Serviços)
render(component = TituloGrande, titulo = Serviços)
```

Com nome literal isso não serve para nada. A graça é quando o nome
**interpola**: `component="{cabecalho}"` desenha o componente cujo nome estiver
em `{cabecalho}` — uma prop, uma chave do contexto ou uma variável de repetição.

**Por que ele existe.** Um nome de tag não pode ser uma interpolação (`{cabecalho}(…)` não existe). Sem o
`render`, um componente que quisesse desenhar "o cabeçalho que quem me usa
escolher" teria de conhecer todos os candidatos e montar uma escada de
condicionais:

```gv
if @cabecalho == "TituloGrande" {
  TituloGrande(titulo = @titulo)
}
else if @cabecalho == "TituloCompacto" {
  TituloCompacto(titulo = @titulo)
}
else {
  text("?")
}
```

Com ele, o componente não conhece cabeçalho nenhum — quem usa escolhe:

```gv
// views/components/lista.gv
component {
  props {
    prop(name = titulo)
    prop(component, name = cabecalho)
  }
  column {
    render(component = @cabecalho, titulo = @titulo)
    …
  }
}
```
```gv
lista(titulo = Serviços, cabecalho = TituloGrande)
lista(titulo = Filas, cabecalho = TituloCompacto)
```

**Como ele se comporta.** Resolvido o nome, o `render` vira **exatamente** a
tag `Nome(…)`, e tudo o que vale para uma tag de componente vale para ele:

| no `render` | vira |
|---|---|
| `component = @x` (ou `is`) | o nome, interpolado no contexto de quem escreveu o `render` |
| os outros atributos | as props do componente, conferidas pelo `props` dele |
| os filhos | o conteúdo do `slot` do componente |
| `class` / `id` | a classe e o id do uso, como numa tag comum |
| `if`, `each`, … | diretivas, avaliadas antes, como em qualquer nó |

E três regras próprias:

- **Nome vazio não desenha nada.** É o componente opcional:
  `prop(component, name = rodape, default = "")` mais
  `render(component = @rodape)` somem quando ninguém passa `rodape`.
- **Nome não registrado é erro** (`componente 'X' não registrado`). Vale
  qualquer componente do espaço de nomes: declarado no `resources`,
  importado, registrado pelo Rust ou builtin.
- **Um componente não se desenha a si mesmo.** `render(component = @x)` dentro
  de `X`, com `x = "X"`, cai na mesma guarda de recursão de uma tag comum.

**De onde o nome vem.**

- **De uma prop** — o caso da `Lista` acima.
- **Do script**, e trocar a string troca o componente na tela, sem condicional
  no markup:

  ```gv
lista(titulo = Serviços, cabecalho = @cabecalho)
```
  ```lua
  function alternar_cabecalho(): ()
    vm.cabecalho = if vm.cabecalho == "TituloGrande" then "TituloCompacto" else "TituloGrande"
  end
  ```

- **Do próprio dado** — uma linha diferente por tipo de item:

  ```gv
each @eventos as e {
  render(component = @e.tipo, spread = @e)  // "LinhaErro", "LinhaAviso"…
}
```

**O detalhe das props.** Componentes intercambiáveis nem sempre aceitam as mesmas
props. Se o `render` passa `total="3"` e o componente escolhido não declara
`total`, é erro de prop desconhecida, como numa tag comum. Duas saídas:

- todos os candidatos declaram as mesmas props, mesmo que algum as ignore;
- `spread="{item}"`: cada componente recebe só os campos que **ele** declara. É o
  que deixa uma linha que usa `id` e `texto` e outra que usa só `texto` servirem
  ao mesmo `render(component = @linha, spread = @item)`.

**`render`, `fallback` e `prop(component)`** são três peças do mesmo
mecanismo — um nome de componente tratado como dado:

| peça | o que faz |
|---|---|
| `render(component = @x)` | desenha o componente **agora** |
| `fallback="{x}"` (`foreach_fallback` no `template`) | desenha o componente **só quando a lista está vazia** |
| `prop(component, name = x)` | marca a prop que carrega o nome: o motor confere o nome no uso, e a extensão do VS Code linka, completa e avisa quando ele não existe |

**Quando não usar.**

- **O conteúdo é único e não precisa de nome.** Passe markup por `slot`
  (`template("…", slot = cabecalho)` no uso) — é mais direto do que
  declarar um componente só para passá-lo por nome.
- **As opções são duas ou três, fixas e conhecidas pelo próprio componente.** Um
  `if` / `else` de bloco lê melhor. O `render` compensa quando
  **quem usa** escolhe, ou quando o nome vem de dado.
