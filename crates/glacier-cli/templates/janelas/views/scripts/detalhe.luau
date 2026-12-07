--!strict
--!nolint FunctionUnused

-- O que é da JANELA: o dado recebido de quem a abriu. O contador é do ViewModel.
function init(): ()
    ctx.origem = ctx.origem or "ninguém"
end
