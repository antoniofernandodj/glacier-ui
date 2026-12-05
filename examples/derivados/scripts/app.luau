--!strict
type Servico = { id: number, nome: string, situacao: string }

local SITUACOES = { "live", "building", "deploying", "failed", "stopped" }
local proximo = 1

local function novo(): Servico
    local id = proximo
    proximo += 1
    return { id = id, nome = `servico-{id}`, situacao = SITUACOES[(id - 1) % #SITUACOES + 1] }
end

local function lista(): { Servico }
    return ctx.servicos :: any
end

function init()
    ctx.servicos = json.array({ novo(), novo(), novo() })
end

function adicionar()
    local atual = lista()
    table.insert(atual, 1, novo())
    ctx.servicos = json.array(atual)
end

function inverter()
    local atual = lista()
    local invertida: { Servico } = {}
    for i = #atual, 1, -1 do
        table.insert(invertida, atual[i])
    end
    ctx.servicos = json.array(invertida)
end

function avancar()
    local atual = lista()
    for _, s in atual do
        local i = table.find(SITUACOES, s.situacao) or 1
        s.situacao = SITUACOES[i % #SITUACOES + 1]
    end
    ctx.servicos = json.array(atual)
end
