# glacier-cli

A CLI do [glacier-ui](https://crates.io/crates/glacier-ui). Ela existe por um
motivo só: um projeto glacier tem um `Cargo.toml`, um `src/main.rs`, um `.gv`
com cabeçalho, um `.gss`, um `.luaurc` e uma árvore de scripts Luau — e
descobrir essa disposição lendo o README, arquivo por arquivo, é a parte mais
chata de começar.

```bash
cargo install glacier-cli
glacier new
```

O `new` faz um questionário — navegável pelas setas (↑/↓ movem, Enter escolhe;
sem um `stty` no sistema, cai num menu numerado) —, mostra um resumo e **só
então** escreve alguma coisa: até a confirmação final, nada foi criado.

```
glacier new [nome]            cria um projeto — pergunta o resto
glacier serve wasm            compila para o navegador e serve em http://127.0.0.1:8080
glacier serve desktop         roda o app no desktop (`cargo run` na raiz do projeto)
glacier test [arquivo]        roda os testes Luau (`*.test.luau`); -v/-vv/-vvv detalham, -s esconde os logs
glacier preview <arquivo.gv>  desenha uma tela ou um componente num PNG, sem abrir janela
glacier add <dono/repo>       traz uma biblioteca de UI do GitHub para o projeto
glacier deps [sync]           lista as bibliotecas; `sync` baixa as que faltam
glacier install-extensions    só instala as extensões de VS Code
glacier presets               descreve os presets disponíveis
glacier docs [nome]           a referência da lib (tópico, widget ou função)
glacier --version
```

## `glacier.jsonc`

Todo projeto criado leva um `glacier.jsonc` na raiz, com os padrões de `serve` e
`test` — porta, `--release`, `--watch`, features do Cargo, argumentos do app — para
não repeti-los a cada comando. É JSON com comentários (por isso `.jsonc`: o editor
não sublinha os comentários), e o arquivo gerado explica cada campo no próprio
campo.

```jsonc
{
  "serve": { "wasm": { "port": 3000, "watch": true } },
  "configurations": {
    "prod": { "serve": { "wasm": { "release": true, "watch": false } } }
  }
}
```

```bash
glacier serve wasm              # usa a base: porta 3000, com watch
glacier serve wasm -c prod      # a configuração `prod` por cima da base
glacier serve wasm --port 9000  # a flag sempre vence
```

Precedência: **flag › configuração (`-c`) › base do arquivo › padrão da CLI**. O
arquivo é opcional. Um campo que a CLI não conhece, ou de tipo errado, é **erro**
(todos de uma vez), não aviso — ignorar `"prot": 3000` em silêncio seria uma porta
que não mudou sem ninguém saber por quê.

## `add`: bibliotecas de UI do GitHub

```
glacier add usuario/ui-kit.git          a maior tag de versão (sem tags, o branch padrão)
glacier add usuario/ui-kit@v1.2.0       uma tag, um branch ou um commit
glacier deps                            as bibliotecas do projeto e o estado de cada uma
glacier deps sync                       baixa as que faltam, no commit do lock
```

Aceita também a URL do GitHub e a forma `git@github.com:…`. Precisa do `git` instalado;
um repositório privado funciona se o seu `git` já tem acesso a ele por HTTPS. O
repositório tem de ter um `glacier-lib.toml` na raiz, e só o markup (`.gv`, `.gss`,
`.luau`, imagens, fontes, licença) é copiado, para `.glacier/libs/<nome>/`.

O `glacier.jsonc` ganha a entrada em `deps`, sem mexer nos seus comentários, e o commit fica
em `.glacier/glacier.lock`. Commite tudo. `serve`, `test`, `check` e `fmt` baixam o que
faltar antes de compilar; uma falha aí só derruba com `--release`.

## `test`: rodar os testes Luau

```
glacier test                       todos os *.test.luau de views/ e tests/
glacier test tests/itens.test.luau um arquivo
glacier test -t filtrar            só os testes cujo nome contém "filtrar"
glacier test -vv                   nomes + documentação de cada teste
glacier test -svvv                 sem logs; com tempo e stacktrace das falhas
glacier test --aot                 sobre as telas compiladas, como no release
```

Um teste é uma função `test_*`; o comentário `---` acima dela é a documentação:

```lua
--- Filtrar por "API" deixa só o serviço que contém o trecho.
function test_filtrar_deixa_so_o_trecho()
    local tela = component("views/app.gv")
    tela:call("init")
    tela:call("filtrar", "API")
    assert_eq(tela:get("total"), "3")
end
```

| flag | mostra |
|---|---|
| (nenhuma) | uma linha por arquivo; cada falha por inteiro (linha, documentação, obtido/esperado) |
| `-v` | o nome de cada teste |
| `-vv` | + a documentação de cada teste |
| `-vvv` | + o tempo de cada teste e o stacktrace das falhas |
| `-s`, `--silent` | esconde os logs (`print`, `console.*`), que aparecem por padrão |

As letras se combinam (`-svvv`). As asserções, `each`, `setup()` e `tela:missing()` estão
em `glacier docs testes`.

## `preview`: ver uma tela ou um componente

```
glacier preview views/components/cartao.gv --prop titulo=Vendas --size 360x240
glacier preview views/app.gv --screen login
```

Grava um PNG em `target/glacier-preview/` (ou no `-o`) com o estilo do app. Como o `test`, é um
`cargo run` do projeto com uma variável de ambiente: quem desenha é o motor da versão dele, e
salvar um `.gv`, um `.gss` ou um `.luau` não recompila nada. Os scripts do app não rodam, a menos
de `--run`. Os dados de exemplo podem morar em `cartao.preview.json`, ao lado do `.gv`.

`--size 360x640,1280x820 --locale pt-BR,en` grava uma imagem por combinação (glacier-ui 0.196).

`glacier tree`, com as mesmas opções, escreve em texto (ou `--json`) o papel, o nome, o valor e a
ação de cada nó, e o que ficou sem nome ou sem área (glacier-ui 0.196).

Precisa do glacier-ui 0.194 no projeto. As opções estão em `glacier docs previa`.

## `docs`: a referência da lib

```
glacier docs                  os tópicos
glacier docs grid             a entrada de um widget ou função
glacier docs scripts          um tópico inteiro
glacier docs buscar padding   onde um termo aparece
```

A referência vai embutida na CLI: funciona sem rede e descreve a versão do motor
que ela acompanha (avisa quando o `Cargo.toml` do projeto pede outra). O
`AGENTS.md` de um projeto novo é curto e aponta para cá, para que o agente de
código carregue só o que a tarefa pede; o `CLAUDE.md` gerado o importa.

## `check` e `fmt`: as ferramentas da linguagem

Rodam com o motor da versão do app (um `cargo run` do projeto com a variável da
ferramenta), sobre `views/` ou a pasta dada:

- `glacier check` — formas depreciadas, classes órfãs, handler inexistente ou com
  aridade/tipo errado, sombra de nome, import faltando. `--strict` reprova.
  Confere também as bibliotecas de `.glacier/libs/`, no que quebraria ou alcançaria o app
  (`global = true`, tema, `ctx` global, arquivo que falta). Para conferir uma que você
  escreve, com todas as regras: `glacier check ../ui-kit`, de dentro de um app.
- `glacier check --json` — os achados em JSON, sozinhos no `stdout`, cada um com `codigo`,
  `gravidade` e, quando a troca é mecânica, a `correcao`. Precisa do glacier-ui 0.196.
- `glacier check --tipos` — escreve `views/scripts/ctx.d.luau` com o tipo de cada
  chave do `ctx` (o arquivo fechado, sem `[string]: any`, continua fechado);
  `--tipos-check` só confere e falha se estiver desatualizado (para o CI). O
  projeto gerado já nasce com um `.vscode/settings.json` que carrega este arquivo
  e o `glacier.d.luau` no luau-lsp — tipos no editor sem pôr nome nenhum em
  `globals` do `.luaurc`.
- `glacier fmt` — reindenta e quebra a linha acima de 100 colunas; `--migrate`
  reescreve as formas depreciadas (também nos blocos ` ```gv ` de `.md`);
  `--migrate-color` passa à cor do CSS; `--check` só lista.

## Presets

| id | O que é |
|---|---|
| `completo` | Janela sem decoração com titlebar própria, tema + `.gss`, componentes com `props`, navegação, `fetch`, toasts, `@media` |
| `minimo` | Uma tela, um `.gss` e um bloco de script Luau — o menor projeto que ainda mostra a ideia |
| `janelas` | Multi-janela (`open_window`/`broadcast`/`close_window`), ícone de bandeja, instância única, geometria lembrada |
| `rust` | O trait `Component` com estado tipado em Rust, em vez de comportamento em Luau |
| `wasm32` | O mesmo app no desktop e no navegador: `Component` em Rust, `views/` embutida no `.wasm` por `embed_assets!` e uma `web/index.html`. Roda com `glacier serve wasm`, e publica com o `Dockerfile` multi-stage que vem junto |
| `android` | **Experimental.** O app mínimo no desktop e no celular, com `Makefile` e `fazer.bat` que preparam a máquina (Java 17, Android SDK/NDK, alvos Rust, `cargo-apk`) e geram o APK (`setup`, `doctor`, `build`, `release`, `install`, `launch`, `logcat`, emulador). Aponta o `[patch]` para um fork do `iced_winit` com suporte a Android e leva um `ANDROID_TODO.md` com o que do motor ainda não funciona lá (`open_window` como pilha de telas, `rfd`, IME, storage…) |
| `catalogo` | Catálogo navegável de widgets: uma sidebar de categorias, cada tela com dezenas de widgets do motor num exemplo mínimo e vivo, feito para copiar |
| `dashboard` | Painel de KPIs e gráficos que andam sozinhos (`linechart` de série múltipla, `barchart`, `donut`, `gauge`, `sparkline`) via `every(1000)` |
| `formulario` | App de cadastro: `maskedinput`, `spinbox`, `dateedit`, `select`, `buttonbox` + validação em Luau que publica `erro_<campo>` |
| `crud` | Model/view: uma `tableview` ligada a um array do contexto, com Novo/Editar/Excluir por `prompt{}`/`confirm{}` (dados em memória) |

Todos herdam o `.gitignore`, o `.luaurc`, o `.vscode/settings.json`, o
`views/scripts/glacier.d.luau` (os tipos dos globais que o motor injeta) e um
`ctx.d.luau` inicial — os dois para o luau-lsp, que o `settings.json` apresenta —
e a camada de build e empacotamento abaixo.

## Compilar, empacotar e instalar

Todo projeto criado já sai com `Makefile` (Linux) e `fazer.bat` (Windows, onde
não há make), cobrindo os dois sistemas dos dois lados:

| | Makefile | fazer.bat |
|---|---|---|
| compilar | `make build` | `fazer build` |
| **para Windows** | `make windows` (cross-compile via cargo-xwin) | `fazer build` (MSVC nativo) |
| empacotar Windows | `make windows-dist` → `.zip` | `fazer dist` |
| empacotar Linux | `make linux-dist` → `.tar.gz`, `make deb` → `.deb` | — |
| instalar | `make install` (`~/.local`), `make install-sistema` | `fazer instalar` |

O `.exe` sai com `+crt-static`: sem isso ele exige o Visual C++ Redistributable
na máquina de destino e falha com uma caixa de erro que não diz qual DLL faltou.

Os pacotes levam `packaging/{windows,linux}/`: no Windows um `instalar.bat` que
copia para `%LOCALAPPDATA%\Programs` e cria o atalho no menu Iniciar **sem pedir
administrador**; no Linux um `instalar.sh` que instala em `~/.local` (ou
`--sistema` para `/usr/local`) e gera a entrada `.desktop`.

### Por que todo alvo de pacote termina numa conferência

O app lê `views/` em **runtime** — é o que dá o hot-reload. Um pacote sem essa
pasta compila, empacota, instala e abre: numa janela vazia, na máquina de quem
baixou, sem nenhuma mensagem que aponte a causa. Então `conferir-pacote` compara
a contagem de arquivos e falha alto antes de o `.zip` existir.

Pelo mesmo motivo, o que vai para `/usr/bin` (no `.deb`) e para `~/.local/bin`
(no `instalar.sh`) é um **wrapper de três linhas** que faz `cd` para a pasta de
instalação antes de executar. O programa de verdade fica ao lado do `views/`.
Sem isso, rodar o app de qualquer outro diretório o faria procurar os templates
onde eles não estão.

## Opções de `new`

```
-p, --preset <id>       completo | minimo | janelas | rust | wasm32 | catalogo | dashboard | formulario | crud
    --extensions        instala as extensões sem perguntar
    --no-extensions     não instala as extensões
    --git / --no-git    `git init` no projeto criado
    --build / --no-build  `cargo build` ao final
-y, --yes               não pergunta nada: aceita todos os defaults
```

Sem TTY (num pipe, em CI) o questionário é pulado e valem os defaults — e as
extensões **não** são instaladas, porque mexer no editor de alguém não é o que
`new` foi chamado para fazer.

## `serve`: rodar o projeto do diretório atual

`glacier serve` procura o `Cargo.toml` subindo a partir do diretório atual e
roda o app a partir da raiz do projeto. Isso importa porque os caminhos de
`views/` são relativos a ela.

### `glacier serve desktop`

`cargo run` na raiz do projeto. `--release` para o build otimizado,
`--features <lista>`, e `-- <args>` repassa argumentos ao app.

### `glacier serve wasm`

Compila para o navegador e serve, num comando só:

1. confere o target `wasm32-unknown-unknown` (senão mostra o `rustup target add`);
2. abre a porta **antes** de compilar, para não descobrir que ela está ocupada
   depois de minutos de build;
3. `cargo build --release --target wasm32-unknown-unknown`, lendo o caminho do
   `.wasm` pela saída JSON do cargo (respeita `CARGO_TARGET_DIR` e workspaces);
4. confere que o `wasm-bindgen` do `PATH` tem a **mesma versão** do crate
   `wasm-bindgen` no `Cargo.lock`. Com versões diferentes o build passaria e o
   erro só apareceria no console do navegador;
5. `wasm-bindgen --target web --out-name app` em `target/glacier-web/`, mais
   uma cópia de `web/` (a página);
6. serve essa pasta em `127.0.0.1:<porta>` com `Content-Type: application/wasm`
   e `Cache-Control: no-store`, para o navegador nunca rodar o `.wasm` de antes
   do rebuild.

```
--port <n>            porta local (padrão 8080)
--dev                 build de debug (padrão: release)
-w, --watch           recompila a cada mudança e recarrega a página
-F, --features <l>    features do projeto (ex.: web-gpu)
```

### `--watch`: o ciclo de edição no navegador

No navegador **não existe hot-reload**: os `.gv` e `.gss` entram dentro do
`.wasm` pelo `embed_assets!`, então ver uma mudança exige recompilar. O
`--watch` faz esse ciclo sozinho — varre `src/`, `views/`, `web/` e o
`Cargo.toml`, recompila quando algo muda, e a página aberta se recarrega.

```sh
glacier serve wasm --watch
```

- **Varredura de conteúdo (CRC), não `inotify`**: a CLI não tem dependências, e
  o conjunto vigiado é pequeno e escolhido a dedo — nunca `target/`. O CRC é o
  que decide, e não o `mtime`: dois salvamentos do mesmo tamanho dentro da mesma
  marca de tempo passariam batidos num filesystem de granularidade de 1 s.
- **Mudança só em `web/` não recompila**: a página é cópia, não `.wasm`.
- **Erro de compilação não derruba o servidor.** Cada build é montada em
  `target/glacier-web-next/` e só depois toma o lugar de `target/glacier-web/`,
  então a página aberta segue com a última build que funcionou; corrija e salve
  de novo.
- **A recarga é injetada na `index.html` servida**, antes do `</body>` — o
  arquivo do projeto não é tocado. É consulta em laço a `/__glacier/recarregar`
  (meio segundo), não WebSocket: o servidor é uma thread por conexão, e uma
  conexão pendurada por aba custaria mais que um GET de três bytes em
  `127.0.0.1`. Sem `--watch`, nem a rota nem o script existem.

O `.gv` e o `.gss` **no desktop** continuam com hot-reload de verdade (o app lê
`views/` do disco): para iterar em markup e estilo, o caminho mais rápido segue
sendo `glacier serve desktop`, e o navegador para conferir.

O servidor é estático, só escuta em `127.0.0.1` e é std puro, como o resto da
CLI. Serve para desenvolver; para publicar, suba o conteúdo de
`target/glacier-web/` para qualquer servidor de arquivos.

O projeto precisa de uma `web/index.html` que importe `./app.js`. O preset
`wasm32` já vem com ela.

### A imagem de produção

O preset `wasm32` também vem com um `Dockerfile` de dois estágios:

```sh
docker build -t meu-app-web . && docker run --rm -p 8080:80 meu-app-web
```

O primeiro estágio (`rust:1-slim`) instala o target, instala o
`wasm-bindgen-cli` **na versão que o `Cargo.lock` do projeto pede** — a mesma
conferência que o `serve wasm` faz — compila e roda o `wasm-bindgen`. O segundo
(`nginx:alpine-slim`, ~19 MB) recebe só a página, o `app.js` e o `app_bg.wasm`.
O `.wasm` vai sem as seções de nome e de produtor e gravado **apenas** em
`.gz`; o `docker/nginx.conf` tem `gzip_static always` + `gunzip on`, então
ninguém recebe resposta quebrada por isso. Os detalhes — e as duas pegadinhas
da configuração — estão no `README.md` do projeto criado.

## As extensões de VS Code

`glacier install-extensions` instala a **Glacier View** (`.gv`) e a **Glacier
GSS** (`.gss`): realce de sintaxe, mais links clicáveis e ir-para-definição dos
`src`/`href`/ações para os arquivos (e funções) que eles nomeiam.

As duas vêm embutidas neste binário e são empacotadas em `.vsix` na hora, sem
Node nem `vsce` — quem rodou `cargo install` não precisa ter nenhum dos dois.
Editores procurados no `PATH`, nessa ordem: `code`, `code-insiders`, `cursor`,
`codium`, `windsurf`.

## Sem dependências

Este crate não tem nenhuma dependência — nem `clap`, nem `iced`, nem o próprio
`glacier-ui`. É deliberado: a CLI existe para tirar alguém do zero, e um
`cargo install` que leva minutos derrotaria o propósito. O questionário, o zip
do `.vsix` e a escrita dos arquivos são std puro.

## Instalar sem o crates.io (.deb)

Para exercitar a CLI como o usuário final a vê — no `PATH`, longe do `target/`:

```bash
make deb-cli        # constrói em target/debian/ e confere as dependências
make install-cli    # constrói e instala (usa sudo)
make uninstall-cli
```

O pacote é só o binário (~270 KB). O `Depends` sai como `libc6 (>= 2.39)`: o
binário exige `libc.so.6` e `libgcc_s.so.1`, e o `dpkg-shlibdeps` omite o
segundo porque `libgcc-s1` já vem por dependência do `libc6`. Nada de GTK nem
de Node — as extensões vão embutidas e o `.vsix` é montado em tempo de execução.
`make check-deb` falha se o binário ganhar uma dependência nativa fora da glibc.

O piso `>= 2.39` é o da glibc da máquina que compilou (Ubuntu 24.04+ / Debian
13+). Para distribuir mais amplamente, compile num ambiente de glibc mais antiga.

## Desenvolvimento

Os presets vivem em `templates/<id>/` e são embutidos pelo `build.rs`; editar um
arquivo lá recompila a CLI. Dois arquivos ficam ali disfarçados, e a CLI desfaz
o disfarce ao criar o projeto (ver `scaffold::renomear`):

| No template | No projeto criado | Por quê |
|---|---|---|
| `gitignore` | `.gitignore` | com o ponto, ele valeria para o repositório do glacier e esconderia os próprios presets |
| `Cargo.toml.template` | `Cargo.toml` | `cargo package` **pula** todo subdiretório com um `Cargo.toml` — com o nome real, os presets ficariam de fora do `.crate` publicado |

As extensões vêm de `../../editors/` num checkout —
para publicar, `make sync-extensions` copia essa árvore para dentro do crate
(o Cargo não empacota nada de fora dele):

```bash
make publish-cli       # sync-extensions + cargo publish -p glacier-cli
```

Os presets são cobertos por dois testes no crate do motor: `tests/exemplos_gv.rs`
(todo `.gv` parseia) e `tests/presets_cli.rs` (cada preset carrega num
`GlacierUI` de verdade — imports, stylesheets e Luau incluídos).
