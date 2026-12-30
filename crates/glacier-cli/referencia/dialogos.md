### Diálogos não são tags

Um modal do sistema é uma **chamada**, não markup — ele suspende o script e
volta com a resposta:

```lua
if confirm({ title = "Apagar?", message = "Não dá para desfazer." }) then … end
local nome = prompt({ title = "Nome do serviço" })
local cor  = pick_color({ value = vm.cor })
local arq  = open_file({ filters = { { name = "Imagens", extensions = { "png", "jpg" } } } })
toast({ kind = "success", message = "Salvo" })
progress({ label = "Enviando…" })  progress_set(40)  progress_close()
```

A seção "Todas as funções da camada Luau" documenta cada um. O único que é
markup é o `dialog(name = "…")`, para um modal com **corpo próprio** — a próxima
seção o cobre inteiro.

### O `dialog` — o modal com corpo em markup

Um `dialog(name = X)` é uma **declaração**, não um widget: nada desenha onde a
tag está escrita. Ela registra um template sob o nome `X` (o corpo da tag) e
uma moldura ao lado. Um comando o abre com `open_dialog("X", dados)`, para ali, e
continua com o que o usuário escolheu e preencheu. Ele fecha sozinho quando um
botão dele é clicado.

```gv
component {
  resources {
    dialog(name = editar_servico, title = "Editar serviço") {
      column(class = form) {
        text("Nome", class = rotulo)
        textinput(::value = @__dialog.nome, placeholder = api-gateway)
        spinbox(::value = @__dialog.replicas, min = 1, max = 32, width = 110)
      }
      actions {
        button("Cancelar")
        choice("Salvar", value = salvar)
      }
    }
  }
  viewmodel {
    return {
      state = { ultimo = "" },
      commands = {
        editar = function(vm)
          local escolha, campos = open_dialog("editar_servico", { nome = "api", replicas = 1 })
          if escolha == "salvar" then
            vm.ultimo = `{campos.nome} · {campos.replicas}`
          end
        end,
      },
    }
  }
  button("Editar", on_click = editar())
}
```

Os campos do corpo moram em `@__dialog.<campo>`: são do diálogo, não do ViewModel, e somem quando
ele fecha. O 2º retorno do `open_dialog` é a tabela deles, com o tipo.

#### Atributos

| atributo | default | o que faz |
|---|---|---|
| `name` | — (**obrigatório**) | como o modal é aberto (`dialog:name`) e o nome do template do corpo. **Único no app inteiro** — os diálogos vivem num mapa global e são singleton (só um aberto por vez) |
| `title` | — | título do cartão; vazio esconde a linha do cabeçalho |
| `message` | — | um texto acima do corpo; vazio some (não vira linha em branco). Quase sempre ausente num diálogo com conteúdo — o conteúdo já diz o que ele pede |
| `icon` | `none` | `information` (`info`), `warning` (`warn`), `error` (`critical`), `question`, `none`. Um valor desconhecido vira `none`, sem erro |
| `buttons` | um `Fechar` | a lista compacta (forma antiga) — ver o fim da seção. Prefira o bloco `actions { … }` |
| `dismissible` | `true` | se clicar no fundo escurecido fecha (sem despachar nada). `false` obriga a escolher um botão |

Qualquer outro atributo é **erro posicionado** (linha e coluna).

#### `actions { … }` — os botões, como filhos

Os botões do rodapé são um bloco `actions` **dentro** do `dialog`, com `button`
comuns — o texto é o primeiro argumento, como em qualquer `button("…")`:

```gv
dialog(name = deploy, :title = t("deploy.titulo"), icon = question) {
  text("{__dialog.plano}")
  actions {
    button(t("comum.rejeitar"))
    button(t("deploy.so_o_servico"), on_click = deploy_so_o_servico(), role = neutral)
    button(t("comum.aceitar"), on_click = deploy_aceitar())
  }
}
```

