## Todas as funções da camada Luau

Tudo abaixo é **global** — não há `import`. Os tipos vivem em
`views/scripts/glacier.d.luau` (só o luau-lsp lê; o motor ignora anotações).

A distinção que organiza a lista: **suspende** quer dizer que o motor pausa a
corrotina e a retoma com a resposta — o código fica síncrono e a janela continua
viva. As demais cedem um pedido e retomam na hora.

| suspendem | não suspendem |
|---|---|
| `fetch`, `confirm`, `prompt`, `pick_color`, `open_dialog`, `open_file`, `open_files`, `save_file`, `pick_folder` | todo o resto |

### JSON

```lua
local t = json.decode(res.body)            -- string -> tabela
local s = json.encode(t)                   -- tabela -> string
vm.itens = json.array(lista)          -- marca como ARRAY
```

`json.array(t)` resolve a ambiguidade da tabela vazia: sem ele,
`json.encode({})` produz `{}` (objeto) e o widget de coleção não acha itens.
Tabelas vindas de `json.decode` já vêm marcadas.

### Data e hora

Aritmética sobre strings ISO — o formato que `dateedit`/`timeedit`/
`datetimeedit` gravam. Tudo devolve `nil` se a entrada não for ISO válida,
inclusive uma data que não existe (31/02).

```lua
date.today()            -- "2026-09-09"
date.now(true)          -- "2026-09-09 14:35:02"  (com segundos)
date.time()             -- "14:35"

date.parse(iso)         -- { year, month, day, hour, min, sec }
date.valid(iso)         -- boolean
date.weekday(iso)       -- 1 = domingo
date.date_of(iso)       -- só a parte da data
date.time_of(iso)       -- só a parte da hora
date.days_in_month(2026, 2)

date.compare(a, b)      -- -1/0/1 pelo INSTANTE, não pelo texto
date.is_before(a, b)    date.is_after(a, b)

date.add(iso, { months = 1, days = -3 })  -- devolve na MESMA forma da entrada
date.diff(a, b)                            -- em dias de calendário
date.diff_seconds(a, b)

date.format(iso, "DD/MM/YYYY HH:mm")       -- tokens YYYY YY MM DD HH mm SS
date.epoch(iso)         date.from_epoch(s, utc?)
date.to_local(iso)      date.to_utc(iso)
```

Duas coisas que economizam depuração: `add` anda pelo **calendário** (31/01 + 1
mês = 28/02, não 03/03), e `compare` funciona entre formas diferentes
(`"2026-09-10 08:00"` vs. `"2026-09-10"`) porque compara o instante.

### O resto

```lua
viewport()                              -- { width, height } da janela agora
media.width                             -- o mesmo viewport, em px lógicos
media.height
media.platform                          -- "desktop" | "web" | "android"
media.is("mobile")                      -- a faixa do `@breakpoints` do .gss
media.breakpoints                       -- {{ name, min, max? }, …} na ordem da folha
append_textarea("meus_logs", linha)     -- acrescenta ao `textarea` ligado à chave
print("depurando", valor)               -- vai para o terminal
```

`media` é a mesma fonte do `@media` do `.gv` e do `@breakpoints` do `.gss` — um
handler que precisa decidir pelo tamanho (abrir gaveta × painel) lê daqui, não de uma
constante copiada. Só leitura. Não há `media.portrait`: derive de
`media.height > media.width`. Nome de breakpoint não declarado é `false`.

`append_textarea` é **incremental**: o motor insere no fim do buffer em vez de
recriá-lo, então o scroll é preservado e o custo é do texto novo, não do
conteúdo todo. É o que torna um log vivo viável — reescrever um campo com o log inteiro
inteiro a cada linha faria a área pular para o topo.

### Avisos

#### `toast(opts | "mensagem")`

Efêmero, desenhado **dentro** da janela.

```lua
toast("Salvo")                                          -- kind "info"
toast({ message = "Falhou", kind = "error", title = "Rede" })
```
`kind`: `info` (default), `success`, `warning`, `error`.

#### `notify(opts | "mensagem")`

Notificação **do sistema operacional** — aparece mesmo com o app minimizado.

```lua
notify({ title = "Backup", body = "Terminou", icon = "drive-harddisk" })
```
Mais `app_name`, útil quando o desktop filtra por identidade do app.

#### `copy(texto)`

Copia para a área de transferência. Aceita qualquer valor, e não diz se deu
certo: avise com um `toast`. Do markup, `on_click = "clipboard:{chave}"` copia o
valor de uma chave sem script.

