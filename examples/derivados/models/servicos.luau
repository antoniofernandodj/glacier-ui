--!strict
-- O Model: a lista de serviços e as operações sobre ela. Não conhece a tela.

export type Servico = { id: number, nome: string, situacao: string }

local SITUACOES = { "live", "building", "deploying", "failed", "stopped" }
local proximo = 1

local Servicos = {}

function Servicos.novo(): Servico
    local id = proximo
    proximo += 1
    return { id = id, nome = `servico-{id}`, situacao = SITUACOES[(id - 1) % #SITUACOES + 1] }
end

function Servicos.iniciais(): { Servico }
    return { Servicos.novo(), Servicos.novo(), Servicos.novo() }
end

function Servicos.invertida(lista: { Servico }): { Servico }
    local saida: { Servico } = {}
    for i = #lista, 1, -1 do
        table.insert(saida, lista[i])
    end
    return saida
end

function Servicos.avancar(lista: { Servico })
    for _, s in lista do
        local i = table.find(SITUACOES, s.situacao) or 1
        s.situacao = SITUACOES[i % #SITUACOES + 1]
    end
end

return Servicos
