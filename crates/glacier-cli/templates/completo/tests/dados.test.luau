--!strict
--!nolint FunctionUnused
-- Testa os ViewModels e a navegação sem abrir janela: `glacier test`.
-- `buscar_ip` não entra: ele chama `fetch`, que suspende o comando.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha). `grupo__caso` agrupa por prefixo.
--
-- `new()` abre `views/app.gv` como o app a abre. `glacier docs testes`.

--- A Início conta os três serviços semeados, dois deles ativos, e a barra lateral
--- mostra a mesma contagem.
function test_dados__a_contagem_chega_ao_store()
    local tela = new()
    assert_eq(tela:vm("Home"):get("total"), 3)
    assert_eq(tela:store("servicos"):get("ativos"), 2)
    assert_has_text(tela, "2 de 3 ativos")
end

--- Alternar um serviço muda a contagem de ativos, e cada vez mostra um toast.
function test_dados__alternar_muda_a_contagem()
    local vm = new():vm("Home")
    vm:call("alternar", "1")
    assert_eq(vm:get("ativos"), 1)
    vm:call("alternar", "1")
    assert_eq(vm:get("ativos"), 2)
    assert_eq(#vm:toasts(), 2)
end

--- A consulta tem três estados, e a tela mostra um de cada vez. `resolve` e
--- `reject` fazem o papel da resposta.
function test_dados__a_consulta_mostra_a_lista_ou_o_erro()
    local tela = new()
    local vm = tela:vm("Home")
    vm:resolve("servicos", { { id = "9", nome = "cache", ativo = true } })
    assert_has_text(tela, "cache")
    vm:reload("servicos")
    vm:reject("servicos", "HTTP 500")
    assert_has_text(tela, "Não deu: HTTP 500")
end

--- O filtro do Model ignora maiúsculas.
function test_dados__o_model_filtra_pelo_nome()
    local Servicos = require("models/servicos")
    assert_eq(#Servicos.buscar(""), 3)
    assert_eq(Servicos.buscar("FILA")[1].id, "2")
end

--- A tela começa em home, vai a sobre, e o "voltar" a traz de volta.
function test_navegacao__vai_e_volta_de_sobre()
    local tela = new()
    assert_true(tela:has("linha_cards"))
    tela:click({ text = "Sobre" })
    assert_has_text(tela, "o mapa deste projeto")
    tela:call("on_back")
    assert_eq(tela:store("navegacao"):get("view"), "home")
end
