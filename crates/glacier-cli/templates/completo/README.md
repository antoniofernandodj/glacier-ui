# {{titulo}}

Aplicação desktop com [glacier-ui](https://crates.io/crates/glacier-ui): a
interface é descrita em blocos (`.gv`), o estilo num `.gss` CSS-like e o
comportamento em [Luau](https://luau.org) interpretado em runtime.

```
cargo run
```

## O mapa

```
src/main.rs                     a casca: só sobe o runner
views/
├── app.gv                      o app(…): a janela, o tema e o componente raiz
├── janela.gv                   titlebar própria, sidebar e roteador
├── home.gv                     rota "home"   — a View: cards, each, match
├── home.vm.luau                o ViewModel da home
├── sobre.gv                    rota "sobre"  — component
├── components/
│   ├── nav_item.gv             item de sidebar, com contrato em props
│   └── stat_card.gv            cartão de número, com prop opcional
├── scripts/
│   ├── stores.luau             o estado que mais de uma parte usa: a rota, os serviços
│   ├── app.luau                só o que o motor chama pelo nome (on_back)
│   ├── models/servicos.luau    o Model: os tipos, os dados e a consulta do IP
│   ├── ctx.d.luau              o tipo do `vm` de cada ViewModel (gerado: make tipos)
│   └── glacier.d.luau          tipos dos globais do motor (só para o luau-lsp)
└── styles/
    ├── theme.json              tema do iced (cores base dos widgets)
    └── app.gss                 tokens :root + as classes compartilhadas
```

## Como as peças se ligam

- **Um registro só.** O runner abre `views/app.gv` sozinho; os outros templates
  entram por `link(rel = import)` e são carregados em cascata.
- **MVVM.** `home.gv` é a View; `home.vm.luau` é o ViewModel (estado e comandos);
  `scripts/models/servicos.luau` é o Model.
- **Stores no lugar do `ctx`.** O que mais de uma parte lê mora num `app_store`
  (`scripts/stores.luau`): a barra lateral e o roteador leem a rota, e a sidebar mostra quantos
  serviços a home tem ativos. Lê-se direto, grava-se por `.set(…)`. O `ctx` global não se usa.
- **Telas tipadas.** As `props` dizem o tipo que esperam, e cada comando anota o `vm` com o tipo
  gerado do ViewModel. Um campo escrito errado é acusado por `make lint`, não na tela vazia.
- `components/stat_card.gv` tem um `viewmodel { … }` próprio: cada cartão com o seu `fixado`.
- **Tipos de verdade.** O estado guarda bool, número e lista como são (`if = @i.ativo`,
  `@itens is empty`), sem `== "1"`.
- **Botão ocupado.** `app(busy_buttons = true)`: enquanto `buscar_ip` espera o
  `fetch`, o botão fica desabilitado e não roda duas vezes; o spinner lê
  `@busy.buscar_ip`. Nenhuma trava à mão.
- **Onde fica cada estilo.** Classe usada por mais de um template vai no
  `app.gss`; classe de um template só vai no `style(scoped = true)` dele.

## Caminhos: cada um resolve de um jeito

| Onde | Relativo a |
|---|---|
| `link(rel = theme)`, `link(rel = stylesheet)` | o diretório de onde o app roda (a raiz do projeto) |
| `link(rel = import)` | o próprio `.gv` que importa |
| `script(src = "…")` | o próprio `.gv` |
| `require("…")` no Luau | o arquivo `.luau` que chama |

## O `app`: a raiz do arquivo

`src/main.rs` só sobe o runner: sem `.main`, ele abre `views/app.gv`, cuja raiz
é o `app(...)`. O que descreve a janela e o aplicativo mora nele:

```
app(id = …, remember_geometry = true, size = "980 640", min_size = "560 420",
    decorations = false) {
  resources { … }          // tema, folhas .gss, componentes globais
  screen(name = app, initial = true, title = "…") { … }
}
```

- **`size`, `min_size`, `decorations`** são da janela principal, e ficam no `app`.
  O **`title`** é da `screen` e acompanha a navegação (recarrega a quente).
- **`decorations = false`** troca a titlebar do SO pela que o template desenha.
  As ações `window:*` do `app.gv` são built-in do motor: não há handler para
  elas no Luau.
- **`id`** dá nome ao diretório de dados (`~/.local/share/<id>`,
  `%APPDATA%\<id>`), a raiz gravável do global `storage` do Luau — fora dos
  assets, read-only num app instalado.
- **`remember_geometry = true`** grava tamanho/posição ao fechar e restaura ao
  abrir. No Wayland só o tamanho volta. O pedido de fechar passa pelo runner
  sozinho, para a geometria ser salva antes de a janela sumir.
- Uma janela aberta por `open_window("tela", { size = "…" })` abre uma **tela do
  app**; o tamanho vai na chamada, não no markup da tela.

## A janela sem decoração

O motor não empilha camadas, então a moldura de 5px que dá as alças de
redimensionar é montada como **linha de cima / faixa do meio / linha de baixo**.
Cada alça declara o próprio `cursor` e a direção (`window:resize:nw`, `:n`, …).

## Templates: `app`, `screen` e `component`

Todo `.gv` começa com uma casca que envolve o arquivo inteiro:

- **`app`** é a raiz do manifesto: o aplicativo (`id`, janela principal, `tray`,
  `resources` global) e as telas dele.
- **`screen`** é uma **tela**: sob o `app` aceita `name`, `initial`, `title` e
  `src`, e é só conteúdo — `size`, `icon` e o resto da janela são do `app`. Um
  arquivo avulso com raiz `screen` (o que o `src` aponta) é uma tela válida.
- **`component`** é um pedaço de tela (o que um `import` traz) e **não aceita
  atributo nenhum**.

Dentro da casca, `resources` guarda o que ela precisa (estilos, scripts, `link`)
e o resto é o layout.

## `props`: o contrato de um componente

`components/nav_item.gv` e `components/stat_card.gv` declaram as props que
aceitam, com default para as opcionais. Uma prop ausente e sem default vale
string vazia.

O `nav_item` é um `component(scope = parent)`: não tem estado, recebe de fora se está ativo
e chama o `ir(…)` da `Janela`.

## Controle de fluxo

`if`/`else` e `for_each` são **atributos**, aplicáveis a qualquer elemento — não
é preciso uma tag invólucro para condicionar um nó só:

```gv
text("ativo", class = tag_ok, if = @i.ativo)
text("parado", class = tag_off, else)
```

`each` itera uma lista do estado (no ViewModel, `json.array(…)`); `var` nomeia a variável de cada volta, e um objeto vira
`{i.campo}`.

## Luau: a convenção de `require`

`require` resolve relativo ao **arquivo que chama**, como em Node:

- irmão no mesmo diretório → nome nu: `require("servicos")`
- num `.gv` ou `.vm.luau`, a partir da pasta dele: `require("scripts/stores")`
- pacote pai → prefixo `../`: `require("../scripts/stores")`

O `app.luau` tem só o que o motor chama pelo nome. Essas funções parecem não usadas para o
linter — daí o `--!nolint FunctionUnused` no topo.

`require` é cacheado pelo **caminho resolvido**, então todos os ViewModels recebem a mesma
tabela do Model e os mesmos stores.

## `fetch` não trava a UI

Uma leitura vai numa `queries` do ViewModel: ela roda sozinha, a tela lê
`@servicos.status`, e a resposta velha é descartada. Por baixo, o `fetch` **suspende a corrotina** da ação e retoma quando a resposta chega. A
janela continua respondendo, e o código segue linear, com cara de `await`:

```lua
vm.status = "buscando..."    -- já aparece na tela, antes da suspensão
local res = fetch("https://api.ipify.org?format=json")
```

O retorno é `{ ok, status, body, error }`.

## Estilo

Precedência do mais fraco ao mais forte: **tag < classe < id < inline**; num
`class="a b"`, `b` sobrepõe `a`.

Os seletores se combinam como no CSS: `row.servico > text.nome` (composto e
filho direto), `.lista text` (descendente), `*`. Um composto fica logo acima do
seu tier na escada (`row.x` vence `.x`), e `+`, `~` e `[attr]` são erro de
parse. `glacier docs sintaxe` tem a gramática inteira.

Os tokens em `:root` são a fonte única da paleta, e `var()` atravessa
stylesheets — os mesmos nomes resolvem dentro dos `style(scoped)` dos
templates. O `theme.json` é outra coisa: é o tema do iced, as cores base dos
widgets.

Num `button`, `background` é o **fundo** e `color` é o texto, como no resto.

`@media` casa contra o tamanho da janela em px lógicos. O motor **não reflui
`row` para `column`**, então em janelas estreitas o caminho é esconder o cromo
de menor prioridade (`hidden: true`) em vez de tentar recolocá-lo.

## Hot-reload

Com o app aberto, salve qualquer `.gv`, `.gss` ou `.luau`: o motor relê e
redesenha. Só `src/main.rs` exige recompilar — e ele quase não muda.

## Tipos no editor

Os globais que o motor injeta têm tipo em `views/scripts/glacier.d.luau`, e o `vm` de
cada ViewModel em `views/scripts/ctx.d.luau` (gerado por `make tipos`). O `.vscode/settings.json` do projeto já apresenta os dois ao
[luau-lsp](https://github.com/JohnnyMorganz/luau-lsp); na linha de comando é:

```
luau-lsp analyze --definitions=@glacier=views/scripts/glacier.d.luau --definitions=@ctx=views/scripts/ctx.d.luau views/scripts
```

Ou, simplesmente, `make luau`.

Para realce e ir-para-definição nos `.gv`/`.gss`, instale as extensões de VS
Code com `glacier install-extensions`.
