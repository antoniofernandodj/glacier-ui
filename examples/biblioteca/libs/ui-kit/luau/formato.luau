--!strict
local formato = {}

--- 1234567 → "1.234.567"
function formato.milhar(n: number): string
  local s = string.format("%d", n)
  local com = string.gsub(string.reverse(s), "(%d%d%d)", "%1.")
  local texto = string.reverse(com)
  return (string.gsub(texto, "^%.", ""))
end

return formato
