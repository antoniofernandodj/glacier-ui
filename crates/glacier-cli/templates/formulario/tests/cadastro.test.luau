--!strict
--!nolint FunctionUnused
-- Testa o ViewModel do cadastro sem abrir janela: `glacier test`.
--
-- Cada função `test_*` é um teste; o `---` acima dela é a documentação
-- (`glacier test -vv`, e sempre numa falha).

local function nova()
    return new():vm("Cadastro")
end

local function preenchido()
    local vm = nova()
    vm:set("nome", "Ana")
    vm:set("cpf", "123.456.789-01")
    vm:set("aceite", true)
    return vm
end

--- O formulário nasce com os padrões e sem erro à vista.
function test_nasce_sem_erros()
    local vm = nova()
    assert_eq(vm:get("idade"), 25)
    assert_eq(vm:get("uf"), "SP")
    assert_eq(vm:errors().nome, nil)
end

--- Salvar em branco mostra os erros e não salva.
function test_salvar_em_branco_aponta_os_campos()
    local vm = nova()
    vm:call("salvar")
    assert_eq(vm:errors().nome, "informe ao menos 3 letras")
    assert_eq(vm:errors().aceite, "é preciso aceitar os termos")
    assert_eq(vm:get("status"), "")
end

--- Preenchido, salva e avisa.
function test_salvar_preenchido_registra_e_avisa()
    local vm = preenchido()
    vm:call("salvar")
    assert_eq(vm:get("status"), "salvo: Ana · SP")
    assert_eq(vm:toasts()[1].kind, "success")
end

--- Limpar devolve os padrões e esquece os erros.
function test_limpar_devolve_tudo()
    local vm = nova()
    vm:call("salvar")
    vm:set("uf", "RJ")
    vm:call("limpar")
    assert_eq(vm:get("uf"), "SP")
    assert_eq(vm:errors().nome, nil)
end
