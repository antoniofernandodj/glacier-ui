--!strict
-- Os mesmos testes valem para os dois modos: `glacier test` e `glacier test --aot`.

local function nova()
    return component("views/app.gv"):vm("Pedidos")
end

--- Avançar um pedido duas vezes o entrega, e ele sai do "só abertos".
function test_avancar_ate_entregar()
    local vm = nova()
    vm:set("so_abertos", true)
    vm:call("avancar", 1)
    vm:call("avancar", 1)
    assert_eq(vm:get("pedidos")[1].situacao, "entregue")
    assert_eq(#vm:get("visiveis"), 199)
end

--- A busca olha o nome do cliente.
function test_busca_por_cliente()
    local vm = nova()
    vm:set("busca", "ana 1")
    for _, p in vm:get("visiveis") do
        assert_true(p.cliente:lower():find("ana 1", 1, true) ~= nil)
    end
end
