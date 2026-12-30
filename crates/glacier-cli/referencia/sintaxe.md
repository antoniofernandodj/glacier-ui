## A sintaxe do `.gv`

Uma tela se escreve em `.gv`, o markup de **blocos**: `tag(atributo = valor) {
filhos }`, sem tag de fechamento. Um erro aponta o arquivo, a linha e a coluna do
`.gv`.

Cada template é referenciado pelo **nome real do arquivo**, com a extensão:
`link(rel = import, href = "views/cartao.gv")`. Sem `.main_template`, o runner
procura o template principal em `views/app.gv` e em `app.gv`, nessa ordem.

Um componente inteiro, com o estado e os comandos dele:

```gv
component {
  viewmodel {
    return {
      state = { n = 0 },
      commands = {
        somar = function(vm) vm.n += 1 end,
      },
    }
  }

  column(class = tela) {
    text(@n, class = numero)

    if @n == 0 {
      text("Ainda não clicou.", class = nota)
    } else {
      text("Clicou {n} vezes.", class = nota)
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

### Quando falta o valor, e o que se deriva

`@x ?? "padrão"` vale o padrão quando a chave está ausente ou é nula: `text(@total ?? "nenhum")`,
`text("{@nome ?? 'sem nome'}")`.

Um valor derivado que só a tela usa pode ficar num bloco `computed` no nível do `component`, da
`screen` ou de qualquer bloco. Uma entrada lê as anteriores, e vale para os irmãos e os
descendentes:

```gv
component {
  computed {
    total = len(@servicos)
    titulo = @total == 0 ? "Nenhum serviço" : "@total serviços"
  }
  text(@titulo)
}
```

O script não lê essas chaves, e ligar um widget a uma delas é erro. O que o Luau também precisa, ou
que pede mais que uma expressão, vai no `computed` do ViewModel (`glacier docs viewmodel`).

### Tipos

```gv
type Servico from "models/servicos.luau"  // um `export type` do módulo
type Aba = "geral" | "logs"

component {
  props {
    servicos: {Servico}
    aba: Aba = geral
    ao_abrir: action
  }
  state { escolhido: Servico? = null }
}
```

`string`, `number`, `bool`, `{T}` (lista), `{ campo: T }`, `{ [string]: T }`, `T?`, `"a" | "b"`,
`any`, e em `props` também `action` e `component`. `type` só no nível do arquivo, com maiúscula. Os
tipos não mudam a execução: o `glacier check` acusa campo que não existe (`@s.nmoe`), `each` sobre o
que não é lista, prop de outro tipo, comparação impossível, `match` sem um dos casos e argumento de
ação errado. `T? = null` é "sem valor ainda": falso no `if`, `nil` no Luau.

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
  caminho seguro é buscar no `on_enter`, gravar num campo de store e ler isso,
  de forma síncrona, no `init`.
- **Máscara em Luau (`on_change` que reescreve o valor)** funciona, e desde a
  0.182.4 o cursor fica onde estava. Antes, cada dígito entrava na frente do
  anterior. Para CPF/CEP/data prefira `maskedinput(mask = …)`, que guarda o valor
  cru; a máscara em Luau é para o que os presets não cobrem (telefone com 10 **ou**
  11 dígitos).

No editor, a extensão do VS Code (`glacier install-extensions`) dá realce,
links e F12 ao `.gv`.
