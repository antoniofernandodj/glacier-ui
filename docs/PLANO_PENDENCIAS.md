# Plano — o que ficou em aberto no `TODO.md` (2026-12-17)

**Estado:** itens 1–4 implementados no motor (2026-12-17), com o gate de
publicação do item 3 rodado e registrado (2026-12-18, ver §3). Do item 6, a
dívida dos 65 achados do `--strict` está liquidada (ver §6); resta a
decisão da Frente 6 sobre levar o aviso de handler à carga. O item 5 — as três
conferências em janela — depende do dono e ninguém mais.
**Origem:** os pontos em aberto do `TODO.md` das Frentes 1–11 (tipos, estado, escopo,
componentes, handlers, sinais, formatação, cor e botão ocupado). A história inteira
dessa entrega, com o que foi feito e por quê, está arquivada em
[`docs/arquivados/PLANO_FRENTES_LINGUAGEM.md`](arquivados/PLANO_FRENTES_LINGUAGEM.md).

Conferido no código em 2026-12-17 (0.186.0): os itens abaixo continuam abertos.

## 1. Android: a plataforma no `.gss` e no `.gv` (pedido do dono em 2026-12-09)

**Origem:** o UnaPsi num celular real. O app é desenhado **por trás** das barras do
sistema (status em cima; os três botões ou a linha de gesto embaixo), e o app teve
de escrever à mão um `SafeArea` com padding fixo.

**Hoje:** `eval::current_platform()` (`src/eval.rs:2093`) devolve só `"web"` (wasm32)
ou `"desktop"`. O Android cai em `"desktop"`, então `platform = desktop` mostra o
cromo de desktop (barra de título própria, alças de redimensionar) num celular. O
atributo `platform =` (`src/parser.rs:5364`) é por elemento e não alcança o estilo.

**Feito:**

- [x] `current_platform()` devolve `"android"` com `target_os = "android"`; o atributo
      `platform =` aceita `desktop`, `web` e `android`.
- [x] Decisão: não há apelido `mobile` por enquanto. `desktop` deixa de valer no
      Android; registrado no CHANGELOG.
- [x] O `.gss` condiciona por plataforma sem duplicar arquivo:
      `@media (platform: android) { … }`. É a mesma porta que o
      [`PLANO_LAYOUT_RESPONSIVO.md`](PLANO_LAYOUT_RESPONSIVO.md) abre para
      `@media (breakpoint: …)`; implementar as duas features juntas no parser do
      `@media` (`src/stylesheet.rs`, `MediaCondition`).
- [x] No template, `@media.platform` (o mesmo namespace do plano responsivo) e, no
      Luau, `media.platform`.
- [x] `glacier check` avisa breakpoint desconhecido e leitura de tamanho sem
      limiar; o valor de `platform` é validado no parser/estilo. Um aviso
      específico de `platform` desconhecido ainda pode ser refinado.
- [x] Atualizar o `AGENTS.md` dos presets (a linha `platform = desktop`) e o preset
      `android`.

## 2. Componente nativo de área segura (`safearea`)

**Hoje:** o preset `android` traz `views/components/safe-area.gv`
(`crates/glacier-cli/templates/android/`) com padding fixo (40/56 dp), que erra em
aparelho com notch, com gesto em vez de botões, na rotação e com o teclado aberto.

**Feito:**

- [x] **Ler os insets reais** no Android: `AndroidApp::content_rect()` e/ou
      `WindowInsets` via JNI (status, navegação, recorte/notch, teclado), atualizados
      na rotação e quando o teclado abre. No desktop e na web, inset zero.
- [x] Expor como tag `safearea { … }`, com props `top`/`bottom`/`left`/`right` para
      escolher os lados, e como variáveis `--safe-top`/`--safe-bottom`/`--safe-left`/
      `--safe-right` no `.gss`.
- [x] Inofensivo fora do Android: com inset zero, `safearea` é um container neutro (o
      `glacier test --layout` não pode ver diferença).
- [x] O preset `android` e o `AGENTS.md` passam a usar a tag; o
      `components/safe-area.gv` sai do preset.
- [x] Testes: inset zero fora do Android; um `Insets` falso injetado para o
      `glacier test` exercitar uma tela com área segura (árvore avaliada: o padding do
      nó é o inset injetado).

Os itens 1 e 2 se completam: com a plataforma no `.gss`, a área segura só pesa no
Android; sem ela, o `safearea` ainda precisa ser inofensivo no desktop.

## 3. Os padrões de escopo que não viraram (Frente 11)

**Feito:** a decisão virou padrão.

- [x] **`app(imports = local)` é o padrão.** `imports = global` é o opt-out
      depreciado, e o `glacier fmt --migrate` acrescenta os imports por arquivo.
- [x] **`style` é local ao arquivo por padrão.** O `check` mede quais classes de um
      `style` são usadas fora do arquivo; o `fmt --migrate` marca esses como
      `style(global = true)`. `scoped = true` fica aceito com aviso de redundância.
