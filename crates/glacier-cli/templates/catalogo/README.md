# {{titulo}}

Um **catálogo navegável de widgets** do [glacier-ui](https://crates.io/crates/glacier-ui):
uma barra lateral de categorias, cada uma abrindo uma tela com dezenas de
widgets do motor — cada um com um exemplo mínimo e vivo, feito para ser copiado
para o seu `.gv`.

```
cargo run
```

## O mapa

```
src/main.rs                      a casca: sobe o runner, registra views/app.gv
views/
├── app.gv                       a JANELA: tema, folha e o componente raiz
├── janela.gv                    drawer de categorias + roteador (uma linha por rota)
├── components/nav_item.gv       o item da gaveta lateral
├── categorias/                  UMA tela por seção da tabela de widgets
│   ├── botoes.gv                button, toolbutton, radio, checkbox, toggle, buttonbox, …
│   ├── texto.gv                 textinput, textarea, maskedinput, comboedit, autocomplete, form, …
│   ├── numericos.gv             spinbox, slider, rangeslider, dial, gauge, lcdnumber, rating, …
│   ├── selecao.gv               select, listview, tableview, treeview, pagination, fontselect, …
│   ├── data_hora.gv             calendar, monthyearpicker, daterangepicker, dateedit, timeedit, …
│   ├── displays.gv              badge, card, avatar, chip, frame, skeleton, qrcode, canvas (+ path/polygon), …
│   ├── containers.gv            groupbox, grid, flow, space, splitter, accordion, toolbox, reveal, mdiarea, dock
│   ├── navegacao.gv             tabbar, tabs, stackview, wizard, wizardnav, swipeview, drawer
│   ├── barras.gv                menubar, contextmenu, toolbar, statusbar, sizegrip
│   ├── overlays.gv              tooltip=, whats_this=, popover, popup, stack, notificationdot, splashscreen, rubberband, …
│   ├── graficos.gv              linechart (+ série múltipla), barchart, piechart/donut, sparkline
│   └── dialogos.gv              dialog declarativo + confirm{}/prompt{}/pick_color{}/toast()
├── scripts/
│   ├── app.luau                 vazio: a VM em que os ViewModels rodam
│   └── avisos.luau              os toasts que os demos mostram
└── styles/
    ├── theme.json               as cores base do tema
    └── app.gss                  a paleta :root + as classes de papel dos demos
```

## Como funciona

- **Um registro só.** `src/main.rs` registra `views/app.gv`; cada `categorias/*.gv`
  entra por `link(rel = import)` e é carregado em cascata.
- **Sem escada de `if`.** O ViewModel da `Janela` guarda a categoria atual em
  `view`, e o roteador é uma linha por tela: `Botoes(if = @view == "botoes")`.
- **A barra lateral é um `drawer`.** Ele empurra o conteúdo (não cobre); o
  botão `☰` chama `alternar_menu()`.
- **Cada categoria tem o seu `viewmodel { … }`.** O `state` dela tem um valor
  plausível para cada demo; um campo que faltasse deixaria o widget vazio.
- **`::value = @campo` liga nos dois sentidos.** O widget lê e grava o campo do
  `state` — é por isso que a maioria dos demos não tem comando.

## Para o seu projeto

Copie o bloco `column("…", class = demo)` do widget que você quer,
troque os nomes (`sb_qtd` → `quantidade`) e ponha esses campos no `state` do seu
ViewModel. Apague o resto do catálogo.

A referência completa de cada tag — atributos, defaults, formato do JSON que ela
lê — está em `glacier docs <widget>`.

## Hot-reload

Com o app aberto, salve qualquer `.gv`, `.gss` ou `.luau`: o motor relê e
redesenha. Só `src/main.rs` exige recompilar.
