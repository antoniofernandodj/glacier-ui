# Plano: bibliotecas de UI (extensibilidade por markup)

**Estado:** F1, F2, F3, F5, F7 e o núcleo da F4 (`glacier add`, `glacier deps sync`,
`glacier_build::sync_deps()`) implementados em 2026-12-22, na 0.193.0; o resto é
proposta. Escrito em 2026-12-17 e revisto em 2026-12-22 contra a 0.192.1.
Como usar e escrever uma: `glacier docs bibliotecas` e a seção *Bibliotecas de UI* do README.

O plano mirava a 0.188.0, que saiu com outro conteúdo (`surface`, `draggable`,
`lazy_import`). Ele não se prende mais a um número: cada fase entra na próxima
*minor* disponível quando ficar pronta. Onde o texto diz `0.X`, leia a versão que
publicar a F2, a primeira que sabe ler uma biblioteca.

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

**1. Assets** — `Arc<dyn AssetSource>` **um só** por motor (`GlacierUI::assets` e
`with_asset_source`, em `lib.rs`). `EmbeddedDirs` já roteia pasta→prefixo (`asset_source.rs`),
mas não há cadeia nem namespace.

**2. Nome de tag** — `link(rel = import, as = …)` já chaveia por
`Nome@arquivo` (`chave_de_import`, em `lib.rs`), que é seguro; mas um `component(name = …)` no
`resources` do app cai num espaço **único** — "dois iguais, mesmo em telas
diferentes, se sobrescreveriam em silêncio" (`parser.rs`).

**3. Classe `.gss`** — `link(rel = stylesheet)` é **global**. Até a F1 não havia
forma escopada; hoje há `scoped = true` (4.4.a).

**4. `require` Luau** — raízes = diretório do script, `lib/`, e o
`GLACIER_LUAU_PATH`: variável de ambiente, só disco, global ao processo
(`module_roots`, em `luau/mod.rs`).

**5. Locale** — merge plano, `locales[l].extend(plano)` (`i18n.rs`): chave
repetida some sem aviso. E `i18n::load_dir` é **de disco**, não
passa pela `AssetSource` — não serve no modo embutido.

Ainda: as ferramentas (`glacier check`, `--tipos`, `fmt`, `test`) **não vivem
na CLI** — a CLI faz `cargo run` com `GLACIER_CHECK=1` (`ferramenta`, em `serve.rs`) e é o
motor, dentro do binário do app, que anda a árvore. `ferramentas.rs` inteiro é
funnel de **uma única raiz** (`check(raiz)`, `panorama(raiz)`,
`tipos_dos_viewmodels(raiz)`).

**Duas coisas que já estão resolvidas e sustentam o plano:**

- **Estado por instância** — `state {}` é por instância desde 0.170
  (`LINGUAGEM.md`), e o evento `app.emit` / `Component::on_app_event` da
  0.187 fecha o buraco do "widget com estado colide". A ressalva de
  `builtins/mod.rs` ("contexto global único") não vale mais como limite.
- **Ação com dono** — `namespace_action` (`eval.rs`) já prefixa a ação
  pelo componente dono e respeita quem já tem dono. Uma lib chama o que é
  dela sem pedir nada ao motor.

---

## 2. Formato de uma biblioteca

Um repositório git qualquer, com um manifesto na raiz:

