--!strict
-- O VIEWMODEL da lista: o que é desta tela (busca, seleção, ordem, larguras), os
-- diálogos e os comandos. Os dados moram no Model (`scripts/models/servicos`).
-- Grande o bastante para ter arquivo próprio; um ViewModel pequeno fica dentro do
-- `.gv`, num `viewmodel { … }`.
--
-- O tipo `ComponentsServicosVm` é gerado: `glacier check --tipos`.

local Servicos = require("../scripts/models/servicos")

-- Depois de gravar: conta de novo e refaz a consulta, com a lista anterior ainda
-- na tela até a nova chegar.
local function recarregar(vm: ComponentsServicosVm)
    vm.total = Servicos.total()
    vm:reload("servicos")
end

local function selecionado(vm: ComponentsServicosVm): Servicos.Servico?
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
        colunas = json.array({
            { key = "nome", label = "Serviço" },
            { key = "ambiente", label = "Ambiente", width = "140" },
            { key = "replicas", label = "Réplicas", width = "90", align = "right" },
        }),
    },

    init = function(vm: ComponentsServicosVm)
        vm.total = Servicos.total()
    end,

    -- A lista é uma consulta: o motor a faz quando a tela aparece, a refaz 150 ms
    -- depois de `busca` mudar e descarta a resposta que chega tarde. Quando o Model
    -- passar a chamar uma API, só ele muda.
    queries = {
        servicos = {
            keys = { "busca" },
            debounce = 150,
            run = function(vm: ComponentsServicosVm): { Servicos.Servico }
                return Servicos.listar(vm.busca)
            end,
        },
    },

    commands = {
        -- Três `prompt{}` em sequência; cada um suspende e volta com a resposta.
        novo = function(vm: ComponentsServicosVm)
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

        editar = function(vm: ComponentsServicosVm)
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

        excluir = function(vm: ComponentsServicosVm)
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
