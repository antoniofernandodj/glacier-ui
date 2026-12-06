local VM = "examples/viewmodel/dominios.component.gv"

--- O erro só aparece depois da primeira tentativa, e some ao corrigir.
function test_validacao()
    local vm = viewmodel_test(VM, { servico = "api" })
    assert_eq(vm:errors(), {})
    vm:call("adicionar")
    assert_eq(vm:errors().dominio, "Informe o domínio")
    vm:set("dominio", "a.br")
    assert_nil(vm:errors().dominio)
    vm:call("adicionar")
    assert_eq(vm:get("dominios"), { "a.br" })
    assert_eq(vm:get("resumo"), "1 domínio(s) em api")
end

--- Remover confirma antes.
function test_remover_confirma()
    local vm = viewmodel_test(VM, { servico = "api" })
    vm:set("dominios", { "a.br" })
    vm:call("remover", "a.br")
    vm:answer(false)
    assert_eq(vm:get("dominios"), { "a.br" })
    vm:call("remover", "a.br")
    vm:answer(true)
    assert_eq(vm:get("resumo"), "0 domínio(s) em api")
end

--- `can` bloqueia o comando e trocar a prop de `reset_on` zera o estado.
function test_can_e_reset_on()
    local vm = viewmodel_test(VM, { servico = "api" })
    assert_eq(vm:can("limpar"), false)
    vm:set("dominio", "a.br")
    assert_eq(vm:can("limpar"), true)
    vm:set_prop("servico", "site")
    assert_eq(vm:get("dominio"), "")
    assert_fails(function() vm:call("nao_existe") end, "nao_existe")
    assert_fails(function() vm:set("domino", "x") end, "domino")
end

--- Na tela, cada instância é uma.
function test_instancias_da_tela()
    local tela = component("examples/viewmodel/app.gv")
    local api = tela:vm("Dominios", 1)
    local site = tela:vm("Dominios", 2)
    api:set("dominio", "a.br")
    api:call("adicionar")
    assert_eq(api:get("resumo"), "1 domínio(s) em api")
    assert_eq(site:get("resumo"), "0 domínio(s) em site")
    assert_has_text(tela, "a.br")
    local campo = tela:find({ kind = "textinput" })
    tela:input(campo.attrs.value_var, "b.br")
    assert_eq(api:get("dominio"), "b.br")
    assert_eq(api:get("dominios"), { "a.br" })
end
