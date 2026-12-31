### Entrada de dados

Todos gravam numa chave. O `on_change` é **opcional**: sem uma função global com
aquele nome, o motor grava a chave sozinho. Preencha só quando quiser
interceptar.

**`button("Salvar", on_click = salvar())`** — o rótulo é o primeiro argumento.

| atributo | o que faz |
|---|---|
| `on_click` | a ação, sempre como chamada: `salvar()`, `remover(@i.id)` |
| `navigate_to` / `navigate_back = true` | troca de tela sem script |
| `type` | `submit` ou `reset`, **só dentro de um `form`** |
| `disabled` | desativa (`:disabled = @a && !@b`) |

A aparência é do `.gss`: `background` (ou `gradient`) é o fundo, `color` é o
rótulo. Enquanto o handler do clique está suspenso, veja "Botão ocupado
automático" (`glacier docs scripts`).

**`textinput(:value = nome)`** — campo de uma linha. `placeholder`,
`secure = true` (senha), `on_change`, `on_submit` (o Enter). `read_only = true`
seleciona e copia mas não edita: é o valor que se mostra **para copiar** (uma
URL, um comando), com a cara de campo — o par natural é um
`inputgroup(action = Copiar, …)` em volta.

| atributo | o que faz |
|---|---|
| `on_blur` | a ação ao **sair** do campo, sem valor (leia o campo vinculado). Roda antes do clique que tirou o foco |
| `commit_on_blur` | `true`: sair do campo envia como o Enter (dispara o `on_submit`) |
| `menu_class` | a classe `.gss` do menu do botão direito (também no `textarea`) |

`Esc` e um Enter que já enviou não disparam o `on_blur` nem o `commit_on_blur`, e
os dois não valem num campo `secure`. É como se edita uma célula ou se renomeia
um item no lugar.

**`textarea(:value = doc)`** — multi-linha. `placeholder`, `on_change`. Para
um log vivo, use `read_only = true` e escreva com `append_textarea` do Luau — que
insere no fim sem recriar o buffer, preservando o scroll. `font="JetBrains Mono"`
(uma família registrada, ver "O que vale em qualquer tag") é o `QPlainTextEdit`:
texto simples, mono declarável.

`on_submit = enviar()` faz do **Enter** o envio, e do **Shift+Enter** a quebra de linha: o campo de uma
conversa. `autofocus = true` dá o foco ao aparecer.

**`inputgroup(prefix = "R$", suffix = ",00") { input(…) }`** — o campo com
acessórios colados, numa **moldura só**: o grupo desenha a borda e tira a do
campo de dentro.

```gv
field(label = Domínio, error = @erro_dominio) {
  inputgroup(prefix = "https://", action = Copiar, on_action = "clipboard:dominio") {
    input(::value = @dominio, on_change = editar_dominio())
  }
}
```

| prop | default |
|---|---|
| `prefix`, `suffix` | texto antes / depois do campo. Para um ícone, o slot nomeado de mesmo nome (`template(slot = suffix) { … }`), que vence a prop |
| `action`, `on_action` | o **botão colado** no fim: altura do campo, cantos retos do lado do campo, ação da tela. Ocupa o lugar do `suffix`; `action_class` repinta |
| `width` | `fill` |
| `addon_class` | classe dos dois textos |

- `prefix`/`suffix` são **rótulo, não valor**: ficam ao lado do campo, sempre
  visíveis (não é placeholder), e não entram na chave — com `prefix = "R$"` e
  `150` digitado, a chave guarda `"150"`. Precisa do valor completo (a URL
  inteira)? Junte prefixo e chave no script.
- A borda do campo some por uma regra da lib (`inputgroup textinput { … }`,
  idem `maskedinput`/`comboedit`). Uma **classe** sua no campo com
  `border_width` vence essa regra e devolve a borda dupla — dentro do grupo,
  deixe borda e fundo para ele.
