---
name: entrega-autonoma
description: Constrói uma funcionalidade nova do glacier-ui de ponta a ponta SEM supervisão do dono — plano em docs/, implementação no motor, exemplo novo, testes da árvore avaliada, AGENTS.md dos presets, docs, README, CHANGELOG, as duas extensões de VS Code, glacier.d.luau, a CLI quando precisar, commit, push, CI verde, bump, publish da lib e da CLI no crates.io, instalação local da CLI e das extensões e, no fim, a adoção da versão nova no rustploy-gui (bump, uso da feature onde couber, correção do que quebrou, release e instalação do app). Use quando o dono disser /entrega-autonoma, "faz tudo sozinho", "não vou poder supervisionar", "do plano ao publish" ou pedir uma feature com autonomia total.
---

# Entrega autônoma (glacier-ui)

O dono vai estar fora. Invocar esta skill **é** a autorização para tudo abaixo, nesta entrega:
commitar e dar push no `main` deste repo, `cargo publish` do `glacier-ui` (e do `glacier-cli` e do
`glacier-build` se mudarem), reinstalar a CLI e as extensões **nesta máquina** — e, depois do
publish, **levar a versão nova para o `rustploy`** (passo 15): subir a dependência, reescrever o
`rustploy-gui` para usar o que a feature trouxe, corrigir o que ela quebrou, e commitar, dar push,
publicar e instalar o app nesta máquina pelas regras do próprio rustploy. Servidores remotos de
produção (Chiquitos, Itemize) continuam só leitura.

**Não pare para perguntar.** Decisão de desenho que for do dono: escolha a opção mais conservadora
(a que não quebra app existente), registre a escolha e o porquê no plano, e siga. Pare só se uma
verificação falhar e você não souber corrigir.

## A regra que não se negocia: app que funcionava continua funcionando

O glacier-ui tem apps de verdade em cima dele (o `rustploy-gui` é o maior: dezenas de `.gv`,
centenas de scripts Luau) e projetos gerados pelo `glacier new` que ninguém vai reler. Por isso:

- **Padrão novo = comportamento antigo.** Atributo, propriedade `.gss` ou opção nova nasce com o
  valor que reproduz o que já acontecia.
- **Nada some nem muda de nome em silêncio.** Tag, atributo, ação built-in, global Luau, campo de
  `glacier.jsonc`: o antigo continua aceito (marcado como legado na doc). Uma quebra de verdade só
  com bump de *minor* e uma seção **Quebras** no `CHANGELOG.md` dizendo como migrar.
- **Silêncio é o pior defeito deste motor.** Atributo desconhecido é aviso, não erro; um `if` que não
  casa é buraco. Releia "Quatro armadilhas que falham EM SILÊNCIO" no `docs/PRIMITIVAS.md` antes de
  escrever widget.

## Antes de começar

Leia: `CLAUDE.md` (convenção de `.gv`/`.gss`), `docs/LINGUAGEM.md` (a gramática inteira), `docs/BUILTINS.md` e `docs/PRIMITIVAS.md` (como se
escreve widget), o doc de tema do assunto (`DIALOGS`, `ANIMACOES`, `REDE`, `TEXTO`, `I18N`,
`ACESSIBILIDADE`, `WEB`, `DAEMON`…), `crates/glacier-cli/templates/_comum/AGENTS.md` (regras de
estilo e desempenho — **todo exemplo novo segue ele**, não só o `CLAUDE.md`) e o `TODO.md` /
`CONTINUE.todo` se existirem (trabalho em andamento de outra sessão: não refaça, não pise).

**Testes: não rode `cargo test` nesta máquina** (pedido do dono, repetido; a suíte é longa e abre
janelas numa GPU com Vulkan quebrado). Quem roda a suíte é a **CI**, depois do push — e o publish
só acontece com a CI verde (passo 7). Localmente vale `cargo fmt`, `cargo clippy`, `cargo build
--example <novo>`, `cargo publish --dry-run` e, para a CLI, o crate descartável com `rustc --test`
(memória `cli-glacier-jsonc-e-verificacao`).

