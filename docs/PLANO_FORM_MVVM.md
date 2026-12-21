# Plano: o `form` num app MVVM

**Estado:** plano, **nada implementado** (2026-12-21, sobre o glacier-ui 0.187.3).

## O problema

O `form` do motor nasceu antes do ViewModel e traz **dois** serviços colados:

1. **Estado e validação por campo**: `FormBuilder`/`FormControl` em Rust, `rules="…"`,
   `form_control = campo`, `on_validation_error`.
2. **Interação**: Enter em qualquer campo envia, Tab percorre os campos, `button(type = submit)`
   é o envio, `button(type = reset)` limpa os erros.

Num `component` com `viewmodel`, o item 1 já tem dono: `state` guarda o campo, `validate` valida
por campo, `@errors.campo` mostra, `can` desabilita, `vm:reset()` limpa. Quem escreve um
formulário MVVM hoje escolhe entre duas más saídas:

- **Sem `form`**: só clique envia. Enter não faz nada e a ordem do Tab fica por conta do motor.
- **Com `form` e `form_control`**: ganha Enter e Tab, mas o `form_control` pede um `FormControl`
  declarado do lado Rust, e as `rules=` passam a ser um **segundo sistema de validação** ao lado
  do `validate` do ViewModel. O mesmo campo acaba com a regra escrita em dois lugares.

O que se quer: **o `form` como casca de interação, o ViewModel como dono do estado e da
validação**, sem declarar nada em Rust e sem regra duplicada.

## A forma final (alvo)

```gv
component {
  viewmodel(src = "novo_servico.vm.luau")

  form(name = novo, on_validate = validar(@novo), on_submit = criar(@novo), class = formulario) {
    textinput(::value = @nome, form_control = nome, placeholder = "Nome")
    text("@errors.nome", class = erro, if = @errors.nome)

    textinput(::value = @confirmacao, form_control = confirmacao, placeholder = "Confirmar")
    text("@errors.confirmacao", class = erro, if = @errors.confirmacao)

    button("Limpar", class = btn, type = reset, on_click = limpar())
    button("Criar", class = btn_prim, type = submit)
  }
}
```

```luau
--!strict
local Servicos = require("../scripts/models/servicos")

return viewmodel {
  state = { nome = "", confirmacao = "" },

  -- Por campo, declarativo: o que o `glacier check` consegue conferir.
  validate = {
    nome = function(vm)
      if vm.nome:match("^%s*$") then return "Informe o nome" end
      return nil
    end,
  },

  commands = {
    -- Só regra ENTRE campos. Roda depois dos `validate` por campo.
    validar = function(vm, novo)
      if vm.confirmacao ~= vm.nome then
        vm:error("confirmacao", "Não confere com o nome")
      end
    end,

    -- Só roda se nenhum validador registrou erro.
    criar = function(vm, novo)
      local id, err = Servicos.criar(vm.nome, "produção", 1)
      if not id then
        vm:error("nome", err or "Não foi possível criar")  -- erro que só o Model conhece
        return
      end
      vm:reset()
    end,

    limpar = function(vm) vm:reset() end,
  },
}
```

## Decisões

### D1. Ação é sempre chamada; o `vm` nunca vai na chamada

`on_submit = criar(@novo)`, nunca `criar` nem `criar(vm, form)`. O `vm` já é o primeiro parâmetro
de todo comando de ViewModel (a instância dona), e no template `vm` não é valor: o que se lê lá é
`@chave`, e nome sem `@` é identificador (classe, handler, enum). Os argumentos da chamada são só o
que o ViewModel não tem sozinho.

### D2. `@novo` é o formulário, lido pelo `name`

O `form` já tem `name`. `@novo` passa a ser um valor somente leitura, montado a partir do estado
da instância (**sem estado novo, sem cópia**):

| Campo | O que é |
|---|---|
| `@novo.values` | tabela `campo → valor`, das chaves dos nós com `form_control` dentro do `form` |
| `@novo.errors` | o mesmo objeto de `@errors` restrito a esses campos |
| `@novo.valid` | `bool`: nenhum erro agora (não marca como tentado, como `vm:valid()`) |
| `@novo.submitting` | `bool`: o `on_submit` está suspenso (o que o `busy_buttons` já sabe) |

