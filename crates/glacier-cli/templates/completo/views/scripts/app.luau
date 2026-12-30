--!strict
-- Só os ganchos que o MOTOR chama pelo nome. O que um botão faz é um comando do
-- ViewModel do componente. O luau-lsp não vê a chamada do motor e reportaria
-- estas funções como código morto.
--!nolint FunctionUnused

local Stores = require("stores")

-- Alt+←, Backspace e o botão "voltar" do mouse: de Sobre, volta para a Início.
function on_back(): boolean
    if Stores.navegacao.view == "home" then
        return false
    end
    Stores.navegacao.set("view", "home")
    return true
end
