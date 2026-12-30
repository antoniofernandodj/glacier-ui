## O catálogo de widgets

São **126 tags**. Nenhuma precisa ser registrada, importada ou configurada: o
motor conhece as primitivas e a lib auto-registra os builtins antes de a
primeira tela existir. Se a tag está nesta seção, ela funciona.

Como saber, olhando uma tela, o que é o quê:

| tag | o que é | onde mora |
|---|---|---|
| `column`, `textinput` | **primitiva** do motor | `src/parser.rs` + `src/widget.rs` |
| `card`, `tabbar` | **builtin** da lib (template de markup) | `src/builtins/` |
| `MeuCartao` | **componente deste app** | um `.gv` seu |

Builtins também respondem em minúscula colada (`card` == `card`). A
convenção deste projeto usa minúscula para tudo do motor/lib e `CamelCase` só
para o que é seu — assim a caixa da letra já diz de onde a tag vem.

**Como ler uma entrada deste catálogo.** Cada widget traz os atributos que só
ele entende, com o valor aceito e o default; os atributos genéricos (`class`,
`width`, `padding`, `background`, `hidden`…) valem em todos e estão numa seção
só, logo abaixo. Quando o widget lê uma coleção, a forma exata do JSON está
junto, com um exemplo de como o script a produz. Atributos e tags se escrevem em `snake_case`, em minúsculas; as tabelas mostram
essa grafia.

### O esqueleto de um `.gv`

Uma **tela** (uma janela) e um **componente** (um pedaço importado por outra
tela) têm o mesmo formato; o que muda é a raiz:

```gv
screen(title = Painel, size = [1080, 760], min_size = [900, 640]) {
  resources {
    link(rel = stylesheet, href = "views/app.gss")
    link(rel = theme, href = "theme.json")
    link(rel = import, href = "views/cartao.gv")
    link(rel = data, as = paises, href = "dados/paises.json")
    script(src = "scripts/app.luau")
    dialog("… corpo do modal …", name = config)
    component("… um componente local, sem arquivo …", name = Rotulo)
  }
  column("… o layout …", class = tela)
}
```

```gv
component {
  props {
    titulo: string  // sem padrão e sem `?` = obrigatória
    ativo: bool = false
    prop(name = cor, default = #89B4FA)  // a forma por extenso, sem tipo
  }
  container(class = cartao, background = @cor) {
    text("{titulo}")
    slot
    // o conteúdo de quem usa
  }
}
```

O `props` é um **contrato**: com ele declarado, uma prop que ninguém declarou
vira erro na hora (é onde um `labl="…"` deixa de ser invisível), e uma
obrigatória que faltou também. Sem `props`, nada é checado — a regra antiga
continua valendo para quem não quer o contrato.

**Props tipados.** O `type =` declara o tipo: `string`, `number`, `bool`,
`list`, `object`, `action`, `component` (sem `type`, qualquer valor passa). Um
literal do tipo errado no uso é **erro** (`Selo(ativo = "sim")` com
`type = bool`); um valor vindo do contexto do tipo errado **avisa uma vez** no
stderr.

**Componente recebido por atributo.** Uma prop pode levar o **nome de outro
componente**, e o template o desenha com `render` ou o usa de `fallback`:

```gv
component {
  props {
    prop(name = titulo)
    prop(name = itens)  // o NOME da chave
    prop(component, name = cabecalho)  // o valor é um componente
    prop(component, name = vazio, default = "")  // opcional
  }
  column {
    render(component = @cabecalho, titulo = @titulo)
    each @itens as i(fallback = @vazio) {
      text("{i.nome}")
    }
  }
}
```
```gv
lista(titulo = Serviços, itens = servicos, cabecalho = TituloGrande, vazio = NenhumServico)
```

- `render(component = @x, …)` é a tag `X(…)` com o nome vindo de dado. Como
  ele se comporta, de onde o nome vem e quando não usar estão em "O `render`",
  logo depois de "Estrutura de template".
- `prop(component, name = "…")` — o marcador vai **sem valor** — diz que a prop
  é um componente. O motor confere o nome no uso (escrito, de `{chave}`, do
  `default` ou do `spread`) mesmo que nada o desenhe ainda, e a extensão do VS
  Code faz o valor virar link para a declaração. Sem o marcador funciona igual,
  mas o valor é só texto: sem checagem no uso e sem link. `component="X"` com
  valor é erro de parse — o nome vem de quem usa.
