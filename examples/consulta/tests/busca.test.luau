local VM = "examples/consulta/busca.component.gv"

local function novo()
    return viewmodel_test(VM, { api = "http://nao-existe" })
end

--- O dado chega sem servidor: `resolve` faz o papel da resposta.
function test_carrega()
    local vm = novo()
    assert_eq(vm:get("produtos").status, "loading")
    vm:resolve("produtos", { { id = 1, nome = "caneca", preco = 32 } })
    assert_eq(vm:get("produtos").status, "ready")
    assert_eq(vm:get("produtos").data[1].nome, "caneca")
end

--- Buscar de novo mantém a lista na tela até a resposta.
function test_nova_busca_mantem_a_lista()
    local vm = novo()
    vm:resolve("produtos", { { id = 1, nome = "caneca", preco = 32 } })
    vm:set("termo", "mochila")
    assert_true(vm:get("produtos").refreshing)
    assert_eq(#vm:get("produtos").data, 1)
end

--- O erro oferece tentar de novo.
function test_erro()
    local vm = novo()
    vm:reject("produtos", "HTTP 500")
    assert_eq(vm:get("produtos").error, "HTTP 500")
    vm:reload("produtos")
    assert_eq(vm:get("produtos").status, "loading")
end

--- Na tela: cada estado desenha o seu ramo.
function test_ramos_da_tela()
    local tela = component("examples/consulta/app.gv", { api = "http://nao-existe" })
    assert_has_text(tela, "Carregando…")
    tela:vm("Busca"):resolve("produtos", { { id = 5, nome = "mochila", preco = 180 } })
    assert_has_text(tela, "1 produto(s)")
    assert_has_text(tela, "R$ 180")
    tela:vm("Busca"):reject("produtos", "HTTP 500")
    assert_has_text(tela, "Não deu: HTTP 500")
    assert_has_button(tela, "Tentar de novo")
end
