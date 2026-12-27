# `flow` virtualizado: a grade longa só monta o que aparece

**Status:** concluído na 0.196.0.

## O problema

Um app com uma grade de capas de filme travava ao rolar com muitos títulos. A grade era o caso
natural do `flow`: cartões de tamanho fixo que quebram linha conforme a largura. O `virtualize`
existia só para `column` e `row`, e com 400 cartões a tela tinha mais de nove mil nós, todos
montados e medidos a cada layout.

Havia uma saída sem mexer no motor: o script calcula as colunas pela largura da janela, reparte a
lista em linhas e as entrega a uma `column(virtualize = …)`. Ela é ruim por três motivos. O script
passa a saber de layout. O tamanho da janela não é o do painel, então uma barra lateral erra a
conta. E não há aviso de redimensionamento no script, o que obriga a um temporizador.

## A escrita

```gv
scrollable {
  flow(spacing = 25, row_spacing = 19, virtualize = 237, item_width = 134) {
    each @filmes as f (key = id) { Capa(item = @f) }
  }
}
```

`virtualize` é a altura do item, como na `column`. `item_width` é a largura. As duas são
declaradas porque medir é justamente o trabalho a evitar, e aceitam valor do contexto.

## Como funciona

Quantos itens cabem numa linha depende da largura do `flow`, que só existe no layout. A `column`
decide o que montar antes dele, e por isso o caminho dela não serve. O `src/fluxo.rs` monta os
itens dentro do layout, como o `responsive` do iced:

1. no layout, a largura dá as colunas, e com as medidas declaradas saem a altura total e a
   posição de cada item, sem montar nenhum;
2. são montadas as linhas visíveis e mais duas de cada lado;
3. cada evento traz a área visível nas coordenadas do conteúdo. Se ela alcança uma linha não
   montada, o widget chama `invalidate_layout`, e o iced refaz o layout antes de desenhar.

Rolar não manda mensagem nem refaz a `view`. O estado de cada item (foco, texto, hover) é guardado
pela chave do `each`, e não pela posição.

## A imagem de tamanho fixo

O `image` do iced abre o arquivo no layout para saber o tamanho natural. Com `width` e `height`
numéricos o resultado não depende disso. No renderizador de software, que descarta as imagens não
desenhadas no último quadro, cada layout decodificava de novo as que estavam fora da tela.

Pular a leitura no layout resolvia o software. Ao medir com a GPU apareceu o outro lado: o iced
decodifica em **uma** thread, em fila. Depois de uma rolagem rápida por 400 capas, a tela ficava com
os retângulos vazios enquanto a fila atendia as que já tinham passado. Por isso o `src/imagem.rs`
decodifica por conta própria, dando a vez a quem está à vista, e entrega ao iced a imagem pronta.

## Medidas

Rolagem contínua numa Intel HD 2500, em release, janela de 1280×800 a 60 Hz.

A grade de um app de filmes, com 400 capas JPEG:

| | quadros/s | CPU da thread da tela |
|---|---|---|
| CPU desenhando, `flow` comum, 0.194 | 2 a 3 | 100% |
| CPU desenhando, `flow` virtualizado, 0.196 | 6 | 98% |
| GPU, `flow` comum | 25 a 57 | 32 a 58% |
| GPU, `flow` virtualizado, 0.196 | 59 a 60 | 21% |

Na primeira linha a GPU não era usada, sem aviso: ver "o app está sem GPU" no
`docs/TROUBLESHOOTING.md`. O maior ganho veio daí. O exemplo `grade_virtual`, na GPU, custa o mesmo
com 1000 e com 5000 cartões: 60 quadros/s e 12% da thread da tela.

## Compatibilidade

- Um `flow` sem `virtualize` passa pelo mesmo código de antes.
- `virtualize` num `flow` era ignorado. Continua assim sem `item_width`, e o `glacier check` passa
  a avisar.
- O tamanho final de uma `image` não muda. Uma de tamanho fixo acima de 64×64 pode aparecer alguns
  quadros depois do resto da tela, como já acontecia na GPU.
- Um `AssetSource` escrito pelo app continua valendo sem mudança: `disk_path` tem padrão.
- Em Rust, `NodeType::Flow` ganhou um campo, e `render_node` pede `assets` com a vida da árvore.

## Fica para depois

- Itens de alturas diferentes na mesma grade.
- `virtualize` com colunas flexíveis (o item que estica para encher a linha).
- A dica `lista-sem-virtualize` para um `each` dentro de um `flow`: um campo de tags é um `flow`
  curto, e a dica erraria mais do que acertaria.
