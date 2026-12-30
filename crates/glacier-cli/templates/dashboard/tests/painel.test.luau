--!strict
--!nolint FunctionUnused
-- Testa o ViewModel do painel sem abrir janela: `glacier test`.
-- Os valores são aleatórios, então o teste olha a FORMA: quantas séries, quantos
-- pontos. Uma lista vazia aparece em branco na tela, sem erro nenhum.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

local function nova()
    return new():vm("Painel")
end

--- A série de requisições tem duas linhas de 24 pontos.
function test_a_serie_de_requisicoes_tem_duas_linhas_de_24_pontos()
    local series = nova():get("serie_req")
    assert_eq(#series, 2)
    assert_eq(#series[1].points, 24)
    assert_eq(series[1].name, "API")
end

--- Um tique empurra uma leitura e mantém a janela em 24 pontos.
function test_o_tique_mantem_a_janela()
    local vm = nova()
    vm:call("tique")
    assert_eq(#vm:get("spark_cpu"), 24)
end

--- As faixas do gauge são três e a última vai até 100.
function test_as_faixas_do_gauge_cobrem_ate_100()
    local faixas = nova():get("faixas")
    assert_eq(#faixas, 3)
    assert_eq(faixas[#faixas].to, 100)
end
