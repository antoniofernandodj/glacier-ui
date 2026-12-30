--!strict
-- O que mais de uma parte do app lê ou grava. Cada JANELA tem os seus stores: o
-- que outra janela precisa saber vai num `broadcast`, e o `on_broadcast` dela
-- grava aqui.
--
-- Ler:    Stores.recados.recebidos
-- Gravar: Stores.recados.set("recebidos", 1)
--
-- Ver `glacier docs app_store`.

local Stores = {}

-- O painel: o que as filhas contaram.
Stores.recados = app_store("recados", {
    recebidos = 0,
    ultimo = "nada ainda",
})

-- A filha: quem a abriu. Chega semeado pelo `data` do `open_window`.
Stores.abertura = app_store("abertura", {
    origem = "ninguém",
})

return table.freeze(Stores)