- Sem anel de foco nem `:invalid` no campo (a borda dele é zero): mostre o erro
  com um `field(error = …)` em volta.
- Botão no grupo é `action`, não um `button` no slot `suffix`: no slot ele fica
  solto lá dentro, com folga e os quatro cantos redondos.

**`maskedinput(:value = cpf, mask = cpf)`** — guarda **cru** e exibe
mascarado. A chave nunca contém pontuação: é isso que faz um CPF gravado ser
comparável.

| símbolo na máscara | aceita |
|---|---|
| `#` | dígito |
| `A` | letra |
| `*` | qualquer caractere |
| qualquer outro | literal (só aparece quando há dado depois dele) |

Presets, no lugar da máscara literal:

| `mask=` | expande para |
|---|---|
| `cpf` | `###.###.###-##` |
| `cnpj` | `##.###.###/####-##` |
| `telefone` (ou `phone`, `celular`) | `(##) #####-####` |
| `cep` | `#####-###` |
| `placa` | `AAA#*##` (Mercosul; a antiga cabe na mesma) |
| `date` / `data` | `##/##/####` |
| `time` | `##:##` |
| `card` | `#### #### #### ####` |

Qualquer outro valor é usado como máscara literal — `mask="+55 (##) ####-####"`
funciona.

**`checkbox(label = "Usar proxy", :checked = usar_proxy)`** — a chave recebe
o booleano. Com `tri_state = true` ela cicla `false` → `"mixed"` → `true`, e
`"mixed"` desenha o traço parcial.

**`toggle(label = Ativo, :checked = ativo)`** — mesma semântica de ligação, sem
`tri_state`.

**`radio(label = Mensal, value = mensal, :group = plano)`** — `group` é o **nome
da chave**; dois `radio` com o mesmo `group` são o mesmo grupo, e o `value` de
cada um é o que a chave passa a conter.

**`RadioGroup(:items = planos, :value = plano)`** — o grupo inteiro a partir de
uma coleção. Cada item é `{ id, label }`. Props: `layout="row"` (default
`column`), `spacing`, `options_class`, `option_class`.

**`SpinBox(:value = qtd)`** — campo numérico com degraus.

| prop | default |
|---|---|
| `min` / `max` | `0` / `100` |
| `step` | `1` |
| `decimals` | inteiro |
| `width` | `72` — a largura do **campo**, não da caixa |
| `layout` | `stacked` (▴▾ empilhados) ou qualquer outro valor para `−`/`+` lado a lado |
| `placeholder`, `field_class`, `step_class`, `glyph_class` | — |
| `form_control`, `rules`, `msg` | repassados ao `input` de dentro — dentro de um `form`, o campo entra na validação (ver "Validação declarada no próprio `form`"). O `value=` continua **obrigatório**: é ele que diz onde o número mora. |

O `width` descer para o campo é a armadilha: `width="fill"` ali vira um risco
entre os dois botões, porque o campo está dentro de uma `row` `shrink`.

**`slider(:value = volume)`**

| atributo | default |
|---|---|
| `min` / `max` | `0` / `100` |
| `step` | `1` — o texto cru dele decide as **casas decimais** gravadas (`step="0.5"` grava `"7.5"`) |
| `shift_step` | passo fino com Shift segurado |
| `default` | valor restaurado no clique duplo |
| `vertical` | `false` |
| `on_change`, `on_release` | o segundo dispara só ao soltar — é onde vai o `fetch` |

**`rangeslider(:start = preco_min, :end = preco_max)`** — dois cursores, **duas**
chaves. Mesmos `min`/`max`/`step`/`color`; `size` (default 240, entre 60 e 1600)
é o comprimento da trilha.

**`dial(:value = volume)`** — knob rotativo: arrasta, clica no arco ou rola a
roda.

| atributo | default |
|---|---|
| `min` / `max` / `step` | `0` / `100` / `1` |
| `size` | `96` (diâmetro) |
| `notches` | `0` — marcas ao redor do arco |
| `show_value` | `false` (ao contrário do `gauge`: um knob existe para ser girado) |
| `decimals`, `color`, `on_change`, `on_release` | — |