| escrita | vira |
|---|---|
| `button("Cancelar")` | sem `on_click` ⇒ **só fecha**, não despacha nada; papel `neutral` |
| `button("Salvar", on_click = salvar)` | ação `salvar`; **com ação, o papel default é `accept`** |
| `button("Voltar", on_click = dialog:editar, role = neutral)` | encadeia: fecha este, abre o `dialog(name = editar)` |
| `button("Remover", on_click = remover, role = destructive)` | papel `destructive` (tom de perigo) |
| `button("Salvar", on_click = MeuComp::salvar)` | ação `MeuComp::salvar` — o `::` de dono, para um modal encapsulado num componente (ver adiante) |

- **Ordem:** a da escrita, da esquerda para a direita, alinhados à direita do
  cartão. Quando não cabem numa linha (rótulos longos, traduções), **quebram
  de linha** — nunca vazam da moldura.
- **Rótulos** (e `title`/`message`) aceitam `{chave}` e `{t('…')}`, resolvidos
  **na abertura** do diálogo — não reavaliam com o diálogo aberto.
- Papéis (**só mudam a cor**, nunca o roteamento): `accept`, `neutral`/`cancel`,
  `destructive`/`danger`. Dentro do `actions` o `role` é o papel do botão do
  diálogo (não o papel de acessibilidade).
- Só `button` e `choice` são lidos dentro do `actions`, e só `text`/primeiro argumento,
  `on_click`/`value` e `role`; `if`, `disabled`, `class` etc. **não** valem aqui.
- `actions {}` (presente e vazio) → **nenhum** botão, só o fundo fecha (útil num
  `progress` que não dá para cancelar). Sem `actions` e sem `buttons` → um único
  `Fechar` neutro que só fecha. Havendo `actions`, o `buttons=` é ignorado.
  Os botões que devolvem valor são `choice` (ver abaixo).

##### `button` e `choice`: o que o clique faz

Dentro do `actions` há **dois** tipos de filho, e cada botão é **um** dos dois:

| escrita | o clique… |
|---|---|
| `button("Cancelar")` | só fecha |
| `button("Salvar", on_click = salvar)` | fecha e **dispara a ação** `salvar` (handler de mesmo nome) |
| `choice("Aceitar", value = aceitar)` | fecha e **devolve o valor** `"aceitar"` a quem abriu o diálogo com `open_dialog` |

`choice` com `on_click`, `choice` sem `value` e `button` com `value` são **erros
de carga** (linha e coluna). `choice` aceita `role` como o `button`.

#### `open_dialog`: o fluxo linear

`open_dialog(nome, dados?)` **suspende** o comando (como `confirm`/`prompt`) e devolve
`escolha, campos`: o `value` do `choice` clicado (`string?`) e o que ficou nos campos. O alvo é uma
variável local, e não é preciso guardar "o que se estava editando" em lugar nenhum:

```gv
dialog(name = deploy, :title = t("deploy.titulo"), icon = question) {
  text("{__dialog.plano}")
  actions {
    button(t("comum.rejeitar"))                              // fecha → nil
    choice(t("deploy.so_o_servico"), value = so, role = neutral)
    choice(t("comum.aceitar"), value = aceitar)
  }
}
```
```lua
publicar = function(vm)
  local alvo = vm.selecionado                  -- variável LOCAL: o fluxo é linear
  -- 2º argumento = os dados do diálogo: viram __dialog.plano, que o corpo lê como {__dialog.plano}.
  local escolha = open_dialog("deploy", { plano = calcular_plano(alvo) })  -- ⏸ espera o clique
  if escolha == "aceitar" then
    deploy_com_deps(alvo)
  elseif escolha == "so" then
    deploy_simples(alvo)
  end                                          -- nil: rejeitou, clicou fora ou o nome não existe
end,
```

| o usuário… | `open_dialog` devolve |
|---|---|
| clica num `choice` | o `value` dele (`string`) |
| clica num `button` (que só fecha) | `nil` |
| clica no fundo (diálogo `dismissible`, o padrão) | `nil` |
| (o `name` não existe) | `nil`, na hora |

