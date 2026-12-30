--!strict
-- Os toasts que os demos do catálogo mostram ao serem clicados.

local Avisos = {}

function Avisos.dizer(mensagem: string): ()
  toast({ message = mensagem, kind = "info" })
end

function Avisos.sucesso(mensagem: string): ()
  toast({ message = mensagem, kind = "success" })
end

function Avisos.erro(mensagem: string): ()
  toast({ message = mensagem, kind = "error" })
end

return Avisos
