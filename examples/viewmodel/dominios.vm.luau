--!strict
-- O ViewModel do formulário: nada aqui conhece a tela.
return viewmodel {
    state = { dominio = "", dominios = json.array({}) },
    reset_on = { "servico" },

    computed = {
        resumo = function(vm)
            return `{#vm.dominios} domínio(s) em {vm.props.servico}`
        end,
    },

    validate = {
        dominio = function(vm)
            if vm.dominio:match("^%s*$") then
                return "Informe o domínio"
            end
            if table.find(vm.dominios, vm.dominio) then
                return "Esse domínio já está na lista"
            end
            return nil
        end,
    },

    commands = {
        adicionar = {
            validate = true,
            run = function(vm)
                local lista = vm.dominios
                table.insert(lista, vm.dominio)
                vm.dominios = lista
                vm:reset("dominio")
            end,
        },

        remover = function(vm, dominio: string)
            if not confirm({ title = dominio, message = "Remover?", destructive = true }) then
                return
            end
            local lista = vm.dominios
            local posicao = table.find(lista, dominio)
            if posicao then
                table.remove(lista, posicao)
            end
            vm.dominios = lista
        end,

        limpar = {
            can = function(vm)
                return vm.dominio ~= ""
            end,
            run = function(vm)
                vm:reset()
            end,
        },
    },
}