Regras:

- **A forma antiga, `button("Salvar", on_click = salvar())`**, aberta por
  `on_click = "dialog:X"`, chama a função **global** `salvar` da tela, que lê
  `ctx["__dialog.nome"]`: não alcança o comando de um ViewModel. Não misture as duas no mesmo
  diálogo: aberto por `open_dialog`, um `button(on_click = …)` fecha e devolve `nil`; aberto por
  `dialog:X`, um `choice` só fecha.
- **O retorno é `string?`, nunca `boolean`.** Para um sim/não simples use
  `confirm{}` (devolve `boolean`); para mais de duas respostas, `choice`.
- **Os dados do diálogo:** o 2º argumento do `open_dialog` é uma tabela
  `{ chave = valor }`; cada par vira `@__dialog.<chave>` (texto, número,
  booleano, tabela). O corpo, o `title`, o
  `message` e os rótulos leem `{__dialog.<chave>}`. Serve também para abrir **já
  preenchido** um formulário (`open_dialog("editar", { nome = item.nome })`).

#### `buttons=` — a lista compacta (forma antiga)

Continua valendo, mas o bloco `actions` é a forma recomendada. Botões separados
por `|`; cada um é **`Rótulo:ação:papel`** (ação e papel opcionais):

- o **rótulo** sai do **primeiro** `:`;
- o **papel**, quando é uma palavra-chave conhecida, sai do **último** `:`;
- **o que sobra no meio é a ação inteira — `:` e tudo**.

`Salvar:salvar_perfil:accept`, `Cancelar::` (só fecha), `Voltar:dialog:editar:neutral`,
`Remover:remover:destructive` e `Salvar:MeuComp::salvar:accept` correspondem às
linhas da tabela acima. `buttons=""` → nenhum botão.


#### O corpo e as chaves `__dialog.*`

O corpo do `dialog` é um template comum, **avaliado no contexto do app** — ele
enxerga toda chave que a tela enxerga (as `options` de um `select`, um
`{titulo}`…). É isso que faz um diálogo com campo **dispensar estado por
instância**: o que o usuário digita mora numa chave comum, como em qualquer
`textinput`.

- **Convenção:** prefixe as chaves do corpo com `__dialog.` (`__dialog.nome`,
  `__dialog.cor`). Um `textinput(:value = "__dialog.nome", on_change = "__dialog.nome")`
  grava nessa chave pelo binding legado (a ação é o nome da chave; sem um
  handler com esse nome, o motor escreve o valor ali).
- **O rascunho sobrevive até o handler ler.** Quando o botão de aceite despacha
  a ação, as chaves `__dialog.*` **ainda estão no contexto**; o handler as lê; o
  motor as apaga **depois**. (Numa etapa em que o handler abre OUTRO diálogo, o
  rascunho novo é preservado.)
- **A segunda abertura vem limpa** — a limpeza no fechamento é o que impede o
  modal de reabrir preenchido com a resposta da vez anterior. Para abrir
  **semeado** de propósito, escreva as chaves antes do `dialog:X` (de um handler,
  ou `ctx.show_dialog` no Rust).

#### Abrir, fechar, encadear

| como | de onde |
|---|---|
| `on_click="dialog:X"` | qualquer `button`/`menuitem`, e um botão de outro diálogo |
| `dialog:close` / `dialog:fechar` | fecha o que estiver aberto |
| um botão com ação `dialog:Y` no `actions` | fecha este e abre o `Y` (wizard em modal) |
| `open_dialog("X")` | do Luau, de um handler — abre o `dialog(name = X)` e **suspende** até o clique; devolve o `value` do `choice` (`string?`) e os campos |
| `ctx.show_dialog(DialogSpec::…)` | do Rust — recebe o **nome** de um template já registrado em `with_body` |
| `confirm{}` / `prompt{}` / `pick_color{}` / `progress{}` | do Luau — os suspensivos, que **não** são markup |

Um `dialog:X` cujo `X` não existe é **ignorado em silêncio** (a alternativa
seria derrubar o app por um typo; quem aponta isso é a validação de template).

