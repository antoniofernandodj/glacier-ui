## Como um app glacier funciona

Leia esta seção antes de escrever a primeira linha: quase todo erro de quem
começa (inclusive de IA) vem de supor um modelo que não é este.

### Três arquivos, três papéis

| arquivo | responde a pergunta | e nada mais |
|---|---|---|
| `.gv` | **o que existe** na tela e o que cada coisa dispara | sem cor, sem tamanho |
| `.gss` | **como aparece** | sem estrutura, sem ação |
| `.luau` (ou Rust) | **o que acontece** quando algo é disparado | sem markup |

### O contexto é um mapa plano, e o markup lê texto

Existe **um** dicionário por janela, `chave → texto`. Tudo que a tela mostra sai
dele, e é a única ponte entre o comportamento e o markup:

```
        escreve                          lê
script  ─────────►   ctx: { … }   ─────────►  markup
ctx.total = 3        total = "3"              text("{total}")
```

Três consequências que mudam como se escreve:

1. **O markup mostra texto e testa o tipo; o script lê o tipo que gravou.** `ctx.total = 3` mostra
   `3` na tela e volta ao script como o `number` `3`; `ctx.ativo = false` volta
   como o `boolean` `false` (e `if ctx.ativo then` é falso, como se espera).
   Um valor que o script **não** gravou com tipo — o que veio do markup, de um
   widget de texto ou de uma string escrita à mão (`ctx.ativo = "false"`) — volta como
   **texto**: `ctx.total = "3"` é a string `"3"`, e `"false"` como string é
   verdadeira, no Luau **e no markup** (`if = @ativo` liga). Se outro caminho sobrescrever a chave com texto, o tipo se perde
   e ela volta a ser string. NaN e infinito não têm representação e não são
   gravados.

   **O valor de um widget também tem tipo** (quando o app não trata o evento com
   um handler próprio): `checkbox` e `toggle` gravam `boolean`; `slider`,
   `spinbox`, `rating`, `dial` e `pagination` gravam `number`. Os demais
   (`textinput`, `select`, `combobox`, `radiogroup`, `dateedit`…) gravam texto.
   `if ctx.aceito then` funciona direto num checkbox; o texto na tela segue o que o
   widget escreveu (`0.50` de um slider continua `0.50`). O argumento do handler e o
   global `value` chegam **com o mesmo tipo**: `boolean` de um `checkbox`/`toggle`,
   `number` de um `slider`/`spinbox`/`rating`/`pagination`, string do resto. Compare
   com o tipo (`if value then`, `value == 3`), não com `"true"`.
   Em teste, `tela:input("aceito", "true", "bool")` faz o que o checkbox faz.
2. **Uma tabela vira JSON — e volta tabela.** `ctx.itens = { {id="1"}, {id="2"} }`
   grava o JSON, que é o formato que `items="itens"` espera nos widgets de
   coleção, e o script lê de volta **a tabela** (`#ctx.itens`, `ipairs`,
   `table.insert(ctx.itens, x)` — a mudança no lugar é gravada ao fim do turno).
   Uma string JSON escrita à mão (`ctx.itens = json.encode(t)`) continua
   string, como qualquer texto.
   - Lista vazia: `ctx.itens = json.array({})` (ou só `{}`: uma tabela vazia sem
     marca vai para o `ctx` como `[]`). Objeto vazio: `json.object({})`.
   - `ctx.itens = ctx.itens or json.array({})` semeia sem pisar no que já há.
   - `tostring(t)` de uma tabela marcada (`json.array`/`json.object`/a que voltou
     do `ctx`) devolve o JSON dela.
   - **O markup lê um campo da tabela pelo caminho**: com `ctx.msg = { ola = "mundo" }`,
     `text(content = "@msg.ola")` mostra `mundo`. Vale em qualquer `@…`/`{…}`
     (`@cfg.db.host`, `{msg.x|padrão}`, `if @cfg.ativo`), desce em lista
     por **índice a partir de 0** (`@itens.0.nome`) e em objeto aninhado pelo nome;
     dentro de um `each`, também (`@i.endereco.cidade`). Uma folha número ou
     booleano sai como texto (`3`, `true`); um objeto ou lista sai como o JSON em
     texto; `null` ou um caminho que não existe é ausente (vale o `|padrão`). É só
     **leitura**: um campo ligado a um widget de duas vias (`:value`) precisa ser uma
     chave plana, e `ctx["msg.ola"] = x` grava uma chave de nome `msg.ola` que passa
     a **sombrear** o campo da tabela (a chave exata sempre vence). Se `msg` for
     texto, e não tabela, `@msg.ola` não resolve — o motor avisa uma vez em `stderr`.
   - O custo é de quem usa: uma chave JSON só vira tabela no primeiro acesso do
     handler a `ctx.itens`, e só as tabelas tocadas são recodificadas ao fim — um
     handler que não mexe numa lista grande não paga nada por ela.
