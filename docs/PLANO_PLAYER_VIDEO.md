# Plano: player de vídeo no glacier-ui

**Estado:** em andamento. F0 a F4 entregues na glacier-ui 0.201.0 e na `glacier-media` 0.1.0; faltam F5 a F10
(áudio e imagem, empacotar, quadro pela GPU, Android, transmitir). Escrito em 2026-12-30, sobre a glacier-ui 0.200.0.
**Origem:** o popcorn-time-rs só toca chamando o VLC ou o mpv de fora. O pedido é um player dentro da
janela, com o que o cliente antigo do Popcorn Time tinha e o que um VLC tem, e que sirva a qualquer app.
Fecha também o `video`, que a Fase 6 do [`PLANO_SUBSTITUIBILIDADE.md`](PLANO_SUBSTITUIBILIDADE.md)
deixou de fora.

O que o plano entrega:

- **`video`**: uma primitiva que mostra o vídeo, sem nenhum botão. O app desenha os controles.
- **`videoplayer`**: um player pronto, com controles, menus de legenda e áudio, atalhos e tela cheia.
- **`video` no Luau**: o controle completo pelo script, inclusive o que o player pronto não mostra.
- **`glacier-media`**: o motor de mídia num crate separado, sem `iced` nem Luau, para servir a um app que
  nem usa o Glacier.

O que fica no app: de onde vem o vídeo, histórico, busca de legendas num serviço, próximo episódio. O lado
do Popcorn está no `docs/PLANO-PLAYER.md` do popcorn-time-rs.

---

## 1. As decisões

### 1.1 Quem decodifica: a libmpv

| | Formatos | Sincronia, *seek*, buffer | Legendas (ASS, PGS) | Custo |
|---|---|---|---|---|
| **libmpv** (escolhida) | os do FFmpeg | pronto | pronto, pela libass | uma biblioteca a distribuir |
| libVLC | parecidos | pronto | pronto | distribui também a pasta de plugins; menos controle em tempo de execução sobre estilo e filtros |
| GStreamer (`iced_video_player`) | depende dos plugins instalados | pronto | parcial | dezenas de plugins para empacotar; o que falta em cada máquina vira suporte |
| FFmpeg direto | os do FFmpeg | **escrever tudo** | integrar a libass | meses de trabalho para chegar ao que a mpv já faz |
| Janela da mpv embutida na nossa | os do FFmpeg | pronto | pronto | não existe no Wayland, e nada se desenha por cima |

Pesou também que a libmpv é a mesma família de motor que o app já chama por fora, e que quase todo item do
§4 é uma propriedade dela. A comparação com a libVLC e o GStreamer é de leitura e conhecimento geral: só a
libmpv foi testada aqui.

**A escolha não fica presa.** O motor é um `trait` (§2.1). Trocar a libmpv, ou somar a libVLC no Android,
não muda o markup, o Luau nem o player pronto.

### 1.2 Carregada em execução, e não linkada

`dlopen` (crate `libloading`) em vez de `-lmpv`:

- o glacier-ui compila sem nenhuma dependência de sistema nova, ao contrário do `audio`;
- sem a biblioteca, o app abre normalmente, e o `video` mostra o erro. Dá para cair no player externo;
- o app escolhe de onde carregar: a do sistema, ou uma ao lado do executável.

As funções usadas são umas vinte, declaradas à mão. O crate `libmpv2` não serve porque linka.

Ordem da busca: `GLACIER_LIBMPV`, o caminho dado pelo app, a pasta do executável, o sistema (`libmpv.so.2`,
`libmpv-2.dll`, `libmpv.2.dylib`). A `libmpv.so.1` do Ubuntu 22.04 também serve.

### 1.3 O quadro: memória primeiro, GPU depois

A libmpv entrega o quadro por dois caminhos:

- **Software**: ela escreve RGB num buffer nosso, já com a legenda. Funciona em qualquer driver e backend.
  Custa CPU, e o cabeçalho da biblioteca avisa que é lento e que HDR pode sair errado.
- **OpenGL**: ela desenha numa textura. É bem mais barato em 4K e faz HDR direito, mas passar essa textura
  ao `wgpu` depende do sistema, do driver e do backend.

O software vem primeiro e é o caminho permanente de reserva. O OpenGL é a F8, com um portão: só entra se
medir melhor. O protótipo (§3) mostra que o software dá conta de 1080p com folga.

### 1.4 O quadro não passa pelo motor de telas

Avaliar a tela 24 a 60 vezes por segundo para trocar uma textura seria o erro mais caro deste plano.

- O `video` pede só o **redesenho** (`shell.request_redraw_at`), sem mensagem: a `view` não roda.
- O pedido mira a hora prevista do próximo quadro. Olhar a cada 4 ms se ele chegou custa um redesenho por
  olhada: no exemplo da F0 eram 68 por segundo para um vídeo de 24, e mirando são 28.