Duas fontes de verdade são a família de bug mais cara deste motor (ver `CLAUDE.md`, "Antes de dizer
que funciona"). Por isso `@novo.values.nome` e `vm.nome` são **a mesma chave**: o objeto é uma
visão, e escrever nele é erro. Dois `form` na mesma tela não colidem, porque cada um tem o seu `name`.

### D3. Uma validação só: a do ViewModel

A ordem de um envio, pelo Enter ou pelo `type = submit`:

1. os `validate` por campo do ViewModel;
2. o `on_validate`, se houver (regra **entre campos**: senha × confirmação, data final depois da
   inicial);
3. o `on_submit`, **só se nada registrou erro**.

Depois da primeira tentativa de envio, 1 e 2 acompanham a digitação (o comportamento que o `@errors`
já tem). Antes dela, nada grita. `on_validate` **não** é um sistema paralelo: o que ele registra vai
em `@errors`, o mesmo lugar do `validate` por campo.

`rules="…"`, `FormBuilder` e `on_validation_error` ficam como estão, para quem usa o `form` sem
ViewModel. Misturar os dois no mesmo `form` é erro do `check` (D6).

### D4. `form_control` sem `FormControl` vale só como ordem de Tab

Dentro de um `component` com `viewmodel`, `form_control = nome` não procura um controle declarado
em Rust: **registra o campo na cadeia de tabulação e no `@novo.values`**, com a chave de estado que
o `::value` do mesmo nó liga. Sem `::value` no nó, é erro (não há de onde ler o valor).

### D5. `vm:error(campo, mensagem)`

Registra um erro vindo da lógica, não de um validador: o `on_validate` (regra entre campos) e o
`criar` (nome duplicado, que só o Model sabe). Aparece em `@errors.campo` e **some quando o campo é
editado**. É o único método novo do `vm`. `campo` inexistente é erro com a sugestão do nome mais
próximo, como `vm.domian = 1` já é.

### D6. O `check` confere o que dá

- `on_submit`/`on_validate` chamando comando inexistente, ou com aridade errada contra o
  `--!strict` do `.luau` (como já confere `on_click`).
- `@novo` sem `name` no `form`; `@novo.values.x` onde `x` não é `form_control` do bloco.
- `form_control` sem `::value` no mesmo nó (D4).
- `rules=`/`on_validation_error` num `form` cujo componente tem `viewmodel` com `validate`:
  **aviso** "duas validações".
- `glacier.d.luau` ganha `export type Form = { values: { [string]: any }, errors: { [string]: string }, valid: boolean, submitting: boolean }`
  e `vm:error(campo: string, mensagem: string): ()`.

## O que já existe (e muda o tamanho da frente)

Conferido no código antes de escrever este plano:

- `gv::injetar_can` (`src/gv.rs`, ~3125) **já reconhece** `form(on_submit = comando())` apontando
  para um comando de ViewModel com `can`, e apaga o `button(type = submit)` por ele. Ou seja, o
  `on_submit` apontar para um comando do ViewModel **parece já ser aceito pelo menos nessa
  passada**.
- **Não achei** teste nem exemplo que combine `form` + `viewmodel` + `validate` (nem
  `examples/viewmodel/` nem `tests/*viewmodel*` têm um `form`). Se o `validate = true` do comando
  roda no caminho do `on_submit`, ou só no do `on_click`, está **sem verificação**.
- O `form` hoje não passa argumento ao `on_submit`; `criar(@novo)` precisa do `@novo` (D2).

Por isso a fase F0 é medir, não construir.

## Fases

### F0 — Medir o que já funciona
- [ ] Exemplo mínimo `examples/form_viewmodel/` (`form` + `viewmodel` + `validate` + `type = submit`).
- [ ] Teste da **árvore avaliada**: o `on_submit` do `form` chama o comando da instância? Com
      `validate = true`, um campo inválido bloqueia o `run` pelo Enter **e** pelo botão?
- [ ] `form_control` + `::value` sem `FormControl` em Rust: o campo entra na cadeia de Tab? (ver o
      comentário do exemplo `spinbox`: sem `form_control` o Tab pula o widget.)
- [ ] Registrar o resultado aqui, no fim do plano, antes de seguir. Se tudo já funcionar, F1 e F2
      encolhem.

### F1 — O envio passa pela validação do ViewModel
- [ ] Enter e `type = submit` despacham o comando de `on_submit` **pelo mesmo caminho** do
      `on_click` (um só: ver o erro mais comum do README, "o mesmo formulário valida ou não
      conforme o jeito de enviar").
- [ ] Ordem da D3 (validate por campo → `on_validate` → `on_submit`).
- [ ] `on_submit` de comando com `validate = true` não precisa repetir o `validate` no `form`.
- [ ] `type = reset` roteia o `on_click` e limpa a marca de "já tentou enviar".

Testes: erro invisível antes da tentativa; Enter e botão chegam ao mesmo resultado; `run` não
chamado com erro; `on_validate` roda depois do validador por campo; `on_submit` não roda com erro.

### F2 — `@novo`, `vm:error` e `form_control` sem `FormControl`
- [ ] `@novo.values/errors/valid/submitting` (D2), somente leitura, por instância.
- [ ] Argumentos da chamada do `form` (`criar(@novo)`) chegam tipados ao comando, depois do `vm`.
- [ ] `vm:error` (D5), com a limpeza na edição do campo.
- [ ] `form_control` em componente com ViewModel (D4).

Testes: `@novo.values` e `vm.nome` são a mesma chave (mudar um muda o outro); dois `form` na mesma
tela; gravar em `@novo` é erro; `vm:error` some ao editar; `form_control` sem `::value` é erro.

### F3 — `check`, tipos e editor (D6)
- [ ] As conferências da D6 e o tipo `Form` no `glacier.d.luau` do template da CLI.
- [ ] As duas extensões de VS Code: `form(name = …, on_validate, on_submit)` e o tipo `Form`.
- [ ] `viewmodel_test` ganha `vm:submit("novo")`, que faz o mesmo que o Enter.

### F4 — Preset, exemplo e docs
- [ ] O preset `crud` ganha o formulário de serviço na forma final (hoje usa três `prompt{}` em
      sequência).
- [ ] `docs/LINGUAGEM.md` (seção ViewModel) e o README ("Como o envio funciona") apontam para este
      caminho; `CHANGELOG.md`.

## O que fica de fora

- **`on_submit(form)` com o objeto como parâmetro sem `@`**: `form` solto seria identificador. A
  chamada com `@novo` segue a regra "ação é sempre chamada".
- **Um terceiro sistema de validação.** `on_validate` só existe para regra entre campos e escreve em
  `@errors`.
- **Mexer em `rules=`, `FormBuilder` e `on_validation_error`.** Seguem valendo para o `form` sem
  ViewModel.
- **Auto-save e "formulário sujo"** (`@novo.dirty`): dá para derivar com um `computed`, não é do
  `form`.

## Riscos

| Risco | Como se detecta |
|---|---|
| `@novo.values` e o estado divergirem | teste que escreve por `::value` e lê por `@novo`, e o inverso |
| `form` + ViewModel já funcionar em parte e a F1 reescrever o que presta | F0 registra o que existe antes de qualquer mudança |
| O formulário recém-aberto aparecer vermelho | teste: nenhum erro visível antes da primeira tentativa (já foi um bug do piloto do ViewModel) |
| `on_validate` virar o lugar de toda regra | `check` avisa regra por campo escrita lá: o `validate` declarativo é o que o `check` confere |
| Widgets compostos (`spinbox`, `autocomplete`) ficarem fora da cadeia de Tab | F0 testa o `spinbox`, o caso que o exemplo `spinbox` documenta |

## Antes de dizer que funciona

Cada fase fecha com `glacier check --strict` e `glacier test --layout` no exemplo novo, olhando a
**árvore avaliada**: o ramo `if @errors.campo` está lá depois de uma tentativa? o `value_var` do
nó é o **nome da chave** e não o valor interpolado? E `cargo run --example form_viewmodel`
(`WGPU_BACKEND=gl` nesta máquina). Um teste que escreve `vm.nome` e lê `vm.nome` de volta passa com
o formulário quebrado.
