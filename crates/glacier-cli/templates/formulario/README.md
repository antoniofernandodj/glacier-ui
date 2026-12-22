# {{titulo}}

Um **formulário validado** com [glacier-ui](https://crates.io/crates/glacier-ui), em MVVM: as
regras moram no ViewModel, uma por campo, e o comando de salvar só roda quando todas passam.

```
cargo run
```

## O mapa

```
src/main.rs                          a casca
views/
├── app.gv                           a janela: só importa o componente
├── components/cadastro.gv           a View: os campos e as mensagens (@errors.campo)
├── components/cadastro.vm.luau      o ViewModel: state, validate, salvar e limpar
└── styles/{theme.json, app.gss}
```

## Como funciona

```lua
validate = {
    nome = function(vm)
        if #vm.nome < 3 then
            return "informe ao menos 3 letras"
        end
        return nil
    end,
},
commands = {
    salvar = { validate = true, run = function(vm) … end },
}
```

- `@errors.campo` só aparece **depois** de uma tentativa de salvar, e some quando o campo fica certo.
- `vm:reset()` volta os campos ao padrão e esquece a tentativa.
- Para enviar a uma API, ponha o `fetch(...)` num Model (`scripts/models/`) e chame-o no `run`.

O motor também tem o `form(…)` com `rules="required|minlen:3"` — útil quando o formulário não
tem ViewModel. A referência é `glacier docs viewmodel`.
