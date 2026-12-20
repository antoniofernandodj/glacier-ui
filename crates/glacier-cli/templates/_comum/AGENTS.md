# AGENTS.md

Instruções para quem trabalha neste projeto — pessoa ou agente. O que está aqui
foi medido, não suposto: cada número veio de um app real numa GPU integrada de
2012 (Intel HD 2500), que é onde as diferenças aparecem. Numa máquina moderna
boa parte disto some — o que não muda é a ordem de grandeza entre as causas.

**Por onde começar**, se você nunca escreveu um app glacier:

| se você quer | leia |
|---|---|
| escrever uma tela (a sintaxe do `.gv`) | *A sintaxe do `.gv`* |
| entender como o app funciona (leia isto primeiro) | *Como um app glacier funciona* |
| saber onde cada arquivo vai | *A anatomia do projeto* |
| copiar algo que já roda | *Um app inteiro, comentado* |
| achar a tag certa para uma tela | *O catálogo de widgets* |
| desenhar um componente que chega por prop ou por dado | *O `render`* |
| saber os atributos e o formato de dado de uma tag | a entrada dela no catálogo |
| escrever ou arrumar um `.gss` | *A folha de estilo, por inteiro* |
| trocar as cores do app | *O `theme.json`* |
| escrever o comportamento | *Como escrever os scripts* |
| saber o que dá para chamar do script | *Todas as funções da camada Luau* |
| expor uma função ou objeto Rust ao script | *Expor uma função ou objeto Rust ao `script`* |
| que a tela não fique lenta | *O que custa num quadro* e as três regras |
| descobrir por que algo não aparece | *Armadilhas que já custaram tempo* |
| conferir antes de entregar | *Antes de dizer que está pronto* |

A regra que resume o resto: **o `.gv` diz o que existe, o `.gss` diz como
aparece, o script diz o que acontece.** Quase todo bug de layout deste motor é
alguém tendo misturado os três.

## A sintaxe do `.gv`

Uma tela se escreve em `.gv`, o markup de **blocos**: `tag(atributo = valor) {
filhos }`, sem tag de fechamento. Um erro aponta o arquivo, a linha e a coluna do
`.gv`.

Cada template é referenciado pelo **nome real do arquivo**, com a extensão:
`link(rel = import, href = "views/cartao.gv")`. Sem `.main_template`, o runner
procura o template principal em `views/app.gv` e em `app.gv`, nessa ordem.

Uma tela inteira:

```gv
screen(title = Contador, size = [320, 240]) {
  resources {
    link(rel = stylesheet, href = "views/styles/app.gss")

    script """
      function init() ctx.n = 0 end
      function somar() ctx.n = ctx.n + 1 end
    """
  }

  column(class = tela) {
    text(class = numero, content = "@n")

    if @n == "0" {
      text(class = nota, content = "Ainda não clicou.")
    } else {
      text(class = nota, content = "Clicou @n vezes.")
    }

    button("+", class = btn, on_click = somar())
  }
}
```

### As regras

1. **Filhos são `{ }`, atributos são `( )`, e a quebra de linha não significa
   nada.** Não há tag de fechamento nem indentação significativa; os atributos
   quebram onde você quiser (dois espaços por convenção).
2. **A forma é `tag(atributos) { filhos }`**, e cada parte é opcional. Atributo
   **nunca** fica nas chaves, e as chaves **só** têm filhos: sem filhos, não há
   chaves — `shortcut(key = ctrl+s, on_press = salvar)`.
3. **Atributo é `nome = valor`, separados por vírgula** (a última é opcional). Um
   marcador sem valor (`else`, `component`) se escreve só pelo nome —
   `text("B", else)`, `prop(component, name = linha)`. O valor é uma palavra solta
   (`on_click = somar`, `size = 12`, `color = #7F849C`) ou uma string entre aspas
   (`size = "420 340"`, `padding = "10 20"`). Entre aspas sempre que tiver
   espaço, vírgula, `(`, `)` ou `//`. Quando não cabe em 80 colunas, um atributo
   por grupo de linha, e o `)` fecha sozinho:

   ```gv
   rangeslider(
     ::start = @preco_min, ::end = @preco_max,
     min = 0, max = 1000, step = 10,
   )
   ```
4. **`class` e `id` são atributos como os outros** — não existe `tag.classe`
   nem `tag#id`: `text(class = titulo, content = "Olá")`, `column(class = "caixa
   destaque") { … }`. A ordem das classes importa (a última vence).
5. **Três coisas que não se confundem: texto, valor e ligação.** É a regra que
   mais rende. Pense no estado da tela como gavetas com etiqueta: a **chave** é
   a etiqueta (`token`), e o **valor** é o que está dentro (`abc123`).

   | escrita | é |
   |---|---|
   | `align = center`, `class = "tela"` | **texto**, sempre |
   | `content = @token` | o **valor** da chave `token` (mostrado, e atualizado quando ela muda) |
   | `::value = @token` | a **ligação** nos dois sentidos: o widget lê **e grava** a chave `token` |
   | `:disabled = @a && !@b` | uma **expressão** de uma via (o `:` diz que é expressão) |

   Desde a 0.170 a ligação é `::value = @token`; a forma antiga `:value = token`
   é **erro de parse desde a 0.171**, e o `glacier fmt --migrate` a reescreve. O
   mesmo para a ação: é sempre chamada, `on_click = salvar()`. Num atributo que
   **não** é ligação do widget mas recebe um nome de chave, o nome vai sem `:` e sem
   `@` (`icon = foto`); `:icon = @foto` entregaria o valor da chave.

   Um `input` precisa da etiqueta e não do conteúdo, porque para gravar o que
   se digita ele precisa saber **em qual gaveta**. Entregar o valor onde o
   widget queria a ligação (`value = pct` sem o `:`, ou `value = @pct`) era a
   armadilha mais cara do motor: o `progressbar` procurava uma chave chamada
   "42" e a barra ficava vazia, sem erro nenhum. Por isso **um atributo de
   ligação sem o `:` é erro**, com a linha. A lista do que é ligação mora em
   `src/bindings.rs` (`value` do `progressbar`, `slider`, `textinput`…;
   `checked` do `checkbox`; `group` do `radio`; `items` das listas e gráficos;
   `value`/`items` do `tabbar`, `listview`…). `:value = "campo_@id"` (o nome
   montado a partir de um dado) também vale. O `:` é só do atributo: `on_click =
   salvar` é o nome de uma função, e não leva marca. Dentro de uma string, `"R$
   @preco"` interpola; `@{preco}reais` quando o nome encosta em letra; `@@` é um
   arroba literal. As chaves `{ }` só servem para blocos.
6. **O texto é o primeiro argumento** de `text`, `b`, `span` e afins —
   `text("Olá, @usuario", class = titulo)` — ou o atributo `content`/`text`
   (`text(class = titulo, content = "Olá, @usuario")`, `button(on_click =
   salvar, text = "Salvar")`). Não existe texto solto depois do cabeçalho (é
   erro, com a dica). Prosa longa vai em `"""…"""`, e o espaço em branco
   colapsa, então a quebra de linha é livre:

   ```gv
   text(
     """
       Uma frase longa que quebra onde quiser; a quebra e a indentação
       viram um espaço só.
     """,
     class = nota,
   )
   ```

   `<`, `>` e `&` não se escapam.

   Quando a quebra de linha **é conteúdo** (um YAML num `placeholder`, um
   JSON), use **`l"""…"""`**: mantém as quebras e tira o recuo comum. São três
   formas, e o que muda é o que a quebra vale:

   | forma | quebra de linha | recuo | `@nome` |
   |---|---|---|---|
   | `"…"` | preservada | preservado (cola na margem) | interpola |
   | `"""…"""` | **dobrada** num espaço (prosa) | some junto | interpola |
   | `l"""…"""` | **preservada** (linhas) | o recuo comum sai | interpola |

   ```gv
   textarea(
     placeholder = l"""
       services:
         app:
           image: @imagem
     """,
   )
   ```

   O `l` é de *linhas*, não de "raw": o `@nome` continua interpolando (`@@` é
   arroba literal). A primeira e a última linha somem se forem só espaço; o
   recuo que passar do comum fica; `"` entra sem escape; vale em valor de
   atributo, não no corpo cru de `script`/`style`. O `"…"` não interpreta `\n`
   (só `\"` e `\\` são escapes).
7. **`script` leva o corpo cru em `"""`, `style` leva o CSS num bloco `{ … }`** — os
   dois lidos sem `@`, sem escape e sem colapso, porque são Luau e GSS.
   `script """ … """` (e `script(src = "x.luau")` quando o código mora em outro
   arquivo); com atributos, `script(lang = python) """ … """`. `style { .a {
   padding: 4; } }`, ou `style(global = true) { … }`. O corpo do `script` não
   pode conter `"""`; o `style` termina no `}` que equilibra o seu `{` (chaves em
   comentário ou string não contam). `style """ … """` é erro desde a 0.173
   (`glacier fmt --migrate` reescreve).
8. **Comentário é `//` ou `/* … */`**, e podem citar tags à vontade — o `--` não é
   proibido em lugar nenhum.
9. **Condicional e repetição** têm **duas formas por conceito** — a de bloco
   (envolve vários nós) e a curta (condiciona ou repete um nó só) —, e as duas
   leem a **mesma expressão**:

   | escrita | significa |
   |---|---|
   | `if @aba == "x" { … }` | a chave `aba` vale `x` |
   | `if @aba != "x" { … }` | a chave `aba` não vale `x` |
   | `if "api" in @marcados { … }` | o conjunto contém `api` |
   | `if @marcados is empty { … }` | a lista está vazia |
   | `if @ligado && !@ocupado { … }` | combina condições (`&&`, `||`, `!`) |
   | `} else if … {` / `} else {` | os ramos seguintes |
   | `each @servicos as s { … }` | repete para cada item |
   | `text("…", if = @erro != "")` | a forma curta: só aquele nó |
   | `Card(each = @servicos as s, …)` | a forma curta do laço |

   Os atributos do `each` (`fallback`, `key`, `on_reorder`) vão entre parênteses
   depois da variável: `each @itens as item(fallback = SemItens) { … }`. A
   expressão vale também em **qualquer atributo** (`disabled = @ocupado || !@valido`)
   e dentro de `{…}` num texto; a gramática completa está em "Condicional e
   repetição: duas formas, uma semântica".
10. **A convenção de escrita**: tags do motor em minúsculas, componente do app
    em `CamelCase` (`CartaoServico(nome = api)`), atributos em `snake_case`,
    estilo no `.gss`.

### Armadilhas do `.gv`

- **`//` dentro de um valor sem aspas vira comentário**: `href = https://x` perde
  tudo depois da segunda barra. URL se escreve entre aspas.
- **Vírgula e parêntese em valor pedem aspas**: `items = "norte,sul"` (a vírgula
  separa os atributos, e é também o separador dos conjuntos que o `contains` lê).
- **Esqueceu a vírgula entre atributos?** É erro, com a dica — não há separação
  só por espaço.
- **`nome: valor` dentro das chaves** é erro, com a dica de que o atributo vai no
  cabeçalho.
- **`if`, `each` e `else` são palavras reservadas** como tag: não há como chamar
  um componente assim.
- **Não escreva `text.titulo`.** O ponto é erro de leitura, com a dica de qual é a
  forma certa: `text(class = titulo)`.
- **`@` solto em string de dado** vira interpolação: um e-mail literal é
  `"contato@@exemplo.com"`.

- **Uma prop de componente não pode se chamar `id`** (nem outro atributo que todo
  elemento tem, como `class`): o nome colide com o atributo do próprio elemento,
  `vm.props.id` chega vazio e o comando que dependia dele (abrir o detalhe de um
  item, por exemplo) não faz nada, sem erro. Use `item_id`, `psicologo_id`…
- **`fetch` no `init` de um componente aberto por `navigate()`** ficou pendente
  num app real (a tela ficava com o spinner para sempre), embora funcione no
  `on_enter` do `script` da tela e dentro de comandos. Causa não investigada; o
  caminho seguro é buscar no `on_enter`, gravar em `ctx.data_<tela>` e ler isso,
  de forma síncrona, no `init`.
- **Máscara em Luau (`on_change` que reescreve o valor)** funciona, e desde a
  0.182.4 o cursor fica onde estava. Antes, cada dígito entrava na frente do
  anterior. Para CPF/CEP/data prefira `maskedinput(mask = …)`, que guarda o valor
  cru; a máscara em Luau é para o que os presets não cobrem (telefone com 10 **ou**
  11 dígitos).

No editor, a extensão do VS Code (`glacier install-extensions`) dá realce,
links e F12 ao `.gv`.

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
   Escreva no `ctx` e esqueça; o motor redesenha o que mudou.

### Onde mora o estado: MVVM (o padrão)

- **Model** (`views/scripts/models/<assunto>.luau`): os dados e as regras. Não escreve na tela,
  não abre toast nem diálogo; devolve o resultado.
- **ViewModel** (`viewmodel { return { state, computed, validate, commands } }` no nível do
  `component`, ou `viewmodel(src = "x.vm.luau")` se for grande): o que é da tela.
- **View** (o markup do `component`): lê `@nome`, liga com `::value = @nome`, chama `comando()`.
- A `screen`/`app` é a janela: navegação, o que chega por `on_broadcast`, bandeja.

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

O `ctx` global e o `script` de tela continuam valendo para o que é do app inteiro.

### O ciclo de uma ação, passo a passo

```gv
button("Salvar", on_click = salvar())
```

1. O clique vira a ação `"salvar"`.
2. O motor consome sozinho se o nome tiver um **prefixo reservado** (abaixo).
3. Senão procura uma função global Luau chamada `salvar` e a chama.
4. Se não houver script, procura o braço `"salvar"` no `update` do `Component`
   Rust.
5. Se não houver nenhum dos dois **e a ação trouxer um valor** (um `on_change`,
   por exemplo), o motor grava `ctx["salvar"] = valor` e pronto.
6. O que o passo 3/4 escreveu no `ctx` reavalia a tela.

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

