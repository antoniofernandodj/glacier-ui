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
    rota: string,
    rotulo: string,
}

-- 3 chave(s) em 3 vista(s) pelo scanner da árvore.

-- ── ViewModels ──────────────────────────────────────────────────────────────
-- O `vm` de cada `.vm.luau`: anote o parâmetro (`function(vm: NomeVm)`). Campo
-- de `store` é só leitura (grava-se pelo `Stores.x.set`), e lista ou objeto de
-- store chega ao `vm` como o JSON em texto. Prop sem tipo é `any`.

-- categorias/barras.gv
export type CategoriasBarrasVm = {
    bar_status: string,
    props: {},
    reset: (self: CategoriasBarrasVm, ...string) -> (),
    valid: (self: CategoriasBarrasVm, ...string) -> boolean,
}

-- categorias/botoes.gv
export type CategoriasBotoesVm = {
    cb_cache: boolean,
    cb_tri: string,
    plano: string,
    plano2: string,
    planos: { any },
    tg_escuro: boolean,
    props: {},
    reset: (self: CategoriasBotoesVm, ...string) -> (),
    valid: (self: CategoriasBotoesVm, ...string) -> boolean,
}

-- categorias/containers.gv
export type CategoriasContainersVm = {
    ct_abertas: string,
    ct_co_h: number,
    ct_co_w: number,
    ct_co_x: number,
    ct_co_y: number,
    ct_ed_h: number,
    ct_ed_w: number,
    ct_ed_x: number,
    ct_ed_y: number,
    ct_ferramenta: string,
    ct_fx: number,
    ct_fy: number,
    ct_mode: string,
    ct_proxy: boolean,
    ct_revela: boolean,
    ct_size: number,
    ct_split: string,
    props: {},
    reset: (self: CategoriasContainersVm, ...string) -> (),
    valid: (self: CategoriasContainersVm, ...string) -> boolean,
}

-- categorias/data_hora.gv
export type CategoriasDataHoraVm = {
    dh_ano: string,
    dh_ate: string,
    dh_data: string,
    dh_de: string,
    dh_dia: string,
    dh_hora: string,
    dh_mes: string,
    dh_quando: string,
    hoje: string,
    props: {},
    reset: (self: CategoriasDataHoraVm, ...string) -> (),
    valid: (self: CategoriasDataHoraVm, ...string) -> boolean,
}

-- categorias/dialogos.gv
export type CategoriasDialogosVm = {
    cor: string,
    resposta: string,
    ultimo: string,
    props: {},
    reset: (self: CategoriasDialogosVm, ...string) -> (),
    valid: (self: CategoriasDialogosVm, ...string) -> boolean,
}

-- categorias/displays.gv
export type CategoriasDisplaysVm = {
    di_qr: string,
    di_tags: { any },
    props: {},
    reset: (self: CategoriasDisplaysVm, ...string) -> (),
    valid: (self: CategoriasDisplaysVm, ...string) -> boolean,
}

-- categorias/graficos.gv
export type CategoriasGraficosVm = {
    gr_barras: { any },
    gr_carga: { any },
    gr_fatias: { any },
    gr_lat: { any },
    gr_serie: { any },
    props: {},
    reset: (self: CategoriasGraficosVm, ...string) -> (),
    valid: (self: CategoriasGraficosVm, ...string) -> boolean,
}

-- categorias/navegacao.gv
export type CategoriasNavegacaoVm = {
    nv_aba: string,
    nv_aba2: string,
    nv_abas: { any },
    nv_gaveta: boolean,
    nv_pagina: number,
    nv_painel: string,
    nv_passo: string,
    nv_passo_valido: boolean,
    nv_wn: string,
    nv_wn_valido: boolean,
    props: {},
    reset: (self: CategoriasNavegacaoVm, ...string) -> (),
    valid: (self: CategoriasNavegacaoVm, ...string) -> boolean,
}

-- categorias/numericos.gv
export type CategoriasNumericosVm = {
    di_ganho: number,
    ga_bands: { any },
    ga_cpu: number,
    lcd_relogio: string,
    meses: { any },
    pb_uso: number,
    ra_nota: number,
    rs_max: number,
    rs_min: number,
    sb_preco: number,
    sb_qtd: number,
    sb_zoom: number,
    sl_brilho: number,
    sl_volume: number,
    tu_mes: string,
    props: {},
    reset: (self: CategoriasNumericosVm, ...string) -> (),
    valid: (self: CategoriasNumericosVm, ...string) -> boolean,
}

-- categorias/overlays.gv
export type CategoriasOverlaysVm = {
    ov_caixas: { any },
    ov_marcados: string,
    ov_menu: boolean,
    ov_notif: boolean,
    ov_pop: boolean,
    ov_splash: boolean,
    ov_tarefas: { any },
    props: {},
    reset: (self: CategoriasOverlaysVm, ...string) -> (),
    valid: (self: CategoriasOverlaysVm, ...string) -> boolean,
}

-- categorias/selecao.gv
export type CategoriasSelecaoVm = {
    cv_caminho: string,
    ft_fonte: string,
    lv_marcados: string,
    lv_servico: string,
    lv_servicos: { any },
    pg_pagina: number,
    pi_pagina: number,
    se_regiao: string,
    se_regioes: { any },
    tr_abertos: string,
    tr_arvore: { any },
    tr_no: string,
    tv_colunas: { any },
    tv_larguras: string,
    tv_linhas: { any },
    tv_ordem: string,
    tv_sel: string,
    props: {},
    reset: (self: CategoriasSelecaoVm, ...string) -> (),
    valid: (self: CategoriasSelecaoVm, ...string) -> boolean,
}

-- categorias/texto.gv
export type CategoriasTextoVm = {
    ac_cidade: string,
    ac_cidades: { any },
    ce_host: string,
    ce_hosts: { any },
    erro_fm_cpf: string,
    erro_fm_idade: string,
    erro_fm_nome: string,
    fm_cpf: string,
    fm_idade: number,
    fm_nome: string,
    mi_cpf: string,
    mi_tel: string,
    si_atalho: string,
    ta_notas: string,
    ti_nome: string,
    ti_senha: string,
    props: {},
    reset: (self: CategoriasTextoVm, ...string) -> (),
    valid: (self: CategoriasTextoVm, ...string) -> boolean,
}

-- janela.gv
export type JanelaVm = {
    menu: boolean,
    view: string,
    props: {},
    reset: (self: JanelaVm, ...string) -> (),
    valid: (self: JanelaVm, ...string) -> boolean,
}
