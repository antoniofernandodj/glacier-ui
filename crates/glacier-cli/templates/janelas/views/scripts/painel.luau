--!strict
-- Só os ganchos que o MOTOR chama pelo nome. O que um botão faz é um comando do
-- ViewModel (`components/painel.gv`).
--!nolint FunctionUnused

local Stores = require("stores")

-- Uma filha fechou e contou onde parou.
function on_broadcast(event: string, payload: any): ()
    if event ~= "detalhe_contou" then
        return
    end
    Stores.recados.set({
        recebidos = Stores.recados.recebidos + 1,
        ultimo = `a filha parou em {payload.valor}`,
    })
    toast({ message = "Uma janela filha reportou", kind = "info" })
end
