## Um app inteiro, comentado

Uma lista com filtro, contador e uma ação por linha — o esqueleto de nove em
cada dez telas. São três arquivos.

```gv
// views/servicos.gv
screen(title = Serviços, size = [720, 520], min_size = [480, 360]) {
  resources {
    link(rel = theme, href = "views/styles/theme.json")
    link(rel = stylesheet, href = "views/styles/app.gss")
    script(src = "scripts/servicos.luau")
  }
  column(class = tela) {
    row(class = topo) {
      text("Serviços", class = titulo)
      space
      // empurra o resto
      text("{ativos} de {total} ativos", class = contador)
    }
    /* `value` é o NOME da chave; `on_change` com o mesmo nome faz o motor
         gravar sozinho (passo 5 do ciclo de uma ação). */
    textinput(::value = @busca, on_change = filtrar(), placeholder = "filtrar…")
    /* Vazio e cheio são dois ramos do mesmo condicional. `is empty` cobre
         chave ausente, "" e array JSON sem elementos. */
    text("nenhum serviço encontrado", if = @visiveis is empty, class = vazio)
    scrollable(height = fill) {
      column(class = lista) {
        row(each = @visiveis as s, class = linha) {
          text("{s.nome}", class = nome)
          space
          badge(badge_text = @s.estado)
          button("alternar", class = btn, on_click = alternar(@s.id))
        }
      }
    }
  }
}
```

```lua
-- views/scripts/servicos.luau
--!strict
--!nolint FunctionUnused
-- (o motor chama estas funções pelo nome; o lsp não vê a chamada)

type Servico = { id: string, nome: string, ativo: boolean }

-- O DEPÓSITO: tipado, com a forma real do dado.
local servicos: { Servico } = {
    { id = "api",   nome = "api de borda",     ativo = true },
    { id = "fila",  nome = "fila de trabalhos", ativo = true },
    { id = "frio",  nome = "réplica fria",      ativo = false },
}

-- A VITRINE: projeta o depósito no ctx, já filtrado e com os derivados prontos.
local function publicar(): ()
    local busca = string.lower(ctx.busca or "")
    local visiveis, ativos = {}, 0

    for _, s in servicos do
        if s.ativo then ativos += 1 end
        if busca == "" or string.find(string.lower(s.nome), busca, 1, true) then
            table.insert(visiveis, {
                id = s.id,
                nome = s.nome,
                estado = if s.ativo then "ativo" else "parado",
            })
        end
    end

    ctx.visiveis = json.encode(json.array(visiveis))  -- json.array: lista vazia = []
    ctx.total    = #servicos
    ctx.ativos   = ativos
end

-- Chamado uma vez, quando a tela monta.
function init(): ()
    ctx.busca = ""
    publicar()
end

-- `on_change="filtrar"` — o texto novo chega como argumento.
function filtrar(texto: string): ()
    ctx.busca = texto
    publicar()
end

-- `on_click = alternar(@s.id)` — o id chega como argumento.
function alternar(id: string): ()
    for _, s in servicos do
        if s.id == id then
            s.ativo = not s.ativo
            toast({ message = `{s.nome}: {if s.ativo then "ativo" else "parado"}`, kind = "info" })
            break
        end
    end
    publicar()
end
```

```gss
/* views/styles/app.gss — só aparência */
:root {
  --fraco:  #7F849C;
  --linha:  #313244;
}

.tela     { width: fill; height: fill; padding: 16; spacing: 12; }
.topo     { width: fill; align_y: center; spacing: 12; }
.titulo   { size: 18; bold: true; }
.contador { size: 12; color: var(--fraco); }
.lista    { width: fill; spacing: 6; }
.linha    { width: fill; align_y: center; spacing: 10; padding: 8 10;
            border_radius: 6; border_width: 1; border_color: var(--linha); }
.nome     { size: 13; }
.vazio    { size: 12; color: var(--fraco); }
```

E o `src/main.rs`, que não muda quase nunca — janela e aplicativo moram no
cabeçalho do template (ver "A janela, no `screen`"), e o `main.rs` só diz qual
arquivo abre:

```rust
use glacier_ui::GlacierDaemon;

fn main() -> glacier_ui::iced::Result {
    // Sem `.main_template`, o runner abre `views/app.gv`.
    GlacierDaemon::new().main_template("views/servicos.gv").run()
}
```

