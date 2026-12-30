## A CLI `glacier`

`glacier --help` lista todas as opções. Aqui está o que cada comando confere ou gera, e quando usar.

| comando | para quê |
|---|---|
| `glacier new [nome]` | um projeto novo (`-p <preset>`; `glacier presets` os descreve) |
| `glacier serve desktop` / `glacier serve wasm` | roda o app, na janela ou no navegador |
| `glacier check` | confere os `.gv`, os `.gss` e o Luau das telas |
| `glacier fmt` | reindenta; com `--migrate`, reescreve formas antigas |
| `glacier test` | os testes Luau: `glacier docs testes` |
| `glacier preview`, `glacier tree` | uma tela em PNG ou em texto: `glacier docs previa` |
| `glacier add`, `glacier deps` | bibliotecas de UI: `glacier docs bibliotecas` |
| `glacier docs` | esta referência |
| `glacier install-extensions` | o realce de `.gv` e `.gss` no VS Code e derivados |

`check`, `fmt`, `test`, `preview` e `tree` rodam **o seu app** (`cargo run`) com a tarefa numa variável de
ambiente, então usam a versão do motor do projeto, não a da CLI.

### O ciclo, a cada mudança

```sh
glacier fmt
glacier check --strict --sem-ctx
glacier test --layout
glacier test --aot          # antes de publicar: as telas compiladas, como no release
```

### `glacier check`

Um achado por linha, `arquivo:linha: mensagem`. Sem opção, só informa.

| opção | o que faz |
|---|---|
| `--strict` | qualquer achado reprova, menos os que começam com `dica:` |
| `--sem-ctx` | acusa todo uso do `ctx` global: no Luau das telas, e a chave do `.gv` sem dono (nem prop, nem `state`, nem campo de ViewModel ou store, nem variável de `each`). Um `component(scope = parent)` é isento, porque os nomes dele são do pai. É a opção de um app em MVVM com `app_store` |
| `--tipos` | escreve `views/scripts/ctx.d.luau`: o tipo de cada prop e `state`, e um `<Caminho>Vm` por ViewModel |
| `--tipos-check` | só confere: falha se o arquivo está desatualizado. É a forma para o CI |
| `--vm-inline <pasta>` | extrai cada `viewmodel { … }` para `<pasta>/<caminho>.vm.luau`, com as mesmas linhas, para o `luau-lsp` |
| `--json` | os achados num array, sozinho no `stdout` |

```json
[{ "arquivo": "views/app.gv", "linha": 12, "codigo": "forma-depreciada", "gravidade": "aviso",
   "msg": "…", "correcao": { "inicio": 310, "fim": 316, "texto": "salvar()" } }]
```

`codigo` é o nome estável da regra e `gravidade` é `erro`, `aviso` ou `dica`. A `correcao` só aparece quando a troca é
mecânica: troque os **bytes** `inicio..fim` por `texto`, do fim para o começo quando houver várias.

O que ele acusa:

| `codigo` | quando |
|---|---|
| `sintaxe`, `forma-depreciada`, `acao-nua` | o `.gv` não parseia, ou usa uma forma antiga (o `fmt --migrate` reescreve) |
| `classe-indefinida`, `classe-orfa` | a classe que nenhum `.gss` define, ou que nenhum `.gv` usa |
| `estilo-invalido`, `media` | propriedade ou consulta que o motor não conhece |
| `fundo-do-tema` | uma caixa pinta a cor que o tema já pintou |
| `cor-legada` | `text_color` ou `gss_color = legacy`: a semântica antiga da cor do botão |
| `handler`, `nome-solto` | a ação sem comando nem função; um nome sem `@` numa expressão |
| `import-ausente`, `lazy-import` | um componente usado sem o `link(rel = import)`, ou um arquivo que não existe |
| `biblioteca` | uma biblioteca lê ou grava o que é do app |
| `nome-sombreado` | uma prop, um `state` ou a variável de um `each` esconde outra chave de mesmo nome |
| `texto-verdadeiro`, `tipo-em-conflito` | o script grava o texto `"false"` onde o markup testa a verdade, ou grava a mesma chave com dois tipos |
| `botao-sem-nome`, `campo-sem-nome`, `imagem-sem-nome` | o leitor de tela não tem o que dizer: `label`, `aria_label` ou `alt` |
| `container-sem-largura`, `flow-sem-item-width` | o layout que não quebra como se espera |
| `lista-sem-virtualize` | dica: a lista cheia num `scrollable` |
| `ctx-global` | só com `--sem-ctx` |
| `campo-inexistente`, `each-sem-lista`, `tipo-incompativel` | o que o tipo da prop ou do estado não tem |
| `comparacao-impossivel`, `match-incompleto` | um valor que a união não tem, ou um caso esquecido sem `else` |
| `argumento-incompativel` | o argumento da ação contra a anotação do comando ou do handler |
| `nome-repetido` | o mesmo nome em `props` e em `state` |
| `tipo-desconhecido`, `tipo-importado`, `tipo-repetido`, `tipo-fora-do-subconjunto` | o tipo que não existe, que o módulo não exporta, que está nos dois lados, ou que virou `any` |

### `glacier fmt`

Reindenta os `.gv` de `views/`. `--check` só lista os que mudariam (para o CI). `--migrate` reescreve as formas antigas,
também nos blocos `gv` de um `.md`. `--migrate-color` troca, nos botões, `color` por `background` (a cor do CSS).

### `glacier serve`

- `wasm`: `--port <n>` (8080), `--dev` (sem otimizar), `-w`/`--watch` (recompila e recarrega; `--no-watch` desliga o do
  `glacier.jsonc`).
- `desktop`: `--release`, e `-- <args>` para o app.
- Nos dois: `-F <features>` e `-c <configuração do glacier.jsonc>`.

### `glacier new`

`-p <preset>`, `--git`/`--no-git`, `--build`/`--no-build`, `--extensions`/`--no-extensions` e `-y` (aceita os padrões, sem
perguntar). Os presets começam em MVVM com telas tipadas, sem `ctx`; `rust` e `wasm32` têm a lógica em Rust.

### No release

As telas são compiladas: o `build.rs` chama `glacier_build::compile_views(&["views"])` e o `main.rs`,
`.compiled_views(glacier_ui::compiled_views!())`. Textos, expressões e condições viram Rust; no debug continuam
interpretadas, que é o que dá o hot-reload. O resultado é o mesmo, e `glacier test --aot` o confere. Ver `glacier docs rust`.

### Variáveis de ambiente do app

| variável | efeito |
|---|---|
| `GLACIER_PERF=1` | um relatório por segundo do que custa num quadro (`glacier docs desempenho`) |
| `GLACIER_PRIMEIRA_TELA=1` | quantos milissegundos até a primeira tela, por fase |
| `GLACIER_AOT=0`/`1` | força as telas interpretadas ou compiladas; vale ao compilar o app e ao rodar |
| `GLACIER_FORMAS_ANTIGAS=aviso` | carrega um app que ainda não foi migrado para a sintaxe atual |
