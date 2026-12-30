# Solução de problemas

Problemas conhecidos, do lado do ambiente (GPU/driver/SO), que não são bug do
`glacier-ui` mas afetam qualquer app construído com ele (é o `iced`/`wgpu` por
baixo). Cada entrada tem o sintoma, a causa e a correção.

---

## Corrupção visual (listras/ruído) ao redimensionar a janela

### Sintoma

Ao redimensionar a janela de um app `glacier-ui` (ou qualquer app `iced`/
`wgpu`), a área da janela fica coberta de listras diagonais/ruído gráfico —
não é um glitch de um frame só, o conteúdo real (widgets, texto) some por
trás do ruído até soltar o mouse.

### Causa

GPUs Intel integradas antigas (Ivy Bridge/Haswell — ~2012-2014, ex.: **HD
Graphics 2500/4000**) rodam num driver Vulkan da Mesa (`ANV`) que a própria
Mesa marca como **incompleto** para essas gerações. Ao abrir qualquer
superfície Vulkan nessas GPUs, o stderr mostra algo como:

```
MESA-INTEL: warning: Ivy Bridge Vulkan support is incomplete
```

`wgpu` (o backend de renderização do `iced`) tenta Vulkan primeiro por
padrão. A parte mais frágil de qualquer implementação Vulkan é a
**recriação da swapchain durante um resize ao vivo** — exatamente onde a
corrupção aparece. O driver **OpenGL** da Mesa para essas mesmas GPUs, em
contraste, é maduro (décadas de uso) e não sofre disso.

Diagnóstico: rode o app uma vez sem nada e note se o warning acima aparece no
terminal; depois rode de novo com `WGPU_BACKEND=gl` (ver correção) — se o
warning some e o ruído no resize também some, é este o problema.

### Correção

Force o `wgpu` a usar o backend OpenGL em vez de Vulkan — não muda nada no
código do app, é uma variável de ambiente que o `wgpu` já respeita
nativamente:

```bash
WGPU_BACKEND=gl cargo run --example galeria_estilos   # teste pontual
```

Para não precisar setar toda vez, o pulo do gato é que **um terminal sozinho
não é suficiente**: apps abertos via ícone/launcher (entradas `.desktop`) não
herdam o ambiente de um shell interativo. São necessárias até três camadas,
cada uma cobrindo uma forma diferente de abrir o app — configure as que se
aplicam ao seu fluxo:

| Onde | Cobre | Como |
|---|---|---|
| Shell interativo (terminal) | `cargo run`, apps abertos por linha de comando | `export WGPU_BACKEND=gl` no `.bashrc`/`.zshrc` |
| Sessão do systemd (qualquer DE, se a distro usa systemd) | Todo processo da sessão gráfica, inclusive `.desktop` | Arquivo `KEY=value` (sem `export`) em `~/.config/environment.d/algum-nome.conf` |
| Sessão do KDE Plasma especificamente | Reforço do caso acima; roda antes do `startplasma-wayland`/`-x11` subir a sessão | Script `.sh` executável com `export WGPU_BACKEND=gl` em `~/.config/plasma-workspace/env/algum-nome.sh` |

As duas últimas **não são retroativas**: só valem depois de um **logout/login
completo (ou reboot)** — travar/destravar a tela não reinicia o
`systemd --user` nem o Plasma, então não é suficiente pra testar.

Verificação (depois do logout/login):

```bash
systemctl --user show-environment | grep WGPU_BACKEND
# esperado: WGPU_BACKEND=gl
```

### Isto é específico de GPU

Só se aplica a GPUs cujo driver Vulkan é realmente incompleto (Intel
Ivy Bridge/Haswell é o caso conhecido). Numa GPU diferente, corrupção
visual no resize indicaria outra coisa — confirme o warning do driver
(`MESA-INTEL: ... Vulkan support is incomplete`, ou o equivalente do seu
driver) no stderr antes de aplicar esta correção.

---

## Painel flutuante que escurece até ficar preto

### Sintoma

Um painel com **sombra** que vive numa camada por cima da tela — o painel de
sugestões do `autocomplete`, um `dialog`, um toast — vai ficando
progressivamente mais escuro a cada quadro, até virar um retângulo preto. O
detalhe que denuncia o mecanismo: **as linhas por onde o cursor passa voltam ao
normal** e as outras continuam escurecendo. Num `autocomplete` filtrado até
sobrar uma opção só, o efeito **não** aparece — a única linha é sempre a
realçada, e a realçada desenha fundo opaco todo quadro.

