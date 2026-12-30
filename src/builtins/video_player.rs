/// `VideoPlayer`: um player pronto — barra, menus, atalhos, tela cheia — em uma linha.
///
/// ```gv
/// videoplayer(name = filme, src = @arquivo, title = @titulo, autoplay = true)
/// ```
///
/// # Ele não tem nada de seu
///
/// É uma montagem, em markup, de peças que qualquer app usa: o `video` com `gestures`, a
/// `seekbar`, a `idlearea`, o `flash`, os ícones `glacier:…`, as ações `video.*` e o
/// `window.toggle_fullscreen(id)`. Quem quer outro player escreve outro, com as mesmas; o
/// `examples/players` tem três. Uma peça que só este arquivo soubesse usar seria um defeito.
///
/// # Como mudá-lo sem refazê-lo
///
/// - **Cores e medidas**: os `--player-*` no `:root` do app (`accent`, `text`, `muted`,
///   `surface`, `hover`, `rail`, `buffered`, `radius`), ou as classes `.player-*`.
/// - **O que aparece**: `features`, a lista dos controles.
/// - **Pedaços**: os slots `top`, `start`, `end` e `controls` (a barra inteira), e o anônimo,
///   que fica entre o vídeo e os controles.
/// - **Teclas**: um `shortcut` do app escrito antes vence; `shortcuts = false` tira todos.
/// - **Frases**: a chave `glacier.player.*` no catálogo do app.
use crate::component::{Component, Context, Template};

pub struct VideoPlayer;

/// Um menu da barra: o botão, e o painel que abre em cima dele.
fn menu(estado: &str, icone: &str, frase: &str, itens: &str) -> String {
    format!(
        r#"
          popover(::value = @{estado}, placement = top, align = end, offset = 8) {{
            button(slot = anchor, class = player-button, tooltip_position = top, :tooltip = @{estado} ? "" : t("glacier.player.{frase}"), :aria_label = t("glacier.player.{frase}")) {{
              svg(source = "glacier:{icone}", class = player-icon)
            }}
            column(class = player-menu) {{
              container(class = player-menu-title) {{ text(t("glacier.player.{frase}"), class = player-menu-name) }}
              {itens}
            }}
          }}"#
    )
}

fn template() -> String {
    let velocidades: String = ["0.5", "0.75", "1", "1.25", "1.5", "2"]
        .iter()
        .map(|v| {
            format!(
                "button(\"{v}×\", class = player-item, :class.player-item--on = @filme.speed == {v}, on_click = video.speed(@name, {v}))\n"
            )
        })
        .collect();
    let faixa = |lista: &str, tipo: &str| {
        format!(
            r#"each @faixas.{lista} as f (key = id) {{
                button(@f.title ? "@f.title @f.lang" : (@f.lang ? @f.lang : t("glacier.player.track", n = @f.id)), class = player-item, :class.player-item--on = @f.selected, on_click = video.select(@name, "{tipo}", @f.id))
              }}"#
        )
    };
    let sem = r#"button(t("glacier.player.no_subtitles"), class = player-item, on_click = video.select(@name, "subtitles"))"#;
    TEMPLATE
        .replace(
            "%VELOCIDADE%",
            &menu("menu_velocidade", "speed", "speed", &velocidades),
        )
        .replace(
            "%AUDIO%",
            &menu("menu_audio", "audio", "audio", &faixa("audio", "audio")),
        )
        .replace(
            "%LEGENDA%",
            &menu(
                "menu_legenda",
                "subtitles",
                "subtitles",
                &format!("{sem}\n{}", faixa("subtitles", "subtitles")),
            ),
        )
}