- [x] Antes de publicar: rodar os dois no rustploy-gui (cópia de trabalho) e nos
      presets, e registrar o que quebrou. **Feito em 2026-12-17/18**, com o app na
      0.187 via `[patch]` temporário (revertido; nada disso foi commite no
      rustploy-gui):

      | Cheque | Resultado na 0.187 |
      |---|---|
      | `cargo check --all-targets` | ok (só o aviso pré-existente de `chrono`) |
      | `glacier check` | **0 achados** |
      | `glacier check --strict` | **0 achados** — os "65 pré-existentes" do item 6 já foram liquidados |
      | `glacier check --tipos-check` | `ctx.d.luau` **em dia** |
      | `glacier test` (Luau) | 519 ✓ / **128 ✗** → corrigido no motor; **647 ✓ / 0 ✗** |
      | `cargo test --no-fail-fast` | 1 ✗ (`only_the_active_screen_is_evaluated`) |
      | `tools/check-gui.sh` | ok |
      | `tests/presets_cli.rs` | ok |

      As 128 eram **bug do motor**, não do app: o runner endereçava a instância
      pelo nome curto e a chave passou a ser `Nome@arquivo`. Corrigido em
      `luau::testing::instancia_montada` (CHANGELOG da 0.187).

      A falha restante é **dívida do app**, e é a quebra funcionando: o teste
      asserta `is_registered("Login")` e `is_registered("Desktop")`, mas quem os
      importa é `views/main_window/body/body.component.gv` — não o `app.gv`, como
      diz o comentário dele. Sob import global eles vazavam para o registro do app;
      sob import local ficam chaveados no arquivo. Passa na 0.186, falha na 0.187.
      Ficar antes de subir o app: o que se quer provar é que a avaliação é escopada,
      e a asserção que faz isso é a do `NotEvaluated` — o laço de `is_registered` é
      um proxy que media justamente o vazamento.

## 4. Estado de instância alcançável por handler global (Frente 9, reescopado)

**Hoje:** um `state { … }` é da instância (`__estado.<inst>.<k>`). Um handler
global não tem como escrever nele. No rustploy-gui isso trava a conversão dos
componentes extraídos (`views/service/*`, `views/home/*`, `views/shell/*`) para
`props`/`state`: o único estado de interface com prefixo
(`env_text_open` / `project_env_text_open` / `job_env_text_open`) é fechado por
"aplicar"/"carregar", e o `stream.luau` pula a atualização com ele aberto, tudo de
fora do componente.

**Feito (Opção B):**

- [ ] Opção A: o componente **expõe** uma ação (`prop(type = action)` ao contrário: o
      pai recebe um método da instância, `@painel.fechar()`).
- [x] Opção B: o componente **escuta** um evento do app (`on_app_event = fechar()`),
      e o handler global emite (`app.emit("env_aplicado")`).
- [ ] Opção C: reescrever os três painéis de env do rustploy num componente só, que
      seja dono do próprio estado; dispensa o motor.
- [ ] Depois da escolha: converter os componentes do rustploy onde o ganho for real
      (os outros 50 leem dado de domínio que os handlers gravam, e `props` só
      renomearia).

## 5. Conferências em janela que ninguém fez

Testes de árvore passaram; o desenho não foi visto. Só o dono confere (pedir
captura):

- [ ] **Cor do CSS (Frente 8):** os exemplos com `button`, `select`, `comboedit` e
      `menu` depois do `--migrate-color`, e as mesmas telas no rustploy-gui.
- [ ] **`:active` em ancestral:** um cartão clicável que recolore os filhos ao
      apertar; e o caso do `button` de dentro capturando o aperto.
- [ ] **Botão ocupado (Frente 4):** `cargo run --example linguagem_frentes`,
      com submit, duplo clique e `busy_release = toast`.

## 6. Higiene

- [x] rustploy-gui: os **65 achados pré-existentes** do `glacier check --strict`
      (classes órfãs, handlers chamados só do Luau). **Liquidado sem trabalho:** a
      tabela do §3 mede **0 achados** no `--strict` contra a 0.187. A linha estava
      desatualizada desde a conferência de 2026-12-17/18. O que sobra de dívida do app
      ali é outra: o teste `only_the_active_screen_is_evaluated`, que asserta
      `is_registered` como proxy do vazamento que a mudança de escopo veio fechar.
- [ ] Frente 6: o aviso de "handler definido e nunca chamado" só roda no `glacier
      check`, não na carga em desenvolvimento. Confirmar se ainda é assim e decidir se
      vale levar para a carga (custo: varrer os `.gv` a cada hot-reload).

## Ordem sugerida

1 e 2 juntos (Android, com a feature `platform` do `@media` saindo junto da
`breakpoint` do plano responsivo) → 5 (barato, só olhar) → 6.
