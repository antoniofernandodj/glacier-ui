--!strict
-- O MODEL: a lista de verdade e as regras sobre ela. Não conhece a tela
-- nem diálogo nenhum — quem pergunta e avisa é o ViewModel. Trocar a memória por
-- um banco ou uma API mexe só aqui.

export type Servico = {
    id: string,
    nome: string,
    ambiente: string,
    replicas: number,
}

local itens: { Servico } = {
    { id = "1", nome = "api-gateway", ambiente = "produção", replicas = 3 },
    { id = "2", nome = "fila-jobs", ambiente = "produção", replicas = 2 },
    { id = "3", nome = "replica-fria", ambiente = "homolog", replicas = 1 },
}
local proximo = 4

local Servicos = {}

function Servicos.total(): number
    return #itens
end

--- Os serviços cujo nome contém `busca` (sem diferenciar maiúsculas), em cópias.
function Servicos.listar(busca: string): { Servico }
    local trecho = string.lower(busca)
    local achados = json.array({}) :: { Servico }
    for _, s in itens do
        if trecho == "" or string.find(string.lower(s.nome), trecho, 1, true) then
            table.insert(achados, table.clone(s))
        end
    end
    return achados
end

function Servicos.achar(id: string): Servico?
    for _, s in itens do
        if s.id == id then
            return s
        end
    end
    return nil
end

--- Devolve o id do serviço criado.
function Servicos.criar(nome: string, ambiente: string, replicas: number): string
    local id = tostring(proximo)
    proximo += 1
    table.insert(itens, { id = id, nome = nome, ambiente = ambiente, replicas = replicas })
    return id
end

function Servicos.atualizar(id: string, nome: string, replicas: number): ()
    local s = Servicos.achar(id)
    if s then
        s.nome = nome
        s.replicas = replicas
    end
end

function Servicos.remover(id: string): ()
    for i, s in itens do
        if s.id == id then
            table.remove(itens, i)
            break
        end
    end
end

return Servicos