const TEMPLATE: &str = r##"
component {
  props {
    name: string = "player"
    src: string = ""
    title: string = ""
    poster: string = ""
    start: any = 0
    autoplay: bool = false
    loop: bool = false
    muted: bool = false
    volume: any = 1
    speed: any = 1
    subtitle: string = ""
    subtitle_lang: any = ""
    audio_lang: any = ""
    network: bool = false
    fit: string = "contain"
    max_render_height: any = 1080
    keep_awake: bool = true
    gestures: any = true
    shortcuts: bool = true
    features: any = "play volume time speed audio subtitles fullscreen"
    hide_after: any = 2500
    width: any = "fill"
    height: any = "fill"
    class: string = ""
    state: string = ""
    tracks: string = ""
    on_ready: action = ""
    on_ended: action = ""
    on_error: action = ""
    on_tracks: action = ""
  }
  state {
    filme = {}
    faixas = {}
    parado = false
    sob = 0
    menu_velocidade = false
    menu_audio = false
    menu_legenda = false
  }

  container(id = "player-{name}", class = "player {class}", width = @width, height = @height) {
    style(global = true) {
      .player { container: true; }
      .player-title { size: 15; color: var(--player-text, #FFFFFF); }
      .player-top { padding: 10 14; spacing: 10; background: var(--player-surface, #000000A6); cursor: default; }
      .player-bar { padding: 4 10 8 10; spacing: 2; background: var(--player-surface, #000000A6); cursor: default; }
      .player-row { spacing: 2; }
      .player-button { background: #00000000; color: var(--player-text, #FFFFFF); border_width: 0; border_radius: var(--player-radius, 6); padding: 7; }
      .player-button:hover { background: var(--player-hover, #FFFFFF2E); }
      .player-icon { color: var(--player-text, #FFFFFF); width: 20; height: 20; }
      .player-time { padding: 0 8; }
      .player-clock { size: 13; color: var(--player-text, #FFFFFF); }
      .player-volume { width: 84; }
      .player-rail { height: 4; border_radius: 2; background: var(--player-rail, #FFFFFF40); }
      .player-buffered { height: 4; border_radius: 2; background: var(--player-buffered, #FFFFFF59); }
      .player-played { height: 4; border_radius: 2; background: var(--player-accent, var(--primary, #4C9AFF)); }
      .player-thumb { width: 12; height: 12; border_radius: 6; background: var(--player-accent, var(--primary, #4C9AFF)); }
      .player-tip { padding: 3 7; border_radius: 4; background: var(--player-tip, #000000D9); }
      .player-tip-text { size: 12; color: var(--player-text, #FFFFFF); }
      .player-menu { width: 200; padding: 6; spacing: 2; border_radius: var(--player-radius, 6); background: var(--player-menu, #1E1E22F2); }
      .player-menu-title { padding: 4 8; }
      .player-menu-name { size: 12; color: var(--player-muted, #FFFFFF99); }
      .player-item { width: fill; size: 13; padding: 6 8; border_width: 0; border_radius: 4; background: #00000000; color: var(--player-text, #FFFFFF); }
      .player-item:hover { background: var(--player-hover, #FFFFFF2E); }
      .player-item--on { color: var(--player-accent, var(--primary, #4C9AFF)); }
      .player-big { background: var(--player-surface, #000000A6); border_width: 0; border_radius: 36; padding: 18; }
      .player-big:hover { background: var(--player-menu, #1E1E22F2); }
      .player-big-icon { color: var(--player-text, #FFFFFF); width: 36; height: 36; }
      .player-wait { color: var(--player-text, #FFFFFF); width: 44; height: 44; }
      .player-note { padding: 6 12; border_radius: 6; background: var(--player-tip, #000000D9); }
      .player-note-text { size: 16; color: var(--player-text, #FFFFFF); }
      .player-retry { size: 15; padding: 8 14; border_width: 0; border_radius: 6; background: var(--player-tip, #000000D9); color: var(--player-text, #FFFFFF); }
      .player-notes { padding: 16; }
      @container (min-width: 521) {
        .player-narrow { display: none; }
      }
      @container (max-width: 520) {
        .player-volume { display: none; }
        .player-time { padding: 0 2; }
        .player-clock { size: 12; }
      }
    }

    column(width = fill, height = fill) {
      if @shortcuts {
        shortcut(key = space, on_press = video.toggle(@name))
        shortcut(key = p, on_press = video.toggle(@name))
        shortcut(key = left, on_press = video.skip(@name, -5))
        shortcut(key = right, on_press = video.skip(@name, 5))
        shortcut(key = "shift+left", on_press = video.skip(@name, -60))
        shortcut(key = "shift+right", on_press = video.skip(@name, 60))
        shortcut(key = "ctrl+left", on_press = video.skip(@name, -600))
        shortcut(key = "ctrl+right", on_press = video.skip(@name, 600))
        shortcut(key = up, on_press = video.volume_by(@name, 0.05))
        shortcut(key = down, on_press = video.volume_by(@name, -0.05))
        shortcut(key = m, on_press = video.toggle_mute(@name))
        shortcut(key = j, on_press = video.speed_by(@name, -1))
        shortcut(key = k, on_press = video.speed(@name, 1))
        shortcut(key = l, on_press = video.speed_by(@name, 1))
        shortcut(key = a, on_press = video.next_audio(@name))
        shortcut(key = v, on_press = video.toggle_subtitles(@name))
        shortcut(key = f, on_press = window.toggle_fullscreen("player-@name"))
        if @app.glacier_window_fullscreen {
          shortcut(key = escape, on_press = window.exit_fullscreen())
        }
      }

      idlearea(
        ::idle = @parado,
        after = @hide_after,
        :hold = @filme.status != "playing" || @menu_velocidade || @menu_audio || @menu_legenda,
      ) {
        stack(width = fill, height = fill) {
          video(
            name = @name, src = @src, start = @start, autoplay = @autoplay, loop = @loop, muted = @muted,
            volume = @volume, speed = @speed, subtitle = @subtitle, subtitle_lang = @subtitle_lang,
            audio_lang = @audio_lang, network = @network, fit = @fit, max_render_height = @max_render_height,
            poster = @poster, keep_awake = @keep_awake, gestures = @gestures, fullscreen_target = "player-{name}",
            ::state = @filme, ::tracks = @faixas, :mirror_state = "{state}", :mirror_tracks = "{tracks}",
            on_ready = @on_ready, on_ended = @on_ended, on_error = @on_error, on_tracks = @on_tracks,
            width = fill, height = fill
          )
          slot

          container(width = fill, height = fill, align_x = center, align_y = center) {
            if @filme.status == "loading" || @filme.status == "buffering" {
              spinner(class = player-wait)
            } else if @filme.status == "ended" {
              button(
                class = player-big,
                on_click = video.play(@name),
                :aria_label = t("glacier.player.replay"),
              ) {
                svg(source = "glacier:replay", class = player-big-icon)
              }
            } else if @filme.status == "paused" {
              button(
                class = player-big,
                on_click = video.play(@name),
                :aria_label = t("glacier.player.play"),
              ) {
                svg(source = "glacier:play", class = player-big-icon)
              }
            } else if @filme.status == "playing" && !@parado {
              button(
                class = [player-big, player-narrow],
                on_click = video.pause(@name),
                :aria_label = t("glacier.player.pause"),
              ) {
                svg(source = "glacier:pause", class = player-big-icon)
              }
            }
          }

          column(width = fill, height = fill) {
            if !@parado && (@title || @slot_top) {
              row(class = player-top, width = fill, align_y = center) {
                text(@title, class = player-title, if = @title)
                space(width = fill)
                slot(name = top)
              }
            }
            column(class = player-notes, height = fill, spacing = 6) {
              flash(:value = @filme.status in ["playing", "paused"] ? "@filme.muted @filme.volume" : "") {
                container(class = player-note) {
                  text(
                    @filme.muted ? t("glacier.player.muted") : percent(@filme.volume),
                    class = player-note-text,
                  )
                }
              }
              flash(:value = @filme.status in ["playing", "paused"] ? @filme.speed : "") {
                container(class = player-note) {
                  text("{@filme.speed}×", class = player-note-text)
                }
              }
              if @filme.status == "error" {
                space(height = fill)
                button(t("glacier.player.retry"), class = player-retry, on_click = video.play(@name))
              }
            }
            if !@parado && @filme.status != "error" {
              column(class = player-bar, width = fill) {
                if @slot_controls {
                  slot(name = controls)
                } else {
                  seekbar(
                    position = @filme.position, duration = @filme.duration, buffered = @filme.buffered,
                    ::hover = @sob, on_seek = video.seek(@name), :aria_label = t("glacier.player.position")
                  ) {
                    container(slot = track, class = player-rail)
                    container(slot = buffered, class = player-buffered)
                    container(slot = played, class = player-played)
                    container(slot = thumb, class = player-thumb)
                    container(slot = tip, class = player-tip) {
                      text(duration(@sob), class = player-tip-text)
                    }
                  }
                  row(class = player-row, width = fill, align_y = center) {
                    if "play" in @features {
                      if @filme.status in ["playing", "buffering"] {
                        button(
                          class = player-button,
                          on_click = video.pause(@name),
                          tooltip_position = top,
                          :tooltip = t("glacier.player.pause"),
                          :aria_label = t("glacier.player.pause"),
                        ) {
                          svg(source = "glacier:pause", class = player-icon)
                        }
                      } else {
                        button(
                          class = player-button,
                          on_click = video.play(@name),
                          tooltip_position = top,
                          :tooltip = t("glacier.player.play"),
                          :aria_label = t("glacier.player.play"),
                        ) {
                          svg(source = "glacier:play", class = player-icon)
                        }
                      }
                    }
                    slot(name = start)
                    if "volume" in @features {
                      button(
                        class = player-button,
                        on_click = video.toggle_mute(@name),
                        tooltip_position = top,
                        :tooltip = @filme.muted ? t("glacier.player.unmute") : t("glacier.player.mute"),
                        :aria_label = @filme.muted ? t("glacier.player.unmute") : t("glacier.player.mute"),
                      ) {
                        svg(
                          :source = @filme.muted || @filme.volume == 0 ? "glacier:muted" : "glacier:volume",
                          class = player-icon,
                        )
                      }
                      seekbar(
                        :position = @filme.muted ? 0 : @filme.volume,
                        duration = 1,
                        on_seek = video.volume(@name),
                        live = true,
                        class = player-volume,
                        :aria_label = t("glacier.player.volume"),
                      ) {
                        container(slot = track, class = player-rail)
                        container(slot = played, class = player-played)
                        container(slot = thumb, class = player-thumb)
                      }
                    }
                    if "time" in @features {
                      container(class = player-time) {
                        if @filme.duration > 0 {
                          text(
                            "{duration(@filme.position)} / {duration(@filme.duration)}",
                            class = player-clock,
                          )
                        } else {
                          text(duration(@filme.position), class = player-clock)
                        }
                      }
                    }
                    space(width = fill)
                    slot(name = end)
                    if "speed" in @features {
                      %VELOCIDADE%
                    }
                    if "audio" in @features && len(@faixas.audio) > 1 {
                      %AUDIO%
                    }
                    if "subtitles" in @features && @faixas.subtitles is not empty {
                      %LEGENDA%
                    }
                    if "fullscreen" in @features {
                      button(
                        class = player-button,
                        on_click = window.toggle_fullscreen("player-@name"),
                        tooltip_position = top,
                        :tooltip = @app.glacier_window_fullscreen ? t("glacier.player.exit_fullscreen") : t("glacier.player.fullscreen"),
                        :aria_label = @app.glacier_window_fullscreen ? t("glacier.player.exit_fullscreen") : t("glacier.player.fullscreen"),
                      ) {
                        svg(
                          :source = @app.glacier_window_fullscreen ? "glacier:exit-fullscreen" : "glacier:fullscreen",
                          class = player-icon,
                        )
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
}
"##;

impl Component for VideoPlayer {
    fn name(&self) -> &str {
        "VideoPlayer"
    }

    fn template(&self) -> Template {
        Template::Inline(template())
    }

    fn update(&mut self, _action: &str, _value: Option<&str>, _ctx: &mut Context) {
        // Tudo aqui é ação do motor, ou da tela que o usa.
    }
}
