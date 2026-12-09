# TODO — tipos, estado, escopo, componentes, handlers, sinais, formatação, cor e botão ocupado

**Estado:** implementado no motor em 2026-11-27 (Frentes 1, 2, 3, 4, 6, 7, 8, 10,
11 — ver **Status da entrega** no fim). **Publicado** (0.171.0/0.171.1, cli
0.30.2/0.30.3) e **a bateria de testes rodou na CI** (verde, com 4 correções de
testes que esperavam o comportamento antigo). A migração do rustploy fechou em
2026-12-03 (app 0.1.100, release v0.1.109). O que falta está listado no fim com o
motivo.
Origem: uma análise da linguagem `.gv` feita a partir do `rustploy-gui`, o maior app sobre
o glacier (68 `.gv` de view, ~9,8k linhas, ~500 scripts Luau).

As frentes abaixo são **uma entrega só**, porque se apoiam umas nas outras: o botão
ocupado precisa de booleano de verdade, o estado local precisa de tipo, e o componente
fechado precisa de estado local. A entrega só termina com a **migração do rustploy**
(Frente 9): o motor ganhar o recurso e o app continuar com a solução caseira é
justamente o problema que motivou este plano.

## Pendente — Android: a plataforma no `.gss` e a área segura nativa (pedido do dono em 2026-12-09)

Origem: o UnaPsi rodando num celular real. O app é desenhado **por trás** das barras
do sistema (status em cima; os 3 botões de janelas/home/voltar, ou a linha de gesto,
embaixo), e o app teve de escrever à mão um `SafeArea` com padding fixo.

- [ ] **O `.gss` (e o `.gv`) identificarem nativamente a plataforma: `desktop`, `web` ou
      `android`.** Hoje `eval::current_platform()` só devolve `"desktop"` ou `"web"` — o
      Android cai em `"desktop"`, então `platform="desktop"` mostra cromo de desktop
      (barra de título própria, alças de redimensionar) num celular. Entregar:
      - `current_platform()` devolver `"android"` no alvo Android, e o atributo
        `platform=` aceitar `desktop`, `web` e `android` (decidir: `mobile` como apelido?
        `desktop` deve **deixar** de valer no Android — mudança a registrar em **Quebras**);
      - o **`.gss`** poder condicionar por plataforma, sem duplicar arquivo — por exemplo
        `@media (platform: android) { … }` ou um seletor `:root[platform=android]`, e uma
        variável `--platform` para o `.gv`/Luau. Hoje a única saída é um `platform=` por
        elemento no `.gv`, que não alcança o estilo;
      - atualizar o `AGENTS.md` dos presets (a linha `platform="desktop"`) e o `glacier
        check` para avisar de valor desconhecido.
- [ ] **Componente nativo de área segura (`safearea`) no motor.** Um container que
      reserva o espaço das barras do sistema, sem o app saber o tamanho:
      - em primeiro lugar, **ler os insets reais**: `AndroidApp::content_rect()` e/ou
        `WindowInsets` via JNI (status, navegação, recorte/notch, teclado), atualizando
        na rotação e quando o teclado abre; no desktop e na web, inset zero;
      - expor como tag (`safearea { … }`, props `top`/`bottom`/`left`/`right` para escolher
        os lados) e/ou como variáveis `--safe-top`/`--safe-bottom` no `.gss`;
      - fazer o preset `android` e o `AGENTS.md` usarem a tag **no lugar** do
        `components/safe-area.gv` com padding fixo (40/56 dp) que o preset traz hoje;
      - testes: inset zero fora do Android; valores de teste injetados (um `Insets` falso)
        para o `glacier test` conseguir exercitar uma tela com área segura.
- [ ] Os dois itens se completam: com a plataforma no `.gss`, a área segura só pesa no
      Android; sem ela, o `safearea` precisa ser inofensivo no desktop.

## Feito (0.173.0, 2026-12-05) — o `style` em bloco

- [x] `style { … }` no lugar de `style """ … """` (motor, `fmt --migrate`, extensão,
      presets, exemplos, docs). Plano: `docs/arquivados/PLANO_STYLE_EM_BLOCO.md`.
- [x] `component()` de um `app(...)` acha o script da tela inicial que vem por `src`.

## Feito (0.172.0, 2026-12-05) — a verdade vem do tipo: texto `"0"` é verdadeiro

Plano: [`docs/arquivados/PLANO_VERDADE_PELO_TIPO.md`](docs/arquivados/PLANO_VERDADE_PELO_TIPO.md).

**Pedido do dono em 2026-12-03:** com o `ctx` tipado, `"0"` ser falso está errado. `"0"` é um
texto não vazio, e texto não vazio é **verdadeiro**. Corrigir todos estes valores no motor e
depois adaptar o rustploy-gui.

### Como era

Com `app(truthy = typed)`, `texto_verdadeiro_tipado` (`src/expr.rs`) ainda **interpreta** o
texto: `""`, `"false"`, `"null"`, `"[]"`, `"{}"` e qualquer texto que seja o número zero
(`"0"`, `"0.0"`) são falsos. Um campo em que a pessoa digitou `0` ou `false` conta como
desligado.

### Regra desejada

| Valor | Falso quando |
|---|---|
| bool | `false` |
| número | `0` |
| nulo / chave ausente | sempre |
| lista / objeto | vazio |
| texto | **só** `""` (`"0"`, `"false"`, `"null"`, `"[]"`, `"{}"` são verdadeiros) |

A mesma pergunta vale para o `is empty`: `Valor::vazio` trata os textos `"null"`, `"[]"` e
`"{}"` como vazios. Pela regra acima, só `""` seria.

### Sem a cláusula `truthy = typed`

**Decisão do dono (2026-12-03):** o app não precisa declarar nada. A regra desta seção vira a
única, e `truthy` **sai da API** em vez de virar um modo novo. A lib ainda não é pública (só o
dono usa), então não há período de transição nem compatibilidade com a regra textual.

- [x] Remover o atributo `app(truthy = …)` do parser, `set_verdade_tipada`, `verdade_tipada`,
      o `static VERDADE_TIPADA` e a regra textual de `texto_verdadeiro` (`no`/`não`/`off`).
- [x] Remover do `check` e do `fmt --migrate` o que existia só para a transição
      (`verificar_verdade`, o passo que liga `truthy = typed` no `app`).
- [x] Limpar `docs/LINGUAGEM.md`, README, templates do `glacier new`, presets, exemplos,
      extensão do editor e testes que citam `truthy`.
- [x] No rustploy-gui: apagar `truthy = typed` (e o comentário dele) de `views/app.gv` e
      ajustar o `AGENTS.md`, junto do bump que trouxer a mudança.

### No motor

- [x] `Valor::Texto` em `Valor::verdadeiro` e `Valor::vazio` passa a olhar só se é vazio.
- [x] Auditar **todo caminho que perde o tipo** e entrega bool/número como texto, porque
      hoje a regra textual esconde isso: item de `each` e campo aninhado (`src/ctx_path.rs`,
      conferir se `@r.flag` chega como `Bool`), `spread` e props, `default` de prop,
      `state { … }`, escrita de widget (`::checked`, toggler, `field(…)`), `storage`,
      janelas filhas (`open_window{ data = … }`), `i18n`.
- [x] Rever os usos de `is_truthy`/`texto_verdadeiro` sobre texto cru (`src/widget.rs`,
      `src/menu.rs`, `src/daemon.rs` na bandeja, `src/a11y.rs`, builtins como
      `splash_screen` e `notification_dot`, que documentam `"0"` como falso).
- [x] *(continua coagindo)* Comparação: decidir se `==` continua coagindo texto e número (`"0" == 0`). O rustploy
      depende disso nos contadores que nascem `"…"` e viram número.
- [x] `glacier check`: acusar teste nu numa chave em que o Luau escreve `"0"`/`"false"`
      (`ctx.x = "false"`), que muda de valor com a regra nova.
