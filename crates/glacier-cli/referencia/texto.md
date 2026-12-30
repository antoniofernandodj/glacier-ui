### Texto e exibição

**`text`** — o conteúdo é **filho**, não atributo:

```gv
text("Serviços ativos", class = titulo)
text("Olá, {usuario}")
```

`size`, `bold`, `color` e `text_align` existem inline, mas o lugar deles é uma
classe no `.gss`. O atributo `content="…"` continua funcionando e é o que os
builtins usam internamente.

**`text(selectable = true)`** — o mesmo texto, mas selecionável e copiável (arrastar o
mouse, Ctrl+C, menu do botão direito). Por baixo é um `textarea(read_only)` sem
borda nem fundo.

**`prose`** — texto de **leitura**: parágrafos com negrito, itálico, código e links
no meio da frase, mais títulos, citações, listas e figuras. É o único lugar onde esse
estilo existe: `b`, `i`, `a`, `p` e os blocos abaixo **fora** de um `prose`
dão erro (`'b' só existe dentro de um prose`), de propósito — o `text` fica simples.

```gv
prose(class = corpo) {
  h2("Manchete")
  p {
    span("Olá,")
    b("{usuario}")
    span("! Veja")
    code(".gss")
    span("e")
    a("o site", href = "https://exemplo.com")
    span(".")
  }
  blockquote {
    p("Foi uma decisão difícil.")
    footer("Ana Souza")
  }
  figure {
    img(src = "fotos/praia.png", alt = Praia)
    figcaption {
      span("A praia ao")
      b("amanhecer")
      span(".")
    }
  }
  ul {
    li("um")
    li("dois")
  }
}
```

| Bloco | Contém |
|---|---|
| `p`, `h1`…`h6` | texto e as tags inline |
| `blockquote` | `p`s e, opcional, `footer`/`cite` com a autoria |
| `ul`, `ol` | `li`s |
| `figure` | um `img` e, opcional, um `figcaption` (texto rico) |
| `img`, `pre`, `hr` | imagem sem legenda, código, régua |

Inline: `b`/`strong`, `i`/`em`, `code`, `u`, `s`/`del`, `span color="#…"`, `a`.
O `prose` só contém blocos (texto solto ou `b` direto nele é erro de carga, com
linha e coluna), e um bloco de texto só contém texto e tags inline.

