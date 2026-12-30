# AGENTS.md

App [glacier-ui](https://github.com/antoniofernandodj/glacier-ui): GUI declarativa em Rust, com
markup `.gv`, estilo `.gss` e comportamento em Luau. A lib é nova e você provavelmente não a
conhece: **não deduza de HTML, CSS, Vue ou Slint**. Consulte antes de escrever.

## A referência vem pela CLI

```sh
glacier docs                  # os tópicos
glacier docs button           # a entrada de um widget ou função (tableview, fetch, confirm…)
glacier docs scripts          # um tópico inteiro
glacier docs buscar padding   # onde um termo aparece
glacier docs cli              # os comandos e o que cada aviso do `check` quer dizer
```

| antes de… | leia |
|---|---|
| escrever a primeira tela | `sintaxe` e `conceitos` |
| usar uma tag que ainda não usou | `glacier docs <tag>` (`catalogo` para os atributos comuns) |
| montar um layout | `layout` |
| escrever `.gss` ou trocar cores | `gss`, `tema` |
| decidir onde um dado mora | `conceitos`, `viewmodel` e `glacier docs app_store` |
| escrever Luau | `scripts`, `viewmodel`, e `glacier docs <função>` |
| ler ou gravar num servidor | `rede`, e as `queries` em `viewmodel` |
| usar componentes prontos (`@nome/…`, `glacier add`) | `bibliotecas` |
| testar | `testes` |
| investigar algo que não aparece | `armadilhas` |

## O ciclo, a cada mudança

```sh
glacier fmt                  # reindenta
make telas                   # glacier check --strict --sem-ctx: classe órfã, ação sem comando,
                             # leitura sem dono, tipo errado (`--json`: com a correção pronta)
make tipos                   # regenera o ctx.d.luau: o tipo do `vm` de cada ViewModel
make luau                    # type-check dos scripts e dos viewmodels escritos nos .gv
glacier test --layout        # testes Luau e a geometria: acusa nó com área zero
glacier test --aot           # os mesmos testes sobre as telas compiladas, como no release
glacier tree views/x.gv      # o que a tela oferece, em texto: papel, nome, ação, o que sumiu
glacier preview views/x.gv   # um PNG da tela ou do componente (`glacier docs previa`)
```

Só diga que uma tela está pronta depois de `make telas`, dos testes e de abrir o app (`make run`).

## O modelo: MVVM, sem `ctx`

**O `ctx` global não se usa**, nem para ler nem para gravar. Cada dado tem um dono:

| o dado é… | mora em |
|---|---|
| de um pedaço da tela | `state` do `viewmodel` daquele `component` |
| lido por mais de uma parte do app | um `app_store`, em `views/scripts/stores.luau` |
| calculado de outros | `computed` do ViewModel |
| uma leitura do servidor | `queries` do ViewModel: `match @x.status`, `x.reload()` |
| regra ou acesso a dados, sem tela | um módulo em `views/scripts/models/` |

- **View** (`.gv`): lê `@campo` e chama comandos. **ViewModel**: `state`, `store`, `computed`,
  `queries`, `validate`, `commands` e `init`. **Model**: não conhece `vm` nem tela.
- Um `app_store` se lê direto (`Stores.sessao.usuario`) e só se grava por
  `.set("usuario", u)`, `.set({ … })` ou `.reset()`. `store = Stores.sessao` no ViewModel dá
  `@usuario` à tela. Uma lista se troca inteira: copie, mude a cópia e `.set`.
- Função global no script da tela só para o que o MOTOR chama pelo nome: `init`, `on_back`,
  `on_broadcast`, `on_focus`… O que um botão faz é um comando.
- `component(scope = parent)` é um pedaço sem estado que chama os comandos de quem o usa.
- Vídeo na janela é o `video` (feature `video` do glacier-ui; `glacier docs video`): o estado chega
  por `::state = @tocando`, e o valor inicial é `tocando = video.state("nome")`. O player pronto é o `videoplayer`; um player
  seu se monta com `seekbar`, `idlearea`, `flash`, `filedrop` e os ícones `glacier:play`. O estilo da legenda é um
  registro do app, que o `subtitlestyle` edita.
- `views/` é lido em tempo de execução no debug: `.gv` e `.gss` recarregam sozinhos; `.luau` pede
  reinício. No release as telas são compiladas (`build.rs`): daí o `glacier test --aot`.

## Como se escreve

- Tags e atributos do motor em `minusculas`/`snake_case`; componente seu em `CamelCase`, com
  `link(rel = import, …)` no arquivo que o usa.
- `text("Olá, {nome}")`, e não `text(content = …)`.
- Estilo no `.gss`, com classe de nome de papel. Inline só valor vindo de dado, medida própria
  do widget (`size` de um `colorwheel`) e estrutura/ação.
- `::value = @x` liga nos dois sentidos; `:attr = expr` é expressão de uma via.
- Ação é sempre chamada: `on_click = salvar()`.
- Botão só com ícone ou símbolo leva `aria_label = "Fechar"`; campo de texto, `placeholder`,
  `aria_label` ou um `field(label = …)` em volta.
- **Telas tipadas.** `props { itens: {Item} }`, com `type Item from "scripts/models/itens.luau"`
  (o `export type` do módulo); no comando, `function(vm: ComponentsListaVm)`, o tipo que o
  `make tipos` gera do `state`. O `check` passa a acusar `@item.nmoe`, prop de outro tipo e
  `match` que esquece um caso.
- Um componente que muda conforme o espaço que tem, e não conforme a janela, usa
  `container: true` no pai e `@container (max-width: …) { … }` no `.gss`. O pai precisa
  de `width: fill` ou de um número.
- Condição é expressão: `if @n > 0 && !@ocupado`, `@lista is empty`.
- Indentação de dois espaços.

## Armadilhas que falham em silêncio

- `fill` dentro de um ancestral `shrink` declarado colapsa; `height = fill` dentro de
  `scrollable` some.
- `padding` com três números vira zero; `align_x = left` não existe (`start`, `center`, `end`).
- Uma classe de biblioteca (`@ui-kit/…`) não existe no app: ajuste-a pelos `--tokens` do `:root`.
- Atributo de estilo inline vence a classe: a mudança no `.gss` parece não fazer nada.
- Uma chave que ninguém escreve renderiza vazio. JSON inválido num widget de coleção também.
- Texto só é falso quando vazio: `vm.x = "false"` **liga** o `if`. Grave o booleano.
- `table.insert` numa lista de `app_store` ou de `state` muda a tabela e a tela não fica sabendo.
- Componente com nome de tag do motor nunca é alcançado.
- `background` numa caixa que enche a janela custa caro e não muda nada: a cor vem do
  `theme.json`.

## Convenções deste projeto

- Templates são `.gv`; folhas, `.gss`. Scripts são Luau `--!strict`, em `views/scripts/`.
- Os tipos do que o motor injeta estão em `views/scripts/glacier.d.luau`. Não acrescente nomes
  a `globals` no `.luaurc`: eles viram `any` e perdem o type-check.
- O `ctx.d.luau` é gerado (`make tipos`): rode depois de mexer num `state` ou num store.
- `.glacier/libs/` é cópia de terceiros: não edite; `glacier add` a troca inteira. Commite a pasta
  e o `glacier.lock`.
- Comando novo pede teste novo em `tests/`: `new()` abre a tela, `tela:click("salvar")`,
  `tela:has("erro")`, `tela:store("sessao"):get("usuario")`, `tela:vm("Lista"):call(…)`.

<!-- Regras do seu app vão daqui para baixo. -->
