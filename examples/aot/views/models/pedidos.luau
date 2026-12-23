--!strict
-- O Model: os pedidos e o que se faz com eles. Não conhece a tela.

export type Situacao = "novo" | "enviado" | "entregue"

export type Pedido = {
    id: number,
    cliente: string,
    itens: number,
    situacao: Situacao,
    obs: string?,
}

local Pedidos = {}

local NOMES = { "Ana", "Bruno", "Clara", "Davi", "Elisa", "Fábio", "Gabi" }
local PROXIMA: { [Situacao]: Situacao } = {
    novo = "enviado",
    enviado = "entregue",
    entregue = "entregue",
}

local function com(p: Pedido, itens: number, situacao: Situacao): Pedido
    return { id = p.id, cliente = p.cliente, itens = itens, situacao = situacao, obs = p.obs }
end

function Pedidos.iniciais(n: number): { Pedido }
    local saida: { Pedido } = {}
    for i = 1, n do
        table.insert(saida, {
            id = i,
            cliente = `{NOMES[(i - 1) % #NOMES + 1]} {i}`,
            itens = i * 7 % 10 + 1,
            situacao = if i % 5 == 0 then "enviado" else "novo",
            obs = if i % 4 == 0 then "embrulhar para presente" else nil,
        })
    end
    return saida
end

function Pedidos.filtrar(lista: { Pedido }, busca: string, so_abertos: boolean): { Pedido }
    local termo = busca:lower()
    local saida: { Pedido } = {}
    for _, p in lista do
        local acha = termo == "" or p.cliente:lower():find(termo, 1, true) ~= nil
        if acha and not (so_abertos and p.situacao == "entregue") then
            table.insert(saida, p)
        end
    end
    return saida
end

function Pedidos.abertos(lista: { Pedido }): number
    local n = 0
    for _, p in lista do
        if p.situacao ~= "entregue" then
            n += 1
        end
    end
    return n
end

function Pedidos.avancar(lista: { Pedido }, id: number): { Pedido }
    local saida: { Pedido } = {}
    for _, p in lista do
        table.insert(saida, if p.id == id then com(p, p.itens, PROXIMA[p.situacao]) else p)
    end
    return saida
end

--- Muda a quantidade de todo pedido: a cada rodada, toda linha da tela é refeita.
function Pedidos.sacudir(lista: { Pedido }, rodada: number): { Pedido }
    local saida: { Pedido } = {}
    for _, p in lista do
        table.insert(saida, com(p, (p.id * 7 + rodada) % 10 + 1, p.situacao))
    end
    return saida
end

function Pedidos.inverter(lista: { Pedido }): { Pedido }
    local saida: { Pedido } = {}
    for i = #lista, 1, -1 do
        table.insert(saida, lista[i])
    end
    return saida
end

return Pedidos