## O pipeline, na ordem

1. **Estado limpo.**
   - `git status`, `git fetch`; se o `main` local estiver atrás, `git pull --rebase` (outra sessão
     ou outro agente pode ter empurrado — já aconteceu de estar 20+ commits atrás).
   - Versões publicadas: `curl -s -A glacier-entrega https://crates.io/api/v1/crates/glacier-ui`
     (e `glacier-cli`). A versão do `Cargo.toml` tem de ser **≥** a publicada; se o repo tiver
     commits não publicados de outra sessão, eles vão junto neste publish — liste-os no relatório.
   - `gh run list -L 3`: se a CI do `main` já está vermelha **antes** de você mexer, conserte isso
     primeiro (o mais comum é `cargo fmt`), num commit separado.
   - `df -h /`: abaixo de ~15 GB livres, `cargo clean` no que não vai ser compilado.

2. **Plano** em `docs/PLANO_<ASSUNTO>.md`, em linguagem simples, com contexto e porquês (o dono não
   gosta de plano condensado): o problema, a sintaxe no `.gv`/`.gss`/Luau com exemplo, como o motor
   avalia (árvore, chaves de contexto, deps), o que entra **nesta** entrega e o que fica para depois.
   Cabeçalho com o status. Uma seção **"Compatibilidade"**: o que muda para um app existente e por
   que nada quebra (ver a regra acima). Se a feature cabe numa fase do `docs/arquivados/PLANO_WIDGETS.md`
   (ex.: a tabela gpui-kit do §7), marque lá também.

3. **Implementação no motor** (`src/`).
   - Widget/builtin: `src/builtins/<nome>.rs` + `src/builtins/mod.rs`; parser/avaliador (`src/gv.rs`,
     `src/parser.rs`, `src/eval.rs`) só quando a sintaxe exige.
   - Global ou função Luau nova: registre, e **declare o tipo** em
     `crates/glacier-cli/templates/_comum/views/scripts/glacier.d.luau`. Não ponha nome novo em
     `globals` do `.luaurc` (anula o tipo — memória `luaurc-globals-anulam-tipos`).
   - **Segunda linguagem de script:** se a feature é de script, decida se o MicroPython
     (feature `micropython`) ganha o mesmo e registre no plano o que ficou de fora.
   - **Ferramentas da linguagem**: sintaxe nova tem de passar pelo `glacier fmt` / `glacier check`
     (`src/ferramentas.rs` e afins) sem ser reescrita nem acusada à toa; forma antiga que vira
     depreciada ganha aviso no `check` e reescrita no `fmt --migrate`.
   - Alvos que não são desktop: a feature compila em `wasm32` (preset `wasm32`, `docs/WEB.md`) e
     não depende de algo que o Android não tem? Se não, `cfg` e anote no plano.
   - Toda ação nova num exemplo/preset que apaga ou sobrescreve algo pede confirmação (diálogo).

4. **Testes que provam** (escritos agora, executados pela CI):
   - Em `tests/engine_tests.rs` (ou num arquivo novo de `tests/`), olhando a **árvore avaliada**: o
     ramo existe? o `value_var` é o **nome** da chave e não o valor interpolado? a largura é número,
     ou um `fill` dentro de `shrink`? Teste que escreve uma chave e lê a mesma de volta **não prova
     nada** (ver "Antes de dizer que funciona" no `CLAUDE.md`).
   - Teste lento ou de baixo risco: `required-features = ["suite-completa"]` no `Cargo.toml`.
   - Tag nova na extensão sem seção na referência faz `tests/extensao_doc.rs` falhar; todo `.gv`
     do repo tem de parsear (`tests/exemplos_gv.rs`); todo preset tem de abrir
     (`tests/presets_cli.rs`). Mantenha os três verdes mentalmente: confira à mão o que eles leem.
   - CLI mexida: teste de módulo pelo crate descartável no scratchpad (`rustc --edition 2024 --test`).

