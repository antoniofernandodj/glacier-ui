## O que custa num quadro, em ordem

Antes de otimizar qualquer coisa, saiba onde o tempo vai. Numa tela de **111 nós
com 20 caixas pintadas**, janela de 900×720:

| | por quadro |
|---|---|
| Pintar as caixas | **~45 ms** |
| Layout, texto e o resto do `iced` | ~50 ms |
| O motor glacier montar a árvore | **0,07 ms** |

O motor é seiscentas vezes mais barato que a pintura. **Quase nunca é ele.** Uma
tela de 300 nós sem fundo nenhum roda mais rápido que uma de 111 nós pintada.

## As três regras de estilo que mais pagam

Toda caixa com fundo, borda ou canto arredondado vira um retângulo que a GPU
sombreia **por pixel**. O custo é da **área**, não da quantidade — e as camadas
se somam onde se sobrepõem.

### 1. Não pinte a janela inteira

O tema já pinta o fundo. Um `background` de mesma cor num nó `width: fill;
height: fill` é uma camada redobrada em **cada pixel da tela**, invisível e cara.

```gss
/* não */
.tela    { width: fill; height: fill; background: var(--bg); }
.conteudo { width: fill; height: fill; background: var(--bg); }

/* sim — a cor vive no theme.json, e o resto herda */
.tela    { width: fill; height: fill; }
.conteudo { width: fill; height: fill; }
```

Num app real isto apareceu **nove vezes**, incluindo duas camadas empilhadas no
mesmo arquivo. Removê-las não mudou um pixel na tela e foi o maior ganho isolado.

Se o fundo precisar diferir do tema, **mude o tema** — não pinte por cima.

### 2. Menos camadas sobrepostas

Um `groupbox` dentro de um `frame` dentro de um container pintado são três
passadas na mesma área. Escolha uma. Antes de acrescentar um fundo, pergunte o
que já está pintado ali embaixo.

### 3. Canto arredondado só nas caixas pequenas

Arredondar exige matemática de distância em cada pixel do retângulo — inclusive
no meio dele, longe dos cantos. Numa caixa que ocupa a tela, isso é caro e o
detalhe de 7px quase não se nota; num crachá ou botão, é barato e faz a
aparência. Guarde o `border_radius` para as caixas pequenas.

## Como medir, em vez de adivinhar

Três variáveis de ambiente, todas sem custo quando desligadas:

```sh
GLACIER_PERF=1 ./app                      # relatório por segundo
GLACIER_PERF=1 GLACIER_PERF_STRESS=1 ./app  # mede CAPACIDADE, não demanda
GLACIER_PERF=1 GLACIER_PERF_STRESS=1 GLACIER_NO_PAINT=1 ./app  # sem pintura
```

O relatório reparte o quadro em quatro:

```
render 0.43 méd | dispatch 1.20/quadro (14 msgs) | app 0.05 | resto 15.6ms (90.7%)
```

| Parcela grande | Onde mexer |
|---|---|
| `render` | o motor monta nós demais → `virtualize` numa `column` ou num `flow` dentro de `scrollable` |
| `dispatch` | tratamento de mensagem: `update`, Luau, reavaliação |
| `app` | seus ganchos (`on_message`) — um lock disputado aqui trava a UI |
| `resto`, com árvore pequena | `iced`/GPU: layout, texto, **pintura** |

**Duas armadilhas de leitura**, ambas já custaram diagnósticos errados:

- **Sempre use `GLACIER_PERF_STRESS` para julgar velocidade.** Sem ele, um app
  orientado a evento fica ocioso entre eventos e o `intervalo` medido é a
  espera, não o custo. Um app parado já apareceu como "quadro de 19 segundos".
- **Compare com pintura e sem.** Se `NO_PAINT` acelerar muito, o gargalo é
  rasterização e a saída são as três regras acima — não otimizar código.

O procedimento que resolve em dois minutos: rode com `STRESS`, anote o
`intervalo méd`; rode de novo com `NO_PAINT` junto; compare.

## Ver a tela sem abrir janela (Xvfb + software)

Para conferir um layout de verdade — o `glacier test` avalia a árvore mas **não
mede** — rode o app num X virtual com o renderizador de software e capture a tela:

```sh
env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 xvfb-run -a -s "-screen 0 600x1000x24" bash -c '
  ICED_BACKEND=tiny-skia ./target/debug/meu-app >/tmp/app.log 2>&1 &
  sleep 20; import -window root -crop 420x840+0+0 /tmp/tela.png; kill %1'
```

- **`env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11` é obrigatório** numa sessão
  Wayland: sem isso o app abre na janela do usuário, não no Xvfb, e a captura
  sai preta.
- **`ICED_BACKEND=tiny-skia`** dispensa GPU (o Xvfb não tem). Sem ele a captura
  também sai preta.
- Espere (`sleep`) mais que o tempo de abrir: a primeira captura preta costuma
  ser só o app ainda subindo.
- Para depurar um layout, faça uma tela de reprodução mínima (um `script` com
  `on_enter` que semeia `ctx` com dados fictícios) em vez de logar na API.

## Listas longas

Uma lista que não cabe na tela entrega ao `iced` itens que ninguém vê, e ele
mede e desenha todos. `virtualize` monta só os visíveis:

```gv
scrollable(height = fill) {
  column(spacing = 12, virtualize = 300) {
    // 300 = altura de CADA item
    each @servicos as s {
      …
    }
  }
}
```

A altura é **declarada**, não medida (medir exigiria o layout, que é o trabalho
a evitar). A coluna precisa ser filha direta do `scrollable`. Errar a altura
desalinha a barra de rolagem, não quebra a tela.

Só vale para listas que **não cabem** na tela: com poucos itens ela não age, de
propósito.

**Grade que quebra linha:** no `flow`, declare também a largura do item. O motor calcula as
colunas pela largura que o `flow` tem, e refaz a conta quando a janela muda:

```gv
scrollable(height = fill) {
  column(class = pagina) {
    text("Filmes", class = titulo)
    flow(spacing = 25, row_spacing = 19, virtualize = 237, item_width = 134) {
      each @filmes as f (key = id) { Capa(item = @f) }
    }
  }
}
```

- As duas medidas são do item **inteiro**, sem o vão, e aceitam valor do contexto
  (`virtualize = @altura`). Sem `item_width`, todos os itens são montados, e o `check` avisa
  (`flow-sem-item-width`).
- O item é montado **dentro** desse tamanho: o que passar dele fica espremido. Num cartão com
  texto, dê `height` às linhas.
- Ao contrário da `column`, o `flow` **não** precisa ser filho direto do `scrollable`.
- Sem `width`, o `flow` virtualizado enche o pai (o comum encolhe).
- Use `key` no `each`: o foco e o hover seguem o item, e não a posição.

**Imagens numa lista:** dê `width` **e** `height` em número. Assim o motor não abre o arquivo para
medir, e o decodifica em segundo plano, começando pelas que estão na tela.
