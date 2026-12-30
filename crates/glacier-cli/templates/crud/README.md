# {{titulo}}

Uma **lista editável (model/view)** com [glacier-ui](https://crates.io/crates/glacier-ui):
uma `tableview` ligada a uma consulta do ViewModel, com Novo / Editar / Excluir via
`prompt{}` e `confirm{}` da camada Luau. Os dados vivem em memória.

```
cargo run
```

## O mapa (MVVM)

```
src/main.rs                         a casca
views/
├── app.gv                          a janela: só importa o componente
├── components/servicos.gv          a View: tableview e botões
├── components/servicos.vm.luau     o ViewModel: busca, seleção, ordem, diálogos e comandos
├── scripts/models/servicos.luau    o Model: a lista de verdade e as regras (sem tela)
└── styles/{theme.json, app.gss}
```

## Como funciona

- **O Model não conhece a tela.** `listar(busca)`, `criar`, `atualizar`, `remover`.
- **O ViewModel** lê a lista numa `queries` que depende da busca: a tela ganha
  `@servicos.status` e `@servicos.data`, e cada mudança a refaz com `vm:reload("servicos")`.
- **`::value = @selecionado`** recebe o `id` da linha; `editar`/`excluir` acham o item por ele.
- **Os modais suspendem.** `prompt{}` e `confirm{}` param o comando e voltam com a resposta,
  sem travar a janela.

## Persistir

Hoje a lista é recriada a cada `cargo run`. Grave no `storage` ou troque o Model por uma API
ou um banco: só `models/servicos.luau` muda.
