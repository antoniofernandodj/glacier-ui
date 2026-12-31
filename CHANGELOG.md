# Changelog

Formato: [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/).

O crate está em **0.x**: pela convenção do Cargo, um bump de *minor* (`0.40` →
`0.41`) **pode quebrar API**, e é o que este projeto usa para mudanças
incompatíveis. Toda quebra vem listada em **Quebras** com o que fazer para migrar.

## Não lançado

### Quebras
- **Lista ou objeto de `app_store` passado por prop** chega ao ViewModel do filho como tabela, como já era com o `state`.
  Tire o `json.decode(vm.props.lista)`.

### Adicionado
- **`scrollable(follow_end = true)`**: abre no fim e o acompanha enquanto o conteúdo cresce, até o usuário rolar para
  longe dele. É a conversa e o log ao vivo.
- **`textarea(on_submit = enviar())`**: o Enter envia e o Shift+Enter quebra a linha. O `textarea` ganhou também o
  `autofocus`.
- Em Rust, `NodeType::Scrollable` ganhou o campo `follow_end`, e `NodeType::TextArea`, `on_submit` e `autofocus`.

### Corrigido
- **`each` com `key` numa `column`**: o app caía ("Downcast on stateless state") quando um item trocava de widget sob a
  mesma chave, por um `if` ou `match` dentro dele.
- **`each` com `key` numa `row`**: outro item na mesma posição herdava a rolagem e o foco do anterior.
- **Lista e objeto de `app_store` na tela** têm tipo: `@lista is not empty` e `if @lista` davam verdadeiro para uma
  lista vazia. No `vm` eles continuam sendo o JSON em texto.

## glacier-ui 0.201.1, glacier-media 0.2.0 — 2026-12-30

### Quebras
- **`glacier-media`**: com o vídeo tocando, a posição chega como `Aviso::Posicao`, e não mais como `Aviso::Estado`, e
  `Aviso::Quadro` vem a cada quadro. Quem usa o crate direto trata os dois. Quem usa o `glacier-ui` não muda nada.

### Adicionado
- **A placa pinta o `video`** no Linux: converte as cores e reduz o quadro fora da CPU, onde isso pesava num
  filme em 4K. `GLACIER_VIDEO_PINTURA=cpu` volta ao caminho antigo.
- **O ritmo do `video`**: decodifica adiantado, mostra cada quadro na hora dele e, com `GLACIER_PERF=1`, conta os
  quadros fora do ritmo e os perdidos.

## glacier-ui 0.201.0, glacier-cli 0.49.0, glacier-markup 0.1.2 — 2026-12-30

### Quebras
- **`video(…)` é uma ação do motor**, como `audio(…)`: um comando do app com esse nome precisa de outro.

### Adicionado
- **`video`**, a primitiva que toca vídeo dentro da janela pela libmpv (feature `video`): legenda, faixas,
  velocidade, `fit`, `poster`, `::state` e `::tracks` com tipo, ações `video.toggle("x")` e o global Luau
  `video`. Sem a feature ou sem a biblioteca, o app abre e mostra o erro. Ver `docs/VIDEO.md` e
  `examples/video`.
- **`videoplayer`**, o player pronto: barra, tempo, volume, velocidade, faixas de áudio e legenda, atalhos, tela
  cheia, avisos rápidos e controles que somem. Cores pelos `--player-*`, pedaços pelos `slot`s. O slot `subtitles` põe itens do app
  no menu das legendas, e o `buffered` mostra os trechos que o app já baixou.
- **As peças de um player**, para montar outros: `seekbar`, `idlearea`, `flash`, o `gestures` do `video`, os ícones
  `glacier:play` (e mais 19) no `svg`, e as funções `duration(@s)` e `percent(@v)` nas expressões. O
  `examples/players` tem quatro players feitos com elas.
- **Tela cheia de um nó só**: `window.toggle_fullscreen("id")` e `fullscreen_window(true, "id")`.
- **Legendas do `video`**: SRT, ASS/SSA, VTT, SUB, SMI, PGS e VobSub, também dentro de `.zip` e `.gz`; a codificação é
  descoberta (ou escolhida); a que está ao lado do vídeo com o mesmo nome entra sozinha; atraso, idioma e forçada; e ela
  sobe acima dos controles (`subtitle_inset`).
- **`subtitle_style`**, a aparência da legenda num registro que o app guarda, o painel pronto que o edita
  (`subtitlestyle`) e a amostra (`subtitlesample`). O `videoplayer` traz o painel, "abrir arquivo", o atraso (`G` e `H`)
  e a codificação.
- **`filedrop`**: um arquivo arrastado de fora do app para a janela. No Linux, só no X11.
- **`value_of(@qual, "campo")`** nas expressões: o valor da chave cujo nome está num dado.
- `Context::run_action`: um componente em Rust dispara a ação que recebeu numa prop.
- **`visibility: hidden`** no `.gss`: o nó guarda o lugar e o estado (a rolagem, o texto de um campo), sem ser pintado
  nem receber eventos. Serve à tela que fica embaixo de outra.
- `video.volume_by`, `video.speed_by`, `video.next_audio`, `video.toggle_subtitles` e `video.select` como ação.
- **A tela não apaga durante o filme**; `keep_awake = false` desliga.
- O motor tem textos próprios em português e inglês (`glacier.player.*`), que o catálogo do app pode trocar.
- **Tela cheia**: `window.fullscreen()`, `window.exit_fullscreen()`, `window.toggle_fullscreen()`, a função
  `fullscreen_window()` no Luau e a chave `@glacier_window_fullscreen`.
- O `glacier check` conhece `VideoState`, `VideoTracks`, `VideoTrack` e `VideoChapter` sem `type`. Um `type` do
  app com o mesmo nome vence.

### Corrigido
- **`glacier fmt --migrate` estragava um comentário escrito entre os atributos de uma tag**: o `//` virava parte do
  atributo seguinte (`:// …`), e o que ele dizia era reescrito. Um comentário agora sai como entrou.
- **Sair da tela cheia de um nó só** devolvia a tela com a rolagem no começo.
- **`var(--a, var(--b, #fff))`** no `.gss`: o `var()` dentro do valor reserva quebrava, e a cor sumia.
- **`glacier test`**: uma lista ou um objeto no `state` de um ViewModel não aparecia na árvore até um comando
  gravá-lo.
- **`::value = @objeto.campo` num componente com `state` ou ViewModel** lia e gravava uma chave global, e o
  widget ficava parado. Agora é o campo do estado da instância; o mesmo num `component(scope = parent)`.
- **`slider` ligado a um campo de um objeto** (`@filme.volume`) ficava no mínimo.
- **`audio.toggle("x")` dentro de um componente com script** não fazia nada: a ação ia para o componente.

## glacier-media 0.1.0 — 2026-12-30

### Adicionado
- **Um pulo larga a leitura presa**: num endereço HTTP que parou de mandar dados (um torrent à espera de uma peça), avançar
  ou trocar de faixa abre outra leitura, já no ponto pedido, em vez de esperar a primeira. Um pulo para onde ainda não há
  dados aparece como `buffering`.
- **`GLACIER_HWDEC`**, a variável de ambiente que escolhe o decodificador da placa (o `hwdec` da mpv) numa máquina. Sem
  ela, continua `auto-copy-safe`. Ver `docs/TROUBLESHOOTING.md`.
- **`glacier-media`**, um crate sem interface que toca vídeo e áudio pela libmpv, carregada em execução:
  sessões, comandos, estado, faixas, legenda externa e o quadro em memória. Uma `Fonte` toca do que o app
  souber ler, e o motor falso deixa testar sem vídeo. É a F1 do `docs/PLANO_PLAYER_VIDEO.md`.

## glacier-ui 0.200.0, glacier-cli 0.48.0, glacier-markup 0.1.1 — 2026-12-29

### Quebras
- **`open_dialog` devolve dois valores**: a escolha e uma tabela com os campos do diálogo. Quem o
  chama como último argumento de outra função (`table.insert(t, open_dialog("x"))`) passa a mandar
  os dois: ponha entre parênteses, `(open_dialog("x"))`.

### Adicionado
- **Testes mais curtos.** `new()` abre a tela como o app a abre (`views/app.gv`, tamanho da janela,
  stores semeados, `init` rodado); `tela:has("aba")` e `tela:count("cartao")` respondem sem passar
  por `find`; `tela:click("salvar")` faz o que o clique faz, no comando da instância certa; e
  `tela:store("sessao")` lê e grava um `app_store`.
- `find`, `find_all`, `has`, `count` e `click` aceitam a consulta em texto: `"aba"` é a classe,
  `"#raiz"` é o id. A tabela sem nenhum campo conhecido é erro, em vez de casar com tudo.
- `tela:eval` devolve tabelas, sem `json.encode`; `tela:call(função, …)` aceita vários argumentos,
  cada um com o seu tipo; `tela:answer(valor, campos)` preenche os campos de um `dialog`.
- **`open_dialog` devolve os campos do diálogo**: `local escolha, campos = open_dialog("editar",
  { nome = item.nome })`. Um formulário em `dialog` não precisa mais do `ctx["__dialog.x"]`.
- `::value = @campo` em `popup`, `monthyearpicker`, `daterangepicker`, `pageindicator`,
  `accordionitem` e `toolboxitem`; `::items` em `sparkline`, `rubberband` e `tumbler`; `::bands` no
  `gauge`. A forma sem o `::` continua valendo.
- **`glacier docs`**: `app_store`, `app_reset` e o tópico `cli` (os comandos e o que cada código do
  `check` quer dizer), além de atributos e funções que faltavam na referência.

### Mudado
- **Os presets seguem o MVVM com `app_store` e não usam o `ctx`**: passam em `glacier check --strict
  --sem-ctx`, vêm com as telas tipadas e com o `ctx.d.luau` fechado. O `make` ganhou `telas`,
  `tipos` e `test`, e o `make luau` confere também os `viewmodel { … }` escritos nos `.gv`.
- O `AGENTS.md` gerado recomenda esse padrão, com `queries`, telas tipadas, `@container` e telas
  compiladas.

### Corrigido
- **`popup(value = x)`, `accordionitem(value = x)` e os outros acima gravavam na chave global** quando
  usados num componente com ViewModel: agora gravam no estado da instância.
- **`app_reset()` não limpava listas e tabelas** que ninguém tinha lido naquele turno: um "sair"
  deixava os dados do usuário anterior.
- **O `init` ou uma consulta de um ViewModel podia esvaziar uma lista que outro ia mostrar**, na
  mesma montagem, quando a lista vinha do Rust ou de outra tela. Era intermitente, e no
  `glacier test` bem mais comum: um teste passava numa rodada e falhava na outra.
- O `glacier test` copiava o contexto inteiro para o Luau e de volta uma vez por ViewModel montado, a
  cada consulta à tela, mesmo sem nada a calcular.
- O `glacier check --sem-ctx` acusava `@media.width` e `@container.width` como leituras sem dono.
- O `glacier check` conferia o comando chamado por um `component(scope = parent)` contra uma função
  de mesmo nome do módulo da peça, e acusava argumento de tipo errado.
- O `make luau` dos presets continuava conferindo o ViewModel de um `.gv` já apagado.
- Os tipos do `init`, `computed` e `validate` de um `viewmodel` recusavam o `vm` anotado com o tipo
  gerado.
- **Uma prop com padrão `{}` recebia um texto vazio**, com o aviso "expressão vazia" no build e no
  terminal. Agora recebe o objeto vazio.

## glacier-ui 0.199.1, glacier-cli 0.47.1 — 2026-12-29

### Adicionado
- **O `glacier check` lê o tipo dos campos de um `app_store`.** Anote a lista onde o store é
  declarado, `linhas = json.array({}) :: { Linha }`, e o `each` das telas que o mostram passa a ser
  conferido, como já era com o `state` do ViewModel.

### Corrigido
- **`row_height` (ou `virtualize`) num `tableview` era ignorado.** Agora é a altura de toda linha do
  corpo e, com `height`, só as linhas visíveis são montadas. Quem já o escrevia vê a linha mudar
  para a altura declarada.
- **Filtrar uma lista com `virtualize` já rolada podia mostrar só os três últimos itens**, com o
  resto em branco, quando os que sobravam cabiam todos na tela.
- O `ctx.d.luau` podia sair com as `props` em outra ordem a cada geração, quando o arquivo tinha mais
  de um componente, e o `glacier check --tipos-check` falhava sem nada ter mudado.
- O `glacier check` não acusa mais `on_back`, `on_enter`, `on_leave`, `on_destroy` e
  `on_app_event` de handler sem uso: quem os chama é o motor.

## glacier-ui 0.199.0, glacier-cli 0.47.0 — 2026-12-28

### Adicionado
- **O botão Voltar do Android.** Fecha o que estiver por cima, um de cada vez: menu ou `popover`,
  diálogo, tela da pilha. Sem pilha, chama o `on_back()` da tela; sem nada para fechar, leva o app
  ao segundo plano. Antes, não fazia nada.
- `on_back()` pode devolver `false` para dizer que não havia nada a fechar. Quem não devolve nada
  segue como antes. Em Rust, é `Context::back_unhandled()`.
- No Android, `minimize_window()` e `window:minimize` levam o app ao segundo plano.

### Quebras
- Em Rust, `EngineMessage` ganhou a variante `SystemBack`: um `match` exaustivo precisa dela.

## glacier-ui 0.198.0, glacier-cli 0.46.0 — 2026-12-28

O app no celular: tocar, rolar, minimizar e as barras do sistema.

### Quebras
- **Com o dedo, `on_press` e `on_double_click` agem ao soltar**, e só se ele não arrastou. Com o
  mouse nada muda, e `window:drag` e as alças de arrasto seguem no aperto.
- **No Android, a tag do fork do `iced_winit` agora é `0.14.1-android3`.** Troque-a no `[patch]` e
  rode `cargo update -p iced_winit`. Sem ela, minimizar deixa a tela preta.
- Em Rust, `UiNode` ganhou o campo `area_segura`.

### Adicionado
- **O dedo rola qualquer lista, e soltar em movimento dá embalo.** Encostar para o embalo sem tocar
  no que está embaixo.
- `tableview`, `treeview` e `columnview`, com altura própria, também rolam pelo dedo, e com a roda
  suave do `scrollable`.

### Corrigido
- **Arrastar uma lista de botões ou de cartões com `on_press` abria o item em vez de rolar.** O
  `scrollable` agora retém o toque até saber se é um toque ou uma rolagem. Um `slider` dentro da
  lista fica com o arrasto no sentido dele, e uma alça de arrasto, depois de segurar.
- **No Android, a tela ficava preta ao voltar do segundo plano**, até fechar o app. O sistema
  destrói a janela nativa ao minimizar, e o fork do `iced_winit` agora refaz a superfície.
- **O app do preset `android` travava ao mudar a fonte ou o idioma do sistema.** O
  `config_changes` só cobria a rotação. Quem já gerou o app copia a linha nova do preset.
- **A `safearea` ficava em zero no Android.** O valor era lido junto com o template, antes de a
  janela existir. Agora é da avaliação, e muda com o app aberto: ao girar e com o teclado.

## glacier-ui 0.197.1 — 2026-12-27

### Adicionado
- **Android: `glacier_ui::android::diretorio_externo()`.** A pasta do app no armazenamento
  compartilhado (`getExternalFilesDir`), para arquivos grandes como vídeos e downloads. Não pede
  permissão; o Android a apaga ao desinstalar o app. `diretorio_de_dados()` segue sendo a privada.

## glacier-cli 0.45.0, extensão glacier-view 0.45.0 — 2026-12-27

### Adicionado
- `glacier docs layout` explica o "Carregar mais ao rolar", com `on_end`, `end_margin` e `has_more`
  do `scrollable` (glacier-ui 0.197).
- A extensão reconhece `on_end` como ação: link e F12 até a função que ela chama.

## glacier-ui 0.197.0 — 2026-12-27

### Quebras
- Em Rust, `NodeType::Scrollable` ganhou os campos `on_end`, `end_margin` e `has_more`.

### Adicionado
- **`scrollable(on_end = carregar_mais())`: carregar mais ao chegar perto do fim.** Dispara a
  `end_margin` pixels do fim (600), uma vez por chegada, e também quando o conteúdo nem enche a
  janela. `:has_more = @tem_mais && !@carregando` o segura enquanto carrega e quando acaba. Ver
  "Carregar mais ao rolar" em `glacier docs layout`.

## glacier-ui 0.196.0, glacier-cli 0.44.0, glacier-build 0.2.0, glacier-markup 0.1.0, extensão glacier-view 0.44.0 — 2026-12-27

Da F1 à F7 do `docs/PLANO_TELA_TIPADA_E_AOT.md`.

### Quebras
- **`glacier check --strict` reprova controle sem nome para o leitor de tela**: botão só com ícone
  ou símbolo, `image`/`svg` com ação, e campo de texto sem `placeholder` e fora de um `field`.
  Acrescente `aria_label = "…"`, ou `aria_hidden = true` no que é decorativo.
- Em Rust, `ferramentas::Achado` e `previa::Pedido` ganharam campos. Quem os constrói à mão
  completa com `..Default::default()`.
- Em Rust, `eval::StyleContext` e `stylesheet::StyleRule` ganharam o campo `container`.
- Em Rust, `NodeType::Flow` ganhou o campo `item_width`, e `NumAttr`, a variante `ItemWidth`.
- Em Rust, `widget::render_node` pede `assets` com a mesma vida da árvore (`&'a dyn AssetSource`).
- Em Rust, `UiNode::pseudo` é `Option<Arc<Pseudo>>`, e não mais `Option<Box<Pseudo>>`: nós de mesmo
  estilo dividem os estados. Quem altera usa `Arc::make_mut`.

### Adicionado
- **`flow(virtualize = altura, item_width = largura)`: a grade longa só monta os itens visíveis.**
  As colunas saem da largura que o `flow` tem, e rolar não refaz a tela. Ele não precisa ser
  filho direto do `scrollable`. Sem os dois atributos, o `flow` é o de sempre; só com o primeiro,
  o `glacier check` avisa (`flow-sem-item-width`). Ver "Listas longas" em `glacier docs
  desempenho` e o exemplo `grade_virtual`.
- Em Rust, `AssetSource::disk_path` (opcional): o arquivo em disco de um asset, para o motor o ler fora
  da thread da tela. O padrão é `None`, que lê por `read_bytes`.
- **`@container`: o componente responde ao espaço que tem, e não à janela.** Marque o pai com
  `container: true` no `.gss` e escreva `@container (max-width: 480) { … }`. No `.gv`, para quando a
  estrutura muda, `@container.width`, `.height`, `.portrait`, `.between(a, b)` e `.is("…")`. O motor só
  reavalia quando a medida cruza um limiar. O container precisa de `width: fill` ou de um número: o
  `glacier check` acusa o resto. Ver `docs/LINGUAGEM.md` e o exemplo `container`.
- Em Rust, `GlacierUI::settle_containers` repete avaliação e layout até a tela assentar, para testes
  sem janela.
- **As telas são compiladas no release.** `glacier_build::compile_views(&["views"])` no `build.rs`
  traduz os textos, as expressões e as condições dos `.gv` em Rust, e o `main` os entrega com
  `.compiled_views(glacier_ui::compiled_views!())`. No debug a tela segue interpretada, com
  hot-reload. `GLACIER_AOT=1` liga o compilado no debug (também ao compilar), e `GLACIER_AOT=0` volta ao
  interpretador. `cargo build --release -vv` lista o que foi compilado por arquivo, e o que não foi vira
  aviso do Cargo. Os presets já vêm assim. Num app existente, ver `glacier docs rust`.
- **`glacier test --aot`** roda os testes Luau sobre as telas compiladas. O exemplo é `examples/aot`.
- Crate `glacier-markup`: a linguagem `.gv` sem `iced` nem Luau, para o `build.rs` não compilar o
  motor. É interno; os caminhos de `glacier_ui` são os mesmos.
- `glacier-build`: a feature `recursos` (padrão) cobre logos e o recurso do Windows. Sem ela o
  `build.rs` não compila a biblioteca de imagens.
- **A tela tipada**: `type Servico = { … }`, `type Servico from "models/servicos.luau"`, e `nome: T`
  em `props` e `state`. O `glacier check` acusa campo que não existe (com o nome mais próximo),
  `each` sobre o que não é lista, prop de outro tipo, comparação que nunca dá verdadeiro, `match`
  que esquece um caso, argumento de ação errado e nome repetido entre `props` e `state`. O que não
  tem tipo não é conferido, e `prop(name = …)` continua valendo. Ver "Tipos na tela" em
  `docs/LINGUAGEM.md` e o exemplo `tela_tipada`.
- **`T? = null`** no `state`: um campo que existe e não tem valor. No Luau é `nil`.
- **`queries` no ViewModel**: a leitura assíncrona declarada, refeita quando uma das `keys` muda, com
  `debounce`. A view lê `@x.status` (`"loading"`, `"error"`, `"ready"`), `@x.data`, `@x.error` e
  `@x.refreshing`, e refaz com `on_click = x.reload()` (num comando, `vm:reload("x")`). Um pedido novo
  cancela o anterior, e a resposta que chega tarde, ou depois de o componente sair da tela, é
  descartada. Nos testes, `vm:resolve("x", dado)` e `vm:reject("x", erro)` dispensam a rede. Ver
  "Consultas" em `docs/LINGUAGEM.md` e o exemplo `consulta`.
- `glacier check --tipos` leva os tipos da tela para o `ctx.d.luau`, e lê a anotação do `state` de
  um ViewModel (`json.array({}) :: { Servico }`).
- Extensão glacier-view: cor para os tipos, hover, F12 até a declaração do campo e completar depois
  de `@s.`.
- **`glacier check --json`**: os achados num array JSON, sozinho no `stdout`, com um `codigo`
  estável por regra, a `gravidade` e, quando a troca é mecânica, a `correcao` em bytes.
- `glacier check` sugere `virtualize` numa coluna de `scrollable` cheia por um `each`. É uma
  `dica:`, que não reprova com `--strict`.
- **`glacier preview --size 360x640,1280x820 --locale pt-BR,en`** grava uma imagem por combinação,
  numa execução só.
- **`glacier tree arquivo.gv`**: o que a tela oferece, em texto ou `--json`: papel, nome, valor,
  estado e ação de cada nó, com o controle **sem nome** e o que ficou **sem área** no layout. É a
  mesma árvore que o leitor de tela recebe, e aceita as opções do `preview`.
- Nos testes Luau, `find`/`find_all` aceitam `role` e `name`:
  `tela:find({ role = "button", name = "Salvar" })`.

### Corrigido
- Rolando com a roda do mouse, os botões ignoravam os quadros. Um que entrasse na tela no meio da
  rolagem, numa lista com `virtualize`, aparecia desabilitado até o próximo redesenho.
- **O motor voltou a compilar para o navegador** (`wasm32`). Uma tela com `viewmodel` ali falha no
  registro, com o motivo, como já falhava uma com `script`. A CI passa a compilar o alvo.
- Um texto com `size` zero, vindo de um dado, derrubava o app.
- No navegador, um toast ou um botão com `transition` derrubava o app, por usar o relógio do sistema.
- `on_click = foo.bar()` em que `foo` não é ação do motor passava calado pelo `glacier check`, e o
  botão não fazia nada.
- O `glacier check` lia o Luau de um `viewmodel { … }` como se fosse expressão do `.gv`, e acusava
  nome solto dentro dele.
- O leitor de tela recebia também os nós com `hidden` ou `display: none`.
- O `placeholder` de uma `textarea` não chegava ao leitor de tela como nome dela, e o nível de um
  título também não chegava fora do `prose`.
- O relatório do `glacier test --layout` podia sair sem as classes (`column` em vez de
  `column.form`).
- Um `::value` numérico sobre um campo de item (`each @itens as i`) gravava `2.0` no lugar de `2`.

### Mudado
- **Reavaliar uma tela custa menos da metade**: 60% menos instruções numa lista sem `.gss` e 82%
  menos numa com. Mudar um item só, por um `::value` ou pelo script, também ficou mais barato. O
  estilo de um nó é guardado entre avaliações, e uma lista ou um objeto no `ctx` deixou de ir e
  voltar por JSON em texto. Nada muda na escrita. Ver `docs/MEDICOES.md`.
- **Uma `image` com `width` e `height` numéricos não abre mais o arquivo no layout, e é decodificada
  em segundo plano.** No renderizador de software, uma grade de capas decodificava de novo, a cada
  layout, todas as que estavam fora da tela. Na GPU, as que estavam à vista esperavam a fila das que
  já tinham passado. Agora quem está na tela vai primeiro, e as decodificadas ficam em até 128 MB de
  cache. Uma imagem de até 64×64 continua saindo no primeiro quadro. Com `clip_circle` ou
  `zoom`, nada muda.
- Abrir o app gasta menos com os componentes embutidos (de 12 ms
  para menos de 1 ms no preset `dashboard`): cada um só é lido no primeiro uso.
- **Um trecho da tela que não lê nada é guardado**, e não montado de novo. Uma tela quase toda fixa
  com um contador reavalia cerca de dez vezes mais rápido.
- `GLACIER_PRIMEIRA_TELA=1` reparte o tempo até a primeira tela por fase.
- O leitor de tela lê o `tooltip` de uma imagem, e de um botão só com ícone ou símbolo, quando não
  há `aria_label`.

## glacier-ui 0.195.1

### Adicionado
- **`image(zoom = …, on_zoom = …)`**: clique amplia, clique secundário reduz, `Ctrl` + rolagem
  faz os dois, ancorados no mouse, e `Espaço` + arrasto move a imagem.

- Uma lupa desenhada pelo widget segue o mouse sobre a imagem.

### Mudou
- A imagem com `zoom` deixou de usar barras de rolagem arrastáveis: os indicadores só mostram a
  posição.

### Atenção
- Em Rust, `NodeType::Image` ganhou `on_zoom`.

## glacier-ui 0.195.0

### Adicionado
- **`splitter(max = "360 - 640")`**: teto por painel.
- **`image(zoom = "{fator}")`**: zoom sobre o tamanho ajustado, com rolagem.

### Corrigido
- A alça entre um painel flexível e um fixo à direita dele agora redimensiona o fixo, em vez de
  congelar o flexível.

### Atenção
- Em Rust, `NodeType::Splitter` ganhou `max`, `NodeType::Image` ganhou `zoom` e `grip::Alvo` ganhou
  `TrilhaInvertida`.

## glacier-cli 0.43.1, extensão glacier-view 0.43.1 — 2026-12-23

- **O painel da prévia mostra a compilação andando** (`Compilando o projeto: 123 de 649`). A
  primeira prévia compila o app inteiro, e minutos com uma frase parada pareciam um travamento.
  No terminal, o `glacier preview` também deixou de esconder a saída do `cargo`.
- **Um componente aparece recortado no tamanho dele**, a menos que o `.preview.json` defina
  `size`: um interruptor de 32 px num quadro de 800x600 parecia um desenho vazio.
- O painel avisa quando as props estão só com o valor padrão e quando o desenho saiu vazio.
- Fechar o painel encerra também o `cargo`, que continuava compilando sozinho.

## glacier-ui 0.194.0, glacier-cli 0.43.0, extensão glacier-view 0.43.0 — 2026-12-23

### Adicionado
- **`glacier preview arquivo.gv`**: um PNG da tela ou do componente, com as folhas, o tema, as
  fontes e as bibliotecas do app, sem abrir janela. Props, contexto, estado e tamanho de exemplo
  vêm da linha de comando ou de um `arquivo.preview.json` ao lado. Os scripts do app não rodam, a
  menos de `--run`. Ver `glacier docs previa`.
- **Extensão do `.gv`: botão "Abrir prévia"**, que mostra a imagem ao lado do editor e a refaz ao
  salvar. Só numa pasta confiável, porque compila e executa o projeto.
- `GlacierUI::screenshot`: os pixels de uma tela desenhada sem janela (tamanho, escala e posição
  do mouse), com `Captura::pixel` e `Captura::png`. Exemplo: `gv_png`.

### Corrigido
- **Extensão do `.gv`: `"@ui-kit/stat_card.gv"` era lido como a chave `@ui`.** O caminho de uma
  biblioteca de UI ganhou cor própria, link e F12 até o arquivo em `.glacier/libs/` (ou numa
  `libs/`), e aviso quando a biblioteca não foi baixada ou não tem o arquivo. A tag importada
  dela também: link, props no hover e diagnóstico de props.
- `require("…")` num `script`/`viewmodel` do `.gv`, de biblioteca ou não, tem link e F12.
- Classe, componente e `--var` internos a uma biblioteca não são mais destino de link do app.
- O `as = Nome` de um import tinha a cor do `as` do `each`, e o nome não tinha nenhuma.

## glacier-ui 0.193.1 — 2026-12-22

### Corrigido
- **Um ViewModel dentro de uma subárvore reaproveitada do cache parava de acompanhar o
  `app_store`.** Quando mudava só uma chave lida fora dela (o caso comum:
  `@glacier_window_maximized` na barra de título, ao maximizar a janela), o motor dava por
  desmontadas as instâncias que vinham do cache. Elas seguiam na tela, mas as gravações seguintes no
  store, os derivados e o `reset_on` não chegavam mais a elas. Agora a entrada do cache guarda as
  instâncias que contém e as reporta quando é reaproveitada.

## glacier-ui 0.193.0 — 2026-12-22

Bibliotecas de UI entregues só como markup. A primeira é a
[`rustploy-ui`](https://github.com/antoniofernandodj/rustploy-ui).

### Quebras
- `style(href = "…", scoped = true)` ignorava o `scoped` e carregava a folha como global; agora
  ela é local. Para manter o efeito antigo, tire o `scoped`.
- Em Rust, `NodeType::Link` ganhou o campo `scoped`: quem constrói ou desestrutura a variante
  sem `..` precisa acrescentá-lo. O mesmo vale para `StyleSheet`, que ganhou `variables_padrao`.

### Adicionado
- **`link(rel = stylesheet, …, scoped = true)`**: uma folha em arquivo que vale só para o
  componente ou a tela que a declarou, com o `href` ao lado do próprio `.gv`. Um `link` sem
  `scoped` continua global. Usar `scoped` no `resources` do `app`, em outro `rel` ou junto de
  `global = true` é erro na carga. Exemplo: `estilos_escopados`.
- **Bibliotecas de UI, só markup**: `link(rel = import, href = "@ui-kit/stat_card.gv", as =
  StatCard)` e `require("@ui-kit/formato")` leem de `.glacier/libs/ui-kit/`. As folhas e os
  componentes de uma biblioteca não alcançam o app. Biblioteca não baixada: em debug o app abre
  com um aviso no lugar do componente; em release é erro. `GlacierDaemon::libs(pasta)` troca a
  pasta. Exemplo: `biblioteca`. Nada é baixado com o app rodando.
- **Traduções de biblioteca**: com `locales = "locales"` no `glacier-lib.toml`, os
  `locales/<locale>.json` dela carregam junto e as chaves ficam sob o nome dela
  (`t("ui-kit.salvar")`). O app troca uma frase com `{"ui-kit": {"salvar": "…"}}` no catálogo
  dele. Num arquivo de biblioteca, o `glacier check` acusa `t("…")` sem o nome dela ou com chave
  que não existe.
- **Folha comum de uma biblioteca**: `styles = "styles"` no `glacier-lib.toml` põe os `.gss`
  da pasta em todos os componentes dela, e em nenhum do app. O `:root` de uma biblioteca é
  só o padrão; o token de mesmo nome do app manda.
- `AssetSource::list(dir)`, com padrão vazio: lista os arquivos de uma pasta. Uma fonte própria
  precisa implementá-lo para as traduções de biblioteca carregarem.
- **`glacier check` confere as bibliotecas de `.glacier/libs/`**, sempre com o `ctx` global
  proibido, e aponta o arquivo dela: o que alcança o app (`global = true`, tema, `ctx`),
  arquivo que falta ou que sai da pasta, motor mínimo. Do lado do app, acusa um `@lib/…` de
  biblioteca não baixada ou de arquivo que ela não tem. Rodado na pasta da biblioteca
  (`glacier check ../ui-kit`), acrescenta as regras de sempre, para o autor.
- `glacier check --tipos` inclui os ViewModels das bibliotecas.

### Mudou
- O `check` e o `fmt` não descem numa pasta com `glacier-lib.toml` dentro da árvore: ela é outra
  raiz, e o `fmt` não reescreve a cópia de terceiro.

### Corrigido
- O README e a referência ainda diziam que um `style` inline é global por padrão; ele é local
  ao arquivo.

## glacier-cli 0.42.0 — 2026-12-22

### Adicionado
- **`glacier add dono/repo.git`**: baixa a biblioteca do GitHub, declara em `deps` no
  `glacier.jsonc` e fixa o commit em `.glacier/glacier.lock`. `dono/repo@v1.2.0` escolhe a
  versão; sem ela, a maior tag. `glacier deps` lista e `glacier deps sync` baixa o que falta, o
  que `serve`, `test`, `check` e `fmt` também fazem antes de compilar.
- O `glacier check` das bibliotecas, do motor 0.193.0 acima.
- `glacier docs bibliotecas`: usar, ajustar, entregar e escrever uma; `gss` e `rust` dizem o
  alcance de cada folha, como embutir os arquivos e o `sync_deps()`. O `AGENTS.md` dos projetos
  novos aponta para ele.

### Corrigido
- O pacote dos projetos novos (`make linux-dist`, `windows-dist` e `fazer.bat`) leva as
  bibliotecas junto de `views/`. No `.deb` é uma linha a descomentar no `Cargo.toml`.
- Os READMEs dos presets `minimo` e `completo` diziam que o `color` de um `button` é o fundo;
  desde a 0.171 ele é o texto.

### Projetos já criados
- Não mudam. Quem for usar `glacier add` num deles copia o `Makefile` e a pasta `packaging/` de um
  projeto novo; o `AGENTS.md`, se quiser o índice atualizado.

## glacier-build 0.1.1 — 2026-12-22

### Adicionado
- **`glacier_build::sync_deps()`**: o `glacier deps sync` no `build.rs`. Falha é aviso em
  desenvolvimento e erro em release. Só baixa o que falta ou está em outro commit que o do lock;
  com tudo em dia, nem usa a rede.

## glacier-deps 0.1.0 — 2026-12-22

Crate novo: baixa e fixa as bibliotecas de um app. É o que há por trás do `glacier add` e do
`glacier_build::sync_deps()`; um app não precisa dele direto.

---

## glacier-cli 0.41.0 — 2026-12-21

(O motor não muda: segue o 0.192.1.)

### Adicionado
- **`glacier docs`**: a referência da lib embutida na CLI, por tópico, por widget ou
  função, e com `buscar <termo>`. Avisa quando o projeto pede outra versão do motor.
- Entrada própria de `button` na referência, que não existia.

### Mudou
- O `AGENTS.md` de um projeto novo virou um índice curto (antes, o manual inteiro, com
  5.535 linhas), e nasce um `CLAUDE.md` que o importa. Projetos já criados não mudam;
  para adotar, copie os dois arquivos de um projeto novo.

---

## glacier-ui 0.192.1 — 2026-12-21

### Corrigido
- `surface` com `on_select`: o clique esquerdo num item ou no fundo da grade não segue mais
  para quem está em volta. Um `on_press` do contêiner ("clicar fora limpa a seleção") desfazia
  a escolha no mesmo aperto, e arrastar um grupo pelo corpo de um item movia só ele. O clique
  direito continua seguindo.

## glacier-ui 0.192.0 — 2026-12-21

### Mudou
- `surface`: arrastar um item selecionado agora leva **todos os selecionados**: eles
  acompanham o mouse, cada um com o destino marcado, e o grupo para na borda da grade.
  O `on_move` ganhou `keys` (o grupo). Um app com `on_select` e `on_move` precisa
  reposicionar todas as `keys`; quem só usa `key` moveria um item apesar de o desenho
  mostrar o grupo. Sem seleção, nada muda.

## glacier-ui 0.191.0 — 2026-12-20

### Corrigido
- `glacier test`: cada teste roda com um `storage` vazio só dele, numa pasta
  temporária que some no fim do arquivo. Antes os testes dividiam o
  `.glacier-storage` de quem desenvolve o app: o que um gravava virava o estado
  inicial do seguinte, e um teste que falhava antes de limpar deixava lixo.

## glacier-ui 0.190.0 — 2026-12-20

### Adicionado
- Escape desiste do diálogo aberto: aciona o botão neutro dele (Cancelar/Não),
  ou o clique-fora se ele for dispensável. Com um menu aberto por cima (o de um
  campo do diálogo), o Escape fecha só o menu. Um progresso sem `on_cancel` e um
  erro não dispensável não fecham. Nova variante `EngineMessage::Escape`.

### Corrigido
- Com um diálogo do motor aberto, os `shortcut()` da tela de baixo não disparam
  mais (já era assim com o "voltar").

## glacier-ui 0.189.1 — 2026-12-20

### Corrigido
- `glacier check` contava as classes reservadas dos diálogos (`.dialog`,
  `.dialog__title`…) como "definidas e sem uso".

## glacier-ui 0.189.0 — 2026-12-20

### Adicionado
- **Diálogos do motor estilizáveis pelo `.gss`.** `confirm`, `prompt` e `open_dialog`
  leem classes reservadas: `.dialog` (cartão: fundo ou `gradient`, borda, raio,
  `padding`, `width`, `spacing`), `.dialog__backdrop` (cor do fundo, `padding` e
  `align_y: start` para o cartão ficar no alto), `.dialog__icon` (`hidden: true` tira o
  glifo), `.dialog__title`, `.dialog__message`, `.dialog__detail` e `.dialog__button`
  com `--accept`/`--neutral`/`--destructive` e `:hover`. Sem as classes, nada muda.
- `cursor = default` (ou `arrow`).

### Corrigido
- **Clique direito atravessava diálogos feitos no template.** Um nó com `on_press`
  (a camada de fundo de um diálogo) não tinha opinião sobre o cursor, e o `Stack`
  entregava o cursor às camadas de baixo: o botão direito abria o menu de contexto da
  tela embaixo do diálogo. Agora o nó declara o cursor `Idle` (o de um filho, como o
  `Pointer` de um botão, continua valendo).
- O "Cancelar" padrão de `confirm`/`prompt`/… passa por `i18n.tr("Cancelar")`: um app
  com catálogo em inglês mostra "Cancel".

## glacier-ui 0.188.0 / glacier-cli 0.40.0 / extensão glacier-view 0.42.0 — 2026-12-20

### Adicionado
- **`surface`**: a grade de células. Filhos em `(column, row, width, height)`, arrasto
  com encaixe (o item todo ou só uma alça), seleção por clique, `Ctrl`/`Shift` e laço.
  Exemplo: `area_de_trabalho`.
- **`draggable` e `dropzone`**: arrasto com destino, entre ramos distantes da árvore.
- **`lazy_import` e `import_component`/`unload_component`**: um componente que só é lido,
  parseado e ganha VM quando um script pede. Erros voltam como `false, mensagem`. O
  `glacier check` confere caminhos e nomes; `glacier test` carrega de verdade.
- **`textinput(on_blur = …)` e `commit_on_blur`**: sair do campo chama uma ação ou envia
  como o Enter, antes do clique que tirou o foco. `Esc` e um Enter que já enviou não
  disparam. Não vale para campo `secure`.

### Corrigido
- **Clique direito com um menu de contexto aberto** troca pelo menu do novo lugar. Antes
  só fechava o atual.
- **O resize esquecia os `@media` dos outros templates**: cada registro apagava as
  condições do anterior, e uma tela só voltava a avaliar se a do último arquivo mudasse.

### Quebras
- Só para quem casa `NodeType` em Rust: `TextInput` ganhou `on_blur` e `commit_on_blur`.

---

## glacier-cli 0.39.3 / extensão glacier-view 0.41.3 — 2026-12-18

(O motor não muda: segue o 0.187.3. A CLI só re-embute a extensão nova.)

### Corrigido
- **Extensão do `.gv`: Ctrl+Clique/F12 em `media` não ia mais para um `ctx.media`.**
  O prefixo reservado do viewport — `@media`, `@media.is(…)`, `@media.width` e também
  o erro comum `{media}` — abre a seção *Responsivo* da referência. O `@` é parte do
  símbolo clicável, e a resolução de chave/ação só roda depois da trava do prefixo.

---

## glacier-cli 0.39.2 / extensão glacier-view 0.41.2 — 2026-12-18

### Corrigido
- **`app_reset()` não tinha tipo no `glacier.d.luau` do preset.** Auditoria entre o
  prelúdio do motor (os globais que ele injeta) e as declarações do arquivo: depois de
  `media`/`app` (0.187.1) sobrava só este — global público desde a 0.183.0. Os demais
  ausentes são os `__glacier_*` internos, que não devem ter tipo de usuário.
- **A extensão do `.gv` realçava 15 globais do motor contra 76 que o preset declara.**
  `media.width`, `app.emit`, `app_reset()`, `toast`, `broadcast`, `busy`, `viewport`,
  `date`, `http`, `zip_*` e mais 30 apareciam dentro do bloco `script` como texto
  comum — cara de função do app, não de API injetada. A lista de
  `glacier-luau.tmLanguage.json` foi estendida para os declarados no preset, menos o
  DSL de teste (`assert_*`, `viewmodel_test`, …), que só existe em `*.test.luau`.
- Conferido com o `luau-lsp` sobre um trecho usando `media`/`app.emit`/`app_reset`:
  zero achados, e os casos `open_file` vs `open_files` continuam casando cada um pelo
  próprio nome (`\b` faz a reescolha na alternância).

### Adicionado
- **`tests/extensao_globais_luau.rs`:** amarra as duas listas, que descrevem a mesma
  coisa e divergiam em silêncio porque nada as ligava — o teste exige que todo global
  tipado no preset (fora o DSL de teste) esteja na lista de realce, com guardas de
  tamanho para não passar por vacuidade. Controle negativo conferido: tirar um nome da
  gramática faz reprovar citando aquele nome.

## glacier-ui 0.187.3 — 2026-12-18

### Corrigido
- **`glacier check` acusava os breakpoints padrão de não existir.** Sem nenhum
  `@breakpoints` declarado, o motor cai em `mobile`/`tablet`/`desktop`
  (`breakpoints_ativas` → `breakpoints_padrao`), mas a lista que o check compara era
  montada **só** com o que a folha declara — e no ramo do `.gv` faltava ainda a guarda
  que o ramo do `.gss` tinha. Resultado: um `@media.is("mobile")` perfeitamente válido
  virava "o breakpoint 'mobile' não existe em `@breakpoints`" em qualquer app que não
  escreve a folha. Era falso positivo do aviso que já existia desde a 0.187, não dos
  dois novos.
  - Agora a lista do check é semeada com os três padrões quando nada é declarado, o
    que também unifica os dois ramos (o `tem_bps` desapareceu): nome que não está na
    folha nem nos padrões continua acusado.
  - Achado ao plantar um caso conhecido no gate do rustploy-gui — app que não declara
    `@breakpoints` nenhum. Teste:
    `media_check_nao_acusa_os_breakpoints_padrao_sem_folha`.

## glacier-ui 0.187.2 — 2026-12-18

### Corrigido
- **O check acusava o prefixo `@media` escrito em comentário.** Foi o primeiro
  contato dos avisos novos com um app de verdade (rustploy-gui, 170 `.gv`): um
  `// Janela estreita: as seções viram abas (ver @media)` gerou achado, e com
  `--strict` isso reprova a porta de CI **por um comentário** — que é justamente o
  uso que o item 6 do `PLANO_PENDENCIAS.md` quer fazer do `--strict`. As varreduras
  de `@media` agora andam sobre o texto com `//` e `/* … */` trocados por espaços,
  no `.gv` e no `.gss` (um `/* @media (breakpoint: velho) { … } */` também calava um
  breakpoint que não existe mais).
  - A variante local (`sem_comentarios`) existe porque o `strip_comments` do
    `stylesheet.rs` não conhece strings: engolir a aspa de um `"https://…"` deixaria
    os balanceadores de parêntese/chave do módulo sem par e **silenciaria achados
    verdadeiros** dali em diante no arquivo. Troca 1-para-1 em *caracteres*, então a
    varredura inteira — incluindo o `linha_de` — usa só o texto limpo.
  - Medido no app real: 1 achado antes, **0** depois, nos dois modos. Os outros
    quatro avisos da frente já davam zero ali.
  - Teste: `media_check_nao_acusa_o_prefixo_em_comentario`.

## glacier-ui 0.187.1 / glacier-cli 0.39.1 / extensão glacier-view 0.41.1 — 2026-12-18

Fecha as lacunas da frente responsiva que ficaram entre o motor e as ferramentas:
o motor entregou tudo na 0.187, mas dois avisos do plano nunca saíram do papel, o
`media` do Luau não tinha tipo, e a frente não existia no `README.md` nem na
referência que vai dentro do `.vsix`.

**Por que a CLI vai junto, e não só o motor:** os dois artefatos alcançam o usuário
por caminhos diferentes. O `glacier check` é um `cargo run` do app de quem usa —
quem define o motor testado é o `Cargo.toml` dele —, então os cinco avisos chegam
com o `glacier-ui 0.187.1` no crates.io. Mas o `glacier.d.luau` do preset e a
extensão do `.gv` estão **dentro do binário da CLI** (`glacier-cli` declara
`[dependencies]` vazio, não linka o motor): sem a 0.39.1, o programador recebe o
aviso novo no check e continua com o editor marcando `media.width` como global
desconhecido.

### Adicionado
- **`glacier check` — os dois avisos que faltavam do plano responsivo**
  (`verificar_media`), completando os cinco:
  - **chave de contexto chamada `media`** — o prefixo é reservado pelo viewport,
    como o `app` de `@app.x`. Acusa o `@media` lido como chave, o `{media}`, o
    `ctx.media` (no `script` do `.gv` **e** nos módulos `.luau`) e um
    `@media.<campo>` que não existe — este último cai no contexto como a chave
    literal, ou seja, lia vazio em silêncio.
  - **campo de texto sem vínculo dentro de ramo de `@media`** — trocar de ramo
    destrói o que foi digitado, porque o ramo sai da árvore inteira. Vale na
    forma de bloco (com a cadeia `else` que a segue) e na curta
    (`textinput(if = @media…, …)`); `::value` no nó resolve.
  Os blocos `style { … }` de um `.gv` ficam fora da varredura: ali dentro
  `@media (max-width: 600)` é a at-rule do CSS, e acusá-la punha o aviso na
  linha errada. Testes:
  `media_check_acusa_media_reservado_e_campo_solto_em_ramo`.
- **`media` e `app` no `glacier.d.luau` do preset** — o runtime já injetava os
  dois desde a 0.187, mas nenhum dos tinha tipo, então em `languageMode: strict`
  o luau-lsp marcava `media.width` e `app.emit(...)` como global desconhecido: a
  API existia e o editor dizia que não. Declarados `Media`/`Breakpoint` com
  `platform` como união dos três valores. Conferido com
  `luau-lsp analyze --definitions=@glacier=…`: zero achados; sem o arquivo, os
  mesmos trechos reprovam.
- **Extensão do `.gv`**: realce de `@media` e dos campos dele na gramática, e
  F12/hover que levam o prefixo para a seção *Responsivo* da referência embutida
  (antes o Ctrl+Clique procurava `ctx.media.width` no workspace e respondia "nenhuma
  definição"). A extensão não tem provider de completions, então o item do plano
  se cumpriu por gramática + navegação. Registro necessário para o doc valer:
  `safearea` em `NATIVE_TAGS` e `on_app_event` em `ACTION_ATTRS`.

### Corrigido
- **A `docs/LINGUAGEM.md` prometia um aviso que o código não emitia** — dizia que
  o `check` acusa campo sem vínculo dentro de ramo `if @media`. Não acusava. Agora
  acusa, e a frase descreve o que existe.
- **O `AGENTS.md` dos presets listava `max_width` como feature de `@media` e dizia
  "dessas quatro" depois de listar sete.** `parse_media_condition` rejeita
  `max_width` (`Unsupported @media feature`): a doc ensinava a escrita que dá erro.
- **As tabelas fechadas do `AGENTS.md` estavam para trás.** "Todas as
  propriedades — são estas, e só estas; qualquer outra é ignorada com aviso" não
  tinha `direction` nem `columns`; a de atributos universais não tinha `platform`
  nem `on_app_event`; o catálogo não tinha `safearea`. Quem lesse era instruído a
  tratar feature válida como erro de digitação.

### Documentado
- **`README.md`**: capítulo *Responsivo: a tela se reorganiza* (rearranjo no `.gss`,
  `@breakpoints`, `@media` no `.gv`, plataforma e área segura), `safearea` na
  tabela de tags, `app.emit`/`media` nos globais Luau e o exemplo na lista.
- **`docs/GSS_MODERNO.md`**: seção 0.187 com o porquê das pontas diferentes
  (`min/max-*` inclusivas, do CSS; faixa de `@breakpoints` é `[min, max)`) e a
  invalidação por limiar.
- **`docs/TROUBLESHOOTING.md`**: duas entradas novas — o texto digitado que some ao
  cruzar a faixa, e a tela que abria na faixa errada até o primeiro resize (o bug
  de viewport semeado que a 0.187 corrigiu).
- **`crates/glacier-cli/templates/_comum/AGENTS.md`** e a referência da extensão:
  a frente responsiva inteira no lado do `.gv`, `safearea` e `app.emit`.
- Os planos são o ledger: `PLANO_LAYOUT_RESPONSIVO.md` §8 marcado como entregue com
  as evidências, e no `PLANO_PENDENCIAS.md` a linha dos "65 achados do `--strict`"
  foi liquidada — a medição da 0.187 já dava zero.

## glacier-ui 0.187.0 — 2026-12-17

### Adicionado
- **Layout responsivo no `.gss`:** `direction: row|column` troca o eixo de um
  `row`/`column` e `columns: 3` troca o número de colunas de um `grid` em
  `@media`; o inline continua vencendo a folha.
- **Breakpoints com nome:** `@breakpoints { mobile: 0 600; … }` alimenta
  `@media (breakpoint: mobile)` no `.gss`, `@media.is("mobile")` no `.gv`, e
  `media.is("mobile")` no Luau. Sem o bloco, valem `mobile`, `tablet` e
  `desktop` com 600 e 1024.
- **`@media` no template:** `@media.width`, `@media.height`,
  `@media.between(a, b)` (`[min, max)`), `@media.is("nome")`,
  `@media.portrait` e `@media.platform`. Redimensionar invalida o template
  quando cruza um limiar do próprio `.gv`; leitura crua reavalia a cada resize.
- **`@media (platform: …)`** e `@media.platform` com `desktop`, `web` e
  `android`; `current_platform()` agora distingue o alvo Android.
- **`safearea { … }`** com `top`/`right`/`bottom`/`left`. Fora do Android é
  neutro; o backend pode injetar os insets reais (`safearea::set(Insets)`).
- **Evento do app para estado de instância:** `app.emit("…")` no Luau e
  `on_app_event = acao()` no markup alcançam a instância sem o pai escrever no
  `state` interno; um componente Rust também recebe `Component::on_app_event`.
- `glacier test --layout 400x800,1280x820` mede várias faixas no mesmo teste.

### Quebras
- **Import local é o padrão.** `link(rel = import, …, as = X)` vale só no arquivo
  que importou. `app(imports = global)` é o opt-out depreciado. Migre cada
  arquivo com `link(rel = import, href = "…", as = X)`; um nome de valor ainda
  pode precisar de `global = true`.
- **`style` é local ao arquivo por padrão.** Um bloco que antes era global passa
  a precisar `style(global = true)`. `scoped = true` segue aceito, redundante.
- Os builtins da lib foram migrados para `style(global = true)` para não perder
  o estilo que os widgets internos usam.

### Corrigido
- **`tela:vm("Nome")` acha de novo o componente importado localmente.** Com o
  import local por padrão, a chave de registro virou `Nome@arquivo`, e o runner de
  testes comparava pelo nome curto: todo `:vm()` que endereça por nome passou a
  devolver "a tela não montou a instância". Na conferência do rustploy-gui contra
  a 0.187 isso derrubou **128 testes** de uma vez. Casa o nome curto e a chave
  inteira; a mensagem de erro agora lista o que de fato montou. Teste:
  `vm_da_tela_e_achada_pelo_nome_curto_com_import_local`.
- **A primeira tela já usa o tamanho real da janela.** O motor só ficava sabendo
  do viewport pelo evento `Resized`, e o iced não emite um para a janela
  recém-criada: a árvore nascia avaliada no default (`1280×800`), então um app
  responsivo abria na faixa errada — uma janela de 500 px vinha em linha, com a
  grade de três colunas e `@media.width` mentindo — e só se corrigia no primeiro
  resize. O daemon agora semeia o viewport com o tamanho que ele mesmo pediu ao
  abrir (`GlacierUI::set_viewport`), na principal, nas filhas de
  `open_window{ size = … }` e na reapertura. Testes:
  `viewport_semeado_decide_a_primeira_tela`,
  `exemplo_empilha_a_shell_pelo_direction_do_gss`.
- **O prelúdio Luau carrega de novo.** `media` é injetado como afirmação de topo
  no prelúdio, que roda antes dos globais do motor — toda VM de componente com
  `script` morria em "attempt to index nil with 'is'", derrubando o `script`, o
  ViewModel e o `glacier test`. As tabelas de viewport/media passaram a ser
  criadas antes do prelúdio.
- O template reavalia quando o viewport cruza media queries só dele.
- O runtime usa o tipo de `@media.portrait`; um `false` não é mais lido como
  texto verdadeiro numa condição.

## glacier-ui 0.186.0 — 2026-12-16

### Adicionado
- **Minimizar e restaurar pelo script:** `minimize_window()`, `restore_window()` e
  `toggle_minimize_window()` agem sobre a própria janela (em Rust,
  `Context::minimize_window(MinimizeRequest::…)`). Para outra janela, mande um
  `broadcast` e chame a função no `on_broadcast` dela: é o que uma barra de tarefas
  dentro do app precisa.
- **Restaurar funciona no Wayland**, onde o winit ignora o pedido: o motor usa o
  `xdg_activation_v1` com o número de série do último clique. Testado no KWin 6.6.
  Como lá o sistema não diz se a janela está minimizada, vale o que o app pediu: se
  ela foi minimizada por fora (barra do sistema), o primeiro
  `toggle_minimize_window()` não faz efeito visível e o segundo a traz de volta.

### Corrigido
- **Um pedido feito no `on_broadcast` para a própria janela** (`close_window()`) só
  valia no próximo evento dela, até ~1 s depois. Agora vale na hora. Teste:
  `pedido_feito_no_on_broadcast_e_atendido_na_hora`.

## glacier-ui 0.185.2 — 2026-12-16

### Corrigido
- **`on_press` e `on_double_click` dentro de um componente iam para a tela errada.**
  Eram as únicas ações de um nó comum que não levavam o dono de quem as escreveu:
  num componente com script/ViewModel, a ação caía na tela de fora, que não a
  conhece, e sumia. Agora seguem a regra do `on_click`. Os embutidos
  (`window.drag()`) e as ações da tela não mudam. Teste:
  `test_on_press_dentro_de_componente_chega_no_componente`.
- **O `broadcast` feito no `on_destroy` se perdia.** Numa janela fechada pelo
  sistema (Alt+F4), o motor era descartado com o broadcast ainda na fila. Agora as
  outras janelas o recebem. Teste: `broadcast_do_on_destroy_chega_nas_outras_janelas`.
- **Muda para quem contava com o `on_press` de um componente com script chegando à
  tela**: escreva `on_press = "app:acao()"`, que tira o dono.

## glacier-ui 0.185.1 — 2026-12-14

### Corrigido
- **Ação de widget dentro de um componente ia para a tela errada.** Um
  `dropdownbutton(on_click = deploy())`, `inputgroup(on_action = …)`, `toolbutton`,
  `buttonbox` ou `alert(on_close = …)` usado **dentro de um componente com
  script/ViewModel** mandava a ação para a tela de fora (o `app:` do widget tirava
  também o dono de quem a escreveu): o clique principal do split button não fazia
  nada, enquanto o `menuitem` do slot funcionava. E `roundbutton`, `commandlink`,
  `chip` e `wizard`, que repassam com `@on_click`, entregavam a ação ao próprio
  widget. Agora uma prop `on_*` leva o dono de quem a escreveu, e uma ação que já
  tem dono (`Nome::…`, `Nome@@inst::…`) não ganha outro por cima. Na tela raiz nada
  muda. Testes: `test_acao_de_widget_dentro_de_componente_chega_no_componente`.
- **Muda para quem repassava ação de propósito para o próprio componente**: um
  componente seu com `button(on_click = @on_click)` usado dentro de OUTRO
  componente agora entrega a ação a quem a escreveu (o de fora), não a ele mesmo.

## glacier-ui 0.185.0 / glacier-cli 0.39.0 — 2026-12-14

### Adicionado
- **Vínculo no item de um `each`.** `::value = @linha.nome` (e `::checked`) dentro de
  `each @linhas as linha` grava no item da lista — o vínculo vira
  `<lista>.<i>.nome` e a escrita entra no JSON. Antes gravava uma chave plana que
  ninguém lia. Exemplo novo em `examples/viewmodel/linhas.component.gv`.
- **Tipos dos ViewModels.** `glacier check --tipos` escreve um `export type
  <Caminho>Vm` por ViewModel no `ctx.d.luau` (state, campos de store, computed,
  props tipadas, `reset`/`valid`), para anotar `function(vm: ServiceDadosVm)`.
- **`glacier check --vm-inline <pasta>`** extrai cada `viewmodel { … }` dos `.gv`
  para `.luau` (mesmas linhas, `require` relativo reapontado), para o luau-lsp.
- **`check`: prop `type = action` com ação solta** (`action = nav_docker`) é aviso;
  `glacier fmt --migrate` acrescenta os parênteses.
- **`check`: nome solto em expressão** (`t("k", n = contagem)`, `if = aberto`,
  `:text = ligado ? …`, `if visivel {`) é aviso: escreva `@contagem`.
- **`/* glacier: fundo-proposital */`** numa regra do `.gss` cala o aviso de fundo
  igual ao do tema (caixa recuada dentro de cartão de outra cor).
- **Política de estabilidade da sintaxe** (`docs/LINGUAGEM.md`) e os `.gv` fixos de
  `tests/sintaxe_estavel/`, conferidos pela CI.
- `glacier.d.luau` do template: `app_store` devolve `Store<T>` (os campos com tipo,
  `set` e `reset`).

### Corrigido
- `check`: classes que os componentes embutidos usam (`.field-label` do `field`)
  não são mais "definida e nenhum `.gv` a usa" quando o app as repinta.
- `check`: `nome = function` dentro de um construtor de tabela não é mais
  "handler que nenhum `.gv` chama".

## glacier-ui 0.184.0 / glacier-cli 0.38.0 — 2026-12-13

### Adicionado
- `app_store`: gravação explícita. `Store.set { campo = v, … }` grava vários
  campos de uma vez, `Store.set("campo", v)` grava um (com `nil`, volta ao
  padrão) e `Store.reset()` / `Store.reset("campo")` voltam ao padrão. Todos
  conferem o campo contra os padrões declarados.

### Quebras
- **`Store.campo = v` é erro.** Uma atribuição não dizia que a linha mudava
  estado que outras telas mostram. Migração: `Store.campo = v` →
  `Store.set("campo", v)`, ou um `Store.set { … }` para gravações seguidas.
  Cuidado: na forma de tabela um valor `nil` some (`{ campo = nil }` não tem a
  chave) e não grava nada. Quando o valor pode ser `nil`, use `set("campo", v)`.
- `set` e `reset` são nomes reservados: um `app_store` com campo assim dá erro.

## glacier-ui 0.183.1 / glacier-cli 0.37.1 — 2026-12-13

### Corrigido

- O cabeçalho do `ctx.d.luau` gerado por `glacier check --tipos` descreve o
  arquivo que tem: com o contrato fechado diz que fechou (antes explicava a
  reserva `[string]: any` que já não estava lá), e só cita script como origem
  quando há chave gravada por script — um app todo em MVVM não vê mais
  `ctx.x = …` no arquivo.

## glacier-ui 0.183.0 / glacier-cli 0.37.0 — 2026-12-13

### Adicionado
- `app_reset()`: fim de sessão (o "desconectar" de um app). Apaga todo o estado
  do app no contexto — `app_store` de volta ao padrão, o `state` dos ViewModels,
  as chaves soltas — e faz cada ViewModel contar como novo: na próxima montagem
  o `init` roda de novo. Antes, apagar o `ctx` à mão deixava a instância montada
  com o estado zerado e sem o que o `init` preenchia.
- `glacier check --sem-ctx` (CLI 0.37.0): para o app que fechou o `ctx` global. Acusa todo
  `ctx` em código Luau das views (fora de comentário e dos `.d.luau`) e toda
  leitura de `.gv` sem dono — nem prop, nem `state`, nem campo de
  ViewModel/store, nem variável de `each`/`var` — inclusive o argumento nu de
  `t("k", n = x)`. Um `component(scope = parent)` não é conferido (o dono é
  quem o usa); `glacier_*` e `__*` são do motor.
- Testes: `tela:eval(código)` devolve o `return` do trecho (nil, boolean,
  número ou string; uma tabela, devolva com `json.encode`). Ler de volta não
  precisa mais passar pelo `ctx` (`ctx.x = …` + `tela:get("x")`).

### Mudado
- O cabeçalho do `ctx.d.luau` gerado cabe em 79 colunas (regere com
  `glacier check --tipos`).

## [0.182.9] — 2026-12-10

### Adicionado
- Um campo de `app_store` exposto por `viewmodel { store = ... }` aceita vínculo de
  widget (`::value = @nome`, inclusive de um `scope = parent`): grava direto no store.

## [0.182.8] — 2026-12-09

### Adicionado
- `app_store(nome, padrões)`: estado do app com nome e padrão declarados, para o que
  stream e handlers gravam e a view lê. Os valores moram no contexto sob
  `store.<nome>.<campo>`; campo fora dos padrões é erro.
- `viewmodel { store = ... }` (um store ou uma lista): cada campo aparece na view como
  computed de mesmo nome, rastreado como dependência. Um ViewModel só com `store` é válido.

## [0.182.7] - 2026-12-09

### Corrigido
- **O `fetch` do `init` de um ViewModel montado depois da abertura nunca começava.** Os `fetch`, `after` e
  `every` pedidos por um `init` entravam numa fila que só era esvaziada uma vez, quando a janela abria. Um
  ViewModel que aparece depois (a aba que o usuário abriu agora) suspendia no `fetch` e a resposta nunca
  chegava, sem erro. A fila agora é esvaziada depois de cada mensagem despachada.

## [0.182.6] - 2026-12-09

### Adicionado
- **`vm.ctx` num ViewModel.** `init` e os comandos de um `.vm.luau` recebem o contexto global do app por
  `vm.ctx` (o mesmo `ctx` global), para passá-lo por parâmetro às funções que o editam em vez de lê-lo
  como global ambiente. Nada muda para quem continua usando `ctx` direto.

### Corrigido
- **Android: o app não tinha onde gravar arquivos.** O diretório de dados do app vinha de
  `XDG_DATA_HOME`/`HOME`, que não existem no Android, e caía em `./<id>` relativo ao diretório de
  trabalho (`/`, somente leitura). O `storage`, o `__data_dir` do Luau e qualquer arquivo gravado pelo
  app (a sessão do "Lembrar de mim", por exemplo) não persistiam. Agora o `android_main!` guarda o
  `filesDir` do app (`internal_data_path`) e `app_data_dir` o usa.

---

## [0.182.5] - 2026-12-09

### Corrigido
- **Campo de texto (`textinput`, `textarea`) não reagia ao toque no Android.** O `TextArea` do motor é uma
  cópia do `text_editor` do iced, que só entende mouse: tocar no campo nunca dava foco (só o campo
  `secure`, que é um `text_input`, funcionava). Agora o toque faz o mesmo que o botão esquerdo —
  pressionar = clique/foco, arrastar = seleção, soltar = fim do arrasto.
- **Preset `android`: o app abria e fechava na hora num aparelho real.** O `iced_winit` criava a
  janela (e a superfície do wgpu) antes de o Android entregar a janela nativa; o wgpu falhava com
  `RawWindowHandle(Unavailable)` e o renderizador de software dava panic. O fork
  `antoniofernandodj/iced_winit` na tag `0.14.1-android2` só conduz o app a partir do primeiro
  `resumed`. O preset (`Cargo.toml.template`) passa a apontar para ela; **apps já gerados** trocam
  `tag = "0.14.1-android"` por `"0.14.1-android2"` no `[patch]` e rodam `cargo update -p iced_winit`.
- **Preset `android`: `components/contador.gv` faltava na lista do `embed_assets!`**, então o app
  gerado falharia no celular com "não está entre os assets embutidos".
- **Preset `android`: `make release` / `fazer release` não achavam o APK.** O `cargo-apk` nomeia o
  arquivo pelo crate (`meu_app.apk`, com `_`) e o Makefile e o `fazer.bat` procuravam o nome do
  projeto (`meu-app.apk`, com `-`).

### Adicionado
- **Preset `android`: `views/components/safe-area.gv`** — reserva o espaço das barras de status e de
  navegação (o app é desenhado por trás delas) — e a seção "O que se aprendeu rodando num aparelho"
  no `ANDROID_TODO.md` (assinatura fixa do APK, Play Protect, barras do sistema, teclado só em campo
  de senha, fonte).

---

## [0.182.4] - 2026-12-09

### Corrigido
- Campo de texto de linha única (e `textarea`) com valor reescrito por um `on_change` — a máscara de telefone
  em Luau, por exemplo — não joga mais o cursor para o início. Digitar `2` e depois `1` dava `12` em vez de
  `21`: o `sync_editors` recriava o `Content` com o cursor em 0. Agora a posição é refeita contando os
  caracteres alfanuméricos antes do cursor, que sobrevivem à máscara (`Content::with_text_keeping_cursor`).
- Um `space` sem `width`/`height` dentro de uma `row` não faz mais a linha inteira ficar com altura `fill`.
  O `Row::push` do iced sobe o `Fill` vertical do filho para a linha, que passava a dividir o espaço com os
  irmãos `fill` da coluna e deixava um vazio enorme no meio da tela (linha de status acima de um
  `scrollable(height = fill)`). Agora o `space` enche só o eixo do pai: largura na `row`, altura na `column`.
  `width`/`height` declarados continuam valendo.

## [0.182.3] - 2026-12-08

### Corrigido
- Enter num campo sem `form_control` (ligado por `::value`, como num ViewModel) agora envia o `form` que o
  contém, quando o `form` tem `on_submit`. Antes só o clique no botão enviava.

## [0.182.2] - 2026-12-08

### Corrigido
- `glacier check` dava como inexistente o comando do pai chamado por um `component(scope = parent)`.

## [0.182.1] - 2026-12-08

### Corrigido
- `glacier check` acusava como sombra de chave global um nome usado por um `component(scope = parent)`.

## [0.182.0] - 2026-12-08

### Adicionado
- `component(scope = parent)`: o componente usa o ViewModel de quem o usa (lê, grava e chama comandos).
  Sem o `scope`, o comportamento não muda.

## [0.181.1] — 2026-12-07

### Corrigido

- Campo `secure`, `select` e `radio` com só `::value = @chave` (sem `on_change`) agora **gravam** a chave. Antes o valor
  digitado ou escolhido ia para uma ação vazia e se perdia: o campo de senha não recebia nada.
- `slider` sem `on_change` também grava na própria chave.

## glacier-ui 0.181.0 / glacier-cli 0.36.0 / extensão glacier-view 0.41.0 — 2026-12-07

### Corrigido (ViewModel em telas sem `script`, desde a 0.175)

- Numa tela sem `script` (de arquivo ou escrita no `app.gv`) o ViewModel não tinha VM Luau:
  `init` não rodava e os comandos não respondiam.
- A tela inicial só montava os ViewModels no primeiro evento.
- O valor padrão do `state` não chegava a widgets ligados por nome (`::value`, `::options`,
  `columns`, gráficos), que abriam vazios.
- `gauge(bands = …)` e `sparkline(items = …)` agora leem o estado da instância.

### Mudado

- Presets `minimo`, `android`, `crud`, `formulario`, `dashboard`, `janelas` e `completo` em MVVM.
  `rust` e `wasm32` (lógica em Rust) e `catalogo` (vitrine de widgets) não mudaram.
- Exemplos executáveis `derivados`, `linguagem_expressoes`, `linguagem_gss`, `linguagem_ocupado`,
  `linguagem_props` e `verdade_pelo_tipo` em MVVM. `linguagem_frentes` continua como estava: existe
  para mostrar `state` de componente, `@app.` e a emissão `app:ação`.
- Extensão: `tab_active_class`, `label_class` e os demais `*_class` têm link para o `.gss`.

## glacier-cli 0.35.2 / extensão glacier-view 0.40.2 — 2026-12-06

### Corrigido
- **Extensão: F12 em `@message` ia para um `toast { message = … }` no corpo do ViewModel**, e não para o `message = ""` do
  `state`. A busca pegava a primeira ocorrência de `nome =` depois de `{` ou `,`. Agora procura por seção do `return`
  (`state`, depois `computed`, `validate` e `commands`) e só então em qualquer lugar. Vale para o corpo inline e para o `.vm.luau`.

## glacier-cli 0.35.1 / extensão glacier-view 0.40.1 — 2026-12-06

### Corrigido
- **Extensão: F12 em `@nome` e em `::value = @nome` agora vai à declaração dentro do `viewmodel { … }` do próprio `.gv`.**
  Antes só funcionava com `viewmodel(src = "x.vm.luau")`; com o corpo inline o campo do `state` (e `computed`, `validate`,
  comandos) não tinha link.

## glacier-ui 0.180.0 / glacier-cli 0.35.0 / extensão glacier-view 0.40.0 — 2026-12-06

### Mudado
- **`viewmodel` sai do `resources` e vai para o nível do `component`.** O `resources` declara o que o componente
  *usa* (imports, estilos, scripts); o ViewModel é o *comportamento* dele, e ficava no mesmo bloco de um `link`.
  Agora é irmão do `resources`:

  ```gv
  component {
    resources { link(rel = import, href = "linha.component.gv", as = Linha) }

    viewmodel {
      return { state = { valor = 0 }, commands = { subir = function(vm) vm.valor += 1 end } }
    }

    column { … }
  }
  ```

  `viewmodel(src = "x.vm.luau")` sobe do mesmo jeito. É a forma única: um `viewmodel` dentro do `resources` agora é
  erro, com a dica de onde pô-lo. O motor por dentro não mudou (o nó é movido para o `resources` depois do dessugar).
- **`glacier fmt` respeita o Luau do `viewmodel { … }`.** Antes reindentava o corpo como se fosse markup (cada linha
  pelo número de `{`/`(`), achatando `function … end` e `if … end`. Agora o corpo é Luau cru: o `fmt` tira o recuo
  comum, põe o do bloco e mantém o aninhamento relativo que o autor escreveu. Idempotente.
- **Extensão: realce do Luau dentro do `viewmodel`.** Parâmetros de função e seus tipos, diretiva `--!strict`,
  chaves de tabela, as seções do ViewModel (`state`, `reset_on`, `init`, `computed`, `validate`, `commands`), `vm`,
  constantes em MAIÚSCULAS e propriedades (`vm.props.x`) ganham escopo próprio.

### Quebras
- `resources { viewmodel … }` deixou de valer. Mova o `viewmodel` para fora do `resources`, no mesmo `component`.

## glacier-ui 0.179.0 / glacier-cli 0.34.0 / extensão glacier-view 0.39.0 — 2026-12-06

### Mudado
- **`viewmodel { … }` em chaves no lugar do `viewmodel """ … """` (a forma da 0.178.0, que durou horas).** A lógica de um componente
  é o elemento `viewmodel`, no `resources`: dentro, Luau normal — um módulo que devolve a tabela —, com **chaves** como
  delimitador em vez de aspas triplas e sem o `return viewmodel { … }` repetido:

  ```gv
  resources {
    viewmodel {
      return {
        state = { dominio = "" },
        commands = { adicionar = function(vm) … end },
      }
    }
  }
  ```

  Para uma lógica grande, o mesmo elemento aponta para um arquivo: `viewmodel(src = "dominios.vm.luau")`. Uma forma só de
  declarar, dentro ou fora do `.gv`.
  - O módulo pode devolver a tabela pura (`return { … }`) ou, como antes, `return viewmodel { … }`: a forma é conferida
    do mesmo jeito nos dois.
  - As chaves dentro de string, de comentário (`--`, `--[[ ]]`) e de colchete longo não fecham o bloco.
  - O `viewmodel """ … """` da 0.178.0 foi **removido**; o nome do elemento não muda, só o corpo: chaves, Luau normal, `return { … }`.
  - `viewmodel_test("x.component.gv")`, `glacier check` e `glacier fmt` tratam o `viewmodel` inline como tratam o arquivo.
  - Docs, `AGENTS.md` do projeto novo e `examples/viewmodel` migrados.
  - **Extensão glacier-view 0.39.0:** o corpo de `viewmodel { … }` é colorido como Luau (o `}` que fecha é o da mesma coluna
    do `viewmodel`), o leitor da extensão lê o bloco cru (chaves em string, comentário e colchete longo não o fecham) e
    `viewmodel(src = …)` entra nos links e no F12 como o `viewmodel(src = …)`. Ainda sem F12 para dentro do corpo inline.

---

## glacier-ui 0.178.0 / glacier-cli 0.33.0 — 2026-12-06

### Novo
- **O ViewModel dentro do `.gv`.** `resources { viewmodel """ return viewmodel { … } """ }`, como o `script`: a View e o
  `state` que ela lê ficam no mesmo arquivo, sem um `.vm.luau` ao lado. É o modelo recomendado para a maioria dos
  componentes; o `viewmodel(src = "x.vm.luau")` continua valendo (e é o certo para um ViewModel de centenas de linhas
  que afogaria o markup). A semântica é a mesma; um componente tem um ou outro.
  - O `require` do corpo é relativo ao `.gv`; um erro de Luau aponta a linha do `.gv` (`x.component.gv#viewmodel-…:LINHA`).
  - `glacier check` confere comandos (existência, aridade, tipo) e escritas no `ctx` do corpo inline como confere um
    `.vm.luau`. `glacier fmt` preserva o corpo (texto cru, como o do `script`).
  - `viewmodel_test("views/x.component.gv", props)` testa o ViewModel inline sem tela; o `.vm.luau` segue aceito.
  - Hot reload: o corpo muda, o `.gv` é relido e o ViewModel é registrado de novo.
- `AGENTS.md` do projeto novo (herdado por todo preset), `README.md` e `docs/LINGUAGEM.md` passam a recomendar o
  inline, com o critério para extrair para arquivo. `examples/viewmodel` virou inline.

### Limites
- A extensão do VS Code ainda não leva F12/hover de `@nome` ao corpo inline (só ao `.vm.luau`), e o `luau-lsp` não
  tipa o corpo dentro do `.gv` (o mesmo que já vale para o `script` inline).

---

## glacier-ui 0.177.0 — 2026-12-06

(glacier-cli sem mudança.)

### Corrigido
- **`toggle(::checked = @x)` e `checkbox(::checked = @x)` sem `on_toggle` não gravavam.** O widget lia a chave, mas o
  clique mandava uma ação vazia e nada era escrito: o interruptor não mexia. Agora, sem `on_toggle`, o widget grava
  na própria chave (a ligação de duas vias, como o `textinput`). Vale também para o estado de componente
  (`__estado.<inst>.<campo>`), onde o erro aparecia — os testes escreviam a chave direto e não passavam pelo clique.

---

## glacier-ui 0.176.0 — 2026-12-06

(glacier-cli sem mudança.) Medido no `rustploy-gui`: digitar num campo de um ViewModel custava ~3,4 ms por tecla a
mais que o mesmo campo no `ctx` global. Duas causas, as duas corrigidas aqui.

### Corrigido
- **Digitar num campo de componente com estado reavaliava a tela inteira.** Ao montar uma instância, o motor lia o
  valor do estado no quadro de fora (a tela toda passava a depender da chave digitada) e o misturava na chave do
  cache da instância. Agora o valor entra na camada sem registrar dependência fora, e a leitura de uma variável de
  estado dentro da expansão registra a chave real (`__estado.<inst>.<campo>`, inclusive o caminho `errors.campo`).
  Medido no app real (build de release): digitar no campo da aba Domains passou de 3,6 ms para 0,14 ms por tecla,
  abaixo do mesmo campo no `ctx` global (0,21 ms). Vale para todo componente com `state`, com ou sem ViewModel.

### Mudado
- **Recalcular só o que mudou.** A passada de cálculo de uma instância (`computed`, `can`, `validate`) anota o que
  leu — as chaves do estado da instância, `__tentou` e se leu `vm.props` — e o motor guarda o valor delas. Na
  passada seguinte a instância cujas leituras não mudaram é **pulada**: nem Lua nem espelho do contexto. Digitar
  num campo que nenhum cálculo lê não roda mais nada; digitar num campo lido recalcula só aquela instância.
  O erro de um campo passa a depender do campo só depois da primeira tentativa (antes dela o validador não roda).
- Um módulo `.vm.luau` que usa o identificador `ctx` fora de comentário **nunca é pulado**: a leitura do global não
  passa pelo `vm`, e a mudança dele seria invisível. É o caso de recarga do módulo também (as leituras são
  esquecidas). Quem quer o ganho lê só pelo `vm`.

## glacier-ui 0.175.0 — 2026-12-05

(glacier-cli 0.32.0, extensão glacier-view 0.38.0.) Plano em `docs/PLANO_VIEWMODEL.md`; exemplo `viewmodel`.
Nada do que existia muda: um componente sem `viewmodel` não paga nada.

### Adicionado
- **ViewModel por componente** (`resources { viewmodel(src = "x.vm.luau") }`): `state` por instância,
  `reset_on`, `init`, `computed`, `validate` e `commands`, com `@errors.campo`, `@can.comando` e `@busy.comando`.
  Um botão cujo comando tem `can` desabilita sozinho; o ocupado é por instância e comando. O erro de um campo
  só aparece depois que um comando com `validate` tentou aquele campo; `vm:reset("a", "b")` limpa só esses.
- `gv::desugar_file(caminho)`: dessugara um `.gv` do disco lendo o ViewModel ao lado (o `gv::desugar`, que só
  recebe texto, recusa um template com `viewmodel`).
- **Testes**: `viewmodel_test(arquivo, props)` e `component(tela):vm(componente, n)`.
- `glacier check` lê o `.vm.luau` (comando, aridade, tipo, `::value` em `computed`; com `--strict`, escrita no
  `ctx`). Tipos `ViewModel`/`TestViewModel` no `glacier.d.luau`.
- **Extensão**: nó `viewmodel`; F12 e hover de `@nome` e `comando()` vão ao `.vm.luau`; `@nome` posicional
  (`text(@x)`) e em `if @x` também levam à definição.

### Corrigido
- No `glacier test`, `component()` recarregava a tela a cada leitura e cada carga dava outra identidade às
  instâncias: o estado (`state { }`) de um componente não sobrevivia entre `:input` e `:render`.

---

## glacier-ui 0.174.0 — 2026-12-05

(glacier-cli 0.31.0, extensão glacier-view 0.37.0.) Plano em
`docs/arquivados/PLANO_CHAVE_MATCH_COMPUTED.md`; exemplo `derivados`.

### Novo

- **`match @x { "a" { … } "b", "c" { … } else { … } }`**.
- **`computed { nome = expressão }`**: estado derivado, só da view.

### Corrigido

- **`state` dividido entre itens.** Num `each` com `key` dentro de outro, os itens de
  mesma chave em grupos diferentes tinham o mesmo estado; num `each` sem `key` dentro de
  um componente que estava num item com `key`, todos os itens dividiam um só.
- **`key` numérica** sumia da ordem do arrasto (`on_reorder`).
- O cache da avaliação passa a acompanhar a `key` (inserir no topo não reavalia a lista),
  e a coluna **virtualizada** também casa os widgets pela chave.
- Chave repetida numa lista é avisada no terminal.

## glacier-cli 0.30.7 / extensão glacier-view 0.36.0 — 2026-12-05

(O motor não muda: segue o 0.173.0.)

`var(--nome)` num `.gv` virou link: Ctrl+clique, F12 e o hover levam à declaração
`--nome:` — o `:root` que o arquivo alcança ou, sem ele, um `:root` do
workspace (normalmente o `app.gss`).

O CSS de um `style { … }` deixa de ser marcado como a linguagem `gss`: as chaves
dos seletores passam a usar os colchetes do próprio `.gv`, sem depender de o VS
Code ter carregado a configuração da outra linguagem. O destaque do GSS não muda.

---

## glacier-ui 0.173.0 — 2026-12-05

(glacier-cli 0.30.6: re-embute o motor, os presets e o manual; extensão glacier-view
0.35.0: a gramática e o analisador entendem o `style { … }`.)

### O CSS de um `.gv` vai num bloco

`style { .cartao { padding: 4; } }` (e `style(global = true) { … }`) no lugar de
`style """ … """`: o CSS abre chaves como o resto do `.gv`. O corpo continua
lido cru e termina no `}` que equilibra o seu `{`, sem contar chaves em
comentário ou string. Um `}` esquecido é apontado na linha da regra que ficou
aberta. `glacier fmt --migrate` converte os arquivos (e os blocos ```` ```gv ````
de um `.md`), e o `fmt` passa a reindentar o CSS junto.

### `component()` num app com a tela principal em arquivo

No `glacier test`, `component("views/app.gv")` não achava o script quando a tela
inicial vinha de `screen(src = …)`: o `init` e os handlers sumiam. Agora, num
`app(...)` sem `script` próprio, o script é o da tela inicial, e o `:missing()`
considera as ligações desse arquivo.

### Quebras

- **`style """ … """` é erro de parse num arquivo `.gv`.** Rode
  `glacier fmt --migrate`. Para carregar enquanto não migra,
  `GLACIER_FORMAS_ANTIGAS=aviso`.

---

## glacier-ui 0.172.0 — 2026-12-05

(glacier-cli 0.30.5: re-embute o motor, os presets e o manual; extensão glacier-view
0.34.3: a referência com a regra nova.)

### A verdade vem do tipo

Falso é o bool `false`, o número `0`, `null`/chave ausente, a lista ou o objeto
vazio e o texto `""`. **Todo outro texto é verdadeiro**, inclusive `"0"`,
`"false"`, `"null"`, `"[]"`, `"{}"`, `"não"`. O `is empty` segue a mesma regra.

O tipo passou a acompanhar o valor por onde se perdia: item e campo de `each`,
caminho (`@cfg.ligado`), prop, `spread`, `default`, `state`, `open_window{ data }`,
a chave `glacier_window_maximized` e o `value`/argumento do handler de um
`checkbox`/`toggle`/`slider`. API nova no Rust: `GlacierUI::define_value`,
`WindowSpec::with_value`, `Value::is_truthy`, `ContextMap::is_truthy`.

`glacier check` aponta o teste nu numa chave em que um script grava o texto
`"false"`/`"0"`; `glacier fmt --migrate` tira o `truthy = …` do `app`. Exemplo:
`verdade_pelo_tipo`.

De carona, corrigido no `check`: uma `function` declarada logo depois de uma
linha terminada em string (`local P = "x"`) era lida como `P = function`, e o
handler aparecia como inexistente.

`==` continua coagindo texto e número (`"0" == 0`): a regra de verdade não
muda a comparação.

### Quebras

- **`app(truthy = …)` saiu da API** (e a regra textual com ela). Apague a linha
  (`glacier fmt --migrate` faz isso).
- **Flags gravadas como texto passam a ligar.** `ctx.x = "false"` → `ctx.x = false`;
  no Rust, `ctx.set("x", "false")` → `ctx.set_bool("x", false)` e
  `define_data("x", "false")` → `define_value("x", false)`. Listas postas como
  texto JSON por Rust: `define_value`/`set_value`/`set_json`, senão `"[]"` é um
  texto (verdadeiro, e não vazio para o `is empty`).
- A chave `__whatsthis` ligada vale o bool `true` (era o texto `"1"`).
- **No Luau, o `value` de um widget com tipo chega com o tipo**: `boolean`
  (`checkbox`, `toggle`) ou `number` (`slider`, `rating`, `pagination`…).
  `value == "true"` → `value`. No Rust nada muda (`value: Option<&str>`), e
  `ctx.set(acao, valor)` mantém o tipo.

## glacier-view 0.34.2 · glacier-cli 0.30.4 — 2026-12-03 — links e cores do `.gss` na lista de classes

### Corrigido
- **`class = [a, b]` volta a ligar no `.gss`** (Ctrl+clique e F12), inclusive em lista
  de várias linhas e com nomes entre aspas. A classe condicional
  `:class.ativa = expr` também liga, pelo nome — e deixa de apagar os atributos que
  vinham depois dela na mesma linha.
- **Cores:** os nomes dentro de `class = [ … ]` e o de `:class.ativa` ganham a cor de
  classe.

---

## glacier-ui 0.171.1 · glacier-cli 0.30.3 — 2026-12-03 — `check` sem falso positivo em componente com `state`

### Corrigido
- **`glacier check` num componente com prop tipada, `state` e `script` próprio.** O smoke
  do preset `completo` achou três falsos positivos no `stat_card.gv`: a prop `destaque`
  e o estado `fixado` acusados de "esconder uma chave global que o app escreve" (o
  `check` misturava as props e o `state` de todo componente com as chaves que um script
  grava) e o handler `fixar` dado como inexistente (só os `.luau` eram lidos, não o
  `script """…"""` do componente). Agora só a chave gravada por um script conta como
  global, e as funções do `script` embutido valem como handler. A sombra de verdade
  continua acusada. Teste: `prop_estado_e_script_do_componente_nao_sao_globais`.
- CLI: projetos novos pedem `glacier-ui 0.171.1`.
- Presets `minimo`, `rust` e `android`: o `.btn_ghost` pintava o fundo com a cor do
  tema (antes era `color: var(--bg)`, que a migração de cor fez virar `background`, e o
  `check` passou a acusar). Agora é `background: var(--clear)` (`#00000000`): o mesmo
  desenho, sem a camada redobrada.

### Melhora
- **Projetos novos: os tipos do `glacier.d.luau` valem no editor desde o primeiro
  dia.** O `.luaurc` do template lista agora só `require` em `globals` — todo nome
  listado ali é tratado como `any` e **anula** o `.d.luau`, que é para isso que ele
  existe. Quem apresenta os tipos ao luau-lsp passou a ser o
  `luau-lsp.types.definitionFiles` (em forma de mapa, como a extensão pede) do novo
  `.vscode/settings.json` do template, que carrega `glacier.d.luau` e o novo
  `ctx.d.luau` inicial — escrito à mão só até o primeiro `glacier check --tipos`,
  que o reescreve com a chave de cada tipo. O `make luau` ganhou as definições
  nomeadas (a forma sem nome entra como pacote `@roblox`) e o mesmo `ctx.d.luau`.
  Apps existentes não mudam: o `.luaurc` e o `.vscode` deles são seus.
- **`glacier.d.luau`: `open_window` agora aceita as duas formas do prelúdio** —
  `open_window({ file = … })` e `open_window("componente", { … })`. A declaração só
  tipava a primeira; com tipos valendo no editor, o preset `janelas` acusou o
  próprio uso correto. Varredura nova: `glacier new` + `luau-lsp` nos 8 presets,
  zero achados.

## glacier-ui 0.171.0 · glacier-cli 0.30.2 · glacier-view 0.34.1 — 2026-12-03 — `feat!`: contexto tipado, cor do CSS, formas antigas como erro

Plano: `docs/arquivados/PLANO_0171_TIPOS_COR_FORMAS.md`; detalhes nas rodadas (4) e (5)
do `TODO.md`. A CLI só re-embute os presets, o `AGENTS.md` e as extensões.

### Quebras

- **`ContextMap` não é mais um `HashMap<String, String>`.** É um tipo próprio
  (`glacier_ui::ContextMap`) cuja entrada guarda o texto **e** o tipo (`glacier_ui::Value`:
  `Null | Bool | Number | String | List | Object`). A API de mapa continua (`get`, `insert`,
  `iter`, `entry`, `retain`, `extend`, `FromIterator`, serde); troque `HashMap::default()`
  por `ContextMap::default()` onde um contexto é esperado. `insert` de texto apaga o tipo;
  para gravar com tipo, `insert_value`/`insert_tagged`, e para ler, `value`/`tag`.
  `Context::with_types` saiu (use `Context::new`), e `Context` ganhou `set_value`/`get_value`.
- **Cor do CSS é o padrão.** `background` é o fundo e `color` o conteúdo em todo widget,
  inclusive `button`, `select`, `comboedit` e `menu`. Para migrar: `glacier fmt
  --migrate-color` (troca `.gss` e o `color` inline desses quatro, e tira o `gss_color` do
  `app`). `app(gss_color = legacy)` ainda volta ao sentido antigo, com aviso, e sai numa
  versão seguinte. Os builtins seguem o CSS mesmo num app `legacy`.
- **Forma antiga do `.gv` é erro de parse** num arquivo: `on_x = nome` (sem parênteses),
  `:attr = nome`, `class:x = …`, `{x|padrão}`, `template(if/:for_each)`, `equals =`/
  `not_equals =`/`one_of =`, `:for_each` num nó e a expressão composta sem `:`. Para
  migrar: `glacier fmt --migrate`. Enquanto isso, `GLACIER_FORMAS_ANTIGAS=aviso` (ou
  `glacier_ui::gv::set_formas_antigas_erro(false)`) carrega como antes. Seguem só avisados
  `@x == "true"` e o embutido do motor com alvo entre aspas (`"audio:play:x"`). Os
  templates `Template::Inline` não passam pela regra.
- **Tabela de ligações** ganhou `command` (`items`, `value`), `descriptionlist` e
  `dropdownbutton` (`items`), `otpinput` e `dateedit`/`datepicker`/`datetimeedit`
  (`value`): escreva `::value = @x`. Sem o `:`, é ligação sem marca (erro no estrito).

### Mudou

- `nome()` sem argumento chega ao XML e ao handler como `nome`: um builtin que acrescenta
  sufixo ao nome da ação (`command(on_select = executar())` → `executar:novo`) voltou a
  funcionar com a forma de chamada.
- Componente Rust recebe a forma de chamada no protocolo dele: `alternar(@s.id)` chega ao
  `update` como `alternar:3` (`component::acao_para_rust`). `Component::entende_chamada`
  (padrão `false`) diz quem prefere o JSON dos argumentos — o componente Luau.
- `fmt --migrate`: `:x = nome` fora da tabela de ligações vira `x = nome` (antes `:x =
  @nome`, que entregava o **valor** onde o widget lia o **nome**); `"alternar:@s.id"`
  entre aspas vira `alternar(@s.id)`; `{x|padrão}` dentro de texto entre aspas vira
  `{@x ?? 'padrão'}`; `prop(default = …)` não ganha `:`.
- Sem o mapa de tipos paralelo, o avaliador não clona mais os tipos do contexto a cada
  passe.
- `check`: três falsos positivos achados no rustploy-gui — `if = @p.image_class == "x"`
  não é mais o uso da classe `=`; `if = @x != ""` não é teste nu de verdade; e o
  `::checked` de `checkbox`/`toggle` não conta como chave que "recebe texto" no risco do
  `truthy = typed` (grava `"true"`/`"false"`, o mesmo valor nas duas regras).

---

## glacier-ui 0.170.1 · glacier-cli 0.30.1 — 2026-12-03 — os presets na escrita da 0.170

O smoke da CLI 0.30.0 (`glacier new` + `glacier check`) achou os presets ainda na escrita
antiga (ação nua, `tray:open`, `ir:x`), e o `fmt --migrate` que os passou mostrou o que
ainda não sabia migrar:

- **`fmt --migrate`**: ação entre aspas com texto de argumento (`"dizer:menu Novo"` →
  `dizer("menu Novo")`); prefixo do app com dois `:` (`def:painel:resumo` →
  `def("painel:resumo")`), sem tocar num endereço com dono (`drawer::toggle:menu`); o
  `on_toggle = chave` ao lado de `::checked = @chave`, sem handler com esse nome, sai (o
  vínculo já grava).
- **`check`**: atributo `*_class` (`panel_class`, `item_class`…) conta como uso de classe.
- **`check`**: arquivo `.d.luau` sai da varredura de scripts. O `glacier.d.luau` do preset
  declara tipos para o editor, e o `check` lia cada `declare function` como assinatura de
  handler: todo handler de script embutido no `.gv` (`script """ … """`, o caso do `minimo`)
  era acusado de "não existe em nenhum script", e uma chamada cujo nome também é um global do
  motor (`toast`, `zerar`…) ganhava aridade e tipo da declaração, não do script.
- **`check`**: sem script Luau nenhum na árvore, o handler ausente vira silêncio. Num app cujo
  handler é um `impl Component` em Rust (os presets `rust` e `minimo`), o `check` não tem como
  ler a assinatura — acusar era ruído. Um app **com** scripts continua acusando, como antes.
- **`fmt --migrate` em Markdown** migra com o **mesmo** jogo de regras de um `.gv`. Ele chamava
  só o conjunto base, que não conhece a lista do `size` nem "ação é sempre chamada" — foi assim
  que o `AGENTS.md` dos presets atravessou duas entregas ensinando `on_click = salvar` e
  `size = "320 240"` logo acima do código já migrado. A prosa continua intocada: só os blocos
  ` ```gv `.
- **Presets**: todos os `.gv` na escrita da 0.170 (0 formas depreciadas no `check`); a prop de
  ação do `NavItem` declara `type = action` e recebe a ação chamada (`acao = ir_home()`); três
  classes mortas saíram do `.gss` do `catalogo`, e a `.gaveta` que o `navegacao.gv` usa entrou
  nele. O `_comum/AGENTS.md` e o README do `formulario` passaram pelo migrador (78 trocas:
  `::value`, `size = [w, h]`, `on_x = handler()`, `class = [a, b]`), e o comentário do `janelas`
  que citava `tray:open` foi à escrita nova.

Compatibilidade: nada aqui muda o que um app existente desenha — são só os dois leitores de
markup (`fmt`, `check`) conhecendo melhor a escrita nova, e os templates que `glacier new` gera.
Quem tinha um achaque do `check` vindo de um `.d.luau` deixa de vê-lo; quem dependia dele como
prova de que o handler existe estava vendo um falso positivo.

## glacier-ui 0.170.0 · glacier-cli 0.30.0 — 2026-12-03 — as frentes do `TODO.md`

Linguagem, não reforço de motor: as frentes 1 a 11 do `TODO.md`, com `glacier check`
e `glacier fmt --migrate` acompanhando, e o `rustploy-gui` migrado como prova.
**Nada muda de comportamento por padrão**: cada troca é opt-in pelo markup (ou pelo
`app(...)`), e as formas antigas continuam valendo, avisadas pelo `check`.

### Linguagem (`.gv`)

- **Os sinais (Frente 10).** `:attr = expr` é uma via, `::attr = @x` é o vínculo nos
  dois sentidos (mata o trio `form_control` + `:value` + `on_change = field:x`),
  `:class.ativa = expr` é a classe condicional, `class = [a, b]` e `size = [1280, 820]`
  são listas, `@x ?? "padrão"` substitui `{x|padrão}`. A forma antiga com string
  (`template(:for_each = "{items}")`), com nome montado (`:value = campo_@v.idx`) e o
  vínculo com nome dinâmico (`popover(:value = @k)`) continuam o que eram.
- **Ação é sempre chamada (Frente 6).** `on_click = salvar()`, `window.minimize()`,
  `field("nome")`, `tray.open()`. `salvar()` sem argumento chega ao handler (Luau ou
  `update` Rust) como `salvar`, sem argumento nenhum.
- **`state { … }` por instância (Frente 2).** Dois componentes iguais na mesma tela, ou
  um por item de `each`, têm cada um o seu estado: `@aberto` lê o da instância, o
  vínculo `::checked = @aberto` grava nele, e o `ctx.aberto` do script do componente é
  o dela — inclusive depois de um `fetch`/`confirm` no meio do handler, num
  `after`/`every` e num stream pedidos por ele. Num `each … (key = id)` a identidade é o
  item: reordenar a lista leva o estado junto. `@app.x` diz o global.
- **Contexto tipado (Frente 1).** A expressão lê o tipo que o script gravou (`if @ativo`,
  `@n > 3`, `@lista is empty` sem `== "true"` nem `json.encode`). Regra de verdade nova
  atrás de `app(truthy = typed)`.
- **Slot repassável (Frente 3).** `Interno { slot() }` dentro de um componente repassa o
  conteúdo de quem usou o de fora; `slot(name = x, slot = y)` repassa o `x` para o `y`
  (antes: página em branco, sem erro). Conteúdo etiquetado para um slot que o componente
  não declara é **avisado** (antes sumia calado). Campo de `spread` fora do `props` é
  avisado uma vez.
- **Import local (Frente 11).** `app(imports = local)`: o `as = X` vale só no arquivo que
  importou (duas telas podem ter um `Card` cada); nome do app inteiro só com
  `link(…, global = true)` no `app.gv`. Sem a marca, o registro de sempre.
- **Botão ocupado no motor (Frente 4).** `button(type = submit)` é ocupado pelo
  `on_submit`; com `busy_buttons = true` o segundo disparo é descartado no despacho;
  `busy.release()` e `app(busy_release = toast)` liberam antes do fim da corrotina;
  `__busy.<handler>` é bool. O registro da corrotina vem antes do primeiro passo (um
  toast antes da primeira suspensão libera) e um erro no handler solta o botão.
- **`each` com `key`** desenha um `keyed_column` do iced: inserir ou remover um item no
  meio não passa foco, texto digitado ou rolagem para o vizinho (Frente 5).

### Linguagem (`.gss`)

- **`:hover` num ancestral** (`.cartao:hover .titulo`): só o nó que casa o composto tem
  o ponteiro rastreado; sem regra assim, custo nenhum (Frente 5). `:focus`/`:active` num
  ancestral continuam erro, com o motivo.

### Ferramentas

- **`glacier check`**: handler inexistente (com o nome mais próximo), aridade e tipo
  contra o `--!strict` do `.luau`, inclusive a ação passada por `prop(type = action)`;
  os embutidos conferidos pela assinatura (`window.minimzie()`, `window.resize("x")`);
  dono `Dono::acao` desconhecido; sombra de `state`/prop/variável de `each` sobre chave
  global ou sobre o `each` de fora; a mesma chave gravada com dois tipos; componente
  usado sem import no arquivo.
- **`glacier check --tipos`** escreve `views/scripts/ctx.d.luau` com o tipo de cada chave
  (o arquivo que um app fechou, sem a reserva `[string]: any`, continua fechado ao
  regerar); **`--tipos-check`** só confere, e falha se estiver desatualizado (CI).
- **`glacier fmt`** reindenta (2 espaços, comentários e `"""` intactos, idempotente) e
  quebra em um atributo por linha a linha acima de 100 colunas.
- **`glacier fmt --migrate`** faz as trocas mecânicas de todas as frentes: ação chamada,
  embutidos, sinais pela tag do widget, trio de campo, `disabled = @busy_*` do botão do
  próprio handler (num app com `busy_buttons`), os `link(rel = import)` que cada arquivo
  usava de carona, `style(global = true)` no `style` que vaza.

### Corrigido

- O vínculo `:for_each = "{items}"` dos builtins tinha virado texto literal na regra nova
  do `:` — `tabbar`, `radiogroup`, `descriptionlist`, `command`, `tabs` desenhavam zero
  itens.

**Quebras:** só de API Rust — `parser::NodeType::Link` ganhou o campo `global` (um
`match` com o padrão completo precisa de `global` ou de `..`). Nenhuma de markup: a
`feat!` que liga `gss_color = css`, `truthy = typed`, o import local e tira as formas
antigas vem depois.

## glacier-ui 0.169.2 — 2026-11-25

- **Texto entre aspas interpola `@chave` dentro de uma expressão**, como em todo texto do
  `.gv` (`@@` é o `@`). Na 0.169.0/0.169.1, `if @atual == "@alvo" { … }` — que funcionava na
  0.168, porque o `if` de bloco virava `equals = "@alvo"` — passou a comparar com o texto
  `"@alvo"`, e a aba ativa de um `TabButton` sumia sem erro. O mesmo valia para o que o
  `fmt --migrate` gerava de `equals = "@x"`; agora ele escreve direto `== @x`.

## glacier-ui 0.169.1 · glacier-cli 0.29.1 — 2026-11-25

Correções achadas migrando o rustploy-gui (73 telas):

- **`textarea_end("log")` / `textarea_top("log")` não faziam nada.** Os embutidos que o motor
  despacha em Rust pelo prefixo (`textarea_end`, `textarea_top`, `clipboard`, `open`, `audio`,
  `whatsthis`) viravam, na forma de chamada, a ação JSON de um handler Luau que não existe.
  Agora voltam a `nome:arg`, como `window.resize("nw")` → `window:resize:nw`.
- **`fmt --migrate`** não reescreve mais `textarea_end:x`/`textarea_top:x` (embutidos), e
  `one_of = @chave` vira `in @chave` em vez da lista literal `["@chave"]`, que comparava com o
  texto `"@chave"`.
- Extensão Glacier View 0.33.1: o link de `textarea_end("x")` vai para a referência dos embutidos.

## glacier-cli 0.29.0 — 2026-11-25

- Os presets (`glacier new`) saem na linguagem 0.169 e pedem `glacier-ui = "0.169"`; o
  `AGENTS.md` deles foi reescrito para ela.
- Extensões embutidas: Glacier View 0.33.0 e Glacier GSS 0.4.0 (ver abaixo).
- O `.vsix` montado pela CLI volta a ter um `[Content_Types].xml` válido.

## glacier-ui 0.169.0 — 2026-11-25

A linguagem do `.gv` e do `.gss` (`docs/PLANO_LINGUAGEM_GV_GSS.md`; referência em
`docs/LINGUAGEM.md`).

### Novo

- **Expressões no `.gv`**: `&&`, `||`, `!`, `== != < <= > >=`, `in`, `is (not) empty`,
  ternário, listas literais e as funções `t num date len lower upper trim json` — na
  condição de um `if`, em qualquer atributo (`disabled = @ocupado || !@valido`) e dentro de
  `{…}` num texto.
- **Classe condicional** `class:nome = expr` e **atributo com expressão**
  (`src = @max ? "a.svg" : "b.svg"`).
- **Ação com argumentos** `on_click = salvar(@id, true)`: chegam separados e tipados ao
  handler Luau. `window.resize("nw")` para os embutidos.
- **i18n curto** `text(t("chave"))`.
- **Props tipados** `prop(name = x, type = bool | number | string | list | object | action | component)`.
- **Laço curto** `Componente(each = @lista as v)`; `key =` no `each` (identidade do item no arrasto).
- **Botão ocupado automático** `app(busy_buttons = true)` (chave `__busy.<handler>`); `busy =` por nó.
- **`.gss`**: aninhamento com `&`, `:not()`, `:is()`, `font_weight`, `font_style`,
  `line_height`, `box_shadow`, `@theme`, `display: none`, modo estrito
  (`app(gss_strict = true)`), semântica de cor do CSS (`app(gss_color = css)`).
- **`app(mono_font = "…")`**: o que `font: mono` resolve.
- **Ferramentas**: `glacier check [--strict]`, `glacier fmt --migrate | --migrate-color | --check`
  (o `--migrate` também reescreve os blocos ` ```gv ` de `.md` — a prosa fica),
  `glacier test --layout [LxA] [--strict]` (layout sem janela, `src/medida.rs`).
- Um fundo opaco igual ao do ancestral (sem borda, raio nem sombra) não é pintado de novo.

### Corrigido

- **`bold: true` mantém a família da regra** (e a padrão do app): antes caía na sans do sistema.
- **`if =` na raiz única de um componente** era ignorado (o componente aparecia sempre).
- **A armadilha do `Fill`**: `column`/`row`/`container` sem `width` não forçam mais `Shrink`
  sobre filhos `fill` — o bloco enche em vez de sumir.
- A sugestão de propriedade desconhecida no `.gss` saía com hífen (`border-radius`), grafia
  que o parser rejeita.

### Quebras (comportamento)

- **Verdade**: `if @x`, `hidden = @x` e `disabled = @x` tratam **todo texto não vazio** como
  verdadeiro (antes só `true`/`1`/`yes`/`on`). Falsos: vazio, `false`, `0`, `no`/`não`, `off`,
  `null`, `[]`, `{}`. Quem escrevia `if @mensagem != ""` continua certo.
- **`else` como atributo** precisa vir logo depois do irmão com `if =`/`else_if =`: antes um
  nó no meio mudava o sentido em silêncio; agora é erro de parse.
- **Contêiner sem `width` com filho `fill` passa a encher** (ver Corrigido). Uma tela que
  dependia do colapso muda de layout.
- `{…}` dentro de um texto agora é expressão: um `@x` dentro das chaves é do `{…}`, não vira
  `{x}` aninhado.

### Depreciado (avisa no `stderr`; `glacier fmt --migrate` reescreve)

`equals`/`not_equals`/`one_of`/`contains`/`empty`/`not_empty` ao lado de `if =` (o `matches` fica: não tem equivalente),
`template(if/else/:for_each)`, `:for_each = x, var = v` num nó, `hidden:` no `.gss`.
Sem aviso, mas também reescritos pelo `--migrate`: `"{t('…')}"` sozinho e `on_x = handler:arg`.

### Documentação, exemplos e editores

- Exemplos executáveis, um por assunto: `linguagem_expressoes`, `linguagem_props`,
  `linguagem_ocupado` e `linguagem_gss`.
- `README.md` (Controle de fluxo reescrito, expressões, laço, formas antigas, props com
  tipo, botão ocupado, GSS da 0.169), `docs/I18N.md` (forma curta `t()`), o `AGENTS.md` dos
  presets e as telas dos presets na forma nova (`glacier check` sem achados).
- **Extensão Glacier View 0.33.0**: a leitura do `.gv` (`gv-shadow.js`) entende expressões,
  `class:nome`, `if … {` com expressão e texto posicional que é expressão — antes cortava a
  tag no primeiro espaço e desmontava a árvore, levando links e diagnósticos junto. O link
  de uma ação com argumentos (`remover(@id)`) vai para a função; `class:x` no uso de um
  componente não é acusado de prop. Referência embutida com a seção "A linguagem (0.169)".
- **Extensão Glacier GSS 0.4.0**: `:first-child`/`:last-child`/`:only-child`/`:nth-child`
  não são mais marcados como desconhecidos; README com aninhamento, `@theme` e modo estrito.
- CLI: o `vsix` voltou a gerar `[Content_Types].xml` em XML (as tags tinham sido convertidas
  para a sintaxe do `.gv` por engano no `f7049ea`), e os testes do `serve` voltaram a ter o
  HTML que esperam.

## glacier-ui 0.168.3 — 2026-11-23

Correção, sem mudança de API:

- **O texto de `textinput`/`textarea` não vaza mais de um `scrollable`.** O valor e o placeholder são desenhados numa camada própria (`with_layer`) recortada só pela caixa do campo, e essa camada não herdava o recorte do `scrollable` em volta: um campo rolado para fora pintava o texto por cima do que estivesse acima dele, como um cabeçalho fixo. A camada agora recorta pela interseção da caixa com a área visível. Visto no roadmapia, num campo numérico rolado para baixo do título da tela.

## glacier-ui 0.168.2 — 2026-11-20

Desempenho do `grid` (e, com ele, do `tableview`), sem mudança de API:

- **O primeiro passo do layout não mede mais células de coluna fixa.** Ele só existe para achar a largura natural das colunas `auto` e o piso das `fill`; numa coluna de largura fixa o resultado era descartado. E custava em dobro: o limite frouxo desse passo e o da coluna no segundo alternavam a cada layout, e um `text` com limite novo refaz o parágrafo. Numa tabela de 40 linhas com todas as colunas fixas ou `fill` (a de Deployments do rustploy-gui), o quadro caiu de ~15 ms para ~5 ms.

## glacier-ui 0.168.1 — 2026-11-20

Memória, a partir de um estudo no rustploy-gui (sem mudança de API):

- **Contexto JSON sem cópia por turno.** As chaves JSON do `ctx` ficam num espelho por chave, e o texto só é copiado quando **muda**. Antes, cada execução de handler clonava o texto de toda chave JSON no começo (para as pendentes) e de novo no fim (para o cache) — com listas grandes no contexto e um evento a cada poucos segundos, era o grosso do lixo do heap. A tabela decodificada segue reaproveitada enquanto o texto é o mesmo.
- **`GLACIER_PERF=1` mostra a memória:** uma linha `memória:` com o RSS do processo e o heap de cada VM Luau viva (as maiores primeiro). Diz se uma tela pesada é Luau ou não.
- **Imagens e SVG embutidos sem cópia:** o handle aponta para os bytes do binário em vez de copiar cada imagem para o heap.
- `inputgroup`: a documentação diz que `prefix`/`suffix` são rótulo, não valor (não entram na chave).
- Extensão Glacier View 0.32.1 (referência em dia com 0.161–0.167); CLI 0.28.20.

## glacier-ui 0.168.0 — 2026-11-18

- **Arquivos binários no Luau.** `write_file`, `append_file` e `save_download` gravam a string Luau como **bytes** (`mlua::String`): antes recebiam `String` do Rust, e qualquer byte fora de UTF-8 (um NUL seguido de `\255`, um formato binário) fazia a chamada falhar. Texto continua igual: UTF-8 é um caso particular de bytes.
- **`base64.encode(bytes)` / `base64.decode(texto)`** novos: um arquivo binário que chega dentro de uma resposta JSON vem em base64, e o Luau não tinha como voltar aos bytes para gravá-lo. `decode` ignora espaços e quebras de linha e devolve `bytes` ou `nil, mensagem`.
- **`read_file(caminho)`** novo: lê o arquivo inteiro em bytes crus, **sem suspender**, e devolve `conteúdo` ou `nil, mensagem`. Era preciso o `fetch("file://…")`, que suspende a corrotina e entrega texto UTF-8 (ou base64, que o Luau não decodifica sozinho).

## glacier-ui 0.167.0 — 2026-11-17

- **Diálogos (`confirm`, `dialog`, `alert` do Luau):** o cartão alarga, até 600 px, para os botões caberem numa linha. A 380 px fixos, "Cancelar" + "Subir para o projeto" numa fonte monoespaçada passavam da largura por 3 px e os botões se empilhavam. A largura do rótulo é estimada por caractere no pior caso (monoespaçada de 16 px); a quebra de linha continua como último recurso.
- Exemplo `gpui_kit_luau`: botão **Confirmar…** com rótulos longos, e o **Parar** com ação (sem `on_click` ele aparecia apagado).

## glacier-ui 0.166.0 — 2026-11-17

O split button do rustploy saía azul do tema e mais baixo que o Stop ao lado:

- **`dropdownbutton(button_class = …)`** / **`menu` com `color`**: com `color`/`gradient` na classe (ou `color` no atributo), o gatilho do `menu` se pinta como um `button` do app — fundo e gradiente, `text_color`, `:hover`/`:active`/`:disabled`, `padding`, `size`, `bold` e `border_radius` da classe. Sem `color`, o botão do tema de sempre. `button_class = "btn btn--primary"` deixa o split button igual aos botões vizinhos.
- **Split button**: as duas metades agora se tocam, com um traço de 1 px em preto translúcido entre elas. A fresta de 1 px de antes mostrava o fundo da janela e sumia em botões com gradiente. O traço tem a altura das metades por aritmética (`size × 1.3 + padding`), não `fill` — numa linha que encolhe, o `fill` esticava o botão até a janela.
- A pintura do `button` com cor (`PinturaBotao`) virou uma peça só, usada pelo `button` e pelo gatilho do `menu`.

## glacier-ui 0.165.0 — 2026-11-17

O que a migração do rustploy para os widgets da fase gpui-kit pediu:

- **`textinput(readonly = true)`**: seleciona e copia, mas não edita — o valor mostrado para ser copiado (URL, comando, token), com a cara de campo. Mesmo tratamento do `textarea(readonly)`: o motor descarta as edições. O par natural é `inputgroup(action = Copiar, on_action = …)`.
- **`disabled = @chave` no `menu` e no `menuitem`**: o `disabled` próprio deles era lido no parse (literal); agora o `disabled` genérico, já interpolado, também desliga. É o que deixa um item de menu acompanhar o `busy_*` de uma ação em curso.
- **`dropdownbutton`** repassa `disabled` (o botão inteiro) e `tooltip`/`tooltip_delay` ao `menu`.
- Extensão Glacier View 0.31.0.

## glacier-ui 0.164.0 — 2026-11-17

- **`otpinput`** — o código de uso único em caixinhas (o `OtpInput` do gpui-kit), primitiva nova em `src/otp.rs`: **um** widget com **um** valor, N caixas desenhadas. Digitar acrescenta, Backspace apaga o último, **Ctrl+V cola** o código inteiro (separadores somem), Esc ou clicar fora tira o foco, e ele entra na ordem de Tab. `value`, `length` (6), `mode` (`digits` · `alnum`, maiúscula), `secure`, `size`, `spacing`, `on_change` (vazio = grava sozinho) e `on_complete` (o código inteiro, depois de gravar).
- **`tooltip_delay`** — atributo universal ao lado do `tooltip=`: o atraso até o balão aparecer, em `"600ms"`, `"1.5s"` ou número puro em ms; interpola. Sem ele, imediato como antes. `glacier_ui::widget::parse_duracao` é a leitura.
- **`dropdownbutton`, de novo:** o split button agora é **um** `menu` com `on_click` (novo no `menu` avulso), que desenha as duas metades no mesmo render — mesma altura, cantos arredondados só por fora, fresta de 1 px. A 0.163 compunha um `button` com um `menu` ao lado: duas alturas e quatro cantos redondos, que não liam como um grupo. Sai a prop `button_class`.
- **`border_radius` por canto**: `"0 6 6 0"` (superior-esquerdo, superior-direito, inferior-direito, inferior-esquerdo) ou `"6 0"`, no atributo e no `.gss` — a gramática do CSS. Vale no `button`, na moldura de qualquer caixa e nos campos de texto. E um `button` **sem** `color` passa a respeitar o `border_radius` (antes só o caminho com cor o aplicava), com as cores do tema.
- **`inputgroup(action = …, on_action = …)`**: o botão colado no fim do grupo — altura do campo, cantos retos do lado dele, redondos por fora. Um `button` no slot `suffix` ficava solto lá dentro, com folga e quatro cantos redondos.
- **Exemplo `gpui_kit_luau` abria vazio** desde a 0.161: os `shortcut` soltos na raiz, ao lado da `column(class = tela)`, faziam o motor empilhar três raízes numa coluna `shrink`, e a `.tela` (`fill`) colapsava. Eles foram para dentro da coluna.
- `PLANO_WIDGETS.md` §7.7: HoverCard **fora por decisão** (o `tooltip=` basta); OtpInput ✅. Exemplo `gpui_kit_luau` ganha o código de verificação. Extensão Glacier View 0.30.0.

## glacier-ui 0.163.0 — 2026-11-17

- **`dropdownbutton`** — o botão com menu (o `DropdownButton` do gpui-kit). Com `on_click`, *split button*: a ação principal e um "▾" colado com as alternativas; sem, o botão inteiro abre o menu. Opções por markup (`menuitem`, `menuseparator`, submenu) e/ou por chave JSON (`items`, o formato do `menu`), somadas; ações da tela. `variant = primary | flat`, `caret`, `button_class`.
- **`inputgroup`** — o campo com acessórios numa moldura só: `prefix`/`suffix` em texto, ou os slots nomeados de mesmo nome para ícone/botão. A moldura é do grupo; uma regra da lib (`inputgroup textinput`, idem `maskedinput`/`comboedit`) tira a borda e o fundo do campo de dentro.
- **`menu(variant = primary | secondary)`**: o gatilho de um `menu` avulso com o estilo de botão do tema, em vez do chapado da `menubar`. É o que deixa as duas metades do `dropdownbutton` casarem.
- Exemplo `gpui_kit_luau` ganha os dois (e um `field` em volta do `inputgroup`). Extensão Glacier View 0.29.0. `PLANO_WIDGETS.md` §7.6.

## glacier-ui 0.162.0 — 2026-11-16

- **`field`** — a casca de um campo de formulário (o `Field` do gpui-kit): `label`, `required` (desenha o `*`; a regra continua no controle), `description` (ajuda), `error` (a mensagem do campo, `@erro_<campo>`, aparece **no lugar** da ajuda), `label_position = top | left` com `label_width` (140), `spacing` e `slot(name = aside)` à direita do rótulo. O controle vai dentro. Substitui o `column > text(rótulo) > controle > text(erro, if …)` que cada tela repetia — e errava: o rustploy lia `{error_…}` com o `error_prefix` padrão `erro_` e testava a string com `not_empty`, então nenhuma mensagem de campo aparecia. Classes da lib: `.field-label`, `.field-required`, `.field-description`, `.field-error`.
- `PLANO_WIDGETS.md` §7: `field` ✅; colunas/`span`/rodapé do `form` ficam registrados como item de motor. Extensão Glacier View 0.28.0 conhece a tag.

## glacier-ui 0.161.0 — 2026-11-16

Fase especial **gpui-kit** (`docs/arquivados/PLANO_WIDGETS.md` §7): a comparação com o catálogo do [gpui-kit](https://gpui-kit.com) e os quatro primeiros widgets que faltavam. Todos builtins, sem estado, sem registro.

- **`alert`** — o aviso que **fica** na tela (o `toast()` passa, o `dialog` interrompe): `title` (o texto sem nome, `alert("Salvo")`), `description`, `variant` (`info`/`success`/`warning`/`error`, as do `toast()`), `icon` (`none` tira), `on_close` (ação da tela no "×"; sem ela não há "×") e `slot` sob a descrição.
- **`kbd`** — a tecla desenhada: `kbd("Ctrl+K")`, `size`, `text_class`. Dentro de um `prose`, `kbd` continua sendo código inline.
- **`descriptionlist`** — pares rótulo → valor de uma chave `[{label, value}]`, coluna de rótulos de largura fixa (`label_width`, 140), `layout = vertical`; valor ausente ou vazio vira `—`.
- **`command`** — a paleta de comandos: `command(:items = comandos, :value = busca, filter = @busca, on_select = executar)`. O widget grava a busca sozinho, filtra por palavras sem caixa em `label`/`hint`/`keywords`, desenha `shortcut` num `kbd` e entrega o `id` escolhido à tela. Sem setas/Enter (limite documentado).
- **Condição `matches=`** em qualquer `if`/`else_if`/`template(if)`: casa quando cada palavra do valor aparece, sem diferenciar maiúsculas, na condição; vazio casa sempre. Filtra uma lista enquanto se digita sem script: `text("{s.nome}", if = @s.nome, matches = @busca)`.
- Texto sem nome no `.gv` para `kbd` (vira `keys`) e `alert` (vira `title`).
- Exemplo `gpui_kit_luau` (paleta com Ctrl+K, aviso dirigido pelo script, ficha do serviço). Extensão Glacier View 0.27.0: as quatro tags, `matches` e as seções na referência.

## glacier-ui 0.160.0 — 2026-11-12

- **`save_download(nome, conteúdo)`: grava na pasta Downloads do sistema, sem diálogo.** Devolve `true, caminho` ou `false, mensagem` (ex.: sem pasta Downloads — caia no `save_file`). **Nunca sobrescreve:** se `nome` já existe, grava `nome-1.ext`, `nome-2.ext`…; no Unix o arquivo nasce `0600` (costuma ser uma credencial) e um nome com `../` vira só o último componente. A pasta vem da crate `dirs` (XDG no Linux, `~/Downloads` no macOS, Known Folder no Windows); em wasm/Android responde `false, "indisponível nesta plataforma"`. Declarado no `glacier.d.luau` do template e no `AGENTS.md`.
- **Corrige (Windows): a janela principal reabria inacessível.** Fechar o app **minimizado** gravava em `window-geometry.json` a posição `(-32000, -32000)` e um tamanho ~0 que o Windows reporta para janela recolhida; o boot seguinte abria a janela fora de qualquer monitor (aparecia na miniatura da barra de tarefas, mas nunca dava para acessá-la). Agora uma geometria assim **não é lembrada nem gravada** (tamanho < 100 px ou posição a ≥ 10 000 px da origem), e um arquivo já gravado por versão antiga tem a posição ignorada ao carregar (ou é descartado por inteiro se o tamanho também for inválido) — não precisa apagar o arquivo à mão. Vale também para a reabertura pela bandeja.

## glacier-ui 0.159.0 — 2026-11-12

- **`open_dialog(nome, dados?)`: o segundo argumento são os dados do diálogo.** Em vez de escrever `ctx["__dialog.plano"] = …` antes de abrir, passa-se `open_dialog("deploy_plan", { plano = plano })`: cada par vira a chave `__dialog.<nome>`, que o corpo, o `title`, o `message` e os rótulos leem como `{__dialog.plano}`. Os valores seguem a regra de `ctx.x = …` (texto, número, booleano, tabela → JSON), e as chaves são apagadas quando o diálogo fecha, depois do handler retomado. Sem o argumento, nada muda; um segundo argumento que não é tabela lança. Quem escreve as chaves à mão (o caminho de `on_click = "dialog:nome"`) continua podendo.

## glacier-ui 0.158.0 — 2026-11-12

- **`tela:answer(valor)` no harness de testes.** Responde o diálogo em que o handler suspendeu (`confirm{}`, `prompt{}`, `open_dialog`) e o retoma: uma string (o `value` de um `choice`, ou o texto de um `prompt`), `nil` (desistiu / fechou) ou `true`/`false` (um `confirm{}`). Sem diálogo pendente, ou com um valor de outro tipo, lança. Se o handler retomado abre outro diálogo, ele fica pendente para o próximo `answer`. Com isso o teste cobre o fluxo inteiro de um handler que decide pelo retorno de `open_dialog`, e não só até o diálogo abrir.

## glacier-ui 0.157.0 — 2026-11-12

- **`tela:eval(código)` no harness de testes (`glacier test`).** Roda um trecho Luau **dentro da VM do componente** carregado por `component()`: mesmo `ctx`, mesmos globais e o mesmo cache de `require` dos handlers. Antes, o teste e o componente tinham VMs separadas e um `require("state")` do teste devolvia outra tabela — então não havia como injetar um cliente de rede falso (`State.api`) e testar o caminho com conexão de um handler. Para ler algo de volta, grave no `ctx` e use `tela:get`.

## glacier-ui 0.156.0 — 2026-11-12

- **`open_dialog("nome")` agora suspende e devolve um valor.** Na 0.155.0 ele só abria o diálogo e a resposta chegava como a ação de um botão; agora o handler **espera** o clique e continua com o resultado: `string?`, o `value` do botão `choice` clicado, ou `nil` (um `button`, o fundo, ou um nome inexistente). Um tipo só, como o `prompt{}`.
- **`choice("Aceitar", value = aceitar)` no `actions` do `dialog`.** O botão que **devolve** um valor a quem abriu o diálogo; `button` continua sendo o que dispara uma ação (`on_click`) ou só fecha. Cada botão é um dos dois: `choice` com `on_click`, `choice` sem `value` e `button` com `value` são erros de carga, com linha e coluna. `choice` aceita `role` como o `button`.
- O handler retomado por `open_dialog` ainda lê o rascunho `__dialog.*`: o motor só o apaga depois que ele termina (a menos que ele abra outro diálogo).
- **Quebra:** `open_dialog` deixou de ser fire-and-forget (0.155.0). Quem o chamava para abrir e tratar o clique como ação passa a usar `choice` + o valor de retorno, ou `dialog:nome` num `on_click`.
- Documentação: README ganhou a seção **Diálogos (modais)** (os dois fluxos, `button` × `choice`, rascunho, armadilhas) e a de formulários explica como o envio funciona (`type = submit`, e por que não repetir o handler num `on_click`); o `AGENTS.md` dos templates e `docs/DIALOGS.md` acompanham.

## glacier-ui 0.155.0 — 2026-11-12

- **`dialog` com `actions { button(…) }`**: os botões do rodapé agora são filhos do `dialog`, com a forma curta `button("Salvar", on_click = salvar, role = accept)`. Sem `on_click` só fecha; com ação o papel default é `accept`; `role` aceita `accept`, `neutral`, `destructive`. Rótulos, `title` e `message` aceitam `{chave}` e `{t('…')}`, resolvidos na abertura. A lista compacta `buttons = "…"` continua valendo (havendo `actions`, ela é ignorada). Os exemplos e o catálogo da CLI foram migrados.
- **Os botões do diálogo quebram linha** quando não cabem no cartão, alinhados à direita (antes o último botão vazava da moldura com rótulos longos ou traduzidos).
- **`open_dialog("nome")` no Luau**: abre um `dialog` declarado, de dentro de um handler, sem suspender; a resposta é a **ação** do botão clicado. Semeie `__dialog.*` antes de chamar. Nome inexistente é ignorado. Novo `Context::open_dialog` e `DialogAction::OpenNamed` no lado Rust.
- **`confirm{}` volta a devolver só booleano.** A 0.154.0 acrescentou `confirm{ extra_label }`, que devolvia `true`/`false`/`"extra"` (dois tipos); foi retirada. Quem precisa de mais de duas respostas usa um `dialog` com `actions` e `open_dialog`. Quem chegou a usar `extra_label` na 0.154.0 deve migrar (a opção agora é ignorada).

## glacier-ui 0.153.0 — 2026-11-12

- **`button("Salvar", on_click = salvar)`**: o `button` aceita, como o `text`, o primeiro argumento sem nome, que vale como o atributo `text` (o rótulo). `button(text = "Salvar")` continua funcionando. Os exemplos e os templates da CLI (`.gv`) foram migrados para a forma curta.

## glacier-ui 0.152.1 — 2026-11-07

- **Correção: os diálogos que carregam corpo não montavam desde a 0.149.0.** `pedir_texto` (`__InputDialog`), `escolher_cor`, o seletor de fonte e o diálogo de progresso falhavam com "componente não registrado": os builtins passaram a ser registrados só em minúsculas, mas o motor ainda montava o corpo pelo nome antigo. Os corpos internos agora se chamam `__inputdialog`, `__colordialog`, `__fontdialog` e `__progressdialog`, e `builtin_aliases` registra também os builtins que já nascem em minúsculas. Quem referenciava esses nomes à mão (ação `__InputDialog::editar`, `render("__InputDialog")`) troca pela grafia em minúsculas.
- Testes: 48 testes (18 da lib e 30 de integração) estavam desatualizados em relação à 0.149.0 (XML com tags em `CamelCase`, apelidos em português, `tristate`, `sim`) e foram atualizados; a suíte completa (`--features suite-completa`) passa.

## glacier-ui 0.152.0 — 2026-11-07

- **`textinput(autofocus = true)`**: o campo de uma linha pega o foco assim que aparece, uma vez por instância do widget, com o texto selecionado. É o que faz a **edição no lugar** funcionar: um campo que nasce de um clique (✏️ numa linha de lista) já nasce pronto para digitar, sem um segundo clique. Não vale para `secure`.

## glacier-ui 0.151.0 — 2026-11-07

- **`textinput` de uma linha rola na horizontal.** O `text_editor` do iced nunca rolou o campo: o texto digitado ou colado além da largura ficava escondido e o cursor saía de vista. Agora a janela acompanha o cursor (digitar, colar, setas, Home/End, seleção por Shift e arrasto), e cliques e IME levam a rolagem em conta. O deslocamento é inteiro: um valor fracionário mutilava os glifos no renderer.
- **Toast animado.** O cartão sobe ao aparecer, uma barra lateral na cor do tipo esvazia até o fim do tempo de exibição, e depois o cartão desliza para a direita e sai (`toasts::ENTER`/`EXIT`). O motor mantém o toast por `duration` + `EXIT`. A animação usa o relógio do próprio widget, sem depender do período de `toast_subscription`.
- `toasts::overlay` recebe agora `(id, spec, decorrido)` em vez de `(id, spec)` (API interna do motor; não afeta quem só usa `show_toast`).

## glacier-ui 0.150.1 — 2026-11-06

- Correção da 0.150.0: o `size`/`bold` vindos de uma classe `.gss` só chegavam ao `Button`; agora chegam também ao `textinput`, que é onde a 0.150.0 os lê.

## glacier-ui 0.150.0 — 2026-11-06

- `textinput` de uma linha passa a honrar `size` e `bold` da classe (antes só `font`): dá para fazer um "título editável", um input sem borda com a cara de um `text`.

---

## glacier-cli 0.28.0 — 2026-11-01

Motor dos projetos gerados: **glacier-ui 0.149.0**. Templates, exemplos e `AGENTS.md` só com o vocabulário `snake_case` em inglês; o texto longo de um `text` vai como primeiro argumento (`text("""…""", class = x)`).

## glacier-ui 0.149.0 — 2026-11-01

Só `snake_case`, só em inglês, só `.gv`.

### Quebras

- **Os builtins viraram `.gv`**: `Template::Inline` agora recebe `.gv` (antes, XML). Todos os
  builtins da lib foram reescritos.
- **Só a grafia em minúsculas.** Tags e atributos aceitam apenas `snake_case`: saíram os
  apelidos em `CamelCase`, `camelCase` e `kebab-case` (`Column`, `onClick`, `for-each`,
  `else-if`, `min-size`…) e todos os apelidos em português (`Botao`, `senao`, `texto`,
  `aoClicar`, `editor_hora`, `area_texto`, `enviar`/`limpar` em `type`…). Atributos que só
  existiam em kebab/camel ganharam a forma `snake_case`: `for_each`, `read_only`,
  `tri_state`, `whats_this`.
- **Builtins respondem só em minúsculas** (`card`, `spinbox`, `groupbox`); o nome
  `CamelCase` fica livre para componentes do app.
- Propriedades de `.gss` só em `snake_case` (`border_radius`, `text_color`, `max_width`…).
- As tags avulsas `if`/`else`/`elseif` (com `cond`) saíram: use `if @x { }`/`else`, ou
  `template(if = …)`/`template(else)`/`template(else_if = …)`.
- A extensão de VS Code espelha o vocabulário novo.

---

## glacier-cli 0.27.0 — 2026-11-01

Motor dos projetos gerados: **glacier-ui 0.148.0**. Os templates e o `AGENTS.md` usam só a sintaxe `.gv`.

## glacier-ui 0.148.0 — 2026-11-01

O `.gv` passa a ser a **única** sintaxe de markup.

### Quebras

- **A sintaxe de atributos (XML) deixou de existir como forma de escrever uma tela.** Um
  `.gv` agora é sempre o markup de blocos (`tag(atributo = valor) { filhos }`), que antes
  se chamava `.gvb`: renomeie os `.gvb` para `.gv` (o conteúdo não muda) e reescreva em
  blocos os templates que ainda estejam em XML. O XML sobrevive só como formato **interno**
  — o que o dessugarador entrega ao parser — e qualquer arquivo com outra extensão (`.xml`)
  continua sendo lido como esse XML, sem dessugarar.
- `glacier_ui::gvb` virou `glacier_ui::gv` (`gv::desugar`, `gv::eh_gv`, `gv::EXTENSAO`);
  `UiNode::parse_gvb_in` virou `parse_gv_in`; o módulo `glacier_ui::gva` foi removido.
- `<prose syntax="…">` aceita `gv`, `html` e `markdown`; sem `syntax`, vale `gv`.
- O runner sem `.main_template` procura `views/app.gv` e `app.gv`.
- Exemplos: `examples/gva` e `examples/gvb` viraram `examples/<nome>/` (o subdiretório de sintaxe e `examples/comum` deixaram de existir; os arquivos compartilhados foram para a pasta de quem os usa, e `rascunhos/` foi removido); os alvos do `cargo run
  --example` perderam o prefixo (`gvb_contador` → `contador`; `gv_check` e `gv_run` ficam).
  O `gvb_convert` foi removido.
- Extensão de VS Code (0.24.0): uma linguagem só (`glacier-view`, `.gv`); a completação e o
  fechamento automático de tag, que eram do XML, saíram.

---

## glacier-cli 0.26.2 — 2026-10-31

Motor dos projetos gerados: **glacier-ui 0.147.0**. O `glacier.d.luau` do template ganha `i18n.tr`.

## glacier-ui 0.147.0 — 2026-10-31

Pedido da aplicação do i18n no `rustploy` (app multi-janela).

### Adicionado

- **O idioma vale para todas as janelas.** `i18n.set_locale(l)` agora também guarda a locale
  **ativa do processo** (`glacier_ui::i18n::{set_active, active}`) e a difunde a todas as janelas
  (`EngineMessage::LocaleChanged`, tratada no daemon como um `TickAll`): cada janela é um motor
  isolado com o próprio `__locale`, e antes só a que chamava `set_locale` trocava. Uma janela
  **nova** nasce na locale ativa, não na do sistema.

- `i18n.tr("texto")` (Luau) e `i18n::translate_source`: traduz pelo **texto de origem** (estilo
  gettext) — o texto do código é a chave do catálogo, e sem entrada devolve o próprio texto, sem
  aviso. Para toasts, confirmações e mensagens montadas em código.
- O `title` de um `screen(...)` aceita `{chave}` e `{t('…')}`: é resolvido contra o contexto da
  janela a cada leitura, então trocar o idioma troca o título da janela.

### Corrigido

- `{t(chave_sem_aspas, n=…)}`: os argumentos eram ignorados quando a chave de tradução vinha de
  uma chave de contexto (`t(estado, n=contagem)`); agora valem como no `t("chave", n=…)`.

## glacier-cli 0.26.1 — 2026-10-31

Motor dos projetos gerados: **glacier-ui 0.146.1**. Sem mudança no template.

## glacier-ui 0.146.1 — 2026-10-31

Só exemplos e docs; o motor não mudou.

### Alterado

- O painel de referência da Fase 0 (`examples/gvb/painel`) troca **pt-BR ↔ en** ao vivo (catálogos em
  `locales/`, botões Português/English) e o `web/index.html` ganhou os mesmos botões e traduções.
  Os números de `docs/MEDICOES.md` são anteriores a isso e **não foram refeitos**.
- O `main.rs` do painel sobe sozinho o servidor local do `dados.json` (thread que morre com o
  processo; porta 8098 ocupada = usa o que está lá). Não precisa mais de `python3 -m http.server`.

## glacier-cli 0.26.0 — 2026-10-31

Motor dos projetos gerados: **glacier-ui 0.146.0**. O `AGENTS.md` do template ganha o `<audio>`, o
i18n (`{t("…")}`, `i18n.*`), a acessibilidade e o áudio na camada Luau; o `glacier.d.luau` e o
`.luaurc` ganham os globais `i18n` e `audio`. A extensão do VS Code embutida vai a 0.23.3
(documentação das tags de texto do `<prose>` e do `<audio>`).

## glacier-ui 0.146.0 — 2026-10-31

Fases 2, 6 (só áudio) e 7 do `docs/PLANO_SUBSTITUIBILIDADE.md`.

### Adicionado

- **i18n** (`docs/I18N.md`): `{t("chave", n=…)}`, `{num(v, casas)}` e `{date(v)}` no markup, catálogo JSON
  por locale com plural, locale ativa na chave `__locale` (troca ao vivo; a do sistema por padrão),
  `GlacierDaemon::{locales_dir, locale_json, default_locale}` e o global Luau `i18n`.
  Exemplos `gvb_i18n` e `gvb_i18n_luau`.
- **`<audio>`** (`docs/AUDIO.md`), feature `audio` (`rodio`): MP3/WAV/OGG/FLAC local, player com
  barra de posição e *seek*, `on_ended`/`on_error`, ações `audio:*:NOME` e o global Luau `audio`.
  Exemplo `gvb_audio`. **`<video>` não foi feito.**
- **Acessibilidade** (`docs/ACESSIBILIDADE.md`): atributos `role`, `aria_label` e `aria_hidden`;
  feature `a11y` (só Linux) publica a árvore da tela no AT-SPI pelo `accesskit_unix`; o `<button>`
  entra na ordem de Tab com anel de foco e Enter/Espaço; o `.gss` avisa contraste abaixo do WCAG AA.

### Alterado

- `<button>`: agora é focável por Tab e acionável por Enter/Espaço (antes o teclado o ignorava).
  Quem não quiser o anel de foco não tem como desligar ainda.

## glacier-cli 0.25.0 — 2026-10-31

Motor dos projetos gerados: **glacier-ui 0.145.0**. O `glacier.d.luau` e o `AGENTS.md` do
template ganham `body_file`, `max_redirects` e `max_bytes`.

## glacier-ui 0.145.0 — 2026-10-31

Pedidos do `rustploy-gui` (upload de zip, atualizador do app) que o `fetch` não atendia.

### Adicionado

- `fetch(url, { body_file = caminho })` / `Request::body_file`: o corpo é o conteúdo **cru** de um
  arquivo, lido pelo motor ao enviar — sem base64 (que inflava 33%) e sem passar pelo Lua.
  Funciona com `on_progress`, no `http()` e no QUERY.
- `max_redirects` (Luau `fetch`/`download_file`, Rust `Request::max_redirects`): segue
  redirecionamentos. Padrão `0` = como antes. Nunca desce de https para http; outro host esquece
  `Authorization` e `Cookie`.
- `max_bytes` (`Request::max_bytes`): teto para o corpo da resposta, checado pelo
  `Content-Length` e durante a leitura.
- O exemplo `rede_progresso` ganhou "Enviar arquivo de 50 MB" (`body_file` com barra).
- Verificado numa janela real: o `rustploy-gui` enviando um zip de 32 MB (barra 37% → 75% → 100%, bytes
  idênticos no servidor, cancelamento no meio) e baixando uma release do GitHub por redirecionamento.

## glacier-cli 0.24.2 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.144.2**. Sem mudanças na CLI.

## glacier-ui 0.144.2 — 2026-10-30

Rodada da suíte completa (`make test-completo`: 761 testes + doctests).

### Corrigido

- O exemplo `gvb_botoes_gradiente` pintava a janela inteira com um `background` num `.tela`
  `fill/fill` (o teste `nenhum_exemplo_pinta_a_janela_inteira` falhava); o fundo claro agora
  vem de um tema (`theme.json`), com a mesma aparência.

## glacier-cli 0.24.1 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.144.1**. O `AGENTS.md` menciona o `rede_progresso`.

## glacier-ui 0.144.1 — 2026-10-30

### Adicionado

- Exemplos `rede_progresso` (Luau) e `rede_progresso_rust` (`Request::on_progress` + `subscription`).
- Os exemplos de rede ligam e desligam o `tools/servidor_rede.py` sozinhos
  (`examples/comum/servidor_teste.rs`; o servidor ganhou `--sair-com-o-pai`).

### Alterado

- `docs/REDE.md` cobre `Client`, `QUERY`, retries, `on_progress` e os exemplos.

## glacier-cli 0.24.0 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.144**. O `AGENTS.md` e o `glacier.d.luau` dos
projetos gerados documentam `on_progress`, `:query`/`:options`, cookies, multipart e abort.

## glacier-ui 0.144.0 — 2026-10-30

Mudança de comportamento (minor): o `retries` do `http()` (Luau e `net::Client`) só refaz
métodos idempotentes (`GET`, `HEAD`, `OPTIONS`, `PUT`, `DELETE`, `QUERY`). Antes, um `POST`
também era repetido em 5xx/429/falha de rede; para manter, use `retry_on`.
Em tabelas de cliente Luau, o campo interno `query` virou `params`.

### Adicionado

- **`.gss`:** `opacity`, `calc()` (`+ - * /`, parênteses, `px`), `var()` em campos numéricos
  (`spacing: var(--gap)`), `transition: background 150ms` em `<button>`, e os seletores
  `:first-child`, `:last-child`, `:only-child` e `:nth-child(an+b)` (inclusive dentro de
  `<foreach>`). Ver `docs/GSS_MODERNO.md`.
- **Rede do `fetch`:** cookies por host (jar em memória; `cookies = false`, `clear_cookies()`),
  `multipart/form-data` (`multipart = { fields, files }`) e cancelamento
  (`abort_controller()` + `signal`). O cliente `http()` repassa os três (`cookies`, `signal`,
  `multipart`; `set_cookies`, `clear_cookies`) e não repete uma chamada cancelada.
- **`glacier_ui::net`** (Rust): `Request`, `Client`, `AbortHandle`, `Multipart` e `clear_cookies`,
  a mesma camada do `fetch` e do `http()` para quem escreve um `Component` em Rust. `Client` tem
  um atalho por método — `get`, `post`, `put`, `patch`, `delete`, `head`, `options` e `query`
  (o método HTTP `QUERY`, RFC 10008; o cliente recusa um `QUERY` sem corpo ou `Content-Type`).
  O `http()` do Luau ganhou `:options` e `:query`; os retries agora só repetem métodos
  idempotentes (um `POST` não é refeito sozinho). O campo interno `query` do cliente Luau virou
  `params` (colidia com o método `:query`).
- **`on_progress`** no `fetch` e no `http()`: `{ phase, done, total?, fraction? }` no envio e no
  recebimento (50 MB com barra: exemplo `rede_progresso`); em Rust, `Request::on_progress`.
- Exemplos `rede_completa`, `rede_completa_luau`, `gvb_rede_completa`, `gvb_rede_completa_luau`
  (21 casos de rede cada, contra `tools/servidor_rede.py`), `css_moderno` e os verificadores
  `css_estrutural_check`, `tools/transition_check`.

### Corrigido

- `ctx.perform(…)` chamado no `init` de um componente Rust também era descartado (como o
  `fetch`/`every` do Luau); agora roda quando a janela abre.

## glacier-cli 0.23.0 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.143**.

### Alterado

- O `AGENTS.md` dos projetos gerados documenta o `<prose>` (blocos, `<a>` com foco de teclado,
  `syntax`/`content`, conteúdo vindo de dado como não-confiável), o `<markdown>`, o
  `<text selectable>`, o `fetch` no `init` e a receita "mostrar um artigo que vem de fora".

## glacier-ui 0.143.0 — 2026-10-30

Quebra de API (minor, como manda a convenção do projeto na série 0.x): remove a feature
`webview` e a variante `NodeType::RichText` (vira `NodeType::Prose`).

## Não lançado

### Removido (quebra de API)

- **`open_window({ webview_url })`**, `WindowSpec::webview`, `WindowSource::WebView` e a
  feature `webview` (dependência `wry`, `src/webview.rs`, exemplos `webview`). O Glacier
  não carrega mais nada de uma URL: apps, telas e assets são sempre locais; só dados
  entram de fora, pelo `fetch` da camada Lua. `webview_url` num `open_window` agora é
  erro explícito. O link `<a href>` e o `open:` continuam abrindo a URL no navegador do SO.

### Corrigido

- **`fetch`, `after` e `every` chamados no `init` nunca rodavam**: o `init` ligava só os
  streams, então a corrotina suspendia no `fetch` e a resposta nunca voltava — ao
  contrário do que o `AGENTS.md` manda ("carregar dados ao abrir a tela — chame do
  `init`"). Agora viram tarefas quando a janela abre (`GlacierUI::take_init_tasks`).
- `<prose>` e `<markdown>`: pontuação/letras coladas a um trecho em negrito ou itálico saíam no
  estilo dele (`<b>Ana</b>!` com o `!` em negrito). Defeito do `cosmic-text` 0.15 com palavras
  ASCII; contornado com um `U+2060` na fronteira de estilo.
- `on_click = "app::nome"` (chamar uma função do script do app) não fazia nada: o escape `app:`
  comia o prefixo e deixava `:nome`, uma ação que ninguém trata. O exemplo `gvb_app_script`
  estava quebrado por isso desde a 0.139. `app::` agora passa intacto.

### Adicionado

- **`<prose>` em blocos** (parágrafo, `h1`–`h6`, `blockquote` com autoria, `ul`/`ol`, `figure` com
  `figcaption`, `img`, `pre`, `hr`) e **`<prose syntax content>`**: o texto vem de uma chave do
  contexto — arquivo, `fetch`, banco — em `gva`, `gvb`, `html` ou `markdown`; sem `syntax`,
  vale a do documento. Conteúdo dinâmico é tratado como não-confiável: só links
  `http`/`https`/`mailto`, nada de `on_click`/`navigate_to`, imagem só local, teto de 2 MiB;
  um conteúdo ruim vira um erro visível, não derruba a tela. No `<markdown>`, o título da
  imagem (`![alt](src "legenda")`) vira a legenda, e os links também só abrem esses três esquemas.
- `<prose>` com `<p>`, `<b>`, `<i>`, `<code>`, `<u>`, `<s>`, `<span>` e `<a>`: texto inline misto,
  só dentro do `<prose>`. `selectable` em `<text>`/`<prose>`. `<markdown>` com tabelas e imagens
  locais. No `.gvb`, o texto sem nome vale como `content` nas tags que carregam texto.
- Foco de teclado nos links do `<prose>`: Tab / Shift+Tab entre links, Enter / Espaço ativam.
  O Tab global não mexe mais o foco quando um widget já consumiu a tecla.

## glacier-cli 0.22.0 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.142**.

### Alterado

- O `AGENTS.md` dos projetos gerados documenta `size`/`bold` no rótulo do `<button>`.

## glacier-ui 0.142.0 — 2026-10-30

### Adicionado

- `<button>`: `size` e `bold` do `.gss` valem no rótulo (antes eram ignorados — o
  tipo do botão não tem esses campos). Um `font` explícito continua escolhendo a
  fonte.

## glacier-ui 0.141.0 — 2026-10-30

### Adicionado

- `<button>` aceita `gradient` (`gradient: 90 #a #b` no `.gss`): pinta o fundo do
  próprio botão; hover clareia e pressed escurece 10% das paradas, disabled corta
  o alfa. Um `:hover { gradient: … }` no `.gss` vence a derivação. Exemplo:
  `gvb_botoes_gradiente`.

## glacier-ui 0.140.0 — 2026-10-30

### Adicionado

- `<tabbar active_bold="false">`: tira o negrito do rótulo da aba ativa. O
  padrão continua `true`. Negrito é mais largo que o regular, então a aba
  ativa crescia e empurrava as vizinhas a cada clique.

## glacier-cli 0.21.0 — 2026-10-30

Motor dos projetos gerados: **glacier-ui 0.141**.

### Alterado

- O `AGENTS.md` dos projetos gerados documenta `gradient` em `<button>` (hover,
  pressed e `disabled` derivam das paradas) e a nota do `<RoundButton>`.

## glacier-cli 0.20.0 — 2026-10-29

Motor dos projetos gerados: **glacier-ui 0.139**.

### Adicionado

- **Todo preset nasce com um service de exemplo.** `services/saudacao.luau` (um módulo Luau puro,
  sem `ctx`) e `tests/saudacao.test.luau`, que o importa com `require("saudacao")`. A pasta vem
  declarada em `test.luau_path` no `glacier.jsonc` — o caso de uso que o campo existe para
  mostrar. O `AGENTS.md` ganha a linha em "A anatomia do projeto" e a explicação ao lado do
  `glacier.jsonc`.

## glacier-ui 0.139.0 — 2026-10-23

### Adicionado

- **`script` no `resources` do `app`.** Um app com várias telas pode ter **um** script do app
  inteiro: `app(…) { resources { script """ … """ } … }` (ou `script(src = "…")`). Roda **uma
  vez por janela**, antes do `init` de qualquer tela — navegar entre telas não o roda de novo —,
  no mesmo `ctx` das telas. Uma ação `app::nome` chama a `function nome()` dele com qualquer tela
  ativa (a convenção `dono::ação`; uma tela chamada `app` tem precedência). Ação sem prefixo
  continua indo para a tela ativa. No hot-reload, mudar o texto do script recria a VM e roda o
  `init` de novo; sem mudança, o estado fica. Dois `script` no `resources` do app são erro, e um
  `<script>` fora de uma tela e fora desse `resources` continua sendo erro (com a dica nova).
  Exemplo: `examples/gvb/app_script`. Plano em `docs/PLANO_SCRIPT_APP.md`.

### Quebras

- `AppManifest` (pub) ganha o campo `script: Option<String>`. Só afeta quem o constrói à mão;
  quem só lê o resultado de `parse_app_manifest` não muda nada.
- O `glacier test` ainda não roda o script do app: `component()` carrega a tela. A lógica que
  precisa de teste vai num módulo `require`ado.

## glacier-cli 0.19.0 — 2026-10-23

Motor dos projetos gerados: **glacier-ui 0.139**.

### Adicionado

- O `AGENTS.md` dos projetos ganha "O `script` do app" (quando usar, `app::nome`, a diferença
  para o `app:{ação}` de componente, hot-reload).
- As extensões embutidas passam a ser **glacier-view 0.23.0** (hover sobre o que o F12 resolve) e
  **glacier-gss 0.3.0** (F12 e hover de `var(--token)`).

## glacier-ui 0.138.0 — 2026-10-23

### Adicionado

- **O markup lê um campo de uma tabela do `ctx` pelo caminho.** Com
  `ctx.msg = { ola = "mundo" }`, `text(content = "@msg.ola")` mostra `mundo` (antes: texto
  vazio, sem erro, porque o contexto é um mapa plano e só a variável de um `for-each` entendia
  `var.campo`). Vale em todo `@…`/`{…}`, incluindo `{k|padrão}`, `if`/`equals`, `for-each` e
  `:items`/`:options` dos widgets de coleção. Desce por campo de objeto, por **índice de lista
  a partir de 0** (`@itens.0.nome`) e por qualquer profundidade (`@cfg.db.host`); dentro de um
  `for-each`, `@i.endereco.cidade` também. A folha sai como o contexto guarda um valor (texto
  cru; número/booleano pelo texto canônico; objeto e lista como JSON); `null` e caminho
  inexistente são ausentes. A chave **exata** sempre vence, então uma chave com ponto no nome
  continua funcionando — e `ctx["msg.ola"] = x` sombreia o campo da tabela. Só leitura.
- Quando `@msg.ola` não resolve porque `msg` existe mas é **texto** (e não uma tabela), o
  motor avisa uma vez em `stderr`. `tela:missing()` deixa de acusar um caminho que resolve.

## glacier-cli 0.18.0 — 2026-10-22

Motor dos projetos gerados: **glacier-ui 0.137**.

### Corrigido

- **Os presets e o `AGENTS.md` deixam de ensinar o modelo "tudo é texto".** Com o `ctx` tipado
  (glacier-ui 0.135 a 0.137) um contador é `ctx.contador = (ctx.contador or 0) + 1`, e não
  `tostring((tonumber(ctx.contador) or 0) + 1)`; um total é `ctx.total = #itens`; um booleano
  que só o script alterna é `ctx.x = not ctx.x`. Corrigidos `minimo`, `android`, `janelas`,
  `crud`, `completo`, `dashboard` e `catalogo`, e o exemplo do contador e as seções do
  `AGENTS.md` ("O contexto é um mapa plano…", "LER/ESCREVER"). Os presets `minimo` e `android`
  ganham um teste que trava o tipo (`tela:value("contador")` é `1`, não `"1"`).
- Um projeto gerado por uma CLI antiga fica preso ao motor antigo — `glacier-ui = "0.133"` não
  sobe sozinho para `0.134+` (no `0.x` a versão do meio é a que quebra) — e o `ctx` volta
  como texto no segundo turno. **Migrar:** `glacier-ui = "0.137"` no `Cargo.toml` e
  `cargo update -p glacier-ui`.

## glacier-ui 0.137.0 — 2026-10-22

### Adicionado

- **O valor de um widget grava com tipo.** Quando o app não trata o evento com um handler
  próprio (a escrita direta `ctx[chave] = valor`), `checkbox` e `toggle` gravam `boolean`;
  `slider`, `spinbox`, `rating`, `dial` e `pagination` gravam `number`. `if ctx.aceito then`
  funciona direto num checkbox. O texto que o markup exibe é o que o widget escreveu
  (`0.50` continua `0.50`, mesmo depois de um handler devolver o número). Os demais widgets
  seguem gravando texto. O argumento de um handler próprio continua texto (`"true"`).
  Mensagens novas: `EngineMessage::UiInputTyped` e `ContextPatchTyped` (com `InputKind`);
  `Context::set_input`.
- **`tela:input(ação, valor, tipo?)`** nos testes: faz o que o widget faz, no motor real
  (`"bool"`, `"number"`, ou omitido para texto).

### Quebras

- **Quem lê a chave de um checkbox/toggle comparando com texto quebra**:
  `ctx.aceito == "true"` agora é `false` quando o checkbox escreveu a chave (ela é o
  `boolean` `true`). **Migrar:** use `ctx.aceito` direto (ou `== true`). Do mesmo modo,
  `ctx.volume == "7"` de um slider vira `ctx.volume == 7`. `tonumber(ctx.volume)` e a
  interpolação `{aceito}` no markup não mudam.

## glacier-ui 0.136.0 — 2026-10-22

### Adicionado

- **Uma tabela gravada no `ctx` volta tabela.** `ctx.itens = { {id="a"} }` grava o JSON
  (o formato que `items=`/`:options` esperam) e o script lê de volta a **tabela** —
  `#ctx.itens`, `ipairs`, `table.insert(ctx.itens, x)`; a mudança no lugar é gravada ao fim
  do turno. Uma string JSON escrita à mão (`json.encode(t)`) continua string.
- **A marca JSON.** `json.object(t)` marca a tabela como objeto (mesmo vazia), ao lado do
  `json.array(t)`; as duas ganham `__tostring` (`tostring(t)` devolve o JSON). Uma tabela
  **vazia sem marca** vai para o `ctx` como `[]` (não `{}`): `ctx.itens = {}` basta, e
  `json.object({})` dá `{}`. Uma tabela marcada como array que ganhou chaves que não são
  sequência (`ctx.x.foo = 1`) vira objeto.
- **`Context::set_json` / `get_json`** para o lado Rust.
- **Preguiçoso.** Uma chave JSON só é decodificada no primeiro acesso do handler a
  `ctx.chave`, e só as tabelas tocadas são recodificadas ao fim do turno; o mesmo objeto
  Luau é reaproveitado enquanto o texto não muda. Com uma lista de 10 000 itens, um handler
  que não a toca custa ~0,1 ms (antes ~1 ms, copiando a string); um que a lê paga a
  decodificação e a recodificação dela.

### Quebras

- **Quem grava uma tabela e relê com `json.decode(ctx.x)` quebra**: `ctx.x` agora é a
  tabela, não o texto (`json.decode` de uma tabela falha). **Migrar:** use `ctx.x`
  direto. Quem grava `json.encode(t)` (string) não muda.
- `ctx.x = {}` agora grava `[]` (era `{}`). Para um objeto vazio, `json.object({})`.
- `pairs(ctx)` / `next(ctx)` não enxergam uma chave JSON que o handler ainda não leu
  (ela é materializada no primeiro `ctx.chave`).

## glacier-ui 0.135.0 — 2026-10-22

### Adicionado

- **O `ctx` guarda o tipo que o script gravou.** `ctx.ativo = false` volta ao script como o
  `boolean` `false` (antes era a string `"false"`, que é verdadeira em Luau e invertia
  `if ctx.ativo then`); `ctx.total = 3` volta como o `number` `3`. O markup, o avaliador e os
  widgets continuam lendo texto (`3`, `true`). O tipo mora num mapa ao lado do contexto e só
  vale enquanto o texto da chave for o que foi gravado: se um widget, o Rust (`Context::set`)
  ou um efeito sobrescrever a chave, ela volta a ser string. Uma string escrita à mão
  (`ctx.x = "true"`) continua string. Ver `docs/PLANO_CTX_TIPADO.md`.
- **`Context::set_bool` / `set_number` / `get_bool` / `get_number`** para o lado Rust.
- **`tela:value(chave)`** nos testes: a chave como o script a enxerga (`boolean`/`number`
  ou texto). `tela:get` continua devolvendo texto; `tela:set` e o `ctx` inicial de
  `component(...)` gravam com tipo (`true`, `3`).

### Corrigido

- Um número fracionário zero acima de 2^53 (`1e300`) saturava em `i64::MAX` ao ir para o
  `ctx`. Agora vira `1e300`. `NaN` e `±inf` não são gravados (com aviso), em vez de virar
  o texto `"NaN"`.

### Quebras

- **Um script que grava `true`/`false`/número e depois compara com texto quebra**:
  `ctx.ativo = true` ... `if ctx.ativo == "true"` agora é `false`, e `ctx.n == "2"` também.
  **Migrar:** compare com `true`/`false` (ou use `ctx.ativo` direto) e com o número; quem
  grava a *string* `"true"` não muda. `tonumber(ctx.n)` continua funcionando.
  O `Context::set` do Rust apaga o tipo da chave (é uma escrita de texto).

## glacier-ui 0.134.0 — 2026-10-22

### Adicionado

- **`tela:set(chave, valor)` e `component(caminho, ctx)` aceitam tabelas.** Convertem como
  um script (`ctx.chave = valor`): texto, número, booleano e tabela (vira JSON); `nil`
  remove a chave. Uma lista de dados de exemplo é uma lista de objetos, não um JSON em string
  (`json.array({})` para a lista vazia). Antes o `component()` descartava tabelas em
  silêncio; agora um valor que não cabe no contexto (uma função) falha o teste.

### Quebras

- **O MicroPython saiu do motor.** `<script lang="micropython">` (e o apelido
  `lang="python"`) não existe mais, nem a feature `micropython`, o módulo
  `glacier_ui::micropython`, a variante `GlacierError::MicroPython` e os exemplos
  `contador_micropython`. Só Luau é linguagem de `<script>`. Um `lang` que não seja
  `lua`/`luau` falha na carga com `<script lang="…"> não é suportado: só Luau`, em vez de
  rodar como Luau em silêncio. **Migrar:** reescreva o `.py` em Luau. O crate perde o
  `build.rs` e ~3 MB de `vendor/`.

## glacier-ui 0.133.0 — 2026-10-22

### Adicionado

- **`glacier test` confere o render, não só o estado.** `assert_renders(caminho)` carrega o
  app/tela com todos os `import`s e avalia a tela inicial (falha com arquivo e linha do parser, mesmo
  numa view que nenhum outro teste chama). Em `component(...)`: `:render()` (árvore aninhada
  `{ kind, text, class, id, hidden, attrs, style, children }`), `:texts()`, `:buttons()`,
  `:find(q)`, `:find_all(q)` (critérios `kind`, `text`, `class`, `id`), `:set_viewport(w, h)` e
  `:style(no)` — o estilo já com seletor, combinador e `@media`. Asserções `assert_has_text`,
  `assert_no_text`, `assert_has_button`, `assert_no_button`. Tipos em `glacier.d.luau`; ver
  `docs/PLANO_RENDER_LUAU.md`.

## glacier-ui 0.132.0 — 2026-10-22

### Adicionado

- **`on_back()`**: gancho da tela para os atalhos de voltar (Backspace, `Alt+←`, botão "voltar" do
  mouse) quando a pilha de navegação do motor está **vazia** — o caso dos apps de tela única, que
  guardam o caminho (visão, item selecionado, aba) em chaves do `ctx`. Com histórico o motor volta a
  tela sozinho e o gancho não roda. `Component::on_back`; o `LuauComponent` chama a global `on_back()`.

## glacier-ui 0.131.0 — 2026-10-22

### Adicionado

- **Voltar uma tela por atalho**: Backspace, `Alt+←` e o botão "voltar" do mouse desempilham a
  navegação, pelo mesmo caminho do `navigate_back` (ganchos `on_leave`/`on_enter`). Não fazem nada
  sem histórico nem com um diálogo aberto. O Backspace só vale quando nenhum widget o consumiu — num
  `<textinput>` focado ele continua apagando caractere; `Alt+←` e o mouse atravessam sempre.
  Ligado por padrão; `GlacierUI::back_shortcuts(false)` desliga. Novo listener global
  `back_key_from_event` e `EngineMessage::BackKey`.

## glacier-ui 0.130.0 — 2026-10-21

### Quebras

- **O nome de um teste é um caminho Rust**: `format::dashboard::test_cards_de_servico`, os
  diretórios acima do arquivo (sem a raiz `tests/`/`views/`) e o arquivo sem o sufixo, `::` e o nome
  da função como está. Some o `grupo › caso` que o runner fabricava a partir de `grupo__caso`
  (o nome da função aparece inteiro, e `-t` casa com o caminho completo ou com o nome da função).
  Quem lia a saída por script precisa ajustar.

### Alterado

- **O relatório sai teste a teste**, assim que cada um termina (o `__glacier_run` entrega cada
  resultado a um callback em vez de devolver a lista no fim), com flush a cada linha — também
  quando a saída é um pipe. Antes, o arquivo inteiro rodava calado e despejava tudo de uma vez.
- **Cores** (só em terminal; `FORCE_COLOR=1` força, `NO_COLOR` desliga): `✓` e totais em verde,
  `✗` e o erro em vermelho, nomes dos testes em amarelo e a documentação (`---`) em cinza claro.

## glacier-cli 0.10.0 — 2026-10-21

### Quebras

- Acompanha o motor 0.129 (**publique o motor antes da CLI**). Nenhuma flag mudou; os presets e o
  `AGENTS.md` já estavam na sintaxe `test_*`.

## glacier-ui 0.129.0 — 2026-10-21

### Quebras

- **A sintaxe antiga de teste foi removida**: `describe`, `test`, `it`, `before_each` e
  `expect(v):toBe / toEqual / toBeNil / toBeTruthy / toBeFalsy / toContain / toMatch / toThrow`
  (com `.never`) não existem mais em `*.test.luau`. Migração: `expect(a):toBe(b)` →
  `assert_eq(a, b)`; `.never:toBe` → `assert_ne`; `toBeNil` → `assert_nil`; `toContain` →
  `assert_has`; `toMatch` → `assert_match`; `toThrow(x)` → `assert_fails(fn, x)`;
  `test("nome", function() … end)` → `--- nome` + `function test_nome() … end`; `before_each` →
  `setup()`. A tabela completa está em `docs/PLANO_TESTES.md`.

## glacier-cli 0.9.0 — 2026-10-21

### Adicionado

- **`glacier test -v / -vv / -vvv`**: níveis de verbosidade. Sem flag, uma linha por arquivo
  (`N ✓  M ✗`) e as falhas por inteiro; `-v` lista o nome de cada teste; `-vv` acrescenta a
  documentação (`---`) de cada um; `-vvv` acrescenta o tempo e o stacktrace das falhas.
- **`glacier test -s` / `--silent`**: esconde os logs (`print`, `console.*`) dos testes, que
  aparecem por padrão sob o nome do teste que os escreveu. As letras se combinam: `-svvv`.

### Alterado

- Os 10 presets e a seção "Testes" do `AGENTS.md` passam para a sintaxe `test_*` / `assert_*` (ver
  glacier-ui 0.128.0, que a CLI **exige**: publique o motor antes da CLI). O `glacier.d.luau` deixa
  de declarar `describe`/`test`/`expect`.

## glacier-ui 0.128.0 — 2026-10-21

### Adicionado

- **Sintaxe própria para os testes Luau** (`docs/PLANO_TESTES.md`). Um teste é uma função global
  `test_*`, descoberta pelo nome e rodada na ordem do arquivo; `setup()` roda antes de cada um;
  `grupo__caso` agrupa. Asserções `assert_eq / assert_ne / assert_nil / assert_not_nil / assert_true /
  assert_false / assert_has / assert_match / assert_fails / assert_complete`, sempre
  `(obtido, esperado)`; `each(casos, fn)` para tabela de casos (a falha diz qual linha).
  `assert_complete(tela, esperadas?)` é a conta de conjuntos do `tela:missing()`: a falha nomeia as
  chaves que sobraram e as que faltaram.
- **Documentação do teste em `---`**: o comentário logo acima de um `test_*` aparece com `-vv` e
  **sempre** numa falha, junto com a linha do teste e a linha do `assert_*`.
- **Verbosidade e logs** no runner (`GLACIER_TEST_VERBOSE`, `GLACIER_TEST_SILENT`): `print` e
  `console.*` de dentro de um teste são capturados e mostrados sob o nome dele; `-vvv` traz o
  stacktrace.
- Aviso quando o arquivo define o mesmo `test_x` duas vezes (a segunda sobrescrevia em silêncio).

### Obsoleto

- `describe`/`test`/`it`/`before_each`/`expect(v):toBe…` seguem funcionando, no mesmo arquivo que os
  `test_*`, mas saíram do `glacier.d.luau`. A remoção é decisão de uma versão futura.

## glacier-cli 0.8.0 — 2026-10-21

### Adicionado

- **`glacier.jsonc`**: os padrões de `glacier serve` e `glacier test` por projeto (porta, `release`,
  `watch`, features, argumentos do app, pastas extras do `require`), no lugar de repetir as flags a
  cada chamada. Flag › configuração › base do arquivo › padrão da CLI. **Configurações nomeadas**
  (`glacier serve wasm -c dev`, `default_configuration`) se fundem por cima da base; lista é trocada,
  não somada. Opcional: sem o arquivo nada muda. **Campo desconhecido ou de tipo errado é erro** (e
  todos os problemas saem de uma vez), porque ignorá-lo em silêncio é uma porta que não mudou sem
  ninguém saber por quê. Novas flags: `-c/--configuration` e `serve wasm --no-watch`.
- **Parser JSONC próprio** (`json.rs`, `std` puro — a CLI continua sem dependências): comentários
  `//` e `/* */`, vírgula final, `\uXXXX` com par substituto, erro com linha e coluna, chave repetida
  recusada.
- **Todo preset sai com `glacier.jsonc`** (comentado campo a campo; o `wasm32` com a seção `wasm` e
  as configurações `dev`/`prod`) **e com um `tests/*.test.luau`** que o `glacier test` roda, incluindo
  o cruzamento das chaves que a tela lê com as que o script publica (`tela:missing()`, do motor 0.127). O
  `make luau` passa a checar também `tests/`. O `AGENTS.md` dos projetos documenta os dois.

### Corrigido

- **O leitor do `package.json` das extensões** (`vsix.rs`) era uma varredura de bytes atrás do nome
  de uma chave: lia um campo escrito dentro de um comentário ou de um texto como se fosse o campo, e
  pegava o primeiro `"categories"` do arquivo, onde quer que estivesse. Latente (os `package.json`
  reais não têm nada disso), mas agora lê com o parser de verdade e recusa JSON malformado dizendo
  onde.
- **`build.rs`**: um arquivo **novo** em `templates/` não recompilava a CLI (só os existentes eram
  vigiados), e o preset saía sem ele.

## glacier-ui 0.127.0 — 2026-10-21

### Adicionado

- **`tela:missing()` nos testes (`glacier test`)**: avalia o template de `component(...)` contra o
  `ctx` de agora e devolve, ordenadas, as chaves que o **markup lê e ninguém publicou**. É o teste
  que pega a tela vazia — o handler escreve `total`, o `.gvb` lê `{totall}`, e todo teste de handler
  passa. Cobre `{chave}`, `@chave`, `if=`, `for-each=` **e as ligações** (`:value`, `:items`,
  `:columns`…), que o widget lê só ao desenhar. Não contam: chave lida com `{k|padrão}`, as props
  opcionais que um builtin lê dentro do próprio template (`title_class`, `field_class`), o
  `erro_<campo>` de um `<form>` (o motor o publica ao enviar) e `__*`. Uma ausência legítima
  (ex.: um campo que só existe depois de digitar) se **nomeia** no `toEqual`.
- Cada preset do `glacier new` passa a trazer esse teste (ver glacier-cli 0.8.0, que **exige** o
  motor 0.127: publique o motor antes da CLI).

## glacier-ui 0.126.0 — 2026-10-19

### Adicionado

- **`copy(texto)` no Luau** (e `Context::copy_to_clipboard` em Rust): copia um valor qualquer para a
  área de transferência. O `clipboard:<chave>` da markup só lê chaves do contexto global, então não
  alcançava o valor de um item de `ForEach` (ex.: o nome/id de cada card). Não informa sucesso;
  combine com `toast{...}` para avisar: `copy(name); toast{ message = "copiado", kind = "success" }`.

## glacier-build 0.1.0 — 2026-10-19

### Adicionado

- **Crate novo `glacier-build`**, para o `build.rs` de um app (como `[build-dependencies]`):
  `windows_resource` (ícone/manifest/versão do `.exe`), `stage_images` (copia logos para o
  `$OUT_DIR` reduzindo os raster) e `desktop_on_cargo_install` (grava o `.desktop` e os ícones
  num `cargo install`). Veio do `build.rs` do `rustploy-gui`, que passa de 278 para ~12 linhas.

## glacier-ui 0.125.1 — 2026-10-19

### Corrigido

- `embed_dirs!` não exige mais `include_dir` no `Cargo.toml` do app (o `include_dir!` emite caminhos `include_dir::…`; a macro agora os resolve com `use`).

## glacier-ui 0.125.0 — 2026-10-19

### Adicionado

- **`embed_dirs!` / `EmbeddedDirs`: embutir PASTAS inteiras.** `embed_dirs! { "views/" => "$CARGO_MANIFEST_DIR/views", … }`
  monta uma `AssetSource` que serve cada pasta sob um prefixo lógico (aceita `$OUT_DIR`). O
  `embed_assets!` continua listando arquivo por arquivo; este é para app com centenas de arquivos.
  Traz `include_dir` como dependência (reexportado, o app não precisa declará-lo).
- **`locate_assets_and_chdir(marker, env_var, system_prefix)`**: em debug, acha a pasta de assets
  (variável de ambiente, pasta do executável, pasta atual, prefixo do sistema) e entra nela.
- **`GlacierDaemon::install_desktop(base, id)` + `--install-desktop`**: grava o `.desktop` e os
  ícones hicolor em `~/.local/share` (Linux) lendo-os da `AssetSource` do app, e sai. Vinha do
  `rustploy-gui` como código próprio.

## glacier-cli 0.7.1 — 2026-10-19

### Corrigido

- `glacier test`: `require` num teste em `tests/` passa a achar os módulos de `views/scripts` e `views/`.

## glacier-ui 0.124.0 / glacier-cli 0.7.0 — 2026-10-19

### Adicionado

- **Testes na camada Luau: `glacier test [arquivo|pasta] [-t trecho]`.** Roda `*.test.luau` /
  `*_test.luau` de `views/` e `tests/` numa VM com todos os globais do motor e as `lua_extension`
  do app. Traz `describe`/`test`/`it`/`before_each`, `expect(...)` (`toBe`, `toEqual`, `toBeNil`,
  `toBeTruthy`, `toBeFalsy`, `toContain`, `toMatch`, `toThrow`, `.never`), `fail` e
  `component(caminho, ctx?)`, que carrega um `.gv`/`.gvb` e permite `:call`, `:get`, `:set`,
  `:data`, `:toasts` — um handler que falha lança o erro. A CLI faz `cargo run` com
  `GLACIER_TEST`, que `GlacierDaemon::run` detecta (sem abrir janela); a API é
  `glacier_ui::luau::testing`. Código de saída ≠ 0 se algo falhar.

## glacier-ui 0.123.0 — 2026-10-19

### Adicionado

- **`zip_write(destino, entradas)` e `zip_read(origem)` na camada Luau.** Criam e leem um `.zip`
  de entradas de texto direto, sem diretório de staging (o `zip_dir` só compacta uma árvore).
  `zip_read` devolve `{ ok, entries = { {name, dir, text?} }, error? }` e deixa a validação
  dos nomes para o chamador. Veio do `rustploy-gui`, que tinha isso como extensão em Rust.

## glacier-ui 0.122.4 — 2026-10-16

### Corrigido

- **Texto não vaza mais para dentro do vizinho.** O iced recorta um `<text>` pela viewport
  inteira, não pela caixa dele: um título mais largo que a coluna que o recebeu era pintado por
  cima do botão ao lado. O `<text>` agora é recortado na própria caixa (só um retângulo menor
  no `draw`, sem camada extra), e o `<button>` passa a recortar o rótulo na borda (`clip`).
- **Placeholder de `<input>`/`<textarea>` não quebra nem vaza.** O caminho em cache do
  `fill_text` ignora o `wrapping`: um placeholder maior que o campo descia para uma segunda
  linha e saía da caixa. Sem quebra, ele agora é medido com largura ilimitada e desenhado numa
  camada recortada no campo (o recorte do `fill_text` não vale no renderer de software).
- Interno: `no_shrink` virou `overflow` (`no_shrink` e `clip`). Exemplo novo `aperto` (janela
  estreita com título, botões, input e textarea) para conferir o transbordo.

## glacier-ui 0.122.3 — 2026-10-16

### Corrigido

- **`<button>`: não encolhe mais abaixo do próprio rótulo.** Numa `<row>` apertada o iced
  entrega aos últimos filhos `Shrink` só o que sobrou da largura; o botão ficava menor que o
  texto, o texto vazava e o resto da linha embaralhava. Um widget novo (`no_shrink`) mede o
  botão com largura ilimitada e devolve o tamanho natural: se a linha não cabe, o excesso
  transborda (a janela corta) em vez de espremer o texto. Vale só para botão de largura
  `Shrink`; `fill` e larguras fixas seguem como o markup pede. Para a linha se acomodar, use
  `<flow>` (quebra em várias linhas), que já existia.

## glacier-ui 0.122.2 — 2026-10-16

### Corrigido

- **`<scrollable>`: a roda do mouse rola com suavidade, não mais em degraus.** O `scrollable` do
  iced converte cada clique da bolinha em 60 px fixos e aplica o salto na hora (há um
  `TODO: Configurable speed/friction` no código dele); só o touchpad, que chega em pixels, era
  fluido. Um widget novo (`smooth_scroll`) envolve o `scrollable`, guarda a distância pedida
  pela roda e a entrega ao filho um pedaço por quadro (decaimento exponencial, ~0,1 s). A
  distância total por clique não muda (60 px por passo), e limites, barra de rolagem e
  virtualização continuam a cargo do iced. Touchpad e arrasto da barra passam direto.

## glacier-ui 0.122.1 — 2026-10-14

### Corrigido

- **`<popup>`/`<popover>`: o hover da camada de baixo não vaza mais para o painel.** Numa zona
  sem widget interativo (título, padding, espaço entre botões) o painel devolvia
  `Interaction::None`, e o `iced` só esconde o cursor da árvore de baixo quando o overlay
  devolve algo diferente disso — a linha da tabela debaixo continuava mostrando o ponteiro de
  clique. Agora, com o cursor sobre o painel, ele devolve no mínimo `Idle`.

### Novidades

- **Estilos declarados pelo app: `<link rel="style" as="nome" href="x.gss">`.** O modo
  claro/escuro sem Rust. Um estilo é um `.gss` cujo `:root` traz a paleta
  (`--background`, `--text`, `--primary`, `--success`, `--danger` e, opcional,
  `--warning` — os campos do `theme.json`) mais os tokens e as regras de tag que o app
  quiser; aplicado, a paleta vira o tema do iced e a folha entra como underlay, como num
  builtin. A ação `style:<nome>` e o `<select on_change="style:set">` passam a achar os
  estilos do app antes dos builtin. Faltar um token da paleta é erro na carga, com o nome
  dele. O arquivo entra no hot-reload (e o ativo é reinstalado).
- **`set_style(nome)` no Luau** (e `Context::set_style` no Rust): troca o estilo de dentro
  de um handler. No `init`, vale antes do primeiro quadro — o app aplica o tema que o
  usuário salvou sem piscar o padrão. Uma troca vinda de um handler de stream reavalia na
  hora, como navegação e toast.
- **`<textinput>` e `<textarea>` aceitam fundo, borda e cor do texto na regra base.** Antes
  só os estados (`:hover`, `:focus`, `:disabled`, `:invalid`) chegavam ao widget; o
  `background` da regra base era pintado pelo `container` genérico **atrás** do editor, que
  o cobria com a cor da paleta — um campo branco sobre janela cinza era impossível. Agora
  os campos pintam fundo e borda no próprio widget, e o `container` genérico não os
  embrulha mais por isso.

## CLI 0.6.5 · vscode-gv 0.22.0 — 2026-10-12

- **Extensão do VS Code: caminho que não resolve vira aviso.** Um `src`/`href`/`source` que
  aponta para um arquivo inexistente — `screen(src = "…")`, `script(src = "…")`,
  `link(href = "…")`, `image(source = "…")` e os outros de `PATH_ATTRS` — ganha um
  *warning* `arquivo não encontrado` no valor. Antes ele só ficava sem sublinhado, o que
  parecia "a extensão não linka isto" (foi assim que um `screen(src)` correto passou por
  defeito numa extensão desatualizada) e só o motor, em runtime, dizia o contrário. A busca
  é a mesma do link (pasta do arquivo, raiz do projeto, workspace), então "sem link" e
  "aviso" sempre concordam; caminho interpolado (`{…}`) e remoto ficam de fora. Nenhum aviso
  nos 196 templates de `examples/` e `templates/`.
- **CLI 0.6.5** embute a extensão 0.22.0 no `glacier install-extensions`.

## CLI 0.6.4 — 2026-10-11

- **CLI: o `AGENTS.md` dos projetos novos alcança a 0.122.** Ele parava na 0.117.0, e
  quem gerava um projeto com a 0.6.3 recebia um guia sem o que veio depois:
  - **`l"""…"""`** (string de linhas do `.gvb`), com a tabela das três formas de string;
  - **`<app>` da 0.119**: `application_id`, `font`, `antialiasing`, `reload_period`,
    `toast_period` e `<font src family>` no `resources` do app. As tabelas "o mínimo de
    Rust" e "migrando um `main.rs`" deixam de mandar essas chamadas para o Rust;
  - **`open_window(…, { decorations = false })`** (0.118), no lugar do `.child_window`;
  - **`glacier_window_maximized`** (0.120), com o exemplo da titlebar;
  - **`<tablecolumn>`** (0.121): corpo por linha, `sort_key`, `row_key`, `var`,
    `header_class`/`row_class`, cabeçalho fixo e o conteúdo de "sem linhas";
  - **telas do `<app>` registradas sob demanda** (0.117.2): a seção do `init` dizia que
    todo `init` roda no start, e o `title` do manifesto vence o do arquivo.

## CLI 0.6.3 · vscode-gv 0.21.2 · glacier-gss 0.2.0 — 2026-10-08

- **CLI: os projetos novos pedem `glacier-ui = "0.122"`, e o `AGENTS.md` deles ensina os
  seletores compostos.** A seção "A folha de estilo" dizia que não existia `.a .b`,
  `.a > .b`, `.a.b` nem `*` — o que deixou de ser verdade na 0.122. Agora ela traz as formas
  simples e as combinadas, a escada de especificidade com os compostos, as duas regras de
  árvore que não são óbvias (a raiz de componente responde pelo tipo do template e pelo uso;
  o conteúdo de slot tem o uso como pai), o que é erro de parse, e o `:estado` só no último
  seletor. Os READMEs dos presets `minimo` e `completo` ganharam o resumo.
- **glacier-gss 0.2.0 (extensão do `.gss`).** Realça o combinador `>` e o universal `*` — um
  seletor que começava com `*` nem era reconhecido como seletor —, marca `+`, `~` e `[attr]`
  como erro (o motor os recusa), e para de marcar `:invalid` como pseudo-estado
  desconhecido: ele existe desde o `<form>` validado, e a gramática nunca o tinha aprendido.
- **vscode-gv 0.21.2.** A referência `glacier-view.md` explica como um seletor composto
  enxerga a raiz de um componente e o conteúdo de slot.

- **Exemplo `seletores`, em `.gva` e `.gvb`, com Rust e com Luau.** Uma lista de serviços em
  que linha, nome, estado e botão são estilizados pelo lugar na árvore
  (`row.servico > text.nome`), por uma classe vinda do dado (`row.servico.parado > …`
  vence por especificidade) e por uma classe dinâmica num ancestral (`.compacta .lista >
  row.servico`, alternada por um botão, sobre itens de lista em cache). Um teste no
  `engine_tests` olha a árvore avaliada das duas variantes Luau antes e depois dos cliques.

- **Exemplos da onda 4: as colunas do accordion e do toolbox voltam a aparecer.** A migração
  para o `.gss` tinha levado a largura dos `groupbox` para `.grupo { width: 440 }`, que o
  motor ignora — `width` é prop do builtin, e o template dele a escreve inline — e as duas
  seções colapsavam para zero dentro da `row`. A largura volta a ser `width="440"`/`"380"` no
  uso, como o comentário do próprio `.gss` manda. Nos quatro exemplos (`gva`/`gvb`, com e
  sem Luau).
- **Testes: a suíte volta ao verde.** Três testes estavam presos a formas antigas: o
  `presets_cli` procurava `views/app.gv` (os presets são `.gvb`, e um deles tem raiz
  `app(...)`; agora sobe cada um como o daemon sobe, e cobre também o `android`), dois do
  `gvb_sintaxe` usavam ligação sem `:`, e um do daemon esperava `detalhe.gv`.

- **Extensão do VS Code: a chave de erro de um `form` (`@erro_nome`) vira link para o `formControl`.**
  O `erro_<campo>` não é escrito por Luau nem por Rust — o motor o deriva do `formControl` do
  formulário (prefixo `erro_`, ou o `errorPrefix` do `<form>`) —, então o `if = @erro_ss_email` e o
  `content = "@erro_ss_email"` ficavam sem alvo. Link e F12 agora levam ao `formControl = ss_email`
  (`form_control`, `form-control`… todas as grafias), no próprio arquivo primeiro e depois no
  workspace; uma chave escrita de fato por um script continua tendo prioridade. No `rustploy-gui`:
  20 links novos, nenhum perdido, e todas as 38 ocorrências de `@erro_*` resolvem.

- **Extensão do VS Code: o handler Luau de um componente importado vira link.** Um template
  importado por uma tela não leva `<script>` próprio — o `on_click = salvar` dele é
  respondido pelo script que a TELA carrega —, e a extensão só procurava a função no grafo de
  scripts do próprio arquivo e em handlers Rust, então Ctrl+clique/F12 não abriam nada
  (`form(on_submit = settings_save)` em `views/home/settings/web.gvb`, por exemplo). O índice do
  workspace passa a guardar as funções Luau globais (`function nome(…)` ou `nome = function`, na
  coluna 1; `local` e `function M.x` não são ação) e o link/F12 as consulta depois do script
  próprio e dos handlers Rust, preferindo a declaração mais próxima do arquivo quando o nome se
  repete. No `rustploy-gui`: 173 links novos em 34 templates, nenhum perdido.

## glacier-ui 0.122.0 — 2026-10-08

### Quebras

- **`StyleContext` ganhou campos.** `has_complex_rules`, `ancestors` e `pending_root`.
  **Migração:** quem monta o `StyleContext` à mão acrescenta
  `has_complex_rules: sheets.iter().any(|s| s.has_complex_rules())`,
  `ancestors: Default::default()` e `pending_root: Default::default()`.
- **`StyleSheet` e `MediaQuery` ganharam o campo `complex`.** **Migração:** num literal de
  struct, `complex: Vec::new()` (ou `..Default::default()` no `StyleSheet`).
- **Um `.gss` com seletor fora da gramática agora é erro de parse.** `+`, `~`, `[attr]`,
  `::x`, `:not(…)` e `:estado` num ancestral eram aceitos e viravam uma regra que nó nenhum
  casava. **Migração:** troque por classe (`.ativo` no lugar de `[ativo]`) ou por `>`/espaço.
  E um seletor composto que antes não pegava (`.a .b`, `row.x`) passa a pegar — se uma folha
  tinha um desses "desligado" sem saber, o estilo dele aparece agora.

- **Testes: `make test` (núcleo, ~1 min) e `make test-completo` (tudo).** O `cargo test` puro
  compila e linka os 118 exemplos declarados no `Cargo.toml`, cada um com o motor inteiro
  dentro, e passava de uma hora. `make test` escolhe os alvos (`--lib --bins --tests`), então
  exemplos e doctests ficam de fora, e a feature nova `suite-completa` separa o que é de baixo
  risco: 10 arquivos de `tests/` (smoke, varredura dos exemplos, CLI, extensão, benchmark) só
  compilam com ela, e o teste de ~60 s do `editor_append` fica `#[ignore]` sem ela. Nada foi
  apagado: `make test-completo` e a CI (`--all-features`) rodam tudo. `make test FILTRO=x`
  roda só os testes cujo nome contém `x`.

- **`.gss`: seletores compostos e combinadores.** `row.p-2 > text.r_text`, `.lista text`,
  `.a.b`, `button#ok`, `*`. Antes um seletor desses caía no ramo de tag e virava uma "tag"
  chamada `row.p-2 > text.r_text`, que nó nenhum casa — sem erro, sem aviso. Agora o
  composto casa tag + classes + ids juntos, `>` exige o pai imediato e o espaço aceita
  qualquer ancestral. A especificidade é a do CSS, e a regra entra logo acima do tier simples
  correspondente (`row.x` vence `.x`; `#id` simples ainda vence os dois; inline vence tudo).
  `:estado` vale no último seletor, e `@media` e vírgula valem como sempre. A raiz de um
  componente casa tanto pelo builtin do template quanto pelo uso (`.lista > Card.destaque`,
  `Card > text`), e o conteúdo de slot tem o uso como pai. `+`, `~`, `[attr]`, `::x`, `:not(…)`
  e estado num ancestral são **erro de parse** (ver Quebras). Uma folha sem seletor composto
  não muda de comportamento, e a avaliação só rastreia ancestrais quando alguma folha ativa tem
  um. Uma classe dinâmica num ancestral (`class="{modo}"`) entra na chave do cache das
  subárvores de baixo, para um item de lista não servir o estilo do modo anterior.

## glacier-ui 0.121.0 — 2026-10-08

- **`<tablecolumn>`: colunas do `<tableview>` no markup, com o modelo da célula no corpo.**
  As células de uma tabela eram só texto, então uma tela com badge de estado ou botão por
  linha montava a tabela à mão com `row`s e `column`s — sem ordenação, sem seleção, e com
  o cabeçalho alinhado ao corpo por larguras fixas combinadas nos dois lados. Agora:
  `tableview(:items = linhas, var = c) { tablecolumn(key = nome, label = NOME) { … @c.nome … } }`.
  O corpo de cada coluna é avaliado uma vez por linha (no eval, já na ordem do `sort`), e
  qualquer nó serve; sem corpo, a célula é o texto do campo. `width`/`hidden` da coluna valem
  inline ou pela `class`, inclusive em `@media`. `align` vale para o corpo também. `sort_key`
  ordena por outro campo (a coluna mostra `"1.2 GB"`, ordena por `size_bytes`); sem `key` nem
  `sort_key`, a coluna não ordena. `row_key` escolhe o campo que identifica a linha para
  `value`/`onSelect`.
- **`header_class` / `row_class`.** A faixa do cabeçalho e cada linha são pintadas pela grade
  de ponta a ponta (`background`, `border-radius`, `:hover` da linha, e `border-color`/
  `border-width` como o fio sob a linha); o `padding` da classe vale para a **linha** (à
  esquerda só na primeira coluna, à direita só na última) e `spacing` é o vão entre colunas;
  `color`/`size`/`bold` estilizam os rótulos e as células sem corpo. O clique de seleção é da
  linha — um botão dentro de uma célula continua sendo dele.
- **Cabeçalho fixo.** Num `<tableview>` decorado (com `<tablecolumn>` ou uma das classes) e com
  `height`, o cabeçalho fica preso no topo enquanto o corpo rola, e um clique nele não vaza
  para a linha que passa por baixo.
- **"Sem linhas".** Os filhos do `<tableview>` que não são `<tablecolumn>` aparecem sob o
  cabeçalho quando a lista está vazia — o "carregando" e o "nenhum item".
- Aditivo: um `<tableview>` sem `<tablecolumn>` e sem as classes desenha exatamente como
  antes. Exemplo: `examples/gvb/tabela_colunas`.

## glacier-ui 0.120.0 — 2026-10-08

- **`@glacier_window_maximized`: a janela sabe se está maximizada.** O `window:maximize` só
  alterna, e nada no contexto dizia o estado atual — uma titlebar custom ficava com o mesmo
  "▢" maximizada ou não. O daemon agora consulta `window::is_maximized` ao abrir cada janela
  e a cada resize, e publica `"true"`/`"false"` sob `glacier_window_maximized`
  (`daemon::WINDOW_MAXIMIZED_KEY`) no motor da janela — só quando muda, então arrastar o
  canto não reavalia nada. Vale também quando quem maximizou foi a WM (Super+↑, snap).
  Aditivo. Exemplo: `examples/gvb/titlebar_maximizar`.

## glacier-ui 0.119.1 — 2026-10-07

- **Corrigido: o submit de um `<form>` com `rules` dentro de um componente importado era
  descartado em silêncio.** O `scope` do formulário leva o componente em cujo template ele
  foi escrito (`filho::cad`). Um componente só de template não tem comportamento registrado
  — os handlers são os da TELA que o importa —, e o caminho validado do `UiSubmit` entregava
  o envio direto a esse dono, que `run_on_owner` não achava: nem `on_form_submit` nem
  `on_validation_error` rodavam, e o botão "não fazia nada". Sem `rules` o envio já caía na
  tela dona (`route_to_owner`); agora o caminho validado faz o mesmo. Achado no
  `rustploy-gui` (Adicionar variável de projeto). Teste novo:
  `validated_form_in_imported_component_reaches_the_screen`.

## glacier-ui 0.119.0 — 2026-10-05

- **O `app(...)` declara mais do `GlacierDaemon`.** `antialiasing = false`,
  `toast_period = 250` e `reload_period = 500` (ms), `application_id = meu-app`
  (Linux; as filhas também) e `font = Inter` (a fonte padrão de todas as janelas),
  mais `font(src = "assets/fonts/Inter.ttf", family = Inter)` no `resources` do `app`
  — o arquivo é lido pela fonte de assets, então vale também num binário com
  `.assets(…)`. O builder (`.antialiasing(…)`, `.toast_period(…)`, `.default_font(…)`)
  continua vencendo o markup. `font` fora do `resources` do `app`, `font` sem `src`
  e período que não seja inteiro positivo são erro de parse.

- **`l"""…"""`: string de linhas no `.gvb`.** Um texto em que a quebra de linha é
  conteúdo (um YAML num `placeholder`, um JSON) não tinha forma própria: `"…"` não
  aceita recuo e `"""` dobra as linhas num espaço. O `l"""` mantém as quebras e
  remove o recuo comum; o `@nome` continua interpolando (o `l` é de *linhas*, não de
  *raw*). Aditivo — nada do que já funcionava muda. A extensão do VS Code ganha o
  realce e o parser sombra do `l"""`. Ver `rascunhos/MARKUP.md`.
- **Extensão do VS Code: o `src` de `screen(name = …, src = "…")` vira link.** O `src` da
  `screen` declarada num `app(...)` aponta o template da tela, mas a extensão só conhecia o
  `icon` dela, então Ctrl+clique/F12 não abriam `log_window.gvb` & cia. `PATH_ATTRS.Screen`
  passa a incluir o `src` (só ele, como em `parse_screen_decl`).

## glacier-ui 0.118.0 — 2026-10-05

- **`open_window` aceita `decorations`.** `open_window{ component = "log", size = "900 560",
  decorations = false }` abre a janela sem a moldura do sistema (titlebar própria com
  `window:drag`/`window:close`); em Rust, `WindowSpec::decorations(bool)`. A moldura de uma
  janela filha deixa de depender de um `.child_window(…)` em Rust, e vale para a webview
  também.

---

## glacier-ui 0.117.2 — 2026-10-05

- **As telas do app só são registradas quando viram a ativa.** `register_app`
  registrava todas no boot, e o `init` do `script` de cada uma rodava no motor da
  janela principal — inclusive o das telas que só existem para serem abertas em outra
  janela. Agora entra já só a `initial`; as outras esperam a primeira navegação (ou o
  `open_window`). Um componente declarado no `resources` de uma tela existe, portanto,
  a partir do momento em que a tela é registrada.
- **O `title` do manifesto vale numa tela com `src` (e numa tela sem corpo).** Antes
  era ignorado em silêncio e valia o do arquivo; agora o do manifesto vence, inclusive
  depois do hot-reload do arquivo da tela.

---

## glacier-ui 0.117.1 — 2026-10-05

- **Janela aberta numa tela do app registra só essa tela.** `open_window("tela", …)`
  carregava o manifesto inteiro no motor novo — inclusive o `script` (e o `init`) da
  tela principal, que então rodava de novo na janela filha (conectar um stream, ler o
  `storage`…). Agora a filha carrega as declarações globais e a tela pedida
  (`GlacierUI::register_app_screen`); uma tela servida por `impl Component` ainda
  roda o `.main`. O hot-reload da filha também fica restrito a essa tela.

---

## glacier-ui 0.117.0 · CLI 0.6.2 · vscode-gv 0.21.1 — 2026-10-05

### Quebras

- **O app é a raiz do arquivo, e as telas são filhos dele.** Um arquivo com raiz
  `app(...)` declara o aplicativo (`id`, `single_instance`, `remember_geometry`, a
  janela principal — `size`, `min_size`, `max_size`, `fixed_size`, `resizable`,
  `decorations`, `icon` —, a `tray` e o `resources` global) e as `screen(name = …,
  initial = true, title = …, src = …)` dele: inline, por arquivo (`src`) ou sem
  corpo, servida por um `impl Component` (o `.main` registra o componente com o
  nome da tela; sem registro o app não sobe). Os componentes do `resources` do
  `app` valem em todas as telas. Ver `docs/PLANO_APP_TELAS.md` e `docs/DAEMON.md`.
  **Migração:** `app` e `tray` dentro do `resources` de uma tela agora são erro de
  parse ("só na raiz app"). Mova-os para um `app(...)` na raiz, ponha a tela dentro
  dele, e leve para o `app` o `size`/`icon`/… que estava no `screen`. O `glacier
  new` (presets `completo` e `janelas`) já gera a forma nova.
- **`GlacierDaemon::main` não desliga mais o `app`/`tray`.** O `.main(|motor| …)`
  roda **depois** do manifesto (`main_template` ou o `views/app.*` padrão, quando
  é um manifesto) em vez de substituí-lo; `.main_template` não substitui mais o
  `.main`.
- **`WindowSource` ganhou a variante `AppScreen`** (`#[non_exhaustive]` não existia):
  um `match` exaustivo sobre ela precisa de um braço novo.

- **`.gvb`: os atributos saem das chaves e vão para parênteses.** A forma agora é
  `tag(atributo = valor, outro = valor) { filhos }`: os parênteses
  descrevem a tag, as chaves só trazem os filhos (e não existem sem eles). Os
  atributos se separam por **vírgula** (a última é opcional) e a quebra de linha
  não significa nada. Valor com espaço, vírgula, `(`, `)` ou `//` pede aspas.
  **O texto é atributo, sempre**: `content` no `<text>` e `text` no `<button>`;
  o texto solto depois do cabeçalho (`tag(…) "texto"`), depois das chaves
  (`tag { … } "texto"`) e dentro delas deixam de existir. Um `"""` em valor
  colapsa o espaço em branco, como a prosa do `.gva`. Só o corpo cru de
  `script`/`style` segue solto, depois do cabeçalho. No `each`, os
  atributos vão depois da variável: `each @itens as i(fallback = Vazio) { … }`.
  O que a grafia antiga escrevia (`nome: valor` entre chaves) é erro, com a dica.
- **`.gvb` e `.gva`: a ligação leva `:` no nome do atributo.** `value = progresso`
  era o texto "progresso" **e** o nome de uma chave, conforme o widget — e
  `value = @progresso` fazia o `progressbar` procurar uma chave chamada "42", sem
  erro algum. Agora o nome de chave se escreve `:value = progresso`
  (`<progressbar :value="progresso" />` no `.gva`), o valor segue sendo
  `@progresso`, e o texto é só texto. Antes de ler o XML, o motor troca `:value` por
  `bind_value` (o roxmltree apagaria o `:`), então são dois atributos de nome
  diferente, e a validação os distingue: no `.gvb`, um atributo de ligação sem o
  `:` é **erro**; no `.gva`, um **aviso** com a linha (a lista do que é ligação
  está em `src/bindings.rs`). `on_*` não leva marca. Todos os exemplos e presets
  foram migrados; `gvb_check --xml-lenient` lê o `.gvb` antigo.
- **Exemplos e presets: o estilo saiu do markup.** `width`, `height`, `size`,
  `color`, `bold`, `padding`, `spacing`, `align_x/y`, `background` e `border_*`
  escritos inline em `text`, `column`, `row`, `container`, `scrollable`, `button`,
  `input`, `groupbox`, `card`, `frame`, `form`, `grid`, `flow`, `space`, `slider` e
  `progressbar` viraram uma classe no `.gss` (o inline em exemplos `.gva` e `.gvb`
  caiu de ~1440 atributos para os que ficam de propósito: medidas com significado
  de widget — `spinbox width`, `colorwheel size`, gráficos —, `screen size` e valores
  dirigidos por dado). As classes novas têm nome provisório (`texto`, `coluna_2`…);
  as telas não ficam necessariamente idênticas. Os `.gss` criados dizem isso no topo.
- **Correção nos exemplos: `align` em `column`/`row` não fazia nada.** O motor só
  lê `align` no `<popover>`; o alinhamento dos filhos de uma `column` é `align_x`, e
  o de uma `row` é `align_y` (e `align_x`/`align_y` já são propriedades do `.gss`).
  74 usos nos exemplos e presets foram trocados e movidos para o `.gss`, e o
  `.center { align: Center }` do `contador_macro`, que o motor ignorava com aviso,
  virou `align_x`.
- **`for-each` é uma ligação**: o atributo lê o NOME da chave com a lista, então
  agora leva o `:` (`:for-each = tarefas` / `:for-each="tarefas"`), em qualquer tag.
- **Exemplo novo `gvb_template_if_for`**: `<template>` explícito com `if`/`else`,
  com `for-each` e com um `if` dentro do corpo da repetição.
- **`GlacierDaemon`: o mínimo de Rust, documentado.** Nova página `docs/DAEMON.md` (e a
  seção "O `main.rs`: o mínimo de Rust" do `AGENTS.md` dos projetos gerados) com
  **todas** as chamadas do builder e do `.main(|motor| …)` e a forma de cada uma no
  markup — `<screen title size…>`, `<app>`, `<tray>`, `<link rel="stylesheet|import|data">`,
  `<script>` com `init()`. Os exemplos `.gva` e `.gvb` foram enxugados: as telas só
  de markup viraram `GlacierDaemon::new().main_template("…").run()`; nas demais,
  `.title`/`.main_size` foram para o `<screen>`, `load_stylesheet` virou `<link>` e o
  `define_data` do `spinbox`/`timepicker`, um `<script>` com `init()`. `toasts` e
  `lista_reordenavel` ganharam a raiz `<screen>`, e o `navegacao_luau` importa o
  `dashboard` por `<link rel="import">`. A `bandeja` virou markup puro (`<tray>` e
  `<script>` com `notify` no `painel`), e a `navegacao` também (imports, `init()` e
  `on_change="user_name"`, sem os três componentes Rust). `sqlite_crud` e
  `onda10_luau` ficam com `.lua_extension`/`.font_named` + `.main_template`. Ficam em
  Rust o que o markup não expressa (`impl Component` com lógica, `.style`,
  `.assets`, `define_data` com valor vindo de Rust).
- **`.gvb`: marcador sem valor.** `prop(component, name = linha)` e
  `template(else)` valem como `component=""` / `else=""`; o `gvb_convert` os escreve
  assim e os 21 usos dos exemplos foram trocados.
- **Exemplos em `.gvb` rodam sozinhos**: cada `examples/gvb/<nome>/` ganhou o
  `main.rs` do gêmeo `.gva` (caminhos para `.gvb`) e um `[[example]]` no
  `Cargo.toml` — `cargo run --example gvb_<nome>`. O `gvb_inline_script` é novo.
- **Extensão do VS Code 0.21.0** (a 0.20.6 não lê a sintaxe nova do `.gvb`: perde os atributos da primeira linha de `tag(…)` e acusa "precisa da prop" que está lá). O realce conhece o `:` de ligação (nas duas grafias), e
  o Ctrl+clique/link de `:atributo="chave"` leva à chave mesmo quando o atributo
  não está na lista de nomes conhecidos; o `gvb-shadow.js` lê `tag(…)`, `:nome` e
  `each … as v(…)`.
- **Correção nos exemplos:** o `<dial>` readonly de `onda7`/`onda7_luau` recebia
  `value="{brilho}"` (o valor, e o widget procurava uma chave chamada "73");
  agora liga a `brilho`.
  - **Migrar:** `button { text: Salvar on_click: salvar }` →
    `button(text = Salvar, on_click = salvar)`; `column { spacing: 8 … }` →
    `column(spacing = 8) { … }`; `text "oi" { class: nota }` →
    `text(class = nota, content = "oi")`; `button "Ok" { on_click: ok }` →
    `button(on_click = ok, text = "Ok")`; `script { src: "x.luau" }` → `script(src = "x.luau")`.
  - Os `.gvb` do repositório (exemplos, templates do CLI, `rascunhos/`) foram
    migrados e dão o mesmo XML de antes; o `gvb_convert` emite a grafia nova; a
    gramática e o `gvb-shadow.js` da extensão do VS Code foram atualizados.

### Adicionado

- `GlacierUI::register_app`, `check_app_screens`, `is_app_screen`, `app_window`,
  `main_window_meta` e `parse_app_manifest`; os tipos `AppManifest`, `ScreenDecl` e
  `ScreenSource`; `AppMeta::window`.
- `open_window("tela", { size = "420 300", title = …, data = … })` em Luau abre
  uma **tela do app** em outra janela (a nova janela carrega o manifesto e herda o
  `icon` do app). `size` aceita o par do markup.
- Hot-reload do manifesto: re-registra todas as telas inline, mantendo a tela
  ativa e o histórico.
- `gvb_convert` entende a raiz `app`.
- Exemplo `gvb_app_telas`; exemplos `bandeja` migrados.

---

## glacier-ui 0.116.0 · CLI 0.6.1 · vscode-gv 0.20.6 — 2026-10-04

- **No `.gvb`, o texto vale antes e depois do bloco.** `text "oi" { class: nota }` e
  `text { class: nota } "oi"` (e as duas com `"""…"""`, e `script { lang: python }
  """…"""`) dão a mesma árvore; a linha em branco entre os atributos e os filhos
  continua opcional. Só vale sem filhos, e um segundo texto no mesmo elemento é
  erro. A forma que a documentação escreve é a do texto primeiro.
- **Correção:** o corpo cru de um `script`/`style` não ganha mais uma quebra de
  linha no começo quando os atributos vêm depois do corpo.
- **Exemplos reorganizados:** `examples/gva/<nome>/` (os exemplos de sempre, agora
  com `.gva`) e `examples/gvb/<nome>/` (as traduções); o `gvb/` da raiz sumiu. Os
  caminhos em `Cargo.toml`, testes e docs foram atualizados, e `tests/exemplos_gv.rs`
  passa a varrer `.gv`, `.gva` e `.gvb`. Novo `examples/README.md`.
- **vscode-gv 0.20.6:** o texto depois do bloco também liga links e F12; o
  realce de `script { … } """` pinta o corpo.

---

## glacier-ui 0.115.0 · CLI 0.6.0 · vscode-gv 0.20.5 — 2026-10-04

- **O markup ganha uma segunda grafia: o `.gvb` (blocos).** `tag { atributo: valor }`,
  sem tag de fechamento, com `@chave` para dado (`value: preco` é o nome da
  chave, `selected: @aba` é o valor dela), texto como corpo
  (`text "Olá" { class: titulo }`), `script """…"""`/`style """…"""` com o corpo cru,
  comentários `//` e `/* */`, e `if`/`else if`/`else`/`each` no lugar do
  `<template if>`/`<foreach>`. Classe e id são atributos comuns (`class:`,
  `id:`): não existe `tag.classe`. **A semântica não muda**: o `.gvb` é
  dessugarado para o XML do `.gva` na leitura (`asset_source::read_markup`),
  preservando a contagem de linhas — o `line` de um erro é o do `.gvb`. Novos
  módulos `gvb` (o dessugarador) e `gva` (o ponto de entrada do XML).
  A especificação está em `rascunhos/MARKUP.md`.
- **`.gva` é o nome do formato XML; `.gv` é o legado.** Um `.gv` abre e é tratado
  como `.gva`, sem mudar nada. O template principal padrão do `GlacierDaemon`
  passa a procurar `views/app.gva`, `.gvb` e `.gv` (e as mesmas três na raiz).
- **`gvb/`**: os 92 exemplos e templates traduzidos para `.gvb`, cada um conferido
  contra o `.gv` original (árvore a árvore). Ferramentas novas em `examples/`:
  `gvb_convert` (`.gv` → `.gvb` com conferência), `gvb_check` (`--load` registra
  arquivos pelo carregador real) e `gvb_run` (abre um template numa janela).
- **CLI 0.6.0: os presets geram `.gvb`.** Os 28 templates dos 10 presets foram
  convertidos; `main.rs`, READMEs e Makefiles apontam para `.gvb`. O
  `AGENTS.md` do projeto gerado ensina as duas grafias (seção nova *As duas
  grafias*), com a mesma tela nas duas, as regras e as armadilhas do `.gvb`.
  **Um projeto gerado por esta CLI exige o motor 0.115 ou mais novo.**
- **vscode-gv 0.20.5:** `.gva`/`.gv`/`.gvb`; links, F12 e diagnósticos também no
  `.gvb`; gramática de Luau embutida (o VS Code não traz uma) para o corpo de
  `script`; `script`/`style` com `"""` pintados; a aspa dupla do `.gvb` é decidida
  pelo contexto (`"""` fecha com `"""`).

---

## glacier-ui 0.114.1 — 2026-10-03

- **Instância única no macOS/BSD decide o dono por `flock`.** Fora do Linux o
  socket é um arquivo, que sobrevive ao processo. Agora a decisão de quem é o
  dono é de um `flock` num arquivo `.lock` à parte (o SO o solta na morte do
  processo, inclusive `kill -9`); quem o ganha apaga o `.sock` sobrado e cria o
  seu. Some a corrida entre duas instâncias limpando ao mesmo tempo, e o nome
  deixa de depender de `$UID` (usa `$USER`). Usa `File::try_lock`, da std:
  exige Rust 1.89. Linux e Windows não mudam.

---

## glacier-ui 0.114.0 — 2026-10-03

- **A instância única deixa de usar TCP em loopback.** `single_instance` agora
  usa a primitiva nativa de cada sistema, escolhida com `cfg(...)`: socket Unix
  (abstrato no Linux, arquivo em `temp_dir()` nos demais Unix) e mutex nomeado
  `Local\...` no Windows, com um named pipe para avisar a instância já aberta.
  Some a colisão com outro processo escutando a mesma porta. Android e web
  seguem sem trava. A API pública não muda. No Windows, `windows-sys` passa a
  ser dependência fixa (antes só com a feature `tray`).

---

## glacier-ui 0.113.1 · CLI 0.5.25 — 2026-10-03

- **O `rfd` deixa de impedir a build para Android.** Ele não tem backend lá (12
  erros de compilação) e agora é dependência só fora do Android e da web. No
  Android `open_file`, `open_files`, `save_file` e `pick_folder` compilam e
  respondem "cancelado" com um aviso no logcat, como já faziam na web — não abrem
  diálogo nenhum até haver um Storage Access Framework por JNI. Desktop e web
  não mudam.
- **CLI:** o `ANDROID_TODO.md` do preset `android` reflete isso (o `notify-rust`
  compila no Android, mas não funciona).

---

## glacier-ui 0.113.0 · CLI 0.5.24 — 2026-10-02

- **A inicialização do Android fica dentro do motor.** Nova feature `android` e a
  macro `glacier_ui::android_main!(run)`: o app declara uma linha no `lib.rs` e o
  MESMO `run()` serve ao desktop e ao celular. A macro gera o `android_main`,
  entrega o `AndroidApp` ao `iced_winit`, liga o logcat (tag = nome do crate) e
  loga o `Err` de `run`. A feature liga o backend `NativeActivity` do winit e
  embute uma fonte; no desktop não muda nada (as dependências são só do alvo
  `android`). Sem ela, compilar para Android dá um `compile_error!` que diz o que
  fazer. **O `[patch.crates-io]` do fork `antoniofernandodj/iced_winit` continua no
  `Cargo.toml` do app**: um `[patch]` só vale na raiz, o motor não consegue
  trazê-lo. O motor ainda não compila para Android por outros motivos (`rfd`) — ver
  o `ANDROID_TODO.md` do preset.
- **CLI:** o preset `android` usa `glacier-ui = { features = ["android"] }` e
  `glacier_ui::android_main!(run)`; sai do `lib.rs` o `android_main` escrito à mão.

---

## CLI 0.5.23 — 2026-10-02

- **Preset `android`: o `iced_winit` com suporte a Android vem de um fork em git**
  ([`antoniofernandodj/iced_winit`](https://github.com/antoniofernandodj/iced_winit),
  tag `0.14.1-android`), em vez de uma cópia de ~150 KB em `patches/iced_winit`. O
  fork mantém o nome do pacote `iced_winit` — o `[patch.crates-io]` só troca um
  crate por outro de mesmo nome, então um `glacier_winit` publicado não serviria.
  A primeira build do projeto passa a precisar de rede para baixá-lo.

---

## CLI 0.5.22 — 2026-10-02

- **Preset `android` (experimental).** `glacier new meu-app -p android` cria o app
  mínimo rodando no desktop e no celular, com `Makefile` (Linux) e `fazer.bat`
  (Windows) que preparam a máquina (`setup`: Java 17, Android SDK/NDK, alvos Rust,
  `cargo-apk`) e geram o APK (`doctor`, `build`, `release`, `install`, `launch`,
  `logcat`, emulador). Leva o `iced_winit` 0.14.1 com o patch de Android em
  `patches/iced_winit` e um `ANDROID_TODO.md` com o que do motor ainda não
  funciona lá (`open_window` como pilha de telas, `rfd`, IME, storage…).
  **O motor ainda não compila para Android** (o `rfd` não tem backend lá): o preset
  entrega o caminho de build, e o APK não foi testado num aparelho.

---

## glacier-ui 0.112.0 — 2026-10-02

- **`navigate_to=` / `navigate_back` do markup agora rodam `on_leave`/`on_enter` e
  fecham os streams `scope = "screen"`**, como o `navigate()` do script. Na 0.111.0
  só a navegação pedida pelo script passava pelos ganchos: um botão com
  `navigate_to=` trocava a tela e deixava os streams da tela antiga abertos.
  Só `GlacierUI::navigate_to` chamado direto pelo app Rust continua sem ganchos.

---

## glacier-ui 0.111.0 — 2026-10-02

- **Ganchos `on_enter()` / `on_leave()` de tela** (Luau e `Component::on_enter`/
  `on_leave`). Rodam na navegação pedida por componentes (`navigate`/
  `navigate_back`): `on_leave` na tela que sai (ainda atual), depois a troca,
  depois `on_enter` na que chega. Não rodam para a tela inicial (vale o `init()`),
  nem quando se navega para a tela já ativa, nem em `GlacierUI::navigate_to`
  chamado direto pelo app Rust. Um `navigate()` dentro de um gancho é ignorado.
- **`sse`/`websocket` com `scope = "screen"`.** O motor fecha o stream ao sair da
  tela dona, depois do `on_leave`, entregando o `on_close`. `scope = "window"`
  (o padrão) mantém o comportamento anterior: vive até a janela fechar. Abra os
  streams de tela em `on_enter`.
- Exemplos `ciclo_vida_luau` e `ciclo_vida_rust`, com um servidor SSE + WebSocket
  real numa thread (`tests/ciclo_vida_servidor.rs` o exercita).

---

## glacier-ui 0.110.0 — 2026-10-02

- **Novo gancho `on_destroy()` (Luau) / `Component::on_destroy`.** Roda uma vez
  quando a janela é fechada de verdade (janelas filhas, ou a principal sem
  bandeja — recolher para a bandeja não conta, o motor segue vivo). Serve para
  `conn:close()` em `sse`/`websocket`, limpar estado, ou um `fetch` de despedida.
  Só vale a tela atual da janela; mudanças em `ctx` não são mais desenhadas.
  Os streams já caíam sozinhos ao soltar o motor; o gancho dá a saída explícita.
- **`conn:close()` num `sse` agora dispara `on_close`.** Antes o stream era
  derrubado sem emitir `Closed`: o `on_close` nunca rodava e o registro do
  stream (com as refs dos handlers) ficava retido. WebSocket já se comportava assim.

---

## glacier-ui 0.109.1 — 2026-10-01

- **Sobre a barra de rolagem do `<textarea>` o cursor do mouse é a seta padrão.**
  Na 0.109.0 ela herdava o cursor de texto (I-beam) do campo inteiro, o que
  sugeria "dá para selecionar aqui" sobre algo que se arrasta. Vale também
  durante o arrasto do thumb, com o mouse fora da trilha.

---

## glacier-ui 0.109.0 — 2026-10-01

- **O `<textarea>` ganhou barra de rolagem.** O `text_editor` do iced não desenha
  barra e não expõe a posição de rolagem do `Content` (o buffer do cosmic-text é
  privado), então um wrapper por fora não tinha como posicionar o thumb. O motor
  passa a usar um widget próprio, `textarea::TextArea` (`src/textarea.rs`), que é
  o `text_editor` do `iced_widget` 0.14.2 copiado com o `Content` apoiado no
  editor concreto (`iced_graphics::text::Editor`) — cujo `buffer()` dá o
  `scroll()` e as linhas já quebradas. Teclas, mouse, IME e seleção são os do
  iced; o cursor continua acompanhando a digitação.
  - Arrastar o thumb e clicar na trilha (rola uma página). A roda e o teclado
    seguem iguais. A barra só aparece quando o texto não cabe, e a largura dela é
    reservada à direita do texto (nada passa por baixo).
  - O tamanho do thumb conta linhas **visuais** (as quebradas por wrap contam
    cada uma). O cosmic só formata as linhas que já passaram pela janela; as
    demais entram pela média das formatadas — num log de linhas parecidas o thumb
    é praticamente exato desde o início, e em texto muito irregular se refina
    conforme se rola.
  - O `<TextInput>` de uma linha usa o mesmo widget com a barra desligada
    (`.scrollbar(false)`).
- **Quebra (API Rust):** `widget::EditorMap` agora é
  `HashMap<String, textarea::Content>` — antes `text_editor::Content`. O
  `Content` novo tem os mesmos métodos (`new`, `with_text`, `perform`, `text`,
  `selection`, `cursor`, `move_to`, `line_count`, `line`/`lines`…) e reusa os
  `Action`/`Edit`/`Motion` do iced, então troca-se só o caminho do tipo. Quem só
  usa o markup não muda nada.

---

## glacier-ui 0.108.2 · CLI 0.5.21 · vscode-gv 0.19.12 — 2026-09-16

- **Os caminhos de asset que faltavam no `PATH_ATTRS` da extensão.** Eram
  quatro, e nenhum tinha Ctrl+clique: `<tray icon>` e `<screen icon>` (os dois
  lidos pela fonte de assets, nas três grafias `icon`/`icone`/`ícone`),
  `<Avatar src>` e `<ToolButton icon_src>` (caminho escrito na tag de um
  builtin, que lá dentro vira o `source` de um `<Image>`/`<Svg>`). Um ícone que
  o motor não acha não é erro: avisa no stderr e some — a bandeja nem sobe —,
  e o link é o que torna isso visível antes de rodar.
  - **Dois `icon=` ficaram de fora, de propósito**, e o comentário ao lado da
    tabela diz por quê: o `<dialog icon="warning">` é palavra-chave
    (`information`/`warning`/`error`/`question`/`none`) e o `<ToolButton
    icon="✂">` é o glifo — o caminho dele é o `icon_src`. É a armadilha do
    "atributo que não é o que parece" do `PRIMITIVAS.md`, e linkar os dois
    abriria um arquivo inexistente ou um homônimo.
  - A seção do `<Screen>` na referência passou a dizer que o `icon` dela é
    caminho, e que é outro atributo que o da `<tray>`.
- **Caminho relativo passa a ser resolvido também contra a raiz do projeto**, e
  não só contra a pasta do `.gv` e a raiz do workspace. A fonte de assets do
  motor tem como raiz a pasta de onde o app roda — a que tem o `views/` —, e
  um caminho escrito a partir dela (`views/assets/icone.png`) não resolvia
  contra nenhuma das duas quando o `.gv` não estava na raiz do workspace: um
  template do `glacier new` aberto dentro deste repo, ou um app numa pasta de
  um monorepo. A `projectRoots` sobe do arquivo procurando um `views/` ou um
  `Cargo.toml` e entrega os candidatos do mais próximo ao mais distante. No
  `templates/janelas/views/painel.gv` daqui isso acendeu, além do ícone, o
  `views/styles/app.gss` e o `views/styles/theme.json`, quebrados pelo mesmo
  motivo.
- **`<item>`, `<separator>` (`<separador>`) e o `<check>` da bandeja** foram
  para o `NATIVE_TAGS`. Sem isso a extensão os tomava por componente do app,
  não achava arquivo nenhum e o Ctrl+clique/F12 neles não ia a lugar nenhum —
  e os dois primeiros ainda ganhavam um `</item>` ao se digitar o `>`, agora
  que entraram no `VOID_TAGS`. O `<check>` ia parar na seção do `<Checkbox>`,
  de quem é apelido; uma `trayRanges` desfaz o engano, e dentro de uma
  `<tray>` os três apontam para a seção da `<tray>`.
- **`tray:open`, `tray:quit` e `notifications:toggle`** passaram a ser
  reconhecidas como ações do runner: o Ctrl+clique e o F12 nelas abrem a seção
  nova **"Ações da bandeja"** da referência embutida, em vez de procurarem uma
  função `tray` que não existe.
  - A lista é **fechada**, e isso é a parte que importa: `TRAY_ACTIONS` casa o
    valor inteiro, não o prefixo `tray:`. Qualquer outro `tray:algo` desce ao
    script da tela principal como `tray(algo, value)` — como o `Daemon::on_tray`
    faz —, então continua linkando para o handler de verdade.
- A referência embutida ganhou a seção com as três ações, o que
  `{__notifications}` é (a chave que o runner interpola, e que não mora no
  contexto de motor nenhum) e o exemplo com o item que chama uma função do app.
  Um teste novo em `tests/extensao_doc.rs` lê o `TRAY_ACTIONS` do
  `extension.js` e falha se uma ação não aparecer nessa seção.
- **Realce para o `.gvb`, o markup de blocos que está em `rascunhos/`.** É uma
  gramática TextMate nova (`syntaxes/glacier-view-block.tmLanguage.json`) e uma
  linguagem própria (`glacier-view-block`), sem tocar no `extension.js`: o
  Ctrl+clique e o go-to-definition seguem só no `.gv`. O que ela distingue por
  cor é o que o `.gv` não tem como distinguir: **nome de chave contra valor**
  (`items: abas` e `items: @abas`), além de tag, classe (`.nota`, a mesma
  grafia do seletor no `.gss`), propriedade, ação, condicional e os dois
  comentários, `//` e `/* … */`.
  - A regra do elemento começa em `^\s*` e a de `if`/`else` começa na coluna da
    palavra; como o TextMate escolhe o casamento **mais à esquerda** antes de
    olhar a ordem das regras, um `if @aba == "x" {` seria pintado como um
    elemento chamado `if`. Uma negativa de palavra-chave no começo da regra é o
    que evita isso.
  - Um `language-configuration-block.json` dá o `Ctrl+/` com `//`, o
    `Shift+Alt+A` com `/* … */` e o par de chaves. No `Makefile` da extensão a
    dependência do `.vsix` virou `language-configuration*.json`, senão o pacote
    não se reconstruiria quando ele mudasse.
- **O motor não mudou nesta versão.** `glacier-ui` sobe de patch sem diferença
  em `src/` — o que entrou foi o teste de `tests/extensao_doc.rs` — e a CLI
  sobe porque é ela que leva a extensão dentro do `.crate` (`make
  sync-extensions`).

---

## CLI 0.5.20 — 2026-09-16

- `glacier serve wasm --watch`: varre `src/`, `views/`, `web/` e o `Cargo.toml`,
  recompila a cada mudança e faz a página aberta se recarregar. No navegador não
  existe hot-reload (o `.gv` está dentro do `.wasm`, pelo `embed_assets!`), e
  este é o ciclo mais curto que o alvo web permite.
  - Varredura por **CRC do conteúdo**, não por `mtime`: o teste da impressão
    pegou dois salvamentos do mesmo tamanho caindo na mesma marca de tempo, que
    é o que aconteceria num filesystem de granularidade de 1 s. O `crc32` do
    `vsix` passou a ser compartilhado.
  - Cada build é montada em `target/glacier-web-next/` e só depois toma o lugar
    de `target/glacier-web/`, com o `RwLock` fechado durante a troca. Um erro de
    compilação deixa a página aberta funcionando com a build anterior, e um
    pedido que caia no meio da troca não lê um `.wasm` truncado.
  - Mudança só em `web/` não recompila: a página é cópia.
  - A recarga é um `<script>` injetado na `index.html` **servida** (antes do
    `</body>`), que consulta `/__glacier/recarregar` a cada meio segundo. O
    arquivo do projeto não é tocado, e sem `--watch` nem a rota nem o script
    existem.
- `Estilo` virou `Copy`, para a thread do vigia levar uma cópia.

O motor não mudou nesta release: `glacier-ui` segue na **0.108.1**.

---

## CLI 0.5.19 — 2026-09-16

- `glacier serve wasm` confere a versão do `wasm-bindgen` **antes** de compilar.
  Ela era conferida depois, e um projeto novo — que resolve a versão mais recente
  do crate, não a do checkout do motor — só descobria o desencontro depois de
  seis minutos de build. Num projeto recém-criado ainda não há `Cargo.lock`:
  o comando gera um com `cargo generate-lockfile`, que resolve as versões sem
  compilar nada.
- A mensagem desse erro passa a sugerir `cargo binstall wasm-bindgen-cli@<versão>`
  (baixa o binário pronto) antes do `cargo install`, que recompila.
- `Cargo.lock` do repositório: família `wasm-bindgen` em 0.2.128 (com `js-sys`
  0.3.105 e `web-sys` 0.3.105), a mesma que um projeto novo resolve — assim o
  `make web-contador` daqui e um `glacier new` pedem o mesmo binário.
- O preset `wasm32` passa a trazer a imagem de produção: `Dockerfile` de dois
  estágios, `docker/nginx.conf` e `.dockerignore`. O estágio de build é um
  `rust:1-slim` que instala o `wasm-bindgen-cli` na versão do `Cargo.lock` do
  projeto (a mesma conferência do `serve wasm`); o de produção é um
  `nginx:alpine-slim` que recebe **só** a página, o `app.js` e o `app_bg.wasm`.
  O `.wasm` sai sem as seções de nome e de produtor e é gravado **apenas** em
  `.gz`, com `gzip_static always` + `gunzip on` — um terço do peso na imagem sem
  resposta quebrada para quem não aceita gzip. O `Cache-Control: no-cache` é
  pelo mesmo motivo do `no-store` do servidor de desenvolvimento: os nomes dos
  artefatos são fixos, e sem revalidar o navegador serviria o `.wasm` de antes
  do deploy.
- `scaffold`: `Dockerfile` (sem extensão) e `.conf` entram na lista de arquivos
  que passam pela substituição de marcadores. Sem isso o `Dockerfile` do projeto
  sairia com `{{nome_projeto}}.wasm` literal no caminho — um `docker build` que
  só falha na máquina de quem criou o projeto.

O motor não mudou nesta release: `glacier-ui` segue na **0.108.1**, e é a versão
que os projetos gerados pedem (`glacier-ui = "0.108"`).

---

## glacier-ui 0.108.1 · CLI 0.5.18 · vscode-gv 0.19.11 — 2026-09-15

- **Validação do `<form>`:** as `rules` passam a ser lidas da árvore avaliada
  **sob demanda**. Antes vinham só do cache, e a árvore fora dele — o
  `reevaluate_all` mantém avaliada só a tela atual e as fixadas, e o
  `sync_eval_cache` descarta tudo quando muda folha de estilo, `@media` ou
  markup recarregado — parecia um formulário sem regra nenhuma: o submit ia
  para `on_form_submit` sem validar e o `<button type="reset">` não limpava os
  `erro_<campo>`, os dois em silêncio.
- Os três testes da validação declarada montavam o `UiSubmit` com
  `scope="vform::cad"`, que clique nenhum produz: num `<form>` declarado na
  própria tela o dono vem vazio (`"::cad"`), e o `dispatch` cobre isso caindo
  para a tela atual. Agora eles leem o `scope` e as ações da árvore avaliada,
  como o botão de submit faz.
- Testes que tinham ficado para trás: a dica do `<screen>` em snake_case
  (`min_size`), e o `tests/exemplos_gv.rs` passou a ignorar `<script src>`
  comentado e a substituir todos os marcadores dos presets da CLI. A suíte
  fechou em 622 testes, 0 falhas.

### CLI 0.5.18 · vscode-gv 0.19.11

- A referência da extensão ganhou as seções de `<app>`, `<tray>` (com `<item>`,
  `<check>` e `<separator>`) e `<render>`: o Ctrl+Clique nessas tags caía na
  linha 1 do arquivo, sem erro e sem aviso. E os atributos do `<screen>` estão
  em dia (`min_size`, `max_size`, `fixed_size`, `decorations`, `icon`).
- A CLI embute a extensão, então ela sobe junto para levar o documento novo.

---

## glacier-ui 0.108.0 · CLI 0.5.17 — 2026-09-15

O motor compila para o navegador (`wasm32-unknown-unknown`). Ver `docs/WEB.md`.

- `EmbeddedAssets` e a macro `embed_assets![...]`: assets embutidos no binário
  por `include_bytes!`, com os mesmos caminhos que o markup usa. É a fonte que
  a web precisa, porque o navegador não tem disco, e serve também para um
  binário nativo standalone.
- Exemplo `web_contador` e `make web-contador`, que compila, roda o
  `wasm-bindgen` e serve em `localhost:8080`.
- Na web: `eprintln!`/`println!` do motor vão para o console do navegador,
  `panic!` tem mensagem (`console_error_panic_hook`) e o log do iced/wgpu também
  aparece (`console_log`). A fonte padrão é a Fira Sans embutida.
- Na web o desenho é por software (tiny-skia) por padrão. A feature `web-gpu`
  liga o wgpu (WebGPU/WebGL2). O iced 0.14 não deixa escolher o backend em
  tempo de execução no navegador, e um WebGPU que entrega adaptador mas falha na
  superfície deixava o canvas vazio, sem erro.
- Na web **não existem**: `<script>` Luau (o registro do componente falha com
  `GlacierError::Luau` explicando o motivo), `fetch`/SSE/WebSocket, `notify()`,
  diálogo de arquivo, bandeja e instância única.
- `Instant`/`SystemTime` internos passam a vir de `iced::time`. No nativo são
  os mesmos tipos do `std`.

### Quebras

- `AssetSource::modified` devolve `iced::time::SystemTime`. No nativo é
  exatamente o `std::time::SystemTime` (reexport), então uma implementação
  existente continua compilando sem mudança.
- No alvo `wasm32`, `glacier_ui::mlua`, `LuaExtension`, `register_lua_extension`
  e `GlacierDaemon::lua_extension` não existem. O nativo não muda.

### CLI 0.5.17

- Preset `wasm32` (`glacier new app -p wasm32`): o mesmo app no desktop e no
  navegador, com um `Component` em Rust, `views/` embutida por `embed_assets!`
  só no alvo wasm e uma `web/index.html`. A lógica não fica em Luau porque o Luau
  não compila para o alvo web.
- `glacier serve wasm`: confere target e `wasm-bindgen` (na versão do
  `Cargo.lock`), compila, gera `target/glacier-web/` e serve em
  `127.0.0.1:8080` com `Cache-Control: no-store`. Tem `--port`, `--dev` e
  `--features`.
- `glacier serve desktop`: `cargo run` na raiz do projeto, com `--release`,
  `--features` e `-- <args>`.
- `tests/presets_cli.rs`: a entrada do `minimo` apontava para
  `views/contador.gv`, que o preset não tem mais (hoje é `views/app.gv`). O
  teste falhava ali e nunca chegava aos presets seguintes.

---

## glacier-ui 0.107.1 · CLI 0.5.16 — 2026-09-15

- O motor semeia a chave `__data_dir` — o diretório de dados do app, vindo do
  `<app id>` ou do `.storage_dir(...)` — em toda janela, antes do `init`. É onde
  o script grava arquivos próprios (cache de imagem, downloads) sem calcular
  caminho: `{ctx.__data_dir}/cache/{id}.jpg`. Era o que ainda obrigava um
  `.main(|motor| …)` só para semear um caminho, e com ele o `<app>` não era lido.

### CLI 0.5.16

- `AGENTS.md` ensina o fluxo novo: o `main.rs` de uma linha no app comentado, a
  chave `__data_dir`, e uma tabela de migração de cada linha do builder antigo
  para o markup — com o aviso de que um `.main(|motor| …)` escrito à mão desliga
  a leitura do `<app>` e da `<tray>`.

---

## glacier-ui 0.107.0 · CLI 0.5.15 — 2026-09-15

A configuração da janela e do aplicativo sai do `main.rs` e vai para o markup.

- `<screen>` ganha `max_size`, `fixed_size`, `decorations` e `icon`. O
  `fixed_size` é tamanho, mínimo e máximo de uma vez, sem redimensionar, e não
  convive com `size`/`min_size`/`max_size`/`resizable` (erro de parse). Valem
  para a principal e para as janelas de `open_window`, cada uma pelo `<screen>`
  do próprio arquivo.
- `<app id="…" single_instance="true" remember_geometry="true" />` no
  `<resources>` da tela principal. O `id` dá nome ao diretório de dados
  (`$XDG_DATA_HOME/<id>`, `%APPDATA%\<id>`, `~/Library/Application Support/<id>`
  ou `~/.local/share/<id>`), onde a geometria e o `storage` do Luau gravam, e é a
  chave da instância única.
- `<tray icon="…" tooltip="…">` com `<item>`, `<check>` e `<separator>`.
  `tray:open`, `tray:quit` e `notifications:toggle` são tratados pelo runner;
  qualquer outra ação vai ao script da tela principal. `label` e `checked`
  aceitam `{chave}`, e o menu acompanha o contexto.
- `<app>` e `<tray>` são lidos antes do boot, do template principal (o padrão
  ou o de `main_template`). O builder em Rust continua existindo e vence o
  markup onde é usado.
- Com geometria lembrada ou um `on_close`, o runner liga sozinho o
  `exit_on_close_request: false` da principal. Sem isso, o fechamento pedido
  pelo sistema (Alt+F4) não passava pelo daemon e a geometria não era gravada.

### CLI 0.5.15

- Os templates `completo` e `janelas` declaram janela, `<app>` e `<tray>` no
  markup, e o `main.rs` deles virou uma linha. O ícone do `janelas` mora em
  `views/assets/`, que os pacotes levam junto.
- `AGENTS.md`: tabela dos atributos de janela do `<screen>` e seção de
  `<app>`/`<tray>`.
- Embute a extensão Glacier View 0.19.10, que reconhece `<app>` e `<tray>`.

### Quebras

- `ScreenMeta` ganhou `max_size`, `fixed_size`, `decorations` e `icon`: quem
  monta o struct por literal precisa dos campos novos (ou de
  `..Default::default()`).
- `NodeType` ganhou `App` e `Tray`; um `match` exaustivo precisa dos braços.
- `app`, `aplicativo`, `tray` e `bandeja` passam a ser tags de declaração: um
  componente do app registrado com um desses nomes deixa de ser alcançável pela
  tag.
- Com `remember_window_geometry` ou `on_close`, a principal passa a fechar pelo
  daemon mesmo que o app tenha passado `exit_on_close_request: true`.

---

## CLI 0.5.14 — 2026-09-15 · glacier-ui 0.106.0

Embute a extensão Glacier View 0.19.9.

- **Corrigido:** o Ctrl+clique na tag de um componente declarado no próprio
  arquivo (`<LinhaTarefa/>` com `<component name="LinhaTarefa">` no
  `<resources>`) levava ao topo do arquivo. Agora leva à linha da declaração,
  como o F12 já fazia.

---

## CLI 0.5.13 — 2026-09-15 · glacier-ui 0.106.0

Embute a extensão Glacier View 0.19.8, que completa e confere nomes de
componente escritos como valor — `fallback` do `<foreach>`, `foreach_fallback`
do `<template>`, `component` do `<render>` e as props declaradas
`<prop component>`.

- **Autocompletar** dentro desses valores: os componentes declarados no próprio
  arquivo primeiro, depois os importados, depois os do workspace. O índice do
  workspace passou a registrar os `<component name>` declarados no `<resources>`
  de outras telas e os nomes registrados pelo Rust. Abrir as aspas já sugere.
- **Aviso** num nome que o editor não encontra. É aviso, e não erro: um
  componente registrado pelo Rust num formato que o índice não reconhece
  continua válido.
- **Erro** nos dois casos que o parser recusa: `fallback` num `<template>` e
  `foreach_fallback` sem `foreach`.

---

## glacier-ui 0.106.0 · CLI 0.5.12 — 2026-09-15

Um componente passa a receber **outros componentes** por atributo, e as listas
ganham o que mostrar quando estão vazias.

- `<render component="{x}" …/>` desenha o componente cujo nome está numa prop
  ou chave. Os demais atributos são as props dele, os filhos são o conteúdo do
  slot e `class`/`id` viram overlay, como numa tag escrita à mão. Nome vazio não
  desenha nada; nome não registrado é `UnknownComponent`. Apelidos:
  `<renderizar>`, e `componente`/`is` no lugar de `component`.
- `<prop component name="vazio" />` declara que a prop recebe o nome de um
  componente. A fronteira do componente confere o nome no uso (escrito, de
  `{chave}`, do `default` ou do `spread`) e erra com `NotAComponent` se ele não
  estiver registrado; vazio é "nenhum componente". `component` com valor é erro
  de parse.
- `<foreach fallback="Nome">` (apelido `reserva`) e `<template foreach="…"
  foreach_fallback="Nome">` (ou `foreach-fallback`): o componente desenhado
  quando a lista está vazia ou a chave ainda não guarda um array. O nome pode ser
  literal ou interpolado (`fallback="{vazio}"`, o componente que chegou por
  prop), e é conferido a cada avaliação — um typo erra mesmo com a lista cheia.
  No `<template>`, que também é `if`/`else`/`slot`, o nome carrega o papel:
  `fallback` ali é erro de parse, assim como `foreach_fallback` sem `foreach`.
- Exemplos `componentes_por_atributo` (lógica em Rust) e
  `componentes_por_atributo_luau` (lógica em Luau), e o par
  `foreach_fallback`/`foreach_fallback_luau`: uma cozinha em que cada etapa é
  um `<foreach fallback>` com o componente de "vazio" recebido por atributo.
- Extensão do VS Code: `<render>` é reconhecido como tag, e `fallback`/
  `foreach_fallback`/`component` com nome literal viram link para o componente,
  assim como o valor de uma prop declarada `<prop component>`. O diagnóstico de
  prop obrigatória deixou de acusar uma prop cujo nome também é apelido de
  diretiva (`vazio`).
- `docs/BUILTINS.md` documenta as duas coisas, e a armadilha de batizar um
  componente com um apelido de primitiva (`Painel` é o `<popover>`).

### CLI 0.5.12

- O `AGENTS.md` dos projetos novos documenta `<foreach fallback>`,
  `<template foreach_fallback>`, `<render>` e `<prop component>`, e a armadilha
  do nome de componente que já é apelido de tag (`Painel`).
- Corrigido no `AGENTS.md`: o exemplo escrevia `--!nolint FunctionUnused` com
  um comentário na mesma linha, o que desliga a diretiva e traz de volta o aviso
  de handler não usado.
- Os templates `dashboard` e `minimo` usam o `run` padrão da 0.105, sem `.main`.
- Embute a extensão Glacier View 0.19.7.
- `make install-extensions` fixa o `@vscode/vsce` em 3.9.2: a 4.x exige Node ≥ 22
  e quebrava com `ERR_REQUIRE_ESM` no Node 20.

### Quebras

- `NodeType::ForEach` ganhou o campo `fallback: Option<String>`, e `NodeType`
  ganhou a variante `Render`. Código que constrói `ForEach { items, var }` ou faz
  `match` exaustivo sobre `NodeType` precisa do campo novo (ou de `..`) e de um
  braço para `Render`.
- `render`/`Render`/`renderizar`/`Renderizar` passam a ser tags do motor. Um
  componente do app registrado com um desses nomes deixa de ser alcançável pela
  tag: renomeie-o.

---

## glacier-ui 0.105.0 — 2026-09-14

O `GlacierDaemon` ganha um jeito curto de abrir a janela principal a partir de
um `.gv`:

- `main_template(path)` registra o arquivo como componente, com o nome sem
  extensão (`views/app.gv` → `app`), e o torna a tela inicial. É o `setup` que
  quase todo app escrevia à mão com `.main`.
- Sem `.main` nem `.main_template`, o `run` usa `./views/app.gv` ou, se ele não
  existir, `app.gv`. A checagem passa pela fonte de assets, então vale também
  para assets embutidos. Se nenhum dos dois existir, o erro do registro diz qual
  arquivo faltou.

### Quebras

- Um app que chamava `run` sem `.main` abria uma janela vazia. Agora ele tenta
  registrar `./views/app.gv` e imprime um erro se não achar. Para manter a
  janela vazia, passe `.main(|_| {})`.

---

## glacier-ui 0.104.2 — 2026-09-13

`fetch`/`http()` podiam ficar pendurados **indefinidamente** — nem sucesso,
nem erro, nem o próprio `timeout` do pedido disparava — contra hosts numa
rede onde IPv6 é um "buraco negro" (SYN sem RST/ICMP, comum atrás de certos
NATs/VPNs com IPv6 mal configurado). Reproduzido ao vivo com a API do
YouTube. O `HttpConnector` do `hyper-util` já ativa "happy eyeballs" por
padrão, mas sem um `connect_timeout` explícito por tentativa, a perna
perdedora da corrida podia nunca ser encerrada. `client()` (`src/net.rs`)
agora monta o `HttpConnector` à mão (em vez de só `HttpsConnectorBuilder::
build()`, que não dá acesso a ele) com `set_connect_timeout(Some(8s))` —
teto duro por tentativa de conexão, TCP ou TLS, vencedora ou não.

---

## glacier-ui 0.104.1 — 2026-09-13

Patch sobre a 0.104.0 (que trouxe a feature `webview` — `open_window({
webview_url = "..." })` — e a feature `micropython`, sem entrada própria
aqui):

- Remove um `eprintln!("[DEBUG] ...")` esquecido em `open_webview_child`
  (`src/daemon.rs`) que sobrou de depuração e vazou pra 0.104.0.
- Documenta, em `Cargo.toml`, `src/tray.rs` e `src/webview.rs`, que `tray` e
  `webview` são **incompatíveis no Linux**: as duas exigem GTK inicializado,
  cada uma numa thread diferente (a bandeja tem a própria; a webview exige a
  principal), e GTK só aceita uma inicialização por processo — a segunda
  panica ("Attempted to initialize GTK from two different threads") assim
  que a primeira janela de webview abre. Reproduzido e confirmado num app
  real que ligava as duas. Corrigir de verdade exigiria a bandeja parar de
  ter thread própria no Linux quando `webview` também estiver ligada — ainda
  não feito; por ora, escolha uma das duas.

---

## CLI 0.5.8 — 2026-09-10 · glacier-ui 0.103.0

Republicação da 0.5.7 — mesmo conteúdo de template e comportamento, só o número
da versão.

---

## CLI 0.5.7 — 2026-09-10 · glacier-ui 0.102.1

**Preset `catalogo` — sete widgets que a tabela do motor tem e o catálogo não
mostrava.** Auditoria tag a tag (primitivas de `parser.rs` + builtins de
`builtins/mod.rs`) contra as doze telas de categoria. Só templates; o motor não
muda.

### Adicionado

- **`<form>` + validação declarada** (tela *Entradas de texto*). Três campos com
  `rules="…"`/`msg="…"` (`required|minlen`, `digits:11`, `gte:18`), `{erro_fm_*}`
  por campo, `.campo:invalid`, botões `type="submit"`/`type="reset"`. Handlers
  `fm_enviar`/`fm_erro`/`fm_limpar` em `handlers/demo.luau`.
- **`<reveal open="{…}">`** (tela *Containers*) — bloco que desliza animado ao
  alternar a chave.
- **`<space>`** (tela *Containers*) — o vazio elástico entre dois botões, com
  bloco e rótulo próprios (antes só citado na intro).
- **`<wizardnav>`** (tela *Navegação*) — a fileira de botões avulsa, ao lado do
  `<wizard>` completo.
- **`<splashscreen show="{…}">`** (tela *Overlays*) — preview contido
  (`height="170"`) com `slot="splash"` cobrindo o conteúdo de baixo. Antes o
  rótulo prometia o widget e só o `<notificationdot>` aparecia.
- **`<polygon>` e `<path>`** no `<canvas>` da tela *Displays* — completam o
  conjunto de formas (faltavam essas duas).

### Mudado

- **`<accordion>` ganhou bloco próprio** (antes dividia um `<row>` e um rótulo
  com o `<toolbox>`). Três itens e `ct_abertas = "rede,disco"` para mostrar o
  que o distingue do `<toolbox>`: **várias** seções abertas ao mesmo tempo.

---

## CLI 0.5.6 — 2026-09-10 · glacier-ui 0.102.1

### Corrigido

- **`<foreach on_reorder>` (demo em Overlays) sumiu na 0.5.5.** O `width: fill`
  que a 0.5.5 pôs em `.linha` colapsou a lista de reorder, que vive dentro de
  uma `.coluna` `shrink` (o mesmo `fill`-dentro-de-`shrink`, ao contrário).
  `.linha` volta a não ter `width`; os gráficos de dois em `graficos.gv` levam
  `width="fill"` **inline** — ali o pai é `.demo`, que é `fill`.

---

## CLI 0.5.5 — 2026-09-10 · glacier-ui 0.102.1

**Preset `catalogo` — três demos que não apareciam.** Só templates; o motor não
muda.

### Corrigido

- **`<linechart>` (e todo widget `width: fill`) sumia nas linhas de dois.** A
  classe `.linha` — o `<row>` que põe dois gráficos lado a lado — não tinha
  `width: fill`; um filho `fill` dentro de um `<row>` `shrink` **colapsa para
  largura 0**, sem erro (a armadilha do `AGENTS.md`). Corrigido com
  `width="fill"` inline nos `<row>` de gráfico (a 0.5.5 mexeu na classe e
  quebrou o `<foreach>`; ver 0.5.6).
- **`<fontselect>` aparecia vazio.** Ele lê a chave `__fonts`, que só é
  populada com a feature `system-fonts` ligada (ou com fontes registradas via
  `font_named`) — e o preset não fazia nem um nem outro. O `Cargo.toml` gerado
  agora liga `glacier-ui = { features = ["system-fonts"] }`.
- **`<drawer>` (demo em Navegação): reforçado.** O demo ganhou um leitor
  `nv_gaveta = {…}`, `panel_class="gaveta"` (borda de destaque) e o "conteúdo
  principal" com `width: fill` — o "empurra, não cobre" fica visível. A
  mecânica de abrir/fechar (`drawer::toggle:chave`) foi verificada e já
  funcionava.

---

## [0.103.0] — 2026-09-10

### Corrigido

- **Abrir um menu/diálogo/toast zerava a rolagem (e o foco, e a seleção de
  texto) da tela.** `render_current` devolvia a tela **crua** quando nada
  estava ativo e `stack![tela, overlay]` quando algo abria. O `iced` diferencia
  um `Element` pelo tipo do widget da raiz — trocar de `Container` para `Stack`
  (e de volta) descarta o `tree::State` da subárvore inteira: o deslocamento de
  **cada `<scrollable>`**, o foco e a seleção do campo de texto ativo. O
  sintoma mais visível era o menu de contexto embutido dos `<input>` (botão
  direito): cada clique-direito num campo dentro de uma área rolável jogava a
  tela para o topo. Agora a tela é **sempre** o filho 0 de um `Stack` (um
  `Stack` de um filho só mede e desenha idêntico a esse filho), então a raiz
  não muda de tipo quando um overlay entra ou sai, e o `iced` preserva o
  estado. Vale para os três overlays — menu, `<dialog>` e toast.

---

## [0.102.1] — 2026-09-10

### Corrigido

- **`<form>`: `rules="{prop}"` num builtin não era interpolado.** O `eval`
  rodava `process_tpl` só no `msg`, não em `rules`/`pattern` — então o
  `<SpinBox>`, que repassa `rules="{rules|}"` ao `<TextInput>` de dentro,
  entregava a string literal `{rules|}` a `parse_rules` e cuspia
  `unknown validation rule ` `{rules` a cada quadro. Agora os três interpolam;
  `{rules|}` sem prop colapsa em `""` (= sem regra).

---

## [0.102.0] — 2026-09-10 · CLI 0.5.4 · Glacier View 0.19.4

**Validação declarada no `<form>`.** As regras deixam de ser um `if` escrito à
mão no `.luau` e passam a morar nos campos; o motor faz o ciclo inteiro no
envio.

### Adicionado

- **`<form>` com validação declarativa.** Um `form_control` ganha
  `rules="required|minlen:3"` (DSL estilo Laravel: `required`, `minlen`/`maxlen`,
  `digits:N`/`digits:MIN,MAX`, `gte`/`lte`, `email`, `accepted`, `fn:NOME` para
  uma função Luau), `pattern="regex"` (atributo à parte — regex tem `|`/`:`) e
  `msg="…"` (a mensagem do campo). O `<form>` ganha `on_validation_error`,
  `validate_on` (`submit` padrão · `change`) e `error_prefix` (`erro_`).
- **Ao enviar** o motor roda as regras, publica `{erro_<campo>}` por campo e
  roteia **`on_submit`** (tudo passou) **ou** `on_validation_error` (algo falhou,
  recebe as falhas como JSON). Um `<form>` **sem** `rules` mantém o contrato
  antigo: `on_submit` sempre dispara.
- **Pseudo-classe `:invalid` no `.gss`** — o motor a acende num controle
  enquanto o `{erro_<campo>}` dele estiver preenchido. Pega em `<input>`,
  `<maskedinput>` e no campo de um `<spinbox>`.
- **`<button type="submit">` / `type="reset">`** dentro de um `<form>`: o clique
  dispara o envio / o reset (que limpa os `{erro_<campo>}` e roteia o próprio
  `on_click`), sem duplicar um nome de ação.
- **`form_control` sem `value`/`on_change`** agora também liga `<maskedinput>`,
  `<select>` e `<checkbox>` à chave de mesmo nome (antes só `<textinput>`).
- **`Component::on_form_validation_error`** e **`Component::validate_field`**
  (ambos com default no-op / `None`); `LuauComponent` os despacha para as
  funções globais de mesmo nome. Novo export `glacier_ui::ButtonType`.

### Quebras

- **`EngineMessage::UiSubmit`** ganhou `error_action`, `error_prefix` e `scope`;
  nova variante **`EngineMessage::UiFormReset`** — um `match` exaustivo precisa
  cobri-la. Quem constrói `UiSubmit` à mão passa `String::new()` / `"erro_"` /
  `""` para o comportamento de antes.
- **`NodeType::Form`** ganhou `on_validation_error`, `validate_on`,
  `error_prefix`; **`NodeType::Button`** ganhou `button_type: Option<ButtonType>`.
- **`parser::Pseudo`** ganhou `invalid_style`; **`stylesheet::PseudoState`**
  ganhou `Invalid` e **`StateStyles`** ganhou `invalid`.
- **`FormBits`** ganhou os campos de validação (`rules`, `msg`, `pattern`, e os
  hidratados `form_error_action`/`form_error_prefix`/`form_validate_on`/
  `form_invalid`).

### CLI 0.5.4

- **Preset `formulario` reescrito** sobre o `<form>` validado: as regras no
  markup, `.campo:invalid` no `.gss`, `<button type=submit/reset>`, e o
  `validar.luau` reduzido a `salvar`/`apontar`/`limpar` — sem `revalidar()` na
  mão nem `cls_<campo>`.
- `engine-version.txt` → `0.102.0`.

---

## CLI 0.5.3 — 2026-09-10 · glacier-ui 0.101.0

**Dois presets corrigidos.** Só os templates que o `glacier new` materializa; o
motor não muda.

### Corrigido

- **`catalogo`: a barra lateral agora é uma gaveta.** Era um `<column>` fixo; virou
  `<drawer value="menu">`, com um botão `☰` (`drawer::toggle:menu`) no conteúdo e
  `init()` semeando `menu = "true"` para começar aberta. `.sidebar` no `.gss`
  ficou só com a cor — largura/padding/spacing vêm das props do `<drawer>`.
- **`formulario`: o toast de envio falava em "campos destacados", mas nada era
  destacado.** `validar.luau` agora grava `cls_<campo>` ao lado de cada
  `erro_<campo>`, e o markup lê `class="campo {cls_nome}"` /
  `field_class="{cls_idade}"`; a nova classe `.campo_erro` põe a borda vermelha.
  `limpar()` volta ao estado pristino (sem mensagens nem destaque) em vez de
  revalidar. O `<checkbox>` não tem gancho de classe no motor, então "aceite"
  continua marcado só pelo texto de erro.

## [0.101.0] — 2026-09-09 · CLI 0.5.2 · Glacier View 0.19.3

**Menu de contexto em todo campo de texto, e o tema seguindo o SO.** Retoma o
CHANGELOG a partir da 0.100.0 (0.98–0.100 saíram sem nota).

### Adicionado

- **Menu de contexto (botão direito) nos campos de texto.** `<textinput>`,
  `<textarea>` e os builtins que geram um (`<spinbox>`, `<inputdialog>`, campos
  de `<fontdialog>`/`<colordialog>`) ganham **desfazer, refazer, recortar,
  copiar, apagar, colar, selecionar tudo, limpar tudo** — sem escrever nada.
  Desfazer/refazer é pilha do próprio motor (nenhum dos dois widgets do iced
  tem uma), coalescendo a digitação corrida; só pelo menu nesta versão. Estilo
  por instância: `menu_class="x"` no campo → `.x` pinta o corpo do painel e
  `.x-item` (com `:hover`/`:active`) os itens; sem classe, segue o tema.
  Desliga com `GlacierUI::set_input_context_menu(false)` no `setup`.
- **O tema segue o claro/escuro do SO.** Quando o app **não** fixou um estilo
  (`set_style` / `<link rel="theme">`), `GlacierUI::theme()` passa a devolver
  `Theme::Light`/`Theme::Dark` conforme a preferência do sistema — via
  `iced::system::theme` no boot e `theme_changes` como listener do daemon,
  transmitido a todas as janelas. `Mode::None` mantém o default histórico
  (`Dark`); um estilo fixado continua vencendo.

### Alterado

- **`<textinput>` não-`secure` agora é um `text_editor` de uma linha** (Enter e
  quebras de um paste interceptados), não mais o `text_input` do iced — é o que
  lhe dá a leitura de seleção e o `perform` que o menu de contexto precisa. O
  `<textinput secure>` (senha) fica no `text_input` mascarado, com menu
  reduzido (colar / selecionar tudo / limpar tudo). Paridade preservada:
  `width`/`padding`/`height`, os overlays `:hover`/`:focus`/`:disabled` do
  `.gss`, e o foco/Tab/Enter-submit de `<Form>`.
- **Mover o cursor, clicar ou rolar num `<textinput>`/`<textarea>` não reflui
  mais a árvore** — só a mudança de texto reflui. O `text_input` tratava isso
  de graça; o `text_editor` emite uma ação por gesto, e o motor agora
  curto-circuita quando o texto resultante é igual ao anterior.

### Quebras

- **`EngineMessage::UiEditorAction`** ganhou o campo `single_line: bool`. Quem
  constrói a variante à mão passa `false` para o comportamento de antes.
- **`EngineMessage`** ganhou `OpenInputContextMenu`, `InputContextPasteResult` e
  `SystemAppearanceChanged` — um `match` exaustivo sobre a enum precisa cobri-los.
- **`NodeType::TextInput` / `NodeType::TextArea`** ganharam
  `menu_class: Option<String>`.
- **`menu::overlay`** perdeu o parâmetro `theme` (o estilo do painel agora mora
  em `ActiveMenuState`); **`menu::ActiveMenuState`** ganhou `style` e
  `input_target`.
- **`GlacierUI::theme()`** pode devolver `Theme::Light` onde antes devolvia
  sempre `Theme::Dark`. Um app que dependia do dark fixo deve chamar
  `set_style`/`set_theme` explicitamente.

### CLI 0.5.2

- Republica com `engine-version.txt` apontando para `0.101.0`. Sem mudança de
  comportamento na CLI.

## [0.97.0] — 2026-09-09 · CLI 0.4.6 · Glacier View 0.19.1

**A correção do `<SplashScreen>` e a documentação do catálogo inteiro.** Nada
de tag nova: o que muda é um builtin que nunca fechava, dois exemplos que
misturavam estilo com markup, e o `AGENTS.md` dos templates virando referência
de verdade.

### Corrigido

- **`<SplashScreen>` nunca sumia.** O template testava
  `<template if="{show|true}" notEquals="false">`, e o valor "desligado" deste
  motor é a string **vazia** — `"" != "false"` é verdadeiro, então o painel
  abria e ficava. A correção é tirar o comparador: sem ele o teste cai no
  truthy, que já trata vazio, `"false"` e `"0"` como falso. O bug custou quatro
  diagnósticos errados antes de aparecer, todos por leitura de código; quem o
  achou foi rodar o app numa tela.
- **`<NotificationDot>` tinha o mesmo bug**, pela mesma linha copiada. Mesma
  correção.
- **`<QrCode>` ignorava `width`/`height`.** Os atributos eram lidos e nunca
  chegavam ao widget; agora definem o **lado renderizado** do código, que é a
  convenção do `<svg>` e do `<image>`.

### Alterado

- **Os exemplos saíram do estilo inline.** `onda4_luau`, `onda5`, `onda7`,
  `onda8`, `onda9`, `onda11`, `aninhado`, `bandeja`, `combo_edit`, `contador` e
  `contador_externo` movem cor, tamanho e espaçamento para o `.gss`, como o
  `CLAUDE.md` manda. Sobrou inline só o que não é estilo: valor dirigido por
  dado, medida com significado de widget e estrutura.
- **`AGENTS.md` dos templates da CLI, reescrito como referência** (198 → 2.476
  linhas). Cada widget do catálogo passa a trazer os atributos que só ele
  entende, o valor aceito e o default; toda coleção traz a forma exata do JSON
  com um exemplo de como o script a produz — inclusive o `bands` do `<gauge>`,
  o `columns` do `<tableview>`, os pontos de um gráfico e os itens de um menu.
  Duas seções novas: a folha de estilo por inteiro (seletores, especificidade,
  as 21 propriedades que existem, pseudo-estados, `var()` e `@media`) e o
  `theme.json`. Cada bloco de código do arquivo foi passado pelos parsers do
  próprio motor.
- **Três erros da documentação anterior, corrigidos:** `empty`/`not_empty`
  testam um **array JSON**, não uma string (dois exemplos usavam sobre texto);
  `platform` aceita `desktop`/`web`, não nomes de sistema operacional; e o
  parágrafo sobre `.luaurc` descrevia uma lista de globais que não é a que o
  template traz.
- **`glacier.d.luau` ganhou as seis declarações que faltavam** — `append_file`,
  `zip_dir`, `open_file`, `open_files`, `save_file` e `pick_folder`. Sem elas,
  um projeto novo que abrisse um diálogo de arquivo falhava no `make luau`.

### Notas

- **Extensão Glacier View 0.19.1** — a referência documenta `width`/`height` do
  `<SplashScreen>` e do `<QrCode>`.
- **CLI 0.4.6** — republica com os templates novos e o `engine-version.txt`
  apontando para a 0.97.0.

---

## [0.96.0] — 2026-09-08 · CLI 0.4.5 · Glacier View 0.19.0

**Onda 11 do `PLANO_WIDGETS.md`: o que fica por cima — parcial.** Dois
habilitadores de motor e sete widgets levam o catálogo Qt de superfície de
**82,4% para 88,8%** (111 de 125). A Onda 10 (registro de famílias de fonte)
foi pulada por pedido; o `Dock` e a série múltipla dos gráficos, cortados
durante a implementação — os dois pelo motivo que a própria seção da onda já
cravava como risco antes de escrever uma linha, ver `PLANO_WIDGETS.md`.

### Adicionado

- **`<stack>`/`<pilha>`** — empilha filhos no mesmo espaço, o primeiro
  embaixo. O `iced` já tinha `stack`/`pin`; o `widget.rs` só usava `stack!`
  uma vez, hardcoded, no `<progressbar>`. Um filho com `anchor` gruda num dos
  nove cantos sem coordenada (um `container` `Fill` alinhado); um filho com
  `x`/`y` usa posição livre em pixels (`pin`), e vence `anchor` se os dois
  aparecerem.
- **`<mdiarea>`/`<mdisubwindow>`** (`QMdiArea`) — janelas internas. Cada
  `<mdisubwindow>` nomeia QUATRO chaves (posição/tamanho); mover (barra de
  título) e redimensionar (canto) são o MESMO `grip::Alvo::Ponto`, só com
  limites diferentes. **17ª correção de nível**: não é estado por instância,
  é a mesma forma que o `<rangeslider>` usa para duas chaves, com duas a
  mais. Sem reordenação Z por clique — os filhos são markup estático, não
  uma coleção, e não há "mover para o fim" sem uma.
- **`<qrcode>`** — o `qr_code` nativo do `iced`, atrás da feature `qr_code`.
  O `qr_code::Data` (não é `Clone`) é cacheado por conteúdo com um
  `Box::leak` por string distinta.
- **`<NotificationDot>`** — `<stack>` (o `<slot/>`, o ícone) + `anchor` (o
  pontinho). Primeiro consumidor do habilitador A.
- **`<SplashScreen>`** — cobre o `<slot/>` principal com um
  `<slot name="splash">` enquanto `show` for verdadeiro. Sem animação: um
  `<reveal>` não interpola um filho `height="fill"` (a armadilha do
  `Length::Fill`, ver `PRIMITIVAS.md`) — achado escrevendo o widget, não
  planejando-o.
- **`<Chip>`, `<Skeleton>`, `<CommandLink>`, `<RoundButton>`** — o troco da
  §6.3 do plano, esvaziado. `RoundButton` ganhou um default inline para
  `color`: sem fundo, o `<Button>` do motor não aplica `border_radius`
  nenhum (só entra no `.style()` junto do fundo).

### Motor

- **`grip::Alvo::Ponto`** (`src/grip.rs`) — o arrasto da Onda 9 generalizado
  para duas dimensões. `Arrasto` ganhou uma segunda origem/valor
  (`origem_y`/`valor0_y`) e uma segunda chave opcional (`chave_y`); os dois
  alvos existentes (`Trilha`/`Indice`) não mudaram de comportamento.
  `Arrasto::aplica` passou a devolver `Vec<(String, String)>` em vez de
  `Option<(String, String)>` — `Alvo::Ponto` é o único que pode escrever
  duas chaves de uma vez.

### Corrigido

- **`<qrcode>` não aceita mais `value`/`valor` como apelido de `content`.**
  Em todo widget bindado deste motor esses dois nomes carregam o NOME de
  uma chave (`value="volume"`, sem chaves); o `content` do QrCode é um
  texto literal, quase sempre `{interpolado}` — os dois com o mesmo nome e
  sentido oposto confundiria quem escreve e a extensão de VS Code, que trata
  `value`/`valor` como "isto é o nome de uma chave" em qualquer tag.

### Ferramentas

- **Extensão Glacier View 0.19.0** — o catálogo conhece as nove tags novas
  (`Stack`, `MdiArea`, `MdiSubWindow`, `QrCode`, `NotificationDot`,
  `SplashScreen`, `Chip`, `Skeleton`, `RoundButton`, `CommandLink`), cada
  uma com seção própria em `references/glacier-view.md`. Sem isso o
  Ctrl+clique/F12 numa delas tentava resolvê-la como componente do app
  (procurando um `.gv` que a declarasse) e não achava nada — encontrado
  testando de verdade, não assumindo que registrar a tag no motor bastava.

  De carona, uma correção que não era desta onda: `StackView` reivindicava
  `stack`/`pilha` como apelidos desde que o catálogo foi escrito, mas o
  motor nunca os registrou (só o alias automático `stackview`, minúsculo
  colado) — os dois ficaram por engano, e a Onda 11 os teria reclamado em
  cima se o engano não fosse corrigido junto.

  `BINDING_ATTRS` ganhou `x_var`/`y_var`/`w_var`/`h_var`/`width_var`/
  `height_var` para o Ctrl+clique de `<mdisubwindow>`. **De propósito sem a
  forma curta** (`x`/`y`/`w`/`h`, que também funciona no motor): são os
  MESMOS nomes que `x`/`y` usam num filho de `<stack>` para pixel livre, e
  o binding é por nome de atributo, sem olhar a tag — ligaria um `x="14"`
  de posição livre a uma busca por chave chamada "14". `VOID_TAGS` ganhou
  `QrCode`/`Chip`/`Skeleton`/`CommandLink`/`RoundButton` (nenhum tem
  filho).
- **CLI 0.4.5** — republica com a extensão nova embutida e o
  `engine-version.txt` apontando para a 0.96.0.

Exemplos: `cargo run --example onda11` e `cargo run --example onda11_luau`.

---

## Ferramentas — 2026-09-08 · CLI 0.4.4 · Glacier View 0.18.1

**Sem versão de motor: a `glacier-ui` continua na 0.95.0** e não foi
republicada, porque nada dela mudou. É a primeira entrada só de ferramentas
deste changelog, e o cabeçalho não inventa um número de lib por isso.

Duas correções na extensão de VS Code que a 0.18.0 deixou passar, as duas do
mesmo tipo — o catálogo da extensão tem **três** listas, e a 0.18.0 atualizou
uma.

### Corrigido

- **`sizes` e `selection` não viravam link de chave.** O `BINDING_ATTRS` da
  extensão lista os atributos cujo valor **nomeia uma chave** em vez de ser um
  literal, e os dois que a Onda 9 acrescentou ficaram de fora: Ctrl+Clique em
  `<splitter sizes="painel">` e em `<rubberband selection="marcados">` não ia a
  lugar nenhum. (`start`/`end` do `<rangeslider>` já funcionavam — eles reusam o
  par do `<daterangepicker>`.)
- **Sete tags novas fechavam par sem precisar.** O `VOID_TAGS` diz quais tags
  **não** ganham um `</fechamento>` automático ao digitar `>`. Faltavam
  `<rangeslider>`, `<tumbler>`, `<delaybutton>`, `<rubberband>`,
  `<shortcutinput>`, `<shortcut>` e `<sizegrip>` — e `<pagination>`, que nunca
  esteve lá e agora importa porque `<pageindicator>` resolve para ele.

  `<splitter>` e `<swipeview>` ficam **fora** da lista de propósito: os dois
  renderizam `node.children` (os painéis e as páginas), então o par é o que se
  quer.

### Notas

- **A 0.18.0 estava correta na fonte e ninguém a tinha instalado.** O relato que
  abriu esta correção — "Ctrl+Clique no `<shortcut>` não faz link" — tinha por
  causa a extensão **0.13.0** ainda instalada no editor: ela não conhece nem as
  tags da Onda 7. Editar `editors/` não atualiza o VS Code; é preciso
  `make install-gv`, que empacota o `.vsix` e o instala.

  Fica registrado porque a mesma armadilha vale para toda onda que mexa no
  catálogo: o `.vsix` é `.gitignore`d, então o repositório nunca acusa a
  defasagem.

---

## [0.95.0] — 2026-09-08 · CLI 0.4.3 · Glacier View 0.18.0

**Onda 9 do `PLANO_WIDGETS.md`: o ponteiro preso.** Nove widgets, dois
habilitadores de motor, e o catálogo Qt de superfície passa de **74% para
82,4%** (103 de 125). **Duas categorias fecharam sem nenhuma linha aberta** — a
navegação (6/6) e a janela/barras (8/8) —, o que não tinha acontecido com
nenhuma até aqui; as entradas numéricas ficaram em 11/12, com o `ScrollBar` 🟡
de propósito.

### Adicionado

- **`<splitter>`** (`QSplitter`) — painéis com alça arrastável entre cada par.
  As medidas moram numa chave, no mesmo formato de trilhas do `columns` do
  `<grid>` (`"260 fill"`), e arrastar converte a trilha tocada em fixa. Aninha
  nos dois eixos; duas instâncias na mesma tela nomeiam duas chaves.
- **`<rangeslider>`** (`QML RangeSlider`) — a faixa com dois cursores, em duas
  chaves nomeadas (`start`/`end`), como o `<daterangepicker range>` da 0.84. As
  pontas não se cruzam, e com as duas juntas o clique pega o **fim** — senão a
  faixa de largura zero, que é o estado inicial de um filtro, travaria.
- **`<tumbler>`** (`QML Tumbler`) — a roleta. O `<dial>` desenrolado numa linha:
  guarda o **texto** escolhido (não o índice, para que reordenar a coleção não
  mova a escolha) e vira dentro de si, como as seções do `<timeedit>`.
- **`<swipeview>`** (`QML SwipeView`) — páginas trocadas arrastando. É
  `<stackview>` (0.94) escolhendo por **posição** em vez de nome de slot, porque
  é a posição que um arrasto move. O conteúdo segue o dedo e satura nas pontas.
- **`<delaybutton>`** (`QML DelayButton`) — o botão que só dispara depois de
  segurado. Soltar antes do fim desiste, que é o ponto todo. É o único dos nove
  com ticker, e ele só é registrado enquanto a chave `__hold` existe.
- **`<rubberband>`** (`QRubberBand`) — o retângulo de seleção. Escreve o
  **conjunto nomeado** que o `<listview mode="multi">` guarda desde a 0.85, na
  mesma grafia que o `contains` do condicional lê.
- **`<pageindicator>`** (`QML PageIndicator`) — os pontinhos. É `<pagination>`
  com pontos, uma tag a menos no motor (como `<sparkline>` é `<linechart>` sem
  moldura), e conta do **zero**, porque marca o `currentIndex` de um
  `<swipeview>`.
- **`<sizegrip>`** (`QSizeGrip`) — o canto que redimensiona, para apps com
  titlebar própria. **Builtin**, não motor: ver *Alterado*.
- **`<shortcut>`** (`QShortcut`/`QAction`) — atalho global declarado no
  **layout**. Não desenha nada; o motor o colhe da árvore avaliada. É o que faz
  o atalho pertencer à tela: a que sai de cena leva os dela junto, sem ninguém
  desregistrar nada.
- **`<shortcutinput>`** (`QKeySequenceEdit`) — o campo que captura uma
  combinação. Esc desiste, Backspace limpa. Com ele armado a tecla é **dado**, o
  que deixa gravar `Ctrl+S` ali sem salvar o arquivo no caminho.

### Motor

- **O arrasto virou capacidade** (`src/grip.rs`). O motor já arrastava em três
  lugares que não se conheciam — o `__drag_key` da lista reordenável, o
  `__colgrip` da alça de coluna (0.92) e o `Program::State` do `<dial>` (0.93) —
  e nenhum dos três estava catalogado como capacidade no §3 do plano. É a
  **terceira** vez que o gargalo real não estava naquela lista, depois da
  medição de colunas (Onda 6) e do corpo do diálogo (Onda 8).

  Generalizar foi tirar a conta de dentro do `__colgrip`: um `enum Alvo` com
  dois mapeamentos (trilha e índice) e um `aplica`. Os dois problemas difíceis
  já estavam resolvidos e comentados lá — a âncora no primeiro movimento (o
  motor não escuta o mouse enquanto não há alça presa) e o listener condicional
  (um sempre ligado estrangula a rolagem do app: 70 movimentos/s davam 65
  quadros, 110 davam 10).
- **O teclado virou subscription** (`src/keys.rs`) — o item 9 do §3, e o último
  daquela lista com consumidor no catálogo. Ele parecia um item de motor e era
  uma **sexta entrada numa lista de cinco** `listen_with` que o daemon já
  registrava. Um atalho sem modificador não rouba a tecla de um campo focado;
  um com modificador atravessa, porque nenhum campo de texto consome `Ctrl+S`.

### Alterado

- **`EngineMessage::ColumnResizeStart` → `EngineMessage::GripStart(Arrasto)`.**
  A mensagem carregava a chave de larguras, o índice e a largura; agora carrega
  um `grip::Arrasto`, com eixo e mapeamento. As asserções dos dois testes de
  arrasto da Onda 6 **não mudaram uma linha**, e é isso que elas passaram a
  guardar além do widget.
- **`<sizegrip>` desceu de Motor para builtin.** Ele entrou na fila como o
  sétimo consumidor do arrasto e não consumiu nada: `window:resize:se` já era
  ação da titlebar custom e `cursor="se"` já era atributo universal. Sobrou
  desenhar o cantinho — vinte linhas em `src/builtins/size_grip.rs`. É a **15ª**
  correção de nível do catálogo, e a primeira para o lado da infraestrutura em
  vez do estado.
- **`ListView bind` (§2.4) virou ✅ sem uma linha de código.** A Onda 6 já tinha
  escrito que ele "nem existia como trabalho" (a ligação é `items="chave"`, a
  mesma do `<menu>` desde a 0.65); o ⬜ tinha ficado por esquecimento.

### Notas

- **A 14ª reclassificação de `●`, e a última em que a pergunta cabia.** Seis dos
  sete widgets de arrasto estavam marcados "exige estado por instância". Nenhum
  exigia, e desta vez o motivo é o **mesmo para os seis**: o que o arrasto move é
  sempre um valor que o app nomeia, e o que sobra dele (*estou arrastando? desde
  onde?*) é global por natureza, porque só se arrasta uma coisa por vez numa
  tela. Depois desta onda, o único `●` que sobra por estado de verdade é a dupla
  `MdiArea`/`Dock` — e ela espera uma decisão sobre janela interna, não o motor.
- **O habilitador B não custou nada ao Luau**, e é o achado do exemplo
  `onda9_luau`. A Onda 8 precisou de quatro globais novos porque um diálogo
  *suspende*; um arrasto escreve numa chave, e o Luau já escrevia chaves. Nove
  widgets, zero linhas em `src/luau/`.
- **Um apelido de tag não pode ser o apelido de outra.** `<deslizante>` foi a
  primeira escolha para o `<swipeview>` e já era do `<slider>`: o `match` casava
  no braço de cima e o de baixo virava código morto. É a segunda metade da regra
  que a Onda 7 escreveu, e esta é barata porque o compilador a pega
  (`unreachable pattern`).
- **Um `<shortcut>` vai no layout, não no `<resources>`.** Parece declaração e
  é — mas quem o encontra é `collect_tree_bindings`, que varre a árvore
  avaliada, e o `<resources>` não é árvore.

### Ferramentas

- **Extensão Glacier View 0.18.0** — o catálogo de tags conhece os dez nomes
  novos (`splitter`, `swipeview`, `rangeslider`, `tumbler`, `delaybutton`,
  `rubberband`, `shortcutinput`, `shortcut`, `pageindicator` e `sizegrip`, mais
  os apelidos de cada um). Sem isso a extensão os trataria como **componente do
  app** e o "ir para a definição" tentaria abrir um `.gv` que não existe.

  A referência embutida (`references/glacier-view.md`) ganhou a seção do
  ponteiro preso, com a tabela de props de cada tag — é para onde o
  go-to-definition de uma tag nativa salta.
- **CLI 0.4.3** — republica com a extensão nova embutida (ela entra no binário
  em tempo de build, via `build.rs`) e com o `engine-version.txt` apontando para
  a 0.95.0.

Exemplos: `cargo run --example onda9` e `cargo run --example onda9_luau`.

---

## [0.94.5] — 2026-09-08 · CLI 0.4.2

### Alterado
- **O `.luaurc` (raiz e template) volta a listar os globais do motor.** A 0.94.4
  os havia tirado, deixando só o `require`, porque um nome em `globals` anula o
  tipo que o `glacier.d.luau` declara — e isso é verdade.

  O que aquela mudança não considerou: a extensão luau-lsp do VS Code só carrega
  um arquivo de tipos se a configuração `luau-lsp.types.definitionFiles` apontar
  para ele, e ela não existe aqui. Sem os globais na lista, **todo script fica
  sublinhado de vermelho no editor** (`Unknown global 'ctx'` em cada linha). O
  `make luau` continuava passando porque a linha de comando recebe
  `--definitions`; o editor, não.

  Entre "os tipos valem" e "o editor não acusa erro em tudo", o segundo ganha:
  é onde se passa o dia. A lista fica.


### Corrigido
- **Os vinte erros de tipo que os scripts de exemplo escondiam.** Eles
  apareceram quando a 0.94.4 religou os tipos do Luau (o `.luaurc` os anulava),
  e nenhum era do motor — eram sete arquivos com o mesmo punhado de padrões:

  - **`local x = nil` que depois recebe um handle.** O Luau infere o tipo do
    valor inicial, então guardar o handle vira erro. Anotado como `Timer?`
    (`robustez_luau`) e `StreamHandle?` (`stream_lua`).
  - **Globais implícitas para estado de módulo** (`sse_conn`, `ws_conn`), que o
    modo estrito recusa. Viraram `local` no topo do módulo — o motor só procura
    **funções** nos globais, nunca estado, e uma `local` ali sobrevive entre
    ações porque o interpretador do componente é o mesmo. Isso ganhou teste
    (`local_do_modulo_sobrevive_entre_chamadas`), porque é a premissa da
    mudança e ela não estava escrita em lugar nenhum.
  - **Retorno opcional de `date.*` usado como certo.** Toda função de data
    devolve `nil` para entrada não-ISO; onde o exemplo sabe que a entrada é
    válida, agora há um `assert` — que explode no lugar certo em vez de
    propagar `nil`, e de quebra refina o tipo.
  - **Árvore heterogênea sem tipo declarado** (`onda6_luau`): um nó folha não
    tem `items`, e o inferidor pega a forma do primeiro elemento e recusa os
    demais. Ganhou um `type No` recursivo — que num exemplo também documenta o
    formato que o `<treeview>` espera.
  - **Parâmetros sem anotação** num módulo de utilidades (`imports_luau`), onde
    o tipo *é* o contrato.

- **O único aviso falso que um projeto novo produzia.** O `init` do preset
  `completo` é chamado pelo motor, pelo nome, e o luau-lsp o reportava como
  código morto. Um `--!nolint FunctionUnused` com o porquê ao lado deixa a saída
  do `make luau` em silêncio total — um lint que sempre imprime ruído é um lint
  que ninguém lê.

### Notas
- Os exemplos **deste repositório** ainda produzem avisos de `FunctionUnused`
  pela mesma razão (83 deles), e ficam como estão: eles não passam pelo `make
  luau`, que roda sobre o projeto de quem usa a CLI — lá a saída é limpa.

---

## [0.94.4] — 2026-09-08 · CLI 0.4.1

Os tipos do Luau voltaram a existir.

### Corrigido
- **O `.luaurc` desligava os tipos que o `glacier.d.luau` declara.** Um nome em
  `globals` vira `any` para o luau-lsp, e a lista tinha crescido até conter
  quase todo global do motor — inclusive os dezessete que **têm** `declare
  function`. Na prática o arquivo de tipos estava inerte: `write_file(123, 456)`
  passava sem uma queixa.

  Agora `globals` tem **um** nome, o `require` — o único que precisa mesmo estar
  ali, porque a resolução de módulo deste motor é própria (`luau::module_roots`)
  e o luau-lsp não sabe segui-la. Todo o resto vem do `glacier.d.luau`, que o
  `make luau` já passava com `--definitions`.

- **Quatro declarações estavam erradas**, e ninguém podia notar enquanto tudo
  era `any`:
  - `ctx` era `{ [string]: string }`. Na leitura é texto, mas na **escrita** o
    motor aceita qualquer valor serializável (tabela e número passam por
    `json.encode`/`tostring`), então `ctx.tiques = 0` virava erro falso. Agora é
    `{ [string]: any }`.
  - `after` e `every` diziam receber só `() -> ()`. Aceitam também o **nome** de
    uma função global, que é como os exemplos os usam.
  - `after` dizia devolver `()`. Devolve um **handle cancelável** — sem isso,
    `temporizador:cancel()` não tinha como passar. Os dois agora devolvem
    `Timer`.

### Adicionado
- **Tipos para os cinco globais de diálogo da Onda 8** — `prompt`, `pick_color`
  (os dois `string?`, com o `nil` da desistência no tipo), `progress`,
  `progress_set` e `progress_close`.

### Notas
- Com os tipos de volta, o `luau-lsp analyze` passa a acusar problemas reais nos
  **scripts de exemplo** deste repositório (variáveis `Timer?` inicializadas com
  `nil`, globais implícitos em `examples/stream_lua`). Os templates que a CLI
  entrega passam limpos; os exemplos ficam para uma passada própria.

---

## [0.94.3] — 2026-09-08

O `vendor/iced_tiny_skia` saiu: a 0.14.1 publicada traz a correção.

### Removido
- **`vendor/iced_tiny_skia/` e o `[patch.crates-io]` da raiz.** Eles existiam
  desde a 0.93.0 para consertar uma linha do renderizador de software, que
  aplicava a transformação duas vezes ao recorte de um grupo de primitivas de
  `canvas` — o bug que fazia o primeiro `<gauge>`/`<dial>`/`<linechart>` da tela
  sair cortado e todos os seguintes sumirem.

  A `iced_tiny_skia` 0.14.1 traz essa correção **e mais duas do mesmo tipo** que
  a cópia vendorizada não tinha: a ordem da multiplicação ao desenhar cada
  primitiva e cada texto passou de `transformação × escala` para
  `escala × transformação`, e no `layer.rs` o `Item::Cached` deixou de
  multiplicar os limites pela transformação. Ou seja, a 0.14.1 é estritamente
  melhor do que o vendor — manter a cópia teria passado a ser o pior dos dois
  caminhos.

  A única mudança no `Cargo.lock` é `iced_tiny_skia 0.14.0 → 0.14.1`.

  Confirmado nas duas frentes: o diff da 0.14.0 para a 0.14.1 contém a correção
  **literal** do patch, e o `examples/onda7` desenha os três `<dial>`, os quatro
  `<gauge>`, os quatro `<lcdnumber>`, as três `<sparkline>` e os dois gráficos na
  mesma tela — que é exatamente o que o bug impedia.

---

## [0.94.2] — 2026-09-08

Documentação da extensão de VS Code, e uma correção no Ctrl+Clique dela.

### Corrigido
- **Ctrl+Clique em `<dialog>` e `<component>` caía na linha 1 do doc.** A
  extensão procura um cabeçalho pelo nome **canônico** da tag, e o canônico
  desses dois é o nome interno do `NodeType` (`DialogDef`, `ComponentRoot`) —
  que o doc, corretamente, não usa: ele documenta a grafia que se escreve.
  Agora a busca tenta o canônico e depois cada apelido.

### Adicionado
- **A família de menus ganhou documentação** — `<menubar>`, `<menu>`,
  `<menuitem>`, `<menuseparator>` e `<contextmenu>` eram cinco tags sem uma
  linha no `glacier-view.md`, com props, a forma dinâmica por `items` e a
  diferença entre o `<contextmenu>` (abre no cursor) e o `<popover>` (ancorado
  ao layout).
- **`<wizardnav>`** documentada como tag avulsa, para quem quer o cabeçalho e os
  botões do wizard com um layout próprio para as páginas.
- **Uma nota sobre `__InputDialog`/`__ProgressDialog`/`__ColorDialog`**, que não
  são tags: são corpos internos, montados pelo motor e configurados por chaves
  `__dialog.*`.
- **`tests/extensao_doc.rs`** — falha quando uma tag de `NATIVE_TAGS` não tem
  seção no `glacier-view.md`. É o que impede a documentação de ficar para trás:
  sem cabeçalho, o Ctrl+Clique cai na linha 1 sem erro nenhum, e quem clicou
  conclui que a tag não tem documentação. Com ele, as 91 tags resolvem.

---

## [0.94.1] — 2026-09-07

Correção da Onda 8: **os diálogos com corpo apareciam vazios**. Só o `confirm{}`
— o único sem corpo — funcionava. Cinco causas em série, e as cinco falhavam em
silêncio; nenhuma foi pega pelos testes da 0.94.0 porque todos eles verificavam o
`DialogSpec` e as chaves, e nenhum verificava que o corpo **chega à tela**.

### Corrigido
- **O corpo não ficava avaliado.** O motor só mantém avaliada a tela ativa (uma
  economia deliberada do `reevaluate_all`), e o corpo de um diálogo não é a tela
  ativa: `render` falhava com "registrado mas não avaliado" e o `render_current`
  engolia o erro. O cartão saía com título, botões e um buraco. Agora o corpo é
  **fixado** enquanto o diálogo existe, e solto no fechamento.

- **`empty`/`not_empty` são sobre arrays JSON, não sobre strings.** Os três
  corpos usavam `not_empty="true"` para "este texto não está em branco"; um texto
  comum não é um array válido e conta como vazio, então o ramo nunca aparecia. O
  certo é `not_equals=""`.

- **`one_of` separa por espaço, não por vírgula.** `one_of="int,double"` era um
  token só e nunca casava: as variantes `int`/`double` do `prompt{}` caíam no
  ramo de texto e viravam um campo comum, sem erro.

- **`value` de um widget de valor é nome de chave, não interpolação.** O
  `<progressbar>` do corpo usava `value="{__dialog.progresso}"`, o que o fazia
  procurar uma chave chamada "42". E `min`/`max` não aceitam `{interpolação}` —
  não entram no `numeric_templates` —, então `max="{...}"` caía no default 100.
  A barra passou a desenhar numa escala fixa 0–100, com a porcentagem calculada
  no `progress_set`, onde o `max` está à mão.

- **O que o Rust escreve durante um turno de script era apagado.** O
  `sync_from_luau` trata a tabela `ctx` do Luau como fonte da verdade e remove do
  contexto toda chave ausente nela; a tabela é copiada no **início** do turno,
  então o rascunho semeado no meio dele sumia no caminho de volta. Não aparecia
  num pedido que suspende (o `prompt{}` sobrevive), só nos que não suspendem — o
  `progress{}`. Quem semeia de dentro do `drive` agora escreve nos dois lados.

- **Campos que não gravavam nada.** Um `<TextInput>`/`<Select>` nunca escreve a
  chave sozinho: sem `onChange` a ação sai vazia. Os campos do `__InputDialog` e
  do `examples/onda8` eram decorativos. E a ação de um corpo de diálogo precisa
  do namespace escrito à mão (`__InputDialog::editar`), porque o corpo é montado
  como template **de topo** e a avaliação não tem dono para prefixar.

- **Um `<dialog … />` sem conteúdo não reivindica mais um corpo** — antes ele
  registrava um template vazio e o cartão ganhava um container no meio.

- **O `progress{}` do exemplo abria e fechava no mesmo turno**, então nenhum
  quadro chegava a ser pintado. Progresso é sobre trabalho que **cede a vez**: o
  exemplo passou a andar por `after`, como um app real anda por `fetch` ou por um
  stream.

- **O campo numérico do `prompt{}` saía esmagado.** A prop `width` de um
  `<spinbox>` é a largura do **campo**, não a do conjunto: ela desce para o
  `<TextInput>` de dentro, e a `<Row>` que segura campo + degraus é `shrink`.
  Um `fill` ali colapsa o campo a um risco entre os dois botões — os degraus
  continuam funcionando, o número não cabe. É a terceira forma da armadilha do
  `Length::Fill`, agora do lado de **quem usa** um builtin, e está no
  `PRIMITIVAS.md` ao lado das outras duas.

### Notas
- **Os dois exemplos da onda adotaram a convenção do projeto**: tags em
  minúsculas, texto do `<text>` como **filho** (não como atributo `content`),
  indentação de dois espaços, e **nenhuma propriedade de estilo no `.gv`** — cor,
  tamanho, espaçamento e largura de caixa vivem no `.gss`. O que continua inline
  é o que não é estilo: valor dirigido por dado (`background="{cor}"`), largura
  com significado de widget (`size` da roda, `width` do campo do spinbox) e tudo
  que é estrutura ou ação.

- **O campo hexadecimal do `ColorDialog` tem rascunho** (`__dialog.value__hex`),
  e só um hexadecimal inteiro comete a cor — é o que impede a roda de piscar
  branco durante a digitação. A forma curta (`#f0a`) fica de fora de propósito:
  ela é também o meio do caminho de quem digita seis.

- **As quatro armadilhas silenciosas do motor estão agora no `PRIMITIVAS.md`**,
  com o teste que pega cada uma: olhar a **árvore avaliada** (o ramo existe? o
  `value_var` é o nome que você escreveu?) em vez de escrever a chave e lê-la de
  volta, que é o teste que passa com o widget quebrado.

---

## [0.94.0] — 2026-09-07

**Onda 8** do `PLANO_WIDGETS.md`: o diálogo que carrega markup — e os seis
widgets que saem dele. Com ela a §2.10 (diálogos) vai de 9/14 para **13/15** e a
§2.8 (navegação) fecha o último 🟡; o catálogo Qt de superfície sai de ~69% para
**~74%**.

```text
Habilitador — o modal ganha CORPO e RETORNO   (motor: dialogs.rs, lib.rs, luau/)

1. Dialog          — o `<dialog>` próprio, que é o QDialog     (motor + tag)
2. InputDialog     — pede texto, número ou item de lista       (diálogo)
3. ProgressDialog  — progresso cancelável                      (diálogo)
4. ColorDialog     — roda/HSV/hex, sobre o canvas da Onda 7    (diálogo)
5. StackView       — o QStackedWidget, formalizado             (builtin)
6. Wizard          — passos com voltar/avançar/finalizar       (builtin + prim)
```

O `DIALOGS.md` abria dizendo que um diálogo é *"construído inteiramente em Rust,
sem markup"*. Isso valia enquanto todo diálogo era uma caixa de mensagem; deixa
de valer no instante em que um precisa de um **campo**. O `QInputDialog::getText`
é um `QLineEdit` dentro de um cartão, e o motor já sabia desenhar `<textinput>`,
estilizá-lo pelo `.gss` e ligá-lo a uma chave.

### Adicionado
- **Corpo em markup no `DialogSpec`** (`body: Option<String>`). O campo guarda o
  **nome de um template**, não o markup: `GlacierUI::render(nome)` já montava
  qualquer template avaliado, então o habilitador custou **um parâmetro e uma
  chamada**. O diálogo deixou de ser um segundo caminho de render e virou uma
  moldura em volta de um. Duas consequências: o conteúdo do modal passa a ser
  estilizável pelo `.gss` como qualquer tela, e o lado Luau passa a alcançá-lo.

- **`<dialog name="…">`** — a classe-base que o catálogo nunca listou. Uma
  declaração do `<resources>`, ao lado do `<component name="…">`, com
  `title`/`message`/`icon`/`buttons`/`dismissible` e o conteúdo como corpo da
  tag. O corpo é registrado como um template comum sob o mesmo nome, que é o que
  faz os caminhos declarativo e Rust chegarem ao mesmo lugar.

- **A ação `dialog:`** — a terceira família de prefixos, depois do `app:` (0.63)
  e do `::` de dono. `dialog:nome` abre, `dialog:close` fecha, e vale em qualquer
  rota que produza uma ação — inclusive no botão de outro diálogo, que é como um
  modal encadeia noutro. Até aqui, abrir um modal exigia Rust ou Luau: uma tela
  puramente declarativa não conseguia.

- **`DialogOutcome`** — o retorno de um diálogo suspensivo deixou de ser um
  `bool`. `Confirmed(bool)` é o `confirm{}`, `Value(String)` é o `prompt{}`, e
  `Cancelled` é o `nil` da desistência — a convenção que o `open_file()` já
  usava, e que separa "não respondeu" de "respondeu vazio".

- **`prompt{}` no Luau** — o `QInputDialog`. As quatro variantes estáticas do Qt
  (`getText`/`getInt`/`getDouble`/`getItem`) são **um** diálogo com corpos
  diferentes: `kind = "text"|"int"|"double"|"item"` escolhe entre `<textinput>`,
  `<spinbox>` e `<select>`, três tags que já existiam.

- **`progress{}`/`progress_set()`/`progress_close()`** — o `QProgressDialog`, e o
  único da família que **não suspende**: ele acompanha um trabalho que continua
  rodando. O progresso mora numa **chave**, não no `DialogSpec` — se morasse
  nele, cada tique reconstruiria a especificação e o cartão (e `show_dialog`
  *substitui* o diálogo, então cada 1% seria um diálogo novo). Sem `value` a
  barra nasce indeterminada, com o `<spinner>` da 0.66. O cancelamento é uma
  **ação comum** (`on_cancel`), não um mecanismo novo.

- **`pick_color{}` e `<colorwheel>`** — o `QColorDialog`, que ficou de fora da
  Onda 7 por tamanho. Anel de matiz (180 setores — o `canvas` do `iced` não tem
  gradiente angular) mais o quadrado saturação × valor. O diálogo é um `prompt`
  cujo campo é uma roda: mesma porta, mesmo retorno, um lugar a menos onde um bug
  de cancelamento pode morar. A primitiva também vale avulsa, fora de diálogo.

- **`<stackview>`** — o `QStackedWidget`, o 🟡 mais antigo da §2.8. É `<tabs>`
  **sem a barra**, com o mesmo nome dinâmico de slot da 0.92: a página é
  escolhida por **nome**, não por posição numa escada de `se`.

- **`<wizard>` e `<wizardnav>`** — o `QWizard`, que no Qt **é** um `QDialog`.
  Saiu em **dois**, e é a descoberta da onda: um wizard hospeda páginas (slots →
  builtin) mas precisa saber qual passo é o primeiro (conta → primitiva). O
  critério que sai disso: *slots pedem builtin, contas pedem primitiva, e um
  widget que precise dos dois é dois widgets*. As quatro regras — voltar inerte
  no primeiro, finalizar no último, travar sem `valid`, saturar nas pontas —
  vivem em `wizard::Plano`, separadas do render para serem testáveis.

- **`examples/onda8` e `examples/onda8_luau`** — o lado declarativo (o
  `<dialog>` no `.gv`, o wizard, a roda avulsa) e o lado suspensivo (`prompt`,
  `progress`, `pick_color`, `confirm`).

### Notas
- **As chaves `__dialog.*` são apagadas quando o diálogo fecha.** O corpo é
  avaliado no contexto do app — é isso que faz um diálogo com campo dispensar
  estado por instância —, e o preço é que a chave sobreviveria ao diálogo: sem a
  limpeza, a segunda abertura viria preenchida com a resposta da primeira. A
  limpeza roda **depois** de a resposta ter sido lida.

- **Três reclassificações, e de um tipo novo.** O catálogo marcava
  `InputDialog`, `ProgressDialog` e `ColorDialog` com `●` ("exige estado por
  instância"). As dez reclassificações anteriores deste documento descobriram
  que o estado era o *valor*; esta é mais barata de checar: o diálogo é
  **singleton** no motor (`dialog: Option<DialogSpec>` — um campo, não um mapa),
  então um widget que não pode existir duas vezes não pode ter estado *por
  instância*, e isso se lê no tipo.

- **Um `<slot>` não atravessa a fronteira de um componente aninhado**, e falha em
  silêncio. A partição acontece uma vez, sobre os filhos crus de quem escreveu a
  tag; um `<StackView><slot name="x"/></StackView>` entrega ao StackView um filho
  já resolvido e sem etiqueta, e o `<slot>` do template dele não acha com que
  casar — página em branco, sem erro. Registrado em `PRIMITIVAS.md`.

- **`FontDialog` e `FontSelect` continuam fora, e o motivo não é o diálogo.** O
  motor conhece duas fontes (`font_for` em `widget.rs`) e `font="bold"` nem é
  família, é peso; o `iced` não enumera as do SO. Os dois esperam um item de
  **Motor** — registro de famílias — que o §3 do plano nunca listou.

- **O campo hexadecimal do `ColorDialog` tem rascunho.** `__dialog.value__hex`
  guarda o texto em digitação e `__dialog.value` a cor cometida; só um
  hexadecimal **inteiro** comete, e por isso a roda não pisca enquanto alguém
  digita `#ff8800`. A forma curta (`#f0a`) fica de fora de propósito: ela é
  também o meio do caminho de quem digita seis, e lê-la como cor trocaria um
  piscar branco por um piscar amarelo. `color_picker::hex_completo` é a regra.

- **Campos de diálogo que não gravavam nada.** Um `<TextInput>`/`<Select>`
  **nunca** escreve a chave sozinho — ele despacha `onChange`, e sem a prop a
  ação sai vazia, é roteada para a tela ativa e não trata nada. Os campos do
  `__InputDialog` (e os do `examples/onda8`) eram decorativos: mostravam o valor
  inicial, aceitavam digitação e devolviam o valor de antes. Agora despacham
  para o `update` do próprio corpo.

  O `onChange` do corpo traz o namespace escrito à mão (`__InputDialog::editar`)
  porque um corpo de diálogo é montado por `render(nome)` como template **de
  topo**, não inlinado numa tela — então a avaliação não tem dono para prefixar,
  e uma ação nua vai parar na tela errada.

### Quebras
- `Component::resume_dialog` recebe `DialogOutcome` no lugar de `confirmed:
  bool`. Só a `LuauComponent` implementava; um `Component` Rust que o tenha
  sobrescrito troca a assinatura e casa em `DialogOutcome::Confirmed(b)`.
- `dialogs::overlay` recebe um terceiro argumento (`body: Option<Element>`).
  Chamada interna do motor; passe `None` para o comportamento anterior.
- `DialogAction::ShowResumable` ganhou um terceiro campo (a chave de retorno,
  `Option<String>`). Enum interno, exposto só por `pub(crate)`.

---

## [0.93.0] — 2026-09-06

**Onda 7** do `PLANO_WIDGETS.md`: o `canvas` — e os sete widgets que saem dele.
Com ela a §2.13 (gráficos), a única categoria do catálogo que estava em **0/6**,
vai para 5/6, e a §2.3 perde três ⬜.

```text
Habilitador — o canvas como CAPACIDADE, não como tag   (motor, `src/canvas.rs`)

1. Dial       — o knob rotativo                        (primitiva)
2. Gauge      — o medidor de arco, com faixas          (primitiva)
3. LcdNumber  — sete segmentos                         (primitiva)
4. Sparkline  — a linha sem moldura                    (primitiva)
5. LineChart  — a linha com eixos                      (primitiva)
6. BarChart   — barras                                 (primitiva)
7. PieChart   — setores, e a rosquinha                 (primitiva)
```

### Adicionado
- **O `canvas` como capacidade do motor** (`src/canvas.rs`). A tradução literal
  do `QGraphicsView` seria um `<canvas>` com callback de desenho em Rust; isso
  devolveria ao app um bloco imperativo que o `.gv` não lê, o `.gss` não
  estiliza e o Luau não alcança — três regressões para ganhar uma. O que mora no
  módulo é o que **mais de um** widget usa: arco e anel (por polilinha), a
  leitura de uma chave como série (`[1,2,3]` ou `[{label,value}]`, a mesma
  convenção `items` do `<select>`), a escala 1·2·5 de um eixo, a tabela de sete
  segmentos e o número compacto (`1.2k`). O `<canvas>` avulso segue catalogado
  em P3; se sair, sai como vocabulário declarativo.

- **`<dial>`** (`<knob>`) — o `QDial`. Arrasta o anel, clica num ponto dele ou
  rola a roda; o valor vai para a chave que o markup nomeia. `min`/`max`/`step`,
  `notches`, `showValue`, `readonly`, `onChange`/`onRelease`.

- **`<gauge>`** (`<medidor>`) — o medidor de arco, apresentacional: faixas
  coloridas (`bands`, JSON no atributo ou nome de chave), agulha, unidade e
  legenda. `start`/`sweep` em graus fazem meio-arco.

- **`<lcdnumber>`** (`<lcd>`) — sete segmentos. O valor é lido como **texto** e
  só vira número formatado quando parseia como tal, que é o que deixa um `12:34`
  de relógio passar inteiro; `.`, `,` e `:` ocupam menos que um dígito, como num
  mostrador de verdade.

- **`<linechart>` e `<sparkline>`** — a mesma primitiva, outros defaults: o
  segundo é o primeiro sem moldura. Eixos com escala arredondada para fora,
  grade, área e pontos. `min`/`max` vazios são automáticos; escritos, **fixam** a
  escala — dois gráficos lado a lado com escalas automáticas diferentes são a
  forma clássica de mentir com um painel sem querer.

- **`<barchart>`** — a base é sempre o **zero** quando `min` não é declarado:
  um gráfico que começa em 40 exagera a diferença entre 41 e 42, e é o erro de
  leitura mais comum que um painel produz. `colorful` dá uma cor por categoria.

- **`<piechart>` e `<donut>`** — a mesma tag, o buraco aberto (o mesmo atalho
  que `<popup>` é para `<popover placement="center">`). Percentual sobre cada
  fatia que tenha espaço, cores da paleta do tema ou do markup.

- **`examples/onda7` e `examples/onda7_luau`** — a mesma tela, com e sem
  `impl Component`. A versão Luau mostra o que a de Rust não mostra: um
  `every(1000, …)` faz o painel andar sozinho (relógio, CPU, latência) sem que
  nenhum dos sete widgets saiba que existe um temporizador.

### Corrigido
- **Gráficos e medidores que não desenhavam** (só os rótulos apareciam). Duas
  coisas em série. A primeira é do `iced`: o `iced_tiny_skia` 0.14.0 — o
  renderizador de **software**, onde se cai quando o `wgpu` não sobe — aplica a
  transformação **duas vezes** ao recorte de um grupo de primitivas de `canvas`.
  O primeiro desenho da tela sai cortado, todos os seguintes somem, e o texto de
  todos continua aparecendo. A correção é de uma linha, já está no `master` do
  `iced`, e o repositório a carrega em `vendor/iced_tiny_skia` (com
  `[patch.crates-io]`) até a 0.14.1 sair — ver `vendor/iced_tiny_skia/PATCH.md`
  e `TROUBLESHOOTING.md`.

  A segunda era nossa: `Builder::arc` do `iced` faz `move_to` **sempre**, então
  dois arcos no mesmo `Path` viram sub-caminhos soltos e o `close()` não fecha
  nada. Um anel montado como "arco externo de ida, arco interno de volta"
  preenchia errado — fatias de pizza com pedaço faltando perto do centro, faixas
  de `<gauge>` enchendo até o miolo. `arco`/`anel` passaram a desenhar por
  polilinha, um segmento por grau.

### Decidido
- **§4, gráficos: `canvas` na mão, e não `plotters`** — a decisão que o plano
  deixava aberta desde a primeira revisão. Três razões, em ordem de peso: a
  **cor** (o `plotters` traz o sistema de estilo dele, e um gráfico que ignora o
  `theme.json` é um retângulo estrangeiro no meio do app), a **manutenção** (o
  `plotters-iced` oficial parou no `iced 0.13`; para o 0.14 só existe um fork de
  comunidade, e a §2.13 inteira ficaria atrás dele a cada bump) e o **tamanho**
  (este crate já compila `wgpu`, `naga`, Luau e os codecs estaticamente). O que
  o `plotters` traria de graça coube em duzentas linhas que servem os quatro
  gráficos.

- **Nenhum dos três medidores era `●`.** O catálogo marcava o `Dial` como
  "exige estado por instância" e classificava os três como componente. O valor
  sempre coube numa chave que o app nomeia; o único estado interno de verdade —
  o arrasto em curso — vive no `canvas::Program::State`, que o `iced` dá por
  widget. É a **terceira** reclassificação desse tipo (Spinner 0.66, Rating
  0.85), e já virou regra escrita no `PRIMITIVAS.md`.

### Nota para quem escreve tag nova
Um **substantivo comum não pode virar tag**. `<linha>` chegou a ser apelido do
`<linechart>` e roubou o nome de todo componente chamado `Linha` — o parser
mapeia a tag **antes** de procurar componentes, então um
`<component name="Linha">` do app passava a ser ignorado em silêncio. Valia
igual para `<display>`, `<barras>` e `<pizza>`. Os apelidos em pt-BR das sete
tags ficaram em nomes que ninguém usaria para um componente próprio
(`grafico_linha`, `medidor`, `minigrafico`), e há teste para isso.

## [0.92.1] — 2026-09-06

### Corrigido
- **Os painéis que flutuam não escurecem mais até ficar pretos.** A lista de
  sugestões de um `<autocomplete>` aberto ia ficando mais escura a cada quadro
  até virar um retângulo preto; o mesmo valia, pela mesma razão, para o cartão
  de um `<dialog>` e para um toast. O detalhe que denunciava o mecanismo: as
  linhas por onde o cursor passava voltavam ao normal e as outras continuavam
  escurecendo — e com a lista filtrada até sobrar **uma** opção o efeito não
  aparecia, porque a única linha é sempre a realçada e a realçada desenha fundo
  opaco todo quadro.

  A causa não é do widget: é o driver. Nos Vulkan incompletos da Mesa (Intel Ivy
  Bridge/Haswell — a mesma família da corrupção no resize já descrita no
  `TROUBLESHOOTING.md`) o corpo do container é repintado a cada quadro, mas o
  **quad da sombra** — preto translúcido — não é apagado junto: ele se soma ao
  que já estava ali, e onze quadros de preto a 0,35 já são um painel
  praticamente preto. Onde algo opaco é redesenhado por cima, a conta zera; onde
  nada é, ela acumula. O mesmo binário com `WGPU_BACKEND=gl` renderiza a sombra
  correta e estável, que é o que fecha o diagnóstico.

  Os três painéis perderam a `shadow` e passaram a elevar por **fundo opaco mais
  claro** (`background.weak`) mais a borda que cada um já tinha — cores opacas
  não acumulam em driver nenhum. Vale para as duas pontas do motor, Rust e Luau:
  os painéis são do motor, não do exemplo. `TROUBLESHOOTING.md` ganhou a seção
  com o sintoma, a causa, o diagnóstico de dois minutos (sombra vermelha sobre
  fundo verde) e a regra que sai daí: numa camada que flutua, prefira elevar com
  cor de fundo a elevar com sombra.

## [0.92.0] — 2026-09-04

Ondas **5 e 6** do `PLANO_WIDGETS.md`, e com elas a fila viva da §6.2 fica
cumprida. Treze widgets, três itens de motor — e as duas ondas juntas levam o
catálogo de ~53% para ~64% da superfície do Qt.

O que une a Onda 5 é uma pergunta: *de quem é este conteúdo?* A página de uma
aba e o painel que flutua eram, até aqui, coisa da tela — um `se`/`senão` para a
página, uma camada empilhada para o painel. Agora moram dentro do widget. A
Onda 6 é o outro regime: **uma** medição de colunas, e os widgets de model/view
que saem dela.

Exemplos novos: `cargo run --example onda5` · `onda5_luau` · `onda6` ·
`onda6_luau` — cada onda em duas versões, uma com `impl Component` em Rust e
outra com o mesmo markup e um `scripts/app.luau` no lugar.

### Adicionado

#### Onda 5 — o conteúdo que sai da tela e entra no widget

- **`<tabs>`: o `QTabWidget` inteiro, barra mais página.** A `<tabbar>` da 0.65
  entregava só a fileira; o conteúdo continuava trocando por `se`/`senão` na
  tela, o que obrigava a escrever a lista de abas **duas vezes**. Agora
  `addTab(widget, "Geral")` do Qt é `<template slot="geral">`:

  ```xml
  <tabs value="aba" active="{aba}" items="abas">
      <template slot="geral"> … </template>
      <template slot="rede">  … </template>
  </tabs>
  ```

  O que faltava não era o estado por instância, como o plano dizia desde a 0.65:
  era **interpolar o nome de um slot**, uma linha no `eval.rs`. Fecha o 🟡 mais
  visível do catálogo.

  O preço, que não é escondido: o conteúdo de **todas** as abas é avaliado (a
  partição de slot acontece uma vez, na fronteira do componente); só a ativa é
  renderizada. Para uma aba com conteúdo caro de avaliar, a `<tabbar>` sozinha
  com `se`/`senão` continua existindo e continua correta.

- **`<popover>` e `<popup>`: o painel que flutua, ancorado ou centrado.**

  ```xml
  <popover value="menu_usuario" placement="bottom" align="end">
      <button slot="anchor" text="Antônio ▾" />
      <column class="painel"> … </column>
  </popover>
  ```

  A âncora é o **layout do gatilho**, não a posição do cursor (que é o que o
  `src/menu.rs` usa): o painel acompanha o botão quando a tela rola, e é medido
  contra o tamanho da janela **antes** de ser posicionado — então virar para o
  outro lado quando o rodapé (ou a borda direita) corta é uma conta, não um
  chute.

  Quem abre e fecha é o widget, **sem uma linha de app**: pressionar o gatilho
  abre, clicar fora fecha, Esc fecha. Abrir não consome o evento (o botão
  continua disparando o `on_click` dele); fechar consome, que é o que impede um
  gatilho de alternância de reabrir o painel no mesmo quadro — e é o
  comportamento de um menu de sistema.

  `<popup>` é a mesma primitiva sem âncora: centrada na janela, e **sem** a
  modalidade de um `<dialog>`.

- **`<autocomplete>` / `<completer>`: filtrar enquanto se digita.** Recorta a
  lista sozinho, sem acento e sem caixa (`"sao paulo"` acha `"São Paulo"`); ▲▼
  navegam, Enter aceita, Esc desiste. As três teclas **ganham do campo focado**
  porque quem as recebe é o overlay, que vem antes na ordem de eventos do
  `iced` — não há listener global envolvido. `filter="false"` desliga o recorte,
  para quem busca no servidor.

- **`calendarPopup` no `<dateedit>`.** O último buraco do foco declarado do
  projeto: a linha do `QDateEdit` estava ✅ desde a 0.68 carregando um "falta a
  variante `calendarPopup`" desde então. Um botão 📅 ao lado das setas abre a
  **mesma** grade do `<calendar>` ancorada ao campo; escolher um dia grava e
  fecha no mesmo passo.

- **`<drawer>`: a gaveta lateral.** `<slot/>` + uma chave nomeada + a animação
  do motor. Ela **empurra** o conteúdo ao lado em vez de cobri-lo — quem cobre é
  um `<popover>` colado na borda, e o motor já tem um.

- **`axis="x"` no `<reveal>`.** A peça que faltava para a gaveta: o motor animava
  altura desde a 0.90, e este é o mesmo mecanismo na largura.

- **Nome de slot dinâmico** (`<slot name="{aba}"/>`) e a simétrica do lado de
  quem usa (`slot="{item.id}"` dentro de um `for-each`). Um nome que interpola
  para vazio volta a ser o slot anônimo; um sem balde correspondente cai no
  conteúdo de reserva.

- **A etiqueta `slot` atravessa a avaliação** quando o pai é uma **primitiva**
  (numa fronteira de componente ela continua sendo consumida pela partição, como
  sempre). É como o `<popover>` separa o gatilho do painel.

#### Onda 6 — a grade: uma medição, seis widgets

- **`<grid>` (`QGridLayout`), com colunas medidas.** A largura de uma coluna é o
  **máximo das células dela** — o que uma `<row>` de `<column>`s não consegue
  fazer, porque cada coluna mede só os próprios filhos e a segunda linha sai
  desalinhada da primeira no primeiro texto longo.

  ```xml
  <grid columns="3" spacing="8">…</grid>            <!-- três colunas medidas -->
  <grid columns="140 fill 80" spacing="12">…</grid>  <!-- trilhas declaradas -->
  ```

- **`<tableview>` e `<tableheader>` (`QTableView`/`QHeaderView`).** Cabeçalho e
  corpo são a **mesma grade**, que é o que os mantém alinhados sem ninguém
  combinar nada. Ordenação clicando no cabeçalho (de novo inverte), **numérica**
  quando os dois lados parseiam como número — sem isso, uma coluna de contagem
  coloca `"10"` antes de `"9"`. Seleção simples ou múltipla (conjunto nomeado, o
  mesmo do `<listview>`). Colunas redimensionáveis por arrasto quando há
  `widths=`.

- **`<treeview>` (`QTreeView`).** Recursão sobre a coleção mais um **conjunto
  nomeado** de nós abertos (`abertos="raiz,raiz/src"`) — nunca esteve preso ao
  estado por instância, como o §3 do plano dizia. A identidade de um nó é o
  **caminho**, então um `id` repetido em ramos diferentes não colide.

- **`<columnview>` (`QColumnView`).** A navegação Miller do Finder: uma lista por
  nível, a trilha inteira acesa até a folha.

- **`<flow>` / `<wrap>`.** A fileira que quebra linha. Não passa pela medição da
  Onda 6, ao contrário do que o plano previa: o `Row::wrap()` do próprio `iced`
  já fazia isso.

- **`EngineMessage::PatchThen`.** Grava um punhado de pares no contexto e só
  então despacha a mensagem interna — para o caso em que um widget precisa mexer
  numa chave *do motor* no mesmo passo em que avisa o app.

### Corrigido

- **Uma célula `height="fill"` dentro de um `<scrollable>` não faz mais a linha
  medir infinito.** O teto vertical de um scrollable é infinito, e um filho que
  se declare `Fill` mede infinito com ele — o que empurrava tudo o que viesse
  abaixo para fora da tela. Uma tabela aparecia **vazia, sem erro nenhum**. É a
  gêmea da armadilha do `Length::Fill` no wrap de background que o
  `PRIMITIVAS.md` já registrava, do outro lado do eixo.

### Quebras

Nenhuma. `NodeType` ganhou variantes e três campos novos (`Reveal::horizontal`,
`DateTimeEdit::{popup, today, min, max}`) — um `match` exaustivo sobre ele em
código de app precisa dos braços novos, mas nenhuma API pública mudou de forma.

---

## [0.91.0] — 2026-09-03

### Corrigido
- **O cursor do `<maskedinput>` para de ficar para trás ao atravessar um
  separador.** Digitando um CPF, a tecla que fecha uma subdivisão (`123` → o
  `4` que vira `123.4`) faz o texto crescer **dois** caracteres — o dígito e o
  ponto que entra na frente dele —, enquanto o cursor do `iced` anda **um**: ele
  edita a string que mostra, e quem remascara é o motor. O cursor ficava atrás
  do último caractere e, dali em diante, cada tecla entrava uma casa antes do
  fim: quem digitasse até o fim sem conferir a tela terminava com o valor
  embaralhado. Valia para todas as máscaras com literal (`cpf`, `cnpj`,
  `telefone`, `cep`, `data`, `hora`, `cartao`), e portanto para os campos das
  duas Ondas 4.

  O motor agora recoloca o cursor a cada tecla. A posição é calculada sobre o
  **dado**, não sobre o texto — quantos caracteres crus existem antes do cursor,
  e onde essa mesma quantidade termina no texto remascarado —, então a mesma
  conta serve para digitar no fim, corrigir no meio e colar o valor inteiro. A
  posição do cursor do `iced`, que o `on_input` não entrega, é inferida do
  prefixo e do sufixo que a string editada ainda tem em comum com a anterior.

- **Uma tela cujo conteúdo é um widget de `<slot/>` volta a reavaliar.** Numa
  tela mínima com só um `<accordion>`, mudar a chave depois da primeira
  avaliação — por `define_data` ou por clique — atualizava o contexto e a tela
  ficava congelada no estado antigo, para sempre.

  A causa não era do accordion: era um **quadro de leituras vazado** no
  `eval.rs`. O uso de um componente abre um quadro para reunir as dependências
  da expansão e o fecha ao guardar a entrada de cache — só que o uso **com
  conteúdo de slot** não entra no cache (o conteúdo é avaliado do lado de fora)
  e não fechava o quadro. O quadro órfão continuava no topo da pilha e passava a
  receber as leituras de todo o resto da avaliação, inclusive as da tela; no
  fim, o que voltava como "dependências da tela" eram as props locais do widget
  (`spacing`, `width`, …), que não existem no contexto do app e portanto nunca
  mudam — a pergunta "algo de que esta tela depende mudou?" respondia **não**
  para sempre.

  Era pré-existente e silencioso: nada falha, a tela só para. O `<groupbox>`
  escapava por acaso — as props que vazavam no lugar tinham valor, nunca batiam
  com o contexto, e a tela era reavaliada a cada mensagem (correta, e cara). Um
  `debug_assert` no fim de `evaluate_template` agora exige a pilha de quadros
  vazia, para que o próximo desbalanceamento apareça no primeiro teste que
  rodar em vez de virar uma tela congelada.

- **O rating de dez estrelas das duas Ondas 4 tinha chave própria a menos.** Os
  três `<rating>` do exemplo dividiam a chave `nota`, mas o do meio é `max="10"`
  — clicar na 7ª estrela dele escrevia `7` na nota que o de cinco mostra, e o
  rótulo ao lado passava a dizer "7 de 5", "8 de 5", "9 de 5". Escala diferente
  pede chave diferente: o de dez agora grava em `nota_ampla` e traz o próprio
  rótulo, `{nota_ampla} de 10`. O terceiro continua em `nota`, de propósito —
  ele é `readonly` e tem a mesma escala do primeiro, e é exatamente isso que ele
  existe para demonstrar. O widget nunca esteve errado: ele já limita o que
  desenha ao próprio `max`.

### Quebras
- `EngineMessage` ganhou a variante `MaskedEdit` (a edição de um
  `<maskedinput>`: a mensagem que grava o valor, mais o cursor a recolocar). Um
  `match` **exaustivo** sobre `EngineMessage` no app precisa de um braço a mais;
  quem repassa a mensagem a `GlacierUI::dispatch` — o caminho normal — não muda
  nada. Quem escuta o campo continua recebendo o `onChange` com o valor cru,
  como antes.

## [0.90.0] — 2026-09-03

### Adicionado
- **`<accordion>` e `<toolbox>` abrem e fecham animados.** O corpo de uma seção
  deslizava para dentro e para fora entre dois quadros — aparecia e sumia de
  estalo, porque era um `<template if>` que existia ou não existia. Agora ele
  desliza em **180ms** (`EaseOutCubic`), com o que transborda recortado.

  `duration="0"` no item desliga a animação e devolve o comportamento anterior;
  qualquer outro valor (em ms) muda o tempo.

- **`<Reveal>`** (aliases `<Collapse>`, `<Revelar>`, `<Sanfona>`): a primitiva
  por trás disso, disponível solta para qualquer conteúdo dobrável.

  ```xml
  <Reveal open="{mostrar}" duration="180">
      <Column padding="12">…</Column>
  </Reveal>
  ```

  `open` é o **valor** (`true`/`false`, ou um `{var}` interpolado), não o nome
  de uma chave: o que abre uma seção quase nunca é um booleano solto — é uma
  comparação (`contains`/`equals`) que o `<template if>` resolve e entrega
  aqui já como literal.

  É a terceira animação do motor (depois do knob do `<Toggle>`, 0.52, e do
  `<Spinner>`, 0.53) e a **primeira que anima o layout** em vez do desenho:
  a altura do nó muda a cada quadro, o que exige `shell.invalidate_layout()`
  junto do `request_redraw()` — sem isso o `iced` reusa a medida do primeiro
  quadro e a tela fica parada. `ANIMACOES.md` ganhou essa quinta peça do
  padrão, e `PRIMITIVAS.md` a regra que a resume: **se o widget precisa de um
  relógio, é primitiva** — um builtin não tem onde guardar progresso entre
  rebuilds da view nem como pedir o quadro seguinte.

### Ferramenta
- **A extensão Glacier View reconhece `<reveal>`** (v0.13.0): a tag entra na
  lista de nativas — realce, autocompletar e o verbete no manual embutido, com
  o par `open`/`duration` e as duas ressalvas que se paga por não saber (o
  filho existe fechado; fundo e borda vão nele, não no `<reveal>`). A CLI que a
  embute sobe junto (**glacier-cli 0.3.1**).

### Mudou
- **O corpo de uma seção fechada agora existe na árvore avaliada**, dentro de
  um `<Reveal open="false">`. É o que a animação de **fechar** exige: um nó que
  não está na árvore não tem altura de onde encolher. Ele não é desenhado nem
  recebe clique/foco, mas é montado e medido a cada quadro — para um corpo
  caro, `virtualize` na lista lá dentro continua sendo a saída.

  Quem inspeciona a árvore (teste, script, ferramenta) e usava "o texto do
  corpo apareceu?" como sinal de seção aberta precisa passar a olhar o `open`
  do `<Reveal>`. Os dois braços do `<accordionitem>` têm de propósito a **mesma
  forma** — cabeçalho + `<Reveal>` —, porque o `iced` casa o estado do widget
  por posição na árvore; um braço com um filho a mais e a animação some.

## [0.89.0] — 2026-09-03

### Adicionado
- **Todo builtin aceita uma classe por nó de dentro.** `class` no uso de um
  componente aplica na raiz expandida e só nela (0.69) — o que é o certo, mas
  deixava sem resposta o pedido mais comum de quem adota a biblioteca: *"quero
  este item de lista com a cor do meu tema"*. O `<SpinBox>` tinha `field_class`
  desde a 0.69 e ficou sozinho nele por vinte versões; agora é o padrão dos
  quatorze widgets.

  O sufixo é sempre `_class` e o prefixo nomeia o alvo:

  | widget | props |
  |---|---|
  | `<Badge>` | `text_class` |
  | `<Avatar>` | `image_class`, `fallback_class`, `initials_class` |
  | `<AccordionItem>` / `<ToolBoxItem>` | `head_class`, `mark_class`, `title_class`, `sub_class`, `body_class` |
  | `<ButtonBox>` | `accept_class`, `reject_class`, `destructive_class` |
  | `<Card>` | `header_class`, `title_class`, `subtitle_class`, `body_class`, `footer_class` |
  | `<Frame>` | `box_class`, `content_class` |
  | `<GroupBox>` | `frame_class`, `header_class`, `title_class`, `actions_class`, `content_class` |
  | `<ListView>` | `list_class`, `item_class`, `selected_class`, `label_class`, `sub_class` |
  | `<RadioGroup>` | `option_class`, `options_class` |
  | `<SpinBox>` | `field_class`, `step_class`, `glyph_class` |
  | `<StatusBar>` | `bar_class`, `message_class`, `content_class` |
  | `<TabBar>` | `tab_class`, `tab_active_class`, `label_class` |
  | `<ToolBar>` | `bar_class`, `content_class` |
  | `<ToolButton>` | `icon_class`, `label_class`, `content_class` |

  A classe injetada entra **depois** da classe da lib na mesma lista, então ela
  redefine o que declara e herda o resto — inclusive os `:hover`. Onde há par
  base/refinamento (`item_class` + `selected_class`, `tab_class` +
  `tab_active_class`), o segundo vence o primeiro. Nó de **raiz** não ganha
  prop: o `class` do uso já o alcança, e é por isso que o `<ToolButton>` — cuja
  raiz *é* o `<Button>` — não tem `button_class`.

- **`examples/onda4_luau`**: a mesma tela da Onda 4 sem um `Component` em Rust.
  O `main.rs` só registra o `.gv`; `init`, as cinco ações e o recorte da página
  moram em `scripts/app.luau`. O markup é o mesmo arquivo, linha por linha — que
  é o ponto: com o Rust reduzido a um `register_component`, fica visível que
  **nenhum dos sete widgets pede script nenhum**.

### Corrigido
- **Um atributo inline que resolve para vazio cai na classe**, em vez de
  apagá-la. `background="{bg}"` num template de builtin vencia a classe mesmo
  quando `bg` não existia — o campo virava `Some("")` e o `or_else` nem era
  consultado, então o widget saía sem fundo nenhum e nenhuma classe (injetada ou
  da lib) pintava. Vale para os campos de estilo resolvidos por classe (largura,
  cor, `padding`, alinhamento, `background`, `border-color`, `cursor`, …), onde
  vazio nunca foi um valor.

  Duas cicatrizes disto sumiram junto: o `<Frame shape="filled">` tinha o braço
  **duplicado** (um com o atributo, outro sem) só para contornar o problema, e o
  `<Avatar>` era o único builtin sem folha `<style>` pela mesma razão. Os dois
  voltaram à forma simples, e os defaults de cor do `<Badge>` e do `<Avatar>`
  saíram do `{prop|#aabbcc}` para uma classe — um default inline resolve sempre,
  e resolvendo sempre ele vencia toda classe. Idem a cor do ícone do
  `<ToolButton>`, que agora sai de `.toolbutton-icon` para o glifo **e** para o
  `<Svg>`, e por isso responde a `icon_class`.

### Mudado
- **Nenhum exemplo pinta mais a janela inteira**, e um teste passa a impedir a
  volta (`tests/exemplos_gv.rs`). Era a regra 1 do `AGENTS.md` que a 0.88
  publicou, e o próprio repositório a violava em **33** `.gv` mais quatro folhas
  — inclusive nos presets do `glacier new`, que ensinavam o hábito a todo projeto
  novo. Cada exemplo ganhou um `theme.json` com a cor que ele pintava; o
  resultado na tela é o mesmo, sem a camada redobrada em cada pixel.

  O `examples/aninhado` era o caso extremo: o botão "Trocar tema" repintava a
  raiz `fill/fill` a cada clique. Trocar a cor da **janela** em runtime é a ação
  builtin `style:<nome>`, que não passa por componente nenhum — o exemplo voltou
  a mostrar só o que existe para mostrar (uma ação do pai que cai no `update` do
  pai), e o `galeria_estilos` continua sendo o da troca de estilo.

- **`examples/onda4` separou markup de estilo.** O `.gv` não tem mais uma cor:
  tudo saiu para `app.gss`, e widget com vários atributos passou a um atributo
  por linha. As classes de nó interno acima são o que tornou a separação
  possível — sem elas, o item de um `<listview>` e a aba de um `<tabbar>`
  continuariam presos aos defaults da lib.

  O que **não** vai para a folha é o que o widget documenta como prop:
  `width` de um `<groupbox>`, `height` de um `<listview>`, `width` de um
  `<spinbox>`. O template deles escreve o campo inline com default
  (`width="{width|fill}"`), e um default inline resolve sempre — a classe do uso
  perde em silêncio. Quando o default é `fill`, o estrago passa do cosmético:
  dois filhos `fill` numa `<row>` sem largura colapsam para zero e a seção some
  da tela, com a árvore avaliada intacta. A armadilha está descrita em
  `BUILTINS.md` e coberta por teste.

- **O `resolve` de estilo interpola a classe antes de decidir buscar folhas.**
  Um `class="{item_class}"` que resolve para vazio devolve o nó ao caminho
  barato, sem o `Vec` de folhas ativas nem as varreduras de regra — é o que faz
  as props novas custarem zero em quem não as usa.

---

## [0.88.0] — 2026-09-03

### Adicionado
- **A CLI passa a gerar um `AGENTS.md`** em todo projeto novo (`glacier-cli`
  0.3.0), com o que a instrumentação da 0.87 mediu — em ordem de retorno, e com
  os números que justificam a ordem.

  O que ele diz, em resumo: **quase nunca é o motor.** Numa tela de 111 nós com
  20 caixas pintadas, pintar custou ~45 ms por quadro e o motor 0,07 ms — seis
  centenas de vezes menos. As três regras que pagam são não repintar a janela
  inteira por cima do tema, empilhar menos camadas na mesma área, e guardar o
  canto arredondado para as caixas pequenas.

  Traz também o procedimento de medida (`GLACIER_PERF` + `GLACIER_PERF_STRESS` +
  `GLACIER_NO_PAINT`) e as **duas armadilhas de leitura** que já custaram
  diagnósticos errados neste próprio repositório: julgar velocidade sem o modo
  estresse (um app ocioso apareceu como "quadro de 19 segundos") e comparar sem
  desligar a pintura.

  Vai no `_comum`, então todo preset o herda; um teste fixa isso.

### Notas
- Aplicado num app real (o `rustploy`), o item 1 sozinho removeu **nove** camadas
  de pintura redundante — a mesma cor do tema repintada por cima, em nove
  regras, com duas empilhadas no mesmo arquivo. Nenhuma mudança visual, e a
  rolagem melhorou de forma perceptível.

---

## [0.87.0] — 2026-09-03

Duas variáveis de diagnóstico — e, com elas, a resposta de uma investigação que
já tinha passado por seis hipóteses erradas.

### Adicionado
- **`GLACIER_PERF_STRESS=1`** — pede um quadro por vsync, para o relatório medir
  **capacidade** em vez de demanda. Sem isto, um app orientado a evento fica
  ocioso entre eventos e o intervalo medido é a espera, não o custo. É o buraco
  que fez a instrumentação apontar "travamento de 19 segundos" para um app
  parado.

- **`GLACIER_NO_PAINT=1`** — o render pula todo fundo, borda e canto
  arredondado. Separa "lento por número de nós" de "lento por área pintada",
  que nenhuma contagem distingue. A tela fica feia de propósito.

  Os dois juntos resolvem em dois minutos o que aqui levou muitas rodadas: rode
  com `STRESS`, anote o intervalo; rode com `NO_PAINT` junto e compare.

### O que eles mediram

Intel HD 2500 (Ivy Bridge, 2012), `examples/componentes_locais` — **111 nós, 20
caixas pintadas**, janela de 900×720:

| | intervalo por quadro |
|---|---|
| Com pintura | 84–111 ms |
| Sem pintura | 49–63 ms |
| Render do motor | **0,07 ms** |

As vinte caixas custam **~45 ms por quadro**: metade do total, e seiscentas
vezes o motor inteiro. Uma tela de 300 nós **sem** fundo roda mais rápido que uma
de 111 nós pintada — o custo é da **área** rasterizada, não do número de nós, e
as camadas se somam por sobreposição.

Isto não é limitação do motor: o mesmo custo aparece em `iced` puro com o mesmo
estilo. O que fazer está em `PRIMITIVAS.md` ("O que custa num quadro") — em
resumo: não pintar a janela inteira por cima do tema, menos camadas sobrepostas,
canto arredondado só nas caixas pequenas.

### Notas
- Vale registrar o erro que atrasou este diagnóstico: o app de controle em
  `iced` puro, usado para dizer "o motor não é o gargalo", **não pintava nada** —
  `container` com padding, sem fundo, sem borda. Comparava-se uma tela crua com
  uma pintada, e a conclusão ("é o hardware") saiu certa pelo motivo errado, o
  que fechou a porta para a causa real por várias rodadas.

---

## [0.86.0] — 2026-09-02

### Adicionado
- **`<component name="X">` dentro do `<resources>`: declarar um componente na
  própria tela.** A terceira forma de ter um componente — as outras duas trazem
  de um arquivo (`<import>`, `<link rel="component">`); esta não traz de lugar
  nenhum, o componente **é** o que está escrito entre as tags.

  ```xml
  <screen title="Serviços" size="900 700">
      <resources>
          <component name="LinhaLog">
              <props>
                  <prop name="hora" />
                  <prop name="texto" />
                  <prop name="nivel" default="info" />
              </props>
              <row spacing="12" align_y="center">
                  <text content="{hora}" color="#6C7086" size="11" />
                  <badge badge_text="{nivel}" />
                  <text content="{texto}" />
              </row>
          </component>
      </resources>

      <column>
          <LinhaLog for-each="log" var="l" hora="{l.hora}" texto="{l.texto}" nivel="{l.nivel}" />
      </column>
  </screen>
  ```

  **Por que.** A maior parte dos componentes de uma tela é pequena e só serve
  àquela tela — a linha de um item, o cabeçalho de um cartão, um rótulo com um
  `<badge>` do lado. Obrigar cada um a virar arquivo troca três linhas de markup
  por um arquivo, um caminho relativo e um `<import>`, e espalha por seis
  arquivos o que se lê melhor num. É a mesma razão de existir um `<style>`
  inline ao lado do `<link rel="stylesheet">`: a forma curta para o que é local,
  o arquivo para o que é compartilhado.

  **A casca é a mesma, de propósito.** O que vai entre `<component name="X">` e
  `</component>` é *byte a byte* o que iria num `.gv` próprio: `<props>` e
  depois o layout, montados pela **mesma** função
  (`parser::corpo_de_componente`, extraída do caminho de arquivo justamente para
  os dois partilharem). A única diferença é o `name` — no arquivo o nome vem do
  `<import>` que o traz; aqui ele precisa ser dito. Promover uma declaração a
  arquivo, ou o contrário, é recortar e colar.

  A mesma tag em dois papéis, e o `name` é o que os separa: na **raiz** do
  arquivo, `<component>` é o cabeçalho e não leva atributo nenhum; no
  `<resources>`, leva só o `name` — e sem ele é erro.

  **O que ele não tem:**
  - **`<script>` próprio** — não há arquivo contra o qual resolver um
    `src`/`require`, a mesma limitação do markup inline dos builtins. Na prática
    é o comportamento desejado: as ações escritas dentro de um componente local
    caem no `update` da **tela que o declarou**, que é de quem elas são. O id do
    item viaja dentro da ação, como no `<SpinBox>` (`on_click="detalhar:{s.id}"`).
  - **Escopo** — o nome entra no mesmo espaço de nomes de tudo o mais, com a
    mesma regra do `<import>`: declara se o nome está livre **ou** se hoje ele
    guarda um builtin da lib. Um componente registrado pelo app vence a
    declaração local; um builtin, não.

  Componentes locais se compõem entre si e convivem com `<import>` no mesmo
  `<resources>`. O hot-reload reescreve a declaração ao editar o arquivo — o
  motor guarda quais nomes vieram de uma declaração, e é isso que separa
  "reescrever a minha" de "atropelar o componente de verdade do app".

  Erros de parse, todos posicionados (o sintoma de deixá-los passar é
  silencioso — a tag simplesmente não existe): `<component>` sem `name` dentro
  do `<resources>`, `name` vazio, qualquer outro atributo, e declaração sem
  layout.

- **`examples/componentes_locais`** (`cargo run --example componentes_locais`) —
  três componentes declarados na tela (`Rotulo`, `LinhaLog`, `Metrica`, o
  segundo usando o primeiro) e um quarto vindo de arquivo por `<import>`, lado a
  lado no mesmo `<resources>`, para comparar as duas formas.

- **Extensão do VS Code (v0.12.0)**: completação e diagnóstico de props e
  **ir-para-definição** passam a enxergar um componente declarado no próprio
  documento — sem isso a tag ficaria sem metade do que o editor faz por um
  componente importado. O leitor de `<props>` virou um só, partilhado entre a
  forma de arquivo e a declarada, pelo mesmo motivo do lado do motor: ler cada
  uma com o seu parser é pedir para elas divergirem.

---

## [0.85.0] — 2026-09-02

**Onda 4 do `PLANO_WIDGETS.md`: os widgets que têm função.** Sete itens do
catálogo, e o que os une não é a aparência — é o `update`. Com a onda anterior,
o motor passa de metade do catálogo Qt de superfície pela primeira vez (53%),
tendo consumido **um** habilitador de motor no caminho (o `contains`).

### Adicionado
- **`<pagination>`** — `« ‹ 1 … 4 [5] 6 … 20 › »`. A janela de números anda com
  a página e **gruda nas pontas** (estar na página 1 mostra `1 2 3 4 5`, não
  `3 4 5 6 7`), as reticências só aparecem quando há mesmo algo escondido, e as
  setas ficam **inertes** no limite — o que o `<spinbox>`, por ser builtin, não
  consegue fazer.

  ```xml
  <pagination value="pagina" total="{total_paginas}" />
  <pagination value="pagina" total="{total}" window="3" ends="false" onChange="repaginar" />
  ```

  O widget conta **páginas**, não itens: recortar a lista é do app, porque só o
  app sabe o que é um item.

- **`<listview>`** — a lista rolável cujo item escolhido mora numa chave; o
  `<tabbar>` na vertical, com scroll. Fecha o 🟡 mais antigo da §2.4.

  ```xml
  <listview items="servicos" value="servico" selected="{servico}" />
  <listview items="servicos" value="marcados" selected="{marcados}" mode="multi" />
  ```

  `mode="multi"` guarda um **conjunto** numa chave só (`"api,cache"`) e é o
  primeiro consumidor do `contains` (0.84) — a demonstração de que a seleção
  múltipla nunca precisou de estado por instância, que é o que o
  `PLANO_WIDGETS.md` §3 dizia. Repassa `virtualize` para listas longas.

- **`<accordion>`/`<accordionitem>` e `<toolbox>`/`<toolboxitem>`** — os dois
  modos do mesmo widget: o accordion guarda um **conjunto** de seções abertas,
  o tool box guarda **uma** (e clicar na aberta a fecha).

  ```xml
  <accordion>
      <accordionitem title="Rede" value="abertas" open="{abertas}" id="rede">
          <input value="host" />
      </accordionitem>
  </accordion>
  ```

  **Uma tag por seção, e não uma coleção**, porque o *conteúdo* de cada seção é
  diferente — e nomes de slot são fixos no template do componente (0.67), então
  o widget não pode inventar um por item. É a mesma forma que o Qt usa:
  `QToolBox::addItem(widget, "Título")` também recebe uma seção por chamada.

- **`<buttonbox>`** — `QDialogButtonBox` como widget de tela. Fecha o outro 🟡
  da §2.1.

  ```xml
  <buttonbox accept="Salvar"  on_accept="salvar"
             reject="Cancelar" on_reject="cancelar"
             destructive="Excluir" on_destructive="excluir" />
  ```

  **A ordem é da plataforma, não da tela** — é a razão de o Qt ter um
  `QDialogButtonBox` em vez de um `QHBoxLayout` com dois botões. GNOME/macOS
  põem o afirmativo por último; Windows, primeiro. O widget escolhe por
  `cfg!(target_os)` **em Rust**, dentro do `template()` (que é uma função, não
  uma constante); `order="gnome"`/`"windows"` força. O destrutivo fica na ponta
  oposta em qualquer ordem, junto com o `<slot/>`.

- **`<maskedinput>`** — `QLineEdit` com `setInputMask`: guarda **cru** na chave,
  exibe mascarado. A mesma separação valor/`displayFormat` do `<dateedit>`, e
  pelo mesmo motivo: `"12345678901"` é o que um backend espera, `"123.456.789-01"`
  é o que uma pessoa lê.

  ```xml
  <maskedinput value="cpf" mask="cpf" />
  <maskedinput value="placa" mask="AAA#*##" />
  ```

  Gramática: `#` dígito, `A` letra, `*` alfanumérico; o resto é literal e entra
  **antes** do dado seguinte, nunca pendurado no fim. Presets: `cpf`, `cnpj`,
  `telefone`, `cep`, `placa`, `date`, `hora`, `cartao`. A dica default é a
  própria máscara com `_` no lugar dos símbolos.

- **`<rating>`** — a nota por estrelas, com pré-visualização ao passar o mouse
  (chave global `__rating`, como o hover do `<daterangepicker>`). Clicar na
  estrela já marcada **zera** a nota; `readonly="true"` desenha sem clique nem
  hover, que é o `Rating` de uma lista de avaliações.

- **`decimals` no `<spinbox>`** — fecha o `QDoubleSpinBox`. Sem a prop, as casas
  continuam saindo do `step` como escrito, que é o comportamento de sempre e
  acerta quase sempre; ele errava justamente onde importa: `step="1"` sobre um
  preço formatava `10`, não `10.00`.

- **`examples/onda4`** (`cargo run --example onda4`) — os sete em três abas.

### Notas de projeto

**Dois dos sete não eram builtins.** O plano marcava `Pagination` e `Rating`
como builtins; os dois viraram **primitivas**, pela mesma causa — e é a primeira
vez que uma causa de reclassificação se repete nesta base:

> **Repetição dirigida por um número, não por uma coleção.** O `for-each` do
> motor lê uma chave que guarda um array JSON. A janela `4 5 6` de uma paginação
> e as cinco estrelas de uma nota não existem em array nenhum — são *derivadas*
> de `pagina`/`total` e de `max`. A saída de builtin seria o app calcular o
> array e passá-lo por `items=`, que é exatamente o trabalho que estes widgets
> existem para poupar. Em Rust, é um `for` de uma linha.

A regra fica registrada no `PRIMITIVAS.md` e no `BUILTINS.md`, junto dos outros
dois sinais já conhecidos, porque ela **prevê**: `PageIndicator`, `Grid`
(`columns="3"`) e `Flow`/`Wrap` caem nela antes de alguém escrever uma linha
deles.

O `Rating` teve ainda um segundo motivo, independente e igualmente definitivo: o
**hover**. O motor expõe `on_press`, `on_double_click`, `cursor` e `tooltip` em
qualquer nó, mas não um `on_enter` — e a pré-visualização ao passar o mouse é
metade do que um `Rating` faz.

Com isso, são **seis** widgets que este documento classificou no nível errado
(`TimePicker`, `DateEdit`, `Calendar`, `Accordion`, `Pagination`, `Rating`),
sempre para o mesmo lado: o de superestimar o bloqueio.

### Compatibilidade
- O payload interno do `SpinBox` ganhou um quinto campo
  (`inc:qtd|1|99|1|<decimals>`). Ele pode vir **vazio**, e um payload de quatro
  campos continua sendo lido — um template que o app tenha copiado do widget
  não quebra.

---

## [0.84.0] — 2026-09-02

**Onda 3 do `PLANO_WIDGETS.md`: o calendário.** O foco declarado do projeto —
a §2.5 do catálogo — fecha em **6 de 6**, e fecha do jeito que o plano previu:
uma primitiva, três tags, **zero habilitadores de motor**.

### Adicionado
- **`<calendar>`, `<monthyearpicker>` e `<daterangepicker>`** — a grade do
  `QCalendarWidget`, o seletor de mês/ano e o de intervalo, todos o **mesmo**
  `NodeType::Calendar`, exatamente como `<dateedit>`/`<timeedit>`/
  `<datetimeedit>` são um `NodeType::DateTimeEdit` só:

  ```xml
  <!-- o caso simples: o widget grava a chave sozinho -->
  <calendar value="entrada" today="{hoje}" />

  <!-- com validação: quem grava é o handler -->
  <calendar value="entrada" onChange="validar_entrada" min="{hoje}" />

  <!-- só mês e ano -->
  <monthyearpicker value="competencia" />

  <!-- intervalo, dois meses visíveis -->
  <daterangepicker start="entrada" end="saida" months="2" today="{hoje}" />
  ```

  | tag | o que grava | chave |
  |---|---|---|
  | `<calendar>` | um dia | `YYYY-MM-DD` |
  | `<monthyearpicker>` | um mês | `YYYY-MM` |
  | `<daterangepicker>` | duas datas, em **duas chaves** | `start` e `end` |

  Props: `value`/`start`/`end` (nomes de chave), `onChange`, `today` (o realce
  de hoje), `min`/`max` (dias fora saem inertes), `mode` (`day`/`month`/`year`
  — onde o clique para de navegar e passa a gravar), `month` (chave que dirige
  o mês visível), `first_day`, `months`, `month_names`/`day_names`.

  **A escada de drill-up do Qt** está inteira: clicar no título sobe um degrau
  (dia → mês → ano), descer escolhe o mês/ano visível sem tocar na chave. O
  `<monthyearpicker>` é literalmente essa tela do meio promovida a tag — custo
  marginal zero, que é por que a linha dele subiu de P3 para P2 no plano.

  **O intervalo grava duas chaves separadas**, não `"a/b"` numa só: é o que
  deixa o `date.diff` do Luau ler as duas direto. Entre o primeiro clique e o
  segundo, a faixa sob o cursor é pintada — o hover mora numa chave global
  (`__cal_hover`) e é rastreado **só** enquanto há uma ponta aberta, para não
  cobrar uma mensagem por célula visitada no resto do tempo.

  **O mês visível não é global**, ao contrário do foco de seção do
  `<datetimeedit>`: ele mora em `__cal_<chave>`, derivado da chave editada, e
  duas grades na mesma tela navegam meses diferentes ao mesmo tempo. Sem
  `month=`, o app não configura nada.

- **`contains` no condicional** — o **simétrico** do `one_of` que já existia:
  lá a lista está no markup e o valor da chave é um item; aqui a lista está na
  **chave** e o item está no markup.

  ```xml
  <!-- ctx.abertas = "rede,disco" -->
  <template if="{abertas}" contains="rede"> … </template>
  ```

  É o que dá ao motor o **conjunto nomeado**: várias seções de um accordion
  abertas, uma seleção múltipla, um filtro por tags — coisas que o
  `PLANO_WIDGETS.md` §3 declarava presas ao estado por instância e que nunca
  estiveram. Vírgula, ponto-e-vírgula e espaço valem como separador ao mesmo
  tempo (quem monta o conjunto é código de app), e o item comparado também
  interpola — `contains="{s.id}"` dentro de um `for-each` é a forma que a Onda
  4 vai usar.

  Aliases: `contem`, `contém`, `has`, `inclui`.

- **`days_from_civil`/`dia_da_semana` no lado Rust** (`src/widget.rs`), oito
  linhas ao lado do `dias_no_mes` que o `Instante` já tinha. Com teste contra
  1970, 1900 e 2000: errar a regra do século desloca a grade inteira em
  silêncio, que é o pior modo de falha possível para um calendário.

- **`examples/onda3`** (`cargo run --example onda3`) — as três tags nas três
  abas, todo em Luau. E é em Luau por causa de **uma prop**: `today`. O realce
  de hoje é prop, não relógio — o motor não lê a hora do sistema em lugar
  nenhum, de propósito, e `date.today()` do prelúdio é a linha que fecha esse
  buraco sem uma crate de data no motor.

### Notas de projeto

Três coisas que o `PLANO_WIDGETS.md` afirmava e que a construção corrigiu:

1. O `Grid` (`QGridLayout`) **não era pré-requisito** do calendário. Ele só
   seria, para um *builtin*, cujo template é markup. Em Rust, grade é um `for`
   — é a quarta vez que este projeto descobre que um widget "bloqueado" era, na
   verdade, uma primitiva mal classificada (`TimePicker`, `DateEdit`,
   `Calendar`, `Accordion`).
2. `days_from_civil` **não existia** do lado Rust, ao contrário do que a §4
   dizia; existia só no `prelude.luau`.
3. As células dos meses vizinhos ficaram **inertes**, não
   esmaecidas-e-clicáveis: escolher um dia do mês seguinte teria de mover o mês
   visível *junto com* a escolha, e no modo que delega a escrita o widget não
   pode fazer as duas coisas numa mensagem só.

---

## [0.83.0] — 2026-09-02

### Alterado
- **O `GLACIER_PERF` diz quanto custa cada tipo de mensagem**, não só quantas
  chegaram:

  ```text
  msgs: LuauStream×8 152.3ms tot/19.1 pior  Scrolled×10 0.1ms tot/0.0 pior
  ```

  A contagem sozinha diz **quem** está pedindo quadro; o tempo diz **quanto
  custa**. Uma sem a outra engana nos dois sentidos — uma mensagem barata que
  chega cem vezes por segundo e uma cara que chega três vezes são problemas
  diferentes, com consertos diferentes, e no total agregado as duas somam igual.

  A lista sai ordenada pelo que mais **custa**, não pelo que mais aparece.

  O caso que motivou: um app alimentado por um stream SSE, em que `LuauStream`
  aparecia em toda janela lenta e o `dispatch` chegava a 19 ms — mas o relatório
  não permitia atribuir aquele tempo àquela mensagem, porque contagem e tempo
  eram números separados.

---

## [0.82.0] — 2026-09-02

Correção de **leitura**: o relatório do `GLACIER_PERF` media o intervalo entre
quadros e o apresentava como se fosse custo. Num app orientado a evento esse
intervalo é quase todo **espera** — sem mensagem não há quadro, e o relógio
corre.

### Corrigido
- **O relatório mostra o MIN do intervalo, e quantos quadros saíram colados.**

  ```text
  [glacier perf] 6 quadros 1.15s (5.2/s) | nós 301 | quadro MIN 15.8ms (5 colados)
                 | intervalo 192.5 méd 447.0 p95 447.0 máx [inclui ócio]
  ```

  O **MIN** é o menor intervalo da janela: o quadro que saiu colado no anterior,
  ou seja, o app trabalhando sem folga. Se ele for 16 ms, o app dá conta de
  sessenta por segundo e todo o resto é ócio; se for 200 ms, são 200 ms de
  trabalho. O `colados` diz de quantos quadros essa amostra é feita — com
  poucos, o MIN é frágil.

  A média e o p95 do intervalo continuam no relatório, agora rotulados
  `[inclui ócio]`, porque medem o quanto o app ficou **parado**, não o quanto
  ele demora.

  **O erro que isto causou**, e vale registrar: um app ocioso por dezenove
  segundos apareceu como "quadro de 19004 ms máx" e foi lido — por quem escreveu
  a ferramenta — como um travamento de dezenove segundos. Duas rodadas de
  diagnóstico saíram dessa leitura. A ressalva estava escrita na doc do módulo
  desde a 0.78; escrever a ressalva não impede de ignorá-la, um número que não
  se presta à confusão impede.

---

## [0.81.0] — 2026-09-02

A release em que a instrumentação achou um problema do **próprio motor** — e não
onde se procurava.

### Corrigido
- **O movimento do mouse deixa de forçar um quadro quando não há menu na tela.**

  O motor registrava um listener global de `CursorMoved`, sempre, só para ter a
  âncora de posição de um `<MenuBar>`/`<ContextMenu>`. No `iced`, **cada
  mensagem provoca um quadro**: com o listener ligado, atravessar a tela com o
  cursor fazia o app redesenhar cem, cento e cinquenta vezes por segundo, sem
  nada ter mudado.

  Medido num app real, com a mesma árvore de 301 nós:

  | `CursorMoved`/s | quadros/s |
  |---|---|
  | 63–70 | 60–66 |
  | 89–99 | 6,9–7,9 |
  | 111–147 | 9,3–12,4 |

  Agora o listener só é assinado quando alguma janela tem menu em jogo — um
  `<MenuBar>`, `<Menu>` ou `<ContextMenu>` na árvore avaliada, ou um menu já
  aberto. A varredura acontece junto da coleta que a 0.76 já fazia por árvore,
  sem passada nova. Nova consulta pública: `GlacierUI::precisa_do_cursor`.

  A âncora continua correta: para clicar num menu o cursor precisa chegar até
  ele, e o `subscription` é reavaliado a cada `update`, então o listener já está
  no ar quando o clique acontece.

### Adicionado
- **`GLACIER_PERF` ganha a parcela `app`**: o tempo dos ganchos do aplicativo
  (`GlacierDaemon::on_message`), que rodam na thread da UI logo depois do
  `dispatch`. Antes caíam no `resto` e eram lidos como custo do `iced` — o que
  esconde a pior categoria de travamento: um gancho que pega um lock disputado
  com outra thread para a UI por segundos sem gastar um microssegundo de render
  nem de dispatch.

  As quatro parcelas agora são `render`, `dispatch`, `app` e `resto`.

### Notas
- O que motivou: um app com **45 nós** na tela e o mouse parado registrou um
  quadro de **11,5 segundos** (média 356 ms, p95 30 ms — ou seja, um único
  travamento). Render 0,1 ms, dispatch 0,001 ms. Sem separar os ganchos do app
  do resto, não havia como saber se aquilo era `iced`, driver ou o próprio
  aplicativo.

---

## [0.80.0] — 2026-09-02

### Adicionado
- **`GLACIER_PERF` diz agora quais mensagens chegam**, e quantas de cada tipo:

  ```text
  msgs: CursorMoved×148  ToastTick×4  UiClick×2
  ```

  No `iced`, **toda mensagem provoca um quadro**. Uma tela parada que recebe
  cento e cinquenta mensagens por segundo está redesenhando cento e cinquenta
  vezes sem nada ter mudado — e numa GPU fraca é isso, e não o conteúdo, que
  satura o quadro. Sem saber *qual* mensagem é essa, o diagnóstico para no
  "alguma coisa está pedindo quadro demais".

  A motivação é um caso real: um app com **45 nós na tela** rendendo 3,6 quadros
  por segundo, com 67 a 155 mensagens por segundo e o `resto` (layout, texto,
  GPU) em 99,9% do quadro. Nem o `render` (0,1 ms) nem o `dispatch` (0,001 ms)
  explicavam; a contagem de mensagens é o próximo fio.

  `EngineMessage::nome()` (interno) dá o nome da variante para o relatório.

---

## [0.79.0] — 2026-09-02

Correção da ferramenta que a 0.78 acabou de entregar: ela media uma parcela e
chamava o resto de "fora do motor", atribuindo ao `iced` trabalho que era do
próprio motor e dos handlers do app.

### Alterado
- **`GLACIER_PERF` separa `dispatch` de `resto`.** O intervalo entre dois `view`
  não é só layout e desenho: ele inclui o `update` — o `dispatch` do motor, os
  handlers Luau, a reavaliação da árvore. Chamar tudo isso de "fora do motor"
  era apontar para o `iced` um custo que muitas vezes é do app.

  ```text
  [glacier perf] 58 quadros 1.00s 58.0fps | nós 1682 | quadro 17.2ms méd 21.0 p95 34.1 máx
                 render 0.43 méd 0.71 p95 | dispatch 1.20/quadro (14 msgs, 4.9 máx)
                 resto 15.6ms/quadro (90.7%)
  ```

  Agora são três parcelas, e cada uma aponta para um lugar diferente:

  | Parcela grande | Onde está o problema |
  |---|---|
  | `render` | o motor monta `Element` demais → menos nós (`virtualize`) |
  | `dispatch` | tratamento de mensagem: `update`, Luau, reavaliação |
  | `resto`, com árvore pequena | `iced`/`wgpu`: layout, texto, rasterização |

  Entraram também o **máximo** do quadro e a **mensagem mais cara** da janela:
  uma travada episódica não aparece na média nem no p95, e é justamente ela que
  faz o mesmo conteúdo render a 40 quadros por segundo num instante e a 5 no
  seguinte.

  As chamadas recursivas de `dispatch` (o repasse de ação, a reordenação) vão
  direto ao corpo interno, senão o tempo delas entraria duas vezes.

### Notas
- O que motivou: num app real, com **301 nós**, o relatório da 0.78 mostrava
  render de 0,2 ms e "fora do motor" de 100–190 ms, oscilando entre 40 e 5
  quadros por segundo com a mesma árvore. Custo de pixel não oscila assim — mas
  a ferramenta não sabia dizer se aquilo era `iced` ou `update`, porque somava
  os dois. Agora sabe.

---

## [0.78.0] — 2026-09-02

Release de **ferramenta**: o motor não mudou de comportamento, ganhou um jeito
de responder a pergunta que as três releases de custo anteriores só souberam
responder por inferência — *de um quadro lento, quanto é o motor e quanto é o
resto?*

### Adicionado
- **`GLACIER_PERF=1`**: um relatório por segundo no `stderr`, com o custo do
  render, quantos nós, e — por diferença — quanto do quadro **não** é do motor.

  ```text
  [glacier perf] 58 quadros em 1.00s = 58.0 fps  |  render 0.43ms méd, 0.71ms p95
                 nós 1682  |  motor 2.5% do quadro  |  fora do motor 16.8ms/quadro
  ```

  O motor cronometra a parte dele — percorrer a árvore avaliada e montar os
  `Element`. O que vem depois (medir o layout, moldar o texto, desenhar na GPU)
  acontece dentro do `iced` e do `wgpu`, fora do alcance daqui; mas o intervalo
  entre duas chamadas de `view` é o quadro inteiro, e o que sobra ao descontar o
  render é tudo que não é motor.

  **Por que isso faltava.** A 0.77 nasceu de um sintoma — uma tela rolando a
  poucos quadros por segundo — e o diagnóstico teve de ser montado de fora, com
  medidas sintéticas e eliminação: o render do motor era 2,6% do orçamento, o
  gancho do app 19 µs, a GPU era de 2012. Concluiu-se que o tempo estava no
  layout do `iced`, mas **por inferência**, não por medida. Esta variável mede.

  Ressalvas, que estão na doc do módulo: num app folgado boa parte do "fora do
  motor" é espera pelo vsync, não trabalho (compare rolando e parado); e com
  mais de uma janela as medidas se somam num relatório só.

  Desligada, custa a leitura de um `bool` já resolvido por quadro.

---

## [0.77.0] — 2026-09-02

**Virtualização de lista.** A quarta release de custo, e a primeira que sai de
um sintoma em produção em vez de um perfil: uma tela do `rustploy` com algumas
dezenas de cartões de serviço rolava a poucos quadros por segundo.

O perfil disse que o motor **não** era o culpado — montar os `Element` de 1.682
nós custa 431 µs, 2,6% do orçamento de 60 fps, e as micro-otimizações que
tentei antes moveram isso para 427 µs. O custo estava um andar abaixo: o `iced`
mede e desenha **todos** os filhos de um `<scrollable>`, inclusive os que estão
fora da tela. Nenhuma otimização do avaliador alcança isso; a única saída é não
entregar os invisíveis.

### Adicionado
- **`virtualize="<altura>"`** (`virtualizar`, `itemHeight`) numa coluna dentro
  de um `<scrollable>`: o motor monta só os filhos que caem na janela visível e
  põe, nas pontas, vãos do tamanho exato do que ficou de fora.

  ```xml
  <scrollable height="fill">
    <column spacing="12" virtualize="300">
      <ForEach items="servicos" var="s"> … </ForEach>
    </column>
  </scrollable>
  ```

  | Cartões | Render por quadro, sem | Com |
  |---|---|---|
  | 40 | 182 µs | 48 µs |
  | 80 | 364 µs | 47 µs |
  | 300 | 1,81 ms | **47 µs** |

  O custo do render vira **constante** — 300 itens custam o mesmo que 10 —, e o
  ganho maior é o que a tabela não mostra: o `iced` deixa de medir e desenhar
  290 cartões.

  **A altura é declarada, não medida.** Descobrir a altura real exige o layout,
  que é justamente o trabalho a evitar; é a troca que o `uniformItemSizes` do
  `QListView` faz. Errar o valor não quebra nada — só desalinha a barra de
  rolagem.

  **Três degradações seguras**, todas para "renderiza tudo, como antes": sem
  `<scrollable>` acima, com `virtualize="0"`, ou com a lista já cabendo inteira
  na tela (ali a virtualização só acrescentaria dois vãos).

- **`EngineMessage::Scrolled`**, e o deslocamento de cada `<scrollable>` guardado
  no motor. O `dispatch` grava e volta — **sem reavaliar**, que é a diferença
  entre rolar a 60 quadros e rolar a 6. O aviso de rolagem (`on_scroll` do
  `iced`) só é pendurado quando há uma coluna com `virtualize` logo abaixo:
  cada evento vira uma mensagem, que passa pelo `dispatch` e por qualquer gancho
  que o app tenha ali, e cobrar isso de quem não virtualiza seria piorar o caso
  comum.

### Alterado
- **`parse_length`, `font_for`, `parse_text_align` e `is_truthy` pararam de
  alocar.** Faziam `to_ascii_lowercase()` só para comparar sem diferenciar
  maiúsculas — uma `String` por atributo, por nó, por quadro; numa tela de 800
  nós a 60 fps, ~150 mil alocações por segundo. Trocado por
  `eq_ignore_ascii_case`. Ganho honesto: 431 → 427 µs. Real, grátis, e
  irrelevante perto da virtualização — fica registrado porque a tentação de
  medir o motor pelo que é fácil de otimizar foi exatamente o erro que o perfil
  desfez.

### Quebras
- **`widget::render_node` recebe um `RenderView`** — a sexta posição, com o
  deslocamento de cada `<scrollable>` e a altura da janela. Só alcança quem
  chama `render_node` direto; o caminho normal (`GlacierUI::render`) não muda.

### Notas
- A virtualização é de **render**, não de avaliação: a árvore inteira continua
  avaliada e na memória. Fazer a avaliação seguir a janela economizaria memória,
  mas exigiria reavaliar a cada rolagem — exatamente o que esta versão evita.
- A altura usada como "área visível" é a da **janela do app**, não a do
  `<scrollable>` (que só o layout do `iced` conhece, e perguntar seria
  circular). A conta erra por excesso: monta-se alguns itens a mais, nunca de
  menos.
- Só `Column` virtualiza. `Row` (lista horizontal) usa a mesma aritmética e
  entra quando houver caso de uso.

---

## [0.76.0] — 2026-09-02

A terceira release de custo, e a primeira guiada por **perfil** em vez de
suspeita. As duas anteriores atacaram o que se via lendo o código; esta rodou o
avaliador sob `callgrind` e foi atrás do que a contagem de instrução apontou —
que não foi o que se esperava.

O caminho medido é o mais comum de todos: uma mudança de estado que **não** toca
a lista da tela (mexer num contador, trocar uma aba, chegar um dado de outra
chave). Antes: 1.986M de instruções. Depois: **1.008M** — metade.

### Alterado
- **A lista deixou de ser reparseada a cada avaliação.** Uma coleção mora no
  contexto como texto (`"[{...},{...}]"`) e o `for-each` precisa dela como
  `Value`, então parseava a lista inteira — com um `BTreeMap` por objeto — a
  cada reavaliação, mesmo quando nada nela tinha mudado e **todos** os itens
  vinham do cache. Era **13,8%** de todo o trabalho, jogado fora em seguida.

  Agora o array parseado fica guardado no `EvalCache`, por chave de contexto. A
  validade é conferida **comparando o texto**, não um hash: um `memcmp` de 20 KB
  é ordens de grandeza mais barato que o parse, e não abre a porta que um hash
  de 64 bits abriria — servir a lista velha por colisão, em silêncio.

- **Os mapas internos do avaliador trocaram o SipHash pelo FxHash.** O hash da
  `std` é escolhido para resistir a colisão hostil em mapa alimentado por
  entrada de rede; aqui as chaves são nomes de variável do próprio app e
  caminhos de nó gerados pelo motor. Ele respondia por **18%** do trabalho — com
  o caso mais absurdo sendo hashar um `u64` (o caminho de uma entrada de cache)
  com SipHash.

  São ~30 linhas em `eval.rs`, sem dependência nova. Trocado no cache de
  avaliação, no rastreador de leituras, no cache de JSON acima e **no contexto**
  (ver Quebras).

- **`Reads::record` parou de alocar a cada leitura.** A mesma chave é lida
  muitas vezes por subárvore, e o `entry` da `std` exige a chave *possuída* —
  alocava uma `String` a cada leitura só para descobrir que já havia uma igual.
  Agora consulta antes de inserir: um segundo hash (barato, com o Fx) no lugar
  de uma alocação.

- **As duas varreduras completas da árvore viraram uma, e só quando a árvore
  muda.** A cada reavaliação, o motor percorria a árvore inteira duas vezes —
  uma atrás de `<TextArea>`, outra atrás de `<ComboEdit>` — para sincronizar os
  buffers desses widgets. Quase sempre para não achar nada: a tela típica não
  tem nenhum dos dois. Eram **5,3%**.

  A coleta passou a acontecer **uma vez, junto da avaliação que produziu a
  árvore** (`GlacierUI::tree_bindings`), numa passada só para os dois tipos. Uma
  árvore reaproveitada não é varrida de novo.

### Números

`tests/perf_arvore.rs`, `--release`, mesma máquina. A coluna da 0.73 é a linha de
base de antes das três releases de custo:

| N linhas | acerto de cache | reavaliação completa | memória do processo |
|---|---|---|---|
| 100 | 97 µs (0.75: 242 · 0.73: 834) | 1,09 ms (1,22 · 2,03) | 0,7 MB |
| 500 | **545 µs** (0.75: 1.300 · 0.73: 5.590) | 6,15 ms (6,74 · 12,2) | 4,0 MB (3,5 · 9,8) |
| 2000 | **4,46 ms** (0.75: 10,06 · 0.73: 26,6) | 31,8 ms (33,7 · 53,8) | 15,2 MB (13,9 · 33,4) |

O acerto de cache ficou **2,3× mais rápido que a 0.75** e **6,0× mais rápido que
a 0.73** numa lista de 2000 linhas; numa de 500, **10,3×** contra a 0.73.

**O preço, e ele é real:** guardar a lista parseada custa memória. Numa lista de
2000 linhas o processo subiu de 13,9 para 15,2 MB (+9%) — o array de `Value`
retido, mais uma cópia do texto para a comparação exata. Continua **2,2× abaixo**
da 0.73 (33,4 MB), e a troca é 1,3 MB por 2,3× no caminho mais percorrido do
motor. Se um dia incomodar, o lugar de mexer é a política de descarte do
`EvalCache::json`, que hoje só limpa quando a época avança.

### Quebras

Uma só, e é de **tipo**, não de uso.

- **O contexto virou `glacier_ui::ContextMap`** — o mesmo `HashMap<String,
  String>` de sempre, com o hasher rápido no terceiro parâmetro. Isso alcança
  `GlacierUI::context()`, `eval::process_template` e `EvalCtx::new`.

  `get`, `contains_key`, `insert`, `iter` e companhia **não mudam** — todos os
  52 usos de `.context()` nos testes deste repositório passaram sem edição. Só
  quebra quem **anota o tipo à mão**:

  ```rust
  // antes                                     // agora
  let ctx: &HashMap<String, String> = ...      let ctx: &ContextMap = ...
  fn f(c: &HashMap<String, String>) { }        fn f(c: &ContextMap) { }
  ```

  E, num literal, `HashMap::new()` vira `HashMap::default()` (o `new` só existe
  para o hasher da `std`).

### Notas
- **O que o perfil ainda mostra**, para quem continuar: `EvalCtx::lookup` é
  agora o item isolado mais caro (17%), e é o preço de a resolução de uma chave
  percorrer as camadas antes de cair no mapa. Depois dele vêm as comparações de
  string (6,7%) e a cópia de nós no acerto de cache (5%).
- Continua fora a **virtualização** da lista, pelo mesmo motivo das duas
  anteriores — é funcionalidade, não otimização. Ver `PLANO_WIDGETS.md`, Onda 6.

---

## [0.75.0] — 2026-09-01

A continuação direta da 0.74, e o item que ela mesma deixou anotado como "a
conta que sobra": numa lista, a camada de variáveis de **cada** item era
montada **antes** da consulta ao cache — ou seja, também para o item que ia ser
reaproveitado inteiro e jogada fora em seguida.

### Alterado
- **A camada de um item de `for-each` ficou preguiçosa.** O item permanece como
  JSON e cada `{item.campo}` se resolve na leitura, não na montagem.

  A versão ansiosa fazia, por item e por reavaliação: um `format!("{var}.{k}")`
  e um clone do valor para **cada** campo, mais uma serialização do item inteiro
  para o `{item}` que um `spread=` repassa. Numa lista de 2000 linhas de 4
  campos, 8000 `format!` + 8000 clones + 2000 serializações — em boa parte
  descartados no `continue` do acerto de cache, três linhas abaixo.

  Agora um campo de **texto** — o caso esmagadoramente comum — sai emprestado do
  próprio JSON, sem alocar nada. O que não é texto (número, booleano, o item
  inteiro) materializa uma vez numa `OnceCell` e fica.

  **Por que não bastava consultar o cache antes de montar a camada**, que era o
  conserto óbvio: as dependências de um item incluem os campos dele
  (`("l.nome", "Ana")`) — é exatamente isso que faz o cache perceber que a linha
  3 mudou —, e validá-las exige a camada montada. A preguiça resolve os dois
  lados: a validação lê o que precisa, e só isso.

### Corrigido
- **Menções a KDL na documentação viva.** O motor não parseia KDL — não há
  dependência nem parser —, mas `src/component.rs` e `src/asset_source.rs` ainda
  anunciavam `.kdl` ao lado de `.gv`. As entradas antigas do changelog ficam
  como estão: são registro do que era verdade quando foram escritas.
- **A coluna `RSS` do `tests/perf_arvore.rs` virou `processo`.** Era *Resident
  Set Size*, a memória residente do processo, mas a sigla se lê como nome de
  formato de arquivo ao lado de `.gv` e `.gss` numa tabela. Mesma correção na
  tabela de números da 0.74.

### Adicionado
- **Sete testes que fixam a semântica da camada preguiçosa** (`engine_tests`):
  campo de texto, escalares que não são texto (número/booleano/nulo/decimal),
  o item inteiro de um objeto, o item escalar, campo inexistente, e duas
  armadilhas que só existem porque a resolução virou sob demanda:

  - **prefixo não é campo**: com `var="l"` e um item que tem um campo `ista`, a
    chave de contexto `{lista}` não pode ser lida como `l` + `ista`. O corte de
    prefixo exige o ponto, e o teste vigia isso com o campo homônimo montado de
    propósito.
  - **o cache por item continua correto**: mudar o nome do item do meio de uma
    lista de três muda aquele item e só ele.

  Os dois foram **verificados por mutação**: quebrando o corte de prefixo, e
  fazendo a entrada de cache deixar de listar os campos do item como
  dependência (o erro clássico de quem resolve sob demanda e esquece de
  validar), cada um derruba o seu teste. Um teste que passa dos dois jeitos não
  estava protegendo nada — foi o que aconteceu na primeira versão deles.

### Números

Mesmo aparelho (`tests/perf_arvore.rs`, `--release`), 0.74 → 0.75, e a coluna
de referência da 0.73 para o acumulado das duas releases:

| N linhas | acerto de cache | reavaliação completa |
|---|---|---|
| 100 | 358 → **242 µs** (0.73: 834 µs) | 1,33 → **1,22 ms** (0.73: 2,03 ms) |
| 500 | 1,95 → **1,30 ms** (0.73: 5,59 ms) | 7,60 → **6,74 ms** (0.73: 12,2 ms) |
| 2000 | 12,8 → **10,1 ms** (0.73: 26,6 ms) | 37,7 → **33,7 ms** (0.73: 53,8 ms) |

O acerto de cache — o caminho de uma mudança de estado que não mexe na lista —
ficou **2,6× mais rápido que a 0.73** numa lista de 2000 linhas, e **4,3× numa
de 500**. Memória não muda nesta release: a 0.74 já tinha feito essa parte.

### Notas
- Continua fora a **virtualização** da lista, pelo mesmo motivo da 0.74: é
  funcionalidade, não otimização (pede realimentação de rolagem, que o motor não
  plumba), e o lugar dela é junto do `TableView` — Onda 6 do `PLANO_WIDGETS.md`.
  Depois destas duas releases, uma lista de 2000 linhas custa ~10 ms por
  mudança de estado que não a toca; é ela quem tira isso de vez.

---

## [0.74.0] — 2026-09-01

Release de **custo**: o motor não ganhou nenhum widget nem nenhuma sintaxe — a
árvore avaliada passou a ocupar menos da metade da memória e a reagir a uma
mudança de estado no dobro da velocidade. Saiu de uma pergunta direta: *"essa
abstração sobre o iced faz o app consumir muito mais memória? compromete o
desempenho?"*.

A resposta honesta era **em parte sim**, e a medição apontou dois culpados
estruturais — nenhum deles no lugar onde se suspeitava. Montar os `Element` do
iced a partir da árvore (o `view()`, que roda por frame) sempre foi barato:
~2× o mesmo layout escrito à mão, dentro do orçamento de 60 fps com folga. O
caro era o `dispatch`, que reavalia a árvore a cada mensagem.

### Adicionado
- **`tests/perf_arvore.rs`**: o aparelho de medida, `#[ignore]` para não medir
  ruído no `cargo test` comum. Uma tela realista (lista de pedidos, 7 nós por
  linha) em quatro tamanhos, comparada com o mesmo layout montado à mão em iced.

  ```sh
  cargo test --release --test perf_arvore -- --ignored --nocapture
  ```

### Alterado
- **O `UiNode` encolheu de 1264 para 512 bytes.** Ele tinha 37 campos
  `Option<String>` no corpo, e um `Option<String>` custa 24 bytes **esteja ou
  não preenchido**: 888 bytes por nó reservados para atributos que um `<Text>`
  usa três ou quatro. Os raros foram para **grupos em caixa**, alocados só
  quando algum campo do grupo é usado:

  | Grupo | Campos | Quando existe |
  |---|---|---|
  | `Look` | `align_x` `align_y` `border_color` `font` `gradient` `text_align` `text_color` `slot_name` | aparência de segunda ordem |
  | `Interact` | `on_press` `on_double_click` `cursor` `tooltip` `tooltip_position` | interação de ponteiro |
  | `Cond` | `if_cond` `if_equals` `if_not_equals` `if_one_of` `if_platform` `else_if_cond` `for_each` `for_each_var` | nós de diretiva |
  | `Drag` | os seis `drag_*`/`*reorder*` | itens de lista reordenável |
  | `FormBits` | `form_control` `form_scope` `form_submit_action` `form_next_focus` | entradas dentro de um `<Form>` |
  | `Pseudo` | `hover_style` `focus_style` `active_style` `disabled_style` | nós com `:hover`/`:focus`/… resolvido |

  Os campos **quentes** (`width`, `height`, `padding`, `background`, `class`,
  `id`, os numéricos, os booleanos) ficaram onde estavam: eles são preenchidos
  o tempo todo, e uma indireção só os deixaria mais lentos sem economizar nada.

- **Os filhos de um nó passaram a ser compartilhados por contagem de
  referência** (`children: Children`, um `Arc<Vec<UiNode>>` com `Deref` e
  `IntoIterator`). O motivo é o cache de avaliação: um **acerto** de cache
  devolvia a subárvore guardada por **cópia profunda** — a árvore inteira
  memcpy'ada nó a nó, a cada mudança de estado, mesmo quando nada nela tinha
  mudado. Era o pior tipo de custo: pago justamente no caminho que existe para
  não pagar nada.

  Agora clonar um nó é um incremento de contador para tudo abaixo dele, e a
  árvore avaliada **divide** memória com a entrada de cache em vez de duplicá-la
  — que é de onde vem a maior parte da queda de memória residente. A escrita
  continua correta
  e continua possível: `Children::to_mut()` é copy-on-write (`Arc::make_mut`).

- **As dependências de uma entrada de cache também são compartilhadas**
  (`Arc<Deps>`). O acerto clonava o vetor inteiro de pares de `String` só para
  contornar o empréstimo do `&mut` no cache — trabalho puro de borrow checker,
  invisível, pago uma vez por item de lista.

### Números

Medidos com `tests/perf_arvore.rs` em `--release`, mesma máquina, 0.73 → 0.74:

| N linhas | nós | árvore | processo | render/frame | reavaliação | idem, c/ cache |
|---|---|---|---|---|---|---|
| 25 | 179 | 324 → **166 KB** | 2,9 → **2,6 MB** | 55 → 56 µs | 598 → **411 µs** | 200 → **108 µs** |
| 100 | 704 | 1281 → **653 KB** | 1,5 → **0,6 MB** | 199 → 202 µs | 2,03 → **1,33 ms** | 834 → **358 µs** |
| 500 | 3.504 | 6229 → **3188 KB** | 9,8 → **3,6 MB** | 1,33 → **1,14 ms** | 12,2 → **7,6 ms** | 5,59 → **1,95 ms** |
| 2000 | 14.004 | 24,9 → **12,7 MB** | 33,4 → **13,9 MB** | 7,27 → **5,98 ms** | 53,8 → **37,7 ms** | 26,6 → **12,8 ms** |

Em uma linha: **memória pela metade, acerto de cache 2,1× a 2,9× mais rápido,
reavaliação completa 1,4× mais rápida.** O `render` por frame mudou pouco
porque nunca foi o problema — ele continua em ~1,8× o iced escrito à mão, o que
para uma tela de 500 nós é 1,1 ms de um orçamento de 16,67 ms.

### Quebras

Só para quem lê ou escreve campos do `UiNode` **em Rust** (um componente que
inspeciona a árvore). Markup `.gv`, `.gss` e Luau não mudaram em nada — os
atributos são exatamente os mesmos.

- **Os 36 campos dos grupos acima viraram acessor.** A leitura devolve
  `Option<&str>` (antes `&Option<String>`), e a escrita ganhou um `set_`:

  ```rust
  // antes                          // agora
  node.on_press.as_deref()          node.on_press()
  node.tooltip.clone()              node.tooltip().map(str::to_string)
  node.font.is_some()               node.font().is_some()
  node.align_x = Some(v)            node.set_align_x(Some(v))
  ```

  Os grupos são públicos (`parser::{Look, Interact, Cond, Drag, FormBits,
  Pseudo}`) para quem preferir mexer neles direto.

- **`UiNode::children` é `Children`, não `Vec<UiNode>`.** Leitura não muda
  (`len()`, indexação, `iter()`, `for c in &node.children` continuam iguais, por
  `Deref` e `IntoIterator`). Muda quem escreve ou consome:

  ```rust
  // antes                          // agora
  node.children.push(x)             node.children.to_mut().push(x)
  node.children.iter_mut()          node.children.to_mut().iter_mut()
  for c in node.children { }        for c in node.children.into_vec() { }
  UiNode { children: v, .. }        UiNode { children: v.into(), .. }
  ```

- **`eval_condition` e os ajudantes `font_for`/`parse_text_align`/
  `parse_alignment` recebem `Option<&str>`** no lugar de `&Option<String>`.
  Internos, listados por completude.

### Notas
- **O que não foi feito, e por quê.** A terceira ideia da análise era
  **virtualizar** a lista — avaliar só as linhas visíveis, o que é o único
  conserto de verdade para 2000 linhas. Ela não entra aqui porque não é uma
  otimização, é uma funcionalidade: precisa de realimentação de rolagem
  (`scrollable::on_scroll`, que o motor não plumba hoje), de uma decisão sobre
  altura de item e de conviver com o arrasto de reordenação. O lugar dela é
  junto do `TableView` (Onda 6 do `PLANO_WIDGETS.md`), não antes de um release.
- **A conta que sobra**, para quem for continuar: numa lista, o `item_layer`
  monta a camada de variáveis de **cada** item (um `format!` e um
  `json_scalar` por campo, mais uma serialização do item inteiro) **antes** de
  consultar o cache — ou seja, mesmo quando o item vai ser reaproveitado.
  Inverter as duas coisas é o próximo ganho grande, e não foi feito agora porque
  mexe na ordem em que as dependências de uma entrada são validadas — o tipo de
  mudança que erra silencioso, servindo tela velha, se for feita com pressa.

---

## [0.73.0] — 2026-09-01

### Adicionado
- **O `date` passa a falar RFC 3339, e ganha a camada de fuso.** A 0.72 entregou
  um módulo *naive*, que resolve data e hora de tela mas não a fronteira com um
  backend — e um backend fala `2026-07-06T12:34:56Z`. Agora toda entrada aceita
  o separador `T`, sufixo de fuso (`Z`, `±HH:MM`, `±HHMM`, `±HH`) e fração de
  segundo (aceita e descartada, porque o motor guarda com resolução de segundo).

  Quatro funções novas, e a conversão é **explícita**: nenhuma outra desloca um
  instante sozinha.

  | | |
  |---|---|
  | `date.epoch(iso)` | segundos desde 1970 |
  | `date.from_epoch(secs, utc?)` | `YYYY-MM-DD HH:MM:SS` |
  | `date.to_local(iso)` / `date.to_utc(iso)` | o mesmo instante na outra hora de parede |

  ```lua
  ctx.inicio = date.format(date.to_local(dep.started_at), "DD/MM HH:mm")
  ```

  A convenção que amarra tudo: **sem fuso é hora local** — é o que `today`/`now`
  devolvem e o que os campos de edição guardam —, e por isso
  `date.epoch(date.now())` bate com `os.time()`. O offset viaja na forma do
  valor, então `add` o preserva: `date.add("…T12:34:56Z", { days = 1 })` devolve
  `"…T12:34:56Z"`, com o `T` e o `Z` no lugar.

### Alterado
- **`compare`, `diff` e `diff_seconds` normalizam para a hora local** antes de
  comparar, para que um `...Z` vindo do backend e um `date.today()` da tela
  sejam comparáveis sem conversão na chamada. Entre dois valores naive a
  resposta não muda — é o caso que a 0.72 já cobria.

### Corrigido
- Nada no motor, mas vale como aviso a quem escreve Luau: **o `os.time` do Luau
  usa `timegm`, não `mktime`**. Uma tabela de componentes é lida como UTC, e por
  isso o truque clássico de descobrir o offset local —
  `os.difftime(t, os.time(os.date("!*t", t)))` — devolve **zero** no dialeto,
  silenciosamente. O que funciona é `os.time(os.date("*t", t)) - t`, e é o que o
  `date` usa. Encontrado ao avaliar a adoção da 0.72 num app real, que carregava
  a versão do Lua desse cálculo há tempos sem sintoma visível (o zero era
  inofensivo lá, porque o `os.date` seguinte já fazia a conversão sozinho).

---

## [0.72.0] — 2026-09-01

### Adicionado
- **`date`: aritmética de data e hora no Luau, sem dependência nova.** Novo
  global do prelúdio (`src/luau/prelude.luau`) que opera sobre as **strings
  ISO** que os `<dateedit>`/`<timeedit>`/`<datetimeedit>` já gravam na chave de
  contexto — recebe string, devolve string, e por isso nada de "objeto data"
  vaza para uma chave (que é sempre texto).

  ```lua
  ctx.entrada = date.today()                          -- "2026-09-01"
  ctx.saida   = date.add(ctx.entrada, { days = 2 })   -- "2026-09-03"
  ctx.noites  = date.diff(ctx.saida, ctx.entrada)     -- 2
  ctx.rotulo  = date.format(ctx.entrada, "DD/MM/YYYY")
  ```

  Relógio: `today`, `now(segundos?)`, `time(segundos?)`. Leitura: `parse`,
  `valid`, `weekday` (1 = domingo, a base do `os.date("*t").wday`), `date_of`,
  `time_of`, `days_in_month`. Comparação: `compare`, `is_before`, `is_after`.
  Aritmética: `add`, `diff` (dias de calendário), `diff_seconds`. Exibição:
  `format` (`YYYY` `YY` `MM` `DD` `HH` `mm` `SS`).

  Três decisões que valem saber:

  - **Comparar é pelo instante, não pelo texto.** ISO ordena como string, mas só
    entre valores da mesma forma: `"2026-09-10 08:00" > "2026-09-10"` é
    verdadeiro só porque a string é mais longa, ainda que os dois sejam o mesmo
    dia. `is_after`/`compare` tiram isso da frente — uma data pura vale a
    meia-noite dela.
  - **`add` preserva a forma da entrada.** Somar um dia a um `YYYY-MM-DD` não
    inventa `00:00` no fim; somar uma hora a um `HH:MM` vira dentro do dia,
    porque não há data para onde transbordar. `months`/`years` andam pelo
    calendário e grudam no fim do mês (31/01 + 1 mês = 28/02, como o `QDateEdit`
    ao trocar a seção do mês); `days`/`hours`/`minutes`/`seconds` são duração.
  - **O parse é estrito**, ao contrário do `Instante` do widget: entrada
    inválida — inclusive uma data que não existe, como `2026-02-31` — devolve
    `nil`. O widget é tolerante porque não pode renderizar quebrado enquanto a
    pessoa digita; um script pode escolher o que fazer com o `nil`.

  Tipos em `views/scripts/glacier.d.luau` (templates da CLI) e `date` na lista
  de globais do `.luaurc`.

### Decidido
- **`chrono` vs. `time` (PLANO_WIDGETS.md §4): nenhuma das duas.** A pergunta
  estava aberta desde a 0.68 e a resposta é que o motor não precisa de crate de
  data. O lado Luau é o `date` acima — `today`/`now` saem do `os.date` que o
  dialeto Luau já tem (o sandbox tira `io` e `os.execute`, não o relógio), e o
  resto é `days_from_civil`. O lado Rust já tinha o `Instante`
  (`src/widget.rs`), cuja semântica é *anti*-calendário de propósito (cada seção
  vira dentro de si, sem carry) — exatamente o oposto de um `NaiveDateTime`.

  Isso destrava o `Calendar` da Onda 4, que se acreditava bloqueado por esta
  decisão: dia da semana é `days_from_civil`, não crate. Sobra um único caso
  para reabrir a pergunta, se um dia aparecer: o *offset local* em Rust (a `std`
  só dá epoch UTC). Se precisar, é **`chrono`** — o `time` devolve `Err` em
  `now_local()` dentro de processo multithread no Unix, e o motor é tokio.

### Alterado
- **`examples/data_hora_luau` reescrito sobre o `date`.** O script carregava um
  `days_from_civil` escrito à mão (e um recorte manual de `YYYY-MM-DD` para
  comparar formas diferentes) só para o exemplo não ser o que forçava a escolha
  da crate; nada disso é mais necessário. Os valores iniciais passam a sair do
  relógio em vez de datas fixas, entraram duas regras que só existem porque o
  script sabe que dia é hoje, e dois botões novos (`+1 noite`, `Adiar 1 mês`)
  mostram `date.add` andando pelo calendário.

---

## [0.71.0] — 2026-09-01

Release de ferramenta: **o motor não mudou** — `src/` é byte a byte o da 0.70.0.
A versão sobe para que a extensão de VS Code e a CLI que a embute tenham um
número de motor correspondente para apontar.

### Adicionado
- **A extensão Glacier View fecha a tag sozinha** (v0.9.0). Terminar uma
  abertura com `>` escreve o par e deixa o cursor no meio: `<Column>` vira
  `<Column></Column>`. Vale para componente do app também.

  Fica de fora o que o motor lê como folha — `<Image>`, `<Badge>`, `<Radio>`,
  `<Slider>`, `<TextInput>`, `<MenuItem>`, … —, que o markup do projeto inteiro
  escreve com `/>`: fechar `<Image src="a.png">` num par vazio seria devolver
  lixo para apagar. Também não dispara em `</x>`, `<x/>`, `>` dentro de valor de
  atributo (`title="a > b"`), `>` solto em texto, tag em comentário, nem dentro
  do corpo de um `<script>`/`<style>`.

  Desliga em `glacierView.autoClosingTags`.

### Quebras
- **O par `<`/`>` saiu de `autoClosingPairs`** da extensão. Com o `>`
  auto-inserido, digitá-lo apenas sobrescrevia o caractere e o editor não
  emitia mudança nenhuma — era ele ou o fechamento de tag. Na prática não se
  perde nada: o `>` agora vem junto do `</tag>`.

---

## [0.70.0] — 2026-09-01

### Adicionado
- **O `<dateedit>`/`<timeedit>`/`<datetimeedit>` ganhou teclado.** A 0.68
  entregou a edição por seções mas só no mouse — "não dá para digitar no campo"
  era uma limitação declarada. Com uma seção selecionada:

  | tecla | o que faz |
  |---|---|
  | ▲ / ▼ | mesmo passo dos botões de seta, na seção selecionada |
  | ← / → | troca de seção, sem alterar valor |
  | `0`–`9` | digita na seção, com o avanço automático do Qt |

  Digitar `0930` numa hora atravessa hora e minuto sozinho: cada seção **avança
  quando enche** (`09`) ou quando nenhum próximo algarismo caberia (`5` numa
  hora — não existe `5X` válido). Um engano recomeça a seção em vez de ser
  recusado, que é o que deixa corrigir sem apagar.

  O algarismo sai do **texto que a tecla produz**, não do código dela, então o
  teclado numérico e um layout não-ABNT entram igual.

  **Como funciona, e por que não é um widget focável.** A seleção já morava numa
  chave global (`__timeedit`); ela passou a carregar também a *configuração da
  instância* (quais seções existem, a ordem, e o `onChange`), porque quem trata
  a tecla é o `update` do motor — que recebe a tecla solta, sem o nó em mãos.
  O contrato de gravação não muda: sem `onChange` o widget grava a chave
  sozinho, com ele delega.

  **O guarda contra roubar teclas:** o listener é global e não sabe o que está
  focado, então ele só age quando **nenhum widget consumiu o evento**
  (`event::Status::Ignored`). Um `<TextInput>` focado captura os algarismos e o
  ← →, e eles não chegam aqui. Além disso, clicar em qualquer outro widget
  larga a seção selecionada.

  **Limite conhecido, e é honesto declarar:** com um `<TextInput>` de linha
  única focado, **▲▼ ainda alcançam** uma seção que tenha sido selecionada
  antes e não largada por um clique. O `text_input` do iced não usa ▲▼, então o
  evento chega como `Ignored` e é indistinguível de "ninguém quis". Fechar isso
  de vez exige o widget virar um nó focável de verdade, o que é outra obra.

### Notas
- `TimeEditKey` é exportado na raiz do crate, junto de `EngineMessage`: é o que
  permite um teste dirigir o teclado sem display.

---

## [0.69.0] — 2026-09-01

Uma release de **duas correções de contrato**: uma coisa que o motor deixava
escrever sem fazer nada, e um widget que engolia o que recebia.

### Corrigido
- **`class` numa tag de componente não fazia nada — e não avisava.** Escrever
  `<spinbox class="campo_num"/>` (ou o mesmo em qualquer componente, builtin da
  lib ou do app) era um **no-op silencioso**: a classe era lida pelo parser (é
  atributo genérico de nó), viajava no mapa de props do `NodeType::Component` e
  depois ninguém a usava. Nenhum erro, nenhum aviso, nenhum log — o
  `background` da raiz expandida saía `None`.

  É a pior forma de falhar, e a mesma família do seletor por vírgula no GSS e
  da auto-referência que dava `SIGABRT` sem mensagem antes da 0.68: quem
  escreve tem toda a razão de esperar que funcione, porque é o que funciona em
  qualquer outra tag do motor.

  Agora a classe (e o `id`) escritos **no uso** aplicam na **raiz expandida** do
  template. A escada de especificidade, do mais fraco ao mais forte:

  ```
  seletor de tag do componente  <  tag builtin  <  classe do template  <
  classe do USO  <  id do template  <  inline do template
  ```

  Em uma frase: **a classe escrita no uso vence as classes do template, e perde
  para os atributos inline do template.** É a intuição do CSS — a classe do
  autor do componente é um *default*, o atributo inline dele é uma *decisão*. E
  é o que faz `<card class="destaque"/>` conseguir repintar um cartão sem que o
  `.card-surface` do template precise sair da frente.

  A infraestrutura já existia inteira: o seletor de tag de componente
  (`spinbox { }`, item 12 do `PLANO_GSS_LIMITACOES.md`) já resolvia estilo **no
  escopo do uso** e o entregava à raiz do template como `underlay`. A classe do
  uso é o gêmeo dele no outro extremo da escada — um `overlay`, resolvido no
  mesmo lugar, mesclado depois do `resolve_classes` da raiz.

  **A classe do uso entra na chave do cache.** O cache de componente é indexado
  pelo caminho (derivado do `node_id`) e guarda as dependências lidas **dentro**
  da expansão; a interpolação de um `class="{estado}"` acontece no quadro de
  fora, então não estaria entre elas. Sem misturar o valor resolvido na chave,
  um `class` dinâmico que mudasse serviria a árvore antiga para sempre. Mesma
  armadilha que tirou o uso *com conteúdo de slot* do cache na 0.65 — só que
  aqui dá para manter o cache: basta valores diferentes ocuparem entradas
  diferentes.

  Ela aplica **só na raiz**. Estilizar um nó específico lá dentro continua sendo
  decisão do componente, que expõe uma prop com nome próprio — ver o item
  seguinte. Um seletor que fura a fronteira do componente (algo como o
  `::part()` do CSS) é uma porta muito maior, e nada hoje pede.

- **O `<SpinBox>` não repassava nada ao campo que ele monta.** Ele entregava ao
  `<TextInput>` interno só `value`, `onChange`, `placeholder` e `width`. Duas
  consequências, e a segunda é a que dói:

  - não dava para estilizar o campo — a classe do app não chegava nele;
  - **o campo ficava fora da `<Form>`**: sem `form_control` ele não tinha id de
    foco estável e **engolia o Enter** — não submetia o formulário nem avançava
    para o campo seguinte, ao contrário de todos os `<TextInput>` ao lado dele.
    Num formulário de seis campos numéricos, seis buracos no fluxo de teclado.

    Para não plantar folclore: **Tab não era o problema.** A travessia por Tab é
    um listener global do motor (`focus_next`/`focus_previous`, `lib.rs`), que
    percorre todo widget focável independentemente de `formControl` — o campo do
    `SpinBox` já era alcançado por ela antes desta release. O que `form_control`
    liga é o **Enter**.

  Props novas: **`field_class`** e **`form_control`**.

  ```gv
  <spinbox value="qtd" min="1" max="9"
           class="moldura"          <!-- a Row inteira: campo + degraus -->
           field_class="campo_num"  <!-- só o <TextInput> de dentro -->
           form_control="qtd" />    <!-- só o <TextInput> de dentro -->
  ```

  `field_class` **não se chama `class`** de propósito: com o item acima, `class`
  num `<spinbox>` passou a significar "estilize o widget inteiro" — a `Row`, que
  é o que estilizar um `QSpinBox` significa no Qt. As duas coisas são legítimas
  e diferentes; colapsá-las num nome só criaria a ambiguidade que esta release
  existe para matar. `form_control` não precisa do prefixo `field_` porque não
  há ambiguidade a desfazer: só existe um nó focável ali dentro.

  O que fez isto ser barato — e não era óbvio: **a hidratação da `<Form>` roda
  depois da expansão de componente**, sobre a árvore já avaliada. Um
  `formControl` que só passa a existir na expansão é encontrado normalmente, e o
  campo recebe `form_submit_action` e `form_next_focus` como qualquer outro.

### Notas
- O repasse **não** foi estendido aos outros builtins. Só o `SpinBox` tem um
  caso concreto (um campo focável, dentro de um formulário, com estilo do app);
  quando o segundo aparecer, o padrão já está estabelecido por ele.
- `PLANO_CLASS_EM_COMPONENTE.md` registra as duas decisões de projeto e o que
  ficou de fora.
- Extensão de VS Code **0.7.0**: a nota de `class` em componente abre a seção de
  builtins da referência, e o `<SpinBox>` ganha as duas props novas na tabela.

---

## [0.68.0] — 2026-09-01

### Adicionado
- **`<dateedit>`, `<timeedit>` e `<datetimeedit>`** — o `QDateEdit`, o
  `QTimeEdit` e o `QDateTimeEdit`, como **uma primitiva só**; a tag decide quais
  seções aparecem.

  A edição é por **seções**, que é o ponto todo: clicar numa (ano, mês, dia,
  hora, minuto, segundo) a seleciona — ela ganha o realce da paleta, como o
  `2001` destacado num `QDateEdit` — e as setas ▴▾ passam a mexer **naquela**
  seção. Um controle cobre o valor inteiro, sem prop de passo e sem um widget
  por campo.

  ```gv
  <dateedit value="nascimento" format="br" />
  <timeedit value="alarme" seconds="true" />
  <datetimeedit value="agendado" onChange="validar" />
  ```

  - **A chave é sempre ISO** (`YYYY-MM-DD`, `HH:MM[:SS]`), mesmo com
    `format="br"` — que só troca a ordem das seções na tela. É a separação que o
    Qt faz entre o valor e o `displayFormat`, é o que um backend espera, e é o
    que faz `a < b` entre duas chaves ser a comparação cronológica, sem parse.
  - **Sem `onChange` o widget grava a chave sozinho**; **com `onChange` ele só
    avisa** e quem grava é o handler. É o mesmo contrato do `<TextInput>`, com
    um default conveniente — e é o que permite validar ou recusar um valor.
  - **Cada seção vira dentro de si**: mexer no minuto não empurra a hora (o
    `wrapping` do `QAbstractSpinBox`). O ano satura em vez de virar.
  - **O calendário é respeitado**: 31/01 subindo o mês vira 28/02, ou 29 em ano
    bissexto (regra do século inclusive). Sem dependência de datas — a
    aritmética que seções pedem cabe em vinte linhas; a decisão `chrono` vs.
    `time` segue em aberto para o `Calendar`, que precisa de dia da semana.
  - A seção em foco vive numa chave global do motor (`__timeedit`, da família do
    `__drag_key`) com a identidade da instância no valor. Global não é atalho:
    só uma seção da tela pode estar selecionada por vez.
  - **Não dá para digitar** no campo: a interação é clicar na seção + setas.

- **`examples/data_hora_luau`** — as três tags **inteiramente controladas por
  Luau**: o `main.rs` só registra a tela (nenhum `impl Component`, nenhum
  `define_data`), e o script recusa uma saída anterior à entrada, avisa com um
  `toast` e recalcula o resumo. É a outra ponta do `examples/timepicker`, que
  não tem uma linha de código de app.

  A regra do `<datetimeedit>` do exemplo documenta uma armadilha real: comparar
  um `YYYY-MM-DD HH:MM` com um `YYYY-MM-DD` como texto puro dá errado
  (`"2026-09-10 08:00" > "2026-09-10"` é verdadeiro, ainda que sejam o mesmo
  dia). ISO só ordena entre formatos **iguais** — recortar o dia antes de
  comparar é o que restabelece isso.

### Corrigido
- **Todo `<button>` sem `padding` explícito nascia colado no texto.** O
  `parse_padding(None)` devolve `Padding::ZERO` e o braço do botão chamava
  `.padding()` incondicionalmente, sobrescrevendo o `DEFAULT_PADDING` (5px) do
  iced — o fundo grudava nos glifos e o botão lia como texto selecionado. O
  `<TextInput>` e o `<ComboEdit>` já tinham o guarda contra isso, com o
  raciocínio no comentário; o `<Button>` e o `<Select>` não. Afeta toda tela que
  não declarava padding.
- **Um componente que se referencia estourava a pilha** (`SIGABRT`, sem
  mensagem, sem nome, sem linha) em vez de errar. Agora a auto-referência direta
  é detectada por nome no primeiro nível, e um teto de profundidade segura os
  ciclos indiretos.

  O caso real: uma tela registrada com o mesmo nome de um widget embutido
  (`timepicker`) e usando a tag dele por dentro. O registro do app vence o
  builtin — como manda a regra de override —, então a tag passou a apontar para
  a própria tela. É o risco que a grafia minúscula da 0.66 introduziu.
- **`examples/lista_reordenavel` e `examples/toasts` não parseavam**: os dois
  `.gv` estavam sem o cabeçalho `<component>`, e desde a 0.61 um arquivo sem
  cabeçalho não parseia. Não era só o teste — os exemplos não rodavam.

### Quebras
- **`<TimePicker>` deixou de ser um builtin delegante e virou primitiva.** As
  props `on_change` e `on_pick` **não existem mais**, e o widget não é mais um
  campo de texto com um botão ao lado.

  **Migração:** quem usava `<TimePicker value="hora" on_change="…"
  on_pick="…"/>` com um seletor próprio pode apagar o seletor inteiro e usar
  `<timeedit value="hora"/>` — o widget faz o trabalho. Quem precisa reagir à
  alteração troca `on_change` por `onChange`, com a diferença de que agora o
  handler é **quem grava a chave** (o widget delega, em vez de gravar sozinho).

  O motivo da quebra: o widget antigo não selecionava hora nenhuma. Ele
  entregava um `<TextInput>` e um `<Button>` com um emoji, e o app tinha de
  escrever o seletor — o próprio `examples/timepicker` gastava ~40 linhas de
  Luau nisso. E a forma correta (seções, como o Qt) é impossível num builtin:
  o template precisaria ler partes de uma chave cujo *nome* vem de uma prop.

---

## [0.67.0] — 2026-09-01

### Adicionado
- **Slot nomeado, com nomes fixos.** O `<slot/>` da 0.65 era um buraco anônimo
  por componente, o que bastava para um widget de uma região só (`<groupbox>`,
  `<toolbar>`) e travava qualquer um com duas. Agora um componente declara
  `<slot name="footer"/>` e quem usa etiqueta o conteúdo:

  ```xml
  <card title="Servidor">
      <text content="uptime 31 dias" />
      <template slot="footer">
          <button text="Reiniciar" on_click="reiniciar" />
      </template>
  </card>
  ```

  `<template slot="…">` agrupa vários nós; para um nó só, o atributo direto
  (`<button slot="footer" …/>`) evita o embrulho. Vários blocos com o mesmo nome
  se concatenam, e o conteúdo anônimo preserva a ordem de documento mesmo com um
  bloco nomeado escrito no meio dele. A regra de posse não muda: a ação de dentro
  continua sendo de quem a escreveu.

  A partição roda sobre os filhos **crus** — é neles que o atributo `slot` ainda
  existe — e cada balde é expandido por conta própria, então um `<if>` ou um
  `for-each` dentro de um slot nomeado funciona como em qualquer outro lugar.

- **`{slot_<nome>}`: o marcador que permite decorar um slot opcional.** Um
  rodapé quer uma linha divisória acima dele, e só quando existe rodapé — mas o
  template não tinha como perguntar isso (o nome do slot não é uma prop, e o
  conteúdo não chega ao interpolador). O motor agora semeia, na fronteira do
  componente, um booleano por slot nomeado preenchido. Entra na camada **depois**
  das props, então uma prop de mesmo nome vence.

- **`<card>` ganhou rodapé** (`slot="footer"`) e **`<groupbox>` ganhou ações no
  cabeçalho** (`slot="actions"`, à direita da linha do título — onde vai o
  `<checkbox>` que faz o papel do `QGroupBox::setCheckable`). Nos dois, a região
  só se paga quando alguém a preenche.

### Notas
- O nome do slot é **fixo, resolvido no template**. `<slot name="{aba}"/>` —
  nome vindo do contexto — continua não existindo, e é só isso que separa o
  `<tabbar>` de hoje de um `QTabWidget` inteiro.

---

## [0.66.0] — 2026-08-31

### Adicionado
- **Quatro widgets da "onda 1"** (`PLANO_WIDGETS.md` §6) — os que o `iced` já
  sustentava e que só faltava expor. Ao contrário da onda 2, nenhum dependia de
  habilitador de motor.

  - **`<slider>`** (`QSlider`) — primitiva sobre `slider`/`vertical_slider`.
    `min`/`max`/`step`/`vertical`, mais o que o iced 0.14 dá barato: `default`
    (duplo clique devolve o cursor), `on_release` (a ação só ao soltar, para
    quem não quer efeito colateral por pixel arrastado) e `shift_step`. As casas
    decimais da saída vêm do `step` **como escrito no markup** (`step="0.05"` →
    2 casas), então a chave nunca recebe `0.30000001192092896` — o `step` é
    guardado como `f32` e como texto para isso.
  - **`<space>`** (`QSpacerItem`) — sem `width`/`height` é `Length::Fill` nos
    dois eixos (o espaçador flexível que empurra o resto para a borda); com
    eles, um vão fixo.
  - **`<radio>`** (`QRadioButton`) — primitiva sobre o `radio` do iced. O grupo
    **é a chave**, sem nó pai: `group="plano"` é o *nome* da chave (a mesma
    convenção do `checked=` do `<checkbox>` e do `value=` do `<textinput>`), e
    todo `<radio>` que aponta para ela é do mesmo grupo — dois grupos são duas
    chaves. Escrever `group="{plano}"` passaria o valor no lugar do nome e
    deixaria o grupo inteiro desmarcado. Como o `<checkbox>`, não grava sozinho:
    dispara a ação com o valor da opção e quem grava é o app.
  - **`<radiogroup>`** (`QButtonGroup`) — builtin sobre a primitiva, para o caso
    comum: as opções vêm de uma coleção do contexto e o `update` dele grava a
    chave sozinho (padrão do `SpinBox`), então o app não escreve handler nenhum.
    Uma prop só (`value`, o nome da chave) — e **não** o par `value`/`active`
    que o `<tabbar>` precisa, porque aqui quem resolve a marcação é a primitiva,
    em Rust, onde ler a chave cujo nome está numa prop é uma linha. No `tabbar`
    quem resolve é o template, que não consegue fazer essa indireção.
  - **`<avatar>`** — foto circular com as iniciais como reserva. Ocupa o mesmo
    espaço com foto ou sem, porque numa lista de usuários a foto que falta é o
    caso comum e um buraco vazio quebra o alinhamento da linha.

- **Toda tag de widget aceita minúsculas.** `<GroupBox/>` e `<groupbox/>`,
  `<ToolButton/>` e `<toolbutton/>` — a mesma convenção que as primitivas do
  motor já tinham (`<textinput/>`, `<progressbar/>`), agora também para os
  builtins, e a forma que os exemplos passam a usar.

  Uma primitiva casa num `match` de tags que lista as grafias à mão; um builtin
  resolve por igualdade exata de nome, então cada um passou a ser publicado sob
  dois registros (ver `builtins::builtin_aliases`). O alias é uma instância
  própria, o que importa para o roteamento: `<tabbar/>` produz `tabbar::pick:…`
  e é essa instância que recebe o `update`. Como todo builtin da lib é sem
  estado, ter duas instâncias não muda nada.

- **`examples/onda1`** (`cargo run --example onda1`) — os quatro juntos, e de
  propósito a diferença entre primitiva e builtin com o mesmo dado: o grupo
  "Plano" tem um `<radio>` escrito à mão (com handler no app) ao lado de um
  `<radiogroup>` (sem handler nenhum), os dois gravando na mesma chave. O grupo
  "Zoom" põe um `<slider>` e um `<spinbox>` na mesma chave — o par que o Qt usa
  o tempo todo.

### Corrigido
- **`<link rel="import" as="Card">` do app era engolido pelo builtin.** A regra
  da lib é "registro explícito do app vence o builtin", e ela valia para o
  `<import>` mas não para o `<link rel="import">`, que só checava se o nome
  estava livre. O furo era antigo e invisível: enquanto os builtins se chamavam
  `Badge`, `SpinBox` e `TimePicker`, nenhum app disputava esses nomes. A onda 2
  trouxe `Card`, `Frame`, `Avatar` e `ToolBar` — nomes comuns —, e aí um app que
  importasse o próprio `Card` por `<link>` via o builtin renderizar no lugar
  dele, sem erro nenhum. Os dois caminhos agora abrem a mesma exceção.
- **`<frame shape="filled">` saía sem fundo**, indistinguível do `shape="none"`.
  A causa vale a regra geral: o eval resolve um campo com
  `inline.map(process_tpl).or_else(classe)`, então um atributo escrito no
  template vence a classe **mesmo quando resolve para vazio** — um
  `background="{background|}"` gravava `""` em vez de cair para `.frame-filled`.
  Agora o atributo só é emitido quando a prop existe. Mesma armadilha evitada no
  `<avatar>`, que por isso usa defaults literais em vez de folha.

---

## [0.65.0] — 2026-08-31

### Adicionado
- **`<slot/>`: componente agora aceita filhos.** Até aqui,
  `NodeType::Component` carregava só props e o conteúdo escrito entre as tags de
  um componente era **descartado** na expansão. O efeito colateral era grande:
  todo widget cuja razão de existir é *envolver* conteúdo estava fora do nível
  Builtin — `GroupBox`, `Frame`, `Card`, `ToolBar`, `StatusBar` — e por isso
  apareciam na tabela do `PLANO_WIDGETS.md` como construíveis quando não eram.

  Agora `<slot/>` no template de um componente recebe esse conteúdo:

  ```xml
  <GroupBox title="Rede">
      <Checkbox label="Usar proxy" checked="proxy" />
      <Button text="Salvar" on_click="salvar" />
  </GroupBox>
  ```

  O ponto fino é a **posse**: o conteúdo é avaliado no contexto e com o dono de
  *quem escreveu*, antes de qualquer camada de props entrar em cena. Por isso o
  `on_click="salvar"` acima chega no `update` da tela e **não** vira
  `GroupBox::salvar` — não se escreve `app:` no conteúdo de um slot (esse
  prefixo continua sendo para a ação recebida por prop, como no `TimePicker`).
  Os filhos do próprio `<slot>` são o **conteúdo de reserva**, usado quando quem
  chama não escreve nada; esses sim são do componente e enxergam as props dele.

  Um uso **com** conteúdo fica fora do cache de componente: as dependências do
  conteúdo pertencem ao quadro de quem chamou, e uma entrada de cache não teria
  como perceber que ele mudou (mesma exceção que uma lista reordenável já
  tinha). São os containers da tela — o custo é desprezível.

  Ainda **não** existe slot **nomeado** (`<slot name="footer"/>`): um buraco
  anônimo por componente. É o que separa o `TabBar` novo de um `QTabWidget`
  inteiro, e o `Card` de um cartão com rodapé.

- **Seis widgets embutidos novos** — a "onda 2" do `PLANO_WIDGETS.md` §6, toda
  destravada pelo item acima. Nenhum precisa de registro: a lib os registra em
  `GlacierUI::new()`, como o `<Badge/>` e o `<SpinBox/>`.

  - **`<GroupBox/>`** (`QGroupBox`) — moldura com título, mais a forma
    `flat="true"` (título + linha, sem caixa) do `QGroupBox::flat`. Sem título,
    sobra a moldura pura.
  - **`<Frame/>`** (`QFrame`) — a moldura sozinha, em três formas: `box`
    (contorno), `filled` (contraste, o `QFrame::Panel`) e `none`. Sem
    `Raised`/`Sunken`: o `UiNode` não tem campo de sombra.
  - **`<Card/>`** — superfície de item com cabeçalho opcional (título e
    subtítulo, independentes) e corpo por slot. Substitui a linha que a tabela
    do plano dava como pronta desde a 0.35 e que na verdade era um componente
    específico do `examples/perfil`.
  - **`<ToolButton/>`** (`QToolButton`) — botão-ícone com `autoRaise` (fundo só
    no hover), glifo ou `.svg`, e as três formas do `Qt::ToolButtonStyle`
    (`icon`, `beside`, `under`). Delega o clique ao app pelo prefixo `app:`.
  - **`<ToolBar/>`** e **`<StatusBar/>`** (`QToolBar`/`QStatusBar`) — as duas
    faixas da janela. A `StatusBar` separa a mensagem da esquerda (a prop
    `message`, o `showMessage`) dos permanentes da direita (o slot, o
    `addPermanentWidget`). Com o `<MenuBar>`, que já era nativo, fecham o
    esqueleto de uma `QMainWindow`.
  - **`<TabBar/>`** (`QTabBar`) — a barra de abas, com as abas vindo de uma
    coleção do contexto e a ativa gravada numa chave que o app nomeia (o padrão
    do `SpinBox`: a chave vem por prop e viaja dentro da ação). `value` e
    `active` andam em par porque o template não consegue ler o valor da chave
    cujo *nome* está numa prop. O empilhado de páginas continua sendo
    `se`/`senao` — o `QTabWidget` inteiro espera slot nomeado.

- **`examples/onda2`** (`cargo run --example onda2`) — os seis juntos montando
  uma janela: barra de ferramentas, abas, conteúdo rolável e rodapé. O botão
  "Salvar rede", escrito dentro de um `<GroupBox>`, é a demonstração da regra de
  posse do slot.

### Corrigido
- **`PLANO_WIDGETS.md` batia com o código em onze linhas.** Dez estavam
  marcadas como pendentes ou parciais quando já existiam — `Checkbox tristate`,
  `TextInput secure`, `ComboEdit`, `MenuBar`/`Menu`/`ContextMenu`, `SystemTray`,
  os três `FileDialog` e o `tooltip` — e uma (`Card`) estava marcada como pronta
  sem existir. O resumo numérico também tinha erros de contagem próprios em
  quatro seções. Recontado: **47 ✅ / 10 🟡 / 65 ⬜** em 122 linhas.

---

## [0.64.0] — 2026-08-31

### Mudado
- **O `<SpinBox/>` ganhou a forma que o Qt tem.** Ele nascia como três blocos
  soltos — dois botões primários grandes com `▼`/`▲` em corpo de texto normal e
  um campo no meio, separados por 4px —, o que lia como "dois botões ao lado de
  um campo" em vez de um widget só. Agora:

  - **Os degraus encostam no campo** (`spacing="0"`): a borda do próprio
    `<TextInput>` vira a moldura do conjunto.
  - **Duas formas, via a prop nova `layout`.** `stacked` (default) é o
    `QSpinBox` clássico: uma coluna com `▴` em cima e `▾` embaixo, colada à
    direita do campo, ocupando a altura dele e nada mais. `inline` é a forma do
    `SpinBox` do Qt Quick Controls: `−  campo  +`, alvo de clique grande, para
    toque e para valores que se ajusta muito.
  - **Os degraus deixam de ser botões primários.** Não é o que o Qt desenha —
    lá eles são cromo discreto ao lado do campo, não a ação principal da tela.
    O visual sai de um `<style>` global declarado no próprio template do widget
    (classe `.spinbox-step`, com `:hover`/`:active`), instalado em
    `GlacierUI::new` e portanto **antes** de qualquer `.gss` do app — que por
    isso o vence por ordem: redefinir `.spinbox-step` numa folha do app é o
    caminho suportado para repintá-los.
  - **As cores dessa folha são neutras e translúcidas** (`#8080801f` de fundo):
    um cinza com alfa clareia sobre um tema escuro e escurece sobre um claro,
    então o mesmo default atravessa os quatro estilos embutidos sem que o widget
    precise saber qual está ativo — nenhum hex de paleta viaja no template.

  Props novas: `layout` (`stacked`/`inline`) e `glyph_size` (`11` no `stacked`,
  `15` no `inline`). Os defaults de `dec_text`/`inc_text` passam a depender da
  forma: `▾`/`▴` no `stacked`, `−`/`+` no `inline`.

  **Quem inspeciona a árvore avaliada precisa saber:** a raiz continua sendo uma
  `<Row>`, mas no `stacked` os filhos agora são `[campo, coluna dos degraus]` (2,
  não 3), e o glifo é um `<Text>` **filho** do `<Button>` (é ele que carrega o
  `size`), não mais o atributo `text=`.

- **A extensão Glacier View (`editors/vscode-gv`, v0.4.1) documenta o
  `<SpinBox/>`.** Ele não estava na tabela de tags nativas/builtin do
  `extension.js`, então era tratado como componente do app: o F12 não achava
  nada. Agora ele resolve para uma seção nova do doc de referência embutido
  (`references/glacier-view.md`), com a tabela de props, as duas formas de
  `layout` e a classe `.spinbox-step`. De quebra, a entrada do `<Badge/>` ganhou
  as props dele e perdeu a referência a `src/builtins.rs`, que virou diretório.

- **O exemplo `spinbox` semeia os valores iniciais** (`define_data`) e mostra a
  forma `inline` na linha do zoom. Um `<SpinBox/>` cuja chave nunca foi escrita
  nasce em branco — correto (o primeiro clique inicializa no `min`), mas um
  campo numérico vazio parece um campo quebrado numa captura de tela.

- **Os exemplos deixam de ser compilados por padrão** (`autoexamples = false`).
  Os 31 arquivos continuam em `examples/`; só a descoberta automática saiu.

  `cargo test` compilava todos eles, cada um linkando o motor inteiro
  estaticamente (iced + wgpu + naga + Luau + codecs de imagem + resvg). Medido:
  **31 × 506 MB = 15,2 GiB** em `target/debug/examples`, ~70% de um target de
  22 GiB. De cada binário, 86% era debuginfo (506 MB → 73 MB depois de `strip`),
  e como os 31 compartilham as mesmas dependências, boa parte disso era o mesmo
  debuginfo repetido 31 vezes.

  Depois da mudança, o target a frio vai de **22 GiB para 6,3 GiB**, com os
  mesmos 366 testes passando — os `.gv` dos exemplos seguem cobertos por
  `tests/exemplos_gv.rs`, que lê arquivo e não precisa compilar nada.

  Um exemplo novo entra explicitamente:

  ```toml
  [[example]]
  name = "contador"
  path = "examples/contador/main.rs"
  ```

  Para rodar um dos antigos, comente o `autoexamples = false`.

  **O que se perde:** o `main.rs` dos 31 exemplos não é mais compilado por
  ninguém, então um deles pode apodrecer sem que a suíte perceba.

---

## glacier-cli 0.2.1 — 2026-08-31

Republicação: **o código da CLI não mudou** (`git diff b944ac7 -- crates/glacier-cli`
é só a linha da versão). O que muda é o que ela carrega dentro:

- **A versão do motor que `glacier new` grava** no `Cargo.toml` do projeto novo.
  Ela sai do `engine-version.txt` que o `make sync-extensions` gera a partir da
  raiz — na 0.2.0 isso congelou `glacier-ui = "0.62"`. Agora sai `"0.64"`, então
  um projeto criado hoje já nasce com o `<SpinBox/>` na forma nova.
- **A extensão Glacier View embutida** (a CLI a instala sem Node/vsce) passa a
  ser a v0.4.1, que documenta o `<SpinBox/>`.

---

## [0.63.0] — 2026-08-30

Uma release de **widgets embutidos**: nasce o primeiro builtin que *faz* algo em
vez de só desenhar, e com ele os dois mecanismos que faltavam para a biblioteca
crescer — um para o widget que age, outro para o widget que delega. O
`<TimePicker/>`, que estava quebrado de quatro maneiras diferentes, é o primeiro
beneficiário.

### Adicionado
- **`<SpinBox/>` — o `QSpinBox` do Qt, embutido.** Campo numérico com as setas
  ▼▲: clicar soma ou subtrai `step`, saturando em `min`/`max`. Nenhuma linha de
  código do lado do app.

  ```xml
  <SpinBox value="quantidade" min="1" max="99" />
  <SpinBox value="preco" min="0" max="10" step="0.25" width="90" />
  ```

  Props: `value` (obrigatória), `min`/`max` (`0`/`100`, a faixa padrão do Qt),
  `step` (`1`), `width` (`72`), `placeholder`, `dec_text`/`inc_text` (`▼`/`▲`).

  - **As casas decimais saem do `step`.** `step="0.25"` formata com 2 casas — o
    `QDoubleSpinBox` sem um segundo widget, e de quebra sem o
    `0.30000000000000004` que somar `f64` produz.
  - **Chave vazia**: o primeiro clique inicializa no `min`, não em `min + step`.
  - **Digitação** entra filtrada (só dígitos, um `-` à frente e um `.`) e sem
    saturar, como o `QSpinBox`, que só valida ao terminar a edição; o clique
    seguinte satura.

  Ele é o primeiro builtin com **comportamento próprio** — a aritmética roda no
  `update`, em Rust. Os anteriores (`Badge`, `TimePicker`) só montam markup.

- **O padrão que deixa um builtin ter comportamento sem ter estado.** O `ctx` de
  um builtin é o contexto global: não há slot por instância. O `SpinBox` contorna
  isso não guardando valor nenhum — o número mora numa chave que **o app nomeia**
  (`value="quantidade"`), então duas instâncias com chaves diferentes são
  independentes.

  O elo que faltava era o `update` saber *qual* chave a instância clicada usa —
  ele recebe a ação, não as props. A ação passa a carregar os parâmetros:

  ```xml
  <Button text="▲" on_click="inc:{value}|{min|0}|{max|100}|{step|1}" />
  ```

  O eval interpola e prefixa o dono, o `dispatch` quebra no `::` e entrega ao
  `update` do próprio widget, que fatia a string. Documentado em `BUILTINS.md`,
  com a ressalva do `|` (dentro de `{…}` separa o default inline; fora é
  literal).

- **`app:` — o escape de namespace, para o widget que delega.** Toda ação escrita
  no template de um componente é prefixada com o dono. Isso quebra o widget que
  **repassa** uma ação recebida por prop: `on_click="{on_pick}"` dentro do
  `<TimePicker/>` virava `TimePicker::abrir_modal`, o motor achava o `TimePicker`
  no mapa de componentes e chamava o `update` **dele** — que não conhece ação
  nenhuma do app. E sem erro nenhum: o botão simplesmente não fazia nada.

  ```xml
  <Button text="{pick_icon|⏰}" on_click="app:{on_pick}" />
  ```

  O prefixo sai *no lugar* do prefixo de dono, e a ação chega em quem a definiu.
  `app:` quer dizer **a tela atual** — é onde o `dispatch` cai quando não há
  dono —, não o componente intermediário que porventura tenha usado o widget:
  delegar de componente para componente ainda depende de um `ctx.dispatch` que o
  motor não tem.

- **`examples/spinbox/`** (`cargo run --example spinbox`): cinco `<SpinBox/>` —
  inteiro, decimal, passo grande e duas instâncias lado a lado — com a chave de
  cada um ecoada em texto ao lado, para a independência entre instâncias ficar
  visível. Ele e o `timepicker` são os primeiros exemplos declarados com bloco
  `[[example]]`, como o comentário do `Cargo.toml` pede desde a 0.62.1 — ou
  seja, os dois voltam a ser compilados pelo `cargo test`.

### Corrigido
- **`<TimePicker/>` não funcionava** — quatro defeitos empilhados, três deles
  fora do widget:

  1. `value_var="{value}"` no template do builtin: o atributo que o parser lê é
     `value` (`value_var` é só o nome do campo interno do `NodeType`). O campo
     ficava ligado a chave nenhuma — não exibia o valor nem o que se digitava.
  2. `on_change`/`on_pick` eram engolidas pelo namespacing (ver `app:` acima).
  3. No exemplo, faltava o `<script src="app.luau">` em `<resources>`: o motor
     liga o comportamento Luau pelo `<script>` do template, não por convenção de
     nome de arquivo. O `init()` nunca rodava — nem o `09:00` inicial, nem as
     listas dos `<select>` do modal. Os dois `<select>` repetiam o erro do
     item 1 (`value_var=`).
  4. Ainda no exemplo, os handlers Luau liam a chave em vez do argumento
     (`formatar_tempo()` fazia `ctx.inicio:gsub(…)`). O motor **não** escreve
     sozinho na chave de um `<TextInput>`: o texto digitado chega como argumento
     da função (e no global `value`), e é o handler que grava.

  Um teste novo roda o exemplo ponta a ponta — `init()` semeando, `1445` virando
  `14:45`, o ⏰ abrindo o modal com `h_sel`/`m_sel` preenchidos, o confirmar
  escrevendo de volta.

### Mudado
- `BUILTINS.md` ganhou as duas seções novas — o widget que age (chave por prop,
  parâmetros na ação) e o widget que delega (`app:`) — e a restrição de contexto
  global deixou de dizer "mantenha os builtins apresentacionais": um builtin pode
  ter comportamento, desde que todo valor que ele guarda more numa chave nomeada
  por quem o usa.
- `PLANO_WIDGETS.md`: `SpinBox` vira ✅ e sai de `Comp`/`●` para `Built`/`◐`;
  `QDoubleSpinBox` vira 🟡 (coberto pelo `step`, falta a prop `decimals`). O §3
  ganhou duas correções de rumo:
  - o `●` estava marcando **duas** coisas — "valor que o app nomeia" (nunca
    bloqueou nada) e "estado sem nome natural" (esse sim). A mesma correção que
    a linha do `Spinner` já tinha recebido na 0.53;
  - o que de fato trava `Tabs`, `Accordion`, `GroupBox`, `Frame`, `ToolBar` e
    `StatusBar` é outro item, que não estava na lista: **componente não aceita
    filhos** (não há `<slot/>`; o conteúdo escrito dentro da tag é descartado na
    expansão). Entrou como habilitador P1.

### Quebras
- `app:` passa a ser **prefixo reservado** de ação, ao lado de `clipboard:`,
  `open:`, `window:` e `style:`. Uma ação que já se chamasse `app:algo` dentro de
  um componente era entregue ao `update` desse componente com o nome inteiro;
  agora ela perde o prefixo e vai para a tela atual. Renomeie a ação se for o
  caso — nenhum exemplo ou template do repositório usava esse nome.

---

## [0.62.2] — 2026-08-30

Publicação de manutenção: **o motor não mudou**. Nenhum arquivo de `src/` é
diferente da 0.62.1 — a comparação está no commit.

A 0.62.1 saiu junto com a primeira versão da CLI, e desde então o trabalho todo
foi do lado dela (`glacier-cli` 0.2.0: Makefile, `fazer.bat` e empacotamento nos
projetos criados). Esta versão existe para que o `engine-version.txt` que a CLI
grava — e portanto o `glacier-ui = "…"` do `Cargo.toml` de todo projeto novo —
aponte para uma release publicada no mesmo dia que ela, em vez de para uma
anterior.

Quem já está em `^0.62` não ganha nem perde nada atualizando.

---

## glacier-cli 0.2.0 — 2026-08-30

Só a CLI (`crates/glacier-cli`). O motor não mudou e segue em 0.62.1.

### Adicionado
- **Todo projeto criado por `glacier new` já sai empacotável e instalável**, nos
  dois sistemas, pelos dois lados: um `Makefile` (Linux) e um `fazer.bat`
  (Windows, onde não há make), herdados por todos os presets via `_comum`.

  | | Makefile | fazer.bat |
  |---|---|---|
  | para Windows | `make windows` (cross-compile, cargo-xwin) | `fazer build` (MSVC nativo) |
  | empacotar Windows | `make windows-dist` → `.zip` | `fazer dist` |
  | empacotar Linux | `make linux-dist` → `.tar.gz`, `make deb` | — |
  | instalar | `make install` / `install-sistema` | `fazer instalar` |

  O motivo: até aqui o `new` entregava um projeto que roda com `cargo run` e
  para por aí. Transformá-lo em algo que outra pessoa instala era um problema
  não resolvido — e um com armadilha, porque a parte que quebra não dá erro.

  O `.exe` sai com `+crt-static`: sem isso ele exige o Visual C++
  Redistributable na máquina de destino e falha com uma caixa de erro que não
  diz qual DLL faltou.

- **Instaladores em `packaging/`**, dentro do pacote. No Windows, um
  `instalar.bat` que copia para `%LOCALAPPDATA%\Programs` e cria o atalho no
  menu Iniciar **sem pedir administrador** — um app de usuário não precisa de
  elevação para ser instalado. No Linux, um `instalar.sh` que instala em
  `~/.local` (ou `--sistema` para `/usr/local`) e gera o `.desktop`.

- **`conferir-pacote`**, em que todo alvo de pacote termina. O app lê `views/`
  em runtime — é o que dá o hot-reload —, então um pacote sem essa pasta
  compila, empacota, instala e abre: numa janela vazia, na máquina de quem
  baixou, sem nenhuma mensagem que aponte a causa. A conferência compara a
  contagem de arquivos e falha antes de o `.zip` existir. A ideia (e o custo de
  não a ter) vem do Makefile do rustploy.

- **Um wrapper de três linhas** é o que vai para `/usr/bin` (no `.deb`) e para
  `~/.local/bin` (no `instalar.sh`); o binário de verdade fica ao lado do
  `views/`, e o wrapper faz `cd` antes de executar. Sem isso, rodar o app de
  qualquer outro diretório o faria procurar os templates onde eles não estão —
  o mesmo bug que a conferência acima previne no empacotamento, só que na
  instalação. O `.desktop` leva `Path=` pelo mesmo motivo, e o atalho do Windows
  leva `WorkingDirectory`.

### Corrigido
- `scaffold` agora substitui os marcadores `{{…}}` em arquivos **sem extensão**
  (`Makefile`) e em `.bat`/`.sh` — sem isso o Makefile gerado sairia com
  `{{nome_projeto}}` literal no lugar do nome do app —, e dá `+x` aos `.sh`
  escritos, que `fs::write` cria em `644`. Um `instalar.sh` sem o bit de
  execução propagaria a permissão errada para dentro do `.tar.gz`.

## [0.62.1] — 2026-08-30

### Adicionado
- **`glacier`, a CLI de bootstrap** (`crates/glacier-cli`, publicada como
  `glacier-cli`). O repositório vira um workspace: o motor continua sendo o
  pacote da raiz, e a CLI é um crate à parte.

  ```bash
  cargo install glacier-cli
  glacier new
  ```

  O motivo: um projeto glacier tem `Cargo.toml`, `src/main.rs`, um `.gv` com
  cabeçalho, um `.gss`, um `.luaurc` e uma árvore de scripts Luau — e montar
  isso à mão, lendo o README arquivo por arquivo, é a parte mais chata de
  começar. O `new` faz um questionário, mostra um resumo e **só então** escreve:
  até a confirmação final, nada foi criado.

  Quatro presets, todos herdando `.gitignore`, `.luaurc` e
  `views/scripts/glacier.d.luau`:

  | id | O que é |
  |---|---|
  | `completo` | janela sem decoração com titlebar própria, tema + `.gss`, componentes com `<props>`, navegação, `fetch`, toasts, `@media` |
  | `minimo` | uma tela, um `.gss` e um bloco de script Luau |
  | `janelas` | `open_window`/`broadcast`/`close_window`, bandeja, instância única, geometria lembrada |
  | `rust` | o trait `Component` com estado tipado |

  O código dos presets não leva comentário: `src/main.rs`, os `.gv` e os `.luau`
  saem enxutos, e toda a explicação (como os caminhos resolvem, o que o `ctx`
  guarda, por que `main_window` traz o que traz) vive no README de cada preset.
  Os `.gv` usam recuo de 2 espaços.

  `glacier install-extensions` instala as extensões de VS Code (`.gv` e `.gss`).
  Elas vêm embutidas no binário e são empacotadas em `.vsix` na hora — sem Node,
  sem `vsce`. Editores procurados no `PATH`: `code`, `code-insiders`, `cursor`,
  `codium`, `windsurf`.

  A CLI **não tem dependências** (nem `clap`, nem o próprio `glacier-ui`): ela
  existe para tirar alguém do zero, e um `cargo install` que leva minutos
  derrotaria o propósito.

- **Pacote Debian da CLI** (`make deb-cli` / `make install-cli`), para exercitar
  o `glacier` como o usuário final o vê: no `PATH`, longe do `target/`, sem
  passar pelo crates.io. São ~270 KB, só o binário.

  `make check-deb` (que o `deb-cli` já chama) confere o **DT_NEEDED do ELF
  empacotado**, e não a linha `Depends`: o `dpkg-shlibdeps` declara o mínimo e
  omite o que vem por transitividade — `libgcc_s.so.1` é exigido pelo binário e
  mesmo assim não aparece no `Depends`, porque `libgcc-s1` já vem por `libc6`.
  Conferir só o `Depends` deixaria passar uma biblioteca nova de verdade. O alvo
  falha se aparecer qualquer coisa fora da glibc.

- **`tests/presets_cli.rs`** — cada preset é materializado num diretório
  temporário e carregado num `GlacierUI` de verdade. É o que pega o que a
  compilação não pega: um `<link rel="import">` apontando para a pasta errada,
  uma stylesheet com caminho relativo errado, um erro de sintaxe no Luau —
  falhas que só apareceriam na primeira vez que alguém rodasse o projeto novo.

### Mudado
- **`sse`/`websocket`: o callback é a função, não o nome dela.** O motor sempre
  aceitou as duas formas (`handler_key` casa `Value::Function` antes de tentar
  resolver uma string como global), mas toda a documentação, o prelúdio e os
  exemplos ensinavam só a forma por nome — então na prática a API *era* por
  nome. Agora a função é a forma canônica em todo lugar:

  ```lua
  sse_conn = sse("https://sse.dev/test", {
      on_open    = function() ctx.sse_status = "aberto" end,
      on_message = function(data) ctx.sse_msg = data end,
  })
  ```

  Com isso vêm closure, upvalue e método de tabela — o handler não precisa mais
  ser global nem ter nome. O `glacier.d.luau` dos presets ganhou o tipo
  `StreamOptions`, que declara cada callback como função, para o luau-lsp guiar
  para a forma certa.

  O nome de função global **continua aceito**, como atalho: apps escritos antes
  disto não quebram. Mas ele obriga o handler a ser global, não fecha sobre
  nada, e falha em silêncio quando o nome está errado — o evento chega e não
  chama ninguém.

### Corrigido
- **`examples/stream_lua` não abria.** Os dois `.gv` apontavam para
  `stream_lua.luau`/`stream_local.luau` e os arquivos no disco eram `.lua`, então
  o exemplo morria com "Falha ao ler script Luau externo" na primeira execução.
  Nenhum teste pegava: o parse de um `.gv` não resolve o `src` (o bloco é
  recortado por texto antes), e o caminho só é lido quando o motor REGISTRA o
  componente. Arquivos renomeados, e `tests/exemplos_gv.rs` ganhou
  `todo_script_src_aponta_para_um_arquivo_existente`, que confere todo
  `<script src>` de `examples/`, `templates/` e dos presets da CLI.

- **Um `<script>` citado em comentário XML quebrava o template.** Escrever
  `<!-- mova para um arquivo com <script src="x.luau"> -->` num `.gv` derrubava
  o carregamento com um `syntax error: [string "<script:…>"]:1: Incomplete
  statement` — uma mensagem sem nenhuma relação visível com o comentário que a
  causava.

  As duas varreduras que procuram o bloco discordavam: `eval::strip_script`
  pulava comentários (via `find_script_open`), mas `luau::extract_script` e
  `luau::extract_script_src` faziam um `find("<script")` cru. O parser de markup
  tirava o bloco certo enquanto o Luau compilava o texto errado — o corpo
  "extraído" começava no `>` da tag CITADA e ia até o `</script>` de verdade,
  arrastando o resto do comentário e a tag de abertura real como se fossem
  código.

  `find_script_open` virou `pub(crate)` e passou a ser a única definição de onde
  o bloco começa; as três funções agora concordam sempre. Quatro testes de
  regressão em `src/luau/mod.rs`, e os templates do `glacier new` citam a tag
  nos comentários de propósito — `tests/presets_cli.rs` os carrega num motor, o
  que os torna fixture viva do caso.

- **`tests/exemplos_gv.rs` era mais estrito que o motor.** Ele parseava cada
  `.gv` cru, enquanto o motor faz duas passadas antes (`strip_script` e
  `normalize_bare_directives`, ver `parse_markup`). Markup que abre sem problema
  no app — um `else` pelado como atributo, um `<` dentro de um bloco de script —
  era recusado pelo teste. Agora ele espelha o pré-processamento do motor.
## [0.62.0] — 2026-08-28

### Adicionado
- **`spread`: passar um objeto inteiro no lugar de um atributo por campo.** O
  call-site de um card em lista era uma parede de mapeamentos **identidade** —
  o nome à esquerda igual ao campo à direita, ruído de digitação sem informação
  nenhuma:

  ```xml
  <ServiceCard for-each="linhas" var="c"
      id="{c.id}" nome="{c.nome}" porta="{c.porta}" cpu="{c.cpu}" mem="{c.mem}" />
  ```

  ```xml
  <ServiceCard for-each="linhas" var="c" spread="{c}" />
  ```

  Cada campo do objeto cai na prop declarada de mesmo nome. Apelido em
  português: `espalhar`.

  O que ele deliberadamente **não** é: uma prop-objeto (`card="{c}"` e
  `{card.id}` dentro do componente). Ali o `<props>` passaria a declarar `card`
  e mais nada, e `{card.nmae}` voltaria a renderizar vazio em silêncio — o typo
  invisível que a 0.61 existe para fechar. Semeando as props **declaradas**, o
  dentro do componente não muda (`{id}`, `{nome}`), todas seguem verificadas, e
  a checagem ainda **ganha alcance**: uma prop obrigatória que o *dado* não
  trouxe passa a errar, não só a que o markup esqueceu.

  - só as props que o `<props>` declara entram; campo sobrando é ignorado (o
    objeto que vem do Luau quase sempre carrega mais do que o componente usa, e
    recusá-lo tornaria o spread inútil no caso para o qual ele existe);
  - atributo escrito à mão **ganha** do spread — é como se sobrepõe um campo;
  - campo ausente cai no `default` do `<prop>`;
  - sem `<props>`, não há o que filtrar: todo campo entra na camada (segue
    valendo a regra da 0.61 — quem não declara não é checado);
  - valor **vazio** (a chave ainda não carregou) vale como "nenhum campo", e o
    que faltar erra como `MissingProp`, que aponta *qual* prop com mais
    precisão; um escalar ou uma lista, aí sim, é `InvalidSpread`.

  Uma **lista** aninhada já atravessava a fronteira de componente sem isto (o
  valor vai como JSON e o `for-each` de dentro reparseia a chave), e continua:
  `spread="{c}"` com um `c.tags` dá um `<text for-each="tags" var="t">` dentro
  do componente.

- **`{item}` de um `for-each` resolve para o item inteiro.** Um objeto expunha
  só os campos (`{c.nome}`); o item em si não estava na camada, e `{c}`
  renderizava vazio. Agora ele é o JSON do item — é o que o `spread` repassa.

### Mudado
- O `README` ganhou a seção `<props>` que o índice já prometia desde a 0.61
  (o link apontava para uma âncora que não existia), agora com o `spread`.

### Quebras
- `{item}`, para um item de **objeto** num `for-each`, deixa de cair para o
  contexto de baixo: antes um `{c}` solto pegava uma chave global `c`, se
  houvesse; agora resolve para o JSON do item. Só afeta um template que use o
  nome da variável de laço *também* como chave global — renomeie um dos dois.
- `GlacierError` ganhou `InvalidSpread`; um `match` exaustivo sobre ele precisa
  do braço novo.

---

## [0.61.0] — 2026-08-28

### Adicionado
- **`<props>`: o contrato de um componente.** Um `<component>` pode declarar as
  props que aceita, e a declaração passa a ser verificada no ponto de **uso**.

  ```xml
  <component>
      <props>
          <prop name="nome" />
          <prop name="cor" default="#89B4FA" />
      </props>

      <text content="{nome}" color="{cor}" />
  </component>
  ```

  - prop passada e não declarada é erro, citando as que existem;
  - prop declarada **sem** `default` é obrigatória; com `default`, o valor entra
    quando quem chama omite;
  - um `<props>` vazio é um contrato ("não aceito prop nenhuma"), não a ausência
    de um;
  - **sem `<props>`, nada muda** — declarar é opcional, e o componente que lê o
    contexto global em vez de receber props continua funcionando.

  O motivo de isto ser uma feature e não um comentário no topo do arquivo: as
  props entram como uma **camada** sobre o contexto de quem usa, e um lookup que
  falha na camada cai para o contexto de baixo. Sem contrato, `<Cartao
  nomee="Alice" />` não renderiza vazio — renderiza o `nome` que existir no
  contexto global. O typo era invisível até alguém reparar no valor errado na
  tela.

### Mudado
- **O cabeçalho passou a ser obrigatório em arquivo.** Todo `.gv` começa com
  `<screen>` (uma janela) ou `<component>` (o resto). Markup **inline**
  (`Template::Inline`, o que os builtins da lib usam) segue sendo fragmento: não
  há arquivo nem janela a que um cabeçalho se aplique, e a regra distingue pela
  **origem**, não pelo conteúdo.
- **O cabeçalho tem de envolver o arquivo inteiro.** Três meios-termos que
  passavam calados viraram erro de parse:
  - `<screen>` escrito como **irmão** do layout: os metadados até eram
    recolhidos (a janela abria com o título certo), mas o layout virava um
    `Fragment` e ganhava um `column!` implícito em `shrink` por volta — um
    `height: fill` na raiz mudava de comportamento sem aviso;
  - `<screen>`/`<component>`/`<resources>` **aninhados no meio do layout**: eram
    descartados na avaliação, então a subárvore sumia da tela em silêncio (a
    validação antiga só olhava o nível de topo);
  - `<props>` num `<screen>`: uma janela é aberta, não usada por outro template
    — não há quem lhe passe props.

### Quebras
- Um `.gv` sem cabeçalho não carrega mais. Migrar é envolver o arquivo em
  `<screen title="…" size="…">` (se for a tela de uma janela) ou `<component>`
  (se for importado por outro template), e mover `<style>`/`<link>`/`<import>`/
  `<script>` para um `<resources>` dentro dele. Os 35 `.gv` deste repositório
  foram migrados nesta versão e servem de referência.
- `GlacierError` ganhou `UnknownProp` e `MissingProp`; um `match` exaustivo sobre
  ele precisa dos dois braços novos.

---

## [0.60.0] — 2026-08-28

### Adicionado
- **`<component>`: o cabeçalho de quem não é janela.** A 0.59 deu ao template um
  cabeçalho (`<screen>` + `<resources>`), mas nem todo `.gv` é uma tela: um
  arquivo importado por outro (`<import>`) é um pedaço de tela — um card, um
  item de menu, um badge —, e `title`/`size` ali não têm a quem se aplicar. Usar
  `<screen>` nesses arquivos funcionaria, e era justamente o problema: a tag
  prometeria uma janela que não existe.

  ```xml
  <component>
      <resources>
          <style>
              .stat_card { background: #161B22; padding: 16 22; }
          </style>
      </resources>

      <column class="stat_card">
          <text class="stat_num" content="{value}" />
      </column>
  </component>
  ```

  Mesmo agrupamento do `<screen>` (o `<resources>` vale nas duas raízes, e é
  igualmente opcional), com uma diferença deliberada: **o `<component>` não leva
  atributo nenhum**. `title=` ali é erro de parse, com a explicação junto
  (`title/size descrevem uma JANELA, e um <component> não é uma — quem é janela
  usa <screen>`); qualquer outro atributo também erra, lembrando que as props de
  um componente vêm de quem o usa. Apelido em português: `<componente>`.

  Nada é obrigatório: um `.gv` sem cabeçalho continua válido, e um componente
  pode seguir com as declarações soltas na raiz.

---

## [0.59.0] — 2026-08-28

### Adicionado
- **Cabeçalho da tela: `<screen>` + `<resources>`** — um template pode declarar,
  no próprio arquivo, o que a **janela** é, e separar o que não desenha do que
  desenha. Até aqui um `.gv` era uma lista de coisas soltas no mesmo nível: o
  `<style>`, que não aparece na tela, ficava lado a lado com o `<container>`, que
  aparece — sem nenhuma fronteira entre "o que a tela precisa para existir" e "o
  que a tela mostra". E o arquivo que descreve a tela não sabia como ela se chama
  nem de que tamanho nasce: título e tamanho só existiam no builder Rust, o que
  obrigava a sair do `.gv`, editar o `main.rs` e recompilar (perdendo o
  hot-reload) para mudar um título — e dava um título só para todas as telas da
  mesma janela, porque ele era decidido uma vez no boot.

  ```xml
  <screen title="Detalhe do serviço" size="960 700" min-size="640 480">
      <resources>
          <style scoped="true">
              .card { padding: 18; background: #161B22; }
          </style>
          <script src="detalhe.luau"></script>
      </resources>

      <container class="card">
          <text content="{servico}" />
      </container>
  </screen>
  ```

  Atributos: `title`/`titulo`, `size`/`tamanho` (`"960 700"`, `"960x700"` ou
  `"960, 700"` — um par de números, como o `padding`, porque `width`/`height` já
  querem dizer outra coisa no layout), `min-size`/`minSize` e
  `resizable`/`redimensionavel`. As tags aceitam apelidos em português
  (`<tela>`, `<recursos>`), como o resto do vocabulário.

  As regras de convivência:
  - **O cabeçalho é opcional** — nenhum `.gv` existente precisa mudar; a forma
    solta continua válida e as duas terminam na mesma árvore.
  - **O template ganha do builder** — `GlacierDaemon::title()`/`main_size()`
    viram o valor de quando o arquivo não diz nada; um campo não declarado não
    opina.
  - **O título acompanha a navegação** — entrar numa tela que declara `title`
    troca o da janela; sair para uma que não declara devolve o título base.
  - **O tamanho é de quem abre a janela** — navegar não redimensiona, e o
    hot-reload só redimensiona quando o número mudou no arquivo (senão cada
    `Ctrl+S` desfaria o arrasto que você deu no canto da janela).
  - **A geometria lembrada ganha do `size`** — num app com
    `remember_window_geometry`, o `size` do template é o de primeira abertura; o
    tamanho em que o usuário deixou a janela vence (com o `min-size` declarado
    valendo de piso).
  - **Janela-filha herda do arquivo** — `open_window({ file = "detalhe.gv" })`
    usa o título/tamanho declarados lá dentro, e a chamada ainda pode sobrepô-los.
  - **Componente importado ignora os metadados** — um `.gv` trazido por
    `<import>` é pedaço de tela, não janela.

  O `<resources>` é opcional: com uma ou duas declarações, elas podem ficar
  soltas dentro do próprio `<screen>`.

  **O cabeçalho erra alto.** Ele é a parte do template que não desenha nada, e
  por isso um engano ali não teria sintoma: a tela abriria igual, só que sem o
  que o autor escreveu. Viram erro de parse, com linha, coluna e trecho: atributo
  desconhecido no `<screen>` ou no `<resources>`, `size`/`min-size` que não seja
  um par de números (`size="960px"`, `size="960"`), `resizable` que não seja
  booleano, um widget dentro do `<resources>` (com a dica de movê-lo para depois
  do `</resources>`) e um `<resources>` fora de um `<screen>`.

  API nova: `GlacierUI::screen_meta`, `GlacierUI::current_screen_meta`,
  `GlacierUI::current_screen_name` e o tipo `ScreenMeta`, re-exportado na raiz.
  `examples/controle_externo` foi migrado para a forma nova.

---

## [0.58.6] — 2026-08-28

### Adicionado
- **`external::sender()`** — canal para **injetar ações no motor a partir de
  qualquer thread**. Até aqui tudo o que acontecia na UI nascia de um evento do
  loop do iced (clique, tecla, tick), o que deixava de fora um caso legítimo: o
  app tem uma thread própria — um servidor HTTP local, um watcher de arquivos,
  uma integração com o SO — que precisa **acionar** a UI, não só ler o estado
  dela. As saídas eram ruins: espelhar o estado num `Arc<Mutex<…>>` paralelo
  (que diverge do contexto do motor na primeira ação que esquecerem de
  replicar) ou simular eventos de entrada no servidor gráfico.

  O remetente ([`ExternalSender`]) é `Clone + Send`, criado **antes** de
  `run()`, e expõe o mesmo vocabulário dos templates: `click(acao)` (como um
  `<Button on_click>`), `action(acao, valor)` (como um `onChange`) e
  `patch(pares)` (escreve no contexto). Por isso **toda** ação que a UI declara
  já é alcançável de fora — inclusive as que forem adicionadas depois, sem
  lista para manter em dia.

  As mensagens vão sempre para o motor da janela **principal**, inclusive
  quando ela está recolhida na bandeja (nesse estado o motor segue vivo e só a
  janela sumiu, ver 0.48) — então um app de bandeja continua inteiramente
  dirigível de fora. A subscription que drena o canal só é registrada se alguém
  chamou `sender()`: quem não usa não paga o poll. Exemplo em
  `examples/controle_externo/`.

## [0.58.5] — 2026-08-24

### Adicionado
- **`zip_dir(origem, destino)`** (Luau) — compacta um diretório num `.zip`
  escrito direto no caminho de destino, criando os diretórios pais que
  faltarem. Mesmo molde síncrono de `write_file`/`append_file` (não
  suspende como `confirm()`/`fetch()`/`open_file()` — I/O local, não rede
  nem diálogo). Recebe o caminho **final** já resolvido em vez de zipar
  "em algum lugar" pra depois mover — mover um `.zip` pronto exigiria um
  primitivo binary-safe que não existe (`write_file` só aceita `String`
  Lua, que precisa ser UTF-8 válido). Combinado com `pick_folder()`
  (0.58.4), dá o roteiro "escolher pasta → zipar direto lá" sem arquivo
  intermediário. Nova dependência `zip` (`deflate-flate2`, reaproveitando
  o `flate2` já existente).

## [0.58.4] — 2026-08-24

### Adicionado
- **`open_file`/`open_files`/`save_file`/`pick_folder`** (Luau) — diálogo de
  arquivo/pasta **nativo do SO** (via `rfd`), cobrindo os quatro modos:
  arquivo único, múltiplos arquivos, salvar como e diretório. Segue
  exatamente o mesmo padrão suspensivo de `confirm()`/`fetch()`: a
  corrotina Lua cede um pedido (`__glacier_file_dialog`), o motor mostra o
  diálogo fora da thread de UI (`iced::Task::perform`, sem travar o app) e
  retoma a corrotina com o resultado — `local caminho = open_file{...}`
  tem a aparência de `async/await` síncrono. Cancelado vira `nil`;
  `open_files` devolve um array Lua de caminhos. `opts` aceita `title`,
  `filters` (`{{name=, extensions={...}}, ...}`), `starting_dir` e (só em
  `save_file`) `default_name`. Só Lua por enquanto — mesma limitação que
  `confirm()` já tem pro lado Rust hoje. Exemplo em `examples/file_dialog/`.

## [0.58.3] — 2026-08-24

### Corrigido
- **`hidden`/`disabled` com placeholder** (`hidden="{oculto}"`) agora
  resolvem de verdade contra o contexto. Eram comparados no PARSE contra a
  string crua do placeholder (nunca `"true"`/`"false"` ainda), então o data
  binding que a documentação promete nunca ligava — um `hidden="{parado}"`
  deixava o elemento visível (ou o spinner girando) pra sempre. O valor com
  `{...}` agora vai para `UiNode::bool_templates` e é interpolado em
  `eval.rs` com o mesmo teste de verdade do `if` (`true`/`1`/`yes`/`on`/
  `sim`), mesma solução que os atributos numéricos (`NumAttr`) já tinham.

### Adicionado
- **`append_file(path, texto)`** (Luau) — irmão do `write_file` que
  acrescenta em vez de sobrescrever, criando o arquivo e os diretórios que
  faltarem na primeira chamada. Sustenta um log que sobrevive a um crash no
  meio de uma produção longa, sem manter o arquivo inteiro em memória nem
  suspender a corrotina num read-modify-write via `fetch("file://…")`.

## [0.58.2] — 2026-08-24

### Adicionado
- **`<MenuBar>`/`<Menu>`/`<MenuItem>`/`<MenuSeparator>`/`<ContextMenu>`** —
  menu bar ancorada (File/Edit-style) e menu de contexto (botão direito),
  com submenus recursivos a profundidade arbitrária (`crate::menu`, novo
  módulo). `<Menu>` aninha normalmente dentro de outro `<Menu>`/
  `<ContextMenu>` (mesma mecânica genérica de filhos que `<Column>`/`<Row>`
  já tinham — nenhum campo recursivo novo no AST); `items="chave"` alterna/
  complementa a markup estática com um array JSON dinâmico vindo do
  contexto, mesma convenção de `<Select options="…">`, permitindo montar o
  menu inteiro por Luau (`ctx.meu_menu = {...}`). Cliques em `<MenuItem>`
  reaproveitam 100% do roteamento de ação existente
  (`route_to_owner`/`LuauComponent::run_inner`) — nenhuma API nova no lado
  Lua. Estado do menu aberto é um único `Option` global em `GlacierUI`
  (como `dialog`), não uma instância por widget: só um menu/cascata pode
  estar aberto por vez no app inteiro, então nenhum dos pré-requisitos de
  "estado por instância" do `PLANO_WIDGETS.md` §3 se aplica. Overlay
  próprio (`stack![]` + posicionamento por `padding`, ancorado na última
  posição de cursor conhecida — não no `iced::advanced::Overlay` nativo,
  documentado como upgrade de v2 no cabeçalho de `menu.rs`), com flip de
  borda quando o painel não cabe na tela e destaque de hover por linha
  (via `button`, não `container` — só widgets com `Status` recebem o hover
  do iced sozinhos). Exemplo em `examples/menus/`.

## [0.58.1] — 2026-08-21

### Adicionado
- **`<template>`** — uma tag unificando `<ForEach>`/`<If>`/`<ElseIf>`/`<Else>`
  sob um nome só (o nome que Vue/Alpine já usam para a mesma ideia:
  `<template v-if>`/`<template x-if>`/`<template x-for>`), mapeando pros
  MESMOS `NodeType` (zero mudança em `eval.rs`/`widget.rs`) — a flavour
  depende de qual atributo está presente: `for-each="…" var="…"` (aceita
  também os aliases de `<ForEach>` — `items`/`source`/`itens`/`origem` — e
  os da forma-atributo — `forEach`/`foreach`/`each`/`repeat`) vira
  `NodeType::ForEach`; `else` (bare) vira `NodeType::Else`; `else-if="…"`
  vira `NodeType::ElseIf`; `if="…"`/`cond="…"` vira `NodeType::If`; sem
  nenhum desses, `<template>` agrupa os filhos incondicionalmente (útil
  para um componente devolver mais de uma raiz sem `<Row>`/`<Column>`
  artificial). Como `<If>`/`<ForEach>`, hoista os filhos como irmãos do
  pai — SEM nó wrapper — o que a forma-atributo `if=`/`for-each=` num
  elemento comum não faz (ela sempre produz um único nó: o próprio
  elemento). Combinar `for-each` e `if`/`cond` no MESMO `<template>` não é
  suportado (a filtragem por item vai num `<template if=…>` ANINHADO no
  corpo do `for-each`, não em atributos irmãos na mesma tag) — mesma
  limitação que já existia entre `<ForEach>` e `<If>` como tags separadas.
  **Nota de implementação**: as quatro tags legadas já tinham exatamente
  essa semântica de "hoist sem wrapper" (`eval.rs::expand_children`, passo
  4) — o que faltava era só o NOME `<template>`; por isso `<template>` lê
  `if`/`else`/`else-if`/`for-each` pelo vocabulário das TAGS (`cond`/
  `items`), não pelo da forma-atributo (que usa os mesmos nomes de
  atributo em QUALQUER elemento e teria interceptado o nó antes do
  despacho por `NodeType` chegar a rodar). Estudo e proposta em
  `docs/plano-convergencia-templates-gui-webui.md` (rustploy) — é
  justamente o par sintático que a Fase 4 desse plano (transpilação para
  Alpine no browser) já ia gerar como SAÍDA; agora o `.gv` fonte pode
  falar a mesma língua.

## [0.58.0] — 2026-08-21

Sem quebra de API — o bump de *minor* aqui é só a marca da Fase 1 do plano
de convergência de templates do rustploy fechando (o próprio plano já
nomeava a versão-alvo da fase como "glacier-ui 0.58"), não o sinal de
incompatibilidade que a convenção deste changelog normalmente usa.

### Adicionado
- **`platform="desktop"`/`"web"`** em qualquer elemento — filtro
  independente de `if`/`else-if`/`else` (não participa da cadeia, não
  mexe em `last_if`, não precisa de `cond`/`if=` nenhum pra existir):
  `<if platform="desktop">`/`<column platform="web">`/combinado com outro
  directive no mesmo nó. Um valor que não bate com o novo
  `eval::current_platform()` — `"desktop"` para todo alvo de hoje,
  `"web"` só quando/se um alvo `wasm32` existir — some o nó inteiro, mesmo
  tratamento do skip de `<import>`/`<link>`/`<style>`. Deixa cromo
  só-desktop (titlebar borderless, resize handles) e só-web (PWA/service
  worker) convivendo no MESMO arquivo em vez de forçar dois. Item 7
  (opcional) da Fase 1 do plano de convergência de templates do rustploy —
  **fecha a Fase 1** (7/7 itens).

## [0.57.11] — 2026-08-21

### Adicionado
- **`href` de `<link rel="import" href="…">` resolvido relativo ao arquivo
  importador**, como o `require` do Luau já faz desde a 0.22 (mesmo
  algoritmo de normalização de caminho, `luau::normalize_key`, agora
  reaproveitado fora do universo Luau). Um `href` nu (`href="child.gv"`)
  passa a resolver contra o diretório do `.gv` que declarou o `<link>`, não
  contra o CWD do processo — permite dois templates vizinhos numa subpasta
  se referenciarem sem o caminho completo desde a raiz do workspace. O
  caminho absoluto-do-workspace continua funcionando sem mudança nenhuma:
  a resolução só troca de candidato quando o relativo ao importador não
  existe. Mesmo tratamento aplicado à forma tag `<Import from="…">`. Item 6
  da Fase 1 do plano de convergência de templates do rustploy.

## [0.57.10] — 2026-08-21

### Adicionado
- **`<hr>`/`<Hr>`/`<HR>` como alias de `<Rule>`.** O parser já tinha o
  mecanismo de alias (`if`/`se`, `on_change`/`on-change`…); só faltava
  aplicá-lo aqui. Sem mudança de comportamento — `<hr />` parseia
  exatamente como `<rule />` já parseava. Item 5 da Fase 1 do plano de
  convergência de templates do rustploy.

## [0.57.9] — 2026-08-21

### Adicionado
- **`empty`/`not_empty`** — condição bare (como `else`) que lê `cond` como o
  JSON cru de uma lista já presente no contexto (`ctx.proj_secrets =
  "[...]"`) e casa se ela tiver zero elementos (ou não for um array JSON
  válido — "sem lista ainda" também conta como vazio) ou o oposto. Funciona
  nas duas formas de `if`/`else-if` (atributo e tag). Aposenta os `*_count`
  que só existiam pra um template ter algo pra comparar com `equals="0"`.
  Item 4 da Fase 1 do plano de convergência de templates do rustploy.

### Alterado
- `normalize_bare_directives` (o preprocessor que reescreve `else`/`senao`
  desacompanhados) generalizado pra uma tabela de palavras em vez de dois
  blocos hardcoded — mesma proteção de fronteira de nome que a 0.57.7 deu
  pro `else-if`, agora reaproveitada pro `empty`/`not_empty` novos.

## [0.57.8] — 2026-08-21

### Adicionado
- **`one_of`** (alias `equals_any`) — compara `cond` contra uma lista
  separada por espaço, casando se bater com QUALQUER token dela:
  `if cond="{view}" one_of="projects project new_service service"`. Funciona
  nas duas formas de `if`/`else-if` (atributo e tag). Interpola a lista
  inteira de uma vez (não token a token), então tanto uma lista literal
  quanto uma vinda de variável (`one_of="{allowed}"`) funcionam — sem
  inventar gramática de expressão nova. Item 3 da Fase 1 do plano de
  convergência de templates do rustploy: o caso motivador é manter um item
  de navegação "aceso" em várias sub-telas ao mesmo tempo.

## [0.57.7] — 2026-08-21

### Adicionado
- **`else-if`**, nas duas formas que `if`/`else` já têm: atributo
  (`else-if="{x}" equals="y"` em qualquer elemento) e tag
  (`<ElseIf cond="{x}" equals="y">…</ElseIf>`). Encadeia com o `if`/`else-if`
  imediatamente anterior via o `last_if` que `expand_children` já mantinha —
  só avalia a própria condição quando o branch anterior deu falso, e
  short-circuita (nem avalia) quando algum já casou antes. Aplaina cadeias de
  tela que hoje precisam de um `<if>` aninhado dentro de cada `<else>`
  (um nível de indentação a mais por branch). Item 2 da Fase 1 do plano de
  convergência de templates do rustploy.

### Corrigido
- **`normalize_bare_directives` confundia `else-if`/`senao-if` com um
  `else`/`senao` desacompanhado.** O preprocessor que reescreve `<Text
  else>` em `<Text else="">` só checava se o que vinha depois das 4/5 letras
  era `=` (pulando espaços) — não se era parte de um nome de atributo mais
  longo. `else-if="{x}"` virava `else=""-if="{x}"`, XML inválido ("expected a
  whitespace not '-'"). Achado ao implementar o `else-if` acima; agora só
  reescreve quando o que segue é fronteira de nome (espaço, `=`, `>`, `/`).

## [0.57.6] — 2026-08-21

### Adicionado
- **`<Button>` aceita filhos.** Até aqui o conteúdo do botão só vinha do
  atalho `text="…"`; qualquer filho declarado era parseado (o campo
  `children` já é genérico pra todo `NodeType`) mas ignorado na renderização.
  Agora, quando o nó tem filhos visíveis, eles viram o conteúdo do botão —
  um filho único é usado direto (mesma ideia do `<Container>`), mais de um
  vira um `Row` implícito respeitando `spacing`/`align-y` do próprio nó
  (o caso comum é ícone + rótulo lado a lado). `text="…"` continua
  funcionando sem mudança quando não há filho nenhum. Item 1 da Fase 1 do
  plano de convergência de templates do rustploy (elimina o hack de usar
  `<row on_press>` no lugar de um `<Button>` de verdade, ex.: item de
  sidebar em `nav_item.gv`).

## [0.57.5] — 2026-08-20

### Corrigido
- **A bandeja não corrompe mais o parser Luau em locale de vírgula decimal.**
  `gtk::init()` (usado pela bandeja no Linux, via libappindicator) chama
  `setlocale(LC_ALL, "")`, e locale é estado **global do processo**. Em `pt_BR`,
  `de_DE`, `fr_FR` e afins o separador decimal vira vírgula, o `strtod` da libc
  passa a parar no ponto de `1024.0` — e o lexer do Luau, que usa `strtod` para
  converter literais numéricos, passa a rejeitar **todo número decimal** com
  `Malformed number`. Na prática, qualquer `require` de um módulo contendo um
  literal como `1024.0` falhava e o app quebrava.

  A thread da bandeja agora faz `setlocale(LC_NUMERIC, "C")` logo após o
  `gtk::init()`: datas, ordenação e textos seguem no locale do usuário, e só a
  conversão numérica volta ao neutro que o parser exige.

  Por que era difícil de enxergar: o bug **não reproduz** em máquina com locale
  de ponto decimal, e **não aparece nos testes** (que não sobem GTK, então o
  processo fica no locale `"C"`). Pior, num binário compilado com
  `panic = "abort"` o erro de Lua nem chega a ser reportado — ele viaja
  desenrolando a pilha através dos frames do `mlua`, que aí são `nounwind`, e o
  processo morre com `SIGABRT` sem mensagem nenhuma. Apps que embarcam a glacier
  devem manter `panic = "unwind"`, que é o que o `mlua` exige.

---

## [0.57.4] — 2026-08-19

### Corrigido
- **`<ComboEdit>` ainda sumia o texto ao desfocar depois de digitar um valor
  livre (uma URL nova, ainda não salva) do zero** — sobrou depois da 0.57.3,
  que só cobria o caso de "acabou de selecionar uma opção salva". Causa: um
  mismatch dentro do próprio `iced_widget::combo_box::ComboBox` (não é código
  do glacier-ui) entre `layout()` e `draw()`. Os dois recebem um override
  opcional pro texto a mostrar quando o campo está desfocado
  (`self.selection`, formatado a partir da opção combinada) — mas com
  condições diferentes: `draw()` só usa o override se `self.selection` não
  estiver vazia, senão cai no buffer digitado; `layout()` aplica o override
  sempre que desfocado, **mesmo vazio**. Como `layout()` roda antes de
  `draw()` e é quem atualiza o parágrafo em cache que `draw()` de fato
  desenha (`state.value.raw()`), um valor digitado que não bate com nenhuma
  opção salva (`self.selection` vazia) fazia `layout()` sobrescrever esse
  cache com string vazia no frame em que o campo perdia o foco — o texto
  digitado continuava certo no contexto e no buffer interno do combo, só não
  era o que ia pra tela. Sem acesso ao código do `iced_widget` (é
  dependência do crates.io, não faz sentido fork/patch pra isso), a correção
  ficou no ponto de chamada (`widget.rs`): quando o valor do contexto não
  bate com nenhuma opção salva, passa pro `combo_box()` uma `SelectOption`
  sintética (`label = value = current`) em vez de `None`, garantindo que
  `self.selection` nunca fique vazia enquanto o valor digitado não for vazio
  — os dois caminhos (`layout()`/`draw()`) passam a concordar.

## [0.57.3] — 2026-08-19

### Corrigido
- **`<ComboEdit>` "piscava" texto sumindo/reaparecendo ao trocar o foco** —
  dois efeitos compostos do `combo_box::State` do iced (0.14):
  1. Ao escolher uma opção do dropdown (clique ou Enter), o próprio
     `combo_box` do iced zera o buffer interno de texto digitado como parte
     da seleção (pra limpar o filtro de busca) — mas o motor marcava
     `combo_synced` como já sincronizado nesse mesmo evento (`UiComboSelected`),
     então `sync_combos()` nunca via motivo pra reconstruir o `State` depois.
     Resultado: focar o campo de novo mostrava vazio (o buffer zerado),
     desfocar mostrava certo de novo (fallback pro valor do contexto, que
     nunca tinha sido tocado) — te dava a piscada. Removida a sincronização
     prematura só em `UiComboSelected` (mantida em `UiComboInput`, onde é
     necessária pra não atropelar uma digitação em andamento): agora a
     seleção força `sync_combos()` a reconstruir o `State`, o que reseeda o
     buffer certo.
  2. `sync_combos()` reconstruía o `State` com `with_selection(opts, selected)`,
     onde `selected` vinha só de `opts.iter().find(|o| o.value == ctx_val)` —
     se `ctx_val` fosse texto livre digitado (uma URL nova, ainda não salva)
     que não batia com nenhuma opção salva, `selected` virava `None` e o
     buffer interno era seedado com string vazia em vez do texto digitado,
     mesmo com `context_data` guardando o valor certo. Agora, sem match nos
     `options`, cai numa `SelectOption` sintética (`label = value = ctx_val`)
     só pro seed do buffer — não entra na lista de opções do dropdown.

## [0.57.2] — 2026-08-19

### Corrigido
- **`ActivateRequested` (ping do [`single_instance`](GlacierDaemon::single_instance))
  nunca chegava em `update()`** — a causa real por trás do "nem o foco nem o
  loading do launcher melhoraram" observado testando a 0.57.1. `event_stream`
  bloqueava numa thread dedicada em `std::net::TcpListener::accept()`,
  ponteada pro lado async por um `std::sync::mpsc` (o mesmo padrão que
  `crate::tray::event_stream` usa pro `tray-icon`, que é síncrono por
  natureza). O problema: `iced::stream::channel` roda o corpo dentro de
  `futures::stream::select(receiver, stream::once(corpo))`, e uma chamada de
  `poll()` que nunca devolve `Poll::Pending` (por bloquear a thread de
  verdade em vez de ceder via `.await`) morre de fome pro lado `receiver`
  dentro do mesmo combinator — o item chegava a ser mandado pro canal
  interno (confirmado com `ss` vendo o accept+close no SO, e depois com
  `eprintln!` vendo o `output.send` retornar `Ok`), mas a metade que o
  entregaria pra fora nunca era repolada. Trocado por
  `tokio::net::TcpListener::accept().await` (feature `net` do tokio, já
  habilitada) — sem thread dedicada, sem canal síncrono, cede de verdade a
  cada iteração. Confirmado corrigido via `eprintln!` temporário no
  `update()`: antes, nada; depois, `ActivateRequested recebido` a cada ping.

## [0.57.1] — 2026-08-19

### Corrigido
- **"Open"/reabertura da principal não trazia a janela pra frente no Wayland
  nativo** — `open_main()` (bandeja e [`single_instance`](GlacierDaemon::single_instance))
  só chamava `window::gain_focus`, que por baixo é o `focus_window()` do
  winit: no X11 manda `_NET_ACTIVE_WINDOW` e funciona, mas no Wayland nativo é
  **no-op** (o protocolo não deixa um cliente ativar a janela de outro à
  força — mesma classe de restrição do `window:drag`, já documentada). Agora
  soma um `request_user_attention(Critical)`: no Wayland o winit implementa
  isso via `xdg_activation_v1` (o cliente pede um token pra própria
  superfície e se auto-ativa), que Mutter/KWin honram; no X11 vira
  `XUrgencyHint`, inofensivo por cima do `gain_focus` que já resolve ali.
  Efeito colateral esperado: também deve encurtar o "carregando" que o shell
  do Wayland mostra ao clicar no launcher com o app já rodando — aquele
  indicador só some quando o compositor associa uma ativação de janela ao
  lançamento, o que antes nunca acontecia numa segunda tentativa que só pinga
  a instância existente e sai sem abrir janela nenhuma.

## [0.57.0] — 2026-08-19

### Adicionado
- **`GlacierDaemon::single_instance(app_id)`** — trava de instância única por
  processo do usuário: uma segunda tentativa de lançar o app pinga a primeira
  instância (que reabre/foca a janela principal — mesmo caminho do "Open" da
  bandeja) e `run()` retorna de imediato **sem** construir motor nem abrir
  janela nessa segunda tentativa. Pensado para apps com bandeja
  ([`GlacierDaemon::tray`]) que sobrevivem à última janela: sem a trava, cada
  clique perdido no launcher enquanto o app já está recolhido na bandeja abre
  uma instância nova, e o usuário acumula N processos sem perceber. A trava é
  um `TcpListener` em loopback numa porta derivada do `app_id` (novo módulo
  interno `single_instance`, mesmo padrão de thread dedicada + subscription do
  `tray`) — ver `src/single_instance.rs` para a troca feita (sem depender de
  mais crates, ao custo de uma chance pequena de colisão de porta com outro
  processo qualquer).

## [0.56.0] — 2026-08-06

### Adicionado
- **`<ComboEdit>`** — dropdown editável/pesquisável (`combo_box` do iced),
  primeiro widget do catálogo (`PLANO_WIDGETS.md`) a sair do planejamento:
  ao contrário de `<Select>`/`pick_list` (sem estado, reconstruído do zero a
  cada frame a partir do contexto), o `combo_box` do iced é **com estado** —
  precisa de um `combo_box::State` que sobrevive entre frames pra não perder
  o texto/filtro em digitação. O motor mantém esse estado num mapa novo
  (`GlacierUI::combos`/`widget::ComboMap`), keyed pelo binding `value`, com o
  mesmo mecanismo de "própria edição vs. mudança externa" que o `<TextArea>`
  já usa pros seus buffers (`combo_synced`/`combo_options_synced`,
  reconciliados em `GlacierUI::sync_combos`). Atributos: `options`/
  `label_field`/`value_field` (mesma forma do `<Select>`, array JSON no
  contexto), `value` (texto atual, digitado ou selecionado), `onChange`
  (cada tecla digitada — o motor já escreve o texto em `value` sozinho,
  como o `<TextArea>` faz com o seu buffer) e `onSelect` (só quando um item
  *já existente* da lista é escolhido — clique ou Enter num item filtrado),
  para um script reagir diferente a "digitou algo novo" vs. "escolheu algo
  que já conhecíamos". Caso de uso motivador (ver `examples/combo_edit/`):
  um campo de servidor com uma lista de pares servidor/token salvos, onde
  escolher um servidor da lista preenche o token sozinho.
- **`<TimePicker>`** — builtin composto (`TextInput` + `Button`) para
  entrada de horário: digitação direta no campo (`value`/`onChange`) ou um
  botão de ação (`onPick`, tipicamente abrindo um modal/diálogo próprio do
  app) para um seletor visual. Puramente apresentacional — sem estado
  próprio, sem `init`; a validação de formato e o modal de seleção ficam a
  cargo do app consumidor. Ver `examples/timepicker/`.
- **`GlacierDaemon::antialiasing(bool)`** — liga/desliga o MSAAx4 default do
  renderer do iced. Default `true` (preserva o comportamento atual). Motivado
  por uma investigação de scroll travando num app: numa máquina sem GPU
  compatível com o `wgpu` (Vulkan "não-compliant" recusado pelo driver, GL não
  enumerando adapter algum — ver `wgpu_hal::vulkan::adapter`), todo o
  renderizador cai pra software (`llvmpipe` ou o `tiny-skia` do próprio iced),
  e o antialiasing multiplica esse custo várias vezes por não ter hardware pra
  absorvê-lo. Confirmado via `perf`: a maior parte do tempo de CPU durante o
  scroll estava dentro de funções do rasterizador por software
  (`tiny_skia::pipeline::highp::bicubic`/`gradient`).
- **`AssetSource::supports_reload(&self) -> bool`** — novo método com corpo
  default (`true`, não quebra implementações existentes). Uma fonte embutida
  (assets compilados no binário) deve sobrescrever para `false`: o tick de
  hot-reload do `GlacierDaemon` agora consulta isto para decidir se inclui a
  subscription do timer, em vez de rodá-la pra sempre sem nunca ter trabalho
  de verdade a fazer.

### Corrigido
- **Tickers de hot-reload e de expiração de toast só rodam quando podem ter
  efeito** — antes, `GlacierDaemon::subscription` sempre incluía
  `iced::time::every(reload_period)` e `iced::time::every(toast_period)`,
  mesmo sem nenhuma janela com asset recarregável ou toast ativo. Cada tick
  processado força o `iced` a reconstruir a tela inteira via `view()` (é assim
  que o loop do `iced_winit` funciona — qualquer `Message` implica um redraw
  completo, não só das janelas afetadas). Num fallback por software (ver
  acima), isso custava um redraw cheio a cada ~250-500ms mesmo com o app
  parado. Agora cada ticker só entra na subscription quando
  `AssetSource::supports_reload()` é `true` em pelo menos uma janela (reload) ou
  há pelo menos um toast em exibição (toast).

## [0.54.0] — 2026-07-19

### Adicionado
- **`GlacierUI::register` liga `<script>` Luau, quando houver** — um
  `Component` Rust registrado via `register(Box<dyn Component>)` deixa de ter
  seu `<script>` descartado silenciosamente: se o `Template::File` carrega um
  bloco `<script>`, `LuauComponent::wrap` (`src/luau/mod.rs`) o embrulha, e
  cada ação passa a resolver por precedência — a função Lua de mesmo nome
  vence se existir; senão o hook Rust correspondente (`update`, `init`,
  `on_form_submit`, `on_broadcast`) roda no lugar. Unifica os dois caminhos
  de registro (`register` vs. `register_component`) quanto a scripting: antes
  só `register_component(name, path)` (sem `Box<dyn Component>`) aceitava
  Lua. `Template::Inline` continua sem suporte a `<script>` (sem `path` para
  resolver `src`/`require`, mesma limitação que `LuauComponent` sempre teve).
  Não quebra nada existente: nenhum registro via `register` tinha `<script>`
  até aqui.

## [0.53.0] — 2026-07-19

### Adicionado
- **`<ProgressBar>` formalizado como primitiva** (`QProgressBar` do Qt):
  `value`/`valor` (chave de contexto numérica — ausente/não-numérica conta
  como `min`), `min`/`max` (padrão `0`/`100`), `vertical`, `showValue`
  (percentual centralizado, como o `QProgressBar::textVisible`, default do
  Qt) e `color`/`cor` (o preenchimento — a track usa o `background` genérico
  do nó). Os quatro estilos builtin (`crate::style`) ganharam uma regra de
  tag `ProgressBar { }` — verde no `FROST` (como o Windows/Vista), `primary`
  nos outros três (como o Fusion do Widget Gallery).
- **`<Spinner>`/`<BusyIndicator>`** — o `QProgressBar` indeterminado
  (`setRange(0, 0)`)/`BusyIndicator` do QML: um anel de pontos girando sem
  fim, para operações sem duração conhecida. Reclassificado de `●` para `—`
  no `PLANO_WIDGETS.md`: ao contrário de `Tabs`/`SpinBox`/`Calendar`, um
  indicador indeterminado não guarda **valor** algum — só uma fase de
  rotação, que mora no `tree::State` do próprio widget (mesmo mecanismo do
  `AnimatedToggler`, ver `ANIMACOES.md`), então N instâncias na tela giram
  cada uma com seu relógio sem tocar o contexto global. Desenhado com
  `fill_quad` (pontos num anel, opacidade decaindo pelo rastro), sem puxar o
  trait `canvas`/`geometry::Renderer`. `color`/`cor`; sem cor, usa o
  `primary` do tema ativo (inclusive o de um estilo builtin).
- Exemplo `galeria_estilos` ganhou a seção "Indicadores" (progress bar
  bindado + spinner + botão que avança 10% por clique, voltando a 0 ao
  passar de 100%).

### Corrigido
- **`<ProgressBar>` sem `width` explícito colapsava a quase-zero** — visível
  demais quando um estilo builtin (ou classe do app) declara `ProgressBar {
  background; border-radius }`: como esses são campos **genéricos** do nó, o
  wrap "embrulha em `Container` se tiver background/borda" (compartilhado por
  todo `render_node`) entrava em ação e envolvia a barra num `Container` sem
  `width` — ou seja, `Length::Shrink`. Um `Shrink` ao redor do `Length::Fill`
  (o default do `progress_bar` do iced) colapsa a barra a quase-nada, sobrando
  só o `<Spinner>` vizinho visível. `ProgressBar` agora fica de fora desse
  wrap (já pinta o próprio trilho/borda no `.style()`, então era redundante
  de qualquer forma). `Button`/`Select` nunca sofreram disso: seu tamanho
  natural já é `Shrink`, não têm o que colapsar.

---

## [0.52.0] — 2026-07-18

### Adicionado
- **Estilos builtin (`glacier_ui::style`)** — o análogo dos `QStyle` do Qt:
  quatro estilos prontos (`FROST` claro nativo, `FUSION` claro cinza,
  `FUSION_DARK` escuro azul e `PHANTOM` escuro grafite), cada um uma
  `const Style` com paleta (vira o `iced::Theme`) + GSS de regras de tag
  (`Button { }`, `Select { }`, com `:hover`/`:active`/`:disabled`/`:focus`)
  instalado como **underlay** — abaixo de qualquer `.gss` do app, então
  classes/ids/atributos inline e `<link rel="theme">` continuam vencendo.
  - `GlacierDaemon::style(style::FUSION_DARK)` define o default do app inteiro
    (todas as janelas: principal, reabertura pela bandeja e filhas de
    `open_window`) — o análogo do `QApplication::setStyle`.
  - `GlacierUI::set_style(&Style)` para apps de janela única (ou troca manual).
  - **Troca em runtime sem componente**: ação builtin `style:<nome>` num botão,
    ou `onChange="style:set"` num `<Select>` (o valor escolhido é o nome). O
    nome do estilo ativo fica no contexto em `glacier_style`
    (`style::CONTEXT_KEY`) — é o `value` que o `<Select>` exibe.
  - O GSS de cada estilo publica a paleta como variáveis (`var(--primary)`,
    `var(--surface)`, `var(--border)`, …) para o `.gss` do app se ancorar nas
    cores do estilo ativo.
  - Um app pode declarar o próprio `const Style { … }` (campos `&'static str`)
    e passá-lo aos mesmos pontos.
  - Novo exemplo `galeria_estilos` — widget gallery com o combo "Style:" do Qt.
  - Novo `RenderInputs::install_underlay_stylesheet` (folha na posição 0,
    substituída no lugar pela chave ao trocar de estilo).
- **`<Toggle>` com animação.** O toggler do iced desenha o knob teleportando;
  o novo widget `AnimatedToggler` (`crate::animated_toggler`, usado por todo
  `<Toggle>`) desliza a bolinha e mistura as cores do trilho em 200ms
  (easeOutCubic), via `iced::animation::Animation` — mesmo catálogo de
  estilo/paleta do toggler original, então temas e estilos builtin valem sem
  mudança. Anima só enquanto corre (um `request_redraw` por quadro); parado,
  custo zero.
- **`<Checkbox tristate="true">`** — três estados na variável de contexto,
  ciclados a cada clique na ordem do `Qt::CheckState`: `"false"` → `"mixed"` →
  `"true"`. O estado `"mixed"` desenha um traço (−) no lugar do check. Sem o
  atributo, nada muda (binário, como antes).

### Corrigido
- **`<Select>` sem `padding` ficava com o texto colado na borda** (o motor
  passava `Padding::ZERO` ao `pick_list`). Os quatro estilos builtin agora
  declaram `Select { padding: 6 10 }`, alinhando a altura do combo à dos
  inputs; um `padding` inline ou de classe continua vencendo.

### Quebras
- `NodeType::Checkbox` ganhou o campo `tristate: bool`. Só afeta quem
  desestrutura/constrói a variante sem `..` — inclua `tristate` (ou `..`) no
  padrão; `false` reproduz o comportamento anterior.

---

## [0.51.0] — 2026-07-18

### Adicionado
- **Descompressão gzip transparente no `fetch`.** As requisições agora mandam
  `Accept-Encoding: gzip` por padrão (a menos que o chamador já tenha definido
  um `Accept-Encoding`), e uma resposta com `Content-Encoding: gzip` é
  descomprimida antes de chegar ao Lua — que recebe o mesmo `body` de texto de
  sempre. Um servidor que não comprima ignora o header; o ganho aparece em
  conexões remotas (JSON comprime bem), não em localhost. Só o `fetch`
  unário: o **SSE** (`sse`) continua sem compressão de propósito (stream de
  vida longa exigiria gzip com flush por evento, com taxa pior e atrito com
  proxies). Teste: `gunzip_round_trip`.

## [0.50.1] — 2026-07-18

### Performance
- **`<image>`/`<svg>` agora memoizam o `Handle` por caminho.** Como o
  `render_node` roda a cada redraw, a leitura via `AssetSource` da 0.50.0
  releria o arquivo do disco (dev/`DiskAssets`) ou recopiaria+re-hashearia os
  bytes embutidos (release) a cada quadro, por nó de imagem. Um cache por thread
  (identidade = caminho; assets binários são imutáveis no processo) constrói o
  handle uma vez e o reusa — inclusive entre motores/janelas. Sem mudança de
  API.

## [0.50.0] — 2026-07-18

### Adicionado
- **Camada de resolução de assets (`AssetSource`) — binários standalone.** Todo
  asset que o motor lê em runtime (templates `.gv`/`.kdl`, estilos `.gss`, JSON de
  tema/dados, scripts Luau e binários SVG/imagem) passa por um
  [`AssetSource`](crate::AssetSource) em vez de tocar o `std::fs` direto. O default
  [`DiskAssets`] lê do disco exatamente como antes (com hot-reload), então nada
  muda para quem não fizer nada.
  - Injete uma fonte **embutida** com `GlacierDaemon::assets(Arc<dyn AssetSource>)`
    (ou `GlacierUI::with_asset_source`, `LuauComponent::from_file_with`/
    `from_source_with`) para um binário **100% desacoplado dos arquivos**: um app
    de release pode empacotar todos os seus assets em tempo de compilação (ex.:
    `include_dir!`) atrás de um `AssetSource` e rodar sem a árvore de assets no
    disco. O padrão recomendado é injetar só em release
    (`#[cfg(not(debug_assertions))]`), deixando o dev com disco + hot-reload.
  - Numa fonte embutida, `AssetSource::modified` devolve `None`, o que **desliga o
    hot-reload naturalmente** (`check_reload` vira no-op — não há arquivo a vigiar).
  - Os `<svg>`/`<image>` agora carregam via `from_memory`/`from_bytes` (bytes da
    fonte de assets) em vez de `Handle::from_path`, para funcionarem embutidos.

### Quebras
- `render_node` ganhou um parâmetro final `assets: &dyn AssetSource`. Quem chama o
  motor pela API pública (`GlacierDaemon`/`GlacierApp`/`GlacierUI::render_current`)
  não é afetado; só quem chamava `render_node` diretamente precisa passar a fonte
  (use `&DiskAssets` para o comportamento anterior).

## [0.49.1] — 2026-07-18

### Corrigido
- **`remember_window_geometry` não persistia nada sem um gancho `on_close`.** O
  fechamento da principal só **consultava** a geometria (e, portanto, só disparava
  a gravação) quando havia um `on_close` registrado — a persistência nativa
  ligada por `remember_window_geometry` era ignorada, o `window-geometry.json`
  nunca era escrito e o app reabria sempre no tamanho default. Agora o fechamento
  consulta a geometria quando há `on_close` **ou** a persistência nativa está
  ligada. Regressão: `remember_geometry_consulta_geometria_ao_fechar_sem_on_close`.

## [0.49.0] — 2026-07-18

### Adicionado
- **I/O de arquivo local na camada Luau.** Antes, um `<script>` não tinha como
  ler nem gravar arquivo — a única persistência era o `storage` (JSON chaveado
  gerenciado pelo motor). Agora:
  - **Leitura** via `fetch("file://<caminho>")`: em vez de uma requisição HTTP,
    lê o arquivo local e devolve o **mesmo** formato de sempre
    (`{ ok, status, body, error }` — `200`/`ok` com o conteúdo no `body`,
    `404`/`error` quando não existe). Um script lê um arquivo com a mesma chamada
    com que faria um GET. (Ao contrário do browser, que bloqueia `file://` de
    propósito por ser código remoto; aqui o Luau é código do próprio app.)
  - **Escrita** via o global `write_file(path, conteúdo)` → `true` no sucesso ou
    `false, "<mensagem>"` na falha (cria o diretório pai se preciso; nunca derruba
    o script). Síncrono, como o `storage`.
- **Persistência automática da geometria da janela principal**, opt-in via
  `GlacierDaemon::remember_window_geometry(true)`. Com ela, o tamanho (e a
  posição, onde a plataforma a expõe) é gravado ao fechar e restaurado ao abrir,
  reabrindo o app onde parou — **sem flash** (a janela já nasce no tamanho certo)
  e sempre respeitando o `min_size`. O arquivo (`window-geometry.json`) mora sob o
  `storage_dir`; sem um `storage_dir` a opção é no-op. No Wayland só o tamanho
  volta (o protocolo não expõe a posição ao cliente). Substitui o padrão de um app
  fazer isso à mão via `on_close` + `window::Settings` montadas na inicialização.

## [0.48.0] — 2026-07-17

### Mudado
- **Bandeja: fechar a janela principal agora a recolhe SEM matar o motor.**
  Antes, fechar a última janela (com bandeja) encerrava a janela e **descartava o
  motor** dela — junto com o login e qualquer stream `sse`/`websocket` vivo. Um
  app de bandeja que precisa continuar recebendo eventos (ex.: notificar quando um
  deploy termina) ficava sem conexão nenhuma enquanto recolhido.

  Agora, com bandeja configurada, fechar a principal **destaca** o motor: a janela
  do SO é destruída (no Wayland esconder/minimizar-restaurar é impossível pelo
  toolkit — destruir é a única forma de a janela sumir de verdade), mas o **motor
  segue vivo e headless** — SSE conectado, login intacto, notificações do SO
  continuam disparando. O `open_main()` (item "abrir" da bandeja) **religa esse
  mesmo motor** numa janela nova, preservando a sessão; o `main_id` migra para a
  janela nova (o recipe do `sse`/`websocket` inclui o id da janela, então há um
  breve reconnect do stream no instante da reabertura — irrelevante).

  Sem bandeja, nada muda: fechar a última janela encerra o app como sempre.

### Compatibilidade
- Sem quebras de API. É uma mudança de **comportamento** restrita a apps que usam
  `.tray(...)`: a principal passa a recolher (motor vivo) em vez de destruir. Apps
  sem bandeja não são afetados.

---

## [0.47.0] — 2026-07-17

### Adicionado
- **Ícone de bandeja (system tray) + app que sobrevive à última janela**, atrás
  da feature **`tray`** (opcional; sem ela nada de GTK/tray-icon é arrastado). No
  builder do `GlacierDaemon`:
  - `.tray(TrayConfig { icon, tooltip, items })` — habilita a bandeja. Com ela
    configurada, **fechar a última janela não encerra mais o app**: ele recolhe
    para a bandeja. Sem bandeja, o comportamento é o de sempre (encerra na última
    janela).
  - `.on_tray(|id, &mut TrayActions| { … })` — gancho de clique nos itens do
    menu. `TrayActions` oferece `open_main()` (reabre/foca a principal), `quit()`
    (encerra), `set_label(id, text)` e `set_checked(id, bool)`.
  - `TrayItem::button/check/separator` para montar o menu.
  - Funções globais `notifications_enabled()` / `set_notifications_enabled(bool)`:
    interruptor de processo que o `notify()` consulta antes de emitir — o gancho
    da bandeja liga/desliga as notificações do SO sem passar pela camada Luau.

  A bandeja roda numa **thread dedicada** (o `iced`/`winit` é dono do loop
  principal): Linux via libappindicator+GTK, Windows via message-loop Win32.
  **macOS não é suportado** (exige a thread principal) — lá `.tray(...)` é
  ignorada e o app volta a encerrar na última janela. No Linux não há evento de
  clique no ícone (o clique abre o menu); no Windows o clique esquerdo reabre a
  principal. Ver `src/tray.rs` e `examples/bandeja`.

### Compatibilidade
- Sem quebras: a feature `tray` é opt-in e toda a API nova é aditiva. Quem não a
  habilita compila exatamente como antes (nenhuma dep nova).

---

## [0.46.0] — 2026-07-15

### Mudado
- **`confirm()` (Luau) agora é SÍNCRONO e retorna um booleano**, no espírito do
  `fetch`: suspende a corrotina, exibe o diálogo e só retoma quando o usuário
  escolhe um botão — devolvendo `true` (confirmou) ou `false`
  (cancelou/dispensou). Deixa o fluxo linear, sem callback separado:
  ```lua
  if confirm({ title = "Remover?", message = "…", confirm_label = "Remover",
               destructive = true }) then
      -- fazer a ação aqui mesmo
  end
  ```

### Quebras
- **`confirm{ confirm_action = "…" }` deixou de existir.** Antes, `confirm` não
  suspendia e o botão de confirmação despachava a função nomeada em
  `confirm_action` como um clique à parte. Agora não há `confirm_action`: trate
  o retorno booleano. Migração:
  ```lua
  -- antes
  confirm({ title = "T", message = "M", confirm_action = "do_x" })
  function do_x() ... end
  -- depois
  if confirm({ title = "T", message = "M" }) then ... end
  ```
  Diálogos abertos pela API Rust (`Context::show_dialog` com botões que roteiam
  ações) não mudam — só o `confirm()` da camada Luau passou a suspender.

---

## [0.45.0] — 2026-07-15

### Adicionado
- **`GlacierDaemon::storage_dir(dir)`**: define o diretório onde o global
  `storage` (persistência local em JSON, análoga a `localStorage`) grava seus
  arquivos, aplicado a todas as janelas do app. Sem isto, `storage` mantém o
  comportamento legado — grava em `.glacier-storage/` **relativo ao diretório do
  script**, o que falha silenciosamente quando os assets moram num caminho
  read-only (um app empacotado rodando de `/usr/share`). Passe um diretório
  gravável pelo usuário (ex.: o data dir do XDG) e o `storage` passa a gravar
  em `<dir>/.glacier-storage/<componente>.json`. Também exposto o helper de
  baixo nível `luau::set_storage_root(path)` que o builder usa por baixo.

---

## [0.44.0] — 2026-07-15

### Mudado
- **`notify()` no Linux passa a emitir via `notify-send`** (subprocesso), com
  fallback automático para o `notify-rust` in-process se o `notify-send` não
  estiver instalado. Em outros SOs (Windows/macOS) nada muda — segue in-process.
  Motivo: alguns ambientes de desktop (observado num GNOME 46) **suprimem
  silenciosamente** notificações fdo enviadas *in-process* por um app que tem
  janela — o compositor associa a notificação ao app pelo PID→janela (`app_id`)
  e a descarta mesmo com o app habilitado nas configurações (`.show()` retorna
  `Ok`, nada aparece). Um subprocesso **sem janela** não é associado a nenhum app
  e é exibido. `app_name`/`icon`/título/corpo são repassados aos flags do
  `notify-send`. Ver `emit_os_notification` em `lib.rs`.

---

## [0.43.0] — 2026-07-15

### Adicionado
- **`notify()` ganhou `app_name` e `icon`** (ambos opcionais, na tabela Luau e em
  `NotificationSpec`). `app_name` sobrescreve o padrão do `notify-rust` (que usa o
  nome do executável); `icon` é um nome de ícone do tema ou caminho. Motivação
  real: alguns ambientes de desktop **filtram/descartam** notificações pela
  identidade do app — um GNOME em que o `app_name` casando com um `.desktop`
  instalado fazia a notificação ser descartada silenciosamente (o nome do binário
  virava o `app_name` por padrão). Poder setar um nome de exibição que não casa
  com um `.desktop` contorna isso. `NotificationSpec` agora deriva `Default`.

---

## [0.42.0] — 2026-07-15

### Adicionado
- **`notify(...)` (camada Luau) / `Context::notify` + `NotificationSpec` (Rust)**
  — notificações **nativas do sistema operacional**, entregues à central de
  notificações do SO (freedesktop/D-Bus no Linux/BSD, WinRT no Windows,
  `NSUserNotification` no macOS) via `notify-rust`. Diferente de `toast`, que é
  efêmero e desenhado dentro da própria janela, a notificação sobrevive ao app
  estar minimizado ou em outro workspace — para eventos que o usuário quer saber
  sem olhar para o app (ex.: um deploy terminou). Na Luau: `notify({ title, body })`
  ou `notify("mensagem")` (string vira o corpo). O motor a entrega fora da thread
  de UI (o backend é síncrono), é acumulativa como o toast e não realimenta nada
  ao componente. Novo exemplo: `cargo run --example notificacoes`.

---

## [0.41.0] — 2026-07-14

Rodada de robustez: o que faltava para a lib ser defensável fora do app que a
criou. Ver `RELATORIO_0.38_A_0.40.md` para o processo (inclusive os erros).

### Adicionado
- **`render_inputs::RenderInputs`** — as entradas de render (folhas de estilo,
  templates parseados, viewport) atrás de um portão que conta as mudanças numa
  `epoch`. O cache de avaliação guarda a época em que foi construído e se
  descarta sozinho quando ela avança.
- **CI** (GitHub Actions): build, testes, `clippy -D warnings`, `fmt --check` e
  `cargo doc -D warnings`.
- Este `CHANGELOG.md`.

### Corrigido
- **Invalidação do cache deixou de depender de memória humana.** A 0.40 usava
  oito chamadas manuais de `invalidate_eval_cache()` espalhadas pelos call-sites
  — e uma delas estava furada: o hot-reload de `.gss` escrevia direto em
  `stylesheets[idx]` e só não servia estilo velho porque um `invalidate` genérico
  vinha depois, por acaso. Agora os campos são privados noutro módulo e a época é
  incrementada pelos próprios métodos de mutação.
- **`cargo doc`**: 5 links quebrados na documentação, incluindo um
  `EngineMessage::LuaStream` que não existe (é `LuauStream`).
- **Clippy: 62 → 0**, com `-D warnings`.
- Um resize que **não** cruza breakpoint de `@media` deixou de poder invalidar o
  cache (arrastar a borda da janela custaria uma reconstrução por pixel).

### Quebras
- **`LuauComponent::from_file`/`from_source`** passam a devolver
  `Result<Self, GlacierError>` em vez de `Result<Self, String>`.
  *Migração:* o `Display` do erro traz a mesma mensagem de antes; se você fazia
  `.map_err(|s| ...)` com a `String`, use `.to_string()`.
- Todo o código foi passado por **rustfmt** (commit isolado, sem mudança de
  comportamento) — relevante só para quem mantém um fork.

---

## [0.40.1] — 2026-07-14

### Corrigido
- **Dirty-tracking não funcionava em nenhuma tela com lista.** As variáveis de um
  item de `for-each` (`{l.nome}`) só existem na camada daquele item, mas subiam
  até o conjunto de dependências do *template*. Lá em cima o motor perguntava "o
  contexto ainda tem `l.nome` = a?" e ouvia **não** para sempre, porque `l.nome`
  nunca esteve no contexto — então a tela ficava eternamente suja e o cache
  existia sem nunca acertar. Cada leitura agora registra a profundidade da camada
  que a resolveu, e ao fechar um quadro só sobem as leituras resolvidas fora dele.

## [0.40.0] — 2026-07-14

### Adicionado
- **Dirty-tracking**: o motor rastreia as chaves de contexto que cada subárvore
  lê e **não reconstrói o que não mudou**. Memoiza nas duas fronteiras que pagam:
  o uso de um componente (props bem definidas) e cada item de `for-each`.
  `reevaluate_all` nem entra na árvore se nada que a tela lê mudou.
- `eval::EvalCache`, `eval::evaluate_template`, `eval::Deps`.

Medido na árvore real de um app (600 nós):

| cenário | antes | depois |
|---|---|---|
| muda uma chave que ninguém lê | 6,3 ms | 3,5 µs |
| muda uma chave lida, lista de 45 linhas intacta | 6,3 ms | 1,6 ms |

### Quebras
- **`UiNode` ganhou o campo `node_id`** (identidade estável, é a chave do cache).
  *Migração:* quem constrói `UiNode` à mão precisa preenchê-lo.

### Notas
- Listas **reordenáveis** ficam fora do cache de propósito: o corpo do item
  carrega `drag_order` *injetado* (não lido do contexto), então o rastreamento
  não perceberia uma mudança de ordem. São listas pequenas.

## [0.39.0] — 2026-07-14

### Melhorado
- **`EvalCtx`: contexto em camadas.** Cada item de `for-each` fazia
  `context.clone()` — uma cópia do contexto inteiro (com strings grandes dentro,
  como um log vindo de SSE) por linha renderizada, a cada reavaliação. Agora as
  variáveis do item e as props de componente entram numa cadeia de camadas
  encadeada na pilha, sem copiar a base.

  *Nota honesta:* isto sozinho rendeu pouco (6,5 ms → 6,0 ms). O gargalo era
  outro — ver 0.40.0.

## [0.38.1] — 2026-07-14

### Corrigido
- **Pânico ao parsear qualquer template com caractere multi-byte logo após um
  `<`.** A varredura por `<style>` fatiava o `&str` por byte (`&tail[..5]`); uma
  régua `──` num comentário XML caía no meio de um caractere. Comparação passou a
  ser feita em bytes.

## [0.38.0] — 2026-07-14

### Adicionado
- **Erro tipado (`error::GlacierError`)** com **`Diagnostic`** posicional:
  arquivo, linha, coluna, o trecho ofensor com um `^` embaixo e uma dica
  acionável. Sem dependência nova (`Display`/`Error` à mão).
- **`GlacierDaemon`** ganhou o que faltava para um app real não precisar
  reimplementar o runtime: `.font()`, `.default_font()`, `.main_window(Settings)`,
  `.child_window()`, `.on_message()` (persistência), `.on_close(WindowGeometry)`,
  `.reload_period()`, `.toast_period()`.
- **GSS: lista de seletores por vírgula** (`.a, .b { }`).
- `GlacierUI::keep_evaluated`, `evaluated`, `context`, `current_screen`,
  `history`, `dialog`, `custom_theme`, `stylesheets`, `parsed`, `is_registered`.

### Corrigido
- **Corpo de `<style>` era lido como XML.** Uma tag citada num comentário do CSS
  (`/* o card vira <Text> */`) virava um elemento de verdade, e o erro apontava o
  `</style>` reclamando de uma tag que o autor nunca abriu. Agora o corpo é
  blindado com CDATA e nunca passa pelo parser de XML.
- **`strip_script` comia as linhas do bloco**, deslocando para cima *todo* erro
  abaixo dele. Agora preserva a contagem de linhas.
- **`.a, .b { }` no GSS virava UMA classe de nome literal `"a, .b"`** — sem erro,
  sem aviso, sem estilo, e nenhum nó jamais a casava.
- Comentário de bloco multi-linha no `.gss` deixou de deslocar as linhas
  seguintes.
- Propriedade GSS desconhecida agora avisa com `arquivo:linha` e sugere a certa
  (`colr` → *"você quis dizer 'color'?"*).
- **`window:drag` era um no-op silencioso no Wayland.** O motor resolvia as ações
  `window:*` via `window::latest()`, cujo round-trip perde o pointer-grab serial.
  Passaram a ser tratadas no runner, contra o `Id` da janela em roteamento.

### Melhorado
- **Avaliação escopada.** `reevaluate_all` avaliava **todo template registrado**,
  cada um como raiz — e como avaliar inlina recursivamente os componentes, um app
  com 15 componentes reconstruía a árvore inteira 16 vezes por tecla digitada, 15
  delas para árvores que ninguém renderiza. Agora só a tela ativa (e os
  `keep_evaluated`) é construída.

### Quebras
- **Os campos de `GlacierUI` são privados.** *Migração:* use os getters
  (`context()`, `evaluated(name)`, `current_screen()`, …).
- **`render(name)`** de um template fora de uso devolve `GlacierError::NotEvaluated`
  em vez de uma árvore obsoleta. *Migração:* `set_initial_screen(name)` ou
  `keep_evaluated(name)`.
- **`NodeType::Style` ganhou o campo `line`** (posiciona erros de `.gss` inline).
- Toda a API pública passou de `Result<_, String>` para `Result<_, GlacierError>`.
  *Migração:* o `Display` é compatível; `format!("{e}")` segue funcionando.
