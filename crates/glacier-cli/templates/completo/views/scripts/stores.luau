--!strict
-- O que mais de uma parte do app lê ou grava. O que é de uma tela só fica no
-- `state` do ViewModel dela.
--
-- Ler:    Stores.navegacao.view
-- Gravar: Stores.navegacao.set("view", "sobre")
--
-- Um campo que não está declarado aqui é erro, ao ler e ao gravar.
-- Ver `glacier docs app_store`.

local Stores = {}

Stores.navegacao = app_store("navegacao", {
    view = "home",
})

-- A Início grava; ela e a barra lateral mostram.
Stores.servicos = app_store("servicos", {
    total = 0,
    ativos = 0,
})

--- Para um ViewModel que lê mais de um store:
--- `store = Stores.of(Stores.navegacao, Stores.servicos)`.
function Stores.of(...: unknown): { unknown }
    return { ... }
end

return table.freeze(Stores)