5. **Exemplo novo** em `examples/<nome>/` (`main.rs`, `app.gv`, `app.gss`, `scripts/app.luau`
   quando for em Luau — prefira Luau: é como os apps são escritos).
   - Registre um bloco `[[example]]` **explícito** no `Cargo.toml` (`autoexamples = false`).
   - Segue o `AGENTS.md`: nada de área grande pintada/arredondada, Luau `--!strict`, listas com
     `json.encode(json.array(t))`, todo botão com `on_click` (sem ação ele aparece apagado e o dono
     lê como bug), estilo no `.gss` com nome de papel.
   - `glacier check --strict` e `glacier fmt --check` no diretório do exemplo; `glacier test --layout`
     quando ele desenha algo novo. `cargo build --example <nome>` tem de passar. Rode-o com `WGPU_BACKEND=gl` em background por
     alguns segundos só para ver que carrega sem erro no log; **o visual só o dono confere** (memória
     `visual-so-o-usuario-confere`) — diga no relatório que ficou pendente a captura dele.
   - Linha nova na tabela "Exemplos" do `README.md`.

6. **Documentação — tudo que descreve o motor para alguém**:
   - `crates/glacier-cli/referencia/*.md` — é o manual que os agentes dos apps leem, por
     `glacier docs`: a entrada no tópico do widget (começa em ``**`nome(…)`**``), a função em
     `api.md`/`rede.md`, a armadilha em `armadilhas.md`. Tópico novo entra em `TOPICOS`
     (`src/docs.rs`). O `templates/_comum/AGENTS.md` é só o índice curto: não cresce com feature.
     Confira também os arquivos dos presets (`templates/<preset>/`) que mencionam o assunto.
   - `editors/vscode-gv/`: `NATIVE_TAGS` e os conjuntos de atributos do `extension.js`, a seção em
     `references/glacier-view.md` (é para lá que o Ctrl+Clique vai), a gramática
     `syntaxes/glacier-view.tmLanguage.json` / `glacier-luau.tmLanguage.json` se houver palavra
     nova, o `README.md` da extensão; bump do `version` no `package.json`.
   - `editors/vscode/` (GSS): propriedade ou seletor novo do `.gss` → gramática, `extension.js`,
     README; bump do `package.json`.
   - `README.md` (seção de referência certa + Sumário se criar seção), `docs/BUILTINS.md` /
     `docs/PRIMITIVAS.md` / o doc de tema, `docs/TROUBLESHOOTING.md` se a feature tem um jeito de falhar
     em silêncio.
   - **Índices**: o Sumário do `README.md`, a lista `TOPICOS` do `glacier docs`, a tabela de exemplos e
     a lista de docs no topo do `CLAUDE.md` se nascer doc novo em `docs/`.
   - `CHANGELOG.md`: `## glacier-ui X.Y.Z — AAAA-MM-DD` no topo, o que entrou, e **Quebras** se houver.
   - Plano concluído → status "concluído" e `git mv` para `docs/arquivados/`. `TODO.md`/`CONTINUE.todo`
     atualizados se a entrega fecha algo deles.

7. **CLI, se necessário** (`crates/glacier-cli/`): preset novo ou mudado, campo novo no
   `glacier.jsonc` (esquema estrito em `config.rs`: campo desconhecido é erro — então campo novo
   precisa entrar lá), subcomando/flag nova, `README.md` da CLI. Mudou template, `referencia/`,
   `glacier.d.luau` ou extensão? A CLI **embute** tudo isso: ela precisa de bump e publish mesmo sem
   uma linha de Rust nova.

8. **Bump** — só do que mudou:
   - `glacier-ui` (`Cargo.toml`): feature = *minor* (`0.169.x` → `0.170.0`), correção = *patch*.
   - `glacier-cli` (`crates/glacier-cli/Cargo.toml`): *patch* quando só re-embute motor/templates/
     extensões; *minor* quando ganha comando ou campo. Atualize a dependência dela no `glacier-ui` se
     houver.
   - `glacier-view` / `glacier-gss` (`package.json`): *minor* com tag/propriedade nova, *patch* em
     correção.
   - `glacier-markup` e `glacier-build`: só se mudaram. A lib e o `glacier-build` dependem do
     `glacier-markup`, que é publicado antes dos dois.
   - `cargo update -p glacier-ui -p glacier-cli --offline` (ou um `cargo build`) para o `Cargo.lock`.