3. **Qualquer escrita reavalia a tela inteira.** Não existe atualização parcial —
   e não precisa existir: montar a árvore custa 0,07 ms (ver a primeira seção).
   Escreva no estado e esqueça; o motor redesenha o que mudou.

### Onde mora o estado: MVVM (o padrão)

- **Model** (`views/scripts/models/<assunto>.luau`): os dados e as regras. Não escreve na tela,
  não abre toast nem diálogo; devolve o resultado.
- **ViewModel** (`viewmodel { return { state, computed, validate, commands } }` no nível do
  `component`, ou `viewmodel(src = "x.vm.luau")` se for grande): o que é da tela.
- **View** (o markup do `component`): lê `@nome`, liga com `::value = @nome`, chama `comando()`.
- **Stores** (`app_store`, em `views/scripts/stores.luau`): o que mais de uma tela lê ou grava.
- A `screen`/`app` é a janela: os ganchos do motor (`init`, `on_back`, `on_broadcast`), a bandeja. O
  conteúdo é um componente raiz, porque só um `component` tem ViewModel.

| o dado é… | mora em |
|---|---|
| de uma tela, ou de cada instância de um componente | `state` do ViewModel |
| calculado de outros | `computed` do ViewModel |
| uma leitura do servidor que depende de campos | `queries` do ViewModel |
| de mais de uma tela | um `app_store` |
| do pai para o filho | `props` tipadas |

```lua
-- views/scripts/models/itens.luau
local itens = {}
local Itens = {}
function Itens.listar() return json.array(table.clone(itens)) end
return Itens
```
```gv
component {
  viewmodel {
    local Itens = require("../scripts/models/itens")
    return {
      state = { itens = json.array({}) },
      init = function(vm) vm.itens = Itens.listar() end,
    }
  }

  column {
    text(each = @itens as i, "@i.nome")
  }
}
```

**O markup não calcula** o que for mais que uma expressão simples: derive no `computed` (valores) ou
no `state` (listas). `json.array(t)` marca a tabela como **array**: sem ele, uma lista vazia vira `{}`.

O `ctx` descrito acima é onde o motor guarda tudo isso, e um script ainda o lê e grava direto
(`ctx.busca = "x"`). Num app novo, não o faça: a chave não tem dono, tipo nem padrão, e um nome errado
vira um buraco na tela. `glacier check --sem-ctx` cobra. Ver `glacier docs viewmodel`.

### O ciclo de uma ação, passo a passo

```gv
button("Salvar", on_click = salvar())
```

1. O clique vira a ação `"salvar"`.
2. O motor consome sozinho se o nome tiver um **prefixo reservado** (abaixo).
3. Senão procura o comando `salvar` do ViewModel do componente e, sem ele, uma
   função global Luau de mesmo nome no script da tela.
4. Se não houver script, procura o braço `"salvar"` no `update` do `Component`
   Rust.
5. Se não houver nenhum dos dois **e a ação trouxer um valor** (um `on_change`,
   por exemplo), o motor grava a chave `salvar` e pronto.
6. O que o passo 3/4 gravou reavalia a tela.

O passo 5 é o atalho que faz `textinput(:value = nome, on_change = nome)`
funcionar sem uma linha de script: a ação tem o nome da chave, e o motor grava.

**Ação com argumentos.** `on_click = remover("banco")` chama `remover("banco")` —
literal chega com o tipo, `@chave` chega como texto. É como uma linha de lista
passa o próprio id:

```gv
button("✕", each = @itens as i, on_click = remover(@i.id))
```
```lua
function remover(id: string): ()  …  end
```

A forma antiga `on_click = "remover:banco"` (o sufixo depois do `:` vira o
único argumento texto) é **erro desde a 0.171** — o `glacier fmt --migrate` reescreve.

**O valor.** Um `on_change`/`on_toggle` traz o texto novo. Em Luau ele chega
como argumento (`function nome(v: string)`) e também no global `value`; em Rust,
no parâmetro `value: Option<&str>`.

### Os prefixos que o motor consome sozinho

Nunca chegam ao seu código — e por isso não precisam de handler:

| prefixo | o que faz |
|---|---|
| `window:drag`, `window:minimize`, `window:maximize`, `window:close` | controles da janela, para uma titlebar própria |
| `window:resize:se` (e `n`,`s`,`e`,`w`,`nw`,`ne`,`sw`) | alças de redimensionar |
| `dialog:config` / `dialog:close` | abre o `dialog(name = config)` / fecha o aberto |
| `clipboard:{chave}` | copia o valor da chave |
| `open:{chave}` | abre a URL/arquivo que a chave guarda |
| `textarea_end:doc` / `textarea_top:doc` | move o cursor do `textarea` |
| `style:escuro` | troca o estilo builtin ativo |

O `window:maximize` só **alterna**. O estado atual o motor publica sozinho na
chave **`glacier_window_maximized`** (`"true"`/`"false"`), em cada janela, ao
abrir e a cada resize, só quando muda. Vale também quando quem maximizou foi o
gerenciador de janelas (Super+↑, snap). É o que deixa uma titlebar própria
trocar o ícone:

```gv
button("❐", if = @glacier_window_maximized, on_click = "window:maximize")
button("▢", else, on_click = "window:maximize")
```

A tela cheia tem o mesmo par: `window.fullscreen()`, `window.exit_fullscreen()` e
`window.toggle_fullscreen()`, com o estado em **`glacier_window_fullscreen`**. Sem uma tecla de
saída a pessoa fica presa:

```gv
shortcut(key = escape, on_press = window.exit_fullscreen())
if !@glacier_window_fullscreen { Barra() }
```

E um que é o oposto — `app:` **desmarca** a ação de quem a repassou:

```gv
// dentro de um componente seu, repassando uma ação do app para um filho
button("Salvar", on_click = "app:{ao_salvar}")
```

Sem o `app:`, uma ação que passa por dentro de um componente vira
`MeuComponente::salvar` e nunca chega no handler da tela. Use `app:` sempre que
um componente **repassar** uma ação que ele recebeu por prop.

### Navegação entre telas

Cada tela é um componente registrado. Trocar de tela é uma ação:

```gv
button("Sobre", navigate_to = sobre)  // do markup
```
```lua
navigate("sobre")      navigate_back()          -- do script
```

**Voltar por atalho já vem pronto**: **Backspace**, **Alt+←** e o botão "voltar" do
mouse desempilham uma tela, pelos mesmos ganchos (`on_leave`/`on_enter`) do
`navigate_back`. Não fazem nada sem histórico nem com um diálogo aberto, e o
Backspace de um campo de texto focado só apaga caractere. Um app em que isso não
cabe (um wizard) desliga com `app.back_shortcuts(false)` no Rust.

**O botão Voltar do Android** fecha o que estiver por cima, um de cada vez: o
menu ou `popover` aberto, o diálogo, a tela da pilha. Sem pilha ele chama o
`on_back()`, e sem nada para fechar leva o app ao segundo plano, sem encerrá-lo.
Um app de tela única diz que não havia nada devolvendo `false`:

```lua
function on_back()
    if Stores.navegacao.painel ~= "" then
        Stores.navegacao.set("painel", "")
        return true
    end
    return false
end
```

`minimize_window()` também leva o app ao segundo plano.

Muitos apps de uma janela só nem navegam: guardam a tela num campo (do `state` do
componente raiz, ou de um store se outra parte também o lê) e trocam o ramo com um
condicional — é o que o preset `completo` faz:

```gv
Home(if = @view == "home")
Sobre(if = @view == "sobre")
```

### O `script` do app: estado e lógica que vivem o app inteiro

Num app com várias telas (`app(...)` na raiz), o `script` pode morar no
`resources` **do app**, e não só dentro de uma tela:

```gv
app(id = meu_app) {
  resources {
    script """
      function init()          -- roda ANTES do init de qualquer tela
        ctx.usuario = "Ana"
        ctx.visitas = 0
      end

      function registrar_visita()
        ctx.visitas = ctx.visitas + 1
      end
    """
  }

  screen(name = home, initial = true) {
    text(content = "Olá, {usuario} — {visitas} visitas")
    button("Contar", on_click = "app::registrar_visita")
  }
}
```

- **Um por app.** Dois `script` no `resources` do app é erro; o de uma tela segue
  valendo, ao lado.
- **Roda uma vez por janela, antes das telas.** O `init` do app antecede o da
  primeira tela, e navegar entre telas **não** o roda de novo — é por isso que ele
  é o lugar de semear o que o app inteiro lê. Uma janela filha (`open_window`) é
  isolada: ela roda o script do app de novo, no contexto dela.
