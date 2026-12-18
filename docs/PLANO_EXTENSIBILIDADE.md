# Plano: bibliotecas de UI (extensibilidade por markup)

**Estado:** proposta (2026-12-17), revista 2026-12-18. O **bloqueio de sequência
deste plano já não existe**: a 0.187.0 foi commiteada e enviada (`ab08ced`, e a
frente fechada em `c7bbdb4` + 0.187.1), então `Cargo.toml` e `CHANGELOG.md` batem.
Se ela já está no crates.io é o que resta conferir antes de subir a 0.188 — isto é
do `AGENTS.md` do agregador, não deste plano. Este plano mira **0.188.0**.

Nasce de um buraco concreto: hoje quem escreve uma biblioteca de componentes
no GitHub não tem como entregá-la. Não há onde declarar a dependência, não há
como o motor achar os arquivos dela, e os quatro espaços de nomes do motor são
únicos por processo.

**Escopo decidido:** biblioteca é **só markup** — `.gv`, `.gss`, `.luau` e
locales. Sem `impl Component`, sem `AssetSource` de terceiros, sem `ABI`. O
GitHub é o registry; a resolução acontece em **build**, e o resultado é
vendorizado e embutido no binário.

---

## 1. Onde esbarra hoje

Cinco superfícies, cada uma com o ponto exato do código:

**1. Assets** — `Arc<dyn AssetSource>` **um só** por motor (`lib.rs:560`,
`lib.rs:890`). `EmbeddedDirs` já roteia pasta→prefixo (`asset_source.rs:200`),
mas não há cadeia nem namespace.

**2. Nome de tag** — `link(rel = import, as = …)` já chaveia por
`Nome@arquivo` (`lib.rs:7530`), que é seguro; mas um `component(name = …)` no
`resources` do app cai num espaço **único** — "dois iguais, mesmo em telas
diferentes, se sobrescreveriam em silêncio" (`parser.rs:7206`).

**3. Classe `.gss`** — `link(rel = stylesheet)` é **global, sem forma
escopada**; só o bloco `style {}` inline no `.gv` é local ao arquivo
(`parser.rs:2359`, `LINGUAGEM.md:452`).

**4. `require` Luau** — raízes = diretório do script, `lib/`, e o
`GLACIER_LUAU_PATH`: variável de ambiente, só disco, global ao processo
(`luau/mod.rs:3122`).

**5. Locale** — merge plano, `locales[l].extend(plano)` (`i18n.rs:127`): chave
repetida some sem aviso. E `i18n::load_dir` (`i18n.rs:134`) é **de disco**, não
passa pela `AssetSource` — não serve no modo embutido.

Ainda: as ferramentas (`glacier check`, `--tipos`, `fmt`, `test`) **não vivem
na CLI** — a CLI faz `cargo run` com `GLACIER_CHECK=1` (`serve.rs:348`) e é o
motor, dentro do binário do app, que anda a árvore. `ferramentas.rs` inteiro é
funnel de **uma única raiz** (`check(raiz)` :304, `panorama(raiz)` :632,
`tipos_dos_viewmodels(raiz)` :1972, `read_dir` :75).

**Duas coisas que já estão resolvidas e sustentam o plano:**

- **Estado por instância** — `state {}` é por instância desde 0.170
  (`LINGUAGEM.md:312`), e o evento `app.emit` / `Component::on_app_event` da
  0.187 fecha o buraco do "widget com estado colide". A ressalva de
  `builtins/mod.rs:71` ("contexto global único") não vale mais como limite.
- **Ação com dono** — `namespace_action` (`eval.rs:3182`) já prefixa a ação
  pelo componente dono e respeita quem já tem dono. Uma lib chama o que é
  dela sem pedir nada ao motor.

---

## 2. Formato de uma biblioteca

Um repositório git qualquer, com um manifesto na raiz:

```toml
# glacier-lib.toml
name = "ui-kit"                 # vira o namespace
version = "1.2.0"
glacier = ">=0.188"             # motor mínimo: erro claro se o app for velho
components = "components"       # opcional, padrão: a própria raiz
styles = ["styles"]             # folhas da lib (ver 5.4)
locales = "locales"             # locales/<locale>.json
luau = "luau"                   # raiz de require
```

```
ui-kit/
├── glacier-lib.toml
├── components/stat-card/stat-card.component.gv
├── styles/cards.gss
├── locales/pt-BR.json
└── luau/format.luau
```

