# `style { … }` e `component()` com a tela principal em arquivo

**Status:** concluído na 0.173.0 (2026-12-05).

## Os problemas

1. O CSS de um `.gv` ia numa string, `style """ … """`. Tudo no `.gv` abre bloco com
   `{ }`; a string sugeria texto qualquer, não código.
2. No rustploy, a tela principal saiu do `app.gv` para um `main_window.screen.gv`.
   O app funcionava, mas 162 testes Luau quebraram: `component("views/app.gv")`
   procura o script no próprio arquivo, e ele tinha ido embora com a tela.

## O desenho

### `style { … }`

```gv
style {
  .cartao { padding: 4; }
}
```

O parser lê o corpo cru e conta chaves, pulando `/* */`, `//` e strings, como o
próprio GSS. O XML interno é o mesmo de antes, então nada muda do parser de XML
para dentro, e as linhas dos erros de GSS continuam certas.

Sem as aspas triplas, um `}` esquecido faria o bloco engolir o markup. Para o erro
apontar o lugar certo, o parser guarda a primeira regra fechada por um `}` menos
recuado que ela; se o bloco nunca fecha, ou fecha num `}` menos recuado que o
próprio `style`, o erro é na linha dessa regra.

O `script` fica como está: a gramática do Luau (chaves em strings longas,
interpolação) torna achar o fim por chaves frágil.

### `component()`

Num `app(...)` sem `script` do app e com a tela inicial por `src`, o script sai do
arquivo da tela; as ligações dele entram no `:missing()`. Um app com `script`
próprio ou com a tela escrita no manifesto se comporta como antes.

## Compatibilidade

- **Quebra:** `style """ … """` vira erro de parse num arquivo `.gv`. Só o dono usa a
  lib, e ele pediu a troca; `fmt --migrate` converte e
  `GLACIER_FORMAS_ANTIGAS=aviso` segura enquanto isso. `Template::Inline` (texto em
  Rust) não passa pela checagem de formas antigas.
- `component()` só muda onde antes não achava script nenhum.

## Fora desta entrega

- Exemplo novo: não há um; os exemplos existentes que usam `style` foram
  convertidos e são a demonstração.
- MicroPython e web: nada muda (é só sintaxe do `.gv`).
