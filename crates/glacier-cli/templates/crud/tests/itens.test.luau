--!strict
--!nolint FunctionUnused
-- Testa a lista sem abrir janela: `glacier test`.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

local function nova(): TestViewModel
    return new():vm("Servicos")
end

--- A tela abre com a conta dos três serviços semeados.
function test_a_tela_abre_com_o_total()
    assert_eq(nova():get("total"), 3)
end

--- O filtro do Model acha pelo trecho, sem diferenciar maiúsculas.
function test_o_model_filtra_pelo_nome()
    local Servicos = require("models/servicos")
    assert_eq(#Servicos.listar(""), 3)
    assert_eq(Servicos.listar("API")[1].nome, "api-gateway")
    assert_eq(#Servicos.listar("nada"), 0)
end

--- A consulta mostra a tabela, ou o erro. `resolve` e `reject` fazem o papel da
--- resposta.
function test_a_consulta_mostra_a_tabela_ou_o_erro()
    local tela = new()
    local vm = tela:vm("Servicos")
    vm:resolve("servicos", { { id = "9", nome = "cache", ambiente = "dev", replicas = 1 } })
    assert_true(tela:has({ kind = "tableview" }))
    vm:reload("servicos")
    vm:reject("servicos", "HTTP 500")
    assert_has_text(tela, "Não deu: HTTP 500")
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

--- Excluir confirmado tira o serviço do Model e desfaz a seleção.
function test_excluir_confirmado_remove()
    local vm = nova()
    vm:set("selecionado", "2")
    vm:call("excluir")
    vm:answer(true)
    assert_eq(vm:get("total"), 2)
    assert_eq(vm:get("selecionado"), "")
end
