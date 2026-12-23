## Prévia (`glacier preview`)

Um PNG da tela ou do componente, com as folhas, o tema, as fontes e as bibliotecas do app,
sem abrir janela. Serve para olhar o que se acabou de escrever.

```
glacier preview views/components/cartao.gv
glacier preview views/components/cartao.gv --prop titulo="Vendas" --prop total=42
glacier preview views/app.gv --screen login --size 400x800
```

O PNG vai para `target/glacier-preview/<arquivo>.png`, ou para o `-o`.

| Opção | Para quê |
|---|---|
| `--size <LxA>[,…]` | a janela; sem ela, o `size` da tela (ou do app), ou 800x600 |
| `--scale <n>` | densidade: 2 dobra os pixels |
| `--cursor <X,Y>` | onde está o mouse, para ver um `:hover` |
| `--screen <nome>` | a tela, quando o arquivo é o `app.gv` |
| `--prop`, `--ctx`, `--state` `<nome>=<valor>` | dados de exemplo; repita para mais de um |
| `--theme light\|dark`, `--locale <l>[,…]` | aparência do sistema e idioma |
| `--run` | roda os scripts do app |

Com mais de um tamanho ou idioma sai uma imagem por combinação, numa execução só:
`--size 360x640,1280x820 --locale pt-BR,en` grava `cartao.360x640.pt-BR.png`,
`cartao.360x640.en.png` e as outras duas. No `.preview.json`, os campos são `sizes` e `locales`.

O valor é lido como JSON quando é `true`, `false`, um número, uma lista, um objeto ou um
texto entre aspas; o resto é texto.

**Os dados de exemplo ficam melhor num arquivo ao lado**, `cartao.preview.json`, que o comando
e o editor leem sozinhos (a linha de comando vence; campo desconhecido é erro):

```json
{
  "size": [360, 240],
  "props": { "titulo": "Vendas", "total": 42 },
  "ctx": { "itens": [{ "nome": "api" }] },
  "state": { "aberto": true }
}
```

## A árvore em texto (`glacier tree`)

`glacier tree views/app.gv` recebe as mesmas opções, menos o `-o`, e escreve o que a tela oferece:

```
views/home.gv 1280x820
  textbox "Filtrar" valor=""
  button "Reiniciar" -> reiniciar:api
  button (sem nome) -> abrir_menu  <button.icone>

sem área (tem conteúdo e não aparece):
  column.painel > row.lista: largura zero (0×20.8)
```

`--json` dá a mesma coisa num array, uma entrada por tamanho e idioma. É a árvore que o leitor de
tela recebe: diz se o controle existe, se tem nome e se tem área, e não se está bonito. Precisa do
glacier-ui 0.195.

## O que vale para os dois

- **Os scripts não rodam**, para uma prévia não conectar em nada nem gravar arquivo. O que o
  `init` poria no `ctx` vem de `ctx`; os campos de um ViewModel aparecem com o valor padrão, e
  os derivados, vazios, até o `state` os preencher. Com `--run` o código roda, inclusive o que
  ele faz na hora (`exec`, gravar arquivo); `fetch`, `after` e streams nunca disparam. Uma tela
  que o script monta inteira sai vazia sem ele: use `--run`, ou `"run": true` no JSON.
- É **um quadro só**, o primeiro: um `reveal` que nasce fechado aparece fechado. Menus, diálogos
  e toasts abertos não aparecem.
- Uma folha importada só pelo `resources` de uma tela não chega a um componente visto sozinho:
  ponha a folha comum no `resources` do `app.gv`.
- No VS Code: o botão **Abrir prévia** na barra de um `.gv`, refeita ao salvar; a caixa
  *Rodar os scripts do app* equivale ao `--run`.
- Precisa do glacier-ui 0.194 no projeto; vários tamanhos ou idiomas, do 0.195.