- O estado (posição, buffer) vai para a tela até **4 vezes por segundo**, e só o que mudou.
- Parado, pausado ou minimizado: nenhum redesenho.

**O limite que sobra:** o `iced` redesenha a janela inteira a cada quadro do vídeo. Um vídeo pequeno sobre
uma grade de 400 capas repinta a grade 24 vezes por segundo. Por isso o mini-player é uma **janela própria**
(§4.4), e a tela do player não desenha nada além dele e dos controles.

### 1.5 Vídeo por URL

A regra do projeto é que nada remoto entra além de dados, e continua: nenhum markup, script ou estilo vem de
URL. Um vídeo é dado, e sem isso não há streaming. A proposta:

- arquivo local e `http://127.0.0.1` funcionam sempre;
- outro endereço exige `network = true` no nó. Sem ele, é erro visível;
- protocolos numa lista fechada: `file`, `http`, `https`, `tcp`, `tls`, e o interno `glacier`.

Aceito pelo dono em 2026-12-30 (§7).

---

## 2. A arquitetura

```
app            de onde vem o vídeo, histórico, legendas de um serviço, próximo item
─────────────────────────────────────────────────────────────────────────────────────
videoplayer    builtin em markup: controles, menus, atalhos, OSD      (glacier-ui)
video          primitiva: a imagem, o estado, os eventos              (glacier-ui)
global video   o controle pelo Luau                                   (glacier-ui)
─────────────────────────────────────────────────────────────────────────────────────
glacier-media  sessões, comandos, estado, faixas, legendas            (crate novo)
  └─ trait Motor ── libmpv │ falso (testes) │ outro no futuro
```

Cada camada só conhece a de baixo, e cada uma pode ser usada sem a de cima.

### 2.1 `glacier-media`

Sem `iced`, `mlua` nem `glacier-ui` nas dependências. O contrato, em esboço:

```rust
/// Comandos e eventos.
pub trait Motor: Send {
    fn abrir(&mut self, midia: &Midia) -> Result<(), Erro>;
    fn comando(&mut self, comando: &Comando) -> Result<(), Erro>;
    fn eventos(&mut self, para: &mut Vec<Evento>);
    fn recursos(&self) -> Recursos;
}

/// O quadro, em outra thread.
pub trait Pintor: Send {
    fn tem_novo(&mut self) -> bool;
    fn pintar(&mut self, tamanho: Tamanho, passo: usize, destino: &mut [u8]) -> Result<(), Erro>;
    fn pular(&mut self);
}

/// Um arquivo que o app entrega por leitura, e não por caminho: um torrent, um zip, um asset.
pub trait Fonte: Send {
    fn tamanho(&self) -> Option<u64>;
    fn ler(&mut self, destino: &mut [u8]) -> io::Result<usize>;
    fn ir_para(&mut self, posicao: u64) -> io::Result<()>;
    /// Desbloqueia uma leitura parada à espera de dados.
    fn cancelador(&self) -> Option<Cancelador>;
}
```

- **O motor tem duas metades** porque a libmpv proíbe chamar a API comum na thread que desenha.
- **O cancelamento fica fora da `Fonte`**: enquanto ela está presa em `ler`, ninguém mais pode chamá-la.
- **`Comando` e `Evento` são `enum`s nossos.** Nome de propriedade da mpv não sai do módulo `mpv`.
- **`Recursos`** diz o que o motor aceita. O player esconde o botão do que não há, em vez de mostrar um que
  não funciona. Cresce com as fases; hoje tem o atraso da segunda legenda e a gravação.
- **`Fonte`** é o que mais serve a outros apps: tocar de qualquer origem sem subir um servidor HTTP. Na
  libmpv é o `mpv_stream_cb_add_ro`.
- **Várias sessões**, por nome (`Sessoes`). Só a última que abriu ou tocou tem o som, salvo pedido em
  contrário.

**Threads.** Uma por sessão para comandos e eventos, outra para o quadro. A interface nunca espera por
nenhuma. O quadro pronto fica em três buffers trocados por ponteiro, sem alocar a cada quadro. Parado, a
sessão avisa quando há um quadro novo; tocando, quem mostra olha no ritmo do vídeo. Sem ninguém olhando
(`tamanho(None)`), nenhum quadro é pintado, e o som segue.

### 2.2 A primitiva `video`

```gv
video(
  name = filme,
  src = @midia.url,
  start = @midia.inicio,
  ::state = @tocando,
  ::tracks = @faixas,
  fit = contain,
  on_ended = acabou(),
  on_error = falhou(),
)
```

