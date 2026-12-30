# Vídeo (`video`)

Um vídeo dentro da janela, com legenda, faixas e tela cheia. Quem decodifica é a libmpv, pelo crate
`glacier-media`. É a F2 do [`PLANO_PLAYER_VIDEO.md`](PLANO_PLAYER_VIDEO.md); o player pronto, com barra e
atalhos, é o [`videoplayer`](#o-player-pronto-videoplayer), e as peças dele servem para montar outros.

Exemplo: `cargo run --release --example video --features video -- filme.mkv`.

## Ligar

```toml
glacier-ui = { version = "…", features = ["video"] }
```

A libmpv é carregada **em execução**: compilar não pede nada, e quem roda o app precisa dela na máquina
(`libmpv2` no Debian e no Ubuntu, `mpv-libs` no Fedora, `mpv` no Arch). `GLACIER_LIBMPV` aponta outra.

Sem a feature, sem a biblioteca ou no navegador, o app abre igual: a área fica preta com o erro escrito, o
`status` do `::state` é `"error"` e o `on_error` dispara. O botão de tocar tenta de novo.

## No markup

```gv
video(
  name = filme,
  src = @caminho,
  autoplay = true,
  subtitle_lang = "pt-BR, pt",
  ::state = @tocando,
  ::tracks = @faixas,
  on_ended = proximo(),
  on_error = falhou()
)
button(@tocando.status == "playing" ? "Pausar" : "Tocar", on_click = video.toggle("filme"))
slider(::value = @tocando.volume, min = 0, max = 1.5, step = 0.05, on_change = video.volume("filme"))
```

O `video` é só a imagem: os botões são os seus. Ele enche o espaço que tem (`width` e `height` são `fill`), e
aceita `on_press` e `on_double_click` como qualquer nó.

| Atributo | O que faz |
|---|---|
| `name` | identifica o player; é o que as ações e o Luau usam. Sem ele vale o `src` |
| `src` | o caminho de um arquivo, ou um endereço (ver abaixo). Trocar o valor troca o filme |
| `autoplay` | começa tocando. Sem ele, abre pausado no primeiro quadro |
| `start` | o segundo em que começa: é o retomar de onde parou |
| `loop` | recomeça ao terminar |
| `volume`, `muted`, `speed` | `1` é o normal; o volume vai até `2` |
| `subtitle` | um arquivo de legenda, já ligado |
| `subtitle_lang`, `audio_lang` | os idiomas preferidos, em ordem: `"pt-BR, pt, en"` |
| `fit` | `contain` (padrão), `cover` (enche e corta), `fill` (estica), `none` (tamanho próprio) |
| `poster` | uma imagem local, até o primeiro quadro |
| `max_render_height` | o teto de linhas do quadro; padrão `1080`. Baixá-lo alivia uma máquina fraca |
| `network` | `true` deixa tocar um endereço da internet |
| `::state`, `::tracks` | onde o motor escreve o que acontece |
| `gestures`, `fullscreen_target` | o que o ponteiro e o dedo fazem em cima da imagem (ver [Montar o seu player](#montar-o-seu-player)) |
| `keep_awake` | `false` deixa a tela apagar durante o filme; o padrão é impedir enquanto toca |
| `on_ready` | abriu: já há duração e faixas. Dispara a cada `src` |
| `on_ended`, `on_error`, `on_tracks` | terminou; falhou; a lista de faixas mudou |

Quando uma ação dispara, o `::state` já tem o valor novo: no `on_error`, leia `@tocando.error`.

**O que o markup diz é o ponto de partida.** O volume, o mudo e a velocidade que a pessoa escolheu ficam, mesmo
trocando de filme, até o atributo mudar.

### Rede

Um arquivo e um endereço de `127.0.0.1` tocam sempre. Um endereço da internet só com `network = true`; sem isso
o erro diz o que falta. Vale também para o que um arquivo aponta: uma lista não abre outro endereço por conta
própria.

## Montar o seu player

O motor entrega peças simples, e o player pronto (`videoplayer`, adiante) é só uma montagem delas, sem usar
nada que um app não possa. Cada peça faz uma coisa, a aparência vem do `.gss`, e o comportamento, das ações
`video.*`. O `examples/players` tem quatro players do mesmo filme: o pronto e três com outra personalidade.

```sh
cargo run --release --example players --features video -- filme.mkv
```

| Peça | O que faz |
|---|---|
| `video` | a imagem. Com `gestures = true`, o clique toca e pausa, o duplo clique vai à tela cheia, a roda muda o volume e, no toque, dois toques nas laterais pulam 10 s |
| `seekbar` | a barra: clicar, arrastar, o trecho baixado e o tempo sob o ponteiro |
| `idlearea` | sabe quando a pessoa parou de mexer, e esconde o ponteiro |
| `flash` | mostra o que tem dentro por um instante quando um valor muda: "Volume 80%" |
| `svg(source = "glacier:play")` | os ícones, na cor do `color` da classe |
| `duration(@s)`, `percent(@v)` | `3723` vira `1:02:03`; `0.8` vira `80%` |
| `window.toggle_fullscreen("id")` | a tela cheia só do nó com aquele `id`, com os controles dentro |

Um player inteiro, sem script:

```gv
component {
  state {
    filme = {}
    parado = false
    sob = 0
  }

  container(id = palco, class = palco) {
    idlearea(::idle = @parado, :hold = @filme.status != "playing") {
      stack {
        video(name = filme, src = "filme.mkv", gestures = true, fullscreen_target = palco, ::state = @filme)
        if !@parado {
          seekbar(
            position = @filme.position,
            duration = @filme.duration,
            buffered = @filme.buffered,
            ::hover = @sob,
            on_seek = video.seek("filme"),
            aria_label = "Posição"
          ) {
            container(slot = track, class = trilho)
            container(slot = played, class = tocado)
            container(slot = thumb, class = puxador)
            text(duration(@sob), slot = tip)
          }
        }
      }
    }
  }
}
```

### `seekbar`

Os filhos são as partes, e o `slot` diz qual: `track` (o trilho), `buffered` e `played` (crescem com o valor),
`thumb` (o puxador, centrado no valor) e `tip` (acompanha o ponteiro, só enquanto ele está em cima). A altura e
a cor de cada uma são as da classe dela. Sem filhos, ela se desenha sozinha, com o `color` e o `background`.

| Atributo | |
|---|---|
| `position`, `duration`, `buffered` | os números, na mesma unidade |
| `on_seek` | recebe o valor, **ao soltar**. Até o filme chegar lá, a barra fica onde a pessoa deixou |
| `live = true` | recebe também durante o arrasto: é o que um volume pede |
| `::hover` | o valor sob o ponteiro |

Não é só de vídeo: o volume do `videoplayer` é uma `seekbar` com `duration = 1`.

### `idlearea`

`::idle` fica verdadeiro depois de `after` milissegundos sem movimento (padrão `2500`). Com `hold` verdadeiro
ela não conta o tempo: use com o filme pausado e com um menu aberto. `hide_cursor = false` deixa o ponteiro;
`on_idle` e `on_active` são ações. No toque, um toque alterna.

### `flash`

`flash(value = @filme.speed, duration = 800) { text("{@filme.speed}×") }`. O primeiro valor e o vazio não contam.
Escondido, não ocupa espaço.

### `gestures`

`true` liga todos; uma lista escolhe: `gestures = [click, double_click, wheel, touch]`. Com `click` e
`double_click` juntos, o clique espera 250 ms para saber se vem outro. O `fullscreen_target` diz o `id` que o
duplo clique leva à tela cheia; sem ele, vai a janela.

Um controle por cima do `video` que não é botão (o fundo de uma barra) deixa o clique passar. Dê a ele
`cursor: default` no `.gss` para segurá-lo.

### Ícones

`play`, `pause`, `stop`, `replay`, `previous`, `next`, `rewind`, `forward`, `volume`, `volume-low`, `muted`,
`fullscreen`, `exit-fullscreen`, `pip`, `subtitles`, `audio`, `speed`, `settings`, `check`, `close`. Servem em
qualquer tela, com ou sem a feature `video`.

## O player pronto: `videoplayer`

```gv
videoplayer(name = filme, src = @url, title = @titulo, autoplay = true, on_ended = acabou())
```

Aceita os atributos do `video` (`src`, `start`, `subtitle_lang`, `network`, `on_*`, `::state`, `::tracks`…) e:

| Atributo | |
|---|---|
| `title` | a faixa de cima |
| `features` | os controles que aparecem. O padrão é `[play, volume, time, speed, audio, subtitles, fullscreen]`; áudio e legenda só aparecem se o filme tiver o que escolher |
| `shortcuts` | `false` tira todas as teclas |
| `hide_after` | os milissegundos até os controles sumirem; padrão `2500` |

**Teclas:** Espaço ou `P` tocam e pausam; `←` `→` andam 5 s (com Shift, 1 min; com Ctrl, 10 min); `↑` `↓` são o
volume; `M` silencia; `F` é a tela cheia e `Esc` sai dela; `J` `K` `L` são mais devagar, normal e mais rápido;
`A` troca o áudio; `V` liga e desliga a legenda. Para trocar uma só, escreva o seu `shortcut` **antes** do
`videoplayer`: o primeiro vence.

**Cores e medidas** pelo `:root` do app, sem copiar nada:

```gss
:root {
  --player-accent: #E50914;     /* sem ele, o --primary do tema */
  --player-surface: #000000A6;  /* o fundo das barras */
  --player-radius: 0;
}
```

Os outros: `--player-text`, `--player-muted`, `--player-hover`, `--player-rail`, `--player-buffered`,
`--player-menu` e `--player-tip`. Para ir além, as classes `.player-*` aceitam regra na folha do app.

**Pedaços seus** entram pelos `slot`s: `top` (ao lado do título), `start` e `end` (na barra) e `controls`, que
troca a barra inteira. Um filho sem `slot` fica entre o vídeo e os controles.

```gv
videoplayer(name = filme, src = @url) {
  button("Próximo", slot = end, on_click = proximo())
}
```

**Textos** em português e inglês, pelo idioma do app ou do sistema. Para trocar uma frase, ponha a chave
`glacier.player.play` (e as outras) no catálogo do app.

## O estado

`::state` e `::tracks` recebem objetos com tipo. O `glacier check` conhece os nomes `VideoState`, `VideoTracks`,
`VideoTrack` e `VideoChapter` sem um `type`: `@tocando.posicao` é erro. Num ViewModel, o valor inicial vem do
próprio player:

```lua
state = { tocando = video.state("filme"), faixas = video.tracks("filme") }
```

| `VideoState` | |
|---|---|
| `status` | `"idle"`, `"loading"`, `"playing"`, `"paused"`, `"buffering"`, `"ended"`, `"error"` |
| `position`, `duration`, `buffered` | segundos. Ao vivo, `duration` é `0` |
| `seekable` | dá para pular |
| `volume`, `muted`, `speed` | os valores em uso |
| `error` | o texto para a pessoa, ou `""` |

`VideoTracks` tem `audio`, `subtitles` e `video` (listas de `{ id, title, lang, codec, selected, default, forced,
external, cover, width, height, fps }`) e `chapters` (`{ start, title }`).

A posição é publicada cerca de 4 vezes por segundo, e só quem a lê é reavaliado. O quadro não passa pela tela: a
`view` não roda a cada um (confira com `GLACIER_PERF=1`).

## Controle

| No markup | |
|---|---|
| `video.toggle("filme")`, `video.play`, `video.pause`, `video.stop`, `video.toggle_mute` | |
| `video.skip("filme", -10)` | anda 10 s para trás |
| `video.seek("filme", 90)` | vai para 1:30 |
| `video.volume("filme", 0.5)`, `video.speed("filme", 1.5)` | |
| `video.volume_by("filme", 0.05)` | soma ao volume; negativo tira |
| `video.speed_by("filme", 1)` | um degrau a mais de velocidade; negativo, a menos |
| `video.next_audio("filme")`, `video.toggle_subtitles("filme")` | a próxima faixa; liga e desliga a legenda |
| `video.select("filme", "audio", @f.id)` | escolhe a faixa; sem o último, desliga |

Sem o segundo argumento, `seek`, `volume` e `speed` usam o valor do widget: `slider(on_change =
video.volume("filme"))`.

```lua
video.seek("filme", 90)
video.seek("filme", -5, { relative = true })
video.set("filme", { volume = 0.8, speed = 1.5, muted = false, loop = true, subtitle_delay = 0.3 })
video.select("filme", "subtitles", faixa.id)      -- "audio" | "subtitles" | "video"; nil desliga
video.add_subtitle("filme", caminho, { title = "Português", lang = "pt", select = true })
video.state("filme")   video.tracks("filme")
local ok, motivo = video.available()              -- false e o que falta instalar
```

Em Rust, as mesmas funções em `glacier_ui::video`.

## Tela cheia

É da **janela**, não do vídeo: `window.fullscreen()`, `window.exit_fullscreen()` e `window.toggle_fullscreen()`
nas ações, `fullscreen_window(true | false | nil)` no Luau. O motor mantém `@glacier_window_fullscreen` em cada
janela, também quando foi o sistema que mudou. A tela esconde o resto:

```gv
shortcut(key = f, on_press = window.toggle_fullscreen())
shortcut(key = escape, on_press = window.exit_fullscreen())
if !@glacier_window_fullscreen { Barra() }
video(name = filme, src = @caminho, on_double_click = window.toggle_fullscreen())
```

Com um `id`, só aquele nó ocupa a tela, e não é preciso esconder o resto:

```gv
container(id = palco) { video(name = filme, src = @caminho) Controles() }
shortcut(key = f, on_press = window.toggle_fullscreen("palco"))
```

No Luau, `fullscreen_window(true, "palco")`.

O filme não para: o `video` pode mudar de lugar na árvore e continuar com a mesma sessão.

## Quando abre e quando fecha

A sessão nasce quando o `video` aparece numa janela, e fecha 300 ms depois que o último com aquele nome sai:
trocar de tela para o som. O `glacier check`, a prévia e os testes avaliam a tela sem abrir nada.

Escondido, minimizado ou rolado para fora, ele continua tocando, mas para de pintar.

## Desempenho

O quadro é decodificado, pintado na memória no tamanho em que aparece e enviado à placa. Num Intel HD 2500, um
H.265 de 10 bits em 1080p24 usou 87% de um núcleo em janela e 94% em tela cheia, sem perder quadros (medido na
F0 do plano).

Sem placa utilizável, a interface é desenhada pelo processador (`tiny-skia`), que não aceita textura própria. O
quadro então passa por uma imagem comum, com no máximo 480 linhas.

## O que ainda não faz

- Estilo de legenda, codificação e arrastar o arquivo para a janela: F4.
- Zoom, rotação, equalizador e sincronia do áudio: F5.
- Navegador: mostra o erro.
- Verificado só em Linux. No Windows e no macOS o código compila, e ninguém o rodou ainda.