#### Onde o `dialog` pode ser declarado

A coleta das declarações é uma **varredura recursiva** da árvore — não só do
`resources` da tela. Duas composições saem disso:

**1. Um componente que encapsula o próprio modal.** Declare o `dialog`, o
botão que o abre e o `script` do handler **dentro do arquivo do componente**:

```gv
// views/editor_rotulo.gv
component {
  resources {
    script(src = "editor_rotulo.luau")
    dialog(name = editor_rotulo_dlg, title = "Editar rótulo") {
      column(class = form) {
        textinput(:value = "__dialog.texto", on_change = "__dialog.texto", class = preenche)
      }
      actions {
        button("Cancelar")
        button("Salvar", on_click = EditorRotulo::salvar)
      }
    }
  }
  button("Editar…", on_click = "dialog:editor_rotulo_dlg")
}
```

- O `dialog:` do `on_click` **não é namespaceado** — ele é um prefixo que o
  motor consome sozinho (como `window:`/`clipboard:`), então funciona igual
  dentro de um componente com `script`.
- O botão de aceite **precisa do `::` de dono** (`EditorRotulo::salvar`) para a
  ação voltar ao componente, e não à tela. `EditorRotulo` é o `name=` do
  `import` que trouxe o arquivo. Isso só resolve se o componente **tem
  `script`** — sem ele, `MeuComp::salvar` cai na tela ativa (é o comportamento
  correto: um componente sem script não é dono de handler nenhum, e aí o
  handler mora na tela e o `actions` usa a forma simples `button("Salvar", on_click = salvar)`).

**2. Um `dialog` cujo corpo usa um componente.** O corpo é template comum:

```gv
dialog(name = editar_perfil) {
  column(class = form) {
    CampoForm(label = Nome) {
      textinput(:value = "__dialog.nome", on_change = "__dialog.nome", class = preenche)
    }
  }
  actions {
    button("Cancelar")
    button("Salvar", on_click = salvar_perfil())
  }
}
```

O conteúdo passado como `slot` de `CampoForm` pertence a **quem escreveu**
(a tela), então `on_change="__dialog.nome"` fica sem prefixo e grava a chave
normal. Um componente no corpo que tenha `script` próprio segue namespaceando
as ações dele como sempre.

Exemplo completo das duas direções: `examples/onda8b_luau`.

#### Pintar os diálogos do motor pelo `.gss`

`confirm`, `prompt` e `open_dialog` leem classes reservadas. Sem elas, valem as cores do tema.

| classe | o que pinta |
|---|---|
| `.dialog` | o cartão: `background` ou `gradient`, borda, `border_radius`, `padding`, `width`, `spacing` |
| `.dialog__backdrop` | o fundo atrás dele: `background`, `padding`, e `align_y: start` para o cartão ficar no alto |
| `.dialog__icon` | o glifo; `hidden: true` o tira |
| `.dialog__title`, `.dialog__message`, `.dialog__detail` | os textos |
| `.dialog__button` | os botões, com `:hover`; por papel, `--accept`, `--neutral` e `--destructive` |

```gss
.dialog { background: var(--superficie); border_radius: 10; width: 420; }
.dialog__button--destructive { background: var(--perigo); &:hover { background: var(--perigo-forte); } }
```

O `glacier check` conta essas classes como usadas. `Esc` aciona o botão neutro, ou o clique fora
quando o diálogo é dispensável.

#### Largura dos campos — a armadilha de sempre

O cartão do diálogo é limitado. Desde 0.169, um container intermediário **sem
`width` declarado** com filho `fill` **enche** em vez de colapsar — mas um
`shrink` DECLARADO no meio da cadeia ainda corta o `fill` (ver PRIMITIVAS.md).
Na dúvida, `width: fill` em `.form`, em cada `.campo`/`.row` intermediário e na
classe do próprio `textinput` — e `glacier test --layout`, que acusa o campo
que ficou com área zero.
