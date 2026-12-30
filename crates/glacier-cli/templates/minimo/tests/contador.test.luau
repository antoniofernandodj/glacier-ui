--!strict
--!nolint FunctionUnused
-- Testa o ViewModel do contador sem abrir janela: `glacier test`.
-- `viewmodel_test` testa a lógica sozinha; o último teste monta a tela e confere
-- que ela está ligada ao ViewModel.
--
-- Cada função `test_*` é um teste. O comentário `---` acima dela é a
-- documentação: aparece com `glacier test -vv` e sempre que o teste falha.

local function nova()
    return viewmodel_test("views/components/contador.gv")
end

--- O contador nasce em zero.
function test_comeca_em_zero()
    assert_eq(nova():get("contador"), 0)
end

--- Somar duas vezes e subtrair uma deixa 1.
function test_soma_e_subtrai()
    local vm = nova()
    vm:call("somar")
    vm:call("somar")
    vm:call("subtrair")
    assert_eq(vm:get("contador"), 1)
end

--- Zerar volta a zero e mostra um toast.
function test_zerar_volta_a_zero_e_avisa()
    local vm = nova()
    vm:call("somar")
    vm:call("zerar")
    assert_eq(vm:get("contador"), 0)
    assert_eq(vm:toasts()[1].message, "Contador zerado")
end

--- A tela monta o componente, e o ViewModel dele é o que ela mostra.
function test_a_tela_usa_o_view_model()
    local tela = new()
    local vm = tela:vm("Contador")
    vm:call("somar")
    assert_eq(vm:get("contador"), 1)
end
