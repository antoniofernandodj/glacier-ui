# Plano: a verdade vem do tipo

**Estado:** concluído (glacier-ui 0.172.0, 2026-12-05).

## O problema

Com `app(truthy = typed)`, o motor ainda **interpretava** o texto: `""`, `"false"`,
`"null"`, `"[]"`, `"{}"` e qualquer texto igual ao número zero eram falsos. Quem
digitava `0` ou `false` num campo via a tela agir como se o campo estivesse vazio.
Com o `ctx` tipado de ponta a ponta, a interpretação não tem mais motivo: o tipo
já diz o que é cada valor.

## A regra

| Valor | Falso quando |
|---|---|
| bool | `false` |
| número | `0` |
| nulo / chave ausente | sempre |
| lista / objeto | vazio |
| texto | só `""` |

O `is empty` segue a mesma tabela: entre os textos, só `""` é vazio.

## Decisões

- **Sem opção.** `truthy` saiu da API (decisão do dono, 2026-12-03). Não há modo de
  compatibilidade: a lib ainda não tem usuário além do dono.
- **`==` continua coagindo texto e número** (`"0" == 0`, `"1.0" == 1`). É comparação,
  não verdade; o rustploy depende disso nos contadores que nascem texto.
- **Literal escrito no markup** (`ativo = false`, `{x|0}`, `default = false`) é bool ou
  número: o XML interno não distingue `ativo = false` de `ativo = "false"`. Num
  `prop(type = string)` o texto é mantido.
- **Evento de widget.** `checkbox`/`toggle` entregam bool e `slider`/`rating`/… número,
  inclusive ao argumento e ao global `value` do Luau. Sem isso, o repasse
  `ctx.x = value` gravaria o texto `"false"`, que é verdadeiro. No Rust o `value`
  continua `Option<&str>`, e `Context::set` herda o tipo quando grava o próprio valor
  do evento.

## Como o motor guarda o tipo

Cada entrada do `ContextMap` é texto mais um tipo opcional. O trabalho foi achar todo
caminho que entregava o texto sem o tipo: camadas de `each` e campo aninhado, caminho
(`@a.b`), props, `spread`, `default`, `state`, slots, `__dragging`, `open_window{ data }`,
o estado de janela maximizada, a bandeja, acessibilidade, wizard, menu e a gravação de
widgets. O cache de avaliação passou a marcar a dependência quando o mesmo texto pode
ter verdade diferente conforme o tipo, para uma troca só de tipo reavaliar a tela.

## Ferramentas

- `glacier check` aponta o teste nu (`if = @x`, `hidden`, `disabled`, `class:…`,
  `checked`, `open`) numa chave em que um script grava o texto `"false"`/`"0"`.
- `glacier fmt --migrate` apaga o `truthy = …` do `app`. Ele não reescreve as gravações
  no Luau: trocar a palavra pelo bool exige saber quem mais lê a chave.

## Compatibilidade

É uma **quebra** (minor). O que um app existente precisa fazer está nas **Quebras** do
CHANGELOG: apagar `truthy`, gravar flags como bool (no Luau e no Rust), comparar o
`value` de widget com o tipo. O risco é silencioso — um `"false"` que sobrar acende a
tela sem erro —, por isso o `check` foi escrito para achar exatamente isso. O que ele
não vê: flag gravada por variável, vinda de JSON de rede ou do Rust.

MicroPython (feature `micropython`) não ganhou o `value` tipado: lá o script só tem o
estado, e a gravação por ele continua com o tipo que o valor Python tiver.