| Atributo | O que faz |
|---|---|
| `src`, `name` | como no `audio`: o `name` identifica a sessão para as ações e o Luau |
| `start`, `autoplay`, `loop`, `muted`, `volume`, `speed` | o início da reprodução |
| `subtitle`, `subtitle_lang`, `audio_lang` | legenda externa e idiomas preferidos, em ordem |
| `network` | aceita endereço de fora da máquina (§1.5) |
| `fit` | `contain`, `cover`, `fill`, `none` |
| `max_render_height` | o teto do quadro em software (padrão `1080`) |
| `poster` | imagem até o primeiro quadro |
| `::state`, `::tracks` | o estado publicado (abaixo) |
| `on_ready`, `on_ended`, `on_error`, `on_tracks` | ações |

`::state` muda até 4 vezes por segundo; `::tracks`, só quando as faixas mudam. São tipos que o motor já traz,
para o `glacier check` conferir `@tocando.posicoa`:

```luau
type VideoState = {
  status: "idle" | "loading" | "playing" | "paused" | "buffering" | "ended" | "error",
  position: number, duration: number, buffered: number, seekable: boolean,
  volume: number, muted: boolean, speed: number, error: string,
}
type VideoTracks = {
  audio: { VideoTrack }, subtitles: { VideoTrack }, video: { VideoTrack }, chapters: { VideoChapter },
}
```

A primitiva mede `fill` por natureza, então fica fora do embrulho genérico de fundo e borda (a armadilha do
`Length::Fill` do [`PRIMITIVAS.md`](PRIMITIVAS.md)).

**O desenho** é um `shader::Program` do `iced`. No renderizador de software (`tiny-skia`) o `iced` **ignora**
shaders, com um aviso no log; ali o quadro vai por uma `image`, com teto de 480 linhas.

### 2.3 As peças, e o player pronto feito com elas

Decisão do dono em 2026-12-30: como no HTML, o motor entrega **blocos simples** que se combinam por markup,
estilo e script, para que cada app tenha um player com personalidade própria. O `videoplayer` é uma montagem
desses blocos, sem usar nada privado; se ele precisar de algo que um app não tem, falta uma peça.

| Peça | |
|---|---|
| `video` com `gestures` | a imagem e o que o ponteiro e o dedo fazem nela |
| `seekbar` | a barra; as partes são filhos, com a aparência da classe de cada um |
| `idlearea` | a ociosidade e o ponteiro escondido |
| `flash` | o aviso rápido |
| `svg("glacier:…")`, `duration()`, `percent()` | ícones e textos |
| `window.toggle_fullscreen("id")` | a tela cheia de um nó só |

O `videoplayer` muda pelos `--player-*`, por `features`, pelos `slot`s (`top`, `start`, `end`, `controls` e o sem
nome) e pelo catálogo de textos. No lugar do `keymap` do primeiro desenho, um `shortcut` do app escrito antes
vence, e `shortcuts = false` tira todos. Ver o [`VIDEO.md`](VIDEO.md).

### 2.4 O Luau

```lua
video.play("filme")   video.pause("filme")   video.toggle("filme")   video.stop("filme")
video.seek("filme", 90)               video.seek("filme", -10, { relative = true })
video.set("filme", { speed = 1.5, volume = 0.8, subtitle_delay = 0.3 })
video.select("filme", "subtitles", 3) -- o id que vem em VideoTracks; nil desliga
video.add_subtitle("filme", caminho, { lang = "pt-BR", title = "OpenSubtitles", select = true })
video.screenshot("filme", { path = destino, subtitles = false })
video.state("filme")  video.tracks("filme")  video.info("filme")  video.available()
```

O nome não pode ser `media`: esse global já é o do viewport. As ações no markup seguem o `audio`:
`on_click = "video:toggle:filme"`.

`video.set` aceita uma **lista fechada** de campos. Uma porta para propriedades cruas da mpv daria ao script
acesso a arquivos e a execução de comandos, e prenderia os apps à libmpv.

---

## 3. O que já foi provado

Num contêiner Ubuntu 24.04, 4 núcleos, sem placa de vídeo, com a libmpv 0.37 e o FFmpeg 6.1 do sistema.

**A ligação com a tela.** Um protótipo com `iced` 0.14 abre a libmpv por `dlopen`, recebe o quadro em software
e o desenha por um `shader`. Um vídeo de 24 quadros por segundo saiu a 24,0, com a legenda acentuada no
quadro e um texto e um `slider` do `iced` por cima. O envio da textura levou 0,79 ms.

**O custo do quadro em software** (média e pior caso):

