--!strict
-- GERADO POR `glacier check --tipos` — não edite à mão: a próxima geração
-- apaga.
--
-- O `ctx` é injetado pelo motor; este arquivo é o que o editor sabe sobre
-- ele. Cada chave vem de um `props { prop(type = …) }` ou de um
-- `state { … }` dos `.gv` da árvore.
-- Contrato fechado: sem a reserva `[string]: any`, chave que o scanner
-- não conheceu é erro do luau-lsp.
declare ctx: {
}

-- 0 chave(s) em 0 vista(s) pelo scanner da árvore.

-- ── ViewModels ──────────────────────────────────────────────────────────────
-- O `vm` de cada `.vm.luau`: anote o parâmetro (`function(vm: NomeVm)`). Campo
-- de `store` é só leitura (grava-se pelo `Stores.x.set`), e lista ou objeto de
-- store chega ao `vm` como o JSON em texto. Prop sem tipo é `any`.

-- components/servicos.vm.luau
export type ComponentsServicosVm = {
    busca: string,
    colunas: { any },
    larguras: string,
    ordem: string,
    selecionado: string,
    total: number,
    servicos: { status: "loading" | "error" | "ready", data: ({ { id: string, nome: string, ambiente: string, replicas: number } })?, error: string, refreshing: boolean },
    props: {},
    reset: (self: ComponentsServicosVm, ...string) -> (),
    valid: (self: ComponentsServicosVm, ...string) -> boolean,
    reload: (self: ComponentsServicosVm, string) -> (),
}
