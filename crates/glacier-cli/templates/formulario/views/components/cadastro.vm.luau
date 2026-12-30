--!strict
-- O VIEWMODEL do cadastro: os campos em edição, as regras (uma por campo) e os
-- comandos. `salvar` declara `validate = true`: o motor roda os validadores e só
-- chama o `run` se todos passarem; `@errors.<campo>` aparece depois da primeira
-- tentativa e some quando o campo fica certo.
--
-- O tipo `ComponentsCadastroVm` é gerado: `glacier check --tipos`.

local function digitos(texto: string): number
    return #(string.gsub(texto, "%D", ""))
end

return viewmodel {
    state = {
        nome = "",
        cpf = "",
        telefone = "",
        idade = 25,
        nascimento = "",
        uf = "SP",
        aceite = false,
        status = "",
        hoje = "",
        ufs = json.array({
            "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT",
            "MS", "MG", "PA", "PB", "PR", "PE", "PI", "RJ", "RN", "RS", "RO",
            "RR", "SC", "SP", "SE", "TO",
        }),
    },

    init = function(vm: ComponentsCadastroVm)
        vm.hoje = date.today()
    end,

    validate = {
        nome = function(vm: ComponentsCadastroVm): string?
            if #vm.nome < 3 then
                return "informe ao menos 3 letras"
            end
            return nil
        end,
        cpf = function(vm: ComponentsCadastroVm): string?
            if digitos(vm.cpf) ~= 11 then
                return "o CPF precisa de 11 dígitos"
            end
            return nil
        end,
        telefone = function(vm: ComponentsCadastroVm): string?
            local n = digitos(vm.telefone)
            if n ~= 0 and n ~= 10 and n ~= 11 then
                return "telefone com DDD"
            end
            return nil
        end,
        idade = function(vm: ComponentsCadastroVm): string?
            if vm.idade < 18 then
                return "precisa ser maior de idade"
            end
            return nil
        end,
        aceite = function(vm: ComponentsCadastroVm): string?
            if not vm.aceite then
                return "é preciso aceitar os termos"
            end
            return nil
        end,
    },

    commands = {
        salvar = {
            validate = true,
            run = function(vm: ComponentsCadastroVm)
                vm.status = `salvo: {vm.nome} · {vm.uf}`
                toast({ message = "Cadastro salvo", kind = "success" })
            end,
        },

        -- Volta os campos ao padrão e esquece a tentativa (e os erros).
        limpar = function(vm: ComponentsCadastroVm)
            local hoje = vm.hoje
            vm:reset()
            vm.hoje = hoje
        end,
    },
}
