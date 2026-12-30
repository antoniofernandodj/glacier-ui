--!strict
--!nolint FunctionUnused
-- Testa as janelas sem abrir janela: `glacier test`.
-- `open_window` e a bandeja são do motor e precisam de janela de verdade; o que se
-- testa aqui é o ViewModel de cada uma e o que o painel faz com um `broadcast`.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

--- O contador da filha começa em zero e soma um a cada clique.
function test_detalhe__contar_soma_um()
    local tela = new("views/detalhe.gv")
    tela:click({ text = "Contar" })
    tela:click({ text = "Contar" })
    assert_eq(tela:vm("Detalhe"):get("contador"), 2)
end

--- A filha mostra quem a abriu.
function test_detalhe__mostra_a_origem()
    local tela = new("views/detalhe.gv")
    assert_has_text(tela, "aberta por: ninguém")
    tela:store("abertura"):set("origem", "painel")
    assert_has_text(tela, "aberta por: painel")
end

--- O recado de uma filha chega ao painel; o de outro assunto, não.
function test_painel__conta_os_recados()
    local tela = new("views/painel.gv")
    tela:call("on_broadcast", "outra_coisa", { valor = 1 })
    assert_eq(tela:store("recados"):get("recebidos"), 0)
    tela:call("on_broadcast", "detalhe_contou", { valor = 7 })
    assert_has_text(tela, "a filha parou em 7")
end
