--!strict
-- Testa o ViewModel da Início e a navegação sem abrir janela: `glacier test`.
-- `buscar_ip` não entra: ele chama `fetch`, que suspende o comando.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha). `grupo__caso` agrupa por prefixo.

local function nova()
    local tela = component("views/app.gv")
    tela:call("init")
    return tela
end

--- A Início publica os três serviços semeados, dois deles ativos.
function test_dados__o_init_publica_os_servicos_semeados()
    local vm = nova():vm("Home")
    assert_eq(vm:get("total"), 3)
    assert_eq(vm:get("ativos"), 2)
    assert_eq(vm:get("itens")[1].ativo, true)
    assert_eq(vm:get("itens")[3].ativo, false)
end

--- Alternar o primeiro serviço muda a contagem de ativos, e cada alternância
--- mostra um toast.
function test_dados__alternar_o_primeiro_muda_a_contagem_de_ativos()
    local vm = nova():vm("Home")
    vm:call("alternar_primeiro")
    assert_eq(vm:get("ativos"), 1)
    vm:call("alternar_primeiro")
    assert_eq(vm:get("ativos"), 2)
    assert_eq(#vm:toasts(), 2)
end

--- A tela começa em home e vai e volta de sobre.
function test_navegacao__vai_e_volta_de_sobre()
    local tela = nova()
    assert_eq(tela:get("view"), "home")
    tela:call("ir_sobre")
    assert_eq(tela:get("view"), "sobre")
    tela:call("ir_home")
    assert_eq(tela:get("view"), "home")
end
