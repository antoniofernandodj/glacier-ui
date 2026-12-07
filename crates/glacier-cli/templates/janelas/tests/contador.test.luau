--!strict
-- Testa as janelas sem abrir janela: `glacier test`.
-- `open_window` e a bandeja são do motor e precisam de janela de verdade; o que se
-- testa aqui é o ViewModel da janela filha e o que o painel publica.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

--- O contador da filha começa em zero e soma um a cada chamada.
function test_detalhe__contar_soma_um()
    local vm = viewmodel_test("views/components/contador_detalhe.gv")
    vm:call("contar")
    vm:call("contar")
    assert_eq(vm:get("contador"), 2)
end

--- O init da janela não pisa no dado que quem a abriu passou.
function test_detalhe__herda_a_origem()
    local tela = component("views/detalhe.gv", { origem = "painel" })
    tela:call("init")
    assert_eq(tela:get("origem"), "painel")
    assert_complete(tela)
end

--- Toda chave que a tela do painel lê é publicada.
function test_painel__toda_chave_que_a_tela_le_e_publicada()
    local tela = component("views/painel.gv")
    tela:call("init")
    assert_complete(tela)
end