- **O contexto é o mesmo**, e os `app_store` também: o que o `init` do app grava num
  store, o ViewModel de qualquer tela lê.
- **Chamar uma função do app: `app::nome`** (a convenção `dono::ação`). `on_click =
  "app::registrar_visita"` roda `function registrar_visita()` do script do app, mesmo
  com outra tela ativa. Uma ação **sem** prefixo continua indo para a tela ativa. Uma
  tela que se chame `app` tem precedência sobre o prefixo.
- **Não confunda com `app:{ação}`** (um dois-pontos só, na seção acima): aquele
  desmarca uma ação repassada por um componente; o `app::` escolhe o **script do app**
  como dono.
- **Hot-reload:** mudar o texto do script recria a VM do app e roda o `init` de novo;
  sem mudança, o estado fica.

Use quando duas ou mais telas repetiriam o mesmo `init`, ou quando uma ação (um
botão de rodapé, um menu) não pertence a tela nenhuma. Para uma lógica que só uma tela
usa, o script dela basta. Limite de hoje: o `glacier test` não roda o script do app
(`component()` carrega a tela); teste a lógica num módulo `require`ado.

### Condicional e repetição: duas formas, uma semântica

Cada conceito tem **duas formas**, e as duas leem a mesma expressão: a **curta**,
num nó só (quando há uma tag para condicionar ou repetir), e a de **bloco**,
quando envolve vários nós sem criar uma caixa em volta deles:

```gv
// curta: um nó
text("{erro}", if = @erro != "", class = erro)
text("tudo certo", else, class = ok)
Card(each = @servicos as s, title = @s.nome, estado = @s.estado)

// bloco: vários nós
if @aba == "rede" {
  text("Rede", class = secao)
  textinput(::value = @host, on_change = host())
}
each @servicos as s(fallback = NenhumServico) {
  text("{s.nome}", class = nome)
  rule
}
```

**`match`**, quando os ramos comparam o mesmo valor com literais:

```gv
match @s.estado {
  "live" { text("no ar", class = selo--ok) }
  "building", "deploying" { spinner }
  else { text("parado", class = selo) }
}
```

**`computed`**, para o valor que a view deriva (contagem, rótulo, condição repetida), no
lugar de uma chave que o script recalcula e regrava:

```gv
computed {
  total = len(@servicos)
  vazio = @total == 0
}
if @vazio { text("Nada aqui") }
```

É só da view (o script não lê), uma entrada por linha, e vale no bloco onde está.
`::value` num computed é erro. Em toda lista cujo item tem identidade, escreva
`each @l as v (key = id)`: foco, texto digitado e `state` acompanham o item.

**A expressão** (vale no `if`/`else if` de bloco, no `if =`/`else_if =` curto e
em qualquer atributo que não seja ação nem ligação):

```text
cond ? expr : expr        // ternário; sem o `: expr`, falso dá ""
a || b   a && b   !a
== != < <= > >=           // < e > só comparam número
item in lista             // lista literal, array JSON ou texto separado por vírgula/espaço
x is empty / is not empty // ausente, null, "", lista ou objeto vazio
@chave  "texto"  12  true  false  null  [a, b, c]  (expr)
t num date len lower upper trim json   // as funções
```

```gv
button("Salvar", :disabled = @ocupado || !@valido)
if @papel in ["admin", "editor"] { text("Painel de gestão") }
svg(:src = @maximizada ? "restaurar.svg" : "maximizar.svg")
text("{@total > 0 ? 'com itens' : 'vazio'}")
```

**Verdade vem do tipo:** falso é o bool `false`, o número `0`, `null`/ausente, a
lista ou o objeto vazio e o texto `""`. **Todo outro texto é verdadeiro**, inclusive
`"0"`, `"false"` e `"não"`. `if @mensagem` testa "tem mensagem"; uma flag se grava
como bool (`vm.aberto = false`, nunca `"false"`). No markup, um literal (`ativo =
false`, `{x|0}`) é bool/número; num `prop(type = string)` é texto. No Rust:
`ctx.set_bool`, `ctx.set_value`, `motor.define_value`.

**O `else` curto tem lugar certo:** o irmão imediatamente anterior precisa ter
`if =` (ou ser um `else_if`). Um nó no meio é **erro de parse**, com a linha e a
dica — antes isso mudava o sentido em silêncio.

**Classe condicional:** `class:nome = expr` liga e desliga uma classe sem
montar string: `button(class = nav-item, class:nav-item--active = @view == "home")`.