### Causa

A mesma GPU/driver da seção acima (Intel Ivy Bridge/Haswell no Vulkan da Mesa).
O corpo do container é repintado a cada quadro, mas o **quad da sombra** —
preto translúcido — não é apagado junto: ele se soma sobre o que já estava ali.
Onze quadros de preto a 0,35 já são um painel praticamente preto. Onde algo
opaco é redesenhado por cima (a linha realçada, a linha sob o cursor), a conta
zera; onde nada opaco é redesenhado, ela acumula.

Diagnóstico (dá para fechar em dois minutos, sem RenderDoc): troque a cor da
sombra por vermelho e o fundo do painel por verde. Se o vermelho aparecer
**sobre** o verde em faixas de intensidades diferentes, é isto. Depois rode o
mesmo binário com `WGPU_BACKEND=gl` — no OpenGL a mesma sombra renderiza
correta e estável.

### Correção

`WGPU_BACKEND=gl`, exatamente como na seção anterior (as três camadas de
ambiente valem igual).

Do lado do motor, nada mais depende disso: os três painéis que traziam sombra —
o do `autocomplete` (`src/widget.rs`), o cartão do `dialog` (`src/dialogs.rs`)
e o cartão do toast (`src/toasts.rs`) — perderam a `shadow` e ganharam a elevação
por um **fundo opaco mais claro** (`background.weak`) mais a borda que cada um já
tinha. Opacos, e por isso imunes ao acúmulo em qualquer driver.

É a regra prática que vale para qualquer painel próprio: numa camada que flutua,
prefira elevar com **cor de fundo** a elevar com sombra.

---

## Gráficos e medidores que não desenham (só o texto aparece)

### Sintoma

Numa tela com `gauge`, `dial`, `lcdnumber`, `linechart`, `barchart`,
`piechart` ou `sparkline`, os **números dos eixos e os rótulos aparecem** e
nenhuma forma é desenhada — nem linha, nem barra, nem arco, nem fatia. Olhando
com atenção há um segundo detalhe: o **primeiro** desenho da tela costuma
aparecer, cortado em cima e à esquerda, e todos os seguintes somem.

### Causa

Duas coisas em série, e vale saber as duas.

**A primeira é o renderizador.** Quando o `wgpu` não sobe (é o caso das GPUs da
seção do topo deste arquivo), o `iced` cai no renderizador de **software**,
`iced_tiny_skia`. Numa máquina com driver sadio ninguém passa por ele; nessas,
ele é o renderizador normal.

**A segunda é um bug do `iced_tiny_skia` 0.14.0.** O recorte de um grupo de
primitivas de `canvas` é guardado já transformado, e o laço de desenho o
multiplica pela transformação **outra vez**. Com a translação aplicada em dobro,
o recorte de um canvas em (20, 50) é calculado em (40, 100): o primeiro desenho
sai cortado, e como o erro cresce com a posição na tela, todo canvas mais abaixo
fica com o recorte fora de si mesmo e não desenha nada. O texto escapa porque
segue outro caminho no renderizador — daí o sintoma parecer "só o texto".

Diagnóstico de um minuto: se **um** canvas sozinho numa janela desenha e **dois**
não, é isto.

### Correção

**Resolvida na origem: o `iced_tiny_skia` 0.14.1.** O repositório carregou, entre
a 0.93.0 e a 0.94.2, uma cópia do crate com a linha corrigida
(`vendor/iced_tiny_skia` mais um `[patch.crates-io]`); a 0.14.1 saiu com essa
mesma correção e o vendor foi apagado na 0.94.3.

A 0.14.1 traz **três** mudanças, e o vendor só tinha a primeira:

1. o recorte do grupo deixa de ser multiplicado pela transformação outra vez
   (o bug acima);
2. a ordem da multiplicação ao desenhar cada primitiva passou de
   `transformação × escala` para `escala × transformação`;
3. o mesmo para o texto, e um caso irmão no `layer.rs` (`Item::Cached` não
   multiplica mais os limites pela transformação).

Ou seja: quem estiver preso numa versão antiga não ganha nada em copiar só a
linha do item 1 — vale subir para a 0.14.1.

Se você vê este sintoma, confira a versão resolvida:

```sh
cargo tree -i iced_tiny_skia
```

`0.14.0` é a versão com o bug; `0.14.1` ou posterior, não. Um `cargo update -p
iced_tiny_skia` resolve.

Uma ressalva que continua valendo: `WGPU_BACKEND=gl` **não** ajuda neste caso —
se o `wgpu` não sobe de jeito nenhum, a escolha de backend não muda nada. Ela
vale para as duas seções anteriores, não para esta.

