--!strict
-- O VIEWMODEL do painel: o que a tela mostra e o relógio que a faz andar. Os
-- números vêm do Model (`scripts/models/metricas`).
--
-- O tipo `ComponentsPainelVm` é gerado: `glacier check --tipos`.

local Metricas = require("../scripts/models/metricas")

local function publicar(vm: ComponentsPainelVm)
    vm.kpi_total = 1000 + math.random(0, 400)
    vm.kpi_taxa = string.format("%.1f", math.random() * 4)
    vm.kpi_lat = 80 + math.random(0, 120)
    local cpu = Metricas.cpu()
    vm.g_cpu = cpu[#cpu]
    vm.g_disco = 55 + math.random(0, 30)
    vm.relogio = date.time()
    vm.serie_req = Metricas.series()
    vm.spark_cpu = cpu
    vm.spark_mem = Metricas.memoria()
end

local function tique(vm: ComponentsPainelVm)
    Metricas.amostrar()
    publicar(vm)
end

return viewmodel {
    state = {
        kpi_total = 0,
        kpi_taxa = "0.0",
        kpi_lat = 0,
        g_cpu = 0,
        g_disco = 0,
        relogio = "",
        serie_req = json.array({}) :: { Metricas.Serie },
        spark_cpu = json.array({}) :: { number },
        spark_mem = json.array({}) :: { number },
        barras = json.array({
            { label = "/login", value = 42 },
            { label = "/feed", value = 88 },
            { label = "/api", value = 61 },
            { label = "/static", value = 120 },
        }),
        fatias = json.array({
            { label = "2xx", value = 82 },
            { label = "4xx", value = 12 },
            { label = "5xx", value = 6 },
        }),
        faixas = json.array({
            { to = 60, color = "#A6E3A1" },
            { to = 85, color = "#F9E2AF" },
            { to = 100, color = "#F38BA8" },
        }),
    },

    init = function(vm: ComponentsPainelVm)
        Metricas.encher()
        publicar(vm)
        every(1000, function() -- o painel anda sozinho a partir daqui
            tique(vm)
        end)
    end,

    commands = {
        tique = tique,
    },
}
