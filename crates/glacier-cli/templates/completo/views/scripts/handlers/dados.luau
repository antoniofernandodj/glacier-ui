--!strict
--!nolint FunctionUnused

local State = require("../state")

local SEMENTE: { State.Item } = {
    { id = "1", nome = "servidor de borda", ativo = true },
    { id = "2", nome = "fila de trabalhos", ativo = true },
    { id = "3", nome = "réplica fria", ativo = false },
}

local Dados = {}

function Dados.publicar(): ()
    if #State.itens == 0 then
        State.itens = SEMENTE
    end

    local linhas = {}
    local ativos = 0
    for _, item in State.itens do
        if item.ativo then
            ativos += 1
        end
        table.insert(linhas, {
            id = item.id,
            nome = item.nome,
            -- bool de verdade: a tela testa `if = @i.ativo` (a verdade vem do tipo).
            ativo = item.ativo,
        })
    end

    ctx.itens = json.encode(json.array(linhas))
    ctx.total = #State.itens
    ctx.ativos = ativos
end

function alternar_primeiro(): ()
    local primeiro = State.itens[1]
    if primeiro == nil then
        return
    end
    primeiro.ativo = not primeiro.ativo
    Dados.publicar()
    toast({ message = `{primeiro.nome}: {if primeiro.ativo then "ativo" else "parado"}`, kind = "info" })
end

-- Sem trava à mão: o `busy_buttons = true` do `app` segura o botão e barra a
-- reentrada enquanto o `fetch` suspende o handler.
function buscar_ip(): ()
    ctx.status = "buscando..."

    local res = fetch("https://api.ipify.org?format=json")

    if not res.ok then
        ctx.status = "sem resposta"
        toast({ message = `Falhou: {res.error}`, kind = "error" })
        return
    end

    local corpo = json.decode(res.body)
    ctx.ip = tostring(corpo.ip)
    ctx.status = `ok ({res.status})`
    toast({ message = "IP atualizado", kind = "success" })
end

return Dados