## Texto digitado some quando a janela muda de tamanho

### Sintoma

Num app responsivo, o que a pessoa escreveu num campo desaparece no instante em que a
janela cruza a fronteira de uma faixa: estreitar limpa o `textinput`, a aba aberta de
um `tabs` volta para a primeira, o `scrollable` sobe ao topo, o foco muda de elemento.
Fechar e abrir de novo não traz o texto — ele nunca foi para lugar nenhum.

### Causa

O `if @media.is("mobile") { … } else { … }` decide a **árvore**, não o estilo dela.
Quando o viewport cruza o limiar, um ramo sai inteiro e o outro é montado do zero, e o
`iced` não tem como mover estado de widget entre árvores diferentes: o texto digitado
num campo **sem vínculo** vive no widget, e o widget deixou de existir. É a mesma razão
pela qual um componente chamado nos dois ramos não é a mesma instância — o `state` é
chaveado pelo caminho do nó, e o caminho mudou.

### Correção

O que precisa sobreviver mora numa chave, não no widget:

```gv
if @media.is("mobile") {
  column { Menu() textinput(placeholder = "Nota", ::value = @nota) }
} else {
  row { Menu() textinput(placeholder = "Nota", ::value = @nota) Painel() }
}
```

`::value = @nota` põe o texto no contexto, que é endereçado por chave e não por
instância de widget — atravessa a troca de ramo, a reordenação de um `each` e o hot-
reload. Para o resto (scroll, aba, foco) não existe chave: se aquilo precisa persistir,
a saída é **não** separar em ramos e rearranjar pelo `.gss` (`direction`, `columns`,
`visibility: hidden`), que mantém a mesma árvore e os mesmos widgets vivos. `display: none` não serve:
tira o nó do lugar, e o estado dele se perde.

O caso mais comum é uma tela que cobre a outra (um filme, uma ficha). Esconda a de baixo em vez de a pôr num
`else`, e ela volta com a rolagem onde estava, sem ser pintada enquanto isso:

```gv
stack(class = tela) {
  column(class = tela, :class.escondida = @filme != "") { Grade() }
  Filme(if = @filme != "")
}
```

```gss
.escondida { visibility: hidden; }
```

O `glacier check` acusa o campo de texto sem vínculo dentro de um ramo de `@media`,
com arquivo e linha. Uma etiqueta que aparece nos dois ramos com o mesmo nome e precisa
do próprio estado se resolve dando `key` à instância.

---

## A tela abre na faixa errada e só se corrige no primeiro resize

### Sintoma

Um app responsivo abre numa janela de 500 px e vem **em linha**, com a grade de três
colunas, como se a janela tivesse 1280 — e só se ajeita quando alguém arrasta uma
borda. `@media.width` mostra o número errado no primeiro quadro.

### Causa

Até a 0.186 o motor só ficava sabendo do viewport pelo evento `Resized`, e o `iced` não
emite um para a janela recém-criada: a primeira árvore era avaliada no default interno
(`1280×800`), não no tamanho que o app pediu.

### Correção

Suba para a 0.187, onde o `daemon` semeia o viewport com o tamanho que ele mesmo pediu
ao abrir — na janela principal, nas filhas de `open_window{ size = … }` e na
reabertura. Num app preso a uma versão anterior, o contorno é não decidir nada do
primeiro quadro pelo viewport: deixe o `flow` rearranjar (ele não precisa do número) e
trate o resto no `on_enter`. Teste no motor: `viewport_semeado_decide_a_primeira_tela`.

---

## Painel ou item que "não desliga" desde a 0.172

A verdade vem do tipo: o **texto** `"false"` (ou `"0"`) é um texto não vazio,
portanto verdadeiro. Um `ctx.aberto = "false"`, um `ctx.set("aberto", "false")` ou
um `define_data("aberto", "false")` ligam o `if = @aberto`, sem erro nenhum.

Grave o tipo: `ctx.aberto = false` no Luau; `ctx.set_bool` / `ctx.set_value` /
`motor.define_value` no Rust. O `glacier check` aponta a escrita literal no Luau;
flag gravada por variável, vinda de JSON em texto ou do Rust, só procurando.

---

## Componente de biblioteca (`@nome/…`) que não aparece ou perdeu o estilo