**O `matches` fica:** é a busca de texto por palavras (cada palavra do valor
aparece no texto, sem caixa; vazio casa sempre), e a expressão não tem
equivalente. Filtra uma lista enquanto se digita sem uma linha de script:

```gv
textinput(::value = @busca, on_change = busca(), placeholder = "filtrar…")
each @servicos as s {
  // o nome OU a imagem: a condição é o texto onde se procura
  text("{s.nome}", if = "{s.nome} {s.imagem}", matches = @busca)
}
```

**Formas antigas** (erro de parse desde a 0.171; `glacier fmt --migrate` reescreve, e
`GLACIER_FORMAS_ANTIGAS=aviso` carrega o app enquanto não migrou):
`template(if = …)`/`template(else)` e `template(:for_each = …)` (use os blocos),
`:for_each = x, var = v` num nó (use `each = @x as v`), e os comparadores como
atributo — `equals`, `not_equals`, `one_of`, `contains`, `empty`, `not_empty`
(use a expressão: `==`, `!=`, `in`, `is empty`). O `for_each = x, var = v` sem
`:` e a tag `foreach` ainda funcionam, mas a forma canônica é o `each`.

### Responsivo: o tamanho decide

`media` é **prefixo reservado** do template, como o `app` de `@app.x`. O viewport
entra nas expressões por ele, e vale nos mesmos lugares que qualquer expressão — o
`if` de bloco, o `if =` curto, qualquer atributo:

| escrita | valor |
|---|---|
| `@media.width` / `@media.height` | a janela, em px lógicos |
| `@media.between(a, b)` | bool; faixa **meio aberta** `[a, b)` — aos 600, `between(0,600)` é falso |
| `@media.is("mobile")` | bool; a faixa nomeada do `@breakpoints` do `.gss` |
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

PainelDetalhe(if = !@media.is("mobile"))
grid(:columns = @media.width < 600 ? 1 : 3) { … }
```

**O espaço do componente, e não o da janela**, é `@container.width`, `.height`, `.portrait`,
`.between(a, b)` e `.is("…")`: a medida do nó `container: true` mais próximo acima (no `.gss`,
`@container (max-width: 480) { … }`). O container precisa de `width: fill` ou de um número.
Ver *`@container`* em `glacier docs gss`.

**A ordem de uso é a regra:** `flow` primeiro, o `.gss` depois, o `if @media` por
último. Três cartões que viram pilha quando falta largura são o `flow`, o
`direction` ou o `columns` da folha — a mesma árvore, rearranjada. O `if` é para
quando a **estrutura** muda de verdade (barra lateral × gaveta com hambúrguer,
mestre-detalhe × pilha), porque o `.gss` não troca a árvore. Escrever o mesmo
conteúdo um ramo por faixa é fabricar três cópias de cada correção, e os ramos se
separam com o tempo: é a família "passa no teste, aparece vazio".

**Trocar de ramo destrói estado.** Ao cruzar a fronteira, o ramo sai da árvore
inteira: o texto digitado num campo solto, o scroll, o foco, a aba aberta de um
`tabs` sem `::value`. Não há como mover estado de widget entre árvores diferentes.
O que precisa sobreviver mora numa chave (`::value = @x`, `state { … }`). Dois ramos
com um componente de mesmo nome **não** são a mesma instância — o `state` é por
caminho do nó; dê `key` à instância, ou não separe em ramos.

**Leitura crua custa caro.** `@media.width` fora de comparação (`<`, `>`, `between`,
`is`) não tem limiar a vigiar, então o motor reavalia a cada pixel arrastado.
Funciona, e o `check` acusa com `arquivo:linha` — prefira `between`/`is`. Uma
etiqueta de status que mostra a largura é o caso em que o custo é o desejado.

**Plataforma não é tamanho.** `@media.platform` decide o que é **da plataforma**
(gaveta nativa, área segura, cromo de janela); tablet Android e janela estreita no
desktop são casos de **tamanho**. Os valores são `desktop`, `web` e `android` — não
há apelido `mobile`, que é nome de breakpoint. E a omissão é silenciosa: um
`platform = "android "` com espaço, ou mal grafado, faz o nó **desaparecer** da
árvore como se nunca tivesse existido, sem aviso do `check`.

**Conferir sem abrir janela:**

```bash
glacier test --layout 400x800,768x900,1280x820
```

mede o layout nas três larguras e avisa o nó colapsado; com `--strict` o colapso
reprova. Como o `if @media` lê o mesmo viewport, cada medida exercita um ramo.
Exemplo completo em `examples/responsivo/`.
