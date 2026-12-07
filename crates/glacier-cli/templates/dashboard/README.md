# {{titulo}}

Um **painel de dados** com [glacier-ui](https://crates.io/crates/glacier-ui):
KPIs e gráficos numa tela só, alimentados por um `every(1000, …)` no ViewModel.

```
cargo run
```

## O mapa (MVVM)

```
src/main.rs                        a casca
views/
├── app.gv                         a janela: só importa o componente
├── components/painel.gv           a View: KPIs (card) + linechart/barchart/donut/gauge/sparkline
├── components/painel.vm.luau      o ViewModel: o que a tela mostra e o every(1000)
├── scripts/models/metricas.luau   o Model: as janelas rolantes de cada série
└── styles/{theme.json, app.gss}
```

## A ideia

O Model guarda as séries; o ViewModel as publica no `state` a cada tique (`every` dentro do
`init`, chamando o comando `tique`). Os widgets só leem `@chave` — nenhum sabe que há um relógio.

## Trocar a fonte dos dados

`Metricas.amostrar()` hoje sorteia números. Troque por um `fetch(...)` (que suspende sem travar
a UI) ou por leituras de `/proc`.

## Hot-reload

Salve `app.gv`, `app.gss` ou `painel.vm.luau` com a janela aberta: aplica na hora.