```lua
copy(item.url)
toast("Endereço copiado")
```

#### `console.*` — log para o TERMINAL

`toast`/`notify` são para o **usuário**; `console.*` é para **você**, no
`stdout` do processo (o mesmo lugar do `print`), com cor ANSI, glifo, rótulo e
hora. Os erros de runtime do motor já saem sozinhos no `stderr` — o `console`
não os substitui, é o seu log.

```lua
console.log("carregou", n_itens, { origem = "cache" })   -- vários args; tabela é inspecionada
console.info("igual ao log")
console.warn("cache velho, revalidando")
console.error("deu ruim:", res.error)
console.debug("passo interno")                            -- escondido no nível default
console.table(res.json)                                   -- lista de objetos → grade
```

| método | nível | cor |
|---|---|---|
| `console.debug(...)` | `debug` (0) | cinza |
| `console.log` / `console.info(...)` | `info` (1) | ciano |
| `console.warn(...)` | `warn` (2) | amarelo |
| `console.error(...)` | `error` (3) | vermelho |
| `console.table(rows, columns?)` | `info` | grade `┌─┬─┐`, cabeçalho em negrito |

**Filtro de nível** — só o que for `>=` ao nível configurado imprime:

```lua
console.set_level("warn")        -- daqui pra frente, só warn e error
console.set_level("silent")      -- cala tudo, inclusive error
```

**`console.config(opts)`** — mexe só no que vier, e devolve o próprio `console`:

| opção | default | o que faz |
|---|---|---|
| `level` | `"info"` | `"debug"`/`"info"`(`"log"`)/`"warn"`/`"error"`/`"silent"`, ou `0`–`4` |
| `color` | `true` | `false` tira os códigos ANSI (para um log que vai a arquivo) |
| `timestamp` | `true` | o `HH:MM:SS` no começo da linha |
| `label` | `true` | o glifo + `INFO`/`WARN`/… |
| `prefix` | `""` | texto (em magenta) antes de tudo — bom para marcar o módulo/serviço |

```lua
console.config({ prefix = "[api]", timestamp = false })
```

**`console.table`**: `rows` é uma lista de tabelas (uma linha cada) ou de
escalares (viram a coluna `valor`). `columns` opcional escolhe e ordena as
chaves; sem ele, a união das chaves na ordem em que aparecem. A primeira coluna
é sempre `(índice)` — a chave/posição da linha.

### Internacionalização (i18n)

No **markup**, uma chamada dentro de `{…}`: `{t("titulo")}`, `{t("ola", nome=usuario)}`,
`{t("itens", n=contagem)}` (plural), `{num(preco, 2)}` e `{date(quando)}`. Quando o texto
é **só** a tradução, a forma curta dispensa aspas e chaves: `text(t("titulo"))`,
`button(t("svc.nome", nome = @n))`. Dentro de um texto composto, a chamada continua
entre `{…}` com aspas simples por dentro: `text("Olá, {t('usuario')}")`. Nome sem
aspas é uma **chave do contexto** (`n=contagem` lê `contagem`); com aspas ou número é
literal.

**O motor não traduz nada sozinho:** você escreve um JSON por idioma e ele só troca a chave
pelo texto. `locales/pt-BR.json`: `{ "titulo": "Painel", "itens": { "one": "{n} item",
"other": "{n} itens" } }` (um objeto cujas chaves são todas `zero|one|two|few|many|other` é
plural; qualquer outro objeto agrupa: `menu.abrir`). Chave ausente: aparece a própria chave
e o stderr avisa.

A **locale ativa é a chave `__locale`** do contexto — escrevê-la troca o idioma ao vivo, sem
reiniciar. Com catálogo carregado o motor a semeia com a do sistema (ou a padrão) e semeia
`__locales` (lista JSON das disponíveis, para um `combo(items = __locales)`).

```lua
i18n.set_locale("en")              -- troca ao vivo; aceita `pt` e acha `pt-br`
i18n.locale()                      -- "pt-br"
i18n.t("itens", { n = 3 })         -- "3 itens"   (também {nome = ...} para {nome} na mensagem)
i18n.tr("Remover tag?")            -- a chave é o próprio texto; sem entrada, devolve o texto, sem aviso
i18n.num(1234.5, 2)                -- "1.234,50" em pt-BR, "1,234.50" em en
i18n.date("2026-10-31")            -- "31/10/2026" / "10/31/2026" (segundos Unix também vale; UTC)
i18n.available()                   -- { "en", "pt-br" }
i18n.load("es", json_texto)        -- carrega um catálogo em tempo de execução
```

