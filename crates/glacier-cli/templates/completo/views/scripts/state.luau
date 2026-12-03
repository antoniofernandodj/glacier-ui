--!strict

export type Item = {
    id: string,
    nome: string,
    ativo: boolean,
}

export type State = {
    itens: { Item },
}

local State: State = {
    itens = {},
}

return State