Um `a` abre o navegador do SO com `href`, troca de tela com `navigate_to` ou dispara
uma ação com `on_click` (nessa ordem de precedência). Com o teclado, **Tab** entra no
parágrafo e anda de link em link, **Enter**/**Espaço** ativam. O link sublinha sob o
cursor e, em foco de teclado, ganha fundo.

**No `.gv`** o texto é sempre um atributo, e o primeiro argumento sem nome vale como
`content` nas tags que carregam texto (`b`, `i`, `a`, `span`, `h1`…`h6`, `li`,
`figcaption`, `footer`, `text`, `markdown`). `prose`, `p`, `ul`, `ol`, `blockquote` e
`figure` são só contêineres. **O espaço entre trechos vai dentro das aspas**: a quebra
de linha entre duas tags não conta.

```
prose(class = corpo) {
  p {
    span("Olá, ") b("{usuario}") span("! Veja ")
    a("o site", href = "https://exemplo.com")
  }
  figure {
    img(src = "fotos/praia.png", alt = "Praia")
    figcaption { span("A praia ao ") b("amanhecer") }
  }
}
```

**O texto vem de fora — `syntax` + `content`.** Um `prose` com `content` não tem
filhos: o texto vem de uma chave do contexto (um arquivo lido, o resultado de um
`fetch`, uma linha de banco) e é lido na avaliação.

```gv
prose(syntax = html, content = @artigo)
prose(syntax = markdown, content = @artigo)
prose(syntax = gv, content = @artigo)
// gv: prose(syntax = html, content = "@artigo")
```

`syntax` é `gv`, `html` ou `markdown`; **omitido, vale `gv`**. O valor entra **literal** — um
`{x}` ou `b` dentro dele não é reinterpretado, e o `@` do `.gv` não vira ligação (um
e-mail `a@b.com` fica `a@b.com`). O HTML é lido por um parser tolerante (`p`/`li`
sem fechar, `&amp;`, `&ccedil;`…; `script`, `style`, `iframe` somem; `div` é
transparente).

**Conteúdo de `content` é dado, não código.** Por isso: só `href` com `http`, `https` ou
`mailto` vira link; **`on_click` e `navigate_to` são recusados** (um registro com
`on_click="app::apagar"` não pode disparar uma ação do app); imagem só de caminho
**local** (relativo, sem `..`, sem `http://`) — o resto vira `[imagem recusada: alt]`;
teto de 2 MiB. Um conteúdo ruim **não derruba a tela**: o `prose` mostra o erro em
vermelho (`prose (gv): linha 3: …`).

`selectable="true"` também vale num `prose` escrito no markup (perde estilo, links e
figuras), mas não com `content`.

**`markdown`** — CommonMark como widgets: títulos, ênfase, listas (aninhadas,
numeradas), citação, código, régua, **tabelas** e **imagens locais**. O texto é o filho
(com a indentação comum removida e as quebras de linha preservadas) ou o atributo
`content`. `![alt](foto.png "legenda")`: o título da imagem vira a **legenda** da figura.
Links só abrem `http`, `https` e `mailto`; imagem só local. `{chave}` no texto é
interpolado — um bloco de código com chaves literais precisa vir por uma chave do
contexto. No `.gv`: `markdown(l"""…""", class = md)` (o `l"""` preserva as quebras de
linha; o `"""` simples as colapsaria).

**Qual usar com texto vindo de fora:** Markdown guardado no banco → `markdown(content = @corpo)`
ou `prose(syntax = markdown, content = @corpo)`; HTML de um CMS →
`prose(syntax = html, content = @corpo)`; campos soltos (nome, bio) → `prose { p { b("{nome}") span(" — {bio}") } }`,
estilo no markup e só o texto vindo do dado.

**`audio(name = musica, src = "sons/tema.mp3")`** — um arquivo de áudio **local** (MP3, WAV,
OGG, FLAC) com player: botão ▶/⏸, barra de posição (clicar ou arrastar faz *seek*) e
`m:ss / m:ss`. **Precisa da feature `audio`** do `glacier-ui` (`features = ["audio"]`;
no Linux o `rodio` pede `libasound2-dev` para compilar) — sem ela o player mostra
`erro: feature `audio` desligada`. Atributos: `src` (caminho do arquivo, relativo ao
diretório de trabalho; **não** lê de `embed_assets!`), `name` (identifica a fonte; sem ele
vale o `src`), `controls="false"` (só a fonte, sem player), `autoplay`, `loop`, `volume`
(0 a 1), `on_ended` e `on_error` (nomes de ação). Controle de fora:
`on_click="audio:play:musica"` (também `pause`, `toggle`, `stop`) ou o global Luau `audio`
(ver "Áudio" nas funções Luau). Registrar é idempotente: reavaliar a tela não reabre o
arquivo. No `.gv`: `audio(name = musica, src = "sons/tema.mp3", on_ended = proxima)`.
Ver `docs/AUDIO.md` do repositório do glacier-ui.

**`video(name = filme, src = @caminho)`** — a imagem de um vídeo, com som, legenda e faixas; os
botões são seus. **Precisa da feature `video`** (`features = ["video"]`) e da libmpv na máquina
de quem roda; sem uma delas o app abre, e a área mostra o erro. Enche o espaço que tem.
Atributos: `src` (arquivo, ou endereço), `autoplay`, `start` (segundos), `loop`, `volume`
(1 é o normal, até 2), `muted`, `speed`, `subtitle` (um arquivo), `subtitle_lang` e `audio_lang`
(`"pt-BR, pt"`), `fit` (`contain`, `cover`, `fill`, `none`), `poster`, `max_render_height`
(padrão 1080), `network = true` (para tocar da internet; arquivo e `127.0.0.1` tocam sempre),
`on_ready`, `on_ended`, `on_error`, `on_tracks`, e os vínculos `::state` e `::tracks`:

```gv
video(name = filme, src = @caminho, autoplay = true, ::state = @tocando, ::tracks = @faixas, on_error = falhou())
button(@tocando.status == "playing" ? "Pausar" : "Tocar", on_click = video.toggle("filme"))
slider(::value = @tocando.volume, min = 0, max = 1.5, step = 0.05, on_change = video.volume("filme"))
each @faixas.subtitles as l (key = id) { button(@l.lang, on_click = legenda(@l.id)) }
```

`@tocando` é um `VideoState` (`status`, `position`, `duration`, `buffered`, `seekable`, `volume`,
`muted`, `speed`, `subtitle_delay`, `error`, `notice`) e `@faixas` um `VideoTracks` (`audio`, `subtitles`, `video`,
`chapters`): o `check` conhece os dois sem `type`. No ViewModel, comece com
`tocando = video.state("filme")`. O `status` é `idle`, `loading`, `playing`, `paused`,
`buffering`, `ended` ou `error`.

Ações: `video.toggle`, `play`, `pause`, `stop`, `toggle_mute`, `skip("filme", -10)`, `seek`,
`volume` e `speed` (estes três sem o segundo argumento usam o valor do widget). A sessão fecha
quando o `video` sai da tela. Mais: `volume_by("filme", 0.05)`, `speed_by("filme", 1)`, `next_audio`,
`toggle_subtitles`, `select("filme", "audio", @f.id)`. Tela cheia: `window.toggle_fullscreen()`, ou só um nó, com
`window.toggle_fullscreen("id")`. `gestures = true` liga clique, duplo clique, roda e toque na imagem (ou uma
lista: `[click, double_click, wheel, touch]`), e `keep_awake = false` deixa a tela apagar. Ver o global `video`
nas funções Luau e `docs/VIDEO.md` do repositório do glacier-ui.

**Legendas do `video`:** a de um arquivo ao lado do vídeo, com o mesmo nome, entra sozinha (`subtitle_sidecar = false`
desliga). `subtitles` diz qual começa ligada: `auto` (a do `subtitle_lang`), `forced` ou `off`. Mais: `subtitle_encoding`
(vazio descobre), `subtitle_delay` (segundos), `subtitle_inset` (quantos pontos do pé do vídeo os seus controles cobrem: ela
sobe) e `:subtitle_style = @estilo`, um registro `{ size, color, font, bold, outline, outline_color, background, position,
override }` em que o que falta vale o padrão. Uma legenda ASS mantém o estilo do autor, a não ser com `override = true`.
Ações: `video.open_subtitle("filme")` (o diálogo de arquivo), `add_subtitle("filme", caminho)`, `subtitle_delay_by("filme",
0.1)`, `subtitle_delay` e `subtitle_encoding("filme", "windows-1251")`. O que não deu certo sai em `@tocando.notice`.

**`videoplayer(name = filme, src = @url, title = @titulo)`** — o player pronto sobre o `video`: barra,
tempo, volume, velocidade, áudio, legenda, atalhos, tela cheia, e controles que somem. Aceita os atributos do
`video`, e `features = [play, volume, time, speed, audio, subtitles, settings, fullscreen]` (o que aparece), `shortcuts =
false`, `hide_after = 2500`, `hold = @meu_menu` (enquanto verdade, os controles não somem), `buffered = @trechos` (o que já baixou, quando é o app que sabe). Cores pelos tokens `--player-accent`, `--player-surface`, `--player-text`,
`--player-radius`… no `:root`. Slots: `top`, `start`, `end`, `subtitles` (no menu das
legendas), `controls` (troca a barra inteira) e o sem nome, entre o vídeo e os controles. Um `shortcut` seu escrito antes vence o dele. Um arquivo de legenda solto na janela
entra no filme, e o botão de ajustes abre o painel de estilo: guarde-o com `::subtitle_style = @legenda` e
`on_subtitle_style = guardar()`.

**Um player seu** se monta com as mesmas peças, que servem também fora de vídeo:

**`seekbar(position = @p, duration = @d, on_seek = video.seek("filme"))`** — uma barra de posição. As partes são
os filhos, pelo `slot`: `track`, `buffered`, `played`, `thumb` e `tip` (segue o ponteiro); a aparência é a da classe
de cada um, e sem filhos ela se desenha sozinha. `buffered` (um número, ou os trechos `[[0, 30], [50, 80]]`), `::hover` (o valor sob o ponteiro), `live = true` (avisa
durante o arrasto; sem ele, só ao soltar).

**`idlearea(::idle = @parado, after = 2500, :hold = @pausado)`** — `::idle` liga depois de `after` ms sem movimento e
desliga ao mexer; esconde o ponteiro (`hide_cursor = false` deixa). `hold` segura. `on_idle`, `on_active`.

**`flash(value = @volume, duration = 1200)`** — mostra os filhos por um instante quando o `value` muda; o primeiro
valor e o vazio não contam.

**`filedrop(accepts = [srt, ass], ::over = @soltando, on_drop = abrir())`** — recebe um arquivo arrastado de fora do app: o
`on_drop` leva o caminho. A área é a janela inteira, porque o sistema não diz onde o arquivo está. Sem `accepts`, qualquer
um. **No Linux só vale no X11**: numa janela Wayland o arquivo solto não chega. Ofereça também um botão com `open_file`.

**`subtitlestyle(::value = @legenda, on_change = guardar())`** — o painel que edita o `subtitle_style`, com uma amostra. Não
precisa de vídeo: serve à tela de configurações. `sample` é a frase (`false` esconde), e `fonts`, nomes de fonte a mais.

**`subtitlesample("Assim fica", :subtitle_style = @legenda)`** — só a amostra, para um painel seu.

```gv
container(id = palco) {
  idlearea(::idle = @parado, :hold = @filme.status != "playing") {
    stack {
      video(name = filme, src = @src, gestures = true, fullscreen_target = palco, ::state = @filme)
      if !@parado {
        seekbar(position = @filme.position, duration = @filme.duration, ::hover = @sob, on_seek = video.seek("filme"), aria_label = "Posição") {
          container(slot = track, class = trilho)
          container(slot = played, class = tocado)
          text(duration(@sob), slot = tip)
        }
      }
    }
  }
}
```

Os ícones de player vêm no motor: `svg(source = "glacier:play")` (`pause`, `stop`, `replay`, `previous`, `next`,
`rewind`, `forward`, `volume`, `volume-low`, `muted`, `fullscreen`, `exit-fullscreen`, `pip`, `subtitles`, `audio`,
`speed`, `settings`, `check`, `close`). `duration(@s)` escreve `1:02:03` e `percent(@v)`, `80%`.
`value_of(@qual)` lê a chave cujo NOME está num dado, e `value_of(@qual, "campo")`, um campo dela: é para um componente
que recebe o nome de uma chave por prop.

**`image(source = "foto.png")`** — bitmap. `clip="circle"` recorta em círculo
(qualquer outro valor não recorta). Combine com `width`/`height` fixos: sem eles
a imagem pede o tamanho natural do arquivo.

**`image(source = "{foto}", zoom = "{fator}")`** — com `zoom`, `1` é a imagem ajustada ao espaço,
`2` o dobro disso. Sem `width`/`height`, ocupa tudo o que houver. A rolagem move a imagem, e
`Espaço` + arrasto também.

Com `on_zoom = mudar()`, o clique amplia, o clique secundário reduz e `Ctrl` + rolagem faz os
dois, mantendo sob o mouse o mesmo ponto. O handler recebe o fator pedido e grava a chave — os
limites são dele.

**`svg(source = "icone.svg", color = #89B4FA)`** — vetor; `color` tinge o traço
inteiro.

**`qrcode(content = @url, width = 120)`** — QR code.

| atributo | valor |
|---|---|
| `content` | o texto codificado; **interpolado**, não nome de chave |
| `color` | cor dos módulos |
| `width`/`height` | o **lado renderizado** do código, não a caixa em volta |

`value=` não é apelido de `content` de propósito: em todo o resto do catálogo
`value` significa nome de chave, e aqui significaria o oposto.

**`progressbar(:value = pct)`** — barra determinada.

| atributo | default |
|---|---|
| `value` | nome da chave com o número |
| `min` / `max` | `0` / `100` |
| `vertical` | `false` |
| `show_value` | `false` — a barra sozinha não escreve o número |
| `color` | a primária do tema |

**`lcdnumber(:value = relogio)`** — dígitos de sete segmentos.

| atributo | default | o que faz |
|---|---|---|
| `digits` | `0` (o que o valor pedir) | largura fixa em dígitos |
| `size` | `44` | altura de um dígito |
| `decimals` | `0` | casas depois da vírgula |
| `pad` | `false` | preenche com zeros à esquerda |
| `ghost` | `true` | desenha os segmentos apagados em tom fraco, como um LCD real |
| `color` | tema | cor dos segmentos acesos |

**`spinner`** — girando, sem fim. Para operação sem duração conhecida;
quando há progresso, `progressbar`.

**`reveal(open = @aberto)`** — abre e fecha **animado**, interpolando a altura
do filho de 0 até a natural.

| atributo | default |
|---|---|
| `open` | verdade vem do tipo; aceita `{chave}` |
| `duration` | `180` (ms) |
| `axis="x"` | anima a **largura** em vez da altura |

**`Badge(badge_text = Novo)`** — pílula de rótulo. Props: `badge_text`
(default `"Badge"`), `badge_bg`, `badge_fg`, `badge_size` (13), `text_class`.

**`avatar`** — foto circular com iniciais como reserva. Props: `src`,
`initials` (default `"?"`), `size` (40), `bg` (`#8080803d`), `fg`,
`image_class`, `fallback_class`, `initials_class`. Com `src` vazio, cai nas
iniciais — é o caminho normal, não um erro.

**`Chip(label = produção, on_remove = "tirar:producao")`** — badge com "×".
Props: `label`, `on_remove` (sem ele o "×" não é desenhado), `bg`, `fg`, `size`
(13), `label_class`, `close_class`.

**`Skeleton(width = 220, height = 14)`** — placeholder de carregamento. Props:
`width` (`fill`), `height` (16), `radius` (4), `background`.

**`alert("Backup atrasado", variant = warning)`** — o aviso que **fica** na
tela. O `toast()` passa sozinho e o `dialog` interrompe; o `alert` descreve uma
*condição* da tela e fica até ela mudar. O texto sem nome é o título; o que se
escreve dentro entra sob a descrição (`slot`).

```gv
alert("{aviso}", variant = @aviso_tipo, description = @aviso_detalhe, on_close = fechar_aviso(), if = @aviso != "") {
  button("Ver logs", on_click = ver_logs())
}
```

| prop | default |
|---|---|
| `title` | vazio — é o texto sem nome |
| `description` | vazio |
| `variant` | `info`; também `success`, `warning`, `error` (os mesmos do `toast()`) |
| `icon` | o glifo da variante (`ℹ`/`✓`/`⚠`/`✕`); `none` tira |
| `on_close` | ação **da tela** no "×"; sem ela, o "×" não é desenhado |
| `width` | `fill` |
| `title_class`, `description_class` | classes dos textos de dentro |

O `alert` não se esconde sozinho: o `on_close` apaga a chave do `if`. O
`if = @aviso != ""` é redundante de propósito didático — `if = @aviso` sozinho
dá no mesmo, porque todo texto não vazio é verdadeiro. Classes da lib para
repintar: `.alert`, `.alert-<variante>`, `.alert-icon-<variante>`.

**`kbd("Ctrl+K")`** — a tecla desenhada, como uma tampinha. Uma por
combinação; para uma por tecla, uma tag por tecla (`kbd("Ctrl") text("+")
kbd("K")`). Props: `keys` (o texto sem nome), `size` (12), `text_class`. Dentro
de um `prose`, `kbd` continua sendo código inline.

**`descriptionlist(::items = @ficha)`** — pares rótulo → valor, a "ficha" de um
item, com a coluna de rótulos de largura fixa (sem ela cada linha alinha o
valor num lugar diferente).

```lua
vm.ficha = json.array({
    { label = "Imagem", value = "nginx:1.27" },
    { label = "Porta",  value = "8080" },
})
```

| prop | default |
|---|---|
| `items` | **nome da chave** com `[{label, value}]` |
| `layout` | `horizontal`; `vertical` põe o rótulo em cima do valor |
| `label_width` | `140` |
| `spacing` | `8` |
| `size` | `13` |
| `row_class`, `label_class`, `value_class` | classes de dentro |

Valor ausente ou vazio aparece como `—`.