Nada de `Cargo.toml`, nada de Rust. O autor escreve exatamente como escreve
hoje num projeto glacier — inclusive `href` relativo ao próprio arquivo, que já
resolve assim (`resolve_import_href`, `lib.rs:4427`).

---

## 3. Resolução: `glacier deps` vendoriza

**Declaração** em `glacier.jsonc` — que hoje rejeita campo desconhecido
(`config.rs` valida contra `RAIZ`, `config.rs:74`), então a chave entra no
esquema:

```jsonc
{
  "deps": {
    "ui-kit": "github:algguem/ui-kit@v1.2.0"
  }
}
```

**`glacier deps sync`** resolve a ref, extrai (sem `.git`) para
`.glacier/libs/ui-kit/` e grava `.glacier/glacier.lock`:

```toml
[[lib]]
name = "ui-kit"
source = "github:algguem/ui-kit"
requested = "v1.2.0"
commit = "8f3a1c9…"
```

`.glacier/libs/` e o lock são **commitados**. Consequências queridas: build
reprodutível e offline, a diff do PR mostra linha por linha o que a lib mudou,
e nenhum build precisa de rede. `glacier deps outdated|update|remove` completam
o comando.

Ficar fora de `views/` é de propósito: é assim que `cargo test --test columns`,
`glacier test` (que varre `views/` e `tests/`) e `tools/check-gui.sh` não
tropeçam no código de terceiro — nem tentarem consertá-lo.

**Coerência com a decisão de 2026-10-30.** O `PLANO_SUBSTITUIBILIDADE.md` §5
registra que carga remota de app/tela/asset existia (`HttpAssets` com
ed25519, cache, offline) e foi **removida** por ser execução remota de código.
Este plano não reabre isso: nada é baixado em runtime, o que roda no binário
foi fetchado por um humano, revisado num PR e commitado. É a fronteira do
`npm`/`cargo`, não a de um CDN. Vale escrever essa frase no changelog, porque a
dúvida vai voltar.

---

## 4. Uma costura nova no motor, não cinco

O app declara as libs **uma vez**, e o motor faz os cinco encaixes:

```rust
GlacierDaemon::new()
    .libs(".glacier/libs")      // lê cada glacier-lib.toml pela AssetSource
```

Com isso, `GlacierUI` ganha `libs: Vec<LibDecl>` (nome, namespace, raízes por
tipo) e um `LibsAssets` encadeando `[app, lib1, lib2…]` no lugar do `assets`
solitário. Em **debug** é tudo `DiskAssets` sob o CWD — nada muda. Em
**release**, `embedded.rs` acrescenta uma rota por lib (`embed_dirs!`) e o
`LibsAssets` encadeia as embutidas; um teste lê o `glacier.lock` e exige que
toda lib do lock tenha rota embutida, fechando o buraco do "esqueci de embutir"
(como já faz `resolve_os_assets_referenciados`).

### 4.1 `@` é o prefixo de namespace

`href = "@ui-kit/stat-card.component.gv"` → raiz da lib. Dentro da lib,
`href` relativo continua como sempre. O `@` não aparece em caminho relativo de
projeto existente, então nada quebra, e `chave_de_import` já troca `:` por `_`
(`lib.rs:7530`) — troca `@` do caminho também, para a chave interna continuar
sem separador ambíguo.

No Luau: `require("@ui-kit/format")`, com a raiz de cada lib entrando em
`module_roots` **por API**, não por env var.

### 4.2 Tag registrada com o namespace

Toda tag de lib nasce registrada como `ui_kit__StatCard`. O alias curto é
sempre local e sempre explícito — `as = StatCard` no import, que já é o que o
rustploy-gui faz. Assim `app(imports = global)` deixa de ser perigoso entre
libs, e a regra de override dos builtins (o app vence) continua valendo sem
mudança.

### 4.3 Locales

Mescla **depois** das libs, o app por último, porque `extend` é
last-write-wins (`i18n.rs:127`) — assim o app sempre pode sobrescrever uma
frase de terceiro. Chaves da lib entram sob `ui_kit.`.

Auto-prefixar a chamada de `t("stat-card.title")` que vem de dentro da lib
exige conhecer o namespace do arquivo chamador no Luau e no markup. É
possível (o caminho-base já existe nas duas pontas), mas é o ponto de
maior risco pela menor visibilidade. **Em F3 cobra-se a chave prefixada na
mão e o `glacier check` reclama de chave de lib sem namespace**; o
auto-prefixo fica atrás.

