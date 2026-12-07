--!strict
-- O VIEWMODEL da lista: o que é desta tela (busca, seleção, ordem, larguras), os
-- diálogos e os comandos. Os dados moram no Model (`scripts/models/servicos`).
-- Grande o bastante para ter arquivo próprio; um ViewModel pequeno fica dentro do
-- `.gv`, num `viewmodel { … }`.

local Servicos = require("../scripts/models/servicos")

-- Relê o Model com o filtro corrente. Lista é `state` (e não `computed`): ela só
-- muda quando um comando manda.
local function recarregar(vm: any)
    vm.linhas = json.array(Servicos.listar(vm.busca))
    vm.total = Servicos.total()
end

local function selecionado(vm: any): Servicos.Servico?
    local s = Servicos.achar(vm.selecionado)
    if s == nil then
        toast({ message = "Selecione uma linha primeiro", kind = "warning" })
    end
    return s
end

return viewmodel {
    state = {
        busca = "",
        selecionado = "",
        ordem = "",
        larguras = "",
        total = 0,
        linhas = json.array({}),
        colunas = json.array({
            { key = "nome", label = "Serviço" },
            { key = "ambiente", label = "Ambiente", width = "140" },
            { key = "replicas", label = "Réplicas", width = "90", align = "right" },
        }),
    },

    init = recarregar,

    commands = {
        -- `on_change` do filtro: o `::value` já gravou o texto em `busca`.
        filtrar = function(vm)
            recarregar(vm)
        end,

        -- Três `prompt{}` em sequência; cada um suspende e volta com a resposta.
        novo = function(vm)
            local nome = prompt({ title = "Novo serviço", label = "Nome" })
            if nome == nil or nome == "" then
                return
            end
            local ambiente = prompt({
                title = "Novo serviço",
                label = "Ambiente",
                kind = "item",
                items = { "produção", "homolog", "dev" },
            })
            if ambiente == nil then
                return
            end
            local replicas = prompt({
                title = "Novo serviço",
                label = "Réplicas",
                kind = "int",
                min = 1,
                max = 32,
                value = "1",
            })
            vm.selecionado = Servicos.criar(nome, ambiente, tonumber(replicas) or 1)
            recarregar(vm)
            toast({ message = `"{nome}" criado`, kind = "success" })
        end,

        editar = function(vm)
            local s = selecionado(vm)
            if s == nil then
                return
            end
            local nome = prompt({ title = "Editar serviço", label = "Nome", value = s.nome })
            if nome == nil or nome == "" then
                return
            end
            local replicas = prompt({
                title = "Editar serviço",
                label = "Réplicas",
                kind = "int",
                min = 1,
                max = 32,
                value = tostring(s.replicas),
            })
            Servicos.atualizar(s.id, nome, tonumber(replicas) or s.replicas)
            recarregar(vm)
            toast({ message = "Alterações salvas", kind = "success" })
        end,

        excluir = function(vm)
            local s = selecionado(vm)
            if s == nil then
                return
            end
            if not confirm({
                title = `Excluir "{s.nome}"?`,
                message = "A ação não pode ser desfeita.",
                confirm_label = "Excluir",
                destructive = true,
            }) then
                return
            end
            Servicos.remover(s.id)
            vm.selecionado = ""
            recarregar(vm)
            toast({ message = "Serviço removido", kind = "info" })
        end,
    },
}