- **Um aviso no lugar do componente (debug) ou erro na carga (release):** a cópia não está em
  `.glacier/libs/<nome>/`. Rode `glacier deps sync`; num pacote ou num binário com assets
  embutidos, confira se a pasta foi junto (ver `WEB.md` e a seção *Bibliotecas de UI* do README).
- **Um elemento do app sem estilo depois de trocar um componente local pela biblioteca:** ele
  usava uma classe que o componente antigo declarava como global. As folhas de uma biblioteca só
  valem dentro dela; declare a classe no `app.gss`. O `glacier check --strict` a acusa como órfã.
- **A cor do app não chega nela:** o que atravessa é o token. Declare o `--nome` que ela usa no
  `:root` do `app.gss`.

## Rolagem travada com a CPU em 100%: o app está sem GPU

### Sintoma

O app abre e funciona, mas rolar uma lista com imagens dá poucos quadros por segundo e um núcleo fica
em 100%, mesmo em release. Nada aparece no log.

### Causa

Quando o `wgpu` não acha uma GPU que sirva, o `iced` troca para o renderizador de software
(`tiny-skia`) sem avisar. Confira se o processo abriu a placa:

```bash
ls -l /proc/$(pgrep -n meu-app)/fd | grep renderD    # nada = software
```

Um caso conhecido são as Intel de 3ª geração (HD 2500/4000) no OpenGL, driver `crocus` da Mesa. O
`wgpu-hal` 27 pede um contexto EGL "robusto", o driver responde `EGL_BAD_MATCH`, e o `wgpu-hal` só
tenta de novo sem isso quando o erro é `EGL_BAD_ATTRIBUTE`. O Vulkan dessas placas também não serve
(ver a primeira seção).

### Correção

Uma lib do crates.io não consegue corrigir a dependência de quem a usa, então a correção é no **app**:
uma cópia do `wgpu-hal` 27.0.4 com o caso tratado, e no `Cargo.toml`

```toml
[patch.crates-io]
wgpu-hal = { path = "vendor/wgpu-hal" }
```

Em `src/gles/egl.rs`, dentro do `loop` que cria o contexto, antes do braço do `BadAttribute`:

```rust
(Err(khronos_egl::Error::BadMatch), Some(_)) => {
    robustness = None;
    continue;
}
```

e, antes do `create_context` do ramo `supports_opengl`, `let _ = egl.bind_api(khronos_egl::OPENGL_API);`,
porque a primeira tentativa deixa a API em OpenGL ES.

**Cuidado:** com a GPU ligada, uma janela X11 aberta com `WAYLAND_DISPLAY` vazio e um compositor
Wayland alcançável pelo `XDG_RUNTIME_DIR` terminou em pânico (`Surface::configure: Invalid surface`)
no nosso teste. Num X11 sem compositor Wayland por perto, funcionou.

## Avisos de Vulkan e VDPAU no terminal ao abrir um vídeo

### Sintoma

O vídeo toca, mas cada um que abre escreve no terminal, mesmo com `WGPU_BACKEND=gl`:

```
MESA-INTEL: warning: Ivy Bridge Vulkan support is incomplete
Failed to open VDPAU backend libvdpau_nvidia.so: cannot open shared object file: No such file or directory
```

### Causa

Não é erro, e não falta instalar nada. A libmpv testa os decodificadores da máquina em ordem (Vulkan, NVDEC, VA-API,
VDPAU), e quem escreve são os drivers. O `WGPU_BACKEND` não muda isso: ele só vale para a interface.

O segundo aviso aparece quando a VA-API também não serviu, e o vídeo foi para a CPU. Numa HD 2500 é o caso do HEVC
(x265) e do H.264 de 10 bits; o H.264 de 8 bits vai pela placa.

### Correção

**Só nesta máquina** (a do Antonio: Intel HD 2500, Ivy Bridge, sem NVIDIA), instale e rode os apps com:

```bash
export GLACIER_HWDEC=vaapi-copy
```

Ponha no `~/.zshrc`, ao lado do `WGPU_BACKEND=gl`. Para os apps abertos pelo ícone, ponha `GLACIER_HWDEC=vaapi-copy`,
sem o `export`, num arquivo de `~/.config/environment.d/` (as camadas estão na primeira seção), e entre de novo na sessão.

A placa continua decodificando o H.264 de 8 bits, e o resto continua na CPU. O que muda é que a mpv não testa mais o
Vulkan e a VDPAU.

**Não leve isto para o app nem para outras máquinas.** O padrão, `auto-copy-safe`, serve também a quem só tem Vulkan
Video, NVDEC ou VDPAU; com `vaapi-copy`, essas máquinas decodificariam na CPU.
