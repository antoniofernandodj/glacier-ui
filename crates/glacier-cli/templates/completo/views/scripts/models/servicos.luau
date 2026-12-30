--!strict
-- O MODEL: a lista de serviços e a consulta do IP. Não conhece a tela, os stores
-- nem os toasts: devolve o resultado, e o ViewModel decide o que mostrar.

export type Servico = {
    id: string,
    nome: string,
    ativo: boolean,
}

local servicos: { Servico } = {
    { id = "1", nome = "servidor de borda", ativo = true },
    { id = "2", nome = "fila de trabalhos", ativo = true },
    { id = "3", nome = "réplica fria", ativo = false },
}

local Servicos = {}

--- Os serviços cujo nome contém `termo`. Aqui a lista está na memória; num app de
--- verdade é esta função que chama a API, e a `queries` da tela não muda.
function Servicos.buscar(termo: string): { Servico }
    local trecho = string.lower(termo)
    local achados = json.array({}) :: { Servico }
    for _, servico in servicos do
        if string.find(string.lower(servico.nome), trecho, 1, true) then
            table.insert(achados, table.clone(servico))
        end
    end
    return achados
end

function Servicos.total(): number
    return #servicos
end

function Servicos.ativos(): number
    local n = 0
    for _, servico in servicos do
        if servico.ativo then
            n += 1
        end
    end
    return n
end

--- Liga ou desliga o serviço e o devolve (nil quando o id não existe).
function Servicos.alternar(id: string): Servico?
    for _, servico in servicos do
        if servico.id == id then
            servico.ativo = not servico.ativo
            return servico
        end
    end
    return nil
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
