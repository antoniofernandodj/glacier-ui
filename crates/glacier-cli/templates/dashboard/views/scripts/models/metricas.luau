--!strict
-- O MODEL: as janelas rolantes de cada série. Aqui são números sorteados; num app
-- de verdade, é este módulo que consulta a API. Não conhece a tela.

--- Uma linha do gráfico: o nome e os pontos.
export type Serie = { name: string, points: { number } }

local N = 24
local req_api: { number } = {}
local req_db: { number } = {}
local cpu: { number } = {}
local mem: { number } = {}

local function empurra(t: { number }, v: number): ()
    table.insert(t, v)
    if #t > N then
        table.remove(t, 1)
    end
end

local Metricas = {}

--- Mais uma leitura em cada série.
function Metricas.amostrar(): ()
    empurra(req_api, 40 + math.random(0, 30))
    empurra(req_db, 25 + math.random(0, 20))
    empurra(cpu, 30 + math.random(0, 50))
    empurra(mem, 45 + math.random(0, 25))
end

--- Enche a janela inteira, para o gráfico não nascer vazio.
function Metricas.encher(): ()
    for _ = 1, N do
        Metricas.amostrar()
    end
end

function Metricas.series(): { Serie }
    return json.array({
        { name = "API", points = json.array(table.clone(req_api)) },
        { name = "DB", points = json.array(table.clone(req_db)) },
    })
end

function Metricas.cpu(): { number }
    return json.array(table.clone(cpu))
end

function Metricas.memoria(): { number }
    return json.array(table.clone(mem))
end

return Metricas
