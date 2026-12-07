# Presets e exemplos em MVVM

**Status: implementado (0.181.0, 2026-12-07).**

## Pedido

Os projetos gerados pelo `glacier new` e os exemplos executáveis passam a mostrar o MVVM:
Model em `.luau` sem tela, ViewModel no `viewmodel { }` do componente (ou em `.vm.luau`),
View no `.gv`, e a tela só importando o componente.

## O que apareceu no caminho

Os testes passavam e a janela abria vazia ou sem responder, porque o arnês de teste cria a
própria VM. Só capturas e cliques num Xvfb mostraram: tela sem `script` sem VM (também a escrita
no `app.gv`), tela inicial sem montagem e padrão do `state` ausente nos widgets. Os três foram
corrigidos no motor, com teste.

## Escolhas conservadoras

- `rust`, `wasm32` e `catalogo`: sem lógica Luau de tela para mover.
- `linguagem_frentes`: demonstra mecanismos que o MVVM substituiria; os testes os afirmam.
- Exemplos desativados no `Cargo.toml`: não são executáveis, ficaram como estão.
- `janelas`: o painel segue com script de tela, porque `on_broadcast` só chega à tela.
