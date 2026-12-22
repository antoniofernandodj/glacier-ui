### Diálogos

#### `confirm(opts) -> boolean` — **suspende**

```lua
if confirm({ title = "Remover?", message = "Não dá para desfazer.",
             confirm_label = "Remover", destructive = true }) then
    remover()
end
```
`destructive = true` pinta o botão como perigoso. Dispensar (Esc, clique fora)
devolve `false`.

#### `prompt(opts) -> string?` — **suspende**

```lua
local nome = prompt({ title = "Renomear", label = "Novo nome", value = atual })
if nome then ctx.servico = nome end        -- nil = desistiu
```

`kind` escolhe o campo — as quatro variantes do `QInputDialog`:

| `kind` | campo | opções que valem |
|---|---|---|
| `"text"` (default) | texto | `placeholder` |
| `"int"` | spinbox inteiro | `min`, `max`, `step` |
| `"double"` | spinbox decimal | `min`, `max`, `step`, `decimals` |
| `"item"` | lista suspensa | `items` |

Mais `title`, `message`, `label`, `value`, `confirm_label`, `cancel_label`.
**O retorno é sempre string**, inclusive nos numéricos — `tonumber()` é de quem
sabe o que o valor significa. E `nil` (desistiu) é diferente de `""`
(respondeu vazio).

#### `pick_color(opts?) -> string?` — **suspende**

```lua
local cor = pick_color({ title = "Cor do tema", value = ctx.cor })
if cor then ctx.cor = cor end              -- "#rrggbb"
```

#### `pick_font(opts?) -> string?` — **suspende**

O `QFontDialog`. Devolve a **família** escolhida (ou `nil` se cancelou). O
campo de tamanho e a amostra são pré-visualização — o retorno é só o nome.

```lua
local f = pick_font({ title = "Fonte do editor", value = ctx.fonte, size = 15 })
if f then ctx.fonte = f end
```

#### `open_file / open_files / save_file / pick_folder(opts?)` — **suspendem**

```lua
local caminho = open_file({
    title = "Escolha a imagem",
    filters = { { name = "Imagens", extensions = { "png", "jpg" } } },
    starting_dir = "/home/ana",
})
if not caminho then return end             -- nil = cancelou
```

`open_files` devolve uma **tabela** de caminhos; `save_file` aceita
`default_name`; `pick_folder` escolhe um diretório. São os diálogos **nativos do
SO**, não desenhados pelo motor.

#### `progress(opts)`, `progress_set(valor?, label?)`, `progress_close()`

**Não suspendem** — de propósito: eles acompanham um trabalho que continua.

```lua
progress({ title = "Baixando", label = "conectando…", max = #pacotes,
           on_cancel = "cancelar_download" })
for i, p in pacotes do
    if ctx.cancelado == "true" then break end
    progress_set(i, `baixando {p.nome}`)
    baixar(p)
end
progress_close()
```

Sem `value` na abertura, a barra nasce **indeterminada** (um spinner) — e
`progress_set(nil)` volta a esse estado. Sem `on_cancel`, o diálogo não tem
botão: é a etapa que não dá para interromper, e um "Cancelar" que não cancela
seria pior que botão nenhum.
