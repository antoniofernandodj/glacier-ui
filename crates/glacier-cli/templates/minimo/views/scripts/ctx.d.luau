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
    -- props declaradas (`props { prop(type = …) }`)
    titulo: string,
}

-- 1 chave(s) em 1 vista(s) pelo scanner da árvore.

-- ── ViewModels ──────────────────────────────────────────────────────────────
-- O `vm` de cada `.vm.luau`: anote o parâmetro (`function(vm: NomeVm)`). Campo
-- de `store` é só leitura (grava-se pelo `Stores.x.set`), e lista ou objeto de
-- store chega ao `vm` como o JSON em texto. Prop sem tipo é `any`.

-- components/contador.gv
export type ComponentsContadorVm = {
    contador: number,
    props: {
        titulo: string,
    },
    reset: (self: ComponentsContadorVm, ...string) -> (),
    valid: (self: ComponentsContadorVm, ...string) -> boolean,
}
