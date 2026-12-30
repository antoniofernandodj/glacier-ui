--!strict
-- O VIEWMODEL da tela Início: o que ela mostra e o que os botões fazem. Os dados
-- vêm do Model (`scripts/models/servicos`).
--
-- O tipo `HomeVm` é gerado: `glacier check --tipos` o escreve no `ctx.d.luau`.

local Servicos = require("scripts/models/servicos")
local Stores = require("scripts/stores")

local function contar()
    Stores.servicos.set({ total = Servicos.total(), ativos = Servicos.ativos() })
end

return viewmodel {
    -- Cada campo do store vira um valor da tela: `@total`, `@ativos`.
    store = Stores.servicos,

    -- Só desta tela.
    state = {
        busca = "",
        ip = "-",
        status = "",
    },

    init = contar,

    -- Uma leitura que só depende de campos. O motor a faz quando a tela aparece,
    -- a refaz quando `busca` muda e descarta a resposta que chega tarde. A tela lê
    -- `@servicos.status` e `@servicos.data`.
    queries = {
        servicos = {
            keys = { "busca" },
            debounce = 150,
            run = function(vm: HomeVm): { Servicos.Servico }
                return Servicos.buscar(vm.busca)
            end,
        },
    },

    commands = {
        alternar = function(vm: HomeVm, id: string)
            local servico = Servicos.alternar(id)
            if servico == nil then
                return
            end
            contar()
            vm:reload("servicos")
            local estado = if servico.ativo then "ativo" else "parado"
            toast({ message = `{servico.nome}: {estado}`, kind = "info" })
        end,

        -- Sem trava à mão: o `busy_buttons = true` do `app` segura o botão e
        -- barra a reentrada enquanto o `fetch` suspende o comando.
        buscar_ip = function(vm: HomeVm)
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