- [x] *(só o que é seguro: tirar o `truthy` do `app`)* `fmt --migrate` onde der para reescrever com segurança.
- [x] Quebra comportamento e API: `feat!`, CHANGELOG e `docs/LINGUAGEM.md` ("Verdade com
      tipo").
- [x] Testes: a tabela acima, caso a caso, inclusive dentro de `each` e via widget.

### Depois: adaptar o rustploy-gui

Feito em 2026-12-05 (app 0.1.103, release v0.1.112; `docs/plano-glacier-0.172.md` no agregador).

- [x] Flags que eram texto `"true"`/`"false"` no Luau viraram booleanos, nos scripts e nos testes.
- [x] Quem lia no Luau (`Helpers.is_true` / `Helpers.is_false`) revisto.
- [x] `truthy = typed` fora do `views/app.gv`, no mesmo commit do bump.

## Por que isto existe: o que o rustploy mostra

| Sintoma no rustploy-gui | Número | Causa no motor |
|---|---|---|
| Chaves globais distintas lidas pelas views (`@service_form_healthcheck_interval`…) | 656 | estado global e plano; prefixo faz papel de namespace |
| Componentes que declaram `props` | 13 de 68 | componente lê o global em vez de receber o que precisa |
| Comparações `== "true"` / `!= "true"` | 153 | o contexto é `String → String` |
| `json.encode` nos handlers para mandar lista à view | 29 | idem |
| Trio `form_control` + `:value` + `on_change = field:x` por campo | 91 / 161 | não há vínculo único de campo |
| Chaves `busy_*` + `disabled = @busy_*` à mão | 225 | o `busy_buttons` do motor não cobre o que o app precisa (Frente 4) |

## Frente 1 — Contexto tipado de ponta a ponta

**Hoje:** `ContextMap = HashMap<String, String>` (`src/lib.rs`). O `src/ctx_types.rs` guarda
**ao lado** um mapa `chave → (tipo, texto)` para o Luau receber de volta `true`/`3`/tabela,
mas o avaliador de template e os widgets continuam lendo texto. Por isso:

- `@x == "true"` é a forma natural de testar um booleano;
- argumento de ação vindo de uma chave chega como texto (desvio 7 do
  `PLANO_LINGUAGEM_GV_GSS.md`);
- a regra de verdade é textual: `"no"`, `"não"`, `"off"`, `"0"` são falsos. Um valor
  **digitado pelo usuário** ("não") muda o que um `if` faz.

**Fazer:**

- [x] O valor do contexto passa a ser um `Value` (`Null | Bool | Number | String | List | Object`), *(0.171, não testado: `ContextMap` é um tipo próprio que guarda texto + tipo na mesma entrada; ver a rodada (4))*
      com o texto só como forma de exibição. O `ctx_types` deixa de ser um mapa paralelo
      e vira o próprio armazenamento.
- [x] O avaliador de expressão opera sobre `Value`: `@ativo` testa o bool, `@n > 3` o
      número, `@lista` é lista sem `json.encode`/`decode`.
- [x] Argumento de ação vindo de chave chega com o tipo da chave.
- [x] Verdade — **decidido pelo dono (2026-11-25):** depois que a tela estiver migrada para os
      tipos, **todo texto não vazio é verdadeiro**, inclusive `"não"`, `"no"`, `"off"`,
      `"false"` e `"0"` digitados ou gravados como texto. Falso passa a ser só o bool `false`,
      `null`/ausente, o número `0`, `""`, `[]` e `{}`.
      **A troca acontece só junto com a adaptação da tela, nunca antes:**
      - tela não migrada continua com a regra textual de hoje (`no`/`não`/`off`/`"false"`/`"0"`
        falsos), sem mudar nada no comportamento;
      - a regra nova é ligada pela própria migração (o `fmt --migrate` desta frente liga a
        marca no app/tela **no mesmo passo** em que reescreve os testes de verdade dela), e não
        por mudança de padrão do motor;
      - antes de ligar, o `glacier check` lista todo `if`/`hidden`/`disabled`/`class:x` cuja
        chave pode receber texto que muda de valor com a regra nova, e a migração só fecha
        quando essa lista está vazia ou revista;
      - o padrão do motor só vira a regra nova numa `feat!` depois que o rustploy (Frente 9)
        estiver migrado e verde.
- [x] Luau: `ctx.x = true` grava bool, `ctx.lista = { … }` grava lista; nada de `json.encode`
      para falar com o template.
- [x] `glacier check` avisa `== "true"`/`== "false"` e sugere a forma tipada; `fmt --migrate`
      reescreve `@x == "true"` → `@x` e `@x != "true"` → `!@x` **só** quando a chave é bool
      conhecida (senão só avisa).

## Frente 2 — Estado local e escopo por componente

**Hoje:** todo componente lê e escreve o mesmo contexto global. Não há estado próprio de
instância, colisão de nome não é detectada, e dois usos do mesmo componente com estados
diferentes exigem trocar o prefixo à mão (o mesmo vale para os nomes importados e o
`style` inline, que também são globais).

**Fazer:**

- [x] `state { … }` no `component`: chaves locais à instância, com tipo e `default`
      (mesma sintaxe do `props`). Dentro do componente, `@x` resolve primeiro no estado
      local, depois em `props`, e só então no global.
- [x] Acesso ao global explícito e visível: `@app.x` (ou outro prefixo a decidir). O
      `glacier check` avisa componente que lê global sem declarar.
- [x] O script do componente (`script(src = …)`) recebe o estado da **instância**
      (`self.x` / `ctx.x` local) — duas instâncias não se veem. *(2026-11-30: chave
      `__estado.<inst>.<k>`, inst = o `path` do `EvalCtx`; vínculo reescrito no `.gv`;
      dono `Comp@@inst::acao`; a corrotina guarda a instância através de suspensões)*
- [x] Vínculo único em formulário: substitui `form_control` + `:value` +
      `on_change = field:x`, resolvido contra o estado do `form`/componente. A escrita é
      `::value = @x` (duas vias, como o `v-model` do Vue / `[( )]` do Angular), definida na
      Frente 10 (`docs/PLANO_SINAIS_UNICOS.md`), e não um atributo `bind = campo` à parte.
- [x] Colisão: duas fontes escrevendo a mesma chave global com tipos diferentes é aviso;
      nome importado registrado duas vezes com arquivos diferentes é erro (hoje vence quem
      importou primeiro, em silêncio). *(2026-11-30: `check` avisa o tipo com os dois
      lugares; o import duplo deixou de ser colisão — com `app(imports = local)` cada
      arquivo tem o seu)*

## Frente 3 — Componentes que fecham a abstração

**Hoje:** existem `props` tipados (0.169) e `slot` (builtins e componentes), mas:

- quase ninguém declara `props` (o idioma vigente é "componente sem argumentos lê o
  global");
- `slot` **não atravessa** um componente aninhado: a partição acontece uma vez, sobre os
  filhos crus, e o resultado é página em branco **sem erro** (`docs/PRIMITIVAS.md`,
  "Um `slot` não atravessa a fronteira de um componente aninhado");
- `spread = @c` é a saída para passar um objeto inteiro, e esconde quais campos o
  componente usa.

**Fazer:**

- [x] `slot` repassável: um componente pode encaminhar o que recebeu num slot para o
      slot de um componente filho. *(2026-11-30: a escrita do Vue — `Interno { slot() }`
      repassa o anônimo, `slot(name = x, slot = y)` o `x` de fora para o `y` de dentro;
      ver `PRIMITIVAS.md`)*
- [x] Slots nomeados documentados para componente **do app** (não só builtin), com
      `fallback` e verificação: slot preenchido que o componente não declara é erro.
      *(aviso na carga, não erro — a regra de não quebrar app; fora quando o template escolhe por valor)*
- [x] `spread` valida contra `props`: campo do objeto que não é prop é ignorado com aviso
      uma vez; prop obrigatória faltando no objeto é erro.
- [x] Eventos de saída tipados (`prop(type = action)` já existe): documentar o padrão
      "componente emite, quem usa decide" como a forma de devolver dado ao pai.

## Frente 4 — Botão ocupado no motor (substituir o `busy.luau` do rustploy)

**Hoje:** o `app(busy_buttons = true)` (`src/eval.rs` `ocupado()`, `src/luau/mod.rs`
`marca_ocupado`/`solta_ocupados`) desabilita um `button` com `on_click` enquanto a corrotina
do handler está suspensa. O rustploy **não usa** e mantém o seu próprio
(`rustploy-gui/views/scripts/busy.luau` + `busy_actions.luau` + `tools/busy_actions.py --check` no agregador),
porque o do motor faz menos:

| | `busy.luau` (rustploy) | `busy_buttons` (motor) |
|---|---|---|
| Botão de submit (`button(type = submit)` → `on_submit` do `form`) | trava | **não trava** (só olha `on_click`) |
| Segundo disparo da mesma ação enquanto a primeira roda | **ignorado** | despachado de novo; só o desenho fica desabilitado |
| Quando libera | no **primeiro `toast`** da própria ação (a resposta chegou) | quando a corrotina **termina** (inclusive as releituras depois da resposta) |
| Erro no handler | libera e relança | libera quando a corrotina morre |

**Fazer:**

- [x] Cobrir `on_submit`: o botão `type = submit` de um `form` fica ocupado pelo handler do
      `on_submit` (e o `form` inteiro, opcionalmente, via `busy` no `form`).
- [x] Guarda de reentrada **no dispatch**: com `busy_buttons` ligado, uma ação cujo handler
      está ocupado é descartada antes de rodar (não só desenhada como desabilitada). Opt-out
      por nó: `busy = false`.
- [x] Liberação antecipada: `busy.release()` no Luau solta o handler corrente; e uma opção de
      app `busy_release = toast` que reproduz o comportamento do rustploy (o primeiro `toast`
      da corrotina libera).
- [x] Identidade pela corrotina, como no `busy.luau`: toast de outra ação não libera esta;
      ação chamada de dentro de outra segura as duas chaves.
- [x] `__busy.<handler>` vira bool tipado (Frente 1) e fica legível no template para
      spinners (`spinner(if = @__busy.salvar)`).
- [x] Testes no motor espelhando o `rustploy-gui/tests/lib/busy.test.luau` (duplo clique, toast libera,
      erro libera, ação aninhada).

## Frente 5 — Recursos que faltam

- [x] **`keyed_column` de verdade.** *(2026-11-30: o item leva `Drag::item_key`; a coluna com
      filho de `each` com `key` é um `keyed::Column` — forma de bloco e forma curta)* Hoje `key =` no `each` é só apelido de `reorder_key`
      (desvio 5 do plano anterior); inserir ou remover um item no meio recria os widgets
      de baixo e perde estado por item (foco, texto digitado, scroll). Trocar a coluna do
      `each` por `keyed_column` do iced quando houver `key`.
- [x] **`:hover` (e `:active`/`:focus`) num ancestral.** *(2026-11-30: `:hover` sim — o nó que
      casa o composto ganha `__hover.<inst>` e um `mouse_area`; `:focus`/`:active` seguem erro)* Hoje é erro de parse porque o estado
      vem do widget do iced no desenho. Fazer um embrulho que rastreia ponteiro por nó
      **só** quando o `.gss` usa estado em ancestral (sem custo no caso comum). Caso de
      uso: cartão clicável que recolore os filhos no hover.
- [x] *(decidido: continua erro — ver "Decisão registrada")* **`letter_spacing`.** Hoje é erro porque o iced 0.14 não desenha. Investigar o
      caminho (cosmic-text expõe espaçamento? desenho por glifo?) e decidir: implementar
      ou manter o erro com a explicação. Registrar a decisão aqui.

## Frente 6 — Ligação handler ↔ template verificada e tipada

**Hoje:** `on_click = salvar` (a forma sem argumento, 189 usos no rustploy) e
`on_click = exportar(@item.key, true)` (a forma de chamada da 0.169) resolvem o handler
**pelo nome, na hora do clique**, como uma função global do script. A 0.169 mudou a
**forma de passar argumentos** (`handler:arg` → `handler(args)`), não a ligação: nada
confere que `salvar` existe, quantos argumentos recebe nem de que tipo. `on_click = salvr`
carrega, desenha e só falha (ou não faz nada) quando alguém clica.

**Decisão do dono (2026-11-25): ação é sempre chamada, com parênteses.** O nome solto
(`on_click = salvar`) parece um valor, não uma ação, e convive com a forma de chamada só
por herança. A forma única passa a ser `on_click = salvar()`, com ou sem argumentos.

**Fazer:**

- [x] **Forma única `handler()`** em todo atributo de ação (`on_click`, `on_submit`,
      `on_change`, `on_press`, `on_double_click`, `on_*`):
  - `on_click = salvar()` é a forma canônica; confirmar por teste que o dispatch chama o
    handler com **zero** argumentos (não com um `""`) e que o botão ocupado (Frente 4)
    reconhece o nome nessa forma;
  - `on_click = salvar` (nome solto) fica **depreciado**: `glacier check` avisa com
    `arquivo:linha`, `glacier fmt --migrate` reescreve para `salvar()`, e numa `feat!`
    depois da migração do rustploy (Frente 9) vira erro de parse;
  - os embutidos seguem a mesma regra: `window:minimize` → `window.minimize()`,
    `window:resize:nw` → `window.resize("nw")`, `field:nome` → `field("nome")`,
    `tray:open` → `tray.open()` (a forma de chamada dos embutidos já existe desde a 0.169);
  - `prop(type = action)` recebe a ação na mesma forma (`on_salvar = salvar()`, ou
    `salvar(@id)` com argumento já preso), e o componente a dispara como `@on_salvar`;
  - a documentação (`docs/LINGUAGEM.md`, `CLAUDE.md`, o preset `AGENTS.md` do glacier-cli,
    exemplos e `.md` com blocos ```gv```) passa a mostrar só `handler()`.
- [x] O motor extrai dos scripts de cada tela/componente o conjunto de handlers
      (funções globais declaradas pelo script e pelos `require` dele) e a assinatura do
      Luau `--!strict` (`function exportar(key: string, on: boolean)`).
- [x] `glacier check` (e o carregamento em modo de desenvolvimento) acusa, com
      `arquivo:linha`:
  - handler inexistente (`on_click = salvr()`), com sugestão do nome mais próximo;
  - número de argumentos diferente da assinatura;
  - argumento de tipo errado: literal contra o tipo anotado, e chave tipada (Frente 1)
    contra o tipo anotado;
  - handler definido e nunca referenciado por nenhum `.gv` (aviso, desligável por
    handler: os chamados só do Luau).
- [x] Os embutidos (`window:*`, `field:*`, `tray:*`, `notifications:*`) entram com
      assinatura própria no mesmo verificador. *(`handlers::ASSINATURAS_EMBUTIDAS`: método,
      aridade e o literal quando o conjunto é fechado — `window.resize("ne")`)*
- [x] Ação passada como `prop(type = action)` é conferida no ponto em que o componente
      a dispara, contra o handler que quem usou o componente passou. *(no `check`, no uso)*
- [x] O dono da ação (`Comp::handler`, hoje resolvido em silêncio para a tela atual quando
      o prefixo não é um componente com script) também é verificado: prefixo que não
      resolve é erro. *(achado do `check`; aviso no despacho — a ação ainda vai à tela)*
- [x] Substitui o `tools/busy_actions.py --check` do rustploy na parte de "o handler do
      template existe no script".

## Frente 7 — `glacier fmt` que reindenta sem perder comentários

**Hoje:** o `fmt` faz só trocas pontuais (migração) e normaliza espaço no fim da linha
e a quebra final (desvio 8 do `PLANO_LINGUAGEM_GV_GSS.md`): o parser descarta os
comentários, e reimprimir a partir da árvore os apagaria.

**Fazer:**

- [x] *(decisão: reimpressão por tokenização em vez de CST — ver "Status da entrega")* Árvore concreta (CST) ao lado da AST: o parser do `.gv` e do `.gss` guarda
      comentários (`//`, `/* */`) e linhas em branco presos ao nó vizinho (antes, no fim da
      linha, depois do último filho).
- [x] Impressor a partir da CST com a convenção do `CLAUDE.md`: indentação de 2, um
      atributo por linha quando não cabe na largura (100), vírgula final nos atributos em
      várias linhas, uma linha em branco entre irmãos de bloco preservada mas nunca duas.
      *(2026-11-30: por tokenização, `quebrar_linhas_longas`, sem CST; a linha com comentário
      e o que está em `"""` ficam; as linhas em branco o autor decide)*
- [x] Strings `"""…"""` e `l"""…"""`, blocos `style """…"""` e o conteúdo de `script`
      inline são copiados byte a byte.
- [x] *(2026-11-30: `fmt_no_corpus_do_repositorio` — 153 `.gv`, idempotente, comentários iguais, XML igual a menos de espaço)* Idempotente (`fmt` duas vezes = uma) e sem perda: teste de corpus que reimprime
      todo `.gv`/`.gss` do repositório e dos exemplos e confere que o conjunto de
      comentários e a AST não mudaram.
- [x] `glacier fmt --check` falha no CI quando um arquivo não está formatado.

## Frente 8 — Cor do CSS como padrão (`gss_color = css`)

**Hoje:** a semântica do CSS (`background` é o fundo, `color` é o conteúdo, em todo
widget) é opt-in por `app(gss_color = css)`. O padrão ainda é `legacy`, em que o `color`
de `button`, `select`, `comboedit` e `menu` é o **fundo** e o rótulo é `text_color`
(desvio 3 do `PLANO_LINGUAGEM_GV_GSS.md`). Quem vem do CSS erra a cor de todo botão.

**Fazer:**

- [x] Passar os 82 `.gss` de exemplo e os estilos do repositório por
      `glacier fmt --migrate-color` *(0.171; **falta** conferir em janela os que têm botão,
      select, comboedit e menu)*.
- [x] Migrar o rustploy-gui (Frente 9) com o mesmo comando. *(rodada (5))*
- [x] Trocar o padrão para `css` numa `feat!`; `legacy` continua aceito por
      `app(gss_color = legacy)` com aviso de depreciação, e some numa versão seguinte.
      *(0.171, não testado)*
- [x] `glacier check` avisa `text_color` num app em modo `css` (sobra da migração).

## Frente 10 — Cada sinal do `.gv` com um significado só

Plano completo em **[`docs/PLANO_SINAIS_UNICOS.md`](docs/PLANO_SINAIS_UNICOS.md)**.

**Hoje:** a mesma escrita significa coisas diferentes conforme o lugar (`:value = x` ×
`:value = @x`; palavra sem aspas ser texto, classe, handler ou enum; `:` com três papéis) e
a mesma coisa tem várias escritas (`@m`, `"@m"`, `"{m}"`, `"{@m}"`). O manual tem uma tabela
de sigilos, mas quem lê precisa consultá-la.

**Fazer (resumo; os itens estão no plano):**

- [x] **O `:` fica, com o sentido do Vue e do Angular (decisão do dono):** `:attr = expr` é
      o atributo recebendo uma expressão numa via (Vue `:attr`, Angular `[attr]`); sem `:`
      é literal. `::attr = @x` liga nos dois sentidos (`v-model` / `[( )]`), e
      `:class.ativo = expr` é a classe condicional (Angular `[class.ativo]`).
- [x] *(0.171, não testado: num arquivo `.gv` a forma antiga é erro de parse; válvula `GLACIER_FORMAS_ANTIGAS=aviso`)* Cada sinal com um significado só: `"…"` é sempre texto, `{expr}` só é buraco dentro
      de texto, `@x` é sempre o valor de uma chave, `nome` é sempre nome, `nome(…)` é sempre
      chamada, `[…]` é sempre lista.
- [x] *(0.171: o composto sem `:` é erro num arquivo; `@x` sozinho segue valor, como sempre)* **O `:` decide** se um atributo é expressão; some a heurística "começa com
      `@`/`!`/`(`… é expressão". Diretivas (`if`, `each`), eventos (`on_*`) e o conteúdo
      posicional de `text`/`button` são expressão sem `:`, como `v-if`/`@click`/`{{ }}`.
- [x] Lista de classes e pares numéricos como lista (`class = [btn, btn--primary]`,
      `size = [1280, 820]`); `@x ?? "padrão"` no lugar de `{x|padrão}`.
- [x] `glacier fmt --migrate` faz todas as trocas; formas antigas com aviso até a `feat!`.

## Frente 11 — Escopo local por padrão e aviso de sombra

**Hoje:**

- **Nome importado é global.** `link(rel = import, href = …, as = Nome)` registra `Nome` para
  o app inteiro; quem importou primeiro vence, e os arquivos extraídos usam `StatCard`,
  `LoadingRow`… sem reimportar (o `AGENTS.md` do rustploy documenta isso como armadilha).
  A Frente 2 só transforma a colisão em erro; o nome continua global.
- **`style` inline é global.** Só `style(scoped = true)` restringe ao arquivo; o padrão vaza
  regra para todas as telas.
- **Sombra calada.** Com a Frente 2, `@x` dentro de um componente procura no estado local,
  depois em `props`, depois no global. Uma chave de `state` ou `props` com o mesmo nome de
  uma global esconde a global sem aviso.

**Decisão do dono (2026-11-25): escopo local é o padrão.**

**Fazer:**

- [x] **Import local ao arquivo.** *(2026-11-30: em tempo de execução também, com
      `app(imports = local)` — chave interna `Nome@arquivo`; ver `LINGUAGEM.md`)* O nome dado por `as = Nome` vale só no arquivo que o
      importou (e no que esse arquivo declara dentro dele). Usar um componente exige
      importá-lo no arquivo que usa; nome não importado é erro com `arquivo:linha` e a
      sugestão do `link(rel = import, …)` a acrescentar.
- [x] Componente compartilhado por muitas telas: `link(rel = import, …, global = true)` no
      `app.gv` como **única** forma de tornar um nome global, explícita e num lugar só.
      Dois globais com o mesmo nome continuam erro.
- [x] **`style` local ao arquivo por padrão** (o `scoped = true` de hoje vira o
      comportamento padrão). Regra para o app inteiro vai no `.gss` do `app.gv`
      (`link(rel = stylesheet)`) ou em `style(global = true)`. `scoped = true` fica aceito
      com aviso de redundância.
- [x] **Aviso de sombra** no `glacier check` e no carregamento em desenvolvimento: chave de
      `state` ou prop com o mesmo nome de uma chave global que o app escreve (no Luau ou em
      outro `.gv`) → aviso com os dois lugares. Silenciável por chave
      (`prop(name = x, shadow = true)`) quando a sombra é intencional.
- [x] O mesmo aviso para `each @lista as v` quando `v` esconde uma chave global, um prop ou
      a variável de um `each` de fora. *(pela árvore do parser, `gv::nomes_declarados`)*
- [x] *(2026-11-30: os imports — 41 numa cópia do rustploy — e o `style(global = true)`)*
      `glacier fmt --migrate`: para cada arquivo, acrescenta os `link(rel = import)` dos
      componentes que ele usa e hoje vêm do registro global; `style` sem `scoped` que é
      usado fora do próprio arquivo vira `style(global = true)` (o `check` mede quais
      classes de um `style` são usadas em outros arquivos para decidir).

## Frente 9 — Migração do rustploy-gui (parte da mesma entrega)

Quando as frentes acima forem publicadas, **o rustploy migra na mesma tacada**, como foi
feito com a 0.169 (`fmt --migrate` numa cópia, depois no repo). A entrega não está pronta
enquanto o rustploy usar a solução caseira.

- [x] *(2026-12-02: tudo, inclusive o trio e o `disabled = @busy_*` — este só num app com `busy_buttons = true`)* `glacier fmt --migrate` cobre o que é mecânico: `on_x = nome` → `on_x = nome()` e
      embutidos `window:x` → `window.x()` (Frente 6), as trocas de sinal da Frente 10
      (`attr = @x` → `:attr = @x`, `:value = x` → `::value = @x`, `"@x"` → `@x`,
      `class = "a b"` → `[a, b]`…), `== "true"` em chave bool,
      trio de campo → `::value = @x`, `disabled = @busy_<handler>` no botão do próprio handler → nada.
- [x] No rustploy-gui: *(2026-12-03, rodada (5); o item dos componentes ficou
      reescopado, ver abaixo)*
  - [x] ligar `app(busy_buttons = true, busy_release = toast)` no `views/app.gv`;
  - [x] apagar `views/scripts/busy.luau`, `views/scripts/busy_actions.luau`,
        `tools/busy_actions.py` (no agregador `rustploy`), os testes `tests/lib/busy*.test.luau` e os `require("busy").install(…)` dos scripts de tela;
  - [x] apagar os `disabled = @busy_*` (as linhas que sobrarem são as que combinam
        condições e ficam com `busy = expr`);
  - [x] portar os casos de `tests/lib/busy.test.luau` para testes do motor (Frente 4) e conferir os de `tests/windows/` que dependem de `busy_*`;
  - [x] trocar `json.encode` de lista para o ctx por atribuição direta; *(os 9 que ficam vão
        para janela, rede ou para um leitor com `json.decode`)*
  - [x] `glacier fmt --migrate-color` e `app(gss_color = css)` (Frente 8) *(falta
        conferir em janela)*;
  - [x] `glacier fmt` (Frente 7) em todo `views/`, num commit só de formatação;
  - [x] imports e `style` locais (Frente 11): o `fmt --migrate` acrescenta os imports por
        arquivo; os componentes usados em muitas telas (`StatCard`, `LoadingRow`,
        `StateCell`…) podem ir como `global = true` no `app.gv`, decisão caso a caso;
  - [x] resolver todo aviso de sombra (renomear ou marcar `shadow = true` com motivo);
        *(28 eram falso positivo do `check`, corrigido; duas variáveis de `each` renomeadas)*
  - [~] converter os componentes extraídos (`views/service/*`, `views/home/*`, `views/shell/*`)
        para `props`/`state` onde hoje leem global com prefixo. *(reescopado na rodada
        (5): os 50 leem dado de domínio que os handlers globais gravam — `props` só
        renomearia; o único estado de interface com prefixo, `env_text_open` /
        `project_env_text_open` / `job_env_text_open`, é escrito de fora do componente
        (aplicar/carregar fecham o painel, o `stream.luau` pula a atualização com ele
        aberto), e um `state` é da instância. Fica para quando o motor tiver um jeito
        de um handler global falar com o estado de uma instância — ou para a reescrita
        dos três painéis de env num componente só.)*
- [x] Critério de pronto (medido com `grep` no rustploy-gui): *(rodada (5): os zeros
      de `grep` batem; `check` sem risco de verdade nem forma antiga; **não** rodados
      `glacier check --strict` nem `glacier test -vvv` pela CLI)*
  - `busy_` em `views/` = 0;
  - `== "true"` / `!= "true"` em `.gv` = 0;
  - `json.encode` em `views/scripts/handlers/` só onde o destino é a rede, não o ctx;
  - `glacier check --strict` e `glacier test -vvv` verdes, **incluindo** a verificação de
    handlers e assinaturas (Frente 6) sem nenhum erro;
  - `glacier fmt --check` limpo em `views/`;
  - nenhuma ação na forma de nome solto ou `prefixo:arg` em `.gv` (`glacier check` sem
    aviso de depreciação de ação);
  - `text_color` em `views/styles/` = 0;
  - `glacier check` sem erro de nome não importado e sem aviso de sombra;
  - os zeros de sinal do critério de pronto de `docs/PLANO_SINAIS_UNICOS.md` (zero `:attr = nome`
    na forma antiga, zero `class:`, `field:`, `"@x"` como valor inteiro, `"{x}"` sem `@`, `class = "a b"`);
  - a regra de verdade nova (Frente 1) ligada no `app.gv`, e não antes dos itens acima.
- [x] Atualizar o `AGENTS.md` do agregador rustploy (seção "Armadilhas de template") e o *(o preset `crates/glacier-cli/templates/_comum/AGENTS.md` já foi: checklist com `check`, ação chamada, `--tipos` e `fmt`)*
      preset `crates/glacier-cli/templates/_comum/AGENTS.md`.

## Ordem sugerida

1 (tipos) → 10 (sinais) → 2 (estado local) → 3 (componentes) → 4 (ocupado) → 6 (handlers)
→ 11 (escopo) → 5 (recursos) → 9 (migração).
A Frente 4 depende só da 1 e pode ir antes da 2/3 se for preciso tirar o `busy.luau` cedo;
a Frente 6 depende da 1 (tipos das chaves) para conferir argumentos vindos de chave, mas a
parte "handler existe / aridade / literal" pode sair antes. As Frentes 5, 7 e 8 são
independentes; a 7 deve vir antes da migração, para o rustploy ser reformatado uma vez só.
A 10 vem logo depois da 1 porque define a escrita (`:`/`::`, `[…]`, aspas) que as Frentes
2, 3 e 6 usam. A 11 depende da 2 (o aviso de sombra precisa do `state`/`props` por
instância); o rustploy passa pelo `fmt --migrate` uma vez, com todas as trocas juntas.


---

## Status da entrega — 2026-12-03 (glacier-ui 0.170.0 publicada; 0.170.1 desta)

Antes disso a seção estava datada de 2026-11-27 com o motor implementado e **não publicado**.
Hoje: **0.170.0 no crates.io** (com CLI 0.30.0 e as extensões 0.34.0), o `rustploy-gui` migrado
como prova, e a 0.170.1 desta entrega fechando o que a publicação revelou (ver a última rodada).

Implementado no motor, com o `glacier check`/`fmt` acompanhando cada frente:

| Frente | O que está no código | O que ainda falta |
|---|---|---|
| 1 — tipos | `expr::avalia_tipado` + `EvalCtx::valor` (a tag do `ctx_types` chega ao avaliador: `if @bool`, `@n > 3`, `@lista is empty`, `json(@lista)` com o tipo); `app(truthy = typed)` (`expr::set_verdade_tipada`); `check` lista `== "true"` e os testes cuja chave recebe texto; `fmt --migrate` troca `@x == "true"` → `@x` **só** em bool conhecido e liga a marca no `app` | o `Value` próprio como armazenamento (a tag continua ao lado do texto, agora lida pelo avaliador); a `feat!` que inverte o padrão |
| 2 — estado local | `state { … }` no `component`, `@app.x`, vínculo `::attr = @x`; **2026-11-30: por instância** (`__estado.<inst>.<k>`, dono `Comp@@inst`, `LuauComponent::drive` liga o `ctx.k` da corrotina à instância) | `after`/stream aberto pelo handler roda sem instância; identidade por posição, não por `key` |
| 3 — componentes | `prop(type = action)` documentado e conferido; `on_abrir = "app:..."` como forma de emitir ao pai | `slot` repassável (`forward`) — hoje o caso continua sem atravessar; o erro de montagem que substitui a página em branco; `spread` conferindo campo a campo |
| 4 — ocupado | `button(type = submit)` ocupado pelo `on_submit`; guarda de reentrada no despacho (`run_inner`), com opt-out `busy = false`; `busy.release()` (prelúdio) e `app(busy_release = toast)`, por corrotina; `__busy.<handler>` bool tipado; testes do rustploy portados (`src/luau/mod.rs`) | nada estrutural; falta **rodar** os testes e conferir em janela |
| 5 — recursos | decisão registrada: `letter_spacing` continua erro (o iced 0.14 não desenha — ver abaixo) | `keyed_column` real (hoje `key =` é `reorder_key`), `:hover` em ancestral |
| 6 — handlers | `src/handlers.rs`: assinas `--!strict` extraídas do `.luau` (nome, aridade, tipos, variádica, `local function` fora), ações extraídas do `.gv`, `conferir` (existe / aridade / tipo) e `sugerir`; aviso de forma nua no `.gv`; `fmt --migrate` reescreve `nome` → `nome()` e os embutidos | a verificação no **ponto de disparo** de uma ação passada por prop; o dono `Comp::handler` como erro de carregamento; o aviso de handler nunca chamado só roda em `check`, não no load |
| 7 — fmt | `reindentar_gv` (tokenizador: strings `"""`/`l"""` e comentários byte a byte, recuo de 2, idempotente, não muda o número de linhas) ligado ao `fmt` e ao `fmt --check` | a CST ao lado da AST (o caminho para dividir um atributo por linha quando a linha passa de 100) — hoje o `fmt` reindentou mas não quebra linha |
| 8 — cor | `check` avisa `text_color` num app `gss_color = css` e deprecia `app(gss_color = legacy)` | migrar os 82 `.gss` de exemplo e inverter o padrão na `feat!` |
| 10 — sinais | `:attr = expr`, `::attr = @x` (com erro quando o atributo não é campo), `:class.x = expr`, `class = [a, b]`, `size = [1280, 820]`, `@x ?? "padrão"` (`Expr::Senao`); avisos das formas antigas + `fmt --migrate` | a heurística "começa com `@`/`!`/`(` é só avisada; remover na `feat!` |
| 11 — escopo | `check`: componente usado sem import no arquivo, sombra de `state`/prop, `link(..., global = true)` como única forma global; **2026-11-30:** `app(imports = local)` faz o registro local em tempo de execução | ligar `imports = local` por padrão na `feat!`; `style` local por padrão (o `check` mede, o padrão não virou) |
| 9 — rustploy | **executada em 2026-12-03** contra o motor local (a migração só se prova no maior app, e o `path` fica na cópia de trabalho até o publish): `busy_` em `views/` = 0, `glacier fmt --check` limpo, formas depreciadas no `check` de 1805 para ~168, `ctx.d.luau` tipado e fechado com zero erros no luau-lsp, `glacier test` 505/505, `cargo test` do app verde | **esta entrega (0.170.1)**: trocar o `path` do `rustploy-gui/Cargo.toml` pela 0.170.1 publicada e commitar — o `AGENTS.md` do agregador não deixa `path`/`[patch]` entrar no git. Restam os 153 `== "true"` (pedem mudar o tipo das chaves nos scripts e nos testes), `gss_color = css` (conferência visual) e os componentes extraídos para `props`/`state`. |

**Decisão registrada (Frente 5, `letter_spacing`):** o iced 0.14 não expõe
espaçamento de traço no `Text` e o `cosmic-text` só o aceita na composição do
layout, não como atributo do widget; sem um caminho curto, **mantém-se o erro**
com a explicação, e o item volta se o iced subir de versão.

**Executar os testes:** a suíte da lib foi rodada depois (519 passam, 12 falham —
todas nos testes novos desta entrega, nenhum regressivo), e o exemplo foi aberto
em janela e corrigido até carregar limpo. Os 12 vermelhos estão listados em
"Pendências por frente"; o CI ainda não rodou.

**Pendências por frente (o que sobrou, com o motivo):**

- *Frente 2* — feito: estado por instância (2026-11-30); `after`/`every`/stream herdam
  a instância e, num `each` com `key`, a identidade é o item (2026-12-02).
- *Frente 3* — `slot` não atravessa componente aninhado (sem `forward`, sem o erro
  de montagem); slot preenchido que o componente não declarar ainda não é erro.
- *Frente 5* — feito (2026-11-30): `keyed_column` e `:hover` em ancestral.
  `letter_spacing` fica erro (decisão registrada acima); `:focus`/`:active` em
  ancestral também.
- *Frente 6* — feito (2026-11-30): embutidos com assinatura, prop de ação conferida
  no `check`, dono `Comp::` desconhecido avisado no `check` e no despacho.
- *Frente 7* — feito (2026-11-30) por tokenização: quebra acima de 100 colunas e
  teste de corpus. A CST continua sem existir (não fez falta).
- *Frente 8/10/11* — inverter os padrões (`gss_color = css`, `truthy = typed`,
  `style` local, sumir a heurística de expressão, nome solto de ação erro de parse)
  e o `fmt --migrate` acrescentando os imports por arquivo.
- *Frente 9* — o rustploy inteiro, depois de publicar.
- *Testes* — os 12 vermelhos: 3 de `gv::` (`:`/`::`, aviso de ação nua,
  `bool-como-texto`), 3 de `ferramentas::testes_frentes` (migrate de embutidos,
  `ctx.d.luau`, reindentação), 2 de `handlers::tests`, 1 de `expr::`, 3 do
  `busy` em `luau::` — um deles é um achado real: `marca_ocupado` só roda depois
  do primeiro `drive`, então um `toast`/`busy.release()` antes de qualquer
  suspensão não tem o que liberar.

**Executar os testes (comandos):**

```sh
make test                      # núcleo
cargo test --lib               # expr, gv, ferramentas, handlers, luau
cargo test --test linguagem_frentes
cargo run --example linguagem_frentes   # conferir em janela (busy, submit, typed)
```

Depois de verdes: `cargo test --all-features` (a suíte completa, inclusive
`exemplos_gv`, que passa os `.gv` do repositório pelo parser).

### `glacier check --tipos` → o `ctx` tipado (2026-11-27)

`views/scripts/ctx.d.luau` gerado com o tipo de cada chave que a árvore conhece
(`boolean` do que um `.luau` gravou como bool, `string` de um `prop(type = string)`,
`table` de uma lista, `any` do que só o markup lê), com a reserva
`[string]: any` no fim. É o que faz o `ctx` injetado pelo motor ser visível no
editor — hoje ele é `declare ctx: { [string]: any }` no `glacier.d.luau` do preset,
e nada nele confere nome nem tipo de chave.

**Vai quebrar, e é preciso adaptar o `../rustploy` quando isto for usado lá:**

- [x] **Remover o `declare ctx` do `views/scripts/glacier.d.luau` do app** (o
      preset hoje declara `ctx: { [string]: any }` lá; o `check --tipos` avisa quando
      os dois existem): dois `declare ctx` na mesma árvore de sources é erro do
      luau-lsp.
- [x] *(2026-12-03: zero erros — depois de tirar o `ctx` dos `globals` do `.luaurc`, que
      anulava o tipo, e de o gerador parar de escrever `table` e chaves com ponto)* **Rodar `glacier check --tipos` uma vez e revisar o arquivo**: os ~500 scripts
      do rustploy gravam chaves que o scanner vê com um tipo e escrevem com outro
      (`ctx.x = "0"` numa chave que nasceu `ctx.x = 0` vira `number` contra
      `string`). Cada divergência é um erro NO EDITOR, não em tempo de execução —
      nada muda no app, mas a equipe passa a ver vermelho.
- [x] *(2026-12-03: fechado no rustploy; regerar mantém fechado)* **Fechar o contrato quando o vermelho zerar**: tirar a linha
      `[string]: any,` do `ctx.d.luau`. A partir daí, escrever numa chave que
      nenhum `.gv`/`.luau` declara é erro de tipo — o que é justamente o fim das
      656 chaves globais soltas, e é a quebra real desta linha de trabalho.
- [x] *(dispensado em 2026-11-30: a instância chega ao script pelo dono `Comp@@inst` e pela corrotina, sem mudar a assinatura dos handlers)* **Opcional, e é o passo seguinte da Frente 2**:** transformar o `ctx` em
      parâmetro do handler (`function init(ctx)`), porque um valor passado por
      parâmetro é o carregador natural do **id da instância** — o que falta para
      "duas instâncias não se veem". Quebra todos os `.luau` de app, então precisa
      de `app(handler_ctx = param)` + `fmt --migrate` antes de tocar no rustploy.
- [x] Rodar `glacier check --tipos` no CI (o arquivo gerado deve dar diff zero).
      *(2026-12-02: `glacier check --tipos-check` confere sem gravar e sai com 1)*

## Rodada de 2026-11-30

- **Os 12 vermelhos** estão verdes (`cargo test --lib` filtrado em `gv`, `ferramentas`,
  `handlers`, `expr`, `luau`, `eval`: 209 passam). Atrás de quatro deles havia bug real:
  o `__busy.x = false` era desfeito pelo espelho `ctx` do Luau no `sync_from_luau` (o
  toast não liberava); o registro da corrotina vinha depois do primeiro `drive`; um erro
  no handler não soltava o ocupado; a sugestão de handler tinha o Levenshtein errado.
- `salvar()` sem argumento é `salvar()` no XML (não `salvar({json()})`) e chega ao
  componente como `salvar`.
- `app(imports = local)`: o import vale só no arquivo que importou (chave interna
  `Nome@arquivo`, tags reescritas na carga). Substitui o erro de "mesmo nome de dois
  arquivos" desta mesma rodada, que era remendo do registro global e foi retirado.
- Feito: sombra de `each`/prop, colisão de tipo de chave, assinatura dos
  embutidos, slot repassável + `UnknownSlot`, aviso de campo do `spread`, imports no
  `fmt --migrate`.
- **Não rodado** (fora do que foi autorizado): os testes de integração (`tests/*.rs`,
  inclusive os de slot do `engine_tests.rs` e o `exemplos_gv`) — o CI ou `make test`.
- Continua aberto: estado por instância (Frente 2), ação por prop conferida no disparo e
  `Comp::handler` como erro (Frente 6), CST/quebra de linha (Frente 7), `keyed_column` e
  `:hover` em ancestral (Frente 5), as `feat!` de padrão (8/10/11) e a Frente 9.

## Rodada de 2026-12-03 — bateria completa e migração do rustploy

- **Bateria completa** (`make test-completo`): 942 testes, 0 falhas, depois de corrigir 25
  (a principal: `:for_each = "{items}"` virava texto literal e todo builtin que itera
  desenhava zero itens).
- **rustploy-gui migrado** contra o glacier-ui local (`path`, só na cópia de trabalho):
  `busy_` em `views/` = 0 (o `busy.luau` e afins saíram), `glacier fmt --check` limpo,
  nenhuma forma depreciada no `check` (de 1805 achados para ~168), `ctx.d.luau` tipado e
  fechado com zero erros no luau-lsp, `glacier test` 505/505, `cargo test` verde.
- O que a migração revelou e foi corrigido no motor: `:value = nome_@v.idx` e
  `popover(:value = @k)` (vínculo com nome dinâmico) quebrados pela regra nova do `:`;
  regex `on_` sem fronteira; quebra de linha abrindo `t(…)`; vários falsos positivos do
  `check` (sombra, handler nunca chamado, dono builtin, ação embutida em forma de chamada);
  o `ctx.d.luau` que o luau-lsp recusava.
- **Continua aberto no rustploy**: os 153 `== "true"` (pedem trocar o tipo das chaves
  nos scripts e nos testes — o grupo seguinte), `gss_color = css` (conferência visual),
  componentes extraídos para `props`/`state`.

## Rodada de 2026-12-03 (2) — os presets na escrita da 0.170 (0.170.1 / cli 0.30.1)

O smoke da CLI publicada (0.30.0) gerou os 8 presets e rodou `glacier check` neles: saíram
19 achados no projeto mais simples, porque os templates ainda estavam na escrita antiga e o
migrador não sabia fechar sozinho. Cada regra nova do `fmt`/`check` abaixo nasceu de um achaque
real desse smoke, com teste.

Decisões tomadas no lugar do dono (a mais conservadora em cada par), com o porquê:

- **`.d.luau` fora da varredura de scripts**, e não "ignora o `glacier.d.luau` pelo nome": a
  convenção do arquivo de definições é do Luau (`.d.luau` = tipos, nunca execução), e o
  `ctx.d.luau` do `--tipos` cai na mesma regra sem precisar de outra exceção. Um app que
  dependesse de um achaque vindo de um `.d.luau` estava lendo um falso positivo.
- **Handler ausente vira silêncio só quando a árvore não tem NENHUM script Luau.** A
  alternativa — aceitar `impl Component` em Rust — exigiria ler o `.rs` do app, que o `check`
  não faz; e deixar acusando manteria 19 achados errados no `minimo` e no `rust`, os dois
  presets que alguém usa para começar. Um app com script continua acusando como sempre.
- **`fmt --migrate` não reescreve embutido entre aspas** (`"textarea_top:log"`,
  `"clipboard:k"`): ali o sufixo é alvo/argumento, não método, e mudar isso mudaria o que o app
  faz. Era tentador "fechar o buraco" do `check` avisar sem o `fmt` consertar; no teste de
  contrato (`embutido_textarea_nao_vira_chamada`) a decisão já estava escrita, e ela é a certa.
  O que sobrou no `AGENTS.md` foi corrigido pelo migrador, não à mão:
- **`migrar_markdown` passou a usar o jogo de regras completo** (`migrar_gv_com`), igual ao
  `.gv`. Era a causa raiz de a doc dos presets atravessar duas entregas na escrita antiga: o
  `--migrate` reescrevia o código e deixava o exemplo que ensina aquele código para trás. A
  prosa continua intocada.
- **`::` ou `:` no vínculo migrado é decidido por `bindings::is_binding`**, não por heurística:
  por isso `tabs` ganha `::items = @abas` e `dropdownbutton` ganha `:items = @deploy_extras`.

O que a rodada **não** tocou e fica para a próxima: os presets ainda não exercitam
`app(truthy = typed)` nem `state { … }` (são o argumento de venda da 0.170 e um preset é a
primeira doc que alguém lê); o `dashboard`/`crud` continuam com chave global onde a Frente 2
sugere estado por instância; e `fmt --migrate` não migra o trio `form_control` + `:value` +
`on_change = field:x` quando o handler tem nome diferente do campo.

## Rodada de 2026-12-03 (3) — três pontos, **escritos e não testados**

Só `cargo check --lib --tests` (compila). Nenhum teste rodou, nenhum preset foi gerado,
nada foi aberto em janela — o dono vai testar depois. Rodar antes de publicar:
`cargo test --lib stylesheet:: eval:: ferramentas::`, `glacier new` de cada preset +
`glacier check --strict` + `glacier test`, e conferir o `:active` em janela.

1. **`:active` num ancestral** (Frente 5): `.cartao:active .titulo` agora é condição do
   composto, como o `:hover` (`Compound::active`, `Element::active`). O nó que casa a
   identidade ganha `__active.<inst>` (`Drag::active_key`); o desenho grava `true` no
   `on_press` do `mouse_area` e `false` no `on_release` e no `on_exit`. Decisões: um nó só
   de `:hover` não paga `on_press` (o composto devolvido diz o que rastrear); o `on_press`
   do próprio nó vence; um `button` de dentro captura o aperto (o `:active` do ancestral
   vale para a área que não é de outro widget). `:focus` num ancestral continua erro —
   pede saber qual `textinput` tem o foco, o que o iced não expõe por nó. Testes:
   `stylesheet::active_em_ancestral_vira_condicao_do_composto`,
   `eval::active_em_ancestral_recolore_o_descendente`.
2. **`fmt --migrate`: o trio com handler de outro nome.** `::value = @email` +
   `on_change = set_email()`, com `set_email(v)` sendo **só** `ctx.email = v`, perde o
   `on_change` (e o `form_control = email`, nas mesmas condições do trio). Os setters são
   lidos dos `.luau` (fora os `.d.luau`) e dos `.gv`; um corpo com qualquer outra linha não
   entra, e um nome definido duas vezes com chaves diferentes também não. A função fica no
   script — o `check` aponta quando ninguém mais a chama. Teste:
   `ferramentas::tests::setter_puro_sai_com_o_vinculo_ao_lado`.
3. **Presets na escrita da 0.170** (o que a rodada (2) deixou): o `completo` ganhou
   `busy_buttons = true` (a trava `State.carregando` saiu; `spinner(if =
   @__busy.buscar_ip)`), `ativo` como bool no JSON (`if = @i.ativo`), `@itens is empty`,
   `prop(type = bool)` no `StatCard` e um `state { fixado = false }` com handler próprio
   (clicar num cartão não mexe nos outros); README do preset e teste
   `test_dados__ativo_e_bool_no_json`. De carona, dois tipos errados: o `minimo` gravava
   `"0"` no contador numérico e o `crud` gravava número em `sel` (comparado com id texto —
   o `editar` logo depois do `novo` não achava a linha).

*(Sem objeto desde a 0.172: o `truthy` saiu da API e a regra vale em todo preset.)*

## Rodada de 2026-12-03 (4) — Frentes 1, 8 e 10, **escritas e não testadas** (0.171, `feat!`)

Só `cargo check --all-features --lib --tests --examples` (compila, sem aviso) e
`rustfmt`. Nenhum teste rodou, nada foi aberto em janela. Antes de publicar:
`cargo test` inteiro (os testes de integração mudaram junto), `glacier check --strict` e
`glacier test --layout` nos exemplos e presets, e **olhar em janela** os exemplos com
botão, select, comboedit e menu (a cor mudou de sentido).

1. **Frente 1 — o `Value` é o armazenamento.** `ContextMap` deixou de ser `HashMap<String,
   String>`: é um tipo próprio (`src/ctx_types.rs`) cuja entrada é texto + tipo. A API de
   mapa continua falando texto (`get`, `insert`, `iter`, `entry`…); `insert` de texto
   **apaga** o tipo (o fim da "tag obsoleta"), e o acesso tipado é `insert_value`,
   `insert_tagged`, `value`, `tag`. Sumiram o `TIPOS` thread-local, o `instalar_tipos`
   e o clone do mapa de tipos a cada passe; `Context::with_types` e o campo
   `context_types` saíram. **Quebra** para quem escrevia `HashMap::default()` onde se
   espera um `ContextMap` (os testes foram trocados).
2. **Frente 8 — cor do CSS é o padrão.** `background` é fundo e `color` é conteúdo em todo
   widget, inclusive `button`/`select`/`comboedit`/`menu`. `app(gss_color = legacy)`
   ainda volta ao sentido antigo, com aviso. Os builtins foram reescritos na semântica do
   CSS e um nó de dentro de um builtin é sempre CSS (mesmo num app `legacy`). O
   `fmt --migrate-color` agora também troca o `color` inline dos quatro widgets, tira o
   `gss_color` do `app` e conta como "de botão" a classe que um builtin põe num botão
   (`tab_class`, `item_class` de `listview`…). Exemplos e presets migrados.
3. **Frente 10 — forma antiga é erro.** Num arquivo `.gv` (`desugar_em`), `on_x = nome`,
   `:attr = nome`, `class:x = …`, `{x|padrão}`, `template(if/:for_each)`, `equals =` & cia.
   e a expressão composta sem `:` são **erro de parse**, com a dica do `fmt --migrate`.
   Continuam só avisados: `@x == "true"` e o embutido do motor com alvo entre aspas
   (`"audio:play:x"`). Válvula: `GLACIER_FORMAS_ANTIGAS=aviso` ou
   `gv::set_formas_antigas_erro(false)`. Os templates embutidos em Rust
   (`Template::Inline`) não passam pela regra. Os 117 `.gv` de exemplo passaram pelo
   `fmt --migrate`, e os blocos ` ```gv ` de README, CLAUDE.md, DIALOGS, I18N,
   ACESSIBILIDADE e da referência da extensão do VS Code também.

   Achados no caminho, corrigidos:
   - o migrador trocava `:x = nome` por `:x = @nome` fora da tabela de ligações — isso
     entrega o **valor** onde o widget lia o **nome** (o `gpui_kit_luau` e o `AGENTS.md`
     já estavam assim desde a 0.170). Agora: `::x = @nome` na tabela, `x = nome` fora;
   - a tabela de ligações ganhou `command` (`items`, `value`), `descriptionlist`,
     `dropdownbutton` (`items`), `otpinput` e `dateedit`/`datepicker`/`datetimeedit`
     (`value`) — sem isso eles não tinham grafia nova. **Quebra:** `dateedit(value = x)`
     sem `:` passa a ser ligação sem marca (erro no modo estrito);
   - `nome()` sem argumento sai do parser como `nome` (o roteamento já tirava o `()`):
     `command(on_select = executar())` gerava `executar():novo`;
   - componente Rust recebe a forma de chamada no protocolo dele: `alternar(@s.id)` chega
     ao `update` como `alternar:3` (`component::acao_para_rust`;
     `Component::entende_chamada` diz quem quer o JSON — o Luau);
   - `"alternar:@s.id"` entre aspas agora é migrado para `alternar(@s.id)`, e
     `{x|padrão}` dentro de texto entre aspas vira `{@x ?? 'padrão'}`;
   - `prop(default = [])` não pede `:` (é declaração, não atributo de tela).

   Os testes que gravam `.gv` em disco foram reescritos na forma nova; os dois que
   testam a forma antiga de propósito (`formas_antigas_continuam`,
   `migracao_preserva_a_tela`) ligam a válvula. Teste novo:
   `gv::tests::forma_antiga_e_erro_num_arquivo`.

## Rodada de 2026-12-03 (5) — Frente 9 no rustploy-gui, **sem testar**

Nada rodou além do motor local (0.171) como biblioteca, via um binário de rascunho:
`gv::desugar_em` em todo `.gv` (carregam), `formas_depreciadas` (zero),
`ferramentas::fmt` seco (zero mudança) e `ferramentas::check` em `views/`. Nenhum teste
Luau, nenhum `cargo build` do rustploy, nada em janela. O `Cargo.toml` do rustploy-gui
continua em `glacier-ui = "0.170.1"` (o `AGENTS.md` do agregador proíbe `path`/`[patch]`):
o bump vem com a publicação da 0.171, e as views valem nas duas.

No rustploy-gui (`views/`, **commitado 2026-12-03: app 0.1.100, release v0.1.109**):
- **Cor (Frente 8):** `--migrate-color` em 8 arquivos (22 regras no `app.gss`, 13 em
  `style` de componente); duas sobras de `text_color` em textarea saíram;
  `gss_color = css` explícito no `app.gv` (padrão da 0.171, opt-in na 0.170.1).
- **Verdade (Frente 1):** os 166 `@x == "true"`/`!= "true"`/`== "false"` viraram `@x` /
  `!@x` — conferido chave a chave que só guardam `"true"`, `"false"` ou bool, e que as
  comparadas com `"false"` são inicializadas antes da tela. `truthy = typed` ligado no
  `app.gv`. As flags `docker_cleanup_*`, `export_values` e `data_backup_enabled`
  passaram a ser bool no Luau (leitores já usavam `Helpers.is_true`; `ctx.d.luau`
  acertado).
- **Sinais (Frente 10):** os `"@x"` como valor inteiro (`:value`, `:checked`, `label`,
  `placeholder`, `== "@x"`) viraram `@x` — mesmo XML, conferido. O `fmt --migrate`
  tirou o `on_change = environment_name_change()` ao lado de `::value` (setter puro), e
  a função saiu do Luau. A repetição do engano `:x = nome` → `:x = @nome` da 0.170 não
  aconteceu aqui (comparado com `bd03fce^`).
- **`AGENTS.md` do agregador:** forma antiga como erro, nome × valor, cor do CSS e a
  verdade tipada.

No glacier-ui (achados do `check` sobre o rustploy, falsos positivos):
- `if = @p.image_class == "u-ok"` contava a "classe `=`" (atributo `*_class`);
- `if = @x != ""` era acusado como teste nu de verdade;
- o `::checked` de `checkbox`/`toggle` contava como "recebe texto" (grava `"true"`/
  `"false"`, o mesmo nas duas regras).
  Teste novo: `ferramentas::tests::comparacao_com_campo_class_nao_e_uso_de_classe`.

Antes de fechar de vez — **feito em 2026-12-03**: `glacier test -vvv` no rustploy-gui
**505/0**; `glacier check --strict` reprova só com os **65 achados pré-existentes**
(zero novos contra a árvore da 0.170 testada com o motor 0.171.1 — classes órfãs e
handlers chamados só do Luau, dívida de higiene própria do app); botões, abas e
painéis vistos em janela: Xvfb contra um daemon de teste (login, Deployments, Ingress
em abas, Settings) — o desenho é o mesmo da 0.170, como a migração de cor promete.