```toml
# glacier-lib.toml
name = "ui-kit"                 # vira o namespace
version = "1.2.0"
glacier = ">=0.X"               # motor mínimo: erro claro se o app for velho
components = "components"       # opcional, padrão: a própria raiz
styles = "styles"               # folhas de todos os componentes da lib (ver 4.4.b)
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
resolve assim (`resolve_import_href`, em `lib.rs`).

---

## 3. Resolução: `glacier deps` vendoriza

**Declaração** em `glacier.jsonc` — que hoje rejeita campo desconhecido
(`config.rs` valida contra `RAIZ`), então a chave entra no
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
e, com a cópia em dia, nenhum build precisa de rede (3.1). `glacier deps outdated|update|remove` completam
o comando.

Ficar fora de `views/` é de propósito: é assim que `cargo test --test columns`,
`glacier test` (que varre `views/` e `tests/`) e `tools/check-gui.sh` não
tropeçam no código de terceiro — nem tentarem consertá-lo.

**Coerência com a decisão de 2026-10-30.** O `PLANO_SUBSTITUIBILIDADE.md` §5
registra que carga remota de app/tela/asset existia (`HttpAssets` com
ed25519, cache, offline) e foi **removida** por ser execução remota de código.
Este plano não reabre isso: nada é baixado em runtime, o que roda no binário
foi baixado no build ou por comando, revisado num PR e commitado. É a fronteira do
`npm`/`cargo`, não a de um CDN. Vale escrever essa frase no changelog, porque a
dúvida vai voltar.

### 3.1 O sync automático no build

Quem só quer escrever e executar não deve precisar lembrar de um comando, nem ver
o app deixar de compilar porque a rede caiu. O `build.rs` do app chama o sync, e uma
falha dele **não derruba o build de desenvolvimento**:

```rust
// build.rs
fn main() {
    glacier_build::sync_deps();
}
```

Os presets ainda não nascem com isso: dependem da publicação do `glacier-deps` e do
`glacier-build` novo. Até lá quem cobre um projeto novo é a CLI, que faz o mesmo sync antes
de `serve`, `test`, `check` e `fmt`.

| Situação | O que o build faz |
|---|---|
| `deps`, lock e `.glacier/libs/` batem | nada; nem toca na rede (o caso comum) |
| `deps` mudou, há rede | baixa, grava a pasta e o lock |
| deu erro e há uma cópia anterior | avisa (`cargo:warning`) e usa a anterior |
| deu erro e a lib nunca foi baixada | avisa, cria a pasta vazia e segue |
| build de release com lib faltando | **erro** |

- **O último caso é a exceção.** Em desenvolvimento, ignorar custa um aviso; num
  release, entregaria um binário sem os componentes. Se a cópia existe e bate com o
  lock, o release também não toca na rede.
- **Lib ausente aparece na tela.** Ignorar o erro só no build empurraria a falha para a
  carga: a tag seria `UnknownComponent` e a janela não abriria. Em debug, o motor põe no
  lugar da tag um aviso visível (`ui-kit não foi baixada — rode glacier deps sync`) e o
  resto do app funciona. Isso é da F2, porque depende de ele saber quais libs foram
  declaradas.
- **"Em dia" é conferido na pasta, não só no lock.** Cada cópia guarda o commit de onde
  saiu (`.glacier-commit`). Se um `git pull` trouxe o lock novo e a pasta ficou velha, o build
  baixa de novo; se os três batem, só lê o disco. Uma versão mais nova no GitHub não conta
  como desatualizada: saber disso pediria rede em todo build.
- **O sync automático nunca atualiza versão.** Com o lock presente, baixa o commit do
  lock, mesmo que a tag tenha sido movida. Só repetir o `glacier add` troca o commit.
- **Não pode travar.** `git` sem prompt (`GIT_TERMINAL_PROMPT=0`) e com prazo curto,
  porque o rust-analyzer também roda o `build.rs`. Depois de uma falha, espera alguns
  minutos antes de tentar de novo, para não atrasar cada build offline.
- **Troca atômica.** Baixa numa pasta temporária e renomeia no fim; uma queda no meio não
  deixa meia biblioteca. Um lock de arquivo evita que dois builds escrevam juntos.
- **Não escreve no fonte** em `cargo package`/`publish`/`install` nem em CI: lá, só
  confere. O cargo recusa um pacote cujo `build.rs` altera os fontes.
- **Um código só.** A resolução fica num crate pequeno, `glacier-deps`, usado pela CLI e
  pelo `glacier-build`; a CLI não deve herdar as dependências de imagem deste.

Isto não muda a fronteira de segurança descrita acima: o download é no build, de um
commit fixado, e a cópia continua commitada e revisável.

---

## 4. Uma costura nova no motor, não cinco

> **O que a F2 construiu difere do desenho abaixo** (2026-12-22):
> - **Nada é listado na abertura.** `@nome/…` é resolvido quando aparece
>   (`src/bibliotecas.rs`), pelo mesmo `AssetSource` do app. Não há `LibsAssets`, e a
>   raiz (`.glacier/libs`) já é o padrão; `.libs()` só serve para trocá-la, e vale para o
>   processo inteiro.
> - **Uma rota só no release**, `".glacier/libs/"`, em vez de uma por lib.
> - **Tag de lib é um import local** (chave interna `X@arquivo`), não `ui_kit__X`.
> - **A chave `styles` do manifesto não existe**: a folha é do componente que a declara.
>
> Limites conhecidos: uma imagem com `src = "@lib/…"` não é resolvida; `dialog` e
> `lazy_import` dentro de uma lib ainda registram nome global; o alias do `.luaurc`, para o
> editor seguir o `require`, é manual.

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
— troca `@` do caminho também, para a chave interna continuar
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

*Feito na F3.* O catálogo de cada lib fica **à parte** do catálogo do app, sob o nome
dela: `t("ui-kit.salvar")`, o mesmo nome do `@ui-kit/…` (o desenho original usava `ui_kit.`).
O app sobrescreve com `{"ui-kit": {"salvar": "…"}}` no catálogo dele, sem depender da ordem
de carga, que com libs resolvidas sob demanda não existe. O idioma vem antes da origem: a
frase da lib em inglês ganha da que o app só trocou em português.

As locales que o app oferece (`__locales`) são as dele; os idiomas a mais de uma lib não
aparecem no seletor de idioma. Só num app sem catálogo nenhum valem as das libs.

Auto-prefixar a chamada de `t("stat-card.title")` que vem de dentro da lib
exige conhecer o namespace do arquivo chamador no Luau e no markup. É
possível (o caminho-base já existe nas duas pontas), mas é o ponto de
maior risco pela menor visibilidade. **Em F3 cobra-se a chave prefixada na
mão e o `glacier check` reclama de chave de lib sem namespace**; o
auto-prefixo fica atrás.

### 4.4 `.gss`: primeiro o escopo, depois o prefixo

Aqui o plano se separa ao meio, porque as duas metades têm custo muito
diferente:

**4.4.a (feito, F1)** — `link(rel = stylesheet, …, scoped = true)` é folha só do
componente ou da tela que o declarou, com o `href` ao lado do próprio `.gv`. A sintaxe
está em `LINGUAGEM.md`; o exemplo, em `examples/estilos_escopados`.

A primeira versão deste plano queria que **todo** `link` dentro de um
`component`/`screen` virasse local. Não serve: os presets e os apps carregam o `app.gss`
no `resources` da tela e contam com ele nos componentes importados, que perderiam o
estilo em silêncio. Por isso é opt-in. Para os arquivos **de uma lib**, que ainda não
existem, a F2 pode inverter o padrão: `link` de lib nasce escopado, e `global` é erro.

Limite conhecido, igual ao do `style {}`: a folha é do arquivo, mas não alcança um
`component(name = X)` declarado dentro dele, que tem escopo próprio.

**4.4.b (feito, F7) — a folha comum da lib, por escopo e não por prefixo.** Os `.gss` da
pasta `styles` do manifesto entram, em ordem alfabética, entre as folhas globais do app e as do
próprio componente, em todo componente da lib (inclusive os `component(name = X)`). É o que o
prefixo daria, e nada é reescrito: seletor composto, `@media`, `var()` numérico e classe
montada na hora (`"state-cell--@kind"`), que um prefixo não alcançaria, já funcionam. O
`:root` de uma lib é só o padrão: o token de mesmo nome do app manda, e é assim que se troca
a paleta. O que não muda: uma classe global do app continua alcançando a lib (o app ajusta
`.ws .stat-card`); onde as duas declaram a mesma propriedade, vale a da lib.

O desenho antigo, que não foi preciso: se uma lib mantém classes
numa folha só para compartilhá-las entre componentes, o motor precisa, ao
carregar folha de lib, prefixar `.card` → `.ui_kit__card` em **todo** o seletor
(compostos, `>`, descendente, `:not()`, `:is()`, pseudo-estados no último),
`#id`, e só os `--var` **definidos** pela folha — os apenas usados
passam, senão o `var(--border)` do tema do app deixa de funcionar. Os dois
lados têm de casar: o `class = …` dos `.gv` da mesma lib ganha o mesmo
prefixo, para o autor escrever `card` e não `ui_kit__card`.