**`colorwheel(:value = cor)`** — anel de matiz + quadrado saturação/valor;
grava `#rrggbb`. `size` default `220`, entre 80 e 640. `read_only = true` mostra
sem deixar mexer.

**`rating(:value = nota)`** — estrelas com prévia no hover.

| atributo | default |
|---|---|
| `max` | `5` |
| `filled` / `empty` | `★` / `☆` — qualquer caractere serve |
| `size` | `20` |
| `color`, `on_change` | — |

**`otpinput(::value = @codigo, length = 6, on_complete = verificar())`** — o
código de uso único em caixinhas (SMS, e-mail, app autenticador). É **um**
widget com **um** valor: digitar acrescenta no fim, Backspace apaga o último,
**Ctrl+V cola** o código inteiro (separadores como `123 456` e `123-456` somem).
Não há cursor no meio, de propósito.

| atributo | default |
|---|---|
| `value` | **nome da chave** do código |
| `length` | `6` (entre 1 e 12) |
| `mode` | `digits`; `alnum` aceita letras e dígitos e grava letra **maiúscula** |
| `secure` | `false`; `true` desenha `•` |
| `size` | `44` — a largura de cada caixa (a altura é 1,2 × isso) |
| `spacing` | `8` — entre as caixas |
| `on_change` | vazio = o widget grava a chave sozinho; com ele, delega |
| `on_complete` | ação chamada com o código inteiro quando a última caixa enche — **depois** de gravar, então o handler já lê a chave nova |

```lua
function verificar(codigo: string): ()
    if codigo ~= esperado then
        toast({ message = "Código inválido", kind = "error" })
        vm.codigo = ""    -- vazio limpa as caixas
    end
end
```

Entra na ordem de Tab; clicar foca, clicar fora ou Esc tira o foco. Não é
`form_control`: quem confere é o `on_complete`.

**`shortcutinput(:value = atalho_salvar)`** — captura uma combinação e grava na
forma canônica `ctrl+shift+alt+super+tecla`, nessa ordem, minúscula. Só um campo
captura por vez na tela.

**`shortcut(key = ctrl+s, on_press = salvar)`** — atalho global. Mora no
**layout** (não no `resources`) e não desenha nada. A grafia da entrada é
livre (`"Shift+Ctrl+S"` casa com `ctrl+shift+s`); modificadores aceitos:
`ctrl`/`control`, `shift`, `alt`/`option`, `super`/`cmd`/`meta`/`win`.

**`delaybutton(text = "Apagar tudo", on_press = apagar)`** — só dispara depois de
**segurado**; soltar antes desiste, e o anel volta a zero. `delay` default
`1200` ms (entre 120 e 20000), `size` default `84`.

**`form(on_submit = salvar)`** — agrupa campos. Cada campo se liga com
`form_control="nome"`; Enter em qualquer um deles dispara o `on_submit`, e o
foco avança para o próximo campo (dá para preencher o formulário inteiro sem o
mouse). O `form` desenha como uma `column` — aceita `spacing`, `width`,
classe.

#### Validação declarada no próprio `form`

As regras moram nos campos (`rules="…"`) e o motor faz o ciclo inteiro **ao
enviar**: roda as regras, publica uma mensagem por campo, acende o destaque
visual e chama **um** de dois handlers.

```gv
form(name = cadastro, on_submit = salvar(), on_validation_error = apontar(), validate_on = submit) {
  input(form_control = nome, rules = "required|minlen:3", msg = "informe ao menos 3 letras")
  maskedinput(form_control = cpf, rules = "required|digits:11", mask = cpf)
  spinbox(form_control = idade, ::value = @idade, rules = "gte:18", min = 14, max = 90)
  select(form_control = uf, ::options = @ufs, rules = required)
  checkbox(form_control = aceite, rules = accepted, label = "Aceito os termos")
  text("{erro_nome}", class = erro, if = @erro_nome is not empty)
  button("Limpar", type = reset, on_click = limpar())
  button("Salvar", type = submit)
}
```