9. **Verificação local antes do push**: `cargo fmt --all` (a CI falha com `--check`; foi o motivo
   mais comum de CI vermelha), `cargo clippy --all-targets --all-features -- -D warnings`,
   `RUSTDOCFLAGS=-D\ warnings cargo doc --no-deps --all-features` se mexeu em doc-comment,
   `cargo publish --dry-run -p glacier-ui`.

10. **Commit e push.** Commits em pt, no estilo do histórico:
    `feat: <o que> (0.170.0, cli 0.29.2, ext 0.33.0)` e corpo com o porquê, os exemplos, os testes
    e as docs tocadas; termine com a linha de co-autoria da sessão. `git push`. Depois
    `gh run watch` na run do commit: **CI vermelha = não publica**; conserte, novo commit, espere de
    novo. Se a CI falhar por algo que não é desta entrega e você não souber corrigir, pare e relate.

11. **Publish**, nesta ordem (memória `publicar-cli-sync-extensions`):
    1. `cargo publish -p glacier-ui` (e `glacier-build` antes, se mudou e a lib depende dele);
    2. espere a versão aparecer no índice do crates.io (`curl` da API);
    3. `make publish-cli` — exige árvore limpa, faz o `sync-extensions` (grava o
       `engine-version.txt`), publica com `--allow-dirty` e limpa a cópia. Não rode o sync à mão e
       deixe a cópia para trás: ela **sombreia** `editors/` na build local.
    4. confira as duas versões na API do crates.io.
    Projeto não usa mais tag por versão (a última é `v0.132.0`): não crie.

12. **Instalar nesta máquina**:
    - CLI: `cargo install glacier-cli --force` (o `~/.cargo/bin/glacier` vem antes do `/usr/bin` no
      PATH; o `.deb` pede sudo — não use). Confira com `glacier --version` (mostra a versão da CLI e
      do motor).
    - Extensões: `make reinstall-extensions` (usa o `code`); confira com
      `code --list-extensions --show-versions | grep -i glacier`. Avise que o VS Code aberto precisa
      recarregar a janela.
    - Smoke da CLI publicada: `glacier new -y` de um preset no scratchpad e `glacier check` nele.

13. **Memória**: o que for não-óbvio e durável (decisão de desenho, armadilha nova) vira memória no
    diretório de memória do projeto, com ponteiro no `MEMORY.md`. Não grave o que o código ou o
    CHANGELOG já dizem.

14. **Relatório final** ao dono, curto: o que entrou e em que versões (lib, cli, extensões e
    rustploy-gui), o que foi verificado de verdade (CI verde com o link da run, dry-run, exemplo
    compilou e carregou, `cargo check`/`make test` do rustploy), o que **não** foi (o visual: peça
    para ele rodar `WGPU_BACKEND=gl cargo run --example <nome>` e abrir o rustploy-gui nas telas
    tocadas, e mandar captura), qualquer decisão tomada no lugar dele, commits de outra sessão que
    foram junto no publish, e o que ficou de fora da adoção no rustploy e por quê.

