# glacier-ui 0.171 — contexto tipado, cor do CSS, formas antigas como erro

**Status: concluído (2026-12-03).** Fecha as Frentes 1, 8 e 10 do `TODO.md` e leva o
rustploy-gui junto (Frente 9). O registro detalhado está nas rodadas (4) e (5) do
`TODO.md`; este arquivo é o resumo com o porquê.

## O problema

A 0.170 deu a cada conceito uma escrita nova, mas deixou três pontas abertas:

1. **O tipo do contexto morava ao lado do valor.** O `ContextMap` era um mapa de texto,
   e o tipo de cada chave (bool, número, lista) ficava num segundo mapa (`ctx_types`)
   que precisava andar junto. Toda cópia do contexto clonava os dois, e uma escrita de
   texto deixava a "etiqueta" de tipo velha para trás.
2. **A cor de um botão não era a do CSS.** No `.gss`, `color` num `button` era o fundo,
   e o rótulo era `text_color`. Quem vem do CSS errava a cor de todo botão; o sentido
   do CSS era opt-in (`app(gss_color = css)`).
3. **A forma antiga só avisava.** `on_click = salvar`, `:value = nome`, `{x|padrão}` &
   cia. continuavam valendo, e o aviso se perdia no `stderr`.

## O que entrou

- **`ContextMap` é um tipo próprio**: cada entrada guarda texto **e** tipo. A API de
  mapa (`get`, `insert`, `iter`, `entry`…) continua falando texto; `insert` de texto
  apaga o tipo; `insert_value`/`insert_tagged`/`value`/`tag` são o acesso tipado.
- **Cor do CSS é o padrão.** `background` é o fundo, `color` o conteúdo, em todo
  widget. `glacier fmt --migrate-color` converte (agora também o `color` inline dos
  quatro widgets e o `gss_color` do `app`).
- **Forma antiga é erro de parse** num arquivo `.gv`, com a linha e a dica do
  `fmt --migrate`.

## Como o motor avalia

- O `eval` lê o tipo de uma chave direto da entrada do `ContextMap` (`tag`), só quando
  o texto ainda é o mesmo que foi gravado com tipo.
- Um nó de dentro de um builtin é sempre pintado com a semântica do CSS (os builtins
  foram reescritos nela), mesmo num app `legacy`.
- `gv::desugar_em` (o caminho de todo arquivo `.gv`) recusa a primeira forma antiga;
  `desugar`/`desugar_inline` (templates em Rust) não.

## Compatibilidade

Esta é uma versão com **Quebras** (bump de *minor*), listadas no `CHANGELOG.md` com o
jeito de migrar. Para não deixar app parado:

- **Válvula das formas antigas:** `GLACIER_FORMAS_ANTIGAS=aviso` (ou
  `gv::set_formas_antigas_erro(false)`) carrega como na 0.170, enquanto o
  `glacier fmt --migrate` não passou.
- **Cor:** `app(gss_color = legacy)` volta ao sentido antigo, com aviso.
- **Continuam aceitos, só avisados:** `@x == "true"` (é comparação válida de texto) e o
  embutido do motor com alvo entre aspas (`"audio:play:x"`).
- **Template embutido em Rust** (`Template::Inline`) não passa pela regra nova.
- **Componente Rust** recebe a forma de chamada no protocolo antigo: `alternar(@id)`
  chega ao `update` como `alternar:3` (`Component::entende_chamada`, padrão `false`).
- **`nome()` sem argumento** chega ao handler como `nome`, como o roteamento já fazia.

Decisão tomada no lugar do dono: a forma antiga vira erro **por padrão** (é a `feat!`
que a Frente 10 previa), com a válvula por variável de ambiente em vez de um atributo
do `app` — um atributo no `app.gv` não alcançaria o erro, que acontece antes, ao ler
cada arquivo.

## O que fica para depois

- Componentes do rustploy-gui em `props`/`state`: reescopado (ver a Frente 9 no
  `TODO.md`) — o estado de interface com prefixo é escrito por handlers globais.
- `gss_color = legacy` sai numa versão seguinte.