**Atributos do `form`:**

| atributo | default | o que faz |
|---|---|---|
| `on_submit` | — | roda quando o envio **passa** em tudo. Com regras, só nesse caso; **sem** nenhuma regra no formulário, sempre (contrato antigo). |
| `on_validation_error` | — | roda quando o envio **falha**. Recebe as falhas como JSON: `[{"campo":"nome","msg":"…"}]`. |
| `validate_on` | `submit` | `submit`: regras só no envio; editar um campo **apaga** o erro dele. `change`: cada campo revalida a si mesmo a cada tecla. |
| `error_prefix` | `erro_` | onde as mensagens por campo são publicadas no contexto — `{erro_nome}`, `{erro_cpf}`, … |
| `name` | `""` | só para diferenciar dois `form` na mesma tela. |

**`rules="…"` num campo** — string estilo Laravel, `|` separa, `:` é o argumento:

| regra | falha quando |
|---|---|
| `required` | vazio |
| `minlen:N` / `maxlen:N` | menos / mais de N caracteres |
| `digits:N` ou `digits:MIN,MAX` | fora dessa contagem de **dígitos** (ignora ponto, traço, parênteses — feito para CPF e telefone) |
| `gte:N` / `lte:N` | número fora do limite |
| `email` | não parece e-mail (vazio passa — combine com `required`) |
| `accepted` | não é `true`/`on`/`1`/`yes` — para o `checkbox` de "aceito os termos" |
| `fn:NOME` | a função global Luau `NOME(valor)` devolveu uma string (a mensagem). `nil` ou `""` = ok. O escape hatch para o que o vocabulário não cobre (dígito verificador de CPF, "senha ≠ login", …). |

- **`pattern="\d{11}"`** é atributo separado — uma regex tem `|` e `:` e não
  caberia na string de `rules`.
- **`msg="…"`** é a mensagem única do campo, no lugar do texto-padrão do motor
  (que é em inglês). É o que `{erro_campo}` mostra.
- **`:invalid` no `.gss`** acende sozinho enquanto `{erro_campo}` estiver
  preenchido — **não** é uma classe que o script liga:

  ```gss
  .campo:invalid { border_width: 1; border_color: var(--danger); }
  ```

- **`button(type = submit)`** dentro do `form` dispara o envio sem
  `on_click`; **`type="reset">`** apaga os `{erro_campo}` (e com eles o
  `:invalid`) e então roteia o próprio `on_click` — o handler só devolve os
  valores ao estado inicial. Detalhes abaixo, em "Como o envio funciona".
- **`form_control` sem `value`/`on_change`** (ou `checked`/`on_toggle` num
  checkbox, `value` num select) liga o campo à chave de mesmo nome. Com eles
  explícitos, respeita o que você escreveu.
- **Regra malformada** (`minlen` sem número, nome de regra desconhecido) sai no
  stderr e é ignorada — não trava o envio, mas o campo deixa de ser validado.

#### `field` — a casca de cada campo

Rótulo, marca de obrigatório, o controle, a ajuda e o erro: o que toda tela de
formulário repetia à mão (`column > text(rótulo) > controle > text(erro, if …)`),
escrito uma vez. O controle vai **dentro**; o erro chega por prop.

```gv
form(on_submit = salvar(), on_validation_error = apontar()) {
  field(label = Nome, required = true, error = @erro_nome) {
    input(form_control = nome, rules = required, msg = "informe um nome")
  }
  field(label = Descrição, description = "aparece na lista de projetos") {
    input(form_control = descricao)
  }
  field(label = Porta, label_position = left, error = @erro_porta) {
    spinbox(form_control = porta, ::value = @porta, min = 1, max = 65535)
  }
  button("Salvar", type = submit)
}
```

