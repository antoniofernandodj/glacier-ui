--!strict
-- O Model: a lista de serviços. Não conhece a tela.

export type Situacao = "live" | "stopped" | "failed"

export type Servico = {
    id: number,
    nome: string,
    situacao: Situacao,
    porta: number?,
}

local Servicos = {}

function Servicos.iniciais(): { Servico }
    return {
        { id = 1, nome = "api", situacao = "live", porta = 8080 },
        { id = 2, nome = "fila", situacao = "failed" },
        { id = 3, nome = "painel", situacao = "stopped", porta = 3000 },
    }
end

function Servicos.parados(lista: { Servico }): { Servico }
    local saida: { Servico } = {}
    for _, s in lista do
        table.insert(saida, { id = s.id, nome = s.nome, situacao = "stopped", porta = s.porta })
    end
    return saida
end

return Servicos