### 4.4 `.gss`: primeiro o escopo, depois o prefixo

Aqui o plano se separa ao meio, porque as duas metades têm custo muito
diferente:

**4.4.a (barato, e vale sozinho)** — `link(rel = stylesheet)` **dentro de um
`component`/`screen`** passa a ser folha daquele arquivo, não global. Hoje o
código diz expressamente que não existe forma escopada de folha vinculada
(`parser.rs:2359`) e manda o autor para o `style {}` inline. A máquina já
existe: `by_component` guarda folhas escopadas por componente, aplicadas depois
das globais (`eval.rs:2295`, `:2372`). Falta só o caminho do arquivo até lá.

Isso resolve a biblioteca **e** resolve um problema que o rustploy-gui já tem:
`views/styles/cards.gss` é global porque "as janelas dos mini-apps usam as
mesmas classes" — um `link` escopado por componente faz o mesmo sem folha
global. Vale como pré-requisito isolado, com exemplo próprio.

**4.4.b (caro) — reescrever uma folha de terceiro.** Se uma lib mantém classes
numa folha só para compartilhá-las entre componentes, o motor precisa, ao
carregar folha de lib, prefixar `.card` → `.ui_kit__card` em **todo** o seletor
(compostos, `>`, descendente, `:not()`, `:is()`, pseudo-estados no último),
`#id`, e só os `--var` **definidos** pela folha — os apenas usados
passam, senão o `var(--border)` do tema do app deixa de funcionar. Os dois
lados têm de casar: o `class = …` dos `.gv` da mesma lib ganha o mesmo
prefixo, para o autor escrever `card` e não `ui_kit__card`.

O custo não é o parser, é o **`var()` pendente nos campos numéricos**
(`stylesheet.rs:158` guarda `spacing: var(--gap)` como texto à parte para
resolver depois) e as folhas dentro de `@media`. É factível, bem delimitado
em `stylesheet.rs`, e só entra depois que a 4.4.a mostrar que a maioria das
libs não precisa dela — que é o que o `stat_card.component.gv` do rustploy já
sugere: estilo junto do componente, `var(--surface)`/`var(--border)` do tema
do lado de fora, folha global só para o que atravessa janelas.

### 4.5 Contexto global: proibido para lib

Uma lib não lê nem escreve chave global do `ctx` — o estado dela é
`state {}` ou ViewModel. Não é regra nova de código: o motor já tem o
detector.
`GLACIER_CHECK_SEM_CTX` (`ferramentas.rs:35`) acusa "toda leitura de `.gv` sem
dono (nem prop, nem `state`, nem campo do ViewModel)". Para lib, isso deixa de
ser flag opcional e passa a ser **obrigatória** no `glacier deps sync`.

### 4.6 Tipos

`glacier check --tipos` anda as raízes de todo `link`/`viewmodel`, então as VMs
da lib entram no `ctx.d.luau` do app (`tipos_dos_viewmodels`,
`ferramentas.rs:1972`) e o editor do **autor da lib** precisa das raízes dela.
Consequência: o `ctx.d.luau` gerado do app passa a mudar quando a lib muda — é
arquivo commitado, então isso aparece no PR, que é onde deve aparecer.

---

## 5. Dogfood: `rustploy-ui`

Sem uma lib de verdade consumida por um app de verdade, o plano é hipótese. A
lib sai do `rustploy-gui` e volta para ele.

Os candidatos são componentes **que não tocam o daemon** — só props e estilo:
`stat_card`, `badge`, `loading_row`, `state_cell`, `tab_button`, `picker_row` e
`window_frame` (os cinco primeiros não têm `.vm.luau`; `window_frame` é
moldura borderless, reutilizável por qualquer app). Os que têm ViewModel e
requisitam `handlers/` (`service_card`, `job_form`, `env_row`, `dotenv_editor`)
ficam no app: são domínio, não biblioteca.

Cada um migra em commit separado, com o `glacier check` e os testesLuau
verdes, e a tela conferida à mão.

---

## 6. Fases e aceitação

Cada fase fecha com **rodar exemplo em janela real**, não com `cargo test`
verde — a convenção do `CLAUDE.md` do motor, que já queimou uma vez
("widget que passa nos testes e aparece vazio").

