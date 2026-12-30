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
    ativo: boolean,
    destaque: boolean,
    rotulo: string,
    titulo: string,
    valor: any,
}

-- 5 chave(s) em 5 vista(s) pelo scanner da árvore.

-- ── ViewModels ──────────────────────────────────────────────────────────────
-- O `vm` de cada `.vm.luau`: anote o parâmetro (`function(vm: NomeVm)`). Campo
-- de `store` é só leitura (grava-se pelo `Stores.x.set`), e lista ou objeto de
-- store chega ao `vm` como o JSON em texto. Prop sem tipo é `any`.

-- components/stat_card.gv
export type ComponentsStatCardVm = {
    fixado: boolean,
    props: {
        rotulo: string,
        valor: any,
        destaque: boolean,
    },
    reset: (self: ComponentsStatCardVm, ...string) -> (),
    valid: (self: ComponentsStatCardVm, ...string) -> boolean,
}

-- home.vm.luau
export type HomeVm = {
    busca: string,
    ip: string,
    status: string,
    ativos: number,
    total: number,
    servicos: { status: "loading" | "error" | "ready", data: ({ { id: string, nome: string, ativo: boolean } })?, error: string, refreshing: boolean },
    props: {},
    reset: (self: HomeVm, ...string) -> (),
    valid: (self: HomeVm, ...string) -> boolean,
    reload: (self: HomeVm, string) -> (),
}

-- janela.gv
export type JanelaVm = {
    ativos: number,
    total: number,
    view: string,
    props: {
        titulo: string,
    },
    reset: (self: JanelaVm, ...string) -> (),
    valid: (self: JanelaVm, ...string) -> boolean,
}
