# Identidade por `key`, `match` e `computed`

**Status:** concluído (glacier-ui 0.174.0).

## 1. `each … (key = …)`: o item é a identidade

### O que já existia

`each @lista as v (key = id)` já fazia duas coisas além do arrasto: a coluna em volta vira um
`keyed_column` do iced (o foco e o texto dos widgets acompanham o item) e um componente com
`state` usa a chave do item como identidade.

### Onde falhava

Reproduzido na 0.173.0, num app de teste com o `state` de um `Chip`:

1. **`each` com `key` dentro de outro.** O item `1` do grupo `A` e o item `1` do grupo `B`
   tinham o **mesmo** id de instância: abrir um abria o outro.
2. **`each` sem `key` dentro de um componente que está num `each` com `key`.** Todos os itens
   de dentro dividiam **um** estado só.

A causa é uma só: o id da instância era montado a partir da última chave vista (`__item_key`),
que ignora o caminho até ela.

Lidos no código:

3. A **chave numérica** (`id = 7`) valia para a identidade, mas sumia da ordem do arrasto
   (`full_order` só aceitava texto), e a lista reordenada perdia a ordem.
4. O **cache da avaliação** endereçava o item pela posição: inserir no topo reavaliava a lista
   inteira, e o `:hover`/`:active` em ancestral ficava com a posição.
5. Numa **coluna virtualizada** a chave não gerava `keyed_column`.

### O desenho

O avaliador passa a carregar, além do caminho de cache, uma **identidade** (`EvalCtx::ident`)
que só acumula o que define "qual instância é esta": cada item de `each` (a chave, ou a posição
quando não há chave) e cada uso de componente. O id do `state` é `ident + nó do uso`. Aninhamento
funciona por construção, e o `__item_key` deixa de existir.

- Chave repetida na mesma lista: aviso no terminal (uma vez) e as repetições são distinguidas
  pela ocorrência.
- Caminho de cache do item: a chave quando há; a posição quando não há. Com `:nth-child` no
  `.gss`, a posição e o tamanho continuam na chave do cache (o estilo depende deles).
- **Fora desta entrega:** `row` não tem equivalente ao `keyed_column` no iced 0.14. Numa lista
  horizontal o `state` acompanha o item, mas o foco de um campo continua na posição.

## 2. `match`

```gv
match @service.status {
  "live" { badge("no ar") }
  "building", "deploying" { spinner }
  else { text("parado") }
}
```

- Os padrões são **literais** (texto entre aspas, número, `true`/`false`), separados por vírgula.
- `else` é opcional e, quando existe, é o último.
- Não há queda de um ramo para o outro.
- O sujeito começa por `@`.
- Erro de parse: padrão repetido, padrão que não é literal, `else` fora do fim, `match` sem ramo.

É açúcar do parser: vira a cadeia `if`/`else if`/`else` (`==` para um padrão, `in [..]` para
vários). O avaliador não muda, e o `glacier fmt` só reindenta.

## 3. `computed`: estado derivado

```gv
component {
  computed {
    total = len(@services)
    vazio = @total == 0
    titulo = "@total serviços"
  }
  column {
    text(@titulo)
    text("Nada aqui", if = @vazio)
  }
}
```

- Cada entrada é `nome = expressão` (a mesma linguagem do `if`), uma por linha ou separadas por
  vírgula. Uma entrada pode ler as anteriores.
- O valor é **tipado** (número, booleano, texto, lista) e recalculado quando o que ele lê muda.
- **Escopo:** vale no bloco onde está escrito, para os irmãos e os descendentes. No nível do
  `component`/`screen`, vale também para os atributos da raiz.
- É **só da view**: o script não lê `ctx.total`, e nada é gravado no contexto.
- Não se escreve num computed. `::value = @total` (e todo atributo que o widget lê **pelo nome**
  da chave) é erro de parse, porque o widget leria o contexto global e ficaria vazio em silêncio.
- Nome repetido no mesmo bloco é erro.
- O `glacier check` avisa quando um computed esconde uma chave global, como faz com prop e estado.

### Como avalia

Uma camada sobre o contexto, como a das props: as leituras da expressão são dependências do
quadro em volta (o cache continua correto) e as leituras do nome computado ficam locais.

**Fora desta entrega:** expor o computed ao Luau; funções de lista (`filter`, `map`, soma); e
memorização própria (o cache de subárvore já evita o recálculo de quem não mudou).

## Compatibilidade

- `match` e `computed` só são palavras da linguagem na forma de bloco (`match … {`,
  `computed {`); um atributo ou componente com outro uso do nome não é afetado.
- O id de instância do `state` muda de valor, mas ele só existe em memória: nenhum app grava ou
  lê esse id.
- Onde o comportamento muda, muda porque estava errado (estado dividido entre itens).
- Nenhuma forma antiga é removida.

## Verificação

Testes em `tests/linguagem_chave_match_computed.rs` (rodam na CI), mais o exemplo
`examples/derivados`. Antes e depois nos dois casos de estado compartilhado.
