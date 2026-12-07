--!strict
-- O MODEL: a lista de serviços e a consulta do IP. Não conhece a tela.

export type Item = {
    id: string,
    nome: string,
    ativo: boolean,
}

local itens: { Item } = {
    { id = "1", nome = "servidor de borda", ativo = true },
    { id = "2", nome = "fila de trabalhos", ativo = true },
    { id = "3", nome = "réplica fria", ativo = false },
}

local Servicos = {}

function Servicos.listar(): { Item }
    local copia = {}
    for _, item in itens do
        table.insert(copia, table.clone(item))
    end
    return json.array(copia)
end

function Servicos.ativos(): number
    local n = 0
    for _, item in itens do
        if item.ativo then
            n += 1
        end
    end
    return n
end

--- Liga ou desliga o primeiro e o devolve (nil quando a lista está vazia).
function Servicos.alternar_primeiro(): Item?
    local primeiro = itens[1]
    if primeiro then
        primeiro.ativo = not primeiro.ativo
    end
    return primeiro
end

--- O IP público desta máquina: `(ip, status)` ou `(nil, motivo)`.
function Servicos.meu_ip(): (string?, string)
    local res = fetch("https://api.ipify.org?format=json")
    if not res.ok then
        return nil, tostring(res.error)
    end
    return tostring(json.decode(res.body).ip), tostring(res.status)
end

return Servicos