### O `main.rs`: o mínimo de Rust

O `GlacierDaemon` tem uma API em Rust (`.title`, `.main(|motor| …)`, `.tray`), mas
**quase tudo o que ela faz também se escreve no markup**. A regra deste projeto:
**Rust só para o que o markup não expressa.** Antes de escrever uma chamada,
procure a forma no cabeçalho do template.

| Chamada em Rust | No markup |
|---|---|
| `.main_template("views/app.gv")` | **é a forma markup.** Sem ela, o runner abre `views/app.*` |
| `.title("Meu app")` | `screen(title = "Meu app")` — **vence** o `.title` |
| `.main_size(900.0, 600.0)` | `screen(size = "900 600")` — **vence** o `.main_size` |
| `.main_window(Settings)` | `app(decorations = false, icon = "…", min_size = "…", max_size = "…", fixed_size = "…", resizable = false, application_id = meu-app)` (ou num `screen` avulso, raiz do arquivo). Posição inicial e `platform_specific` só em Rust |
| `.child_window(f)` | tamanho e moldura de cada filha na chamada: `open_window("nome", { size = "420 300", decorations = false })`; o resto (`platform_specific`…) só em Rust |
| `.single_instance("id")` | `app(id = id, single_instance = true)` |
| `.remember_window_geometry(true)` | `app(id = id, remember_geometry = true)` |
| `.storage_dir(dir)` | sai do `id` do `app` (`~/.local/share/id`); outro diretório só em Rust |
| `.tray(cfg)` + `.on_tray(f)` | `tray` com `item`/`check`/`separator`; `tray:open`, `tray:quit` e `notifications:toggle` o runner trata sozinho |
| `.style(style::FUSION)` | `on_click="style:fusion"` num botão troca em tempo de execução; o estilo **inicial** só em Rust |
| `.font_named("Inter", bytes)` / `.default_font(…)` | `font(src = "views/assets/fonts/Inter.ttf", family = Inter)` no `resources` do `app`, e `app(font = Inter)` para torná-la a padrão. Depois, `font="Inter"` / `font_family: Inter`. Só os bytes embutidos com `include_bytes!` ficam em Rust |
| `.antialiasing(false)` | `app(antialiasing = false)` |
| `.reload_period(d)` / `.toast_period(d)` | `app(reload_period = 500, toast_period = 250)` (milissegundos) |
| `.assets`, `.lua_extension`, `.on_message`, `.on_close` | só em Rust |

Dentro de um `.main(|motor| …)`:

| Chamada no `.main` | No markup |
|---|---|
| `register_component("app", "views/app.gv")` + `set_initial_screen("app")` | `.main_template("views/app.gv")` |
| `register_component("detalhe", "views/detalhe.gv")` | `link(rel = import, href = "views/detalhe.gv")` (`as="detalhe"` troca o nome) |
| `load_stylesheet("views/app.gss")` | `link(rel = stylesheet, href = "views/app.gss")` |
| `define_data("paises", json)` | `link(rel = data, as = paises, href = "views/paises.json")` |
| `define_data("qtd", "1")` | `script` com `function init() ctx.qtd = "1" end` |
| `register(Box::new(MeuComponente))` | **só em Rust** — é o motivo legítimo de ter um `.main` |

Duas regras valem para todas as linhas: **o `screen` vence o builder** (apague
`.title`/`.main_size` e escreva no template), e **`app` e `tray` só são lidos
do template principal**, e só quando ele vem do padrão ou de `.main_template(…)` —
um `.main(|motor| …)` escrito à mão não diz qual é, então o `app` e a `tray`
dele são ignorados. Um app com bandeja não precisa de `.main`: a lógica no `script` Luau (`notify`,
`toast`, `ctx`) mantém o `main_template` e a `tray` lida. Uma tela **sem** lógica em Rust (a lógica no `script` Luau)
é só `GlacierDaemon::new().main_template("…").run()`; uma com `impl Component`
precisa do `.main`, e só dele:

```rust
GlacierDaemon::new()
    .main(|motor| {
        let _ = motor.register(Box::new(Contador::new()));
        motor.set_initial_screen("contador");
    })
    .run()
```