| Vídeo | Quadro pedido | Média | Pior | CPU do processo |
|---|---|---|---|---|
| 1080p H.264, com legenda | 1920×1080 | 2,5 ms | 6,3 ms | 22% de um núcleo |
| 1080p H.264 | 1280×720 | 1,6 ms | 2,4 ms | 16% |
| 4K HEVC 10 bits | 3840×2160 | 11,0 ms | 22,7 ms | 137% |
| 4K HEVC 10 bits | 1920×1080 | 4,1 ms | 11,0 ms | 103% |

São vídeos sintéticos, mais leves de decodificar que um filme. Um quadro a 24 por segundo tem 41,6 ms.

**Os formatos.** Tocaram, com vídeo e som: MP4, MKV, AVI, 3GP, MOV, WMV, FLV, MPG, TS, WebM, OGV, com H.264,
H.265 de 10 bits, AV1, VP8, MPEG-4 parte 2, MPEG-2, H.263, WMV, Theora e Sorenson; e AAC, MP3, AC-3, Opus,
Vorbis, WMA e MP2.

**Os controles.** De 36 ajustes tentados com o vídeo tocando, 35 foram aceitos (atrasos, velocidade, estilo
da legenda, imagem, giro, repetição de trecho, equalizador, normalização, repasse de áudio, gravação). Aceitar
não é conferir o resultado na tela: isso é de cada fase. Recusado, só o atraso da **segunda** legenda, que
pede uma libmpv mais nova.

### O que não foi provado

1. **A Intel HD 2500 do dono** (medida depois, na F0: passou). É a máquina mais fraca que o player precisa
   atender, e nenhuma medida acima vale para ela. A grade do popcorn-time-rs roda ali a 60 quadros por segundo com a placa ativa
   (`docs/ROLAGEM.md` de lá), o que é bom sinal. É o portão da F0.
2. **Decodificação pela placa.** O contêiner não tem uma.
3. **Som de verdade.** A saída foi nula; a sincronia com um dispositivo real não foi vista.
4. **Windows, macOS e Android.**

---

## 4. O que o player faz

As colunas dizem de onde vem o item. **PT** é o cliente antigo do Popcorn Time: o repositório oficial foi
refeito em Tauri e não tem mais player, então a referência é o código da 0.5.1, a última da linha antiga. (Ela
roda em NW.js, parente do Electron.) **VLC** é o que se espera de um player completo.

### 4.1 Reprodução

| Função | PT | VLC | Fase |
|---|---|---|---|
| Tocar, pausar, parar, clicar no vídeo para pausar | ✔ | ✔ | F2 |
| Barra de posição com o tempo sob o cursor | ✔ | ✔ | F3 |
| Trecho já baixado na barra | ✔ | — | F3 |
| Avançar e voltar 5 s, 1 min, 10 min | ✔ | ✔ | F3 |
| Velocidade de 0,25× a 4×, sem mudar o tom da voz | ✔ | ✔ | F3 |
| Volume, mudo, roda do mouse; acima de 100% | parte | ✔ | F3 |
| Retomar de onde parou (`start`) | parte | ✔ | F2 |
| Quadro a quadro, para a frente e para trás | — | ✔ | F6 |
| Repetir o vídeo; repetir um trecho (A–B) | — | ✔ | F6 |
| Capítulos: marcas na barra e menu | — | ✔ | F6 |
| Ir para um tempo digitado | — | ✔ | F6 |
| Fila de reprodução, com ordem e repetição | — | ✔ | F6 |

### 4.2 Legendas

| Função | PT | VLC | Fase |
|---|---|---|---|
| Ligar, desligar e trocar de faixa embutida | ✔ | ✔ | F4 |
| Abrir arquivo: SRT, ASS/SSA, VTT, SUB, SMI | parte | ✔ | F4 |
| Soltar o arquivo sobre a janela | ✔ | ✔ | F4 |
| Legendas em imagem: PGS (Blu-ray) e VobSub (DVD) | — | ✔ | F4 |
| Atraso: 0,1 s, 1 s, 5 s | ✔ | ✔ | F4 |
| Tamanho, cor, fonte, negrito, contorno, fundo | ✔ | ✔ | F4 |
| Posição na vertical | ✔ | ✔ | F4 |
| Codificação detectada, ou escolhida quando sai errada | ✔ | ✔ | F4 |
| Legenda dentro de `.zip` ou `.gz` | ✔ | — | F4 |
| Legenda ao lado do vídeo, de mesmo nome | — | ✔ | F4 |
| Idioma preferido; legendas forçadas | ✔ | ✔ | F4 |
| Pular para a fala anterior ou a seguinte | — | ✔ | F6 |
| Duas legendas ao mesmo tempo | — | ✔ | F6 |
| Acertar o atraso ouvindo: "ouvi agora", "li agora" | — | ✔ | F6 |
| Acertar a taxa de quadros (23,976 × 25) | — | ✔ | F6 |