O custo não é o parser, é o **`var()` pendente nos campos numéricos**
(`StyleRule::pendentes` guarda `spacing: var(--gap)` como texto à parte para
resolver depois) e as folhas dentro de `@media`. É factível, bem delimitado
em `stylesheet.rs`, e só entra depois que a 4.4.a mostrar que a maioria das
libs não precisa dela — que é o que o `stat_card.component.gv` do rustploy já
sugere: estilo junto do componente, `var(--surface)`/`var(--border)` do tema
do lado de fora, folha global só para o que atravessa janelas.

### 4.5 Contexto global: proibido para lib

Uma lib não lê nem escreve chave global do `ctx` — o estado dela é
`state {}` ou ViewModel. Não é regra nova de código: o motor já tem o
detector.
`GLACIER_CHECK_SEM_CTX` (`ferramentas.rs`) acusa "toda leitura de `.gv` sem
dono (nem prop, nem `state`, nem campo do ViewModel)". Para lib, isso deixa de
ser flag opcional e é **sempre ligada**.

*Feito na F5*, no `glacier check` e não no `deps sync`: o `sync` é só `std` e roda no
`build.rs`, sem o motor que lê `.gv`. Num script, `ctx.x` só passa quando `x` é `prop` ou
`state` do `.gv` que o declara, porque aí é a instância.

### 4.6 Tipos

`glacier check --tipos` anda as raízes de todo `link`/`viewmodel`, então as VMs
da lib entram no `ctx.d.luau` do app (`tipos_dos_viewmodels`) e o editor do **autor da lib** precisa das raízes dela.
Consequência: o `ctx.d.luau` gerado do app passa a mudar quando a lib muda — é
arquivo commitado, então isso aparece no PR, que é onde deve aparecer.

