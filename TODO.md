# TODO

Os pontos em aberto moram nos planos; aqui fica só a referência.

- **[`docs/PLANO_LAYOUT_RESPONSIVO.md`](docs/PLANO_LAYOUT_RESPONSIVO.md)**: a
  tela se reorganiza por tamanho. `direction` e `columns` no `.gss`,
  `@breakpoints` com nome, e `if @media.between(…)` / `@media.is("mobile")` no
  `.gv` para quando a estrutura muda. Entregue na 0.187, ferramentas e docs
  fechadas na 0.187.1.
- **[`docs/PLANO_PENDENCIAS.md`](docs/PLANO_PENDENCIAS.md)**: o que sobrou das
  Frentes 1–11 — plataforma Android no `.gss` e `safearea` nativo,
  `imports`/`style` locais por padrão, estado de instância alcançável por
  handler global, conferências em janela e higiene do rustploy-gui. Os itens
  1–4 foram entregues; resta o 5 (conferência em janela, que depende do dono)
  e a decisão do 6 sobre levar o aviso de handler à carga.
- **[`docs/PLANO_EXTENSIBILIDADE.md`](docs/PLANO_EXTENSIBILIDADE.md)**: uma
  biblioteca de UI entregue como **só markup** (`.gv`, `.gss`, `.luau`,
  locales), com o GitHub como registry e a cópia vendorizada no repositório do
  app. Sem `impl Component` de terceiro e sem ABI. A F1 (folha escopada por
  `link`), a F2 (`@lib/…` no motor), a F3 (traduções da biblioteca), a F5
  (`check` e `--tipos` nas bibliotecas) e o `glacier add` com o sync no build estão
  feitos; a F7 (folha
  comum da biblioteca) também. Falta fechar a F6: publicar a `rustploy-ui` e o
  motor, e a GUI consumir os dois. Falta da F4: `deps outdated/update/remove`.

- **[`docs/PLANO_TELA_TIPADA_E_AOT.md`](docs/PLANO_TELA_TIPADA_E_AOT.md)**: tipos em
  `props`/`state` com `type` nomeado, ferramentas para agentes (`check --json`,
  `glacier tree`, prévia em matriz), consulta assíncrona no ViewModel e markup
  compilado no release, com o interpretador e o hot-reload no debug. Proposta;
  nada implementado.

- **[`docs/PLANO_PLAYER_VIDEO.md`](docs/PLANO_PLAYER_VIDEO.md)**: vídeo dentro da
  janela. A primitiva `video`, o `videoplayer` pronto e o motor de mídia num crate
  próprio (`glacier-media`), sobre a libmpv carregada em execução. F0 a F4 entregues
  na 0.201; faltam F5 a F10 (a seguinte é a F7, empacotar).

As **Frentes 1–11** citadas no código e nas docs ("Frente 4 do `TODO.md`") são as do
plano concluído, arquivado com a história inteira em
[`docs/arquivados/PLANO_FRENTES_LINGUAGEM.md`](docs/arquivados/PLANO_FRENTES_LINGUAGEM.md).