O estilo ASS do autor é respeitado por padrão; "usar o meu estilo" é uma opção.

### 4.3 Áudio e imagem

| Função | PT | VLC | Fase |
|---|---|---|---|
| Trocar a faixa de áudio; idioma preferido | — | ✔ | F3 |
| Atraso do áudio | — | ✔ | F5 |
| Escolher o dispositivo de saída | — | ✔ | F5 |
| Repasse de AC-3 e DTS ao receiver | ✔ | ✔ | F5 |
| Normalizar o volume (modo noite) | — | ✔ | F5 |
| Equalizador de 10 bandas com predefinições | — | ✔ | F5 |
| Estéreo, mono, trocar canais | — | ✔ | F5 |
| Brilho, contraste, saturação, matiz, gama | ✔ | ✔ | F5 |
| Zoom; encher a tela cortando as bordas | ✔ | ✔ | F5 |
| Proporção: automática, 16:9, 4:3, 21:9 | — | ✔ | F5 |
| Girar e espelhar; desentrelaçar | — | ✔ | F5 |
| Foto do quadro | — | ✔ | F6 |
| Gravar o que está tocando | — | ✔ | F6 |

### 4.4 Janela e sistema

| Função | PT | VLC | Fase |
|---|---|---|---|
| Tela cheia, por botão, tecla e duplo clique | ✔ | ✔ | F2 |
| Controles e cursor somem sem movimento | ✔ | ✔ | F3 |
| Aviso rápido na tela ("Volume 80%") | ✔ | ✔ | F3 |
| Janela em 50%, 100% e 200% do vídeo | ✔ | ✔ | F6 |
| Mini-player numa janela própria, sempre no topo | parte | ✔ | F6 |
| Não apagar a tela durante o vídeo | ✔ | ✔ | F3 |
| Teclas de mídia e o player do sistema (MPRIS, SMTC) | parte | ✔ | F6 |
| Dados técnicos: codecs, bitrate, quadros perdidos | — | ✔ | F6 |
| Miniatura do quadro ao passar na barra | — | — | F6 |
| Transmitir (Chromecast, DLNA) | ✔ | ✔ | F10 |

No PT, só o último vídeo retoma de onde parou, e a legenda ASS vira SRT, sem o estilo. "Sempre no topo" e o não apagar a tela vêm da janela e do navegador embutido, e não do player.

### 4.5 Atalhos padrão

Os do cliente antigo valem onde existiam, para quem vem dele:

| Tecla | Ação |
|---|---|
| `Espaço`, `P` | tocar e pausar |
| `←` `→` / com `Shift` / com `Ctrl` | 5 s / 1 min / 10 min |
| `↑` `↓`, roda do mouse | volume |
| `M` / `F` / `C` | mudo / tela cheia / encher a tela |
| `V` / `G` `H` | legenda liga e desliga / atraso +0,1 s e −0,1 s (`Shift`: 1 s; `Ctrl`: 5 s) |
| `J` `K` `L` | mais devagar / normal / mais rápido |
| `W` `E` | zoom |
| `0` `1` `2` | janela em 50%, 100%, 200% |
| `Shift`+`1` a `8` | contraste, brilho, matiz, saturação |
| `,` `.` | quadro a quadro (novo) |
| `A` / `S` | faixa de áudio / foto (novos) |
| `Esc` | sai da tela cheia; depois, fecha |

Só valem com o player na tela e sem foco num campo de texto.

### 4.6 Formatos

O que o FFmpeg embutido na libmpv abre, sem conversão:

- **Contêineres:** MP4, M4V, MOV, MKV, WebM, AVI, 3GP, 3G2, WMV, ASF, FLV, F4V, MPG, MPEG, VOB, TS, M2TS,
  MTS, OGV, OGM, RM, RMVB, DIVX, MXF, HLS (`.m3u8`).
- **Vídeo:** H.264, H.265, AV1, VP8, VP9, MPEG-1/2/4, DivX, Xvid, H.263, WMV, VC-1, Theora, RealVideo, MJPEG,
  ProRes.
- **Áudio:** AAC, MP3, AC-3, E-AC-3, DTS, TrueHD, Opus, Vorbis, FLAC, ALAC, WMA, PCM. Um arquivo só de áudio
  também abre.

Os do §3 foram testados; o resto depende de como a libmpv da máquina foi compilada, e a F1 os cobre com uma
matriz. **Fora:** conteúdo com DRM (Netflix e afins), menus de DVD e Blu-ray, YouTube.

---

## 5. O que falta no motor

Lido no código da 0.200. São capacidades de uso geral, e entram por conta própria:

| Falta | Hoje | O que fazer |
|---|---|---|
| Tela cheia | não existe | `window.fullscreen()`, `window.toggle_fullscreen()`, `@glacier_window_fullscreen`; o `iced` tem `set_mode` |
| Sempre no topo em execução | só ao abrir | `window.always_on_top(…)`; o `iced` tem `set_level`. O Wayland não permite |
| Soltar arquivo do sistema | não existe | `on_file_drop` numa caixa; o `iced` entrega `FileDropped` |
| Esconder o cursor | sem valor no `cursor` | `cursor = none` |
| Ociosidade do ponteiro | não existe | `on_idle(ms)` e `on_active`, no estado do widget |
| Impedir o descanso de tela | não existe | `inhibit_sleep`: D-Bus no Linux (o `zbus` já está na árvore), API do Windows |
| Teclas de mídia do teclado | não conferido | nomes no `keys.rs` |

### Cuidados já conhecidos

- **`LC_NUMERIC`.** A libmpv recusa iniciar se o separador decimal do processo não for o ponto. O GTK da
  bandeja muda isso, e o `src/tray.rs` já desfaz. A ordem entre as duas threads precisa ser garantida.
- **Compiladas × interpretadas.** Um `NodeType` novo entra no compilador de telas, e um builtin novo refaz o
  `src/builtins/compilado.rs`.
- **O painel de menus tem de abrir por cima do vídeo.** Vídeo em `shader` é um nó como outro; no protótipo a
  camada de cima funcionou. Falta conferir `popover` e diálogo.
- **Espaço de cor.** O `iced` escolhe entre superfície sRGB e linear conforme a feature `web-colors`. O shader
  lê o formato do alvo; um erro aqui aparece como imagem lavada.

---

## 6. As fases

Cada uma deixa algo que funciona. As de F0 a F4 já substituem o player externo.

### F0: medir na máquina do dono (o portão)

- [x] O protótipo do §3 refeito como exemplo, com relatório: quadros perdidos, tempo do quadro, envio, CPU.
  Está no popcorn-time-rs, em `examples/prova_video`: é ele que tem o `wgpu-hal` corrigido, e sem a correção
  a HD 2500 desenha na CPU e o `iced` ignora o shader.
- [x] Rodar na HD 2500, em janela e em tela cheia.
- [x] Conferir de ouvido a sincronia do som (`--ver`): sincronizado e fluido, segundo o dono.
- [ ] Decodificar pela placa: falta um H.264. A HD 2500 não decodifica H.265.

**Medido na HD 2500 em 2026-12-30**, com um filme em 1080p H.265 de 10 bits a 23,976 quadros por segundo,
libmpv 0.41, tela de 1600×900, tudo decodificado pela CPU:

| | Quadro | Perdeu | Desenho (média/p95) | Envio (média/p95) | CPU |
|---|---|---|---|---|---|
| Janela | 1280×720 | 0,0% | 3,8/6,1 ms | 0,7/0,9 ms | 87% de um núcleo |
| Tela cheia | 1600×900 | 0,0% | 5,2/7,1 ms | 1,0/1,3 ms | 94% |
| Tela cheia, 720 linhas | 1280×720 | 0,3% | 3,7/6,0 ms | 0,7/0,8 ms | 83% |

Passou com um vídeo mais pesado que o do critério. A tela tem 900 linhas, então o quadro de 1080 não foi
medido ali.

**Passa se** 1080p H.264 a 24 quadros por segundo tocar em tela cheia sem perder mais de 1% dos quadros.
**Se não passar:** baixar o quadro para 720 linhas e medir de novo; depois, mandar YUV e converter no shader;
por fim, antecipar a F8. Nada mais começa antes disto.

### F1: `glacier-media`

- [x] `Motor`, `Pintor`, `Fonte`, `Comando`, `Evento`, `Recursos`, sessões e threads.
- [x] A libmpv por `dlopen`, com mensagem que diz como instalar em cada sistema.
- [x] Configuração segura de partida (§8).
- [x] O motor falso, com relógio controlado pelo teste.
- [x] A matriz de formatos: 15 arquivos de 2 s gerados pelo `ffmpeg` na hora, nenhum guardado no repositório.

**Pronto quando** um programa de terminal, sem `iced`, abre cada formato, avança, troca de faixa e fecha sem
vazar thread nem memória em 200 aberturas seguidas.

**Medido na nuvem em 2026-12-30** (`cargo run -p glacier-media --example media -- --repetir 200 arquivo`): da
50ª à 200ª abertura, as threads ficaram em 1 e a memória foi de 139,9 para 140,4 MB. Os testes passam com a
mpv 0.37 (`libmpv.so.2`) e com a 0.34 do Ubuntu 22.04 (`libmpv.so.1`), que fica como o mínimo. Windows, macOS
e Android só foram compilados.

