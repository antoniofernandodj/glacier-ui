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

Um servidor local pode demorar a responder: o prazo dele é de 5 minutos. Enquanto a leitura espera, o estado é
`buffering`, e avançar para outro ponto a abandona.

## Legendas

A que está dentro do vídeo e a que está **ao lado** dele com o mesmo nome (`filme.srt`, `filme.pt-BR.srt`) aparecem em
`@faixas.subtitles`. De fora, entram por `subtitle`, por `video.add_subtitle`, pelo diálogo de arquivo
(`video.open_subtitle("filme")`) ou soltando o arquivo na janela ([`filedrop`](#filedrop)).

Formatos: SRT, ASS/SSA, VTT, SUB, SMI, PGS (`.sup`) e VobSub (`.idx` com o `.sub` ao lado), soltos ou dentro de um `.zip`
ou `.gz`.

| Atributo | O que faz |
|---|---|
| `subtitle_lang` | os idiomas preferidos, em ordem |
| `subtitles` | qual começa ligada: `auto` (padrão), `forced` (só a que traduz o que a dublagem deixou) ou `off` |
| `subtitle_sidecar` | `false` não procura ao lado do vídeo |
| `subtitle_encoding` | a codificação do texto; vazio a descobre |
| `subtitle_delay` | segundos; positivo atrasa |
| `subtitle_inset` | quantos pontos do pé do vídeo estão cobertos: a legenda sobe acima deles. Use com os seus controles: `:subtitle_inset = @parado ? 0 : 76` |
| `subtitle_style` | a aparência (abaixo) |

**A codificação errada** é a causa das letras trocadas. O motor a descobre pelo texto, e acerta quase sempre; quando não, a
pessoa escolhe: `video.subtitle_encoding("filme", "windows-1251")`, ou `"auto"`. `@l.encoding` diz qual está valendo, e só
existe na que veio de um arquivo de texto.

**O que não deu certo** (um arquivo que não é legenda) sai em `@tocando.notice`, e o filme segue.

### A aparência

É um registro do app, e o que falta vale o padrão:

```lua
{ size = 1.2, color = "#FFE55C", font = "serif", bold = false, outline = 2.5, outline_color = "#000000",
  background = "#00000080", position = 100, override = false }
```

`size` é relativo ao normal; `position` vai de `0` (o alto) a `100` (o pé); `font` é o nome de uma fonte da máquina, `serif`
ou `mono`. Uma legenda **ASS traz o estilo do autor**, que vale; `override = true` põe o seu por cima. PGS e VobSub são
imagens: só a posição muda.

O `subtitlestyle` é o painel pronto, com amostra. Não precisa de um vídeo na tela, e serve às configurações do app:

```gv
subtitlestyle(::value = @legenda, on_change = guardar())
videoplayer(name = filme, src = @url, ::subtitle_style = @legenda, on_subtitle_style = guardar())
```

```lua
init = function(vm) vm.legenda = storage.get("legenda") or {} end,
commands = { guardar = function(vm) storage.set("legenda", vm.legenda) end },
```

Sem o `::subtitle_style`, o `videoplayer` guarda o registro na chave global `glacier_subtitle_style`, a mesma para todos, e
ela some ao fechar o app.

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
| `filedrop` | recebe um arquivo arrastado de fora do app |
| `subtitlestyle`, `subtitlesample` | o painel de aparência da legenda, e só a amostra |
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
| `position`, `duration`, `buffered` | os números, na mesma unidade. O `buffered` pode ser também uma lista de trechos, `[[0, 30], [50, 80]]`: a parte `buffered` aparece em cada um |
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

### `filedrop`

`filedrop(accepts = [srt, ass], ::over = @soltando, on_drop = video.add_subtitle("filme")) { … }`. O `on_drop` recebe o
caminho; `::over` fica verdadeiro com um arquivo sobre a janela, para a tela avisar que aceita. Sem `accepts`, qualquer
arquivo serve.

O sistema não diz em que ponto da janela o arquivo está, e por isso a área é a **janela inteira**. Com um dentro do outro,
o de dentro recebe o que aceita, e o de fora, o resto.

**No Linux, só no X11.** O `winit`, que abre as janelas, não entrega um arquivo solto numa janela **Wayland**. Deixe
também um botão (`video.open_subtitle("filme")`, ou `open_file` no Luau).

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
| `features` | os controles que aparecem. O padrão é `[play, volume, time, speed, audio, subtitles, settings, fullscreen]`; o áudio só aparece se o filme tiver o que escolher. `settings` é a aparência da legenda |
| `shortcuts` | `false` tira todas as teclas |
| `hide_after` | os milissegundos até os controles sumirem; padrão `2500` |
| `hold` | enquanto for verdade, eles não somem: um menu seu aberto |
| `buffered` | os trechos já baixados, em segundos (`[[0, 30], [50, 80]]`), quando é o app que sabe: um torrent. Sem ele, a barra mostra o que o player leu adiante |
| `::subtitle_style`, `on_subtitle_style` | onde fica a aparência da legenda, e o aviso de que ela mudou |

**Teclas:** Espaço ou `P` tocam e pausam; `←` `→` andam 5 s (com Shift, 1 min; com Ctrl, 10 min); `↑` `↓` são o
volume; `M` silencia; `F` é a tela cheia e `Esc` sai dela; `J` `K` `L` são mais devagar, normal e mais rápido;
`A` troca o áudio; `V` liga e desliga a legenda; `G` a atrasa 0,1 s e `H` a adianta (com Shift, 1 s; com Ctrl, 5 s). Para trocar uma só, escreva o seu `shortcut` **antes** do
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

**Pedaços seus** entram pelos `slot`s: `top` (ao lado do título), `start` e `end` (na barra), `subtitles` (no menu das legendas,
depois de "Abrir arquivo") e `controls`, que troca a barra inteira. Um filho sem `slot` fica entre o vídeo e os controles.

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
| `volume`, `muted`, `speed`, `subtitle_delay` | os valores em uso |
| `error` | o texto para a pessoa, ou `""` |
| `notice` | o último pedido que não deu certo, com o filme seguindo |

`VideoTracks` tem `audio`, `subtitles` e `video` (listas de `{ id, title, lang, codec, selected, default, forced,
external, cover, width, height, fps, file, encoding }`) e `chapters` (`{ start, title }`).

A posição é publicada cerca de 4 vezes por segundo, logo depois de um quadro, e só quem a lê é reavaliado. O quadro não
passa pela tela: a `view` não roda a cada um (confira com `GLACIER_PERF=1`).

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
| `video.open_subtitle("filme")` | abre o diálogo de arquivo e liga a legenda escolhida |
| `video.add_subtitle("filme", @caminho)` | liga um arquivo |
| `video.subtitle_delay_by("filme", 0.1)`, `video.subtitle_delay("filme", 0)` | soma ao atraso; diz o atraso |
| `video.subtitle_encoding("filme", "windows-1251")` | lê de novo a legenda ligada; `"auto"` volta a descobrir |
| `video.select("filme", "audio", @f.id)` | escolhe a faixa; sem o último, desliga |

Sem o segundo argumento, `seek`, `volume` e `speed` usam o valor do widget: `slider(on_change =
video.volume("filme"))`.

```lua
video.seek("filme", 90)
video.seek("filme", -5, { relative = true })
video.set("filme", { volume = 0.8, speed = 1.5, muted = false, loop = true, subtitle_delay = 0.3, subtitle_encoding = "auto" })
video.select("filme", "subtitles", faixa.id)      -- "audio" | "subtitles" | "video"; nil desliga
video.add_subtitle("filme", caminho, { title = "Português", lang = "pt", encoding = "windows-1252", select = true })
video.subtitle_delay_by("filme", 0.1)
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

O quadro é decodificado, levado ao tamanho em que aparece e enviado à placa. Num Intel HD 2500, um
H.265 de 10 bits em 1080p24 usou 87% de um núcleo em janela e 94% em tela cheia, sem perder quadros (medido na
F0 do plano).

No Linux, quem converte as cores e reduz o quadro é a placa, num OpenGL sem janela, e só o quadro já pequeno volta para
a memória. Num filme em 4K de 10 bits isso tira da CPU de 10 a 25 ms por quadro numa máquina atual, e mais numa antiga. Sem uma placa que
sirva, e nos outros sistemas, vai pela CPU. `GLACIER_VIDEO_PINTURA=cpu` força esse caminho, para comparar.

Quem escolhe o decodificador é a mpv (`hwdec=auto-copy-safe`): ela testa os da máquina e, se nenhum serve, usa a CPU.
`GLACIER_HWDEC` troca essa escolha para **uma máquina**, sem mudar o app: `vaapi-copy` vai direto na VA-API, `no`
decodifica na CPU (serve para saber se um defeito na imagem vem da placa). Use as formas `-copy`. Um caso em que ela
ajuda está no [`TROUBLESHOOTING.md`](TROUBLESHOOTING.md#avisos-de-vulkan-e-vdpau-no-terminal-ao-abrir-um-vídeo).

O vídeo é decodificado até meio segundo adiantado, cada quadro é pintado até 50 ms antes da hora e só aparece nela,
e é ele que faz a janela redesenhar. `GLACIER_PERF=1` escreve a cada 2 s, no terminal, como isso está indo:

```text
[glacier video] filme: 24.0/s (de 24.0) | pintar 6.0 méd 9.1 p95 | atraso 1.7 méd 5.0 p95 6.0 máx ms | fora do ritmo 0 | pulados 0 | repetidos 12
                h264 1920x1080 yuv420p | placa: no | pintura: CPU | bits/s 39829934 | perdidos: mpv 0, decodificador 0
```

**Fora do ritmo** é o quadro que veio meio ciclo de tela (8 ms) antes ou depois do que devia: é o que se vê como
arrasto. **Perdidos** pela mpv ou pelo decodificador dizem que a máquina não dá conta do arquivo. **placa: no** diz que
a decodificação é toda do processador, e **pintura** é quem converte e reduz o quadro.

Sem placa utilizável, a interface é desenhada pelo processador (`tiny-skia`), que não aceita textura própria. O
quadro então passa por uma imagem comum, com no máximo 480 linhas.

## O que ainda não faz

- Duas legendas ao mesmo tempo, pular de fala em fala e acertar o atraso ouvindo: F6.
- Zoom, rotação, equalizador e sincronia do áudio: F5.
- Navegador: mostra o erro.
- Verificado só em Linux. No Windows e no macOS o código compila, e ninguém o rodou ainda.