Muitos apps de uma janela só nem navegam: guardam a tela numa chave e trocam o
ramo com um condicional — é o que o preset `completo` faz:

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
- **O `ctx` é o mesmo.** O que o app escreve, toda tela lê (e vice-versa); não há
  tabela separada.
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
como bool (`ctx.aberto = false`, nunca `"false"`). No markup, um literal (`ativo =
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

## A anatomia do projeto

```
meu-app/
├── Cargo.toml
├── glacier.jsonc         # padrões da CLI `glacier` (serve/test) — ver "O glacier.jsonc"
├── .luaurc               # modo estrito; só `require` fica em `globals` (ver "Convenções")
├── .vscode/settings.json # carrega os dois `.d.luau` como definições no luau-lsp
├── Makefile              # make run | lint | linux-dist | windows | deb
├── src/main.rs           # registra as telas e abre a janela
├── services/             # módulos Luau puros (sem ctx), achados pelo `require` dos testes
├── tests/                # *.test.luau — rodam com `glacier test`
└── views/                # LIDO EM RUNTIME — ver o aviso abaixo
    ├── app.gv           # a tela raiz
    ├── components/       # os .gv/.gv reutilizáveis
    ├── scripts/
    │   ├── app.luau      # o que é do app (rota, janela), se houver
    │   ├── models/       # os Models: dados e regras, por assunto
    │   ├── glacier.d.luau# os tipos dos globais (só o luau-lsp lê)
    │   └── ctx.d.luau    # os tipos das chaves do `ctx` — gerado pelo `check --tipos`
    └── styles/
        ├── app.gss
        └── theme.json    # as cores base do tema
```

**`views/` é lido em tempo de execução, não embutido no binário.** Isso é o que
dá o hot-reload — salvar um `.gv` ou `.gss` com o app aberto aplica na hora, sem
recompilar. E é o que faz todo alvo de pacote do `Makefile` copiar a pasta
junto: um pacote sem `views/` compila, instala, abre e mostra uma janela vazia.

Os comandos que importam:

```sh
make run       # roda em debug
make lint      # clippy + type-check dos .luau (é o que precisa passar)
make luau      # só o type-check dos scripts (views/ e tests/)
glacier test   # roda os tests/*.test.luau, sem abrir janela
```

O que `glacier serve` e `glacier test` assumem por padrão (porta, `--release`,
features do Cargo) mora no `glacier.jsonc` da raiz — ver "O `glacier.jsonc`"
logo abaixo, e **edite lá** em vez de repetir flags.

### O `glacier.jsonc`

Os padrões da CLI para este projeto. É JSON com comentários e vírgula final
(JSONC); o arquivo que veio com o projeto explica cada campo no próprio campo, e
vale ler antes de mexer. Ele é **opcional**: sem ele a CLI usa os padrões de
fábrica.

```jsonc
{
  "features": ["tray"],                          // -F de serve e test
  "serve": {
    "wasm":    { "port": 8080, "release": true, "watch": false },
    "desktop": { "release": false, "args": [] }  // args vão ao app, após `--`
  },
  "test": { "release": false, "luau_path": ["services"] }, // pastas extras do `require`
  "configurations": {                            // glacier serve wasm -c dev
    "dev": { "serve": { "wasm": { "release": false, "watch": true } } }
  },
  "default_configuration": "dev"                 // vale quando não há -c
}
```

- **Quem vence:** flag da linha de comando › configuração (`-c nome`) › base do
  arquivo › padrão da CLI. Uma configuração se funde por cima da base campo a
  campo; **lista é trocada, não somada** (`"features": []` zera as da base).
- **Campo desconhecido é erro, não aviso.** `"prot": 3000` para o comando
  listando os campos que existem — é de propósito: o oposto seria uma porta que
  não mudou sem ninguém saber por quê. A mesma preocupação do `.gss`
  (propriedade desconhecida some em silêncio), aplicada onde dá para recusar.
- **`services/` é o `test.luau_path` de exemplo.** O projeto nasce com
  `services/saudacao.luau` (um módulo puro) e `tests/saudacao.test.luau`, que faz
  `require("saudacao")` — sem extensão, e sem caminho, porque a pasta está no
  `luau_path`. Uma pasta listada que não existe é ignorada em silêncio.
- **Isto configura a ferramenta, não o app.** Título, tamanho e ícone da janela
  moram no cabeçalho do `.gv` / no `main.rs`.
- Os campos são só os do exemplo acima; a CLI valida contra essa lista.

## Um app inteiro, comentado

Uma lista com filtro, contador e uma ação por linha — o esqueleto de nove em
cada dez telas. São três arquivos.

```gv
// views/servicos.gv
screen(title = Serviços, size = [720, 520], min_size = [480, 360]) {
  resources {
    link(rel = theme, href = "views/styles/theme.json")
    link(rel = stylesheet, href = "views/styles/app.gss")
    script(src = "scripts/servicos.luau")
  }
  column(class = tela) {
    row(class = topo) {
      text("Serviços", class = titulo)
      space
      // empurra o resto
      text("{ativos} de {total} ativos", class = contador)
    }
    /* `value` é o NOME da chave; `on_change` com o mesmo nome faz o motor
         gravar sozinho (passo 5 do ciclo de uma ação). */
    textinput(::value = @busca, on_change = filtrar(), placeholder = "filtrar…")
    /* Vazio e cheio são dois ramos do mesmo condicional. `is empty` cobre
         chave ausente, "" e array JSON sem elementos. */
    text("nenhum serviço encontrado", if = @visiveis is empty, class = vazio)
    scrollable(height = fill) {
      column(class = lista) {
        row(each = @visiveis as s, class = linha) {
          text("{s.nome}", class = nome)
          space
          badge(badge_text = @s.estado)
          button("alternar", class = btn, on_click = alternar(@s.id))
        }
      }
    }
  }
}
```

```lua
-- views/scripts/servicos.luau
--!strict
--!nolint FunctionUnused
-- (o motor chama estas funções pelo nome; o lsp não vê a chamada)

type Servico = { id: string, nome: string, ativo: boolean }

-- O DEPÓSITO: tipado, com a forma real do dado.
local servicos: { Servico } = {
    { id = "api",   nome = "api de borda",     ativo = true },
    { id = "fila",  nome = "fila de trabalhos", ativo = true },
    { id = "frio",  nome = "réplica fria",      ativo = false },
}

-- A VITRINE: projeta o depósito no ctx, já filtrado e com os derivados prontos.
local function publicar(): ()
    local busca = string.lower(ctx.busca or "")
    local visiveis, ativos = {}, 0

    for _, s in servicos do
        if s.ativo then ativos += 1 end
        if busca == "" or string.find(string.lower(s.nome), busca, 1, true) then
            table.insert(visiveis, {
                id = s.id,
                nome = s.nome,
                estado = if s.ativo then "ativo" else "parado",
            })
        end
    end

    ctx.visiveis = json.encode(json.array(visiveis))  -- json.array: lista vazia = []
    ctx.total    = #servicos
    ctx.ativos   = ativos
end

-- Chamado uma vez, quando a tela monta.
function init(): ()
    ctx.busca = ""
    publicar()
end

-- `on_change="filtrar"` — o texto novo chega como argumento.
function filtrar(texto: string): ()
    ctx.busca = texto
    publicar()
end

-- `on_click = alternar(@s.id)` — o id chega como argumento.
function alternar(id: string): ()
    for _, s in servicos do
        if s.id == id then
            s.ativo = not s.ativo
            toast({ message = `{s.nome}: {if s.ativo then "ativo" else "parado"}`, kind = "info" })
            break
        end
    end
    publicar()
end
```

```gss
/* views/styles/app.gss — só aparência */
:root {
  --fraco:  #7F849C;
  --linha:  #313244;
}

.tela     { width: fill; height: fill; padding: 16; spacing: 12; }
.topo     { width: fill; align_y: center; spacing: 12; }
.titulo   { size: 18; bold: true; }
.contador { size: 12; color: var(--fraco); }
.lista    { width: fill; spacing: 6; }
.linha    { width: fill; align_y: center; spacing: 10; padding: 8 10;
            border_radius: 6; border_width: 1; border_color: var(--linha); }
.nome     { size: 13; }
.vazio    { size: 12; color: var(--fraco); }
```

E o `src/main.rs`, que não muda quase nunca — janela e aplicativo moram no
cabeçalho do template (ver "A janela, no `screen`"), e o `main.rs` só diz qual
arquivo abre:

```rust
use glacier_ui::GlacierDaemon;

fn main() -> glacier_ui::iced::Result {
    // Sem `.main_template`, o runner abre `views/app.gv`.
    GlacierDaemon::new().main_template("views/servicos.gv").run()
}
```

### O `main.rs`: o mínimo de Rust

O `GlacierDaemon` tem uma API em Rust (`.title`, `.main(|motor| …)`, `.tray`), mas
**quase tudo o que ela faz também se escreve no markup**. A regra deste projeto:
**Rust só para o que o markup não expressa.** Antes de escrever uma chamada,
procure a forma no cabeçalho do template.

| Chamada em Rust | No markup |
|---|---|
| `.main_template("views/app.gv")` | **é a forma markup.** Sem ela, o runner abre `views/app.*` |
| `.title("Meu app")` | `screen(title = "Meu app")` — **vence** o `.title` |
| `.main_size(900.0, 600.0)` | `screen(size = "900 600")` — **vence** o `.main_size` |
| `.main_window(Settings)` | `app(decorations = false, icon = "…", min_size = "…", max_size = "…", fixed_size = "…", resizable = false, application_id = meu-app)` (ou num `screen` avulso, raiz do arquivo). Posição inicial e `platform_specific` só em Rust |
| `.child_window(f)` | tamanho e moldura de cada filha na chamada: `open_window("nome", { size = "420 300", decorations = false })`; o resto (`platform_specific`…) só em Rust |
| `.single_instance("id")` | `app(id = id, single_instance = true)` |
| `.remember_window_geometry(true)` | `app(id = id, remember_geometry = true)` |
| `.storage_dir(dir)` | sai do `id` do `app` (`~/.local/share/id`); outro diretório só em Rust |
| `.tray(cfg)` + `.on_tray(f)` | `tray` com `item`/`check`/`separator`; `tray:open`, `tray:quit` e `notifications:toggle` o runner trata sozinho |
| `.style(style::FUSION)` | `on_click="style:fusion"` num botão troca em tempo de execução; o estilo **inicial** só em Rust |
| `.font_named("Inter", bytes)` / `.default_font(…)` | `font(src = "views/assets/fonts/Inter.ttf", family = Inter)` no `resources` do `app`, e `app(font = Inter)` para torná-la a padrão. Depois, `font="Inter"` / `font_family: Inter`. Só os bytes embutidos com `include_bytes!` ficam em Rust |
| `.antialiasing(false)` | `app(antialiasing = false)` |
| `.reload_period(d)` / `.toast_period(d)` | `app(reload_period = 500, toast_period = 250)` (milissegundos) |
| `.assets`, `.lua_extension`, `.on_message`, `.on_close` | só em Rust |

Dentro de um `.main(|motor| …)`:

| Chamada no `.main` | No markup |
|---|---|
| `register_component("app", "views/app.gv")` + `set_initial_screen("app")` | `.main_template("views/app.gv")` |
| `register_component("detalhe", "views/detalhe.gv")` | `link(rel = import, href = "views/detalhe.gv")` (`as="detalhe"` troca o nome) |
| `load_stylesheet("views/app.gss")` | `link(rel = stylesheet, href = "views/app.gss")` |
| `define_data("paises", json)` | `link(rel = data, as = paises, href = "views/paises.json")` |
| `define_data("qtd", "1")` | `script` com `function init() ctx.qtd = "1" end` |
| `register(Box::new(MeuComponente))` | **só em Rust** — é o motivo legítimo de ter um `.main` |

Duas regras valem para todas as linhas: **o `screen` vence o builder** (apague
`.title`/`.main_size` e escreva no template), e **`app` e `tray` só são lidos
do template principal**, e só quando ele vem do padrão ou de `.main_template(…)` —
um `.main(|motor| …)` escrito à mão não diz qual é, então o `app` e a `tray`
dele são ignorados. Um app com bandeja não precisa de `.main`: a lógica no `script` Luau (`notify`,
`toast`, `ctx`) mantém o `main_template` e a `tray` lida. Uma tela **sem** lógica em Rust (a lógica no `script` Luau)
é só `GlacierDaemon::new().main_template("…").run()`; uma com `impl Component`
precisa do `.main`, e só dele:

```rust
GlacierDaemon::new()
    .main(|motor| {
        let _ = motor.register(Box::new(Contador::new()));
        motor.set_initial_screen("contador");
    })
    .run()
```

## O que custa num quadro, em ordem

Antes de otimizar qualquer coisa, saiba onde o tempo vai. Numa tela de **111 nós
com 20 caixas pintadas**, janela de 900×720:

| | por quadro |
|---|---|
| Pintar as caixas | **~45 ms** |
| Layout, texto e o resto do `iced` | ~50 ms |
| O motor glacier montar a árvore | **0,07 ms** |

O motor é seiscentas vezes mais barato que a pintura. **Quase nunca é ele.** Uma
tela de 300 nós sem fundo nenhum roda mais rápido que uma de 111 nós pintada.

## As três regras de estilo que mais pagam

Toda caixa com fundo, borda ou canto arredondado vira um retângulo que a GPU
sombreia **por pixel**. O custo é da **área**, não da quantidade — e as camadas
se somam onde se sobrepõem.

### 1. Não pinte a janela inteira

O tema já pinta o fundo. Um `background` de mesma cor num nó `width: fill;
height: fill` é uma camada redobrada em **cada pixel da tela**, invisível e cara.

```gss
/* não */
.tela    { width: fill; height: fill; background: var(--bg); }
.conteudo { width: fill; height: fill; background: var(--bg); }

/* sim — a cor vive no theme.json, e o resto herda */
.tela    { width: fill; height: fill; }
.conteudo { width: fill; height: fill; }
```

Num app real isto apareceu **nove vezes**, incluindo duas camadas empilhadas no
mesmo arquivo. Removê-las não mudou um pixel na tela e foi o maior ganho isolado.

Se o fundo precisar diferir do tema, **mude o tema** — não pinte por cima.

### 2. Menos camadas sobrepostas

Um `groupbox` dentro de um `frame` dentro de um container pintado são três
passadas na mesma área. Escolha uma. Antes de acrescentar um fundo, pergunte o
que já está pintado ali embaixo.

### 3. Canto arredondado só nas caixas pequenas

Arredondar exige matemática de distância em cada pixel do retângulo — inclusive
no meio dele, longe dos cantos. Numa caixa que ocupa a tela, isso é caro e o
detalhe de 7px quase não se nota; num crachá ou botão, é barato e faz a
aparência. Guarde o `border_radius` para as caixas pequenas.

## Como medir, em vez de adivinhar

Três variáveis de ambiente, todas sem custo quando desligadas:

```sh
GLACIER_PERF=1 ./app                      # relatório por segundo
GLACIER_PERF=1 GLACIER_PERF_STRESS=1 ./app  # mede CAPACIDADE, não demanda
GLACIER_PERF=1 GLACIER_PERF_STRESS=1 GLACIER_NO_PAINT=1 ./app  # sem pintura
```

O relatório reparte o quadro em quatro:

```
render 0.43 méd | dispatch 1.20/quadro (14 msgs) | app 0.05 | resto 15.6ms (90.7%)
```

| Parcela grande | Onde mexer |
|---|---|
| `render` | o motor monta nós demais → `virtualize` numa coluna dentro de `scrollable` |
| `dispatch` | tratamento de mensagem: `update`, Luau, reavaliação |
| `app` | seus ganchos (`on_message`) — um lock disputado aqui trava a UI |
| `resto`, com árvore pequena | `iced`/GPU: layout, texto, **pintura** |

**Duas armadilhas de leitura**, ambas já custaram diagnósticos errados:

- **Sempre use `GLACIER_PERF_STRESS` para julgar velocidade.** Sem ele, um app
  orientado a evento fica ocioso entre eventos e o `intervalo` medido é a
  espera, não o custo. Um app parado já apareceu como "quadro de 19 segundos".
- **Compare com pintura e sem.** Se `NO_PAINT` acelerar muito, o gargalo é
  rasterização e a saída são as três regras acima — não otimizar código.

O procedimento que resolve em dois minutos: rode com `STRESS`, anote o
`intervalo méd`; rode de novo com `NO_PAINT` junto; compare.

## Ver a tela sem abrir janela (Xvfb + software)

Para conferir um layout de verdade — o `glacier test` avalia a árvore mas **não
mede** — rode o app num X virtual com o renderizador de software e capture a tela:

```sh
env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 xvfb-run -a -s "-screen 0 600x1000x24" bash -c '
  ICED_BACKEND=tiny-skia ./target/debug/meu-app >/tmp/app.log 2>&1 &
  sleep 20; import -window root -crop 420x840+0+0 /tmp/tela.png; kill %1'
```

- **`env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11` é obrigatório** numa sessão
  Wayland: sem isso o app abre na janela do usuário, não no Xvfb, e a captura
  sai preta.
- **`ICED_BACKEND=tiny-skia`** dispensa GPU (o Xvfb não tem). Sem ele a captura
  também sai preta.
- Espere (`sleep`) mais que o tempo de abrir: a primeira captura preta costuma
  ser só o app ainda subindo.
- Para depurar um layout, faça uma tela de reprodução mínima (um `script` com
  `on_enter` que semeia `ctx` com dados fictícios) em vez de logar na API.

## Listas longas

Uma lista que não cabe na tela entrega ao `iced` itens que ninguém vê, e ele
mede e desenha todos. `virtualize` monta só os visíveis:

```gv
scrollable(height = fill) {
  column(spacing = 12, virtualize = 300) {
    // 300 = altura de CADA item
    each @servicos as s {
      …
    }
  }
}
```

A altura é **declarada**, não medida (medir exigiria o layout, que é o trabalho
a evitar). A coluna precisa ser filha direta do `scrollable`. Errar a altura
desalinha a barra de rolagem, não quebra a tela.

Só vale para listas que **não cabem** na tela: com poucos itens ela não age, de
propósito.

## Como se escreve um `.gv` e um `.gss` aqui

A convenção vale para **todo** template (`.gv`) e toda folha do projeto — os que já
existem e os que vierem. O motor só conhece a grafia em minúsculas (`textinput`,
`min_size`); qualquer outra é `UnknownComponent` ou um atributo ignorado com aviso.

**1. Tags do motor em minúsculas, atributos em `snake_case`.**

```gv
// não
column(spacing = 10) {
  textinput(on_change = salvar(), min_size = [200, 100])
}  // sim
column {
  textinput(on_change = salvar(), min_size = [200, 100])
}
```

**A exceção é obrigatória, não estilística:** a tag de um componente do app é
resolvida pelo **nome com que ele foi registrado**, e a busca é sensível a
caixa — `MeuCartao` funciona, `meucartao` é `UnknownComponent`. Isso dá à
convenção uma propriedade que vale de graça: numa tela, `CamelCase` significa
"componente deste app" e minúscula significa "widget do motor".

**2. O texto de um `text` é o primeiro argumento, não o atributo `content`.**

```gv
text(content = "Serviços ativos")  // não
text("Serviços ativos")  // sim
```

Interpolação continua valendo: `text("Olá, {usuario}")`. O atributo `content` segue
funcionando e não vai sumir; só não é a forma que se escreve aqui.

**3. Estilo mora no `.gss`; o markup fica com estrutura.**

Cor, tamanho, espaçamento, padding e largura de caixa saem do `.gv` e viram uma
**classe com nome de papel**:

```gv
text("Último salvamento", class = rotulo)
```
```gss
.rotulo { size: 12; color: var(--fraco); }
```

Três coisas continuam inline, porque não são estilo: **valor dirigido por dado**
(`background="{cor}"`), **medida com significado de widget** (o `size` de uma
roda de cor, o `width` de um `spinbox` — que é a largura do *campo*, não a do
conjunto) e **estrutura/ação** (`value`, `items`, `slot`, `on_click`).

**4. Indentação de dois espaços**, nos dois arquivos.

**5. No `.gss`, propriedades também em `snake_case`** — `border_radius`,
`border_width`, `border_color`, `align_x`, `align_y`, `text_align`,
`text_color`, `max_width`, `max_height`, `font_family`. Cores nomeadas em
`:root` e usadas por `var(--nome)`, nunca um hexadecimal repetido em cinco
regras.

Uma exceção obrigatória: dentro de `@media` o nome é uma **feature do CSS**, não
uma propriedade do motor — `@media (max-width: 720)` funciona, `max_width` é
erro.

### Por que isso importa mais do que parece

Uma propriedade de estilo que o motor não conhece é **ignorada com aviso**, não
é erro: um `border-bottom:` (que não existe — a borda é dos quatro lados) some
em silêncio no meio de um `.gss` grande. Concentrar o estilo num arquivo só, com
nomes de papel, é o que torna esse aviso fácil de ver.

Do lado do markup vale o simétrico: quanto menos atributo por tag, mais óbvio
fica quando um deles **não é** o que parece — `value` num widget de valor é
*nome de chave*, não interpolação; `width` numa prop de builtin costuma ser a
largura de um filho, e um `fill` ali colapsa o widget sem erro nenhum.

## O catálogo de widgets

São **119 tags**. Nenhuma precisa ser registrada, importada ou configurada: o
motor conhece as primitivas e a lib auto-registra os builtins antes de a
primeira tela existir. Se a tag está nesta seção, ela funciona.

Como saber, olhando uma tela, o que é o quê:

| tag | o que é | onde mora |
|---|---|---|
| `column`, `textinput` | **primitiva** do motor | `src/parser.rs` + `src/widget.rs` |
| `card`, `tabbar` | **builtin** da lib (template de markup) | `src/builtins/` |
| `MeuCartao` | **componente deste app** | um `.gv` seu |

Builtins também respondem em minúscula colada (`card` == `card`). A
convenção deste projeto usa minúscula para tudo do motor/lib e `CamelCase` só
para o que é seu — assim a caixa da letra já diz de onde a tag vem.

**Como ler uma entrada deste catálogo.** Cada widget traz os atributos que só
ele entende, com o valor aceito e o default; os atributos genéricos (`class`,
`width`, `padding`, `background`, `hidden`…) valem em todos e estão numa seção
só, logo abaixo. Quando o widget lê uma coleção, a forma exata do JSON está
junto, com um exemplo de como o script a produz. Atributos e tags se escrevem em `snake_case`, em minúsculas; as tabelas mostram
essa grafia.

### O esqueleto de um `.gv`

Uma **tela** (uma janela) e um **componente** (um pedaço importado por outra
tela) têm o mesmo formato; o que muda é a raiz:

```gv
screen(title = Painel, size = [1080, 760], min_size = [900, 640]) {
  resources {
    link(rel = stylesheet, href = "views/app.gss")
    link(rel = theme, href = "theme.json")
    link(rel = import, href = "views/cartao.gv")
    link(rel = data, as = paises, href = "dados/paises.json")
    script(src = "scripts/app.luau")
    dialog("… corpo do modal …", name = config)
    component("… um componente local, sem arquivo …", name = Rotulo)
  }
  column("… o layout …", class = tela)
}
```

```gv
component {
  props {
    prop(name = titulo, type = string)  // sem default = obrigatória
    prop(name = cor, default = #89B4FA)
    prop(name = ativo, type = bool, default = false)
  }
  container(class = cartao, background = @cor) {
    text("{titulo}")
    slot
    // o conteúdo de quem usa
  }
}
```

O `props` é um **contrato**: com ele declarado, uma prop que ninguém declarou
vira erro na hora (é onde um `labl="…"` deixa de ser invisível), e uma
obrigatória que faltou também. Sem `props`, nada é checado — a regra antiga
continua valendo para quem não quer o contrato.

**Props tipados.** O `type =` declara o tipo: `string`, `number`, `bool`,
`list`, `object`, `action`, `component` (sem `type`, qualquer valor passa). Um
literal do tipo errado no uso é **erro** (`Selo(ativo = "sim")` com
`type = bool`); um valor vindo do contexto do tipo errado **avisa uma vez** no
stderr.

**Componente recebido por atributo.** Uma prop pode levar o **nome de outro
componente**, e o template o desenha com `render` ou o usa de `fallback`:

```gv
component {
  props {
    prop(name = titulo)
    prop(name = itens)  // o NOME da chave
    prop(component, name = cabecalho)  // o valor é um componente
    prop(component, name = vazio, default = "")  // opcional
  }
  column {
    render(component = @cabecalho, titulo = @titulo)
    each @itens as i(fallback = @vazio) {
      text("{i.nome}")
    }
  }
}
```
```gv
lista(titulo = Serviços, itens = servicos, cabecalho = TituloGrande, vazio = NenhumServico)
```

- `render(component = @x, …)` é a tag `X(…)` com o nome vindo de dado. Como
  ele se comporta, de onde o nome vem e quando não usar estão em "O `render`",
  logo depois de "Estrutura de template".
- `prop(component, name = "…")` — o marcador vai **sem valor** — diz que a prop
  é um componente. O motor confere o nome no uso (escrito, de `{chave}`, do
  `default` ou do `spread`) mesmo que nada o desenhe ainda, e a extensão do VS
  Code faz o valor virar link para a declaração. Sem o marcador funciona igual,
  mas o valor é só texto: sem checagem no uso e sem link. `component="X"` com
  valor é erro de parse — o nome vem de quem usa.
- O nome também pode vir do script: `ctx.cabecalho = "TituloCompacto"` troca o
  componente na tela, sem condicional no markup.

Três formas de trazer outro template:

| forma | quando |
|---|---|
| `link(rel = import, href = "views/cartao.gv")` | no `resources`, registra pelo nome do arquivo |
| `import(name = Cartao, from = "views/cartao.gv")` | quando o nome do componente difere do arquivo |
| `include(src = "views/pedaco.gv")` | cola o conteúdo ali, sem virar componente |

Os `rel` que existem são seis: `stylesheet`, `import`, `component` (o mesmo que
`import`), `data` — que carrega um JSON numa chave de contexto, e aí `as`/`name`
é obrigatório —, `theme` e `style` (um estilo do app, com `as`; ver "Modo claro
e escuro: `link(rel = style)`"). Qualquer outro é erro na carga, com a lista na
mensagem.

O `dialog` tem seção própria ("O `dialog` — o modal com corpo em markup"),
com o `actions` (e o `buttons=` antigo) nos mínimos detalhes.

**O aplicativo é a raiz do arquivo.** O que é do aplicativo — instância única,
geometria lembrada, diretório de dados, a janela principal, a bandeja — mora no
`app`, que envolve o arquivo inteiro; as telas são `screen` filhas dele. O
runner lê o `app` **antes** de abrir qualquer janela, no template principal
(o `views/app.gv` padrão, ou o de `.main_template("…")`).

```gv
app(id = meu-app, single_instance = true, remember_geometry = true, size = [960, 700], min_size = [640, 480], icon = "views/assets/icone.png") {
  resources {
    link(rel = stylesheet, href = "views/app.gss")
    component("…", name = Rotulo)  // global: vale em todas as telas
    tray(icon = "views/assets/icone.png", tooltip = "Meu app") {
      item(label = Abrir, on_click = tray.open())
      check(label = Notificações, checked = @__notifications, on_click = notifications.toggle())
      item(label = "Sincronizar agora", on_click = sincronizar())
      separator
      item(label = Sair, on_click = tray.quit())
    }
  }
  screen("…", name = painel, initial = true, title = Painel)
  screen(name = ajustes, title = Ajustes, src = "views/ajustes.gv")
}
```

| no `app` | o que faz |
|---|---|
| `id` (obrigatório) | nome do diretório de dados (`~/.local/share/id`, `%APPDATA%\id`) — onde a geometria e o global `storage` gravam — e chave da instância única. Letras, dígitos, `-`, `_` e `.` |
| `single_instance="true"` | uma segunda execução foca a primeira e sai |
| `remember_geometry="true"` | tamanho e posição da principal gravados ao fechar e restaurados ao abrir (no Wayland, só o tamanho) |
| `size` | tamanho inicial da janela principal, `"1080 760"` |
| `min_size` / `max_size` | limites do redimensionamento |
| `fixed_size` | tamanho, mínimo e máximo de uma vez, sem redimensionar — não convive com os quatro acima (erro de parse) |
| `resizable` | `"false"` trava o redimensionamento |
| `decorations` | `"false"` tira a moldura do sistema, para uma titlebar própria com `window:drag`/`window:close` |
| `icon` | ícone da janela (herdado pelas filhas), com o caminho de um `link(href)` |
| `application_id` | o app id do Linux (Wayland/X11: agrupa as janelas no dock e casa com o `.desktop`); vale para as filhas também |
| `font` | a família padrão de todas as janelas — uma registrada por `font` (abaixo) ou pelo builder |
| `antialiasing` | `"false"` desliga o MSAA |
| `reload_period` / `toast_period` | período do hot-reload e da expiração de toasts, em **milissegundos** inteiros positivos |
| `busy_buttons` | `true`: todo `button` com `on_click` (e o `type = submit` de um `form`) fica desabilitado enquanto o handler está suspenso (num `fetch`, num diálogo) — ver "Botão ocupado automático" |
| `busy_release` | `toast`: o primeiro `toast` da ação libera o botão (a resposta chegou), sem esperar o handler terminar |
| `imports` | local é o **padrão**: o `as = X` de um `link(rel = import)` vale só no arquivo que importou; `global` é o opt-out depreciado, e nome do app inteiro só com `global = true` no `app.gv` |
| `gss_strict` | `true`: propriedade desconhecida no `.gss` é **erro**, não aviso |
| `gss_color` | `legacy` (depreciado): volta ao sentido antigo, em que o `color` de `button` é o fundo. Sem ele vale o CSS (o padrão): `background` é o fundo e `color` a cor do conteúdo em **todo** widget |
| `mono_font` | a família que `font: mono` resolve (sem ela, a mono do sistema) |

**Fontes no markup.** `font(src = "views/assets/fonts/Inter.ttf", family = Inter)`
no `resources` do `app` registra a fonte; o arquivo é lido pela mesma fonte
de assets dos templates (vale num binário com `.assets(…)`). Depois, `font="Inter"`
no markup, `font_family: Inter` no `.gss` ou `app(font = Inter)` como padrão.
`font` fora do `resources` do `app`, `font` sem `src` e um período que não
seja inteiro positivo são erro de parse.

| na `screen` | o que faz |
|---|---|
| `name` | o nome de `navigate_to`/`open_window`; com `src`, vale o nome do arquivo |
| `initial="true"` | a tela que abre primeiro (uma só; sem nenhuma vale a primeira) |
| `title` | título da barra; acompanha a navegação. Numa tela com `src`, o do manifesto **vence** o do arquivo |
| `src` | o arquivo da tela (raiz `screen`/`component`); sem `src` o corpo é escrito ali. Sem corpo nem `src`, a tela é servida por um `impl Component` registrado no `.main` |

**As telas são registradas sob demanda.** No boot entra só a `initial`; as
outras são registradas na primeira navegação até elas (ou no `open_window`).
Por isso o `init` de uma tela secundária **não** roda no start, e um componente
declarado no `resources` dela só existe depois disso. Uma janela aberta numa
tela do app (`open_window("ajustes", …)`) carrega só as declarações globais e
essa tela — o `script` da principal não roda de novo nela.

A `screen` sob o `app` é **só conteúdo**: `size`, `icon` e o resto da janela
nela são erro de parse. O tamanho e a moldura de uma janela **filha** vão na
chamada — `open_window("ajustes", { size = "420 300", decorations = false })`,
onde o nome é o de uma tela do app. `app` e `tray` **só existem na raiz**; dentro do `resources` de uma
tela são erro. Os nomes de componente são do app inteiro: repetir um (numa tela
e no `resources` do app, ou em duas telas) é erro.

Um arquivo avulso com raiz `screen` segue sendo uma tela válida, e é o que o
`src` aponta.

A `tray` pede a feature `tray` do `glacier-ui` no `Cargo.toml`, e com ela
**fechar a última janela não encerra o app**: ele se recolhe para a bandeja.

| item | atributos |
|---|---|
| `item` | `label` (obrigatório), `on_click`, `id` |
| `check` | os mesmos, mais `checked="{chave}"` (verdade vem do tipo) |
| `separator` | nenhum |

- `tray:open` reabre/foca a principal, `tray:quit` encerra e
  `notifications:toggle` liga e desliga as notificações do sistema —
  `{__notifications}` é o estado dele. O runner trata os três sozinho.
- Qualquer outra ação vai ao script da tela principal, que continua vivo com a
  janela recolhida.
- `label` e `checked` aceitam `{chave}` do contexto da principal, e o menu
  acompanha quando ela muda.

O builder em Rust (`.single_instance`, `.remember_window_geometry`,
`.storage_dir`, `.tray` + `.on_tray`, `.main_window`, `.antialiasing`,
`.toast_period`, `.default_font`…) continua existindo e **vence** o markup onde é
usado — ele é para o que o markup não expressa.

**Arquivos do app: `__data_dir`.** Com o diretório de dados definido (pelo
`app(id)` ou pelo `.storage_dir`), o motor o semeia na chave `__data_dir` de
toda janela, antes do `init`. É onde o script grava arquivos próprios — cache de
imagem, downloads — sem calcular caminho nenhum:

```lua
local caminho = `{ctx.__data_dir}/cache/{id}.jpg`
download_file(url, caminho)
```

**Migrando um `main.rs` do padrão antigo.** Cada linha do builder tem o seu
lugar no markup; o que sobra no `main.rs` é o que só Rust faz (um `Component` em
Rust, `lua_extension`, fontes embutidas, um contorno de driver):

| no `main.rs` antigo | no markup |
|---|---|
| `.main(\|m\| { m.register_component("app", "views/app.gv"); m.set_initial_screen("app") })` | nada — o runner abre `views/app.gv`; outro arquivo é `.main_template("views/x.gv")` |
| `.main_window(Settings { decorations: false, … })` | `app(decorations = false)` |
| `.main_window(Settings { icon: …, … })` + `include_bytes!` | `app(icon = "views/assets/icone.png")` — o arquivo vai para `views/`, que o pacote leva |
| `.child_window(\|_, s\| s.decorations = false)` | `open_window("tela", { decorations = false })` na chamada (a `screen` não leva atributo de janela) |
| `.font_named("Inter", include_bytes!(…))` + `.default_font(…)` | `font(src = "views/assets/fonts/Inter.ttf", family = Inter)` no `resources` do `app` + `app(font = Inter)` |
| `.antialiasing(false)`, `.toast_period(…)`, `.reload_period(…)` | `app(antialiasing = false, toast_period = 250, reload_period = 500)` |
| `Settings { platform_specific: … application_id … }` | `app(application_id = meu-app)` |
| `exit_on_close_request: false` | nada — o runner liga quando precisa |
| `.storage_dir(diretorio_de_dados())` | `app(id = meu-app)` |
| `.remember_window_geometry(true)` | `app(…, remember_geometry = true)` |
| `.single_instance("meu-app")` | `app(…, single_instance = true)` |
| `.tray(TrayConfig { … })` + `.on_tray(…)` | `tray` com `item`/`check`/`separator` |
| `motor.define_data("cache_dir", dados.join("cache"))` | `{ctx.__data_dir}/cache` no script |

**O `.main(|motor| …)` roda depois do manifesto.** Com `.main_template` (ou um
`views/app.*` que seja um manifesto), o runner lê o `app`/`tray`, registra as
telas e só então chama o `.main` — que existe para o que o markup não expressa:
`motor.register(Box::new(MeuComponente))`, a lógica em Rust de uma tela declarada
sem corpo e sem `src`. Sem registro com o nome dela, o app não sobe.

### O que vale em qualquer tag

Estes atributos o motor lê em **todo** nó, primitiva ou builtin. Não os procure
na tabela de cada widget:

| atributo | valor aceito |
|---|---|
| `class` | uma ou mais classes separadas por espaço: `class="cartao destaque"` |
| `id` | um nome; casa `#nome { }` no `.gss`, que vence a classe |
| `width`, `height` | `fill`, `fill 2`, `shrink` ou um número (`"240"`). Qualquer outra coisa vira `shrink`, **sem aviso** |
| `padding` | 1, 2 ou 4 números: `"12"`, `"8 16"` (vertical horizontal), `"8 16 8 16"` (topo direita baixo esquerda). **Três números viram zero**, em silêncio |
| `spacing` | um número; o vão entre os filhos de uma `column`/`row`/`grid`/`flow` |
| `align_x`, `align_y` | exatamente `start`, `center` ou `end`. `left`/`right`/`top` **não existem** e caem no default |
| `background` | `#rrggbb` ou `#rrggbbaa` |
| `gradient` | `"180 #1e1e2e #313244"` — ângulo em graus (opcional, default 180) seguido de **duas ou mais** cores, distribuídas por igual. Vence o `background`. Só aceita hex (`var(--x)` de cor nomeada funciona). **Em `button`** pinta o fundo do próprio botão: hover clareia e pressed escurece 10%, `disabled` corta o alfa; `:hover { gradient: … }` no `.gss` vence a derivação |
| `border_radius` | um número, ou um por canto: `"0 6 6 0"` (superior-esquerdo, superior-direito, inferior-direito, inferior-esquerdo) ou `"6 0"` (`a b a b`) |
| `border_width` | um número |
| `border_color` | `#rrggbb`/`#rrggbbaa` |
| `max_width`, `max_height` | um número; o motor embrulha o nó num container que limita |
| `hidden`, `disabled` | expressão ou chave; a verdade vem do tipo (texto só é falso quando vazio). `disabled = @ocupado || !@valido` vale |
| `class:nome` | classe condicional: `class:nav-item--active = @view == "home"` liga e desliga a classe sem montar string |
| `tooltip`, `tooltip_position`, `tooltip_delay` | texto do balão; a posição é `top`/`bottom`/`left`/`right`/`follow`; o atraso até aparecer é `"600ms"`, `"1.5s"` ou um número puro em ms (default: imediato) |
| `whats_this` | ajuda do `QWhatsThis`. Só aparece com o **modo pegajoso** ligado (ação `whatsthis:on`/`off`/`toggle` → chave `__whatsthis`), e aí toma o lugar do `tooltip=` no hover |
| `cursor` | `pointer`, `text`, `grab`, `grabbing`, `move`, `crosshair`, `wait`, `progress`, `help`, `not_allowed`, `none`, e as alças `resize_h`, `resize_v`, `resize_ne`, `resize_nw` (com os apelidos de bússola `n`, `s`, `e`, `w`, `ne`, `nw`, `sw`) |
| `on_press`, `on_double_click` | nome de uma ação; clique em **qualquer** elemento (o `on_click` é do `button`) |
| `font`, `text_align`, `text_color`, `size`, `bold`, `color` | o texto **dentro** do nó |
| `virtualize` | só numa `column`/`row` dentro de `scrollable` — ver "Listas longas" |
| `x`, `y`, `anchor` | só num filho de `stack` — ver Sobreposição |
| `form_control` | liga o campo à `form` que o envolve; com `rules="…"`, `msg="…"`, `pattern="…"` o motor valida esse campo no envio (ver "Validação declarada no próprio `form`") |
| `if`, `else`, `else_if`, `each`, `slot` | diretivas; ver "Estrutura de template" (`for_each`/`var` são a forma antiga do `each`) |
| `platform` | `desktop`, `web` ou `android`: não batendo com a plataforma do app, o nó **desaparece** da árvore (como `import`/`link` ausentes) — sem aviso. Combina com `if` no mesmo nó. Ver "Responsivo: o tamanho decide" |
| `on_app_event` | ação chamada quando o script da janela faz `app.emit("acao")` — é como um componente entrega um comando sobre o **próprio `state`** a quem não é dono dele. Só escuta quem está no ramo avaliado; várias instâncias da mesma ação recebem todas. Ver "Alcançar o estado de uma instância" |

Cor sempre em hexadecimal — não há `rgb()`, nem nome de cor, nem `transparent`
(o equivalente é `#00000000`).

`font` aceita `mono`/`bold` de fábrica, mais qualquer **família registrada** pelo
app no lado Rust (`GlacierDaemon::font_named("Inter", bytes)`) — o mesmo caminho
serve o `font_family` do `.gss`. Um nome não registrado cai na fonte padrão, sem
aviso. A chave `__fonts` (o motor a semeia) traz a lista, para um
`combo(items = __fonts)` ou o `fontselect`.

### Como um widget lê os seus dados

Três formas, e confundi-las é a causa mais comum de "o widget aparece vazio".

**1. Nome de chave.** `value`, `items`, `options`, `checked`, `group`, `open`,
`selected`, `sizes`, `widths` — todos recebem o **nome** de uma chave do
contexto, sem chaves:

```gv
slider(::value = @volume, min = 0, max = 100)  // sim
slider(value = @volume)  // NÃO: procura a chave "42"
```

É o que permite duas instâncias do mesmo widget sem estado por instância, e é
por isso que o erro não dá mensagem: `"42"` é um nome de chave válido.

**2. Valor interpolado.** Tudo que é texto exibido ou cor: `background="{cor}"`,
`title="{s.nome}"`, `active="{aba}"`. Aqui as chaves são obrigatórias.

**3. Chave *ou* JSON literal.** Alguns atributos aceitam os dois — o motor tenta
parsear o valor como JSON e, se não for JSON, trata como nome de chave:

| atributo | onde |
|---|---|
| `bands` | `gauge` |
| `colors` | `piechart`/`donut` |
| `items` | `tumbler`, `rubberband` |
| `columns` | `tableview`/`tableheader` (JSON de colunas **ou** especificação de trilhas) |

Todo o resto que é lista (`linechart(items)`, `listview(items)`,
`treeview(items)`; o laço `each` quer `@chave`) é **só nome de chave**. Uma
lista literal no atributo não existe ali.

**Uma chave que não existe, ou um JSON inválido, não dá erro:** o widget
renderiza vazio. Semear a chave no `init` do script é o que evita isso.

### O par `value` + `active`/`open`/`selected`

Vários widgets pedem os dois, e parece redundância:

```gv
tabbar(::items = @abas, ::value = @aba, active = @aba)
```

`value="aba"` é o **nome da chave que o clique escreve**; `active="{aba}"` é o
**valor que o markup lê** para decidir qual aba está destacada. Um é escrita, o
outro é leitura. Escrever `active="aba"` (sem chaves) compara o valor da aba
ativa com a string literal `"aba"` — nada nunca fica ativo, e não há erro.

### Layout e estrutura

**`column` / `row`** — empilham na vertical / horizontal. Sem atributo
nenhum são `shrink` nos dois eixos. `spacing` é o vão **entre** os filhos,
`padding` é a margem interna da caixa, `align_x`/`align_y` alinham o conteúdo no
eixo transversal.

**`container`** — embrulha **um** filho. É onde `background`, `border_*` e
`max_width` fazem efeito de verdade; uma `column` também aceita, mas o
container é o nó que existe para isso. Com mais de um filho, só o primeiro
aparece.

**`safearea(top = true, bottom = true)`** — um `container` cujo `padding` são os
**insets reais do sistema** (barra de status, botões ou gesto de navegação, recorte
do notch, teclado) nos lados nomeados. Existe porque o app android é desenhado **por
trás** das barras; a alternativa de antes — padding fixo escrito à mão — erra em
aparelho com notch, em rotação e com o teclado aberto.

| atributo | default | o que faz |
|---|---|---|
| `top` / `right` / `bottom` / `left` | `false` | **escolhe os lados** que recebem o inset. Nenhum ligado é nenhum padding: a tag fica um container neutro |

Fora do Android os insets são zero, então a tag é **inofensiva** — o mesmo markup
serve as três plataformas, e o `glacier test --layout` não vê diferença. No `.gss`
os mesmos valores aparecem como `--safe-top`, `--safe-right`, `--safe-bottom`,
`--safe-left`, já resolvidos (`padding: var(--safe-top)` sem declarar nada); uma
declaração sua no `:root` sobrepõe.

**`grid(columns = "…")`** — grade real: a largura de uma coluna é medida em
**todas** as células dela, não só na primeira linha.

| atributo | valor |
|---|---|
| `columns` (default `"1"`) | ou um número (`"3"` = três colunas automáticas), ou uma **especificação de trilhas** |
| `row_spacing` | vão vertical; sem ele, usa o `spacing` |

A especificação de trilhas é uma lista separada por espaço, e vale também no
`splitter(sizes)` e no `tableview(columns)` quando não é JSON:

| token | o que faz |
|---|---|
| — | largura fixa em pixels |
| `fill` | divide o que sobrou, peso 1 (`flex` é apelido) |
| `fill2`, `fill-2`, `fill_2` | o mesmo, com peso 2 |
| `auto` ou `*` | o que o conteúdo pedir |

Um token que não é nenhum desses vira `auto`, em silêncio.

**A pegadinha do número solto:** num `columns=`, `"3"` sozinho quer dizer *três
colunas automáticas*; na chave de `widths` de um `tableview`, `"160"` quer
dizer *uma coluna de 160px*. É a mesma gramática lida de dois modos, porque as
duas leituras são o que cada lugar precisa.

```gv
grid("…", columns = "140 fill 80", spacing = 8, row_spacing = 4)
```

**`flow`** — como uma `row`, mas quebra a linha quando não cabe. `spacing`
horizontal, `row_spacing` vertical.

**`scrollable(direction = vertical)`** — área rolável. `direction` aceita
`vertical` (default), `horizontal`/`h`/`x`, e `both`/`xy`.

**`space`** — espaço vazio. Sem `width`/`height` é o empurrador flexível: dentro
de uma `row` enche só a **largura** (joga o resto para a direita) e dentro de uma
`column` só a **altura**. O eixo transversal é `shrink` — antes da 0.182.4 era
`fill` nos dois, e uma `row` com `space` ao lado de um `scrollable(height = fill)`
ficava com a metade da tela de altura. `width`/`height` declarados sempre vencem.

**`rule`** — linha divisória. `direction="v"` (ou `vertical`) para vertical;
qualquer outra coisa é horizontal.

**`splitter(:sizes = paineis)`** — painéis com alça arrastável entre cada par.
Cada filho direto é um painel.

| atributo | valor |
|---|---|
| `sizes` | **nome da chave** que guarda a especificação de trilhas (`"240 fill"`); o arrasto reescreve a chave |
| `vertical="true"` ou `direction="v"` | empilha na vertical |
| `handle` (default `6`, entre 2 e 24) | espessura da alça |
| `min` (default `60`) | tamanho mínimo de um painel, em pixels |

**`stack`** — empilha os filhos **no mesmo espaço**, o primeiro embaixo. É a
única tag em que `x`, `y` e `anchor` de um filho significam alguma coisa:

```gv
stack(width = fill, height = fill) {
  image(source = "fundo.png")  // camada de baixo
  text("v1.2", anchor = bottom-right, class = marca)
  container(x = 20, y = 14, class = etiqueta) {
    text("beta")
  }
}
```

`anchor` aceita os nove cantos: `top-left` (o default de qualquer grafia
desconhecida), `top`, `top-right`, `left`, `center`, `right`, `bottom-left`,
`bottom`, `bottom-right`. Hífen ou sublinhado, tanto faz. `x`/`y` são pixels a
partir do canto superior esquerdo e **ignoram** o `anchor`.

`stack` não pinta fundo por si; o motor insere uma camada base para o
`background` funcionar, mas a caixa que você quer colorida ainda é um
`container` dentro dele.

**`mdiarea` + `mdisubwindow`** — janelas internas, arrastáveis pela barra de
título e redimensionáveis pelo canto inferior direito.

| atributo do `mdisubwindow` | valor |
|---|---|
| `title` | texto da barra |
| `x_var`, `y_var` | **nomes de chave** onde a posição é gravada durante o arrasto |
| `w_var`, `h_var` | idem para o tamanho |
| `default_w` (320), `default_h` (220) | tamanho inicial, enquanto a chave ainda está vazia |

Sem as chaves, a janela não se move: o arrasto grava no contexto, e é do
contexto que a posição é lida no próximo quadro. Sem `x_var`, o `mdiarea` dá a
cada janela uma posição em cascata (`20 + i·24`).

### Texto e exibição

**`text`** — o conteúdo é **filho**, não atributo:

```gv
text("Serviços ativos", class = titulo)
text("Olá, {usuario}")
```

`size`, `bold`, `color` e `text_align` existem inline, mas o lugar deles é uma
classe no `.gss`. O atributo `content="…"` continua funcionando e é o que os
builtins usam internamente.

**`text(selectable = true)`** — o mesmo texto, mas selecionável e copiável (arrastar o
mouse, Ctrl+C, menu do botão direito). Por baixo é um `textarea(readonly)` sem
borda nem fundo.

**`prose`** — texto de **leitura**: parágrafos com negrito, itálico, código e links
no meio da frase, mais títulos, citações, listas e figuras. É o único lugar onde esse
estilo existe: `b`, `i`, `a`, `p` e os blocos abaixo **fora** de um `prose`
dão erro (`'b' só existe dentro de um prose`), de propósito — o `text` fica simples.

```gv
prose(class = corpo) {
  h2("Manchete")
  p {
    span("Olá,")
    b("{usuario}")
    span("! Veja")
    code(".gss")
    span("e")
    a("o site", href = "https://exemplo.com")
    span(".")
  }
  blockquote {
    p("Foi uma decisão difícil.")
    footer("Ana Souza")
  }
  figure {
    img(src = "fotos/praia.png", alt = Praia)
    figcaption {
      span("A praia ao")
      b("amanhecer")
      span(".")
    }
  }
  ul {
    li("um")
    li("dois")
  }
}
```

| Bloco | Contém |
|---|---|
| `p`, `h1`…`h6` | texto e as tags inline |
| `blockquote` | `p`s e, opcional, `footer`/`cite` com a autoria |
| `ul`, `ol` | `li`s |
| `figure` | um `img` e, opcional, um `figcaption` (texto rico) |
| `img`, `pre`, `hr` | imagem sem legenda, código, régua |

Inline: `b`/`strong`, `i`/`em`, `code`, `u`, `s`/`del`, `span color="#…"`, `a`.
O `prose` só contém blocos (texto solto ou `b` direto nele é erro de carga, com
linha e coluna), e um bloco de texto só contém texto e tags inline.

Um `a` abre o navegador do SO com `href`, troca de tela com `navigate_to` ou dispara
uma ação com `on_click` (nessa ordem de precedência). Com o teclado, **Tab** entra no
parágrafo e anda de link em link, **Enter**/**Espaço** ativam. O link sublinha sob o
cursor e, em foco de teclado, ganha fundo.

**No `.gv`** o texto é sempre um atributo, e o primeiro argumento sem nome vale como
`content` nas tags que carregam texto (`b`, `i`, `a`, `span`, `h1`…`h6`, `li`,
`figcaption`, `footer`, `text`, `markdown`). `prose`, `p`, `ul`, `ol`, `blockquote` e
`figure` são só contêineres. **O espaço entre trechos vai dentro das aspas**: a quebra
de linha entre duas tags não conta.

```
prose(class = corpo) {
  p {
    span("Olá, ") b("{usuario}") span("! Veja ")
    a("o site", href = "https://exemplo.com")
  }
  figure {
    img(src = "fotos/praia.png", alt = "Praia")
    figcaption { span("A praia ao ") b("amanhecer") }
  }
}
```

**O texto vem de fora — `syntax` + `content`.** Um `prose` com `content` não tem
filhos: o texto vem de uma chave do contexto (um arquivo lido, o resultado de um
`fetch`, uma linha de banco) e é lido na avaliação.

```gv
prose(syntax = html, content = @artigo)
prose(syntax = markdown, content = @artigo)
prose(syntax = gv, content = @artigo)
// gv: prose(syntax = html, content = "@artigo")
```

`syntax` é `gv`, `html` ou `markdown`; **omitido, vale `gv`**. O valor entra **literal** — um
`{x}` ou `b` dentro dele não é reinterpretado, e o `@` do `.gv` não vira ligação (um
e-mail `a@b.com` fica `a@b.com`). O HTML é lido por um parser tolerante (`p`/`li`
sem fechar, `&amp;`, `&ccedil;`…; `script`, `style`, `iframe` somem; `div` é
transparente).

**Conteúdo de `content` é dado, não código.** Por isso: só `href` com `http`, `https` ou
`mailto` vira link; **`on_click` e `navigate_to` são recusados** (um registro com
`on_click="app::apagar"` não pode disparar uma ação do app); imagem só de caminho
**local** (relativo, sem `..`, sem `http://`) — o resto vira `[imagem recusada: alt]`;
teto de 2 MiB. Um conteúdo ruim **não derruba a tela**: o `prose` mostra o erro em
vermelho (`prose (gv): linha 3: …`).

`selectable="true"` também vale num `prose` escrito no markup (perde estilo, links e
figuras), mas não com `content`.

**`markdown`** — CommonMark como widgets: títulos, ênfase, listas (aninhadas,
numeradas), citação, código, régua, **tabelas** e **imagens locais**. O texto é o filho
(com a indentação comum removida e as quebras de linha preservadas) ou o atributo
`content`. `![alt](foto.png "legenda")`: o título da imagem vira a **legenda** da figura.
Links só abrem `http`, `https` e `mailto`; imagem só local. `{chave}` no texto é
interpolado — um bloco de código com chaves literais precisa vir por uma chave do
contexto. No `.gv`: `markdown(l"""…""", class = md)` (o `l"""` preserva as quebras de
linha; o `"""` simples as colapsaria).

**Qual usar com texto vindo de fora:** Markdown guardado no banco → `markdown(content = @corpo)`
ou `prose(syntax = markdown, content = @corpo)`; HTML de um CMS →
`prose(syntax = html, content = @corpo)`; campos soltos (nome, bio) → `prose { p { b("{nome}") span(" — {bio}") } }`,
estilo no markup e só o texto vindo do dado.

**`audio(name = musica, src = "sons/tema.mp3")`** — um arquivo de áudio **local** (MP3, WAV,
OGG, FLAC) com player: botão ▶/⏸, barra de posição (clicar ou arrastar faz *seek*) e
`m:ss / m:ss`. **Precisa da feature `audio`** do `glacier-ui` (`features = ["audio"]`;
no Linux o `rodio` pede `libasound2-dev` para compilar) — sem ela o player mostra
`erro: feature `audio` desligada`. Atributos: `src` (caminho do arquivo, relativo ao
diretório de trabalho; **não** lê de `embed_assets!`), `name` (identifica a fonte; sem ele
vale o `src`), `controls="false"` (só a fonte, sem player), `autoplay`, `loop`, `volume`
(0 a 1), `on_ended` e `on_error` (nomes de ação). Controle de fora:
`on_click="audio:play:musica"` (também `pause`, `toggle`, `stop`) ou o global Luau `audio`
(ver "Áudio" nas funções Luau). Registrar é idempotente: reavaliar a tela não reabre o
arquivo. No `.gv`: `audio(name = musica, src = "sons/tema.mp3", on_ended = proxima)`.
**Não existe `video`.** Ver `docs/AUDIO.md` do repositório do glacier-ui.

**`image(source = "foto.png")`** — bitmap. `clip="circle"` recorta em círculo
(qualquer outro valor não recorta). Combine com `width`/`height` fixos: sem eles
a imagem pede o tamanho natural do arquivo.

**`svg(source = "icone.svg", color = #89B4FA)`** — vetor; `color` tinge o traço
inteiro.

**`qrcode(content = @url, width = 120)`** — QR code.

| atributo | valor |
|---|---|
| `content` | o texto codificado; **interpolado**, não nome de chave |
| `color` | cor dos módulos |
| `width`/`height` | o **lado renderizado** do código, não a caixa em volta |

`value=` não é apelido de `content` de propósito: em todo o resto do catálogo
`value` significa nome de chave, e aqui significaria o oposto.

**`progressbar(:value = pct)`** — barra determinada.

| atributo | default |
|---|---|
| `value` | nome da chave com o número |
| `min` / `max` | `0` / `100` |
| `vertical` | `false` |
| `show_value` | `false` — a barra sozinha não escreve o número |
| `color` | a primária do tema |

**`lcdnumber(:value = relogio)`** — dígitos de sete segmentos.

| atributo | default | o que faz |
|---|---|---|
| `digits` | `0` (o que o valor pedir) | largura fixa em dígitos |
| `size` | `44` | altura de um dígito |
| `decimals` | `0` | casas depois da vírgula |
| `pad` | `false` | preenche com zeros à esquerda |
| `ghost` | `true` | desenha os segmentos apagados em tom fraco, como um LCD real |
| `color` | tema | cor dos segmentos acesos |

**`spinner`** — girando, sem fim. Para operação sem duração conhecida;
quando há progresso, `progressbar`.

**`reveal(open = @aberto)`** — abre e fecha **animado**, interpolando a altura
do filho de 0 até a natural.

| atributo | default |
|---|---|
| `open` | verdade vem do tipo; aceita `{chave}` |
| `duration` | `180` (ms) |
| `axis="x"` | anima a **largura** em vez da altura |

**`Badge(badge_text = Novo)`** — pílula de rótulo. Props: `badge_text`
(default `"Badge"`), `badge_bg`, `badge_fg`, `badge_size` (13), `text_class`.

**`avatar`** — foto circular com iniciais como reserva. Props: `src`,
`initials` (default `"?"`), `size` (40), `bg` (`#8080803d`), `fg`,
`image_class`, `fallback_class`, `initials_class`. Com `src` vazio, cai nas
iniciais — é o caminho normal, não um erro.

**`Chip(label = produção, on_remove = "tirar:producao")`** — badge com "×".
Props: `label`, `on_remove` (sem ele o "×" não é desenhado), `bg`, `fg`, `size`
(13), `label_class`, `close_class`.

**`Skeleton(width = 220, height = 14)`** — placeholder de carregamento. Props:
`width` (`fill`), `height` (16), `radius` (4), `background`.

**`alert("Backup atrasado", variant = warning)`** — o aviso que **fica** na
tela. O `toast()` passa sozinho e o `dialog` interrompe; o `alert` descreve uma
*condição* da tela e fica até ela mudar. O texto sem nome é o título; o que se
escreve dentro entra sob a descrição (`slot`).

```gv
alert("{aviso}", variant = @aviso_tipo, description = @aviso_detalhe, on_close = fechar_aviso(), if = @aviso != "") {
  button("Ver logs", on_click = ver_logs())
}
```

| prop | default |
|---|---|
| `title` | vazio — é o texto sem nome |
| `description` | vazio |
| `variant` | `info`; também `success`, `warning`, `error` (os mesmos do `toast()`) |
| `icon` | o glifo da variante (`ℹ`/`✓`/`⚠`/`✕`); `none` tira |
| `on_close` | ação **da tela** no "×"; sem ela, o "×" não é desenhado |
| `width` | `fill` |
| `title_class`, `description_class` | classes dos textos de dentro |

O `alert` não se esconde sozinho: o `on_close` apaga a chave do `if`. O
`if = @aviso != ""` é redundante de propósito didático — `if = @aviso` sozinho
dá no mesmo, porque todo texto não vazio é verdadeiro. Classes da lib para
repintar: `.alert`, `.alert-<variante>`, `.alert-icon-<variante>`.

**`kbd("Ctrl+K")`** — a tecla desenhada, como uma tampinha. Uma por
combinação; para uma por tecla, uma tag por tecla (`kbd("Ctrl") text("+")
kbd("K")`). Props: `keys` (o texto sem nome), `size` (12), `text_class`. Dentro
de um `prose`, `kbd` continua sendo código inline.

**`descriptionlist(::items = @ficha)`** — pares rótulo → valor, a "ficha" de um
item, com a coluna de rótulos de largura fixa (sem ela cada linha alinha o
valor num lugar diferente).

```lua
ctx.ficha = json.encode(json.array({
    { label = "Imagem", value = "nginx:1.27" },
    { label = "Porta",  value = "8080" },
}))
```

| prop | default |
|---|---|
| `items` | **nome da chave** com `[{label, value}]` |
| `layout` | `horizontal`; `vertical` põe o rótulo em cima do valor |
| `label_width` | `140` |
| `spacing` | `8` |
| `size` | `13` |
| `row_class`, `label_class`, `value_class` | classes de dentro |

Valor ausente ou vazio aparece como `—`.

### Entrada de dados

Todos gravam numa chave. O `on_change` é **opcional**: sem uma função global com
aquele nome, o motor faz `ctx[nome] = valor` sozinho. Preencha só quando quiser
interceptar.

**`textinput(:value = nome)`** — campo de uma linha. `placeholder`,
`secure="true"` (senha), `on_change`. `readonly = true` seleciona e copia mas
não edita: é o valor que se mostra **para copiar** (uma URL, um comando), com a
cara de campo — o par natural é um `inputgroup(action = Copiar, …)` em volta.

**`textarea(:value = doc)`** — multi-linha. `placeholder`, `on_change`. Para
um log vivo, use `readonly="true"` e escreva com `append_textarea` do Luau — que
insere no fim sem recriar o buffer, preservando o scroll. `font="JetBrains Mono"`
(uma família registrada, ver "O que vale em qualquer tag") é o `QPlainTextEdit`:
texto simples, mono declarável.

**`inputgroup(prefix = "R$", suffix = ",00") { input(…) }`** — o campo com
acessórios colados, numa **moldura só**: o grupo desenha a borda e tira a do
campo de dentro.

```gv
field(label = Domínio, error = @erro_dominio) {
  inputgroup(prefix = "https://", action = Copiar, on_action = "clipboard:dominio") {
    input(::value = @dominio, on_change = editar_dominio())
  }
}
```

| prop | default |
|---|---|
| `prefix`, `suffix` | texto antes / depois do campo. Para um ícone, o slot nomeado de mesmo nome (`template(slot = suffix) { … }`), que vence a prop |
| `action`, `on_action` | o **botão colado** no fim: altura do campo, cantos retos do lado do campo, ação da tela. Ocupa o lugar do `suffix`; `action_class` repinta |
| `width` | `fill` |
| `addon_class` | classe dos dois textos |

- `prefix`/`suffix` são **rótulo, não valor**: ficam ao lado do campo, sempre
  visíveis (não é placeholder), e não entram na chave — com `prefix = "R$"` e
  `150` digitado, a chave guarda `"150"`. Precisa do valor completo (a URL
  inteira)? Junte prefixo e chave no script.
- A borda do campo some por uma regra da lib (`inputgroup textinput { … }`,
  idem `maskedinput`/`comboedit`). Uma **classe** sua no campo com
  `border_width` vence essa regra e devolve a borda dupla — dentro do grupo,
  deixe borda e fundo para ele.
- Sem anel de foco nem `:invalid` no campo (a borda dele é zero): mostre o erro
  com um `field(error = …)` em volta.
- Botão no grupo é `action`, não um `button` no slot `suffix`: no slot ele fica
  solto lá dentro, com folga e os quatro cantos redondos.

**`maskedinput(:value = cpf, mask = cpf)`** — guarda **cru** e exibe
mascarado. A chave nunca contém pontuação: é isso que faz um CPF gravado ser
comparável.

| símbolo na máscara | aceita |
|---|---|
| `#` | dígito |
| `A` | letra |
| `*` | qualquer caractere |
| qualquer outro | literal (só aparece quando há dado depois dele) |

Presets, no lugar da máscara literal:

| `mask=` | expande para |
|---|---|
| `cpf` | `###.###.###-##` |
| `cnpj` | `##.###.###/####-##` |
| `telefone` (ou `phone`, `celular`) | `(##) #####-####` |
| `cep` | `#####-###` |
| `placa` | `AAA#*##` (Mercosul; a antiga cabe na mesma) |
| `date` / `data` | `##/##/####` |
| `time` | `##:##` |
| `card` | `#### #### #### ####` |

Qualquer outro valor é usado como máscara literal — `mask="+55 (##) ####-####"`
funciona.

**`checkbox(label = "Usar proxy", :checked = usar_proxy)`** — a chave recebe
`"true"`/`"false"`. Com `tristate="true"` ela cicla `"false"` → `"mixed"` →
`"true"`, e `"mixed"` desenha o traço parcial.

**`toggle(label = Ativo, :checked = ativo)`** — mesma semântica de ligação, sem
tristate.

**`radio(label = Mensal, value = mensal, :group = plano)`** — `group` é o **nome
da chave**; dois `radio` com o mesmo `group` são o mesmo grupo, e o `value` de
cada um é o que a chave passa a conter.

**`RadioGroup(:items = planos, :value = plano)`** — o grupo inteiro a partir de
uma coleção. Cada item é `{ id, label }`. Props: `layout="row"` (default
`column`), `spacing`, `options_class`, `option_class`.

**`SpinBox(:value = qtd)`** — campo numérico com degraus.

| prop | default |
|---|---|
| `min` / `max` | `0` / `100` |
| `step` | `1` |
| `decimals` | inteiro |
| `width` | `72` — a largura do **campo**, não da caixa |
| `layout` | `stacked` (▴▾ empilhados) ou qualquer outro valor para `−`/`+` lado a lado |
| `placeholder`, `field_class`, `step_class`, `glyph_class` | — |
| `form_control`, `rules`, `msg` | repassados ao `input` de dentro — dentro de um `form`, o campo entra na validação (ver "Validação declarada no próprio `form`"). O `value=` continua **obrigatório**: é ele que diz onde o número mora. |

O `width` descer para o campo é a armadilha: `width="fill"` ali vira um risco
entre os dois botões, porque o campo está dentro de uma `row` `shrink`.

**`slider(:value = volume)`**

| atributo | default |
|---|---|
| `min` / `max` | `0` / `100` |
| `step` | `1` — o texto cru dele decide as **casas decimais** gravadas (`step="0.5"` grava `"7.5"`) |
| `shift_step` | passo fino com Shift segurado |
| `default` | valor restaurado no clique duplo |
| `vertical` | `false` |
| `on_change`, `on_release` | o segundo dispara só ao soltar — é onde vai o `fetch` |

**`rangeslider(:start = preco_min, :end = preco_max)`** — dois cursores, **duas**
chaves. Mesmos `min`/`max`/`step`/`color`; `size` (default 240, entre 60 e 1600)
é o comprimento da trilha.

**`dial(:value = volume)`** — knob rotativo: arrasta, clica no arco ou rola a
roda.

| atributo | default |
|---|---|
| `min` / `max` / `step` | `0` / `100` / `1` |
| `size` | `96` (diâmetro) |
| `notches` | `0` — marcas ao redor do arco |
| `show_value` | `false` (ao contrário do `gauge`: um knob existe para ser girado) |
| `decimals`, `color`, `on_change`, `on_release` | — |

**`colorwheel(:value = cor)`** — anel de matiz + quadrado saturação/valor;
grava `#rrggbb`. `size` default `220`, entre 80 e 640. `readonly="true"` mostra
sem deixar mexer.

**`rating(:value = nota)`** — estrelas com prévia no hover.

| atributo | default |
|---|---|
| `max` | `5` |
| `filled` / `empty` | `★` / `☆` — qualquer caractere serve |
| `size` | `20` |
| `color`, `on_change` | — |

**`otpinput(::value = @codigo, length = 6, on_complete = verificar())`** — o
código de uso único em caixinhas (SMS, e-mail, app autenticador). É **um**
widget com **um** valor: digitar acrescenta no fim, Backspace apaga o último,
**Ctrl+V cola** o código inteiro (separadores como `123 456` e `123-456` somem).
Não há cursor no meio, de propósito.

| atributo | default |
|---|---|
| `value` | **nome da chave** do código |
| `length` | `6` (entre 1 e 12) |
| `mode` | `digits`; `alnum` aceita letras e dígitos e grava letra **maiúscula** |
| `secure` | `false`; `true` desenha `•` |
| `size` | `44` — a largura de cada caixa (a altura é 1,2 × isso) |
| `spacing` | `8` — entre as caixas |
| `on_change` | vazio = o widget grava a chave sozinho; com ele, delega |
| `on_complete` | ação chamada com o código inteiro quando a última caixa enche — **depois** de gravar, então o handler já lê a chave nova |

```lua
function verificar(codigo: string): ()
    if codigo ~= esperado then
        toast({ message = "Código inválido", kind = "error" })
        ctx.codigo = ""   -- apagar a chave limpa as caixas
    end
end
```

Entra na ordem de Tab; clicar foca, clicar fora ou Esc tira o foco. Não é
`form_control`: quem confere é o `on_complete`.

**`shortcutinput(:value = atalho_salvar)`** — captura uma combinação e grava na
forma canônica `ctrl+shift+alt+super+tecla`, nessa ordem, minúscula. Só um campo
captura por vez na tela.

**`shortcut(key = ctrl+s, on_press = salvar)`** — atalho global. Mora no
**layout** (não no `resources`) e não desenha nada. A grafia da entrada é
livre (`"Shift+Ctrl+S"` casa com `ctrl+shift+s`); modificadores aceitos:
`ctrl`/`control`, `shift`, `alt`/`option`, `super`/`cmd`/`meta`/`win`.

**`delaybutton(text = "Apagar tudo", on_press = apagar)`** — só dispara depois de
**segurado**; soltar antes desiste, e o anel volta a zero. `delay` default
`1200` ms (entre 120 e 20000), `size` default `84`.

**`form(on_submit = salvar)`** — agrupa campos. Cada campo se liga com
`form_control="nome"`; Enter em qualquer um deles dispara o `on_submit`, e o
foco avança para o próximo campo (dá para preencher o formulário inteiro sem o
mouse). O `form` desenha como uma `column` — aceita `spacing`, `width`,
classe.

#### Validação declarada no próprio `form`

As regras moram nos campos (`rules="…"`) e o motor faz o ciclo inteiro **ao
enviar**: roda as regras, publica uma mensagem por campo, acende o destaque
visual e chama **um** de dois handlers.

```gv
form(name = cadastro, on_submit = salvar(), on_validation_error = apontar(), validate_on = submit) {
  input(form_control = nome, rules = "required|minlen:3", msg = "informe ao menos 3 letras")
  maskedinput(form_control = cpf, rules = "required|digits:11", mask = cpf)
  spinbox(form_control = idade, ::value = @idade, rules = "gte:18", min = 14, max = 90)
  select(form_control = uf, ::options = @ufs, rules = required)
  checkbox(form_control = aceite, rules = accepted, label = "Aceito os termos")
  text("{erro_nome}", class = erro, if = @erro_nome is not empty)
  button("Limpar", type = reset, on_click = limpar())
  button("Salvar", type = submit)
}
```

**Atributos do `form`:**

| atributo | default | o que faz |
|---|---|---|
| `on_submit` | — | roda quando o envio **passa** em tudo. Com regras, só nesse caso; **sem** nenhuma regra no formulário, sempre (contrato antigo). |
| `on_validation_error` | — | roda quando o envio **falha**. Recebe as falhas como JSON: `[{"campo":"nome","msg":"…"}]`. |
| `validate_on` | `submit` | `submit`: regras só no envio; editar um campo **apaga** o erro dele. `change`: cada campo revalida a si mesmo a cada tecla. |
| `error_prefix` | `erro_` | onde as mensagens por campo são publicadas no contexto — `{erro_nome}`, `{erro_cpf}`, … |
| `name` | `""` | só para diferenciar dois `form` na mesma tela. |

**`rules="…"` num campo** — string estilo Laravel, `|` separa, `:` é o argumento:

| regra | falha quando |
|---|---|
| `required` | vazio |
| `minlen:N` / `maxlen:N` | menos / mais de N caracteres |
| `digits:N` ou `digits:MIN,MAX` | fora dessa contagem de **dígitos** (ignora ponto, traço, parênteses — feito para CPF e telefone) |
| `gte:N` / `lte:N` | número fora do limite |
| `email` | não parece e-mail (vazio passa — combine com `required`) |
| `accepted` | não é `true`/`on`/`1`/`yes` — para o `checkbox` de "aceito os termos" |
| `fn:NOME` | a função global Luau `NOME(valor)` devolveu uma string (a mensagem). `nil` ou `""` = ok. O escape hatch para o que o vocabulário não cobre (dígito verificador de CPF, "senha ≠ login", …). |

- **`pattern="\d{11}"`** é atributo separado — uma regex tem `|` e `:` e não
  caberia na string de `rules`.
- **`msg="…"`** é a mensagem única do campo, no lugar do texto-padrão do motor
  (que é em inglês). É o que `{erro_campo}` mostra.
- **`:invalid` no `.gss`** acende sozinho enquanto `{erro_campo}` estiver
  preenchido — **não** é uma classe que o script liga:

  ```gss
  .campo:invalid { border_width: 1; border_color: var(--danger); }
  ```

- **`button(type = submit)`** dentro do `form` dispara o envio sem
  `on_click`; **`type="reset">`** apaga os `{erro_campo}` (e com eles o
  `:invalid`) e então roteia o próprio `on_click` — o handler só devolve os
  valores ao estado inicial. Detalhes abaixo, em "Como o envio funciona".
- **`form_control` sem `value`/`on_change`** (ou `checked`/`on_toggle` num
  checkbox, `value` num select) liga o campo à chave de mesmo nome. Com eles
  explícitos, respeita o que você escreveu.
- **Regra malformada** (`minlen` sem número, nome de regra desconhecido) sai no
  stderr e é ignorada — não trava o envio, mas o campo deixa de ser validado.

#### `field` — a casca de cada campo

Rótulo, marca de obrigatório, o controle, a ajuda e o erro: o que toda tela de
formulário repetia à mão (`column > text(rótulo) > controle > text(erro, if …)`),
escrito uma vez. O controle vai **dentro**; o erro chega por prop.

```gv
form(on_submit = salvar(), on_validation_error = apontar()) {
  field(label = Nome, required = true, error = @erro_nome) {
    input(form_control = nome, rules = required, msg = "informe um nome")
  }
  field(label = Descrição, description = "aparece na lista de projetos") {
    input(form_control = descricao)
  }
  field(label = Porta, label_position = left, error = @erro_porta) {
    spinbox(form_control = porta, ::value = @porta, min = 1, max = 65535)
  }
  button("Salvar", type = submit)
}
```

| prop | default | o que faz |
|---|---|---|
| `label` | vazio | o rótulo; vazio = sem linha de rótulo |
| `required` | `false` | `true` desenha um `*` depois do rótulo — **só a marca**; a regra continua no controle (`rules = required`) |
| `description` | vazio | a ajuda, sob o controle |
| `error` | vazio | a mensagem de erro — `@erro_<campo>`, o que o `form` publica. Com texto, ela aparece **no lugar** da ajuda |
| `label_position` | `top` | `left` põe o rótulo ao lado, numa coluna de `label_width`: vários campos seguidos alinham os controles |
| `label_width` | `140` | só no `left` |
| `spacing` | `6` | entre rótulo, controle e ajuda |
| `label_class`, `description_class`, `error_class` | — | classes dos textos de dentro |

- **O `field` não lê o `form_control` do controle.** O conteúdo do `slot` é de
  quem o escreveu; o widget não enxerga os atributos dele. Por isso o erro vem
  por prop — e o nome é `{error_prefix}{form_control}` (`erro_` por padrão).
- **Algo ao lado do rótulo** (um "seguro", um contador): o slot nomeado
  `aside`, só no `label_position = top`:

  ```gv
  field(label = Token) {
    template(slot = aside) { text("seguro", class = fraco) }
    input(form_control = token, secure = true)
  }
  ```
- Para repintar, redefina na sua folha `.field-label`, `.field-required`,
  `.field-description` e `.field-error` (a folha do app vence por ordem).

#### Como o envio funciona (e o que NÃO repetir)

O `form(on_submit = X)` tem **um** caminho de envio — rodar as `rules`, depois
chamar `on_submit` (passou) ou `on_validation_error` (falhou) — e **duas** formas
de entrar nele:

1. **Enter** num campo do formulário;
2. um **`button(type = submit)`** dentro do `form`.

Regras que evitam os erros mais comuns:

- **O botão de enviar leva `type = submit` e NÃO leva `on_click`.** Não repita o
  handler do `on_submit` num `on_click`.
- **Um `button` sem `type` dentro do `form` não é o envio.** `button("Salvar",
  on_click = salvar)` ao lado de `form(on_submit = salvar)` chama o handler
  **direto, pulando a validação** — o mesmo formulário valida pelo Enter e não
  valida pelo clique. É o erro mais comum.
- **`type = submit` + `on_click` no mesmo botão:** o envio vence e o `on_click` é
  **ignorado** (código morto). Tire-o.
- **`type = reset` é o oposto:** apaga os erros dos campos e *então* roteia o
  `on_click`, que é onde o handler devolve os valores ao estado inicial.
- **O `type` só vale dentro do `form`.** Fora dele, um `button(type = submit)` cai no
  `on_click` que tiver.
- **`disabled` no botão de enviar** (`disabled = @ocupado`) desliga o clique. O
  Enter num campo não passa pelo botão: se o envio em andamento não pode repetir, o
  handler confere o estado.
- **Um `form` por unidade de envio.** Edição no lugar de uma linha de lista usa um
  `form` pequeno por linha (`form(name = env_edit, on_submit = env_edit_apply) {
  input(…) button("✓", type = submit) }`); `name` é o que os diferencia na tela.

Os handlers, no `.luau`:

```lua
-- on_submit: só roda quando o formulário inteiro passou.
function salvar(): ()
  toast({ message = "Cadastro salvo", kind = "success" })
end

-- on_validation_error: as falhas já vêm prontas.
function apontar(erros_json: string?): ()
  local erros = json.decode(erros_json or "[]")
  toast({ message = `Corrija {#erros} campo(s)`, kind = "warning" })
end

-- fn:validar_cpf — devolve a mensagem, ou nil quando ok.
function validar_cpf(v: string): string?
  return if #v:gsub("%D", "") == 11 then nil else "CPF inválido"
end
```

### Escolha em lista

**`select(:options = regioes, :value = regiao)`** — dropdown fechado.

`options` é o nome de uma chave com um array JSON. Cada elemento pode ser uma
**string** (rótulo e valor iguais) ou um **objeto**:

```lua
ctx.regioes = json.encode(json.array({ "sa-east-1", "us-east-1" }))
-- ou
ctx.regioes = json.encode(json.array({
    { label = "São Paulo",   value = "sa-east-1" },
    { label = "N. Virginia", value = "us-east-1" },
}))
```

`label_field` (default `"label"`) e `value_field` (default `"value"`) renomeiam os
campos quando o JSON vem de fora com outros nomes:

```gv
select(::options = @paises, ::value = @pais, label_field = nome, value_field = sigla)
```

Um objeto sem o campo de valor usa o rótulo como valor. Um valor não-string
(número, booleano) é convertido para texto.

**`comboedit(:options = servidores, :value = host)`** — dropdown **editável**:
`on_change` dispara a cada tecla, `on_select` só quando o usuário escolhe um
item existente. Mesmos `options`/`label_field`/`value_field` do `select`.

**`autocomplete(:value = cidade, :items = cidades)`** — sugestões enquanto
digita, num painel ancorado ao campo. Ignora acento e caixa; ▲▼ navegam, Enter
aceita, Esc desiste.

| atributo | default |
|---|---|
| `items` | nome da chave com a lista (mesma forma do `select`) |
| `min_chars` | `1` — quantas letras antes de sugerir |
| `max_items` | `8` (entre 1 e 50) |
| `filter` | `true`; `filter="false"` mostra a lista inteira, para quando o filtro é do servidor |
| `placeholder`, `on_change`, `on_select` | — |

**`ListView(:items = servicos, :value = servico)`** — lista vertical com
seleção. Cada item é `{ id, label, sub }` — `sub` é a segunda linha, opcional.

| prop | default |
|---|---|
| `mode` | `single`; `multi` guarda um **conjunto** separado por vírgula na mesma chave |
| `height` | `240` |
| `virtualize` | `0` (desligado); ver "Listas longas" |
| `list_class`, `item_class`, `selected_class`, `label_class`, `sub_class` | ganchos de `.gss` |

**`fontselect(:value = fonte, selected = @fonte)`** — a lista de famílias de
fonte, **cada uma desenhada nela mesma** (`QFontComboBox`). Lê `__fonts` por
padrão (a chave que o motor semeia com as famílias que o app registrou —
`GlacierDaemon::font_named`), ou o `items` que você der.

| atributo | default |
|---|---|
| `value` + `selected` | o par de sempre: **nome** da chave, e o valor atual |
| `items` | `__fonts` |
| `preview` | ausente — um texto de amostra abaixo da lista, na fonte selecionada |
| `height`, `width` | `220`, `fill` |

**`tumbler(:value = mes, items = meses)`** — roleta. Guarda o **texto** do item,
não o índice. O `items` aceita as três formas: nome de chave, JSON literal, ou
uma lista separada por vírgula (`items="jan,fev,mar"`).

| atributo | default |
|---|---|
| `visible` | `3` — quantos itens aparecem; forçado a ímpar (uma roleta par não tem centro) |
| `row` | `34` (altura de um item) |
| `size` | `120` (largura) |

**`pagination(:value = pagina, total = 20)`** — `« ‹ 1 … 4 [5] 6 … 20 › »`.

| atributo | default |
|---|---|
| `total` | interpola: `total="{n_paginas}"` funciona |
| `window` | `5` — quantos números ao redor do atual; forçado a ímpar, entre 1 e 21 |
| `ends` | `true` — as setas `«`/`»` para a primeira e última |

`pageindicator(…)` é a **outra tag**, com os mesmos atributos: desenha
bolinhas em vez de números. Não é um `dots="true"`.

**`rating(:value = nota, max = 5)`** — descrito em "Entrada de dados"; `max`
interpola e fica preso entre 1 e 20.

**`command(::items = @comandos, ::value = @busca, filter = @busca, on_select = executar())`**
— a **paleta de comandos** (o Ctrl+Shift+P do VS Code): um campo que filtra uma
lista de ações enquanto se digita. É o par `value` + `active` do `tabbar`:
`value` é o nome da chave que a digitação grava (o widget grava sozinho),
`filter` é o valor dela, que o markup lê para filtrar.

```gv
shortcut(key = ctrl+k, on_press = alternar_paleta())
shortcut(key = escape, on_press = fechar_paleta())
column(class = paleta, if = @paleta) {
  command(::items = @comandos, ::value = @busca, filter = @busca, on_select = executar())
}
```

```lua
ctx.comandos = json.encode(json.array({
    { id = "novo",  label = "Novo projeto",  hint = "do zero", shortcut = "Ctrl+N" },
    { id = "tema",  label = "Alternar tema", keywords = "escuro claro" },
}))

function executar(id: string): ()   -- on_select: o id chega como argumento
    ctx.paleta = false
    ctx.busca = ""
end
```

| prop | default |
|---|---|
| `items` | **nome da chave** com `[{id, label, hint?, shortcut?, keywords?}]` |
| `value` | **nome da chave** do texto digitado |
| `filter` | o **valor** dessa chave (`@busca`); sem ele, a lista não filtra |
| `on_select` | ação da tela; recebe o `id` |
| `placeholder` | `Digite um comando…` |
| `max_height` | `320` — a lista rola além disso |
| `input_class`, `item_class`, `label_class`, `hint_class` | classes de dentro |

O filtro casa cada palavra digitada, sem caixa, no `label`, no `hint` ou nas
`keywords` (que só entram na busca, não aparecem); `shortcut` sai num `kbd` à
direita. **Sem setas nem Enter**: a escolha é por clique (ou Tab + Espaço) — o
campo nasce com `autofocus`. O widget não fecha nada nem limpa a busca: quem
abriu a paleta fecha, no `on_select`.

### Data e hora

**Uma primitiva, três tags** — o que muda é quais seções o campo mostra. A chave
guarda **sempre ISO** (`2026-09-09`, `14:35`, `2026-09-09 14:35`); `format` muda
só a exibição.

| tag | seções |
|---|---|
| `dateedit(::value = @nascimento)` | ano, mês, dia |
| `timeedit(:value = hora)` | hora, minuto (e segundo com `seconds="true"`) |
| `datetimeedit(::value = @quando)` | as duas famílias no mesmo campo |

| atributo | valor |
|---|---|
| `format` | `br`, `dmy` ou `dd/mm/yyyy` exibem dia antes do mês; qualquer outro valor mantém ISO |
| `seconds="true"` | acrescenta a seção de segundos |
| `calendar_popup="true"` | abre a grade de mês ancorada ao campo (ignorado num `timeedit`, que não tem data para escrever) |
| `today` | a data de hoje, **interpolada** (`today="{hoje}"`) |
| `min`, `max` | limites em ISO |

As setas ▴▾ agem na seção ativa, e cada seção **vira dentro de si**: no minuto
59, ▴ vai para 00 sem mexer na hora.

E a grade, que é **outra** primitiva com três tags:

**`calendar(:value = dia)`** — grade 7×6, com drill-up dia → mês → ano ao
clicar no título.

| atributo | default |
|---|---|
| `value` | chave da data escolhida |
| `today` | interpolado; **sem ele nenhum dia é destacado** |
| `min`, `max` | limites em ISO |
| `first_day` | `sunday`; `monday`/`segunda`/`1` começa a semana na segunda |
| `months` | `1` (entre 1 e 4) — quantas grades lado a lado |
| `month` | nome de chave com o mês visível, para controlá-lo de fora |
| `month_names`, `day_names` | listas separadas por vírgula, para trocar o idioma |

**`monthyearpicker(value = competencia)`** — só mês/ano; grava `YYYY-MM`.
Com `mode="year"` grava `YYYY`.

**`daterangepicker(start = de, end = ate, months = 2)`** — intervalo, com
`start` e `end` em chaves separadas.

O motor **não usa crate de data**: `today="{hoje}"` vem de `date.today()` no
Luau, e a aritmética toda está no módulo `date` (ver a seção da camada Luau).
Sem a prop, nenhum dia é destacado — degradação aceitável, não bug.

### Medidores e gráficos

**`gauge(:value = cpu)`** — medidor de arco com faixas coloridas e agulha.

| atributo | default | o que faz |
|---|---|---|
| `value` | — | **nome da chave** com o número atual |
| `min` / `max` | `0` / `100` | as pontas da escala |
| `size` | `132` | diâmetro em pixels |
| `thickness` | `14` | espessura do arco |
| `start` | `135` | ângulo inicial em graus (0 = leste, cresce no sentido horário) |
| `sweep` | `270` | quantos graus o arco varre |
| `color` | tema | cor do trecho preenchido — só tem efeito **quando não há faixas** |
| `bands` | vazio | as faixas coloridas — ver abaixo |
| `needle` | `false` | desenha a agulha em vez de só o arco preenchido |
| `show_value` | `true` | o número no meio (ao contrário do `dial`) |
| `decimals` | `0` | casas do número no meio |
| `unit` | vazio | sufixo colado no número: `unit="%"` → `73%` |
| `label` | vazio | uma legenda sob o número |

`start="180" sweep="180"` faz o meio-arco clássico (de oeste a leste, por cima).

#### `bands`, por inteiro

`bands` é um **array JSON de objetos**, cada um dizendo *até onde* aquela cor
vale. É uma escada, não uma lista de intervalos: cada faixa começa onde a
anterior terminou, e a primeira começa no `min`.

| campo | apelidos | obrigatório |
|---|---|---|
| `to` | `ate`, `max` | sim — o limite superior, na escala de `min`..`max` |
| `color` | — | sim — `#rrggbb` ou `#rrggbbaa` |

Um objeto sem um dos dois, ou com cor que não é hexadecimal, é **descartado em
silêncio**. As faixas são ordenadas pelo limite antes de desenhar, então a
ordem em que você as escreve não importa.

Escrito direto no atributo (aspas simples por fora, porque o JSON usa as
duplas):

```gv
gauge(::value = @cpu, unit = "%", needle = true, bands = "[{\"to\":60,\"color\":\"#A6E3A1\"},
               {\"to\":85,\"color\":\"#F9E2AF\"},
               {\"to\":100,\"color\":\"#F38BA8\"}]")
```

Isso pinta 0–60 verde, 60–85 amarelo, 85–100 vermelho.

Ou vindo do contexto, quando os limites são dado e não desenho — `bands` aceita
o **nome de uma chave** exatamente como aceita o JSON:

```gv
gauge(::value = @meta, bands = faixas_da_meta)
```
```lua
ctx.faixas_da_meta = json.encode(json.array({
    { to = tonumber(ctx.limite_ok),    color = "#A6E3A1" },
    { to = tonumber(ctx.limite_alerta), color = "#F9E2AF" },
    { to = 100,                         color = "#F38BA8" },
}))
```

O motor decide entre as duas formas assim: **se o texto do atributo é o nome de
uma chave existente, usa o valor dela; senão, tenta parsear o próprio texto como
JSON.** Uma consequência prática: um `bands` com JSON inválido não dá erro, só
apaga as faixas e deixa o arco na cor de `color`.

**Faixas mudam o que o arco significa.** Sem `bands`, o arco é uma barra de
progresso curva: o trilho inteiro é desenhado em tom fraco e o `color` preenche
só até o valor atual. Com `bands`, cada faixa é pintada **inteira**, do começo
da escala até o limite dela, independentemente do valor — o arco vira a escala,
e quem aponta o valor é a agulha. Por isso `bands` quase sempre anda com
`needle="true"`: sem ela, o medidor mostra as zonas e não mostra a leitura.

E por isso também o `color` fica sem efeito quando há faixas: agulha, número e
legenda saem do tema, não dele.

#### Os gráficos

Todos leem `items` como **nome de uma chave** — aqui não vale JSON inline — com
um array de pontos:

```lua
ctx.serie = json.encode(json.array({
    { label = "seg", value = 12 },
    { label = "ter", value = 31 },
    { label = "qua", value = 24 },
}))
```

| campo do ponto | apelidos | ausente vira |
|---|---|---|
| `label` | `x` | a posição do item (1, 2, 3…) |
| `value` | `y` | `0` |

Um elemento que é **número solto** (`[12, 31, 24]`) também funciona: vira um
ponto com aquele valor e a posição como rótulo. Chave ausente, JSON inválido ou
raiz que não é array dão uma **série vazia**, que desenha a moldura sem a linha.

**`linechart(:items = serie)`**

| atributo | default |
|---|---|
| `min` / `max` | automáticos, com escala 1·2·5 |
| `color` | tema |
| `area` | `false` — preenche sob a linha |
| `points` | `false` — marca cada ponto |
| `axes` / `grid` | `true` |
| `thickness` | `2` |
| `series` | — nome de uma chave com **várias** séries (ver abaixo); presente, vence `items` |

**Série múltipla** (só o `linechart`/`sparkline`): `series="chave"`, onde a
chave guarda um array de objetos `{ name, points, color? }`. `points` aceita as
mesmas duas formas de `items`. Sem `color`, cada linha pega uma cor do ciclo do
tema e uma legenda aparece no canto (só com `axes`). `barchart`/`piechart`
seguem série única.

```lua
ctx.carga = json.encode(json.array({
    { name = "API", points = json.array({ 12, 19, 7 }) },
    { name = "DB",  points = json.array({ 20, 15, 22 }), color = "#89B4FA" },
}))
```

**`sparkline(items = serie)`** é a mesma primitiva com `axes` e `grid`
default `false` e `thickness` `1.5`: a linha sem moldura, para caber numa célula
de tabela.

**`barchart(:items = serie)`** — mesmos `min`/`max`/`color`/`axes`/`grid`,
mais `colorful="true"` para uma cor por barra. A base é sempre o **zero** quando
`min` não é declarado, e não o menor valor — uma barra que começa em 40 mente
sobre a proporção.

**`piechart(:items = fatias)`** e **`donut(:items = fatias)`** — a mesma
primitiva; `donut` é `donut="0.6"`. O `label` de cada ponto vira a legenda e o
`value`, o tamanho da fatia.

| atributo | default |
|---|---|
| `size` | diâmetro |
| `donut` | `0` no `piechart`, `0.6` no `donut` — a fração do raio que fica vazada |
| `percentages` | `false` — escreve o percentual em cada fatia |
| `colors` | a paleta do tema; aceita chave, JSON (`'["#f00","#0f0"]'`) **ou** lista por vírgula (`colors="#f00,#0f0"`) |

#### `canvas` — o desenho declarativo

Uma superfície de desenho cujos **filhos são formas**, desenhadas na ordem do
markup. Sem `width`/`height`, é `300`×`200`.

```gv
canvas(class = tela) {
  rect(x = 10, y = 10, w = 150, h = 70, rx = 8, class = solido)
  circle(cx = 220, cy = 45, r = 30, class = contorno)
  line(x1 = 10, y1 = 110, x2 = 270, y2 = 110, class = regua)
  polyline(points = "20,180 60,150 100,190", class = contorno)
  polygon(points = "220,150 270,150 245,195", class = solido)
  arc(cx = 80, cy = 255, r = 34, start = 150, sweep = 240, class = solido)
  path(d = "M140 290 Q 180 210 220 290 T 300 290", class = contorno)
  text("rótulo", x = 16, y = 315, class = rotulo)
}
```

| forma | geometria |
|---|---|
| `path` | `d` — SVG parcial: `M L H V Z` + `C Q` (maiúsculo absoluto, minúsculo relativo). **Sem `A`** — use `arc` |
| `arc` | `cx cy r start sweep` (graus, `start=0` à direita, horário). Com `fill`, é um setor |
| `circle` | `cx cy r` |
| `rect` | `x y w h` (`rx` arredonda) |
| `line` | `x1 y1 x2 y2` |
| `polyline` / `polygon` | `points="x,y x,y …"` — a segunda fecha |
| `text` | `x y` + texto como filho; segue as regras de um `text` normal |

- **Geometria é dado**: `cx="{x}"`, `d="{traçado}"` — inline no `.gv`.
- **Traço e preenchimento são estilo**: `fill` / `stroke` / `stroke_width` numa
  **classe `.gss`** (apelidos de `background` / `border_color` / `border_width`).
- Sem `on_click`/hover/animação numa forma.

### Model/view: tabela e árvore

**`tableview(:items = linhas, :columns = colunas, :value = sel)`** — cabeçalho,
ordenação por clique, seleção e colunas arrastáveis.

`items` é o nome de uma chave com um array de **objetos**; cada coluna diz de
qual campo lê.

```lua
ctx.linhas = json.encode(json.array({
    { id = "1", servico = "api",   estado = "ok",    latencia = 42 },
    { id = "2", servico = "cache", estado = "alerta", latencia = 310 },
}))
```

`columns` aceita as **duas** formas:

1. o nome de uma chave com um array JSON de colunas, que é a forma completa:

```lua
ctx.colunas = json.encode(json.array({
    { key = "servico",  label = "Serviço" },
    { key = "estado",   label = "Estado",   width = "120" },
    { key = "latencia", label = "ms",       width = "80", align = "right" },
}))
```

| campo da coluna | apelidos | default |
|---|---|---|
| `key` | `id` | — o campo do item que a célula mostra |
| `label` | — | o próprio `key` |
| `width` | — | `auto` — aceita os mesmos tokens da especificação de trilhas |
| `align` | — | `start`; aceita `right`/`end` e `center` |

2. ou uma **especificação de trilhas** escrita direto (`columns="fill 120 80"`),
quando os cabeçalhos não importam.

| atributo do `tableview` | default |
|---|---|
| `value` | chave da linha selecionada (o `id` do item) |
| `mode="multi"` | seleção múltipla, guardada como conjunto separado por vírgula |
| `sort` | nome de chave onde a ordenação é gravada; sem ela o cabeçalho não ordena |
| `widths` | nome de chave onde as larguras arrastadas são gravadas |
| `row_height` | `0` (automático) |
| `virtualize` | ver "Listas longas" |
| `on_select` | — |
| `var` | `row` — o nome da linha no corpo de um `tablecolumn` (abaixo) |
| `row_key` | o campo que identifica a linha para `value`/`on_select`. Vazio = `id`, ou a primeira coluna, ou o índice |
| `header_class` / `row_class` | classes da faixa do cabeçalho e de cada linha (abaixo) |

#### `tablecolumn` — colunas no markup, com o modelo da célula

No lugar do `columns`, as colunas podem ser **filhas** da tabela, e cada uma
pode ter **corpo**: o modelo da célula, avaliado uma vez por linha (já na ordem
do `sort`) com a linha em `{var.campo}`. Qualquer nó serve — badge, botão,
componente. É o que dispensa montar a tabela à mão com `row`s quando a célula
não é só texto.

```gv
tableview(::items = @linhas, var = c, ::sort = @ordem, ::value = @sel, row_key = id, header_class = cab, row_class = lin, height = fill) {
  tablecolumn(key = nome, label = NOME, class = col_nome) {
    text("{c.nome}", class = nome)
  }
  // sem corpo: a célula é o texto do campo, no estilo da row_class
  tablecolumn(key = imagem, label = IMAGEM, width = fill)
  tablecolumn(key = tamanho, sort_key = tamanho_bytes, label = TAMANHO, width = 100, align = right)
  // sem key: a coluna não ordena; o clique no botão é dele, não da linha
  tablecolumn(label = AÇÃO, width = 120, align = right) {
    button("Remover", class = remover, on_click = remover(@c.id))
  }
  // filhos que NÃO são tablecolumn: o conteúdo de "sem linhas"
  text("Nenhum item.", class = vazio)
}
```

| atributo do `tablecolumn` | o que faz |
|---|---|
| `key` | o campo: o texto da célula sem corpo e o que o `sort` ordena. Sem `key` (nem `sort_key`), a coluna não ordena |
| `sort_key` | ordena por **outro** campo: mostra `"1.2 GB"`, ordena por `tamanho_bytes` |
| `label` | o rótulo do cabeçalho (vazio = o `key`) |
| `width` | a trilha: número fixa, `fill` reparte a sobra, ausente mede o conteúdo. Vale pela `class` também, inclusive em `@media` |
| `align` | `left` / `center` / `right`; vale para o corpo também |
| `hidden` | `true` (inline ou pela `class`) tira a coluna inteira — `@media (max-width: 800) { .col_dono { hidden: true; } }` |

`header_class` e `row_class` pintam a faixa **de ponta a ponta** pela grade:

- `background`, `border_radius` e o `:hover` da linha; `border_color`/`border_width`
  na `row_class` viram o **fio sob a linha**;
- o `padding` vale **para a linha** — à esquerda só na primeira coluna, à
  direita só na última —, e `spacing` é o vão entre colunas;
- `color`/`size`/`bold` estilizam os rótulos e as células **sem corpo**;
- o clique de seleção é da linha; um botão dentro da célula continua sendo dele.

Com `height` e alguma decoração (`tablecolumn` ou uma das classes), o
**cabeçalho fica preso no topo** enquanto o corpo rola. Um `tableview` sem
`tablecolumn` e sem as classes desenha exatamente como antes.

**`tableheader(columns = "…", widths = cols)`** — o mesmo cabeçalho **sem** o
corpo, para quem monta as linhas à mão com um `each`. Compartilhar a chave
de `widths` entre ele e as linhas é o que mantém tudo alinhado.

**`treeview(:items = arvore, :open = abertos)`** — árvore expansível. O item:

| campo | apelidos | default |
|---|---|---|
| `id` | — | um item sem `id` **e** sem `label` é descartado |
| `label` | — | o `id` |
| `items` | `children`, `filhos` | array de filhos, recursivo |

A identidade de um nó é o **caminho** — os `id` dos ancestrais unidos por `/`.
É isso que `open` guarda, como um conjunto:

```lua
ctx.abertos = "raiz,raiz/src,raiz/src/widgets"
```

Aceita vírgula, ponto e vírgula ou espaço como separador na leitura. `value`
guarda o caminho do nó selecionado, `indent` (default `16`, entre 0 e 64) é o
recuo por nível.

**`columnview(:items = arvore, :value = sel)`** — navegação Miller (as colunas
do Finder), sobre a **mesma** forma de árvore do `treeview`. `column_width`
default `180` (entre 60 e 800); `path` é o nome de uma chave com o caminho
aberto.

### Navegação e agrupadores

Os itens de `tabbar` e `tabs` são `{ id, label }`; o `id` é o que a chave
recebe e o que o `template(slot = "…")` casa.

```lua
ctx.abas = json.encode(json.array({
    { id = "geral", label = "Geral" },
    { id = "rede",  label = "Rede" },
}))
```

**`TabBar(:items = abas, :value = aba, active = @aba)`** — só a barra. Props de
estilo: `tab_class`, `tab_active_class`, `label_class`, `padding` (`7 14`),
`size` (13), `spacing` (2).

**`Tabs(:items = abas, :value = aba, active = @aba)`** — a barra **e** a página.
Cada página é um `template(slot = id_da_aba)` no corpo:

```gv
tabs(::items = @abas, ::value = @aba, active = @aba) {
  template("…", slot = geral)
  template("…", slot = rede)
}
```

Props extras: `page_class`, `page_spacing` (12), `tab_padding` (`7 14`).

**`StackView(active = @passo)`** — as páginas **sem** a barra; escolhe pelo
nome do slot, igual ao `tabs`. É o que se usa quando a navegação está noutro
lugar da tela.

**`swipeview(:value = pagina)`** — páginas trocadas **arrastando**; escolhe por
**posição** (a chave guarda o índice, começando em 0), não por nome.
`threshold` default `120` px é a distância mínima para virar a página.

**`Wizard(steps = "dados,rede", :value = passo)`** — assistente completo: cabeçalho
com os títulos, navegação e validação.

| prop | o que é |
|---|---|
| `steps` | lista de ids separada por vírgula, na ordem |
| `titles` | os rótulos, na mesma ordem |
| `value` | nome da chave com o passo atual |
| `valid` | **interpolado** (`valid="{form_ok}"`); falso trava o botão "avançar" |
| `on_finish`, `on_cancel` | ações |
| `back_label`, `next_label`, `finish_label`, `cancel_label` | textos dos botões |
| `header="false"` | esconde o cabeçalho de passos |

Cada passo é um `template(slot = id_do_passo)`, como no `tabs`.

**`wizardnav(steps = "…", :value = passo, valid = @ok)`** — só a barra de botões
(voltar inerte no primeiro, "finalizar" no último), para quem monta o resto à
mão.

**`accordion` + `accordionitem`** — **várias** seções abertas ao mesmo
tempo, guardadas num conjunto numa chave só:

```gv
accordion {
  accordionitem("…", value = abertas, id = rede, title = Rede)
  accordionitem("…", value = abertas, id = disco, title = Disco)
}
```

Props do item: `id`, `title`, `sub`, `value` (a chave do conjunto), `duration`
(180), `padding` (12), e as classes `head_class`, `body_class`, `title_class`,
`sub_class`, `mark_class`.

**`toolbox` + `toolboxitem`** — o mesmo, com **uma** aberta por vez (a chave
guarda um id, não um conjunto).

**`GroupBox(title = Rede)`** — moldura com título. `slot="actions"` põe
controles na linha do título; `flat="true"` tira a borda. Props: `padding` (12),
`spacing` (8), `title_size` (13), `frame_class`, `header_class`,
`content_class`, `actions_class`.

**`Frame(shape = box)`** — a moldura sozinha: `box` (default), `filled` ou
`none`. `background`, `padding` (12), `spacing` (8).

**`Card(title = Servidor, subtitle = produção)`** — superfície de um item.
`slot="footer"` só é desenhado quando preenchido. Props: `padding` (16),
`spacing` (12), `title_size` (16), `subtitle_size` (13), `header_class`,
`body_class`, `footer_class`.

**`Drawer(:value = menu, open = @menu)`** — painel lateral que **empurra** o
conteúdo (quem cobre é um `popover`). Props: `size` (240), `duration` (180),
`padding` (12), `panel_class`.

### Sobreposição

**`stack`** — descrito em "Layout e estrutura": camadas no mesmo espaço, com
`anchor` ou `x`/`y` no filho.

**`popover(:value = menu)`** — conteúdo flutuante **ancorado ao gatilho**, que
vira de lado quando não cabe na janela. O gatilho é o filho com `slot="anchor"`;
o resto é o painel.

| atributo | default | valores |
|---|---|---|
| `value` | — | nome da chave que guarda aberto/fechado |
| `placement` | `bottom` | `top`, `bottom`, `left`, `right`, `center` |
| `align` | `start` | `start`, `center`, `end` — no eixo **transversal** ao `placement` |
| `offset` | `4` | folga em pixels entre gatilho e painel |
| `dismiss` | `true` | clicar fora fecha |
| `trigger` | `true` | `trigger="none"` faz o gatilho não abrir sozinho — o script controla |
| `panel_width` | natural | `anchor` copia a largura do gatilho, ou um número em pixels. **Não use `width`**: nele, `width` é a largura do gatilho, que é quem está no fluxo |
| `on_close` | — | — |

Sem nenhum filho marcado com `slot="anchor"`, o **primeiro** filho vira o
gatilho e o resto, o painel. Abrir, fechar por clique fora, por Esc e por novo
clique no gatilho já vêm prontos — não é preciso uma linha de script.

**`popup(value = modal)`** é a mesma primitiva com `placement="center"`: sem
âncora, centrado na janela.

**`NotificationDot(show = @tem_alerta)`** — pontinho num canto do que ele
embrulha. Props: `show` (verdade vem do tipo, default `true`), `anchor` (`top-right`), `size`
(10), `dot_class`.

**`SplashScreen(show = @carregando)`** — cobre o conteúdo principal. O
conteúdo normal é o `slot`; o painel de cima é o `slot="splash"`:

```gv
splashscreen(show = @carregando, background = #1e1e2e) {
  template(slot = splash) {
    column(align_x = center, spacing = 12) {
      spinner
      text("Carregando…")
    }
  }
  column("… o app …", class = tela)
}
```

`show` segue a verdade do tipo: `false`, `0`, vazio ou chave apagada desligam; o
texto `"false"` **liga**. A forma idiomática de fechar é `ctx.carregando = false`
(ou `nil`).

Este widget já falhou de um jeito que vale conhecer: a condição dele testava
`!= "false"`, e como o valor "desligado" é a string **vazia**, `"" != "false"`
era sempre verdadeiro e o painel nunca sumia. Condição de visibilidade se
escreve sem comparador — `if = @carregando`.

**`rubberband(items = caixas, :selection = marcados)`** — retângulo de seleção
arrastado sobre uma área. Cada alvo é `{ id, x, y, w, h }` (o `id` cai para o
índice quando falta), e `items` aceita chave **ou** JSON inline. A seleção sai
como conjunto separado por vírgula na chave de `selection`.

#### `surface` — a grade de células

A grade de **células** (área de trabalho, pasta de ícones): cada filho mora num
retângulo `(column, row, width, height)`, se arrasta para outra célula e se seleciona.

```gv
surface(
  ::items = @itens,
  cell_width = 96,
  cell_height = 96,
  spacing = 8,
  on_move = moveu(),
  on_select = selecionou(),
) {
  each @itens as item (key = item.key) {
    Icone(nome = @item.name, marcado = @item.selected)
  }
}
```

| prop | default | o que faz |
| --- | --- | --- |
| `items` | — | a lista, **na ordem dos filhos** (um item, um filho): `key`, `column`/`row` (a partir de 1; sem eles, a primeira célula livre), `width`/`height` em células (1), `selected`, `movable` (`true`) e `handle` (px do topo que arrastam; sem ele, o item todo) |
| `columns` | quantas couberem | número fixo de colunas |
| `cell_width`, `cell_height` | `96` | medida da célula; `cell_width = 0` reparte a largura (com `columns = 1`, uma lista) |
| `spacing`, `padding`, `height` | — | vão, recuo e altura. A largura é sempre a disponível |
| `on_move` | — | ao soltar noutra célula, o último argumento é `{ key, column, row, columns, order, positions }`; `positions[key]` diz onde **cada** item está agora. Sem ele, nada arrasta |
| `on_select` | — | o último argumento é `{ source, keys, ctrl, shift, order }`; `source` é `click`, `context` (botão direito num item fora da seleção), `rect` (o laço) ou `background`. Sem ele, não há seleção |
| `color` | `#2F81F7` | o laço e o destino do arrasto |

A `surface` não decide nada: nem a colisão (o arrastado pode cair em cima de outro)
nem a seleção. O app grava `items` de novo. Um item que não cabe mais (a janela
encolheu) ou que caiu numa célula ocupada é **desenhado** na primeira livre, sem tocar
na célula declarada. O arrasto só começa depois de 6 px, então o clique do conteúdo
continua valendo; com `on_select`, `Ctrl`/`Shift`+clique é da seleção e não chega a
ele. `Esc`, outro botão do mouse ou soltar fora da grade desistem. Dentro de um
`scrollable`, o vazio abaixo do último item também é fundo.

#### `draggable` e `dropzone`

Arrasto com **significado**: leva um dado de um lugar da tela a outro que o aceita,
mesmo em ramos distantes da árvore. (Rearranjar itens é da `surface`.)

```gv
draggable(kind = banco, data = @item, label = @item.name) {
  text("@item.name")
}

dropzone(accepts = "banco fila", on_drop = soltou(@projeto.id)) {
  text("@projeto.name")
}
```

| prop | onde | o que faz |
| --- | --- | --- |
| `kind` | `draggable` | o tipo da carga |
| `data` | `draggable` | a carga; uma tabela chega como tabela |
| `label` | `draggable` | o texto que segue o ponteiro |
| `accepts` | `dropzone` | os tipos aceitos, separados por espaço; vazio aceita todos |
| `on_drop` | `dropzone` | recebe a carga como **último argumento** |
| `color` | `dropzone` | o contorno do destino válido |

Os dois embrulham o conteúdo sem mudar o tamanho dele: classe e medida vão no filho.
Num `dropzone` dentro de outro, o de dentro que aceita leva a carga. `Esc` desiste.

**`dock(:mode = lado, edge = left)`** — o `QDockWidget`: um painel + um centro.
**Dois filhos** — o painel (0) e o centro (1). N painéis = `dock` aninhados.

```gv
dock(::mode = @lado, edge = left, ::size = @tam_painel, ::float_x = @px, ::float_y = @py, title = Explorador, on_change = salvar_layout()) {
  tree(items = arvore, value = no, abertos = @abertos)
  texteditor(::value = @doc)
}
```

| atributo | default | o que faz |
|---|---|---|
| `mode` | — | **nome** da chave: `left`/`right`/`top`/`bottom` (acoplado), `float`, `hidden`. Vazio = fixo em `edge`, sem cabeçalho interativo |
| `edge` | `left` | borda quando a chave está vazia |
| `size` | vazio | **nome** da chave com a trilha do `splitter` (`"240 fill"`). Vazio = repartem igual, sem alça |
| `float_x` / `float_y` | `__dock_mode_x`/`_y` | **nome** das chaves de posição flutuante |
| `title` | vazio | texto do cabeçalho |
| `on_change` | vazio | ação disparada **depois** de cada mudança (botão ou arrasto) — o gancho de persistência |
| `min` / `handle` / `float_w` / `float_h` | `120` / `6` / `280` / `220` | piso e alça do acoplado; tamanho do flutuante |

O cabeçalho tem `❒`/`▣` (flutua / reacopla, guardando o modo em `mode__prev`),
`✕` (esconde), e é **arrastável**: puxar para uma borda reancora **na soltura**.
Um painel `hidden` deixa uma aba `▸` que o traz de volta. Persistir o layout:
declare `on_change` e no handler grave as chaves (`storage.set` no Luau).

### Menus, barras e janela

**`menubar`** contém `menu(label = Arquivo)`, que contém `menuitem`,
`menuseparator` e outros `menu` (submenus, a profundidade arbitrária).

| tag | atributos |
|---|---|
| `menu` | `label`, `icon`, `disabled` (aceita `@chave`, como o `busy_*` de uma ação em curso), `items`, `variant` (`primary`/`secondary`: o gatilho com o estilo de botão do tema; vazio = chapado, como numa `menubar`), `on_click` (fora da `menubar`: vira split button — o rótulo dispara a ação, o "▾" abre o menu) |
| `menuitem` | `label`, `icon`, `on_click`, `checked` (nome de chave), `disabled` |
| `menuseparator` | — |
| `contextmenu(:items = acoes)` | botão direito no **primeiro** filho; o resto é o menu |

`items`, nos três que o aceitam, é o **nome de uma chave** com um array JSON que
o motor mescla ao menu estático:

```lua
ctx.acoes = json.encode(json.array({
    { label = "Abrir",   action = "abrir" },
    { separator = true },
    { label = "Recentes", items = { { label = "app.gv", action = "abrir_recente" } } },
}))
```

| campo | apelidos |
|---|---|
| `label` | `text` |
| `action` | `on_click`, `on_click` |
| `icon`, `disabled`, `checked` | — |
| `separator` | `is_separator` — sozinho já basta, vira uma linha |
| `items` | submenu, recursivo |

O `checked` de um `menuitem` só **mostra** o check: quem o alterna é o handler
do `on_click`.

Um detalhe que só morde dentro de um componente: a `action` vinda do **JSON**
não recebe o prefixo do componente que o `on_click` escrito no markup recebe.
Na prática funciona, porque uma ação sem prefixo cai de volta na tela ativa;
para um menu que pertence a outro componente, escreva o prefixo à mão
(`action = "OutroComponente::acao"`).

Um `menu` **fora** de uma `menubar` também funciona: é um botão que abre o
menu (no ponto do clique), e que fecha sozinho quando se escolhe um item.

**`dropdownbutton(label = Deploy, on_click = deploy(), ::items = @acoes)`** — o
botão com menu. Com `on_click` é o *split button*: a ação principal à esquerda e
um "▾" colado com as alternativas. Sem `on_click`, o botão inteiro abre o menu.

```gv
dropdownbutton(label = Deploy, on_click = deploy(), ::items = @deploy_extras) {
  menuseparator
  menuitem(label = "Reverter", on_click = reverter())
}
dropdownbutton(label = Exportar, variant = flat) {
  menuitem(label = CSV, on_click = exportar_csv())
  menuitem(label = JSON, on_click = exportar_json())
}
```

| prop | default |
|---|---|
| `label` | o texto do botão |
| `on_click` | a ação principal; presente = split button |
| `items` | **nome da chave** com o JSON do `menu` (`{label, action, separator, items, …}`) |
| `variant` | `primary` (o botão do tema) ou `flat` (transparente, para barra de ferramentas) |
| `caret` | `▾` — a seta do botão-menu (sem `on_click`) |
| `button_class` | — a classe do **botão**: com `color`/`gradient`, ele se pinta como um `button` do app (fundo, `text_color`, `:hover`, `:disabled`, `padding`, `size`, `border_radius`) em vez do primário do tema |

Para o split button casar com os botões vizinhos, dê a ele a mesma classe deles:

```gv
row {
  dropdownbutton(label = Deploy, on_click = deploy(), button_class = "btn btn--primary") { … }
  button("Stop", class = [btn, btn--danger], on_click = parar())
}
```

As opções vêm do markup (`menuitem`, `menuseparator`, `menu` para submenu), do
JSON, ou dos dois somados — e todas as ações são da **tela**. Por baixo é o
`menu` do motor: o painel tem a cor do tema e fecha ao escolher, mas abre no
ponto do clique, não alinhado à borda do botão. No split button as duas metades
têm a mesma altura e só os cantos de fora arredondados.

**`toolbar` + `toolbutton`** — faixa de ações.

| prop do `toolbutton` | default |
|---|---|
| `icon` | `●` — um caractere ou emoji |
| `icon_src` | um `.svg`, no lugar do `icon` |
| `icon_size` | `16` |
| `icon_color` | tema |
| `text` | o rótulo |
| `layout` | `icon` (só o ícone), `beside` (ao lado), `under` (embaixo) |
| `on_click`, `tooltip` | — |

`toolbar` tem `divider` (default `true`), `padding` (`6 8`), `spacing` (4),
`align_y` (`center`).

**`StatusBar(message = @status)`** — mensagem à esquerda, permanentes à direita
pelo `slot`. Props: `divider` (true), `size` (12), `padding` (`4 10`).

**`ButtonBox(accept = Salvar, on_accept = "…", reject = Cancelar)`** — os três
papéis, na ordem da plataforma.

| papel | rótulo | ação | classe | aparência |
|---|---|---|---|---|
| aceitar | `accept` | `on_accept` | `accept_class` | destaque, cor primária |
| recusar | `reject` | `on_reject` | `reject_class` | discreto |
| destrutivo | `destructive` | `on_destructive` | `destructive_class` | vermelho, à esquerda |

**Um botão sem rótulo não aparece** — uma caixa só com `accept` é um botão só.
`order` (`gnome` ou `windows`) força a ordem; sem ele, vale a do alvo de
compilação. `class` no uso pinta a `row` inteira, não os botões.

**`CommandLink(title = "Instalação típica", description = "…", on_click = "…")`** —
botão de duas linhas com seta, o "próximo passo" de um assistente.

**`RoundButton(text = +, color = #89B4FA, size = 48, on_click = "…")`** — botão
circular. Props `text`, `color` (default `#45475A`), `size`, `on_click`. Desde a
0.164 um `button` sem `color` também respeita o `border_radius` (com as cores do
tema).

**`sizegrip`** — canto de redimensionar, para apps com titlebar própria.
`corner` default `size` (14).

**`mdiarea` / `mdisubwindow`** — descritos em "Layout e estrutura".

**`shortcut(key = ctrl+s, on_press = salvar)`** — atalho global, no layout.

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

**Recursos.**

| tag | onde |
|---|---|
| `link(rel = stylesheet, href = "app.gss")` | `resources`; a folha vale **globalmente** |
| `link(rel = theme, href = "theme.json")` | `resources` |
| `link(rel = import, href = "views/cartao.gv")` | `resources` |
| `link(rel = data, as = paises, href = "paises.json")` | `resources`; `as` é obrigatório |
| `script(src = "scripts/app.luau")` | `resources` |
| `style { … }` | folha embutida; **global** por default, `scoped="true"` a prende ao componente |
| `dialog(name = config)` | `resources`; abre com a ação `dialog:config` |

Um `style` num componente é global a menos que você escreva
`scoped="true"` — é a inversão que mais surpreende quem vem do Vue.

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
    ctx.cabecalho = if ctx.cabecalho == "TituloGrande" then "TituloCompacto" else "TituloGrande"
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

### Diálogos não são tags

Um modal do sistema é uma **chamada**, não markup — ele suspende o script e
volta com a resposta:

```lua
if confirm({ title = "Apagar?", message = "Não dá para desfazer." }) then … end
local nome = prompt({ title = "Nome do serviço" })
local cor  = pick_color({ value = ctx.cor })
local arq  = open_file({ filters = { { name = "Imagens", extensions = { "png", "jpg" } } } })
toast({ kind = "success", message = "Salvo" })
progress({ label = "Enviando…" })  progress_set(40)  progress_close()
```

A seção "Todas as funções da camada Luau" documenta cada um. O único que é
markup é o `dialog(name = "…")`, para um modal com **corpo próprio** — a próxima
seção o cobre inteiro.

### O `dialog` — o modal com corpo em markup

Um `dialog(name = X)` é uma **declaração**, não um widget: nada desenha onde a
tag está escrita. Ela registra um template sob o nome `X` (o corpo da tag) e
uma moldura ao lado. O que faz o modal aparecer é a ação **`dialog:X`** de
qualquer botão/menuitem. Ele fecha sozinho quando um botão dele é clicado.

```gv
screen {
  resources {
    dialog(name = editar_servico, title = "Editar serviço", icon = none, dismissible = true) {
      column(class = form) {
        text("Nome", class = rotulo)
        textinput(:value = "__dialog.nome", on_change = "__dialog.nome", placeholder = api-gateway, class = preenche)
        spinbox(:value = "__dialog.replicas", min = 1, max = 32, width = 110)
        checkbox(label = Reiniciar, :checked = "__dialog.restart", on_toggle = "__dialog.restart")
      }
      actions {
        button("Cancelar")
        button("Salvar", on_click = salvar_servico())
      }
    }
  }
  button("Editar", on_click = "dialog:editar_servico")
}
```
```lua
function salvar_servico()
  -- No aceite, o rascunho AINDA está no contexto. Leia aqui.
  local nome     = ctx["__dialog.nome"]     or ""
  local replicas = tonumber(ctx["__dialog.replicas"]) or 1
  local restart  = ctx["__dialog.restart"] == true
  ctx.ultimo = nome .. " · " .. replicas .. (restart and " · restart" or "")
end
```

#### Atributos

| atributo | default | o que faz |
|---|---|---|
| `name` | — (**obrigatório**) | como o modal é aberto (`dialog:name`) e o nome do template do corpo. **Único no app inteiro** — os diálogos vivem num mapa global e são singleton (só um aberto por vez) |
| `title` | — | título do cartão; vazio esconde a linha do cabeçalho |
| `message` | — | um texto acima do corpo; vazio some (não vira linha em branco). Quase sempre ausente num diálogo com conteúdo — o conteúdo já diz o que ele pede |
| `icon` | `none` | `information` (`info`), `warning` (`warn`), `error` (`critical`), `question`, `none`. Um valor desconhecido vira `none`, sem erro |
| `buttons` | um `Fechar` | a lista compacta (forma antiga) — ver o fim da seção. Prefira o bloco `actions { … }` |
| `dismissible` | `true` | se clicar no fundo escurecido fecha (sem despachar nada). `false` obriga a escolher um botão |

Qualquer outro atributo é **erro posicionado** (linha e coluna).

#### `actions { … }` — os botões, como filhos

Os botões do rodapé são um bloco `actions` **dentro** do `dialog`, com `button`
comuns — o texto é o primeiro argumento, como em qualquer `button("…")`:

```gv
dialog(name = deploy, :title = t("deploy.titulo"), icon = question) {
  text("{__dialog.plano}")
  actions {
    button(t("comum.rejeitar"))
    button(t("deploy.so_o_servico"), on_click = deploy_so_o_servico(), role = neutral)
    button(t("comum.aceitar"), on_click = deploy_aceitar())
  }
}
```

| escrita | vira |
|---|---|
| `button("Cancelar")` | sem `on_click` ⇒ **só fecha**, não despacha nada; papel `neutral` |
| `button("Salvar", on_click = salvar)` | ação `salvar`; **com ação, o papel default é `accept`** |
| `button("Voltar", on_click = dialog:editar, role = neutral)` | encadeia: fecha este, abre o `dialog(name = editar)` |
| `button("Remover", on_click = remover, role = destructive)` | papel `destructive` (tom de perigo) |
| `button("Salvar", on_click = MeuComp::salvar)` | ação `MeuComp::salvar` — o `::` de dono, para um modal encapsulado num componente (ver adiante) |

- **Ordem:** a da escrita, da esquerda para a direita, alinhados à direita do
  cartão. Quando não cabem numa linha (rótulos longos, traduções), **quebram
  de linha** — nunca vazam da moldura.
- **Rótulos** (e `title`/`message`) aceitam `{chave}` e `{t('…')}`, resolvidos
  **na abertura** do diálogo — não reavaliam com o diálogo aberto.
- Papéis (**só mudam a cor**, nunca o roteamento): `accept`, `neutral`/`cancel`,
  `destructive`/`danger`. Dentro do `actions` o `role` é o papel do botão do
  diálogo (não o papel de acessibilidade).
- Só `button` e `choice` são lidos dentro do `actions`, e só `text`/primeiro argumento,
  `on_click`/`value` e `role`; `if`, `disabled`, `class` etc. **não** valem aqui.
- `actions {}` (presente e vazio) → **nenhum** botão, só o fundo fecha (útil num
  `progress` que não dá para cancelar). Sem `actions` e sem `buttons` → um único
  `Fechar` neutro que só fecha. Havendo `actions`, o `buttons=` é ignorado.
  Os botões que devolvem valor são `choice` (ver abaixo).

##### `button` e `choice`: o que o clique faz

Dentro do `actions` há **dois** tipos de filho, e cada botão é **um** dos dois:

| escrita | o clique… |
|---|---|
| `button("Cancelar")` | só fecha |
| `button("Salvar", on_click = salvar)` | fecha e **dispara a ação** `salvar` (handler de mesmo nome) |
| `choice("Aceitar", value = aceitar)` | fecha e **devolve o valor** `"aceitar"` a quem abriu o diálogo com `open_dialog` |

`choice` com `on_click`, `choice` sem `value` e `button` com `value` são **erros
de carga** (linha e coluna). `choice` aceita `role` como o `button`.

#### Os dois fluxos do `dialog` — escolha UM por diálogo

**Fluxo A — formulário que salva (`button` + `on_click`).** O diálogo edita
algo; o resultado do clique é "gravar". Abre com `on_click = "dialog:X"` (ou
`open_dialog("X", dados)`), e o handler da ação lê o rascunho `__dialog.*`.

**Fluxo B — decisão que volta como valor (`choice` + `open_dialog`).** O handler
faz um trabalho, mostra opções e precisa da escolha **para continuar**.
`open_dialog` **suspende** o handler (como `confirm`/`prompt`) e devolve o
`value` do `choice` clicado — sempre `string?`:

```gv
dialog(name = deploy, :title = t("deploy.titulo"), icon = question) {
  text("{__dialog.plano}")
  actions {
    button(t("comum.rejeitar"))                              // fecha → nil
    choice(t("deploy.so_o_servico"), value = so, role = neutral)
    choice(t("comum.aceitar"), value = aceitar)
  }
}
```
```lua
function iniciar_deploy(): ()
  local alvo = ctx.selecionado                 -- variáveis LOCAIS: o fluxo é linear
  -- 2º argumento = os dados do diálogo: viram __dialog.plano, que o corpo lê como {__dialog.plano}.
  local escolha = open_dialog("deploy", { plano = calcular_plano(alvo) })  -- ⏸ espera o clique
  if escolha == "aceitar" then
    deploy_com_deps(alvo)
  elseif escolha == "so" then
    deploy_simples(alvo)
  end                                          -- nil: rejeitou, clicou fora ou o nome não existe
end
```

| o usuário… | `open_dialog` devolve |
|---|---|
| clica num `choice` | o `value` dele (`string`) |
| clica num `button` (que só fecha) | `nil` |
| clica no fundo (diálogo `dismissible`, o padrão) | `nil` |
| (o `name` não existe) | `nil`, na hora |

Regras:

- **Não misture os fluxos no mesmo diálogo.** Aberto por `open_dialog`, um
  `button(on_click = …)` **não dispara a ação**: fecha e devolve `nil`. Aberto por
  `dialog:X`, um `choice` **só fecha** (ninguém espera o valor).
- **O retorno é `string?`, nunca `boolean`.** Para um sim/não simples use
  `confirm{}` (devolve `boolean`); para mais de duas respostas, `choice`.
- **Por que B em vez de A para decisões:** com `on_click` a resposta chega a *outro*
  handler, que não sabe de qual serviço/linha se trata — você teria de guardar o
  alvo no contexto e dividir o fluxo em funções. Com `choice`, o alvo é uma variável
  local do mesmo handler.
- **O handler lê o rascunho depois do retorno.** Se o corpo tem campos
  (`__dialog.*`), eles ainda estão no contexto quando `open_dialog` volta; o motor
  só os apaga depois que o handler termina (a menos que ele abra outro diálogo).
- **Os dados do diálogo:** o 2º argumento do `open_dialog` é uma tabela
  `{ chave = valor }`; cada par vira `__dialog.<chave>` (valores como em
  `ctx.x = …`: texto, número, booleano, tabela → JSON). O corpo, o `title`, o
  `message` e os rótulos leem `{__dialog.<chave>}`. Serve também para abrir **já
  preenchido** um formulário (`open_dialog("editar", { nome = item.nome })`). De um
  `on_click = "dialog:X"`, que não passa pelo `open_dialog`, escreva as chaves
  `ctx["__dialog.chave"] = …` **antes** de abrir.

#### `buttons=` — a lista compacta (forma antiga)

Continua valendo, mas o bloco `actions` é a forma recomendada. Botões separados
por `|`; cada um é **`Rótulo:ação:papel`** (ação e papel opcionais):

- o **rótulo** sai do **primeiro** `:`;
- o **papel**, quando é uma palavra-chave conhecida, sai do **último** `:`;
- **o que sobra no meio é a ação inteira — `:` e tudo**.

`Salvar:salvar_perfil:accept`, `Cancelar::` (só fecha), `Voltar:dialog:editar:neutral`,
`Remover:remover:destructive` e `Salvar:MeuComp::salvar:accept` correspondem às
linhas da tabela acima. `buttons=""` → nenhum botão.


#### O corpo e as chaves `__dialog.*`

O corpo do `dialog` é um template comum, **avaliado no contexto do app** — ele
enxerga toda chave que a tela enxerga (as `options` de um `select`, um
`{titulo}`…). É isso que faz um diálogo com campo **dispensar estado por
instância**: o que o usuário digita mora numa chave comum, como em qualquer
`textinput`.

- **Convenção:** prefixe as chaves do corpo com `__dialog.` (`__dialog.nome`,
  `__dialog.cor`). Um `textinput(:value = "__dialog.nome", on_change = "__dialog.nome")`
  grava nessa chave pelo binding legado (a ação é o nome da chave; sem um
  handler com esse nome, o motor escreve o valor ali).
- **O rascunho sobrevive até o handler ler.** Quando o botão de aceite despacha
  a ação, as chaves `__dialog.*` **ainda estão no contexto**; o handler as lê; o
  motor as apaga **depois**. (Numa etapa em que o handler abre OUTRO diálogo, o
  rascunho novo é preservado.)
- **A segunda abertura vem limpa** — a limpeza no fechamento é o que impede o
  modal de reabrir preenchido com a resposta da vez anterior. Para abrir
  **semeado** de propósito, escreva as chaves antes do `dialog:X` (de um handler,
  ou `ctx.show_dialog` no Rust).

#### Abrir, fechar, encadear

| como | de onde |
|---|---|
| `on_click="dialog:X"` | qualquer `button`/`menuitem`, e um botão de outro diálogo |
| `dialog:close` / `dialog:fechar` | fecha o que estiver aberto |
| um botão com ação `dialog:Y` no `actions` | fecha este e abre o `Y` (wizard em modal) |
| `open_dialog("X")` | do Luau, de um handler — abre o `dialog(name = X)` e **suspende** até o clique; devolve o `value` do `choice` (`string?`) |
| `ctx.show_dialog(DialogSpec::…)` | do Rust — recebe o **nome** de um template já registrado em `with_body` |
| `confirm{}` / `prompt{}` / `pick_color{}` / `progress{}` | do Luau — os suspensivos, que **não** são markup |

Um `dialog:X` cujo `X` não existe é **ignorado em silêncio** (a alternativa
seria derrubar o app por um typo; quem aponta isso é a validação de template).

#### Onde o `dialog` pode ser declarado

A coleta das declarações é uma **varredura recursiva** da árvore — não só do
`resources` da tela. Duas composições saem disso:

**1. Um componente que encapsula o próprio modal.** Declare o `dialog`, o
botão que o abre e o `script` do handler **dentro do arquivo do componente**:

```gv
// views/editor_rotulo.gv
component {
  resources {
    script(src = "editor_rotulo.luau")
    dialog(name = editor_rotulo_dlg, title = "Editar rótulo") {
      column(class = form) {
        textinput(:value = "__dialog.texto", on_change = "__dialog.texto", class = preenche)
      }
      actions {
        button("Cancelar")
        button("Salvar", on_click = EditorRotulo::salvar)
      }
    }
  }
  button("Editar…", on_click = "dialog:editor_rotulo_dlg")
}
```

- O `dialog:` do `on_click` **não é namespaceado** — ele é um prefixo que o
  motor consome sozinho (como `window:`/`clipboard:`), então funciona igual
  dentro de um componente com `script`.
- O botão de aceite **precisa do `::` de dono** (`EditorRotulo::salvar`) para a
  ação voltar ao componente, e não à tela. `EditorRotulo` é o `name=` do
  `import` que trouxe o arquivo. Isso só resolve se o componente **tem
  `script`** — sem ele, `MeuComp::salvar` cai na tela ativa (é o comportamento
  correto: um componente sem script não é dono de handler nenhum, e aí o
  handler mora na tela e o `actions` usa a forma simples `button("Salvar", on_click = salvar)`).

**2. Um `dialog` cujo corpo usa um componente.** O corpo é template comum:

```gv
dialog(name = editar_perfil) {
  column(class = form) {
    CampoForm(label = Nome) {
      textinput(:value = "__dialog.nome", on_change = "__dialog.nome", class = preenche)
    }
  }
  actions {
    button("Cancelar")
    button("Salvar", on_click = salvar_perfil())
  }
}
```

O conteúdo passado como `slot` de `CampoForm` pertence a **quem escreveu**
(a tela), então `on_change="__dialog.nome"` fica sem prefixo e grava a chave
normal. Um componente no corpo que tenha `script` próprio segue namespaceando
as ações dele como sempre.

Exemplo completo das duas direções: `examples/onda8b_luau`.

#### Largura dos campos — a armadilha de sempre

O cartão do diálogo é limitado. Desde 0.169, um container intermediário **sem
`width` declarado** com filho `fill` **enche** em vez de colapsar — mas um
`shrink` DECLARADO no meio da cadeia ainda corta o `fill` (ver PRIMITIVAS.md).
Na dúvida, `width: fill` em `.form`, em cada `.campo`/`.row` intermediário e na
classe do próprio `textinput` — e `glacier test --layout`, que acusa o campo
que ficou com área zero.

## A folha de estilo (`.gss`), por inteiro

O `.gss` é CSS **de propósito reduzido**: não há herança de propriedade (a
cor de um `column` não desce para os `text` dele) nem shorthand. Uma regra casa
um nó e aplica as propriedades que esse nó entende.

### Os seletores

As três formas simples:

| forma | casa |
|---|---|
| `.cartao { }` | qualquer nó com `class="cartao"` (o atributo aceita várias, separadas por espaço) |
| `#salvar { }` | o nó com `id="salvar"` |
| `button { }` | o **tipo** do nó: uma primitiva (`column`, `text`, `button`) ou o nome de um componente no uso (`card`) |

E elas se **combinam** como no CSS (0.122):

| forma | casa |
|---|---|
| `row.p-2`, `.a.b`, `button#ok` | **composto**: o nó que tem tudo isso ao mesmo tempo |
| `row > text` | um `text` **filho direto** de um `row` |
| `.lista text` | um `text` em **qualquer profundidade** dentro de `.lista` |
| `*` | qualquer nó |

```gss
row.servico > text.nome          { bold: true; }
row.servico.parado > text.nome   { color: var(--fraco); }
.compacta .lista > row.servico   { padding: 4 10; }
```

É o que dispensa a classe "de cola" em cada nó: o markup dá papéis
(`servico`, `nome`) e o lugar na árvore escolhe a regra. A classe de um
ancestral pode ser **dinâmica** (`class="tela {densidade}"`) — trocar o valor
reestiliza a subárvore inteira, inclusive itens de `foreach`. Exemplo completo:
`examples/seletores` (e `_luau`, e as versões `gv`).

Duas regras de árvore que não são óbvias:

- a **raiz de um componente** responde pelo tipo do template e pelo uso: com
  `Card(class = destaque)` cuja raiz é um `column`, tanto `Card > text` quanto
  `column > text` alcançam os filhos, e `.lista > Card.destaque` alcança a raiz;
- o **conteúdo de slot** tem o **uso** como pai: em `Caixa(class = c) { text }`,
  `.c > text` casa.

Fora da gramática — e **erro de parse com o motivo e a alternativa**, não regra
ignorada: os combinadores de irmão (`+`, `~`), `[atributo]`, `::pseudo-elemento`
e `:estado` num **ancestral** (o estado vem do widget no desenho; para o vizinho
reagir ao hover de um cartão, use classe condicional `class:x--on = …` no `.gv`,
ou faça do cartão um `button`). Uma lista separada por vírgula vale
(`.a, .b { }`) e é expandida em regras independentes.

Mais três famílias de seletor (0.169):

| forma | casa |
|---|---|
| `:not(.a, button)` | o composto que **não** casa nenhum dos argumentos |
| `:is(.a, .b) > text` | qualquer um dos argumentos — o atalho da vírgula no meio do seletor |
| `:first-child`, `:last-child`, `:only-child`, `:nth-child(an+b)` | a posição do nó entre os irmãos |

E **aninhamento** com `&`, como no CSS moderno — o `&` é o seletor do bloco de
fora:

```gss
.btn {
  padding: 8 15;
  &:hover    { background: var(--hover); }   /* .btn:hover */
  &--primary { background: var(--green); }   /* .btn--primary (BEM) */
  .icone     { size: 12; }                   /* .btn .icone */
}
```

**A ordem de especificidade**, do mais fraco ao mais forte:

```
*  <  tag  <  composto só de tags  <  classe  <  composto com classe
   <  id  <  composto com id  <  atributo inline no .gv
```

Por dentro de cada degrau vale a conta do CSS — `(ids, classes + estados,
tags)` —, então `row.servico.parado > text.nome` (0,3,2) vence
`row.servico > text.nome` (0,2,2), que vence `.nome` (0,1,0). Um `#salvar` fora
de `@media` ainda vence uma `.botao` dentro de `@media` — o degrau mais alto
ganha, a `@media` só desempata dentro do mesmo degrau. E o atributo escrito no
markup vence tudo, o que é a razão de a convenção deste projeto tirar estilo do
`.gv`: um `size = 12` inline torna a classe inalcançável.

Regras de mesmo seletor **mesclam**, não se sobrescrevem: um segundo bloco
`.cartao { }` acrescenta o que declara e preserva o resto.

### Todas as propriedades

São estas, e só estas. Qualquer outra é **ignorada com um aviso** que diz o
arquivo, a linha e — quando o engano é hífen vs. sublinhado (`border-radius`)
— o nome certo. Com `app(gss_strict = true)` o aviso vira **erro**.
`border-bottom` e `margin` não existem.

Numa forma de `canvas` (Onda 13), `fill` é apelido de `background`, `stroke`
de `border_color` e `stroke_width` de `border_width` — não são propriedades
novas, é o mesmo campo com o nome do domínio.

| propriedade | apelidos | valor |
|---|---|---|
| `width` | `w` | `fill`, `fill 2`, `shrink`, número |
| `height` | `h` | idem |
| `padding` | — | 1, 2 ou 4 números |
| `spacing` | — | número |
| `align_x` | `align_x` | `start`, `center`, `end` |
| `align_y` | `align_y` | idem |
| `background` | `bg` | `#rrggbb`, `#rrggbbaa` |
| `gradient` | — | `"180 #a #b"` — ângulo opcional + 2 ou mais cores; vale também em `button` |
| `border_radius` | `border_radius` | número, ou 2/4 por canto: `border_radius: 0 6 6 0;` (a ordem do CSS) |
| `border_width` | `border_width` | número |
| `border_color` | `border_color` | cor |
| `color` | — | cor do conteúdo (texto, ícone…) — **mas, no padrão `legacy`, num `button` é a cor de FUNDO**; ver "Cor" abaixo |
| `text_color` | `text_color` | cor do rótulo de um `button` no modo `legacy` (default branco) |
| `size` | — | corpo da fonte (num `button`, o do rótulo) |
| `bold` | — | `true`/`false` — atalho do peso 700, **mantém a família da regra** (0.169; antes caía na sans do sistema) |
| `font_weight` | — | `100`…`900`, `normal` (400) ou `bold` (700) |
| `font_style` | — | `italic`, `normal`, `oblique` |
| `font` | `font_family` | nome da família carregada; `mono` resolve a do app (`app(mono_font = "…")`) ou a do sistema |
| `line_height` | — | `1.4` (múltiplo do `size`) ou `20px` |
| `text_align` | `text_align` | `start`, `center`, `end` |
| `box_shadow` | — | `x y desfoque cor`: `box_shadow: 0 2 8 #00000066;` |
| `opacity` | — | `0`–`1` ou `%` |
| `transition` | — | `background 400ms ease-out` — ver `docs/GSS_MODERNO.md` |
| `display` | — | `none` esconde; qualquer outro valor mostra (`hidden: true` é a forma depreciada) |
| `cursor` | `cursor_icon` | ver a tabela de `cursor` acima |
| `max_width` | `max_width` | número |
| `max_height` | `max_height` | número |
| `direction` | — | `row` \| `column` — **troca o eixo** de um `row`/`column` (0.187). Só nessas duas tags; noutro nó é propriedade ignorada. Os atributos do eixo **não** acompanham: `align_x` continua `align_x`. Escrever `direction =` no nó trava a prop para a folha |
| `columns` | — | número ou trilha — o `columns` de um `grid` (0.187). O atributo inline no nó **vence** a folha: um grid responsivo não escreve `columns =` no markup |
| `hidden` | — | `true`/`false` — **depreciado**, use `display: none`/`display: flex` |

`letter_spacing` é **erro com o motivo**: o iced 0.14 não desenha espaçamento
entre letras.

O motor só aceita a forma com sublinhado, a mesma dos atributos do `.gv`.

### Pseudo-estados

Cinco de interação, pendurados no **último** seletor — `.botao:hover`,
`row > button:hover`. Num **ancestral** valem `:hover` e `:active`
(`.cartao:hover .cartao__titulo`, `.cartao:active .cartao__titulo`): o motor
rastreia o ponteiro sobre o nó do cartão (só quando existe uma regra assim) e
recolore os filhos. O aperto sobre um `button` de dentro é do botão, não do
cartão. `:focus` num ancestral é erro de parse, com a alternativa na mensagem (classe condicional,
`:class.x--on = …`):

```gss
.botao          { background: #313244; }
.botao:hover    { background: #45475A; }
.botao:active   { background: #585B70; }   /* `:pressed` é apelido */
.botao:focus    { border_color: #89B4FA; }
.botao:disabled { color: #6C7086; }
.campo:invalid  { border_color: #F38BA8; } /* controle de form reprovado */
```

Um estado declara só o que **muda**; o resto vem da regra base.

`:hover`/`:focus`/`:active`/`:disabled` são estados nativos do widget. `:invalid`
é do motor: acende num `form_control` enquanto o `{erro_campo}` dele estiver
preenchido (ver "Validação declarada no próprio `form`"). Hoje pega em campos
de texto (`input`, `maskedinput`) e no campo de um `spinbox`; o
`checkbox` não tem gancho de estilo — ele se destaca só pelo `{erro_campo}`.

### Variáveis

`:root` é o único seletor que não casa nó nenhum: ele declara tokens.

```gss
:root {
  --fundo:  #1E1E2E;
  --texto:  #CDD6F4;
  --acento: #89B4FA;
  --fraco:  #7F849C;
}

.rotulo { color: var(--fraco); size: 12; }
.cta    { background: var(--acento); color: var(--fundo); }
```

`var(--nome, #fallback)` aceita um valor de reserva. Os tokens de **todas** as
folhas ativas são juntados antes da substituição, então uma paleta declarada uma
vez no `app.gss` global resolve `var()` dentro de um `style(scoped)` de
componente.

### `@theme`

A paleta do motor (o que os widgets sem classe pintam) pode ser declarada no
próprio `.gss`, sem `theme.json`:

```gss
:root  { --bg: #0A0E14; --tx: #E6EDF3; }
@theme {
  background: var(--bg);  text: var(--tx);
  primary: #58A6FF;  success: #3FB950;  danger: #F85149;
}
```

Um `@theme` **vence** um `link(rel = theme)` — que passa a ser ignorado, com
aviso. É o caminho para uma paleta só, sem duplicar cores entre o JSON e a
folha.

### `@media`

```gss
@media (max-width: 720) {
  .painel { width: fill; }
  .lateral { hidden: true; }
}

@media (min-width: 900) and (min-height: 600) { … }
```

As features são **sete**: `min-width`, `max-width`, `min-height`, `max-height`,
`breakpoint`, `platform` e `portrait`, medidas em pixels da **janela** (o sufixo
`px` é tolerado e ignorado). Todas as condições de uma consulta são combinadas com
E — o `and` é opcional na escrita, e não existe `or`, `not` nem `only screen`. Uma
feature fora dessas sete é erro de parse, com o nome dela na mensagem.

**Dentro de `@media` só a forma com hífen é aceita** nas features numéricas de
CSS — `max_width` ali é **erro de parse** (`Unsupported @media feature`), porque o
nome é uma feature de CSS, não uma propriedade do motor. É a única exceção à regra
do sublinhado neste projeto.

**As pontas diferem de propósito.** `min/max-*` são as do CSS: **inclusivas**
(`@media (max-width: 600)` casa aos 600). `breakpoint` é a faixa nomeada, e as
faixas são `[min, max)`: quem usa `@breakpoints` dos dois lados não escreve número
nenhum e não discorda do `.gv` na fronteira.

Breakpoints com nome:

```gss
@breakpoints {
  mobile: 0 600;
  tablet: 600 1024;
  desktop: 1024;
}

@media (breakpoint: mobile) {
  .shell   { direction: column; }   /* a barra lateral desce: mesma árvore */
  .cartoes { columns: 1; }          /* a grade 3→2→1 */
}

@media (platform: android) { .titulo { size: 20; } }
```

Sem o bloco valem `mobile: 0 600`, `tablet: 600 1024` e `desktop: 1024`. Declarar
**substitui o conjunto inteiro**. As faixas são `[min, max)`, e o mesmo conjunto
alimenta `@media.is("mobile")` no `.gv` e `media.is("mobile")` no Luau; nome não
declarado é falso, e o `glacier check` acusa. `platform` aceita `desktop`, `web` e
`android`.

**Onde rearranjar pelo `.gss`, onde trocar a árvore no `.gv`:** mesma árvore em
ordem diferente é folha de estilo (`direction`, `columns`, `display: none`, ou o
`flow` que quebra sozinho); estrutura de verdade diferente — barra lateral ×
gaveta, mestre-detalhe × pilha — é `if @media.is("mobile")` no `.gv`, porque o
`.gss` não troca a árvore. Duplicar markup por faixa de tamanho é o caminho para
fazer cada correção três vezes. Ver *Responsivo: o tamanho decide*.

### Cor: a regra do CSS

Desde a 0.171 vale a regra do CSS em **todo** widget, inclusive `button`,
`select`, `comboedit` e `menu`: `background` é o fundo e `color` é a cor do
**conteúdo** (texto, ícone, traço do spinner, preenchimento do progressbar).
Os estilos e os componentes embutidos já são escritos assim.

```gss
.btn       { background: var(--acento); color: var(--texto); }
.btn:hover { background: var(--acento-forte); }
```

Um app escrito no sentido antigo (o `color` de um botão era o fundo e o rótulo
era `text_color`) pode pedir `app(gss_color = legacy)` — depreciado, sai numa
versão seguinte. `glacier fmt --migrate-color` converte o app inteiro: o
`.gss`, os `style` dos `.gv`, a cor inline desses quatro widgets e as classes
que um builtin aplica num botão (`tab_class`, `button_class`…); uma classe usada
em botão e em outro nó ganha um comentário `TODO glacier-migrate` para revisão.

### Modo estrito

`app(gss_strict = true)`: propriedade desconhecida no `.gss` é **erro** (com a
sugestão do nome certo), não aviso. É o equivalente, na folha, ao contrato de
`props`. O `glacier check --strict` aplica a mesma regra no projeto inteiro,
sem abrir janela.

### O que o `.gss` **não** faz

- **Não pinta a janela.** O fundo da janela vem do tema (`@theme` ou
  `theme.json`); um `background` numa `column` raiz `fill` desenha um retângulo
  do tamanho da janela a cada quadro, por cima do que o tema já pintou. (Desde
  0.169 o motor **não repinta** um fundo opaco igual ao do ancestral sem borda,
  raio nem sombra — a redundância mais comum já não custa; o `glacier check`
  avisa.)
- **Não herda.** Um `color` numa `column` não desce para os `text` dentro
  dela; a classe vai no `text`.
- **Não tem margem.** O espaço entre irmãos é o `spacing` do pai; a margem
  interna é o `padding` do próprio nó.
- **Não tem borda por lado.** A borda do motor é dos quatro lados.

## O `theme.json`

Uma paleta, carregada com `link(rel = theme, href = "theme.json")`. É o que
pinta a janela e o que dá cor aos widgets que não recebem `color`.

```json
{
  "name": "Meu app",
  "background": "#0F1117",
  "text": "#E6EDF3",
  "primary": "#58A6FF",
  "success": "#3FB950",
  "warning": "#D29922",
  "danger": "#F85149"
}
```

| campo | obrigatório |
|---|---|
| `background`, `text`, `primary`, `success`, `danger` | **sim** — faltar um é erro na carga, com o nome do campo na mensagem |
| `warning` | não; default `#D29922` |
| `name` | não; default `"custom"` — só rotula o tema |

Todas as cores em `#rrggbb` ou `#rrggbbaa`. Um valor que não é hexadecimal
válido também é erro na carga, não um silêncio.

O `theme.json` entra no hot-reload: salvar o arquivo repinta o app aberto.

### Modo claro e escuro: `link(rel = style)`

Um `theme.json` é **uma** paleta. Para o usuário escolher entre claro e escuro,
o app declara **estilos**: cada um é um `.gss` cujo `:root` traz a paleta (os
campos do `theme.json` como tokens) mais os tokens que o `app.gss` usa, e
regras de tag para os widgets nativos.

```gv
resources {
  link(rel = style, as = claro, href = "views/styles/claro.gss")
  link(rel = style, as = escuro, href = "views/styles/escuro.gss")
  link(rel = stylesheet, href = "views/styles/app.gss")
}
```
```gss
/* views/styles/escuro.gss — o claro.gss declara OS MESMOS tokens */
:root {
  --background: #282828;  --text: #D4D4D4;   --primary: #4A9EE0;
  --success: #5FB865;     --danger: #E06C75; --warning: #D9A441;
  --base: #1F1F1F;        --border: #4A4A4A; --muted: #9A9A9A;
}
textinput       { background: var(--base); border_width: 1; border_color: var(--border); }
textinput:focus { border_color: var(--primary); }
```
```lua
function init(): ()
  set_style(if storage.get("tema") == "claro" then "claro" else "escuro")  -- 1º quadro já no tema
end
function trocar_tema(v: string): ()
  storage.set("tema", v)
  set_style(v)
end
```

- **`--background`, `--text`, `--primary`, `--success` e `--danger` são
  obrigatórios** (`--warning` tem default): faltar um é erro na carga, com o
  nome do token. Eles viram o tema do iced — fundo da janela, scrollbars,
  checkbox.
- **O `app.gss` não declara `:root`**, só usa `var(--…)`: a folha do estilo entra
  **por baixo** de todas, e um token de mesmo nome no `app.gss` venceria o do
  estilo, travando a cor nos dois modos. Pelo mesmo motivo, uma classe do app
  vence a regra de tag do estilo.
- **Troca:** `set_style(nome)` no script (no `init`, vale antes do primeiro
  quadro), `on_click="style:nome"` num botão, ou `on_change="style:set"` num
  `select`. Os builtin (`fusion`, `fusion-dark`, `frost`, `phantom`) continuam
  valendo pelo nome. O ativo fica na chave `glacier_style`.
- O motor **não guarda** a escolha: grave-a (`storage`, ou a config do app) e
  reaplique no `init`.
- O arquivo do estilo entra no hot-reload; o ativo é reinstalado ao salvar.
- `textinput` e `textarea` aceitam `background`, `border_*` e `text_color`
  na regra base (não só nos estados), que é o que dá o campo branco sobre a
  janela cinza de um tema claro.

## As convenções que atravessam o catálogo inteiro

**1. `value`/`items` são NOME DE CHAVE, não interpolação.** `value="volume"`,
sem chaves. É o que faz duas instâncias do mesmo widget não colidirem sem estado
por instância. `value="{volume}"` manda o widget procurar uma chave chamada
"42" — e não dá erro.

**2. O par `value` + `active`/`open`/`selected`.** Um é a chave que a ação
escreve, o outro é o valor que o markup lê para destacar. Ver acima.

**3. `on_change` vazio = o widget grava sozinho.** O motor cai em
`ctx[ação] = valor` quando não existe função global com aquele nome. Preencha só
para interceptar.

**4. `{prop|default}` dentro de um componente** usa o default quando a prop não
veio. É como um builtin se configura sem semear nada no contexto global — e é a
forma que você usa nos seus próprios componentes.

**5. Conjunto nomeado = uma chave com itens separados por vírgula.** Seleção
múltipla, `accordion`, nós abertos de uma árvore, `rubberband`: todos usam a
mesma ideia, e o teste no markup é `contains`. A escrita normaliza para vírgula;
a leitura aceita vírgula, ponto e vírgula e espaço.

**6. Todo builtin expõe ganchos de classe.** `*_class` em qualquer prop
(`item_class`, `head_class`, `panel_class`) acrescenta classes ao nó interno
correspondente, sem você precisar reescrever o template. É como se estiliza um
builtin sem forkar.

**7. Dado ausente não é erro.** Chave que não existe, JSON inválido, lista
vazia: o widget desenha vazio. Isso é deliberado — uma tela que ainda não
carregou é uma moldura, não um pânico — e é por isso que semear as chaves no
`init` importa.

**8. Acessibilidade: `role`, `aria_label`, `aria_hidden`.** Três atributos universais, em
qualquer tag. `aria_label="Fechar janela"` é o nome que o leitor de tela lê no lugar do texto
do nó — indispensável num botão só com ícone (`text = "✕"`); `role="button"` dá o papel
quando o padrão da tag não serve (um `container(on_click)` que é, na prática, um botão);
`aria_hidden="true"` tira um nó decorativo da árvore. Com a feature **`a11y`** (só Linux) o
motor publica a árvore da tela no AT-SPI. **Teclado:** o `button` entra na ordem de
**Tab / Shift+Tab**, mostra um anel de foco e **Enter/Espaço** disparam o `on_click`; um
`disabled` fica de fora. Os demais widgets (checkbox, radio, slider, select…) **ainda não**
têm teclado auditado. O `.gss` **avisa no stderr** quando o par `color`/`background` de uma
regra falha no WCAG AA (4,5:1; 3:1 para texto grande) — olhe o terminal ao escrever cores.
Ver `docs/ACESSIBILIDADE.md` do repositório do glacier-ui, com o que não está feito (Orca
não testado, foco e geometria não chegam ao leitor).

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

## Todas as funções da camada Luau

Tudo abaixo é **global** — não há `import`. Os tipos vivem em
`views/scripts/glacier.d.luau` (só o luau-lsp lê; o motor ignora anotações).

A distinção que organiza a lista: **suspende** quer dizer que o motor pausa a
corrotina e a retoma com a resposta — o código fica síncrono e a janela continua
viva. As demais cedem um pedido e retomam na hora.

| suspendem | não suspendem |
|---|---|
| `fetch`, `confirm`, `prompt`, `pick_color`, `open_dialog`, `open_file`, `open_files`, `save_file`, `pick_folder` | todo o resto |

### Rede

#### `fetch(url, opts?) -> { ok, status, body, error }` — **suspende**

```lua
local res = fetch("https://api.exemplo/itens")
if not res.ok then
    toast({ message = `falhou: {res.error}`, kind = "error" })
    return
end
local dados = json.decode(res.body)
```

```lua
-- POST com corpo e cabeçalhos
local res = fetch(url, {
    method = "POST",                                  -- default "GET"
    headers = { ["Content-Type"] = "application/json",
                Authorization = `Bearer {token}` },
    body = json.encode({ nome = "api" }),
    user_agent = "meu-app/1.0",                       -- atalho para o header
})
```

| campo de `opts` | o que é |
|---|---|
| `method` | `"GET"` (default), `"POST"`, … |
| `headers` | tabela `{ [nome] = valor }` |
| `body` | corpo textual |
| `body_base64` | corpo **binário** em base64; vence o `body` |
| `body_file` | caminho de um arquivo: o corpo é o conteúdo **cru** dele, lido pelo motor ao enviar (sem base64, sem passar pelo Lua); vence `body` e `body_base64` |
| `max_redirects` | segue até N redirecionamentos (301/302/303/307/308); padrão `0` devolve o 3xx. Nunca desce de https para http; outro host esquece `Authorization`/`Cookie` |
| `max_bytes` | teto para o corpo da **resposta**; passou, `ok=false` sem encher memória/disco (vale também no `download_file`) |
| `user_agent` | atalho para o header (um `headers` explícito ganha) |
| `timeout` | teto em **milissegundos** para a requisição inteira; estourado, `ok=false`, `status=0`, `error="timeout após …"` |
| `response = "base64"` | só para `file://`: devolve bytes em base64 em vez de texto |
| `cookies` | `false` ignora o jar de cookies neste pedido (ligado por padrão) |
| `signal` | um `abort_controller()`: `ctl:abort()` cancela o pedido |
| `multipart` | `{ fields = {…}, files = {{ name, path, filename?, content_type? }} }` → `multipart/form-data` |

`res.ok` é o que se testa — `status` é o código HTTP e `error` traz a mensagem
quando a requisição nem chegou a responder. **`url` aceita `file://`**, que é
como se lê um arquivo local (a escrita é `write_file`).

**Cookies, `multipart` e cancelamento do `fetch`:**

```lua
-- Cookies: um jar por HOST, em memória. O Set-Cookie é guardado e o Cookie vai sozinho.
fetch("https://api.exemplo/login", { method = "POST", body = creds })   -- guarda a sessão
local perfil = fetch("https://api.exemplo/perfil")                       -- a sessão vai junto
fetch(url, { cookies = false })        -- este pedido ignora o jar
clear_cookies()                        -- esvazia tudo; clear_cookies("api.exemplo") só um host

-- Upload: campos + arquivos do disco, lidos no envio (sem travar a janela).
local up = fetch(url, { method = "POST", multipart = {
    fields = { titulo = "olá" },
    files = { { name = "anexo", path = "relatorio.pdf", content_type = "application/pdf" } },
} })

-- Cancelar: o controle vai em `signal`; abort() pode vir de um botão ou de um timer.
local ctl = abort_controller()
after(5000, function() ctl:abort() end)
local res = fetch(url, { signal = ctl })
if res.error == "cancelado" then … end   -- ok = false, status = 0
```

O cookie só vai para o **host que o definiu** (o `Domain` é ignorado); vale `Path`,
`Secure` (só em `https`) e `Max-Age` (`<= 0` apaga). `Expires`/`SameSite` não são lidos, e o
jar não vai para o disco. Um `Cookie` escrito em `headers` vence o jar. O multipart lê cada
arquivo **inteiro em memória**. `sse` e `websocket` não usam o jar nem o `signal`.
O exemplo `rede_completa` roda tudo isso contra `tools/servidor_rede.py` (que ele mesmo liga e desliga); `rede_progresso` mostra o `on_progress` com uma barra.

#### `http(base_url?, opts?) -> client` — um cliente reutilizável sobre o `fetch`

Quando um script fala com a **mesma API em vários lugares**, criar um `http`
uma vez tira a repetição de base_url, cabeçalhos, timeout e tratamento de erro
de cada chamada. É "orientado a objeto": um construtor, setters encadeáveis,
interceptors e derivação. Todo método de chamada (`:get`, `:post`, …)
**suspende**, como o `fetch` cru.

```lua
-- Um cliente para a API inteira (num módulo, para reusar entre handlers).
local api = http("https://api.exemplo.com/v1", {
    headers = { Accept = "application/json" },
    timeout = 8000,        -- ms, por requisição
    retries = 2,           -- tentativas EXTRAS em falha de rede / 429 / 5xx
})

api:set_header("Authorization", `Bearer {token}`)   -- encadeável (devolve o cliente)
   :on_request(function(req)                         -- roda antes de cada fetch
       req.headers["X-Trace-Id"] = trace_id()
       return req                                    -- devolva a tabela (mutada ou nova)
   end)
   :on_response(function(res) return res end)        -- roda depois, com res.json pronto
   :on_error(function(err)                           -- resultado final não-ok, após os retries
       toast({ message = err.error, kind = "error" })
   end)

local r = api:get("/itens", { query = { page = 1 } })   -- ?page=1, já url-encoded
local r = api:post("/itens", { nome = "x" })            -- body tabela → JSON + Content-Type
if r.ok then usar(r.json) end                           -- r.json = corpo já decodificado
```

**O construtor e o `opts`:**

| campo | o que é |
|---|---|
| `base_url` (1º arg) | prefixo de todo `path`. Um `path` que já é `http(s)://…` **ignora** a base |
| `headers` | cabeçalhos de base; um `headers` na chamada tem prioridade, chave a chave |
| `query` | query params de base; idem, mesclados com os da chamada |
| `timeout` | ms, por requisição — desce para o `fetch` |
| `retries` | tentativas **extras** (0 = uma tentativa). Reenvia enquanto `status == 0`, `429` ou `>= 500` — só métodos idempotentes (`GET/HEAD/OPTIONS/PUT/DELETE/QUERY`); um `POST`/`PATCH` não é refeito sozinho |
| `retry_on` | `function(res) -> boolean` — sobrescreve o critério de retry |
| `cookies` | `false` faz este cliente ignorar o jar (um `cookies` na chamada tem prioridade) |

**Setters (encadeáveis, cada um devolve o cliente):** `set_base_url`,
`set_header(k, v)`, `set_headers(t)`, `remove_header(k)`, `set_query(k, v)`,
`set_timeout(ms)`, `set_retries(n)`, `set_retry_on(fn)`, `set_cookies(bool)`, e
`client:clear_cookies()` (esvazia os cookies do host da `base_url`).

**Interceptors** (rodam na ordem de registro):

- `on_request(fn)` — `fn(req)` recebe `{ method, path, headers, query, body, timeout }`; muta e/ou devolve a tabela.
- `on_response(fn)` — `fn(res)` recebe a resposta já enriquecida (com `res.json`); pode devolver outra.
- `on_error(fn)` — `fn(err)` com `{ status, error, url, method, attempt, body }`, quando o resultado final (depois dos retries) tem `ok == false`.

**Chamadas** — todas suspendem e devolvem a resposta:

| método | |
|---|---|
| `client:get(path, spec?)` / `:delete` / `:head` / `:options` | — |
| `client:query(path, body, spec?)` | o método HTTP `QUERY` (RFC 10008): seguro e idempotente, a consulta no corpo. Sem corpo ou sem `Content-Type` o cliente nem envia (`ok = false`, `status = 0`) |
| `client:post(path, body?, spec?)` / `:put` / `:patch` | `body` tabela → `json.encode` + `Content-Type: application/json` |
| `client:request(spec)` | a forma geral: `{ method, path, url?, headers?, query?, body?, timeout?, cookies?, signal?, multipart? }` |

`on_progress = function(p)` recebe `{ phase = "upload"|"download", done, total?, fraction? }` (também no `fetch`); `signal` (um `abort_controller()`) cancela a chamada — e **não** a repete, mesmo com `retries`.
`multipart` envia `multipart/form-data` pela `base_url` do cliente: `api:post("/upload", nil, { multipart = … })`.

**A resposta** é a do `fetch` (`{ ok, status, body, error }`) mais:

- `res.json` — o corpo decodificado, ou `nil` se não era JSON;
- `res.request` — `{ method, url }` da chamada que a produziu.

**Clientes derivados:** `api:extend("/admin", { headers = { ["X-Role"] = "root" } })`
devolve um cliente novo com a `base_url` estendida, os headers/query/timeout/
retries mesclados e **os interceptors do pai copiados** (o filho acrescenta sem
afetar o pai).

**Em Rust** o mesmo existe em `glacier_ui::net::Client` (`get/post/put/patch/delete/head/options/query` → `.header/.param/.json/.multipart/.abort/.send().await`); ver `docs/REDE.md`.

**O que ele não faz:** cabeçalhos da resposta (o `fetch` não os devolve)
e backoff **entre** retries (os reenvios são imediatos — para
espaçar, componha com `after`).

#### `sse(url, opts?) -> handle` e `websocket(url, opts?) -> handle`

Não suspendem: abrem o stream e devolvem o handle na hora. Os eventos chegam
pelos callbacks.

```lua
local stream = sse("https://api.exemplo/eventos", {
    headers    = { Authorization = `Bearer {token}` },
    on_open    = function() ctx.status = "conectado" end,
    on_message = function(data)
        local ev = json.decode(data)
        ctx.ultimo = ev.texto
    end,
    on_error   = function(msg) ctx.status = `erro: {msg}` end,
    on_close   = function() ctx.status = "desconectado" end,
})

stream:close()
```

`websocket` tem a mesma forma, mais `stream:send("texto")` para escrever na
conexão viva. Guarde o handle (num módulo) se precisar fechar depois.

Por padrão o stream vive até a **janela** fechar, mesmo que o usuário saia da
tela que o abriu. `scope = "screen"` o prende à tela: o motor o fecha ao sair
dela (depois do `on_leave`) e chama o `on_close`. Abra esses streams em
`on_enter` — veja "Ciclo de vida" em Navegação e janelas. `stream:close()`
também dispara o `on_close`.

### Diálogos

#### `confirm(opts) -> boolean` — **suspende**

```lua
if confirm({ title = "Remover?", message = "Não dá para desfazer.",
             confirm_label = "Remover", destructive = true }) then
    remover()
end
```
`destructive = true` pinta o botão como perigoso. Dispensar (Esc, clique fora)
devolve `false`.

#### `prompt(opts) -> string?` — **suspende**

```lua
local nome = prompt({ title = "Renomear", label = "Novo nome", value = atual })
if nome then ctx.servico = nome end        -- nil = desistiu
```

`kind` escolhe o campo — as quatro variantes do `QInputDialog`:

| `kind` | campo | opções que valem |
|---|---|---|
| `"text"` (default) | texto | `placeholder` |
| `"int"` | spinbox inteiro | `min`, `max`, `step` |
| `"double"` | spinbox decimal | `min`, `max`, `step`, `decimals` |
| `"item"` | lista suspensa | `items` |

Mais `title`, `message`, `label`, `value`, `confirm_label`, `cancel_label`.
**O retorno é sempre string**, inclusive nos numéricos — `tonumber()` é de quem
sabe o que o valor significa. E `nil` (desistiu) é diferente de `""`
(respondeu vazio).

#### `pick_color(opts?) -> string?` — **suspende**

```lua
local cor = pick_color({ title = "Cor do tema", value = ctx.cor })
if cor then ctx.cor = cor end              -- "#rrggbb"
```

#### `pick_font(opts?) -> string?` — **suspende**

O `QFontDialog`. Devolve a **família** escolhida (ou `nil` se cancelou). O
campo de tamanho e a amostra são pré-visualização — o retorno é só o nome.

```lua
local f = pick_font({ title = "Fonte do editor", value = ctx.fonte, size = 15 })
if f then ctx.fonte = f end
```

#### `open_file / open_files / save_file / pick_folder(opts?)` — **suspendem**

```lua
local caminho = open_file({
    title = "Escolha a imagem",
    filters = { { name = "Imagens", extensions = { "png", "jpg" } } },
    starting_dir = "/home/ana",
})
if not caminho then return end             -- nil = cancelou
```

`open_files` devolve uma **tabela** de caminhos; `save_file` aceita
`default_name`; `pick_folder` escolhe um diretório. São os diálogos **nativos do
SO**, não desenhados pelo motor.

#### `progress(opts)`, `progress_set(valor?, label?)`, `progress_close()`

**Não suspendem** — de propósito: eles acompanham um trabalho que continua.

```lua
progress({ title = "Baixando", label = "conectando…", max = #pacotes,
           on_cancel = "cancelar_download" })
for i, p in pacotes do
    if ctx.cancelado == "true" then break end
    progress_set(i, `baixando {p.nome}`)
    baixar(p)
end
progress_close()
```

Sem `value` na abertura, a barra nasce **indeterminada** (um spinner) — e
`progress_set(nil)` volta a esse estado. Sem `on_cancel`, o diálogo não tem
botão: é a etapa que não dá para interromper, e um "Cancelar" que não cancela
seria pior que botão nenhum.

### Avisos

#### `toast(opts | "mensagem")`

Efêmero, desenhado **dentro** da janela.

```lua
toast("Salvo")                                          -- kind "info"
toast({ message = "Falhou", kind = "error", title = "Rede" })
```
`kind`: `info` (default), `success`, `warning`, `error`.

#### `notify(opts | "mensagem")`

Notificação **do sistema operacional** — aparece mesmo com o app minimizado.

```lua
notify({ title = "Backup", body = "Terminou", icon = "drive-harddisk" })
```
Mais `app_name`, útil quando o desktop filtra por identidade do app.

#### `console.*` — log para o TERMINAL

`toast`/`notify` são para o **usuário**; `console.*` é para **você**, no
`stdout` do processo (o mesmo lugar do `print`), com cor ANSI, glifo, rótulo e
hora. Os erros de runtime do motor já saem sozinhos no `stderr` — o `console`
não os substitui, é o seu log.

```lua
console.log("carregou", n_itens, { origem = "cache" })   -- vários args; tabela é inspecionada
console.info("igual ao log")
console.warn("cache velho, revalidando")
console.error("deu ruim:", res.error)
console.debug("passo interno")                            -- escondido no nível default
console.table(res.json)                                   -- lista de objetos → grade
```

| método | nível | cor |
|---|---|---|
| `console.debug(...)` | `debug` (0) | cinza |
| `console.log` / `console.info(...)` | `info` (1) | ciano |
| `console.warn(...)` | `warn` (2) | amarelo |
| `console.error(...)` | `error` (3) | vermelho |
| `console.table(rows, columns?)` | `info` | grade `┌─┬─┐`, cabeçalho em negrito |

**Filtro de nível** — só o que for `>=` ao nível configurado imprime:

```lua
console.set_level("warn")        -- daqui pra frente, só warn e error
console.set_level("silent")      -- cala tudo, inclusive error
```

**`console.config(opts)`** — mexe só no que vier, e devolve o próprio `console`:

| opção | default | o que faz |
|---|---|---|
| `level` | `"info"` | `"debug"`/`"info"`(`"log"`)/`"warn"`/`"error"`/`"silent"`, ou `0`–`4` |
| `color` | `true` | `false` tira os códigos ANSI (para um log que vai a arquivo) |
| `timestamp` | `true` | o `HH:MM:SS` no começo da linha |
| `label` | `true` | o glifo + `INFO`/`WARN`/… |
| `prefix` | `""` | texto (em magenta) antes de tudo — bom para marcar o módulo/serviço |

```lua
console.config({ prefix = "[api]", timestamp = false })
```

**`console.table`**: `rows` é uma lista de tabelas (uma linha cada) ou de
escalares (viram a coluna `valor`). `columns` opcional escolhe e ordena as
chaves; sem ele, a união das chaves na ordem em que aparecem. A primeira coluna
é sempre `(índice)` — a chave/posição da linha.

### Internacionalização (i18n)

No **markup**, uma chamada dentro de `{…}`: `{t("titulo")}`, `{t("ola", nome=usuario)}`,
`{t("itens", n=contagem)}` (plural), `{num(preco, 2)}` e `{date(quando)}`. Quando o texto
é **só** a tradução, a forma curta dispensa aspas e chaves: `text(t("titulo"))`,
`button(t("svc.nome", nome = @n))`. Dentro de um texto composto, a chamada continua
entre `{…}` com aspas simples por dentro: `text("Olá, {t('usuario')}")`. Nome sem
aspas é uma **chave do contexto** (`n=contagem` lê `contagem`); com aspas ou número é
literal.

**O motor não traduz nada sozinho:** você escreve um JSON por idioma e ele só troca a chave
pelo texto. `locales/pt-BR.json`: `{ "titulo": "Painel", "itens": { "one": "{n} item",
"other": "{n} itens" } }` (um objeto cujas chaves são todas `zero|one|two|few|many|other` é
plural; qualquer outro objeto agrupa: `menu.abrir`). Chave ausente: aparece a própria chave
e o stderr avisa.

A **locale ativa é a chave `__locale`** do contexto — escrevê-la troca o idioma ao vivo, sem
reiniciar. Com catálogo carregado o motor a semeia com a do sistema (ou a padrão) e semeia
`__locales` (lista JSON das disponíveis, para um `combo(items = __locales)`).

```lua
i18n.set_locale("en")              -- troca ao vivo; aceita `pt` e acha `pt-br`
i18n.locale()                      -- "pt-br"
i18n.t("itens", { n = 3 })         -- "3 itens"   (também {nome = ...} para {nome} na mensagem)
i18n.num(1234.5, 2)                -- "1.234,50" em pt-BR, "1,234.50" em en
i18n.date("2026-10-31")            -- "31/10/2026" / "10/31/2026" (segundos Unix também vale; UTC)
i18n.available()                   -- { "en", "pt-br" }
i18n.load("es", json_texto)        -- carrega um catálogo em tempo de execução
```

O que o script monta (plural com argumento, número, data) **não se reavalia sozinho** ao trocar
a locale — recalcule as chaves no handler que troca o idioma (`atualizar()`); o que está no
markup com `{t(…)}` se reavalia sozinho. Plural: regras do CLDR para pt, fr, en, de, es, it, ru,
uk, pl, ar, ja, zh, ko…; os demais caem na do inglês. **Não há** RTL espelhado (o texto em
árabe sai certo dentro da linha, mas o layout não inverte), nem dígitos locais, hora ou moeda.
Ver `docs/I18N.md` do repositório do glacier-ui.

### Áudio

O global `audio` controla um `audio(name = "…")` pelo nome (precisa da feature `audio`):

```lua
audio.play("musica")   audio.pause("musica")   audio.toggle("musica")   audio.stop("musica")
audio.seek("musica", 30.5)         -- segundos
audio.volume("musica", 0.5)
audio.position("musica")           -- segundos
audio.duration("musica")           -- número ou nil (o formato pode não informar)
audio.playing("musica")            -- boolean
audio.error("musica")              -- string ou nil
audio.available()                  -- false se a feature `audio` está desligada
```

O estado vem de uma thread própria do áudio, então `audio.position` é um retrato de até
~50 ms atrás. `on_ended`/`on_error` do `audio` chegam como ações comuns. Ver `docs/AUDIO.md`.

### Navegação e janelas

```lua
navigate("sobre")        -- troca a tela desta janela
navigate_back()          -- volta uma no histórico (Backspace, Alt+← e o botão "voltar" do mouse também)
set_style("escuro")      -- troca o estilo (um `link(rel = style)` ou um builtin)

open_window("views/detalhe.gv")
open_window({ file = "views/detalhe.gv", title = "Detalhe", width = 400, height = 300 })
open_window({ component = "perfil", title = "Perfil" })   -- já registrado
open_window("ajustes", { size = "420 300", decorations = false })  -- uma tela do `app`, sem moldura

broadcast("item_criado", { id = "42", nome = "api" })     -- para as OUTRAS janelas
app.emit("fechar_painel", { id = "42" })                  -- para ESTA janela
close_window()                                            -- fecha a própria
toggle_minimize_window()                                  -- minimiza ou restaura a própria
```

```lua
local ok, message = import_component("Relatorio")  -- carrega um `lazy_import` (suspende)
import_component("views/relatorio.gv", "Relatorio") -- pelo caminho, sem declaração
unload_component("Relatorio")                      -- solta markup, estilos e VM
```

`broadcast` **não** volta para quem enviou; ele cai no `on_broadcast(evento,
carga)` de cada outra janela. Uma tabela vira JSON na ida e chega decodificada
do outro lado. O par `broadcast` + `close_window` é como uma janela auxiliar
(um formulário) avisa e se dispensa.

**Estado de instância do lado de fora: `app.emit`.** Um `state { … }` é da
instância, e um handler global não escreve nele — a ponte é o evento, em que **quem
tem o estado escuta**: um nó do componente declara `on_app_event = fechar()`, e o
script de quem quer mexer nele faz `app.emit("fechar")`. O pai não precisa conhecer
as chaves internas do filho, e o filho decide o que aceita. Só escuta quem está no
ramo avaliado, e todas as instâncias que declaram a ação recebem. Com payload, ele
chega como o `value` da ação. Um script que prefira o gancho define
`function on_app_event(evento, carga)` — é o mesmo caminho do `on_broadcast`, e quem
só tem `on_broadcast` continua a receber. Em Rust, `Component::on_app_event`.

`decorations = false` abre a filha sem a moldura do sistema, para uma titlebar
própria com `window:drag`/`window:close`. Em Rust,
`WindowSpec::decorations(bool)`. A moldura de uma filha não precisa mais de um
`.child_window(…)`.

#### Ciclo de vida

**Ganchos de nome fixo** — funções globais opcionais; o motor as chama, você só
as define:

| gancho | quando | observação |
|---|---|---|
| `init()` | uma vez, quando a tela monta | é o único que roda na tela **inicial** |
| `on_enter()` | a navegação **chega** a esta tela | depois da troca; não roda na tela inicial |
| `on_leave()` | a navegação **sai** desta tela | antes da troca (ainda é a tela atual); depois dele o motor fecha os streams `scope = "screen"` |
| `on_back()` | Backspace, `Alt+←` ou o botão "voltar" do mouse, com a pilha de telas **vazia** | para apps de tela única, que guardam o caminho em chaves do `ctx`; com histórico o motor volta sozinho e o gancho não roda |
| `on_destroy()` | a janela é fechada de verdade | só a tela atual; `ctx` já não é desenhado, mas `fetch` ainda vale; não roda ao recolher a janela principal para a bandeja |
| `on_broadcast(evento, carga)` | outra janela chamou `broadcast` | uma tabela chega decodificada |
| `on_app_event(evento, carga)` | **esta** janela chamou `app.emit` | sem ele cai no `on_broadcast` (compatibilidade); o markup declara o mesmo gancho com `on_app_event = acao()` |
| `on_error(msg)` | um erro estourou em qualquer função do script | sem ele, o motor mostra um toast de erro |

**Ganchos de nome livre** — você escolhe o nome e aponta para ele no markup ou
nas opções; valem o mesmo para `ctx` e `fetch`:

| onde se declara | quando roda |
|---|---|
| `on_click`, `on_change`, … no markup | o evento do widget (veja o ciclo de uma ação) |
| `form(on_submit = f)` | o envio passou em todas as regras |
| `form(on_validation_error = f)` | o envio falhou; recebe as falhas em JSON |
| `rules="fn:NOME"` | a função global `NOME(valor)` valida o campo |
| `sse`/`websocket` com `on_open`, `on_message`, `on_error`, `on_close` | cada evento do stream (`on_close` também em `close()`, `scope` e queda) |
| `after(ms, fn)` | o temporizador venceu |

**Só em Rust:** os mesmos ganchos como métodos de `Component` (`init`, `on_enter`,
`on_leave`, `on_destroy`, `on_broadcast`, `on_form_submit`,
`on_form_validation_error`, `validate_field`) — um `Component` Rust com
`script` por cima deixa a função Luau de mesmo nome vencer e cai no método
quando ela não existe — e `GlacierDaemon::on_close(|motor, geometria| …)`, o
gancho de fechamento da janela **principal**, que recebe tamanho e posição. Em
Luau, o equivalente de "a janela fechou" é `on_destroy`.

```lua
local conn: StreamHandle? = nil

function on_enter(): ()
    conn = sse(ctx.url, {
        scope = "screen",                       -- fecha sozinho ao sair da tela
        on_message = function(d: string): () ctx.msg = d end,
        on_close = function(): () conn = nil end,
    })
end

function on_leave(): ()
    ctx.ultimo = "saiu"                         -- roda ANTES de o stream fechar
end
```

Pegadinhas:
- `on_enter`/`on_leave` rodam em toda navegação: `navigate`/`navigate_back` do
  script **e** `navigate_to=`/`navigate_back` do markup. Um `navigate()`
  **dentro** de um gancho é ignorado. Navegar para a tela já ativa não dispara
  nada. Só `GlacierUI::navigate_to` chamado direto pelo app Rust os pula.
- Quem abre stream no `init()` de uma tela inicial e não usa `scope` o mantém
  vivo a sessão inteira — é o certo para um SSE global, o errado para o de uma
  tela secundária.
- O gancho de uma tela que **não** é a atual não roda ao fechar a janela: feche
  o que precisar em `on_leave`, não em `on_destroy`.

Exemplos no repositório do glacier-ui: `ciclo_vida_luau` (streams reais com
`scope = "screen"`) e `ciclo_vida_rust` (os mesmos ganchos em `Component`).

### Tempo

```lua
local t = after(2000, function() ctx.dica = "" end)   -- uma vez
t:cancel()                                            -- se ainda não venceu

local p = every(5000, atualizar)                      -- repetido (nome de função também vale)
p:cancel()                                            -- interrompe as próximas
```

`every` é construído sobre `after`: cada disparo reagenda o seguinte. O
`:cancel()` impede as próximas repetições — o disparo já em curso termina.

### Arquivos e persistência

```lua
local ok, erro = write_file("saida/relatorio.txt", texto)   -- sobrescreve
local dados, erro = read_file("saida/relatorio.bin")        -- bytes crus, ou nil + erro
local ok, erro = append_file("saida/log.txt", linha .. "\n") -- acrescenta
local ok, caminho = save_download("chave.txt", texto)     -- pasta Downloads, sem sobrescrever
zip_dir("pasta/origem", "saida/pacote.zip")                  -- compacta a árvore
zip_write("saida/m.zip", { { name = "a.yml", text = "x: 1" } })  -- zip só de texto
local lido = zip_read("saida/m.zip")   -- { ok, entries = { {name, dir, text?} }, error? }

storage.set("ultimo_projeto", { id = "42", nome = "api" })   -- persiste entre execuções
local ultimo = storage.get("ultimo_projeto")                 -- volta decodificado
storage.remove("ultimo_projeto")
```

Nenhum deles suspende — é I/O local. `write_file`/`append_file` devolvem
`(true)` ou `(false, mensagem)`. Desde a 0.168 os três gravadores (`write_file`,
`append_file`, `save_download`) levam a string Luau como **bytes**, então um
arquivo binário atravessa intacto; e `read_file(caminho)` lê de volta, também em
bytes, sem suspender (`conteúdo` ou `nil, mensagem`). `fetch("file://caminho")`
continua servindo para texto (ou base64) dentro de uma corrotina. Um binário que
chega dentro de um JSON vem em base64: `base64.decode(texto)` devolve os bytes
(ou `nil, mensagem`) e `base64.encode(bytes)` faz o caminho inverso.

`storage` é um JSON chaveado que o motor gerencia (a pasta sai do
diretório de dados do `app(id)`, ou do `.storage_dir(...)` no `main.rs`); ao
contrário do `ctx`, ele sobrevive ao
fechar do app e aceita tabelas de volta como tabelas. Para arquivos soltos no
mesmo diretório (cache, downloads), use `ctx.__data_dir`.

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
local function nova()
    local tela = component("views/contador.gv", { n = 1 })  -- ctx inicial
    tela:call("init")
    return tela
end

--- Incrementar soma um e não avisa ninguém.
--- (A segunda linha só aparece quando o teste falha, ou com `-vv`.)
function test_incrementa()
    local tela = nova()
    tela:call("incrementar")              -- um handler que falha LANÇA o erro
    assert_eq(tela:get("n"), "2")         -- ctx vira string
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

**Dados de exemplo são tabelas, não JSON em string.** O `ctx` inicial de
`component(...)` e o `tela:set(chave, valor)` aceitam o mesmo que um script
(`ctx.chave = valor`): texto, número, booleano e **tabela**, que vira JSON. Escreva
`tela:set("itens", { { id = "a", label = "A" }, { id = "b", label = "B" } })`, não
`'[{"id":"a",...}]'`. Lista vazia: `json.array({})` (um `{}` sozinho é objeto). Um
valor que não cabe no contexto (uma função) falha o teste em vez de sumir.

`component()` **não chama o `init`** — chame `tela:call("init")` você mesmo,
como o motor faria ao abrir a tela.

**`tela:eval(código)` roda um trecho Luau dentro da VM do componente.** Cada
`component()` tem a **sua** VM, separada da do arquivo de teste: um
`require("state")` do teste devolve outra tabela, diferente da que os handlers
usam. O `eval` entra na VM certa — mesmo `ctx`, mesmos globais, e o `require`
devolve o **mesmo** módulo (o cache é por arquivo) — e é como um teste injeta o
que o handler consome e que não alcança de fora, tipicamente um cliente de rede
falso:

Num `app(...)` cuja tela inicial vem de `screen(src = …)`, `component("views/app.gv")`
carrega o script dessa tela (desde a 0.173).

```lua
local function nova_com_api(respostas)
    local tela = component("views/app.gv", {})
    tela:call("init")
    -- `ctx` e `require` aqui são os da VM da tela, não os do teste.
    tela:eval([[
        local State = require("state")
        State.enviados = {}
        State.api = { rpc_checked = function(_, cmd)
            table.insert(State.enviados, next(cmd))
            return true, { DeployBatch = {} }
        end }
        ctx.preparado = "sim"
    ]])
    return tela
end
```

Para ler algo de volta, grave no `ctx` dentro do `eval` e use `tela:get`. Um erro
no trecho lança no teste, com o prefixo `eval:`. Como um handler, o trecho **pode
suspender** (e então para ali, como no resto do harness).

**`tela:answer(valor)` responde o diálogo em que o handler suspendeu.** Um
handler que chama `confirm{}`, `prompt{}` ou `open_dialog(…)` **para** ali; o
teste olha o que ficou pronto até aí (o `ctx` semeado, o que *não* foi enviado
ainda) e então responde, e o handler continua de onde parou:

```lua
function test_aceitar_deploya_com_dependencias()
    local tela = nova_com_api(PLANO_3)
    tela:call("running_deploy", "svc_1")      -- para em open_dialog("deploy_plan")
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

**`tela:missing()` é o teste que pega a tela vazia.** Um handler que escreve
`ctx.total` passa em todo teste de handler, e o `.gv` que lê `{totall}` aparece
vazio, sem erro. `missing()` carrega o template como o motor o carrega, avalia
contra o `ctx` de agora e devolve as chaves que o **markup lê e ninguém
publicou** (`{chave}`, `@chave`, `if=`, `for-each=`, `:value`). Chame-o depois
do `init`, e afirme a lista inteira com `assert_complete`:

```lua
function test_toda_chave_que_a_tela_le_e_publicada()
    local tela = component("views/app.gv")
    tela:call("init")
    assert_complete(tela)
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
sendo só com `make run`.

**A árvore avaliada.** `assert_renders("views/app.gv")` falha com a mensagem do
parser (arquivo e linha) se **qualquer** view importada estiver quebrada, mesmo
uma que nenhum outro teste carrega. Para olhar o que a tela *mostra*:

```lua
local tela = component("views/service_export_window.gv", { servico = "api" })
tela:call("init")

tela:texts()      -- { "Exportar serviço", "api" }  — só os visíveis, em ordem
tela:buttons()    -- { "Cancelar", "Exportar" }
local b = tela:find({ kind = "button", text = "Exportar" })   -- 1º que casa, ou nil
b.attrs.on_click  -- "exportar"
tela:find_all({ class = "card" })       -- todos; critérios: kind, text, class, id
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
assert_eq(tela:style(tela:find({ id = "nav" })).width, "100")   -- ou tela:style("nav")
```

Não confere pixels, fontes nem posição, e a ação é disparada por nome
(`tela:call`), não por clique.

`require` num teste também enxerga `views/scripts` e `views/`. O `fetch` não é
resolvido: o handler para na suspensão. Um diálogo (`confirm`, `prompt`,
`open_dialog`) também para o handler, mas se responde com `tela:answer(valor)`.

### JSON

```lua
local t = json.decode(res.body)            -- string -> tabela
local s = json.encode(t)                   -- tabela -> string
ctx.itens = json.encode(json.array(lista)) -- marca como ARRAY
```

`json.array(t)` resolve a ambiguidade da tabela vazia: sem ele,
`json.encode({})` produz `{}` (objeto) e o widget de coleção não acha itens.
Tabelas vindas de `json.decode` já vêm marcadas.

### Data e hora

Aritmética sobre strings ISO — o formato que `dateedit`/`timeedit`/
`datetimeedit` gravam. Tudo devolve `nil` se a entrada não for ISO válida,
inclusive uma data que não existe (31/02).

```lua
date.today()            -- "2026-09-09"
date.now(true)          -- "2026-09-09 14:35:02"  (com segundos)
date.time()             -- "14:35"

date.parse(iso)         -- { year, month, day, hour, min, sec }
date.valid(iso)         -- boolean
date.weekday(iso)       -- 1 = domingo
date.date_of(iso)       -- só a parte da data
date.time_of(iso)       -- só a parte da hora
date.days_in_month(2026, 2)

date.compare(a, b)      -- -1/0/1 pelo INSTANTE, não pelo texto
date.is_before(a, b)    date.is_after(a, b)

date.add(iso, { months = 1, days = -3 })  -- devolve na MESMA forma da entrada
date.diff(a, b)                            -- em dias de calendário
date.diff_seconds(a, b)

date.format(iso, "DD/MM/YYYY HH:mm")       -- tokens YYYY YY MM DD HH mm SS
date.epoch(iso)         date.from_epoch(s, utc?)
date.to_local(iso)      date.to_utc(iso)
```

Duas coisas que economizam depuração: `add` anda pelo **calendário** (31/01 + 1
mês = 28/02, não 03/03), e `compare` funciona entre formas diferentes
(`"2026-09-10 08:00"` vs. `"2026-09-10"`) porque compara o instante.

### O resto

```lua
viewport()                              -- { width, height } da janela agora
media.width                             -- o mesmo viewport, em px lógicos
media.height
media.platform                          -- "desktop" | "web" | "android"
media.is("mobile")                      -- a faixa do `@breakpoints` do .gss
media.breakpoints                       -- {{ name, min, max? }, …} na ordem da folha
append_textarea("meus_logs", linha)     -- acrescenta ao `textarea` ligado à chave
print("depurando", valor)               -- vai para o terminal
```

`media` é a mesma fonte do `@media` do `.gv` e do `@breakpoints` do `.gss` — um
handler que precisa decidir pelo tamanho (abrir gaveta × painel) lê daqui, não de uma
constante copiada. Só leitura. Não há `media.portrait`: derive de
`media.height > media.width`. Nome de breakpoint não declarado é `false`.

`append_textarea` é **incremental**: o motor insere no fim do buffer em vez de
recriá-lo, então o scroll é preservado e o custo é do texto novo, não do
conteúdo todo. É o que torna um log vivo viável — reescrever `ctx.meus_logs`
inteiro a cada linha faria a área pular para o topo.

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

## O que o Rust te dá

Só é necessário quando o comportamento quer tipos de verdade, uma thread, ou
uma crate. Um app inteiro pode não ter Rust nenhum além do `main`.

```rust
use glacier_ui::{Component, Context, Template};

pub struct Contador { valor: i32 }

impl Component for Contador {
    fn name(&self) -> &str { "contador" }                       // o nome da tag/tela
    fn template(&self) -> Template { Template::File("views/contador.gv".into()) }

    fn init(&mut self, ctx: &mut Context) {                      // uma vez, ao montar
        ctx.set("contador", self.valor.to_string());
    }

    fn update(&mut self, acao: &str, valor: Option<&str>, ctx: &mut Context) {
        match acao {
            "somar"    => self.valor += 1,
            "subtrair" => self.valor -= 1,
            "passo" => {                                        // ação com valor
                let Some(t) = valor else { return };
                if let Ok(n) = t.trim().parse::<i32>() { self.valor = n; }
            }
            _ => return,
        }
        ctx.set("contador", self.valor.to_string());             // publique ao fim
    }
}
```

O `GlacierDaemon` é o que abre a janela. Moldura, ícone, geometria lembrada,
diretório de dados e bandeja se declaram no `screen`/`app`/`tray` do
template; o builder fica com o que o markup não expressa:

```rust
GlacierDaemon::new()
    .font_named("Inter", include_bytes!("Inter.ttf"))   // `font="Inter"` no .gv/.gss
    .main_template("views/app.gv")   // título e tamanho: `screen(title = "…", size = "…")`
    .run()

// uma tela cuja lógica é um `impl Component` em Rust é a exceção que pede `.main`:
GlacierDaemon::new()
    .main(|motor| {
        motor.register(Box::new(Contador::new())).ok();
        motor.set_initial_screen("contador");
    })
    .run()
```

A tabela completa do que cada chamada vira no markup está em "O `main.rs`: o
mínimo de Rust".

Rust e Luau convivem: um componente Rust cujo `.gv` tenha `script` roda o
Luau **primeiro** e cai no `update` do Rust só para as ações que o script não
define.

### Expor uma função ou objeto Rust ao `script`

O motor injeta um punhado de globais no Luau (`fetch`, `json`, `storage`, …). O
app acrescenta os seus com `GlacierDaemon::lua_extension` — um closure
`Fn(&mlua::Lua) -> mlua::Result<()>` que roda em **cada VM Luau nova** (uma por
componente com `script`, em qualquer janela), **depois** dos globais do motor e
**antes** do `script` do usuário. É a ponte para acoplar um banco de dados, um
cofre de segredos, um SDK — coisas que o motor não traz e não deveria. O `mlua`
sai reexportado como `glacier_ui::mlua`, então o app não fixa uma versão dele.

Uma **função** solta:

```rust
use glacier_ui::{mlua, GlacierDaemon};

GlacierDaemon::new()
    .lua_extension(|lua: &mlua::Lua| {
        let somar = lua.create_function(|_, (a, b): (i64, i64)| Ok(a + b))?;
        lua.globals().set("somar", somar)      // → `somar(2, 3)` no `script`
    })
    // …
```

Um **objeto** com métodos (o padrão de um client): uma `struct` que implementa
`mlua::UserData`, devolvida por uma função-fábrica registrada como global.

```rust
use std::cell::RefCell;
use glacier_ui::mlua::{self, UserData, UserDataMethods};

struct Kv(RefCell<std::collections::HashMap<String, String>>);

impl UserData for Kv {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("get", |_, this, k: String| {
            Ok(this.0.borrow().get(&k).cloned())          // Option<String> → string | nil
        });
        m.add_method("set", |_, this, (k, v): (String, String)| {
            this.0.borrow_mut().insert(k, v);
            Ok(())
        });
    }
}

// no builder:
.lua_extension(|lua: &mlua::Lua| {
    let abrir = lua.create_function(|lua, ()| {
        lua.create_userdata(Kv(RefCell::new(Default::default())))
    })?;
    let kv = lua.create_table()?;
    kv.set("abrir", abrir)?;
    lua.globals().set("kv", kv)                 // → `local d = kv.abrir(); d:set("a","1")`
})
```

`RefCell` (não `&mut self`) porque `add_method` entrega `&self`; o app é
single-thread (a thread da UI), então não há disputa. Um `Err` na extensão
aborta a construção do componente com a mesma cara de um `script` malformado —
melhor que um componente meio-instalado.

Também há a função livre `glacier_ui::register_lua_extension(ext)`, idêntica, para
quem não tem o builder à mão. Registrar duas vezes instala duas vezes.

O exemplo `sqlite_crud` do repositório do glacier-ui leva isso ao fim: um global
`sqlite` com `connect`/`execute`/`query`/`begin`/`commit`/`close`, e um CRUD
escrito só no `script`.

### i18n, áudio e acessibilidade no `GlacierDaemon`

```rust
GlacierDaemon::new()
    .locales_dir("locales")                                   // pt-BR.json, en.json… (só nativo)
    .locale_json("es", include_str!("../locales/es.json"))    // embutido: serve na web também
    .default_locale("pt-BR")                                  // padrão: o primeiro carregado
```

`ctx.set("__locale", "en".into())` troca o idioma num `Component`. Áudio: a API pública é
`glacier_ui::audio::{play, pause, toggle, stop, seek, set_volume, status}`; as features do
`Cargo.toml` do app são `audio` (o `audio`) e `a11y` (a árvore no AT-SPI, só Linux):
`glacier-ui = { version = "…", features = ["audio", "a11y"] }`.

## Receitas

**Um formulário que valida antes de enviar** — as regras no `form`, o motor
valida ao enviar (ver "Validação declarada no próprio `form`"):

```gv
form(on_submit = salvar(), on_validation_error = apontar()) {
  input(form_control = email, rules = "required|email", msg = "e-mail inválido")
  input(form_control = senha, secure = true, rules = "required|minlen:6", msg = "mínimo 6")
  text("{erro_email}", class = erro, if = @erro_email is not empty)
  text("{erro_senha}", class = erro, if = @erro_senha is not empty)
  button("Entrar", type = submit)
}
```
`salvar` só roda se tudo passou; `apontar` recebe as falhas em JSON. O
`.campo:invalid` no `.gss` acende sozinho.

**Carregar dados ao abrir a tela** — chame do `init`; o `fetch` suspende sem
travar a janela.

**Mostrar um artigo que vem de fora** — o texto vai para uma chave, e o `prose` o
lê na sintaxe em que está guardado:

```lua
function init()
    local res = fetch("file://conteudo/artigo.html")   -- ou uma URL de API, ou um banco
    ctx.artigo = res.ok and res.body or ""
end
```
```gv
prose(class = corpo, syntax = html, content = @artigo)
```
A estrutura (manchete, citação, figura com legenda) vem do próprio texto; o markup só
decide onde ele aparece. Links de dado só abrem `http`/`https`/`mailto`.

**Uma lista mestre-detalhe** — a lista escreve o id numa chave, o detalhe lê:

```gv
listview(::items = @servicos, ::value = @sel, selected = @sel)
column("… {sel_nome} …", if = @sel, class = detalhe)
```
O script observa a ação de seleção e publica os campos do detalhe.

**Um item que abre um modal** — declare o `dialog` no `resources` e dispare
`dialog:nome`; ou use `confirm{}`/`prompt{}` no script, que suspendem.

**Trabalho longo com progresso** — `progress{}` no começo, `progress_set(n)` no
meio, `progress_close()` no fim. Ele não suspende: o trabalho continua.

**Polling** — `every(5000, atualizar)` no `init`, guardando o handle se precisar
cancelar depois.

## Antes de dizer que está pronto

- `make lint` passa (clippy + type-check dos `.luau`).
- `glacier check` passa sem avisos — formas depreciadas, classes órfãs, fundo
  redundante, **ação sem os parênteses dela** (`on_click = salvar()`) e handler do
  template que não existe no script (com a aridade e o tipo dos argumentos).
  `glacier fmt --migrate` reescreve o que for migração mecânica, `glacier fmt`
  reindenta sem perder comentário.
- `glacier check --tipos` está em dia: o `views/scripts/ctx.d.luau` gerado é o que
  faz o `ctx` aparecer no editor com o tipo de cada chave. Rode depois de gravar
  uma chave nova; no CI, o arquivo gerado deve dar diff zero.
- `glacier test` passa. Handler novo, teste novo em `tests/` — o do preset é o
  molde.
- O app **abre**: `make run`. Um `.gv` com erro de sintaxe falha na carga com a linha
  e a coluna; um `UnknownComponent` é tag com a caixa errada.
- Toda chave que o markup lê é escrita em algum lugar — um `{total}` que ninguém
  publica renderiza **vazio**, sem aviso.
- Nenhum `width="fill"` dentro de um ancestral `shrink` **declarado**, e nenhum
  `height="fill"` dentro de um `scrollable` (`glacier test --layout` confere).
- Se a tela se reorganiza por tamanho: `glacier test --layout 400x800,768x900,1280x820`
  passa nas três medidas, e o que precisa sobreviver à troca de ramo está numa chave
  (`::value = @x`, `state { … }`) — não solto num widget.
- Toda tela que pode crescer tem `scrollable`.
- O estilo está no `.gss`, não inline (as três exceções estão na seção de
  convenções).

## Convenções deste projeto

- **Templates são `.gv`**; folhas de estilo, `.gss`. Não existe `.kdl`, `.iss`
  nem `.rss` — se vir menção a esses, é documentação velha.
- **Scripts são Luau**, em `views/scripts/`. Os tipos de tudo que o motor injeta
  estão em `views/scripts/glacier.d.luau`.
- **Um nome em `globals` no `.luaurc` perde o tipo.** O luau-lsp trata todo nome
  listado ali como `any`, o que **anula** a declaração correspondente do
  `glacier.d.luau`: com `fetch` na lista, `fetch(…).campo_que_nao_existe` deixa
  de ser erro. Por isso o `.luaurc` deste projeto só guarda `require` em
  `globals`: os nomes do motor têm tipo declarado em `glacier.d.luau` e em
  `ctx.d.luau`, e quem os apresenta ao luau-lsp é o `definitionFiles` do
  `.vscode/settings.json` (e o `make luau`). Se um global do motor aparecer
  "desconhecido" no editor, falta o arquivo de definições — pôr o nome em
  `globals` cala o aviso e mata o type-check dele junto. E um global **novo** se
  declara no `.d.luau`, não aqui.
- **Um valor que o app nomeia não precisa de estado por instância.** A chave
  entra por prop e a ação carrega a chave — é como `spinbox`, `tabbar` e
  `pagination` funcionam sem colidir entre instâncias.
