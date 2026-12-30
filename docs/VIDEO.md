# Vídeo (`video`)

Um vídeo dentro da janela, com legenda, faixas e tela cheia. Quem decodifica é a libmpv, pelo crate
`glacier-media`. É a F2 do [`PLANO_PLAYER_VIDEO.md`](PLANO_PLAYER_VIDEO.md); o player pronto, com barra e
atalhos (`videoplayer`), é a F3.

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
| `on_ready` | abriu: já há duração e faixas. Dispara a cada `src` |
| `on_ended`, `on_error`, `on_tracks` | terminou; falhou; a lista de faixas mudou |

Quando uma ação dispara, o `::state` já tem o valor novo: no `on_error`, leia `@tocando.error`.

**O que o markup diz é o ponto de partida.** O volume, o mudo e a velocidade que a pessoa escolheu ficam, mesmo
trocando de filme, até o atributo mudar.

### Rede

Um arquivo e um endereço de `127.0.0.1` tocam sempre. Um endereço da internet só com `network = true`; sem isso
o erro diz o que falta. Vale também para o que um arquivo aponta: uma lista não abre outro endereço por conta
própria.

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

- Controles prontos, cursor escondido e impedir o descanso de tela: F3.
- Estilo de legenda, codificação e arrastar o arquivo para a janela: F4.
- Zoom, rotação, equalizador e sincronia do áudio: F5.
- Navegador: mostra o erro.
- Verificado só em Linux. No Windows e no macOS o código compila, e ninguém o rodou ainda.
