--- Um vínculo feito dentro de `each` grava no item da lista do `state`.
function test_vinculo_no_item_da_lista()
    local tela = component("examples/viewmodel/app.gv")
    local linhas = tela:vm("Linhas")
    -- O padrão do `state` não está gravado: a lista só existe no contexto
    -- depois que alguém a grava.
    linhas:call("acrescentar")
    local campos = tela:find_all({ kind = "textinput" })
    local chave = ""
    for _, campo in campos do
        if string.find(campo.attrs.value_var, "linhas.1.nome", 1, true) then
            chave = campo.attrs.value_var
        end
    end
    assert_match(chave, "linhas%.1%.nome$")
    tela:input(chave, "site novo")
    local lista = linhas:get("linhas")
    assert_eq(lista[2].nome, "site novo")
    assert_eq(lista[1].nome, "api")
    assert_eq(#lista, 3)
    assert_has_button(tela, "Acrescentar")
end

--- A caixa de uma linha grava o booleano no item.
function test_checkbox_no_item_da_lista()
    local tela = component("examples/viewmodel/app.gv")
    local linhas = tela:vm("Linhas")
    linhas:call("acrescentar")
    local chave = ""
    for _, caixa in tela:find_all({ kind = "checkbox" }) do
        if string.find(caixa.attrs.checked_var or "", "linhas.0.ativo", 1, true) then
            chave = caixa.attrs.checked_var
        end
    end
    assert_match(chave, "linhas%.0%.ativo$")
    tela:input(chave, "false", "bool")
    assert_eq(linhas:get("linhas")[1].ativo, false)
end
