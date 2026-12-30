## Receitas

**Um formulário que valida antes de enviar** — as regras no `form`, o motor
valida ao enviar (ver "Validação declarada no próprio `form`"):

```gv
form(on_submit = salvar(), on_validation_error = apontar()) {
  input(form_control = email, rules = "required|email", msg = "e-mail inválido")
  input(form_control = senha, secure = true, rules = "required|minlen:6", msg = "mínimo 6")
  text("{erro_email}", class = erro, if = @erro_email is not empty)
  text("{erro_senha}", class = erro, if = @erro_senha is not empty)
  button("Entrar", type = submit)
}
```
`salvar` só roda se tudo passou; `apontar` recebe as falhas em JSON. O
`.campo:invalid` no `.gss` acende sozinho.

**Carregar dados ao abrir a tela** — uma `queries` do ViewModel: ela busca quando o
componente aparece, traz `status` e erro para o markup, e refaz quando muda um campo de
`keys` (`glacier docs viewmodel`).

**Um dado que duas telas leem** — um campo num `app_store`. Quem grava usa
`Stores.x.set`; quem lê declara `store = Stores.x` e usa `@campo`.

**Fechar um painel com o voltar** — o `on_back` do script da tela grava no store da
navegação e devolve `true`; sem nada aberto, `false`.

**Mostrar um artigo que vem de fora** — o texto vai para uma chave, e o `prose` o
lê na sintaxe em que está guardado:

```lua
init = function(vm)
    local res = fetch("file://conteudo/artigo.html")   -- ou uma URL de API, ou um banco
    vm.artigo = if res.ok then res.body else ""
end,
```
```gv
prose(class = corpo, syntax = html, content = @artigo)
```
A estrutura (manchete, citação, figura com legenda) vem do próprio texto; o markup só
decide onde ele aparece. Links de dado só abrem `http`/`https`/`mailto`.

**Uma lista mestre-detalhe** — a lista grava o id no estado, o detalhe lê:

```gv
listview(::items = @servicos, ::value = @sel, selected = @sel)
text(@detalhe.nome, if = @sel, class = detalhe)
```
`sel` é um campo do `state`; `detalhe`, uma `queries` com `keys = { "sel" }` ou um `computed` que acha o item.

**Um item que abre um modal** — declare o `dialog` no `resources` e dispare
`dialog:nome`; ou use `confirm{}`/`prompt{}` no script, que suspendem.

**Trabalho longo com progresso** — `progress{}` no começo, `progress_set(n)` no
meio, `progress_close()` no fim. Ele não suspende: o trabalho continua.

**Polling** — `every(5000, …)` no `init` do ViewModel, chamando `vm:reload("lista")`;
guarde o handle se precisar cancelar depois.