*Feito na F5.* O tipo sai com o nome que tem no repositório da lib (o caminho a partir da
raiz dela), que é o que os `.vm.luau` dela anotam. Num nome repetido vale o do app. As chaves
do `ctx` da lib não entram: ela não tem nenhuma.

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

**F0 — sequência.** Superada: a 0.187 e as seguintes já saíram. Antes de publicar
qualquer fase, conferir se o `Cargo.toml` não está atrás do crates.io.

**F1 — `link(rel = stylesheet, scoped = true)`** (4.4.a). *Feita em 2026-12-22.*
*Aceitação:* exemplo `estilos_escopados`, dois componentes com `.titulo` diferente
lendo cada um a sua folha.

**F2 — a costura.** `@nome/` no `href` e no `require`, `.libs()`, isolamento da lib
(seção 4). *Feita em 2026-12-22.*
*Aceitação:* exemplo `biblioteca` — lib fora do crate, importada,
renderizada, com hot-reload funcionando em debug e o teste de embutido
passando em release. Com a pasta da lib apagada, o exemplo ainda abre em debug e
mostra o aviso no lugar da tag.

**F3 — locales.** Catálogo por lib com o app na frente (4.3), e o `check` de chave sem
o nome da lib, ou que não existe no catálogo dela. *Feita em 2026-12-22.*
*Aceitação:* exemplo `biblioteca`; a frase da lib troca pt-BR ↔ en e o app sobrescreve uma delas.

**F4 — a CLI e o build.** O crate `glacier-deps`, `glacier deps
sync/outdated/update/remove`, o lock, a chave `deps` no esquema do `glacier.jsonc`
e o `glacier_build::sync_deps()` (3.1). *Feito em 2026-12-22, com o `glacier add
dono/repo.git` no lugar de editar o `deps` à mão. Faltam `outdated`, `update` e `remove`
(hoje, repetir o `add` atualiza) e o `sync_deps()` nos presets.*
*Aceitação:* num repo limpo, `cargo build` sozinho baixa a lib; sem rede e com a
cópia, compila sem aviso; sem rede e sem a cópia, debug compila com aviso e release
falha dizendo o nome da lib.

**F5 — as ferramentas multi-raiz.** `check`, `--tipos`, e `--sem-ctx`
obrigatória para lib. *Feita em 2026-12-22* (teste: `tests/bibliotecas_check.rs`). O `check`
do app só acusa, numa lib, o que quebra ou alcança o app; classe órfã e afins ficam para o autor,
que roda o `check` na pasta dela. O `fmt` não entra na cópia. O app de demonstração dentro do
repositório da lib (pasta com `Cargo.toml`) não conta como parte dela, nem é copiado.
*Aceitação:* o `glacier check` falha numa lib propositalmente ruim (classe
vazando para o app, `ctx` global) e aponta o arquivo.

**F6 — dogfood.** `rustploy-ui` publicada no GitHub e consumida pelo
rustploy-gui.
*Aceitação:* a GUI abre; `cargo test --no-fail-fast` e `../tools/check-gui.sh`
verdes; cada tela conferida à mão.
*Em andamento (2026-12-22):* a biblioteca e a migração da GUI estão prontas num branch, com os
testes e o `check-gui.sh` verdes contra o motor local. Falta
publicar o motor, subir a versão na GUI e conferir as telas com um daemon.

**F7 — a folha comum da lib** (4.4.b). *Feita em 2026-12-22*, por escopo em vez de prefixo.
Quem a usa é a `rustploy-ui`: a paleta padrão dela mora num arquivo só.

---

## 7. Riscos

- **Folha global de terceiro (4.4.b)**: o risco era reescrever seletor. A F7 não reescreve
  nada, então ele não existe mais.
- **Binário cresce** por lib embutida. `docs/MEDICOES.md` já tem o método; a
  linha nova é "tamanho do binário com uma lib de N componentes".
- **`ctx.d.luau` gerado** passa a depender do conteúdo das libs — diff grande
  no PR de update. Aceitável, mas precisa de uma palavra no README.
- **Versão do motor**: a lib declara `glacier = ">=0.X"`, e o 0.x quebra API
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
- 2026-12-22, folha escopada: **opt-in por `scoped = true`**, não pela posição do
  `link` (4.4.a).
- 2026-12-22, sync: **automático no `build.rs` e tolerante a erro em
  desenvolvimento** (pedido do dono). No release, lib faltando ou em versão diferente da declarada
  **derruba o build** (confirmado por ele).
- 2026-12-22, `glacier add dono/repo.git` (pedido do dono): sem referência, usa a maior tag
  `x.y.z` e escreve a tag em `deps`; sem tags, o branch padrão, com o commit no lock.
- 2026-12-22, folha comum (F7): **camada de escopo, não prefixo**, e o `:root` da lib como
  padrão que o app troca (4.4.b).
