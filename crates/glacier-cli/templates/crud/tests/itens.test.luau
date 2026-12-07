--!strict
-- Testa o ViewModel da lista sem abrir janela: `glacier test`.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

local function nova()
    return component("views/app.gv"):vm("Servicos")
end

local function nomes(vm: TestViewModel): { string }
    local lista = {}
    for _, linha in vm:get("linhas") do
        table.insert(lista, linha.nome)
    end
    return lista
end

--- O init publica os três serviços semeados.
function test_o_init_publica_os_tres_servicos_semeados()
    local vm = nova()
    assert_eq(vm:get("total"), 3)
    assert_eq(#nomes(vm), 3)
end

--- Filtrar por "API" deixa só o serviço que contém o trecho.
--- O total continua 3: o filtro esconde linhas, não apaga serviços.
function test_filtrar_deixa_so_os_nomes_que_contem_o_trecho()
    local vm = nova()
    vm:set("busca", "API")
    vm:call("filtrar")
    assert_eq(nomes(vm), { "api-gateway" })
    assert_eq(vm:get("total"), 3)

    vm:set("busca", "")
    vm:call("filtrar")
    assert_eq(#nomes(vm), 3)
end

--- Sem linha selecionada, editar e excluir só mostram um toast de aviso.
function test_editar_e_excluir_sem_selecao_so_avisam()
    local vm = nova()
    vm:call("editar")
    vm:call("excluir")
    local avisos = vm:toasts()
    assert_eq(#avisos, 2)
    assert_eq(avisos[1].kind, "warning")
end

--- Excluir confirmado tira o serviço do Model e da lista.
function test_excluir_confirmado_remove()
    local vm = nova()
    vm:set("selecionado", "2")
    vm:call("excluir")
    vm:answer(true)
    assert_eq(vm:get("total"), 2)
    assert_eq(nomes(vm), { "api-gateway", "replica-fria" })
end
