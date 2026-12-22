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

**Carregar dados ao abrir a tela** — chame do `init`; o `fetch` suspende sem
travar a janela.

**Mostrar um artigo que vem de fora** — o texto vai para uma chave, e o `prose` o
lê na sintaxe em que está guardado:

```lua
function init()
    local res = fetch("file://conteudo/artigo.html")   -- ou uma URL de API, ou um banco
    ctx.artigo = res.ok and res.body or ""
end
```
```gv
prose(class = corpo, syntax = html, content = @artigo)
```
A estrutura (manchete, citação, figura com legenda) vem do próprio texto; o markup só
decide onde ele aparece. Links de dado só abrem `http`/`https`/`mailto`.

**Uma lista mestre-detalhe** — a lista escreve o id numa chave, o detalhe lê:

```gv
listview(::items = @servicos, ::value = @sel, selected = @sel)
column("… {sel_nome} …", if = @sel, class = detalhe)
```
O script observa a ação de seleção e publica os campos do detalhe.

**Um item que abre um modal** — declare o `dialog` no `resources` e dispare
`dialog:nome`; ou use `confirm{}`/`prompt{}` no script, que suspendem.

**Trabalho longo com progresso** — `progress{}` no começo, `progress_set(n)` no
meio, `progress_close()` no fim. Ele não suspende: o trabalho continua.

**Polling** — `every(5000, atualizar)` no `init`, guardando o handle se precisar
cancelar depois.
