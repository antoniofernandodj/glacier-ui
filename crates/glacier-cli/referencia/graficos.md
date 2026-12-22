### Medidores e gráficos

**`gauge(:value = cpu)`** — medidor de arco com faixas coloridas e agulha.

| atributo | default | o que faz |
|---|---|---|
| `value` | — | **nome da chave** com o número atual |
| `min` / `max` | `0` / `100` | as pontas da escala |
| `size` | `132` | diâmetro em pixels |
| `thickness` | `14` | espessura do arco |
| `start` | `135` | ângulo inicial em graus (0 = leste, cresce no sentido horário) |
| `sweep` | `270` | quantos graus o arco varre |
| `color` | tema | cor do trecho preenchido — só tem efeito **quando não há faixas** |
| `bands` | vazio | as faixas coloridas — ver abaixo |
| `needle` | `false` | desenha a agulha em vez de só o arco preenchido |
| `show_value` | `true` | o número no meio (ao contrário do `dial`) |
| `decimals` | `0` | casas do número no meio |
| `unit` | vazio | sufixo colado no número: `unit="%"` → `73%` |
| `label` | vazio | uma legenda sob o número |

`start="180" sweep="180"` faz o meio-arco clássico (de oeste a leste, por cima).

#### `bands`, por inteiro

`bands` é um **array JSON de objetos**, cada um dizendo *até onde* aquela cor
vale. É uma escada, não uma lista de intervalos: cada faixa começa onde a
anterior terminou, e a primeira começa no `min`.

| campo | apelidos | obrigatório |
|---|---|---|
| `to` | `ate`, `max` | sim — o limite superior, na escala de `min`..`max` |
| `color` | — | sim — `#rrggbb` ou `#rrggbbaa` |

Um objeto sem um dos dois, ou com cor que não é hexadecimal, é **descartado em
silêncio**. As faixas são ordenadas pelo limite antes de desenhar, então a
ordem em que você as escreve não importa.

Escrito direto no atributo (aspas simples por fora, porque o JSON usa as
duplas):

```gv
gauge(::value = @cpu, unit = "%", needle = true, bands = "[{\"to\":60,\"color\":\"#A6E3A1\"},
               {\"to\":85,\"color\":\"#F9E2AF\"},
               {\"to\":100,\"color\":\"#F38BA8\"}]")
```

Isso pinta 0–60 verde, 60–85 amarelo, 85–100 vermelho.

Ou vindo do contexto, quando os limites são dado e não desenho — `bands` aceita
o **nome de uma chave** exatamente como aceita o JSON:

```gv
gauge(::value = @meta, bands = faixas_da_meta)
```
```lua
ctx.faixas_da_meta = json.encode(json.array({
    { to = tonumber(ctx.limite_ok),    color = "#A6E3A1" },
    { to = tonumber(ctx.limite_alerta), color = "#F9E2AF" },
    { to = 100,                         color = "#F38BA8" },
}))
```

O motor decide entre as duas formas assim: **se o texto do atributo é o nome de
uma chave existente, usa o valor dela; senão, tenta parsear o próprio texto como
JSON.** Uma consequência prática: um `bands` com JSON inválido não dá erro, só
apaga as faixas e deixa o arco na cor de `color`.

**Faixas mudam o que o arco significa.** Sem `bands`, o arco é uma barra de
progresso curva: o trilho inteiro é desenhado em tom fraco e o `color` preenche
só até o valor atual. Com `bands`, cada faixa é pintada **inteira**, do começo
da escala até o limite dela, independentemente do valor — o arco vira a escala,
e quem aponta o valor é a agulha. Por isso `bands` quase sempre anda com
`needle="true"`: sem ela, o medidor mostra as zonas e não mostra a leitura.

E por isso também o `color` fica sem efeito quando há faixas: agulha, número e
legenda saem do tema, não dele.

#### Os gráficos

Todos leem `items` como **nome de uma chave** — aqui não vale JSON inline — com
um array de pontos:

```lua
ctx.serie = json.encode(json.array({
    { label = "seg", value = 12 },
    { label = "ter", value = 31 },
    { label = "qua", value = 24 },
}))
```

| campo do ponto | apelidos | ausente vira |
|---|---|---|
| `label` | `x` | a posição do item (1, 2, 3…) |
| `value` | `y` | `0` |

