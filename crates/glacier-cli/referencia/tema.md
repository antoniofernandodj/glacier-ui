## O `theme.json`

Uma paleta, carregada com `link(rel = theme, href = "theme.json")`. É o que
pinta a janela e o que dá cor aos widgets que não recebem `color`.

```json
{
  "name": "Meu app",
  "background": "#0F1117",
  "text": "#E6EDF3",
  "primary": "#58A6FF",
  "success": "#3FB950",
  "warning": "#D29922",
  "danger": "#F85149"
}
```

| campo | obrigatório |
|---|---|
| `background`, `text`, `primary`, `success`, `danger` | **sim** — faltar um é erro na carga, com o nome do campo na mensagem |
| `warning` | não; default `#D29922` |
| `name` | não; default `"custom"` — só rotula o tema |

Todas as cores em `#rrggbb` ou `#rrggbbaa`. Um valor que não é hexadecimal
válido também é erro na carga, não um silêncio.

O `theme.json` entra no hot-reload: salvar o arquivo repinta o app aberto.

### Modo claro e escuro: `link(rel = style)`

Um `theme.json` é **uma** paleta. Para o usuário escolher entre claro e escuro,
o app declara **estilos**: cada um é um `.gss` cujo `:root` traz a paleta (os
campos do `theme.json` como tokens) mais os tokens que o `app.gss` usa, e
regras de tag para os widgets nativos.

```gv
resources {
  link(rel = style, as = claro, href = "views/styles/claro.gss")
  link(rel = style, as = escuro, href = "views/styles/escuro.gss")
  link(rel = stylesheet, href = "views/styles/app.gss")
}
```
```gss
/* views/styles/escuro.gss — o claro.gss declara OS MESMOS tokens */
:root {
  --background: #282828;  --text: #D4D4D4;   --primary: #4A9EE0;
  --success: #5FB865;     --danger: #E06C75; --warning: #D9A441;
  --base: #1F1F1F;        --border: #4A4A4A; --muted: #9A9A9A;
}
textinput       { background: var(--base); border_width: 1; border_color: var(--border); }
textinput:focus { border_color: var(--primary); }
```
```lua
function init(): ()
  set_style(if storage.get("tema") == "claro" then "claro" else "escuro")  -- 1º quadro já no tema
end
function trocar_tema(v: string): ()
  storage.set("tema", v)
  set_style(v)
end
```

- **`--background`, `--text`, `--primary`, `--success` e `--danger` são
  obrigatórios** (`--warning` tem default): faltar um é erro na carga, com o
  nome do token. Eles viram o tema do iced — fundo da janela, scrollbars,
  checkbox.
- **O `app.gss` não declara `:root`**, só usa `var(--…)`: a folha do estilo entra
  **por baixo** de todas, e um token de mesmo nome no `app.gss` venceria o do
  estilo, travando a cor nos dois modos. Pelo mesmo motivo, uma classe do app
  vence a regra de tag do estilo.
- **Troca:** `set_style(nome)` no script (no `init`, vale antes do primeiro
  quadro), `on_click="style:nome"` num botão, ou `on_change="style:set"` num
  `select`. Os builtin (`fusion`, `fusion-dark`, `frost`, `phantom`) continuam
  valendo pelo nome. O ativo fica na chave `glacier_style`.
- O motor **não guarda** a escolha: grave-a (`storage`, ou a config do app) e
  reaplique no `init`.
- O arquivo do estilo entra no hot-reload; o ativo é reinstalado ao salvar.
- `textinput` e `textarea` aceitam `background`, `border_*` e `text_color`
  na regra base (não só nos estados), que é o que dá o campo branco sobre a
  janela cinza de um tema claro.
