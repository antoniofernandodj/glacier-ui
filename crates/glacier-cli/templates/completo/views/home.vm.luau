--!strict
-- O VIEWMODEL da tela Início: o que ela mostra e o que os botões fazem. Os dados
-- vêm do Model (`scripts/models/servicos`).

local Servicos = require("scripts/models/servicos")

local function recarregar(vm: any)
    vm.itens = Servicos.listar()
    vm.total = #vm.itens
    vm.ativos = Servicos.ativos()
end

return viewmodel {
    state = {
        itens = json.array({}),
        total = 0,
        ativos = 0,
        ip = "-",
        status = "",
    },

    init = recarregar,

    commands = {
        alternar_primeiro = function(vm)
            local primeiro = Servicos.alternar_primeiro()
            if primeiro == nil then
                return
            end
            recarregar(vm)
            toast({ message = `{primeiro.nome}: {if primeiro.ativo then "ativo" else "parado"}`, kind = "info" })
        end,

        -- Sem trava à mão: o `busy_buttons = true` do `app` segura o botão e
        -- barra a reentrada enquanto o `fetch` suspende o comando.
        buscar_ip = function(vm)
            vm.status = "buscando..."
            local ip, detalhe = Servicos.meu_ip()
            if ip == nil then
                vm.status = "sem resposta"
                toast({ message = `Falhou: {detalhe}`, kind = "error" })
                return
            end
            vm.ip = ip
            vm.status = `ok ({detalhe})`
            toast({ message = "IP atualizado", kind = "success" })
        end,
    },
}