| prop | default | o que faz |
|---|---|---|
| `label` | vazio | o rótulo; vazio = sem linha de rótulo |
| `required` | `false` | `true` desenha um `*` depois do rótulo — **só a marca**; a regra continua no controle (`rules = required`) |
| `description` | vazio | a ajuda, sob o controle |
| `error` | vazio | a mensagem de erro — `@erro_<campo>`, o que o `form` publica. Com texto, ela aparece **no lugar** da ajuda |
| `label_position` | `top` | `left` põe o rótulo ao lado, numa coluna de `label_width`: vários campos seguidos alinham os controles |
| `label_width` | `140` | só no `left` |
| `spacing` | `6` | entre rótulo, controle e ajuda |
| `label_class`, `description_class`, `error_class` | — | classes dos textos de dentro |

- **O `field` não lê o `form_control` do controle.** O conteúdo do `slot` é de
  quem o escreveu; o widget não enxerga os atributos dele. Por isso o erro vem
  por prop — e o nome é `{error_prefix}{form_control}` (`erro_` por padrão).
- **Algo ao lado do rótulo** (um "seguro", um contador): o slot nomeado
  `aside`, só no `label_position = top`:

  ```gv
  field(label = Token) {
    template(slot = aside) { text("seguro", class = fraco) }
    input(form_control = token, secure = true)
  }
  ```
- Para repintar, redefina na sua folha `.field-label`, `.field-required`,
  `.field-description` e `.field-error` (a folha do app vence por ordem).

#### Como o envio funciona (e o que NÃO repetir)

O `form(on_submit = X)` tem **um** caminho de envio — rodar as `rules`, depois
chamar `on_submit` (passou) ou `on_validation_error` (falhou) — e **duas** formas
de entrar nele:

1. **Enter** num campo do formulário;
2. um **`button(type = submit)`** dentro do `form`.

Regras que evitam os erros mais comuns:

- **O botão de enviar leva `type = submit` e NÃO leva `on_click`.** Não repita o
  handler do `on_submit` num `on_click`.
- **Um `button` sem `type` dentro do `form` não é o envio.** `button("Salvar",
  on_click = salvar)` ao lado de `form(on_submit = salvar)` chama o handler
  **direto, pulando a validação** — o mesmo formulário valida pelo Enter e não
  valida pelo clique. É o erro mais comum.
- **`type = submit` + `on_click` no mesmo botão:** o envio vence e o `on_click` é
  **ignorado** (código morto). Tire-o.
- **`type = reset` é o oposto:** apaga os erros dos campos e *então* roteia o
  `on_click`, que é onde o handler devolve os valores ao estado inicial.
- **O `type` só vale dentro do `form`.** Fora dele, um `button(type = submit)` cai no
  `on_click` que tiver.
- **`disabled` no botão de enviar** (`disabled = @ocupado`) desliga o clique. O
  Enter num campo não passa pelo botão: se o envio em andamento não pode repetir, o
  handler confere o estado.
- **Um `form` por unidade de envio.** Edição no lugar de uma linha de lista usa um
  `form` pequeno por linha (`form(name = env_edit, on_submit = env_edit_apply) {
  input(…) button("✓", type = submit) }`); `name` é o que os diferencia na tela.

Os handlers, no `.luau`:

```lua
-- on_submit: só roda quando o formulário inteiro passou.
function salvar(): ()
  toast({ message = "Cadastro salvo", kind = "success" })
end

-- on_validation_error: as falhas já vêm prontas.
function apontar(erros_json: string?): ()
  local erros = json.decode(erros_json or "[]")
  toast({ message = `Corrija {#erros} campo(s)`, kind = "warning" })
end

-- fn:validar_cpf — devolve a mensagem, ou nil quando ok.
function validar_cpf(v: string): string?
  return if #v:gsub("%D", "") == 11 then nil else "CPF inválido"
end
```