**F0 — sequência.** Commit e push da 0.187 feitos; o que falta é o **publish**
(conferir o que está no crates.io antes de abrir a 0.188).
*Aceitação:* o `diff` com o registry bate nos dois sentidos e o rustploy-gui
consome a versão nova.

**F1 — `link(rel = stylesheet)` escopado** (4.4.a).
*Aceitação:* exemplo `styles_link_escopado`, duas telas com `.titulo`
diferente lendo cada uma a sua folha, medido em janela real.

**F2 — a costura.** `.libs()`, `LibsAssets`, `@ns/` no `href`, raiz de
`require` por API, tag registrada com namespace.
*Aceitação:* exemplo `biblioteca_local` — lib fora do crate, importada,
renderizada, com hot-reload funcionando em debug e o teste de embutido
passando em release.

**F3 — locales.** Mescla com o app por último, e o `check` de chave sem
namespace.
*Aceitação:* a frase da lib troca pt-BR ↔ en e o app sobrescreve uma delas.

**F4 — a CLI.** `glacier deps sync/outdated/update`, o lock, a chave `deps` no
esquema do `glacier.jsonc`.
*Aceitação:* num repo limpo, `glacier deps sync` do zero e `cargo build` sem
rede.

**F5 — as ferramentas multi-raiz.** `check`, `--tipos`, e `--sem-ctx`
obrigatória para lib.
*Aceitação:* o `glacier check` falha numa lib propositalmente ruim (classe
vazando para o app, `ctx` global) e aponta o arquivo.

**F6 — dogfood.** `rustploy-ui` publicada no GitHub e consumida pelo
rustploy-gui.
*Aceitação:* a GUI abre; `cargo test --no-fail-fast` e `../tools/check-gui.sh`
verdes; cada tela conferida à mão.

**F7 — opcional.** Prefixar folha de lib (4.4.b). Só se F1–F6 mostrarem libs
reais querendo folha global compartilhada.

---

## 7. Riscos

- **Folha global de terceiro (4.4.b)** é a parte com mais superfície de
  engano: seletor composto, `:not()`, `var()` em campo numérico, `@media`. Daí
  a decisão de adiá-la atrás da 4.4.a.
- **Binário cresce** por lib embutida. `docs/MEDICOES.md` já tem o método; a
  linha nova é "tamanho do binário com uma lib de N componentes".
- **`ctx.d.luau` gerado** passa a depender do conteúdo das libs — diff grande
  no PR de update. Aceitável, mas precisa de uma palavra no README.
- **Versão do motor**: a lib declara `glacier = ">=0.188"`, e o 0.x quebra API
  em minor. `deps sync` compara e erra antes de compilar, não no meio.
- **Hot-reload entre libs**: `file_mod_times` é chaveado por caminho, e o
  caminho da lib é estável; nada a fazer, mas entra no teste de F2.
- **Autoria**: o `AGENTS.md` de dentro da lib precisa dizer que texto passa por
  `t()` e que estado é `state`/VM — senão a lib chega e o `check` reclama só
  depois.

## 8. Fora do escopo

- Rust na lib (Component, `AssetSource`, `LuaExtension` de terceiros):
  rejeita ABI, trava de versão do `iced` e auditoria de código nativo. A
  resposta continua sendo a que o §5 do `PLANO_SUBSTITUIBILIDADE.md` já dava:
  `LuaExtension` escrita **pelo app**, componentes em Rust **no app**.
- Carga remota em runtime (reafirmado, §3).
- Registry central, indexação, descoberta. O GitHub é o registry; a lockfile
  é o índice.
- `npm`/empacotar dependências transitivas de lib: uma lib pode depender de
  outra? Não na primeira versão — o `deps` é plano.

## 9. Registro de decisões

- 2026-12-17, escopo: **só markup** (`.gv`/`.gss`/`.luau`/locales). Sem Rust.
- 2026-12-17, distribuição: **`glacier deps` clona o GitHub e vendoriza**, com
  `glacier.jsonc` declarando e `glacier.lock` pinando o commit. Nada em
  runtime.
- 2026-12-17, nomes: **prefixo da lib em tudo**, alias curto explícito
  (`as =`).
- 2026-12-17, ponta: motor + lib de exemplo + **rustploy-gui consumindo**.
- 2026-12-17, `.gss`: separou em duas metades — `link` escopado (F1, barato,
  melhora o motor independente de libs) antes de reescrever folha de terceiro
  (F7, opcional).