Com `i18n.tr` o texto do código é a chave do catálogo
(`{ "Remover tag?": "Remove tag?" }`), e a frase continua legível no script. Com
um número no meio: `string.format(i18n.tr("%d arquivo(s)"), n)`.

Uma biblioteca de UI traz as traduções dela, sob o nome dela: `t("ui-kit.periodo")`. Para trocar
uma frase, ponha `{ "ui-kit": { "periodo": "…" } }` no catálogo do app.

O que o script monta (plural com argumento, número, data) **não se reavalia sozinho** ao trocar
a locale — recalcule as chaves no handler que troca o idioma (`atualizar()`); o que está no
markup com `{t(…)}` se reavalia sozinho. Plural: regras do CLDR para pt, fr, en, de, es, it, ru,
uk, pl, ar, ja, zh, ko…; os demais caem na do inglês. **Não há** RTL espelhado (o texto em
árabe sai certo dentro da linha, mas o layout não inverte), nem dígitos locais, hora ou moeda.
Ver `docs/I18N.md` do repositório do glacier-ui.

### Áudio

O global `audio` controla um `audio(name = "…")` pelo nome (precisa da feature `audio`):

```lua
audio.play("musica")   audio.pause("musica")   audio.toggle("musica")   audio.stop("musica")
audio.seek("musica", 30.5)         -- segundos
audio.volume("musica", 0.5)
audio.position("musica")           -- segundos
audio.duration("musica")           -- número ou nil (o formato pode não informar)
audio.playing("musica")            -- boolean
audio.error("musica")              -- string ou nil
audio.available()                  -- false se a feature `audio` está desligada
```

O estado vem de uma thread própria do áudio, então `audio.position` é um retrato de até
~50 ms atrás. `on_ended`/`on_error` do `audio` chegam como ações comuns. Ver `docs/AUDIO.md`.

### Vídeo

O global `video` controla um `video(name = "…")` pelo nome (precisa da feature `video`):

```lua
video.play("filme")   video.pause("filme")   video.toggle("filme")   video.stop("filme")
video.seek("filme", 90)                          -- segundos
video.seek("filme", -5, { relative = true })     -- a partir de onde está
video.set("filme", { volume = 0.8, speed = 1.5, muted = false, loop = true, subtitle_delay = 0.3 })
video.set("filme", { subtitle_encoding = "windows-1251" }) -- da legenda ligada; "auto" descobre
video.select("filme", "subtitles", faixa.id)     -- "audio" | "subtitles" | "video"; nil desliga
video.add_subtitle("filme", caminho, { title = "Português", lang = "pt" })  -- e encoding, select
video.subtitle_delay_by("filme", 0.1)            -- soma ao atraso da legenda
video.volume_by("filme", 0.05)                   -- soma ao volume
video.speed_by("filme", 1)                       -- um degrau de velocidade
video.next_audio("filme")   video.toggle_subtitles("filme")
video.state("filme")                             -- VideoState; "idle" se ainda não abriu
video.tracks("filme")                            -- VideoTracks
local ok, motivo = video.available()             -- false e o que falta (a feature ou a libmpv)
```

Um campo que o `video.set` não conhece é erro. Comando para um nome que não está na tela não faz
nada, e avisa uma vez no terminal. Para guardar onde parou, leia `vm.tocando.position` e devolva
no `start` da próxima vez.

### Navegação e janelas

```lua
navigate("sobre")        -- troca a tela desta janela
navigate_back()          -- volta uma no histórico (Backspace, Alt+← e o botão "voltar" do mouse também)
set_style("escuro")      -- troca o estilo (um `link(rel = style)` ou um builtin)

open_window("views/detalhe.gv")
open_window({ file = "views/detalhe.gv", title = "Detalhe", width = 400, height = 300 })
open_window({ component = "perfil", title = "Perfil" })   -- já registrado
open_window("ajustes", { size = "420 300", decorations = false })  -- uma tela do `app`, sem moldura

broadcast("item_criado", { id = "42", nome = "api" })     -- para as OUTRAS janelas
app.emit("fechar_painel", { id = "42" })                  -- para ESTA janela
close_window()                                            -- fecha a própria
minimize_window()   restore_window()                      -- a própria janela
toggle_minimize_window()                                  -- minimiza ou restaura a própria
fullscreen_window(true)                                   -- tela cheia; false sai, sem nada alterna
```

O `data` de `open_window` semeia a janela nova **antes** de ela montar. Cada janela tem os seus
stores, então a chave é a do campo do store: `store.<nome>.<campo>`.