- O nome também pode vir do estado: `vm.cabecalho = "TituloCompacto"` troca o
  componente na tela, sem condicional no markup.

Três formas de trazer outro template:

| forma | quando |
|---|---|
| `link(rel = import, href = "views/cartao.gv")` | no `resources`, registra pelo nome do arquivo |
| `import(name = Cartao, from = "views/cartao.gv")` | quando o nome do componente difere do arquivo |
| `include(src = "views/pedaco.gv")` | cola o conteúdo ali, sem virar componente |

Os `rel` que existem são seis: `stylesheet`, `import`, `component` (o mesmo que
`import`), `data` — que carrega um JSON numa chave de contexto, e aí `as`/`name`
é obrigatório —, `theme` e `style` (um estilo do app, com `as`; ver "Modo claro
e escuro: `link(rel = style)`"). Qualquer outro é erro na carga, com a lista na
mensagem.

O `dialog` tem seção própria ("O `dialog` — o modal com corpo em markup"),
com o `actions` (e o `buttons=` antigo) nos mínimos detalhes.

**O aplicativo é a raiz do arquivo.** O que é do aplicativo — instância única,
geometria lembrada, diretório de dados, a janela principal, a bandeja — mora no
`app`, que envolve o arquivo inteiro; as telas são `screen` filhas dele. O
runner lê o `app` **antes** de abrir qualquer janela, no template principal
(o `views/app.gv` padrão, ou o de `.main_template("…")`).

```gv
app(id = meu-app, single_instance = true, remember_geometry = true, size = [960, 700], min_size = [640, 480], icon = "views/assets/icone.png") {
  resources {
    link(rel = stylesheet, href = "views/app.gss")
    component("…", name = Rotulo)  // global: vale em todas as telas
    tray(icon = "views/assets/icone.png", tooltip = "Meu app") {
      item(label = Abrir, on_click = tray.open())
      check(label = Notificações, checked = @__notifications, on_click = notifications.toggle())
      item(label = "Sincronizar agora", on_click = sincronizar())
      separator
      item(label = Sair, on_click = tray.quit())
    }
  }
  screen("…", name = painel, initial = true, title = Painel)
  screen(name = ajustes, title = Ajustes, src = "views/ajustes.gv")
}
```

| no `app` | o que faz |
|---|---|
| `id` (obrigatório) | nome do diretório de dados (`~/.local/share/id`, `%APPDATA%\id`) — onde a geometria e o global `storage` gravam — e chave da instância única. Letras, dígitos, `-`, `_` e `.` |
| `single_instance="true"` | uma segunda execução foca a primeira e sai |
| `remember_geometry="true"` | tamanho e posição da principal gravados ao fechar e restaurados ao abrir (no Wayland, só o tamanho) |
| `size` | tamanho inicial da janela principal, `"1080 760"` |
| `min_size` / `max_size` | limites do redimensionamento |
| `fixed_size` | tamanho, mínimo e máximo de uma vez, sem redimensionar — não convive com os quatro acima (erro de parse) |
| `resizable` | `"false"` trava o redimensionamento |
| `decorations` | `"false"` tira a moldura do sistema, para uma titlebar própria com `window:drag`/`window:close` |
| `icon` | ícone da janela (herdado pelas filhas), com o caminho de um `link(href)` |
| `application_id` | o app id do Linux (Wayland/X11: agrupa as janelas no dock e casa com o `.desktop`); vale para as filhas também |
| `font` | a família padrão de todas as janelas — uma registrada por `font` (abaixo) ou pelo builder |
| `antialiasing` | `"false"` desliga o MSAA |
| `reload_period` / `toast_period` | período do hot-reload e da expiração de toasts, em **milissegundos** inteiros positivos |
| `busy_buttons` | `true`: todo `button` com `on_click` (e o `type = submit` de um `form`) fica desabilitado enquanto o handler está suspenso (num `fetch`, num diálogo) — ver "Botão ocupado automático" |
| `busy_release` | `toast`: o primeiro `toast` da ação libera o botão (a resposta chegou), sem esperar o handler terminar |
| `imports` | local é o **padrão**: o `as = X` de um `link(rel = import)` vale só no arquivo que importou; `global` é o opt-out depreciado, e nome do app inteiro só com `global = true` no `app.gv` |
| `gss_strict` | `true`: propriedade desconhecida no `.gss` é **erro**, não aviso |
| `gss_color` | `legacy` (depreciado): volta ao sentido antigo, em que o `color` de `button` é o fundo. Sem ele vale o CSS (o padrão): `background` é o fundo e `color` a cor do conteúdo em **todo** widget |
| `mono_font` | a família que `font: mono` resolve (sem ela, a mono do sistema) |

**Fontes no markup.** `font(src = "views/assets/fonts/Inter.ttf", family = Inter)`
no `resources` do `app` registra a fonte; o arquivo é lido pela mesma fonte
de assets dos templates (vale num binário com `.assets(…)`). Depois, `font="Inter"`
no markup, `font_family: Inter` no `.gss` ou `app(font = Inter)` como padrão.
`font` fora do `resources` do `app`, `font` sem `src` e um período que não
seja inteiro positivo são erro de parse.

| na `screen` | o que faz |
|---|---|
| `name` | o nome de `navigate_to`/`open_window`; com `src`, vale o nome do arquivo |
| `initial="true"` | a tela que abre primeiro (uma só; sem nenhuma vale a primeira) |
| `title` | título da barra; acompanha a navegação. Numa tela com `src`, o do manifesto **vence** o do arquivo |
| `src` | o arquivo da tela (raiz `screen`/`component`); sem `src` o corpo é escrito ali. Sem corpo nem `src`, a tela é servida por um `impl Component` registrado no `.main` |

**As telas são registradas sob demanda.** No boot entra só a `initial`; as
outras são registradas na primeira navegação até elas (ou no `open_window`).
Por isso o `init` de uma tela secundária **não** roda no start, e um componente
declarado no `resources` dela só existe depois disso. Uma janela aberta numa
tela do app (`open_window("ajustes", …)`) carrega só as declarações globais e
essa tela — o `script` da principal não roda de novo nela.

A `screen` sob o `app` é **só conteúdo**: `size`, `icon` e o resto da janela
nela são erro de parse. O tamanho e a moldura de uma janela **filha** vão na
chamada — `open_window("ajustes", { size = "420 300", decorations = false })`,
onde o nome é o de uma tela do app. `app` e `tray` **só existem na raiz**; dentro do `resources` de uma
tela são erro. Os nomes de componente são do app inteiro: repetir um (numa tela
e no `resources` do app, ou em duas telas) é erro.

Um arquivo avulso com raiz `screen` segue sendo uma tela válida, e é o que o
`src` aponta.

A `tray` pede a feature `tray` do `glacier-ui` no `Cargo.toml`, e com ela
**fechar a última janela não encerra o app**: ele se recolhe para a bandeja.

| item | atributos |
|---|---|
| `item` | `label` (obrigatório), `on_click`, `id` |
| `check` | os mesmos, mais `checked="{chave}"` (verdade vem do tipo) |
| `separator` | nenhum |

- `tray:open` reabre/foca a principal, `tray:quit` encerra e
  `notifications:toggle` liga e desliga as notificações do sistema —
  `{__notifications}` é o estado dele. O runner trata os três sozinho.
- Qualquer outra ação vai ao script da tela principal, que continua vivo com a
  janela recolhida.
- `label` e `checked` aceitam `{chave}` do contexto da principal, e o menu
  acompanha quando ela muda.

O builder em Rust (`.single_instance`, `.remember_window_geometry`,
`.storage_dir`, `.tray` + `.on_tray`, `.main_window`, `.antialiasing`,
`.toast_period`, `.default_font`…) continua existindo e **vence** o markup onde é
usado — ele é para o que o markup não expressa.

**Arquivos do app: `__data_dir`.** Com o diretório de dados definido (pelo
`app(id)` ou pelo `.storage_dir`), o motor o semeia na chave `__data_dir` de
toda janela, antes do `init`. É onde o script grava arquivos próprios — cache de
imagem, downloads — sem calcular caminho nenhum:

```lua
local caminho = `{pasta}/cache/{id}.jpg`   -- `pasta` chega do markup: `baixar(@id, @__data_dir)`
download_file(url, caminho)
```

**Migrando um `main.rs` do padrão antigo.** Cada linha do builder tem o seu
lugar no markup; o que sobra no `main.rs` é o que só Rust faz (um `Component` em
Rust, `lua_extension`, fontes embutidas, um contorno de driver):

| no `main.rs` antigo | no markup |
|---|---|
| `.main(\|m\| { m.register_component("app", "views/app.gv"); m.set_initial_screen("app") })` | nada — o runner abre `views/app.gv`; outro arquivo é `.main_template("views/x.gv")` |
| `.main_window(Settings { decorations: false, … })` | `app(decorations = false)` |
| `.main_window(Settings { icon: …, … })` + `include_bytes!` | `app(icon = "views/assets/icone.png")` — o arquivo vai para `views/`, que o pacote leva |
| `.child_window(\|_, s\| s.decorations = false)` | `open_window("tela", { decorations = false })` na chamada (a `screen` não leva atributo de janela) |
| `.font_named("Inter", include_bytes!(…))` + `.default_font(…)` | `font(src = "views/assets/fonts/Inter.ttf", family = Inter)` no `resources` do `app` + `app(font = Inter)` |
| `.antialiasing(false)`, `.toast_period(…)`, `.reload_period(…)` | `app(antialiasing = false, toast_period = 250, reload_period = 500)` |
| `Settings { platform_specific: … application_id … }` | `app(application_id = meu-app)` |
| `exit_on_close_request: false` | nada — o runner liga quando precisa |
| `.storage_dir(diretorio_de_dados())` | `app(id = meu-app)` |
| `.remember_window_geometry(true)` | `app(…, remember_geometry = true)` |
| `.single_instance("meu-app")` | `app(…, single_instance = true)` |
| `.tray(TrayConfig { … })` + `.on_tray(…)` | `tray` com `item`/`check`/`separator` |
| `motor.define_data("cache_dir", dados.join("cache"))` | `@__data_dir`, passado ao comando |

**O `.main(|motor| …)` roda depois do manifesto.** Com `.main_template` (ou um
`views/app.*` que seja um manifesto), o runner lê o `app`/`tray`, registra as
telas e só então chama o `.main` — que existe para o que o markup não expressa:
`motor.register(Box::new(MeuComponente))`, a lógica em Rust de uma tela declarada
sem corpo e sem `src`. Sem registro com o nome dela, o app não sobe.

### O que vale em qualquer tag

Estes atributos o motor lê em **todo** nó, primitiva ou builtin. Não os procure
na tabela de cada widget:

| atributo | valor aceito |
|---|---|
| `class` | uma ou mais classes separadas por espaço: `class="cartao destaque"` |
| `id` | um nome; casa `#nome { }` no `.gss`, que vence a classe |
| `width`, `height` | `fill`, `fill 2`, `shrink` ou um número (`"240"`). Qualquer outra coisa vira `shrink`, **sem aviso** |
| `padding` | 1, 2 ou 4 números: `"12"`, `"8 16"` (vertical horizontal), `"8 16 8 16"` (topo direita baixo esquerda). **Três números viram zero**, em silêncio |
| `spacing` | um número; o vão entre os filhos de uma `column`/`row`/`grid`/`flow` |
| `align_x`, `align_y` | exatamente `start`, `center` ou `end`. `left`/`right`/`top` **não existem** e caem no default |
| `background` | `#rrggbb` ou `#rrggbbaa` |
| `gradient` | `"180 #1e1e2e #313244"` — ângulo em graus (opcional, default 180) seguido de **duas ou mais** cores, distribuídas por igual. Vence o `background`. Só aceita hex (`var(--x)` de cor nomeada funciona). **Em `button`** pinta o fundo do próprio botão: hover clareia e pressed escurece 10%, `disabled` corta o alfa; `:hover { gradient: … }` no `.gss` vence a derivação |
| `border_radius` | um número, ou um por canto: `"0 6 6 0"` (superior-esquerdo, superior-direito, inferior-direito, inferior-esquerdo) ou `"6 0"` (`a b a b`) |
| `border_width` | um número |
| `border_color` | `#rrggbb`/`#rrggbbaa` |
| `max_width`, `max_height` | um número; o motor embrulha o nó num container que limita |
| `hidden`, `disabled` | expressão ou chave; a verdade vem do tipo (texto só é falso quando vazio). `disabled = @ocupado || !@valido` vale |
| `class:nome` | classe condicional: `class:nav-item--active = @view == "home"` liga e desliga a classe sem montar string |
| `tooltip`, `tooltip_position`, `tooltip_delay` | texto do balão; a posição é `top`/`bottom`/`left`/`right`/`follow`; o atraso até aparecer é `"600ms"`, `"1.5s"` ou um número puro em ms (default: imediato) |
| `whats_this` | ajuda do `QWhatsThis`. Só aparece com o **modo pegajoso** ligado (ação `whatsthis:on`/`off`/`toggle` → chave `__whatsthis`), e aí toma o lugar do `tooltip=` no hover |
| `cursor` | `pointer`, `text`, `grab`, `grabbing`, `move`, `crosshair`, `wait`, `progress`, `help`, `not_allowed`, `none`, e as alças `resize_h`, `resize_v`, `resize_ne`, `resize_nw` (com os apelidos de bússola `n`, `s`, `e`, `w`, `ne`, `nw`, `sw`) |
| `on_press`, `on_double_click` | nome de uma ação; clique em **qualquer** elemento (o `on_click` é do `button`). Com o mouse, age ao apertar; com o dedo, ao soltar, e só se ele não arrastou: numa lista, arrastar rola |
| `font`, `text_align`, `text_color`, `size`, `bold`, `color` | o texto **dentro** do nó |
| `virtualize` | só numa `column`/`row`/`flow` dentro de `scrollable` (no `flow`, com `item_width`) — ver "Listas longas" |
| `x`, `y`, `anchor` | só num filho de `stack` — ver Sobreposição |
| `form_control` | liga o campo à `form` que o envolve; com `rules="…"`, `msg="…"`, `pattern="…"` o motor valida esse campo no envio (ver "Validação declarada no próprio `form`") |
| `if`, `else`, `else_if`, `each`, `slot` | diretivas; ver "Estrutura de template" (`for_each`/`var` são a forma antiga do `each`) |
| `platform` | `desktop`, `web` ou `android`: não batendo com a plataforma do app, o nó **desaparece** da árvore (como `import`/`link` ausentes) — sem aviso. Combina com `if` no mesmo nó. Ver "Responsivo: o tamanho decide" |
| `on_app_event` | ação chamada quando o script da janela faz `app.emit("acao")` — é como um componente entrega um comando sobre o **próprio `state`** a quem não é dono dele. Só escuta quem está no ramo avaliado; várias instâncias da mesma ação recebem todas. Ver "Alcançar o estado de uma instância" |

Cor sempre em hexadecimal — não há `rgb()`, nem nome de cor, nem `transparent`
(o equivalente é `#00000000`).

`font` aceita `mono`/`bold` de fábrica, mais qualquer **família registrada** pelo
app no lado Rust (`GlacierDaemon::font_named("Inter", bytes)`) — o mesmo caminho
serve o `font_family` do `.gss`. Um nome não registrado cai na fonte padrão, sem
aviso. A chave `__fonts` (o motor a semeia) traz a lista, para um
`combo(items = __fonts)` ou o `fontselect`.

### Como um widget lê os seus dados

Três formas, e confundi-las é a causa mais comum de "o widget aparece vazio".

**1. Nome de chave.** `value`, `items`, `options`, `checked`, `group`, `open`,
`selected`, `sizes`, `widths` — todos recebem o **nome** de uma chave do
contexto, sem chaves:

```gv
slider(::value = @volume, min = 0, max = 100)  // sim
slider(value = @volume)  // NÃO: procura a chave "42"
```

É o que permite duas instâncias do mesmo widget sem estado por instância, e é
por isso que o erro não dá mensagem: `"42"` é um nome de chave válido.

**2. Valor interpolado.** Tudo que é texto exibido ou cor: `background="{cor}"`,
`title="{s.nome}"`, `active="{aba}"`. Aqui as chaves são obrigatórias.

**3. Chave *ou* JSON literal.** Alguns atributos aceitam os dois — o motor tenta
parsear o valor como JSON e, se não for JSON, trata como nome de chave:

| atributo | onde |
|---|---|
| `bands` | `gauge` |
| `colors` | `piechart`/`donut` |
| `items` | `tumbler`, `rubberband` |
| `columns` | `tableview`/`tableheader` (JSON de colunas **ou** especificação de trilhas) |

Todo o resto que é lista (`linechart(items)`, `listview(items)`,
`treeview(items)`; o laço `each` quer `@chave`) é **só nome de chave**. Uma
lista literal no atributo não existe ali.

**Uma chave que não existe, ou um JSON inválido, não dá erro:** o widget
renderiza vazio. Semear a chave no `init` do script é o que evita isso.

### O par `value` + `active`/`open`/`selected`

Vários widgets pedem os dois, e parece redundância:

```gv
tabbar(::items = @abas, ::value = @aba, active = @aba)
```

`value="aba"` é o **nome da chave que o clique escreve**; `active="{aba}"` é o
**valor que o markup lê** para decidir qual aba está destacada. Um é escrita, o
outro é leitura. Escrever `active="aba"` (sem chaves) compara o valor da aba
ativa com a string literal `"aba"` — nada nunca fica ativo, e não há erro.
