# {{titulo}}

Interface declarativa com [glacier-ui](https://crates.io/crates/glacier-ui): o
layout mora em blocos (`.gv`), o estilo num `.gss` CSS-like e o comportamento num
ViewModel em Luau, interpretado em runtime.

```
cargo run
```

## O mapa

| Arquivo | O que é |
|---|---|
| `src/main.rs` | a casca: sobe o runner |
| `views/app.gv` | a tela: só a janela e o componente |
| `views/components/contador.gv` | a View e o ViewModel (`viewmodel { … }`) do contador |
| `views/styles/app.gss` | a paleta (`:root`) e as classes |
| `views/scripts/glacier.d.luau` | tipos dos globais do motor, só para o luau-lsp |
| `.luaurc` | põe o type-checker em modo estrito |
| `.vscode/settings.json` | apresenta os `.d.luau` ao luau-lsp do VS Code |

## Como as peças se ligam (MVVM)

- **View** — o markup do componente. Lê `@contador` e chama `somar()`.
- **ViewModel** — o `viewmodel { return { state, commands } }` no nível do `component`: o
  estado e os comandos de cada instância. É Luau comum, entre chaves.
- **Model** — quando houver dados ou regras que não são da tela, um módulo em
  `views/scripts/models/` que o ViewModel usa por `require`. Um contador não precisa.
- **Store** — quando mais de uma parte do app ler o mesmo dado, um `app_store` em
  `views/scripts/stores.luau` (`glacier docs app_store`). O `ctx` global não se usa.

O `viewmodel` é de um `component`; a `screen` é a janela. Um ViewModel grande vai para um
arquivo ao lado, ligado por `viewmodel(src = "x.vm.luau")`.

`tests/contador.test.luau` testa o ViewModel sem tela (`viewmodel_test`) e a tela montada
(`new():vm("Contador")`): rode `glacier test`.

## Estilo

No `.gss`, precedência do mais fraco ao mais forte: **tag < classe < id <
atributo inline** no nó; num `class="a b"`, `b` sobrepõe `a`.

Os seletores se combinam como no CSS: `row.servico > text.nome` (composto e
filho direto), `.lista text` (descendente), `*`. Um composto fica logo acima do
seu tier na escada (`row.x` vence `.x`), e `+`, `~` e `[attr]` são erro de
parse. `glacier docs sintaxe` tem a gramática inteira.

Os tokens em `:root` são a fonte única da paleta, e `var()` atravessa
stylesheets — os mesmos nomes valem dentro de um `style` no template.

Num `button`, `background` é o **fundo** e `color` é o texto, como no resto. Cada bloco de
pseudo-estado (`:hover`, `:active`, `:focus`, `:disabled`) sobrescreve só o
campo que declara, por cima da regra base.

## Hot-reload

Com o app aberto, salve o `.gv` ou o `.gss`: o motor relê o arquivo e redesenha.
Só o `src/main.rs` exige recompilar — e ele quase não muda.

## Próximo passo

`glacier presets` lista presets maiores (navegação entre telas, componentes com
props, multi-janela, bandeja). `glacier add dono/repo` traz componentes prontos de uma
biblioteca do GitHub (`glacier docs bibliotecas`). A referência completa da linguagem está no
[README do glacier-ui](https://github.com/antoniofernandodj/glacier-ui).