**A segurança, provada retirando cada proteção:** sem `access-references=no`, um EDL chamado `filme.mkv` abre
outro arquivo do disco; sem a lista de protocolos vazia, um `ffconcat` faz o mesmo. O gancho `on_load` é uma
segunda camada contra playlists. **Fica um limite:** um servidor em `127.0.0.1` que redirecione para fora é
seguido, porque o FFmpeg não separa os dois casos.

### F2: a primitiva `video` e a tela cheia

- [x] A feature `video`, o nó nas três paradas (`parser`, `eval`, `widget`), o shader e a reserva em `image`.
- [x] `::state`, `::tracks`, os eventos, as ações e o global Luau.
- [x] Tela cheia no motor; `poster`; `fit`.
- [x] A sessão acompanha o nó: sair da tela fecha, e trocar de tela não toca em segundo plano.

**Pronto quando** `examples/video` toca um arquivo em janela e em tela cheia, `GLACIER_PERF=1` mostra que a
`view` não roda por quadro, e um app sem a biblioteca abre e mostra o erro.

Feito em 2026-12-30, conferido numa janela no Xvfb (placa, `tiny-skia`, sem a libmpv, dentro de um
`scrollable`, fechando enquanto toca) e na máquina do dono, que aprovou no mesmo dia. O que mudou em relação ao desenho:

- A chave da tela cheia é `@glacier_window_fullscreen`, como a da janela maximizada.
- `VideoState` e `VideoTracks` são tipos que o `glacier check` já conhece, e `video.state("x")` serve de valor
  inicial no ViewModel.
- Quem abre a sessão é o widget, e não a avaliação: `check`, prévia e testes não tocam som.

### F3: o `videoplayer`

- [x] Barra, tempo, volume, velocidade, faixas de áudio, avisos, atalhos, trecho baixado.
- [x] Ociosidade, cursor escondido, impedir o descanso de tela.
- [x] Tokens nos quatro temas, `slot`s, traduções, leitor de tela.
- [x] Tela estreita, com toque: toque duplo nas laterais, arrasto na barra.

**Pronto quando** o dono olhar a janela e aprovar: teste de árvore não prova desenho.

Feito em 2026-12-30 e conferido numa janela no Xvfb; **falta o dono olhar a janela**. Não conferido em máquina
de verdade: o descanso de tela (no contêiner não há área de trabalho) e o toque com o dedo (só por teste).

- A árvore do `videoplayer` cabe em 512 KB de pilha em release. Em debug, cada nível gasta uns 180 KB (o
  `render_node`, desde antes): passa de 1 MB, que é a pilha padrão no Windows. A F7 precisa olhar isso.
- A legenda fica atrás da barra quando ela aparece. Subi-la é da F4.

### F4: legendas

- [x] Tudo da F4 no §4.2. O `on_file_drop` virou a peça `filedrop`: um atributo em todo nó prometeria uma área, e
  o sistema não diz onde o arquivo está.
- [x] Um painel de estilo com amostra (`subtitlestyle`), e o estilo guardado pelo app.
- [x] Testes com SRT em Latin-1, UTF-8, UTF-16 e CP1251, ASS com estilo, e PGS.

Feito em 2026-12-30 e conferido numa janela no Xvfb; **falta o dono olhar a janela** (a da F3 também).

- **Soltar o arquivo não funciona no Wayland**: o `winit` 0.30 não o entrega. O botão "Abrir arquivo" cobre a falta.
  No X11 o `filedrop` foi testado com o evento do `winit`, e não com um gerenciador de arquivos de verdade.
- Conferido com a libmpv 0.37. Os nomes novos de opção da 0.39 em diante estão no código, sem teste.

**Aqui o popcorn-time-rs troca de player.**

### F5: áudio e imagem

- [ ] Tudo da F5 no §4.3, num painel "Ajustes" do player, com "restaurar".

### F6: o que um player completo tem

- [ ] Os itens da F6 no §4, em entregas separadas.
- [ ] Miniaturas na barra: uma segunda sessão muda, só para **arquivo no disco**. Num torrent, ela mudaria a
  ordem do que se baixa.

### F7: empacotar

- [ ] `glacier-build` copia a libmpv para o lado do executável no Windows, de uma versão fixada por hash.
- [ ] Os presets da CLI declaram a dependência no `.deb`; a doc cobre Fedora, Arch e Flatpak.
- [x] O mínimo é a mpv 0.34, conferida na F1.
- [ ] Os textos de licença vão no pacote.

### F8: o quadro pela GPU (opcional, com portão)

- [ ] A libmpv desenha por OpenGL num contexto próprio, e a textura chega ao `wgpu` sem passar pela memória.
- [ ] Linux primeiro (dma-buf); Windows depois.