```luau
open_window("detalhe", { size = "420 300", data = { ["store.sessao.usuario"] = Stores.sessao.usuario } })
```

As três agem sobre a janela de quem chama. Para outra (uma barra de tarefas
dentro do app), mande um `broadcast` e chame a função no `on_broadcast` dela. No
Wayland o sistema não diz se a janela está minimizada: vale o que o app pediu, e
depois de minimizada por fora o primeiro `toggle_minimize_window()` não faz efeito
visível. No Android, minimizar leva o app ao segundo plano.

A `fullscreen_window()` também é da própria janela, e a tela lê `@glacier_window_fullscreen` para
esconder as barras. Dê sempre uma tecla de saída: `shortcut(key = escape, on_press =
window.exit_fullscreen())`.

```lua
local ok, message = import_component("Relatorio")  -- carrega um `lazy_import` (suspende)
import_component("views/relatorio.gv", "Relatorio") -- pelo caminho, sem declaração
unload_component("Relatorio")                      -- solta markup, estilos e VM
```

`broadcast` **não** volta para quem enviou; ele cai no `on_broadcast(evento,
carga)` de cada outra janela. Uma tabela vira JSON na ida e chega decodificada
do outro lado. O par `broadcast` + `close_window` é como uma janela auxiliar
(um formulário) avisa e se dispensa.

**Estado de instância do lado de fora: `app.emit`.** Um `state { … }` é da
instância, e um handler global não escreve nele — a ponte é o evento, em que **quem
tem o estado escuta**: um nó do componente declara `on_app_event = fechar()`, e o
script de quem quer mexer nele faz `app.emit("fechar")`. O pai não precisa conhecer
as chaves internas do filho, e o filho decide o que aceita. Só escuta quem está no
ramo avaliado, e todas as instâncias que declaram a ação recebem. Com payload, ele
chega como o `value` da ação. Um script que prefira o gancho define
`function on_app_event(evento, carga)` — é o mesmo caminho do `on_broadcast`, e quem
só tem `on_broadcast` continua a receber. Em Rust, `Component::on_app_event`.

`decorations = false` abre a filha sem a moldura do sistema, para uma titlebar
própria com `window:drag`/`window:close`. Em Rust,
`WindowSpec::decorations(bool)`. A moldura de uma filha não precisa mais de um
`.child_window(…)`.

#### Ciclo de vida

**Ganchos de nome fixo** — funções globais opcionais; o motor as chama, você só
as define:

| gancho | quando | observação |
|---|---|---|
| `init()` | uma vez, quando a tela monta | é o único que roda na tela **inicial** |
| `on_enter()` | a navegação **chega** a esta tela | depois da troca; não roda na tela inicial |
| `on_leave()` | a navegação **sai** desta tela | antes da troca (ainda é a tela atual); depois dele o motor fecha os streams `scope = "screen"` |
| `on_back()` | Backspace, `Alt+←`, o botão "voltar" do mouse ou o do Android, com a pilha de telas **vazia** | para apps de tela única, que guardam o caminho num store; com histórico o motor volta sozinho e o gancho não roda. Devolva `false` quando não houver nada para fechar: no Android, o app vai para o segundo plano |
| `on_destroy()` | a janela é fechada de verdade | só a tela atual; o que se grava já não é desenhado, mas `fetch` ainda vale; não roda ao recolher a janela principal para a bandeja |
| `on_broadcast(evento, carga)` | outra janela chamou `broadcast` | uma tabela chega decodificada |
| `on_app_event(evento, carga)` | **esta** janela chamou `app.emit` | sem ele cai no `on_broadcast` (compatibilidade); o markup declara o mesmo gancho com `on_app_event = acao()` |
| `on_error(msg)` | um erro estourou em qualquer função do script | sem ele, o motor mostra um toast de erro |

**Ganchos de nome livre** — você escolhe o nome e aponta para ele no markup ou
nas opções; valem o mesmo para o estado e o `fetch`:

| onde se declara | quando roda |
|---|---|
| `on_click`, `on_change`, … no markup | o evento do widget (veja o ciclo de uma ação) |
| `form(on_submit = f)` | o envio passou em todas as regras |
| `form(on_validation_error = f)` | o envio falhou; recebe as falhas em JSON |
| `rules="fn:NOME"` | a função global `NOME(valor)` valida o campo |
| `sse`/`websocket` com `on_open`, `on_message`, `on_error`, `on_close` | cada evento do stream (`on_close` também em `close()`, `scope` e queda) |
| `after(ms, fn)` | o temporizador venceu |