Um elemento que é **número solto** (`[12, 31, 24]`) também funciona: vira um
ponto com aquele valor e a posição como rótulo. Chave ausente, JSON inválido ou
raiz que não é array dão uma **série vazia**, que desenha a moldura sem a linha.

**`linechart(:items = serie)`**

| atributo | default |
|---|---|
| `min` / `max` | automáticos, com escala 1·2·5 |
| `color` | tema |
| `area` | `false` — preenche sob a linha |
| `points` | `false` — marca cada ponto |
| `axes` / `grid` | `true` |
| `thickness` | `2` |
| `series` | — nome de uma chave com **várias** séries (ver abaixo); presente, vence `items` |

**Série múltipla** (só o `linechart`/`sparkline`): `series="chave"`, onde a
chave guarda um array de objetos `{ name, points, color? }`. `points` aceita as
mesmas duas formas de `items`. Sem `color`, cada linha pega uma cor do ciclo do
tema e uma legenda aparece no canto (só com `axes`). `barchart`/`piechart`
seguem série única.

```lua
ctx.carga = json.encode(json.array({
    { name = "API", points = json.array({ 12, 19, 7 }) },
    { name = "DB",  points = json.array({ 20, 15, 22 }), color = "#89B4FA" },
}))
```

**`sparkline(items = serie)`** é a mesma primitiva com `axes` e `grid`
default `false` e `thickness` `1.5`: a linha sem moldura, para caber numa célula
de tabela.

**`barchart(:items = serie)`** — mesmos `min`/`max`/`color`/`axes`/`grid`,
mais `colorful="true"` para uma cor por barra. A base é sempre o **zero** quando
`min` não é declarado, e não o menor valor — uma barra que começa em 40 mente
sobre a proporção.

**`piechart(:items = fatias)`** e **`donut(:items = fatias)`** — a mesma
primitiva; `donut` é `donut="0.6"`. O `label` de cada ponto vira a legenda e o
`value`, o tamanho da fatia.

| atributo | default |
|---|---|
| `size` | diâmetro |
| `donut` | `0` no `piechart`, `0.6` no `donut` — a fração do raio que fica vazada |
| `percentages` | `false` — escreve o percentual em cada fatia |
| `colors` | a paleta do tema; aceita chave, JSON (`'["#f00","#0f0"]'`) **ou** lista por vírgula (`colors="#f00,#0f0"`) |

#### `canvas` — o desenho declarativo

Uma superfície de desenho cujos **filhos são formas**, desenhadas na ordem do
markup. Sem `width`/`height`, é `300`×`200`.

```gv
canvas(class = tela) {
  rect(x = 10, y = 10, w = 150, h = 70, rx = 8, class = solido)
  circle(cx = 220, cy = 45, r = 30, class = contorno)
  line(x1 = 10, y1 = 110, x2 = 270, y2 = 110, class = regua)
  polyline(points = "20,180 60,150 100,190", class = contorno)
  polygon(points = "220,150 270,150 245,195", class = solido)
  arc(cx = 80, cy = 255, r = 34, start = 150, sweep = 240, class = solido)
  path(d = "M140 290 Q 180 210 220 290 T 300 290", class = contorno)
  text("rótulo", x = 16, y = 315, class = rotulo)
}
```

| forma | geometria |
|---|---|
| `path` | `d` — SVG parcial: `M L H V Z` + `C Q` (maiúsculo absoluto, minúsculo relativo). **Sem `A`** — use `arc` |
| `arc` | `cx cy r start sweep` (graus, `start=0` à direita, horário). Com `fill`, é um setor |
| `circle` | `cx cy r` |
| `rect` | `x y w h` (`rx` arredonda) |
| `line` | `x1 y1 x2 y2` |
| `polyline` / `polygon` | `points="x,y x,y …"` — a segunda fecha |
| `text` | `x y` + texto como filho; segue as regras de um `text` normal |

- **Geometria é dado**: `cx="{x}"`, `d="{traçado}"` — inline no `.gv`.
- **Traço e preenchimento são estilo**: `fill` / `stroke` / `stroke_width` numa
  **classe `.gss`** (apelidos de `background` / `border_color` / `border_width`).
- Sem `on_click`/hover/animação numa forma.
