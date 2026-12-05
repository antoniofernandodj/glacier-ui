--!strict

local itens: { { nome: string, ativo: boolean } } = {}

local function publica()
  ctx.itens = json.encode(json.array(itens))
end

function init()
  ctx.digitado = ""
  ctx.aceito = false
  ctx.fila = 0
  ctx.flag = false
  itens = {}
  publica()
end

function soma(delta: number)
  ctx.fila = math.max(0, (tonumber(ctx.fila) or 0) + delta)
end

function adiciona()
  table.insert(itens, { nome = "item " .. (#itens + 1), ativo = #itens % 2 == 0 })
  publica()
end

function esvazia()
  table.clear(itens)
  publica()
end

function grava_bool()
  ctx.flag = false
end

-- Proposital: o texto "false" é um texto não vazio, portanto liga o `if`. Vem de
-- uma variável porque, escrito direto (`ctx.flag = "false"`), o `glacier check`
-- aponta o engano — que é o que se quer num app de verdade.
local PALAVRA = "false"

function grava_texto()
  ctx.flag = PALAVRA
end
