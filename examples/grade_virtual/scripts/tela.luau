--!strict
--!nolint FunctionUnused

type Item = { id: number, nome: string, grupo: string, marcado: boolean }

local itens: { Item } = {}
for i = 1, 5000 do
    itens[i] = { id = i, nome = `Item {i}`, grupo = `Grupo {(i - 1) // 100 + 1}`, marcado = false }
end

function init(): ()
    ctx.itens = itens
    ctx.marcados = 0
end

function marcar(id: number): ()
    local item = itens[tonumber(id) :: number]
    item.marcado = not item.marcado
    ctx.marcados += if item.marcado then 1 else -1
    ctx.itens = itens
end