15. **Levar a versão nova para o `rustploy`** (`~/Development/rust/rustploy`, agregador com
    submódulos; o app é o `rustploy-gui`). Toda entrega termina aqui — o motor ganhar o recurso e o
    maior app em cima dele continuar com a solução caseira é exatamente o problema que estes planos
    existem para resolver. Antes de mexer, leia o `AGENTS.md` do agregador (Convenções, a seção
    "glacier-ui: nunca `path`, nunca `[patch]`" e "Publish") e o `docs/indice/INDEX.md`.

    **Esta parte É uma entrega autônoma do rustploy**, não um bump solto: leia
    `~/Development/rust/rustploy/.claude/skills/entrega-autonoma/SKILL.md` inteira e execute o
    pipeline dela **do passo 1 ao 10**, sem pular nenhum, tendo como "feature" a adoção desta versão
    do glacier-ui. A autorização desta skill cobre a dela (commit, push, publish, assinatura com o
    `minisign.pass`, docs no ar, instalação local do app e do daemon). Vale tudo o que ela exige:
    plano em `docs/plano-<assunto>.md` do agregador com a seção "Atualizar um servidor em produção",
    a regra de não quebrar a versão anterior (conferindo a produção pelo MCP, só leitura), os dois
    clientes quando a mudança for de interface, testes que provam, publish completo, docs pt/en,
    índice, notas da versão e relatório. Se ela e os subpassos abaixo divergirem, **vale a dela**;
    os subpassos abaixo são só o que é específico de vir do glacier-ui.
    1. **Estado limpo** nos repos do rustploy (`git status`, `git fetch` nos dois sentidos, nos
       submódulos também). Trabalho alheio não commitado no `rustploy-gui`: não misture com o seu;
       se não der para separar, pare esta parte e relate.
    2. **Subir a dependência** em `rustploy-gui/Cargo.toml` para a versão recém-publicada, **sempre
       do crates.io** (nunca `path`, nunca `[patch.crates-io]`), e `cargo update -p glacier-ui`.
    3. **Consertar o que quebrou.** Se a entrega tem **Quebras** no CHANGELOG, migre todo uso no
       `rustploy-gui` — `.gv`, `.gss`, Luau, Rust: `grep` pelo nome antigo em `views/`, `src/` e
       `assets/`. `glacier fmt --migrate` quando a migração for mecânica. Atributo removido não é
       erro de compilação, é aviso na carga: procure-o à mão.
    4. **Adotar a feature onde ela é o lugar certo.** Procure no `rustploy-gui` a solução caseira
       que a feature substitui (chaves `busy_*` à mão, `json.encode` só para mandar lista à view,
       `== "true"`, widget montado de peças, função Luau reimplementada…) e troque **onde o
       comportamento fica igual ou melhor**. Onde a troca muda o que o usuário vê ou quando algo
       libera/trava (o caso real: `busy_buttons` libera o botão no fim do handler, não no primeiro
       toast), **não troque**: registre no `AGENTS.md` do rustploy e no relatório o motivo, como já
       está feito para o `busy_buttons`. Feature sem uso natural no rustploy: só o bump, e diga isso.
       Escreva no plano (`docs/plano-glacier-<versão>.md` do agregador, curto) o que foi trocado, onde,
       e o que ficou de fora.
    5. **Verificar** com o que o rustploy usa: `cargo check` e `cargo clippy` no `rustploy-gui`,
       `glacier check` nas views, `make lint` e `make test` do agregador e `glacier test` da GUI (aqui
       a regra de não rodar `cargo test` é do glacier-ui; o rustploy pede os testes dele), e a GUI
       num Xvfb com captura quando a tela mudou (memória `rustploy_gui_visual_smoke_xvfb` de lá).
    6. **Documentar** no rustploy: `AGENTS.md` (o mecanismo novo substitui o caseiro — atualize a
       seção que descrevia o antigo), `make index`, `CHANGELOG.md`, e as docs pt/en do
       `rustploy-docs` se o usuário do app vê a diferença.
    7. **Bump, commit, push e publish do `rustploy-gui`** pela seção "Publish" do `AGENTS.md` e o
       `docs/release.md` do rustploy, sem pular nada: bump só do `rustploy-gui` (o daemon não muda por
       causa do glacier), commit e push no submódulo e depois no agregador (ponteiro + `docs/indice/`),
       CI verde, release assinada com o `minisign.pass` pelo método da memória de lá, conferência da
       release. Mudança só interna (bump sem efeito visível)? Ainda assim commit e push; a release
       pode esperar a próxima entrega do rustploy — registre a escolha.
    8. **Instalar o app nesta máquina** pelo daemon local (`rustploy-localhost` → `rpc` com
       `ApplyAppUpdate`), conferir com `dpkg -s rustploy-gui` e avisar que o app aberto só muda
       depois de reaberto. Se o daemon recusar (`forbidden`), **não** contorne: relate.