**Entra se** 4K HEVC de 10 bits gastar menos da metade da CPU do software. Traz também o HDR correto. O
software continua como reserva automática.

### F9: Android

- [ ] Protótipo antes de tudo: libmpv para `arm64-v8a`, decodificação por MediaCodec, saída de áudio.
- [ ] Foco de áudio (uma ligação pausa), tela acesa, rotação, segundo plano.

Até lá, o app do VLC segue sendo o player no Android.

### F10: transmitir

- [ ] Chromecast e DLNA num crate à parte, `glacier-cast`: o player só troca de alvo. Só o que a TV já toca,
  sem conversão.

**Ordem:** F0 → F1 → F2 → F3 → F4 → F7, e depois F5, F6, F8, F9 e F10 na ordem que o uso pedir.

Em cada fase que chega à tela, o de sempre: `docs/VIDEO.md`, `crates/glacier-cli/referencia/`,
`glacier.d.luau`, o `AGENTS.md` dos presets, as extensões de editor, o CHANGELOG e um exemplo.

---

## 7. As decisões do dono

Aceitas em 2026-12-30:

| | Decidido | Se for o contrário |
|---|---|---|
| **Vídeo por URL** (§1.5) | aceitar com `network = true` | só arquivo e `127.0.0.1`; cada app que quiser rede escreve uma `Fonte` |
| **Licença da libmpv no Windows** | embutir uma compilação LGPL | com uma compilação GPL, o pacote do app inteiro precisa ser compatível com a GPL |
| **Player externo** | mantê-lo como opção | sem a libmpv instalada, o app não toca |

Sobre a licença: a mpv é GPL por padrão e LGPL quando compilada com `-Dgpl=false`, junto de um FFmpeg também
sem as partes GPL. O glacier-ui não leva código dela; quem distribui a biblioteca é o app. No Linux ela vem da
distribuição. Uma LGPL com proveniência que dê para conferir no Windows talvez precise ser compilada por nós.

---

## 8. Segurança

Hoje um vídeo malformado derruba o VLC. Com o player dentro, ele derruba **o app**, e uma falha num
decodificador roda com as permissões do app. Num cliente de torrent, o arquivo vem de um desconhecido.

- **Nada além de tocar.** Sem scripts, sem ler a configuração do usuário (`config=no`, `load-scripts=no`), sem
  `yt-dlp`, sem atalhos próprios, protocolos numa lista fechada.
- **Sem seguir referências.** Um MKV pode apontar para outros arquivos, e uma playlist, para outros endereços:
  desligado, com teste para cada caso.
- **Legenda é entrada hostil também.** Teto de tamanho, e fontes embutidas só na memória.
- **Biblioteca atualizada.** No Linux, a da distribuição recebe correções sozinha; a do Windows é nossa
  responsabilidade a cada release.
- **Processo separado** para o decodificador é a proteção de verdade. O `Motor` permite: o quadro iria por
  memória compartilhada. Fica fora das fases acima, e é o primeiro reforço a considerar se o risco pesar.

---

## 9. Os riscos

| Risco | Sinal | Resposta |
|---|---|---|
| A HD 2500 não acompanha | F0 | os três passos da F0 |
| A janela inteira redesenha a cada quadro | `GLACIER_PERF` alto com menus abertos | tela do player sem mais nada; mini-player em janela própria |
| 4K em software | quadros perdidos no painel técnico | teto de 1080 linhas; decodificação pela placa; F8 |
| HDR com cor errada em software | tela acinzentada | dizer no painel técnico; F8 corrige |
| Torrent sem a parte pedida | leitura parada | estado `buffering`, prazo de rede largo, cancelar no *seek* |
| libmpv ausente ou velha | erro ao abrir | mensagem com o comando de instalação; player externo |
| O `iced` muda a API do shader | não compila na 0.15 | tudo que toca `wgpu` num arquivo só |

---

## 10. Os testes

- **`glacier-media`, com o motor falso:** estado, fila, sessões, cancelamento. Rápidos e sem biblioteca.
- **`glacier-media`, com a libmpv:** a matriz de formatos, os controles e a segurança, com saída nula de som. Sem
  a libmpv ou o `ffmpeg` eles avisam e passam; na CI, falham.
- **A árvore avaliada:** o `video` está lá, com o nome da chave e não o valor; o menu de legendas mostra o que
  o motor falso anuncia; um recurso ausente some da barra.
- **`glacier test` dos apps:** o motor falso é o padrão, com `tela:video("filme"):advance(60)` e
  `:finish()`. Um app testa "acabou, vai para o próximo" sem vídeo nenhum.
- **Em janela:** `Xvfb` na nuvem para o desenho, e o dono na máquina dele para sincronia, som e fluidez, que
  nenhum teste automático mostra.
