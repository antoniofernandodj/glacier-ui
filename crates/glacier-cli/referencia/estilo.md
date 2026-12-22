## Como se escreve um `.gv` e um `.gss` aqui

A convenção vale para **todo** template (`.gv`) e toda folha do projeto — os que já
existem e os que vierem. O motor só conhece a grafia em minúsculas (`textinput`,
`min_size`); qualquer outra é `UnknownComponent` ou um atributo ignorado com aviso.

**1. Tags do motor em minúsculas, atributos em `snake_case`.**

```gv
// não
column(spacing = 10) {
  textinput(on_change = salvar(), min_size = [200, 100])
}  // sim
column {
  textinput(on_change = salvar(), min_size = [200, 100])
}
```

**A exceção é obrigatória, não estilística:** a tag de um componente do app é
resolvida pelo **nome com que ele foi registrado**, e a busca é sensível a
caixa — `MeuCartao` funciona, `meucartao` é `UnknownComponent`. Isso dá à
convenção uma propriedade que vale de graça: numa tela, `CamelCase` significa
"componente deste app" e minúscula significa "widget do motor".

**2. O texto de um `text` é o primeiro argumento, não o atributo `content`.**

```gv
text(content = "Serviços ativos")  // não
text("Serviços ativos")  // sim
```

Interpolação continua valendo: `text("Olá, {usuario}")`. O atributo `content` segue
funcionando e não vai sumir; só não é a forma que se escreve aqui.

**3. Estilo mora no `.gss`; o markup fica com estrutura.**

Cor, tamanho, espaçamento, padding e largura de caixa saem do `.gv` e viram uma
**classe com nome de papel**:

```gv
text("Último salvamento", class = rotulo)
```
```gss
.rotulo { size: 12; color: var(--fraco); }
```

Três coisas continuam inline, porque não são estilo: **valor dirigido por dado**
(`background="{cor}"`), **medida com significado de widget** (o `size` de uma
roda de cor, o `width` de um `spinbox` — que é a largura do *campo*, não a do
conjunto) e **estrutura/ação** (`value`, `items`, `slot`, `on_click`).

**4. Indentação de dois espaços**, nos dois arquivos.

**5. No `.gss`, propriedades também em `snake_case`** — `border_radius`,
`border_width`, `border_color`, `align_x`, `align_y`, `text_align`,
`text_color`, `max_width`, `max_height`, `font_family`. Cores nomeadas em
`:root` e usadas por `var(--nome)`, nunca um hexadecimal repetido em cinco
regras.

Uma exceção obrigatória: dentro de `@media` o nome é uma **feature do CSS**, não
uma propriedade do motor — `@media (max-width: 720)` funciona, `max_width` é
erro.

### Por que isso importa mais do que parece

Uma propriedade de estilo que o motor não conhece é **ignorada com aviso**, não
é erro: um `border-bottom:` (que não existe — a borda é dos quatro lados) some
em silêncio no meio de um `.gss` grande. Concentrar o estilo num arquivo só, com
nomes de papel, é o que torna esse aviso fácil de ver.

Do lado do markup vale o simétrico: quanto menos atributo por tag, mais óbvio
fica quando um deles **não é** o que parece — `value` num widget de valor é
*nome de chave*, não interpolação; `width` numa prop de builtin costuma ser a
largura de um filho, e um `fill` ali colapsa o widget sem erro nenhum.