**Só em Rust:** os mesmos ganchos como métodos de `Component` (`init`, `on_enter`,
`on_leave`, `on_destroy`, `on_broadcast`, `on_form_submit`,
`on_form_validation_error`, `validate_field`) — um `Component` Rust com
`script` por cima deixa a função Luau de mesmo nome vencer e cai no método
quando ela não existe — e `GlacierDaemon::on_close(|motor, geometria| …)`, o
gancho de fechamento da janela **principal**, que recebe tamanho e posição. Em
Luau, o equivalente de "a janela fechou" é `on_destroy`.

```lua
local conn: StreamHandle? = nil

function on_enter(): ()
    conn = sse(vm.url, {
        scope = "screen",                       -- fecha sozinho ao sair da tela
        on_message = function(d: string): () vm.msg = d end,
        on_close = function(): () conn = nil end,
    })
end

function on_leave(): ()
    vm.ultimo = "saiu"                          -- roda ANTES de o stream fechar
end
```

Pegadinhas:
- `on_enter`/`on_leave` rodam em toda navegação: `navigate`/`navigate_back` do
  script **e** `navigate_to=`/`navigate_back` do markup. Um `navigate()`
  **dentro** de um gancho é ignorado. Navegar para a tela já ativa não dispara
  nada. Só `GlacierUI::navigate_to` chamado direto pelo app Rust os pula.
- Quem abre stream no `init()` de uma tela inicial e não usa `scope` o mantém
  vivo a sessão inteira — é o certo para um SSE global, o errado para o de uma
  tela secundária.
- O gancho de uma tela que **não** é a atual não roda ao fechar a janela: feche
  o que precisar em `on_leave`, não em `on_destroy`.

Exemplos no repositório do glacier-ui: `ciclo_vida_luau` (streams reais com
`scope = "screen"`) e `ciclo_vida_rust` (os mesmos ganchos em `Component`).

### Tempo

```lua
local t = after(2000, function() vm.dica = "" end)    -- uma vez
t:cancel()                                            -- se ainda não venceu

local p = every(5000, atualizar)                      -- repetido (nome de função também vale)
p:cancel()                                            -- interrompe as próximas
```

`every` é construído sobre `after`: cada disparo reagenda o seguinte. O
`:cancel()` impede as próximas repetições — o disparo já em curso termina.

### Arquivos e persistência

```lua
local ok, erro = write_file("saida/relatorio.txt", texto)   -- sobrescreve
local dados, erro = read_file("saida/relatorio.bin")        -- bytes crus, ou nil + erro
local ok, erro = append_file("saida/log.txt", linha .. "\n") -- acrescenta
local ok, caminho = save_download("chave.txt", texto)     -- pasta Downloads, sem sobrescrever
zip_dir("pasta/origem", "saida/pacote.zip")                  -- compacta a árvore
zip_write("saida/m.zip", { { name = "a.yml", text = "x: 1" } })  -- zip só de texto
local lido = zip_read("saida/m.zip")   -- { ok, entries = { {name, dir, text?} }, error? }

storage.set("ultimo_projeto", { id = "42", nome = "api" })   -- persiste entre execuções
local ultimo = storage.get("ultimo_projeto")                 -- volta decodificado
storage.remove("ultimo_projeto")
```

Nenhum deles suspende — é I/O local. `write_file`/`append_file` devolvem
`(true)` ou `(false, mensagem)`. Desde a 0.168 os três gravadores (`write_file`,
`append_file`, `save_download`) levam a string Luau como **bytes**, então um
arquivo binário atravessa intacto; e `read_file(caminho)` lê de volta, também em
bytes, sem suspender (`conteúdo` ou `nil, mensagem`). `fetch("file://caminho")`
continua servindo para texto (ou base64) dentro de uma corrotina. Um binário que
chega dentro de um JSON vem em base64: `base64.decode(texto)` devolve os bytes
(ou `nil, mensagem`) e `base64.encode(bytes)` faz o caminho inverso.

`storage` é um JSON chaveado que o motor gerencia (a pasta sai do
diretório de dados do `app(id)`, ou do `.storage_dir(...)` no `main.rs`); ao
contrário do estado da tela, ele sobrevive ao
fechar do app e aceita tabelas de volta como tabelas. Para arquivos soltos no
mesmo diretório (cache, downloads), passe a chave do motor `@__data_dir` ao comando (`on_click = baixar(@url, @__data_dir)`) ou à prop.
