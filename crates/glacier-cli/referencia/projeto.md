## A anatomia do projeto

```
meu-app/
├── Cargo.toml
├── glacier.jsonc         # padrões da CLI `glacier` (serve/test) — ver "O glacier.jsonc"
├── .luaurc               # modo estrito; só `require` fica em `globals` (ver "Convenções")
├── .vscode/settings.json # carrega os dois `.d.luau` como definições no luau-lsp
├── Makefile              # make run | lint | linux-dist | windows | deb
├── src/main.rs           # registra as telas e abre a janela
├── services/             # módulos Luau puros (sem ctx), achados pelo `require` dos testes
├── tests/                # *.test.luau — rodam com `glacier test`
└── views/                # LIDO EM RUNTIME — ver o aviso abaixo
    ├── app.gv           # a tela raiz
    ├── components/       # os .gv/.gv reutilizáveis
    ├── scripts/
    │   ├── app.luau      # o que é do app (rota, janela), se houver
    │   ├── models/       # os Models: dados e regras, por assunto
    │   ├── glacier.d.luau# os tipos dos globais (só o luau-lsp lê)
    │   └── ctx.d.luau    # os tipos das chaves do `ctx` — gerado pelo `check --tipos`
    └── styles/
        ├── app.gss
        └── theme.json    # as cores base do tema
```

**`views/` é lido em tempo de execução, não embutido no binário.** Isso é o que
dá o hot-reload — salvar um `.gv` ou `.gss` com o app aberto aplica na hora, sem
recompilar. E é o que faz todo alvo de pacote do `Makefile` copiar a pasta
junto: um pacote sem `views/` compila, instala, abre e mostra uma janela vazia.

Os comandos que importam:

```sh
make run       # roda em debug
make lint      # clippy + type-check dos .luau (é o que precisa passar)
make luau      # só o type-check dos scripts (views/ e tests/)
glacier test   # roda os tests/*.test.luau, sem abrir janela
```

O que `glacier serve` e `glacier test` assumem por padrão (porta, `--release`,
features do Cargo) mora no `glacier.jsonc` da raiz — ver "O `glacier.jsonc`"
logo abaixo, e **edite lá** em vez de repetir flags.

### O `glacier.jsonc`

Os padrões da CLI para este projeto. É JSON com comentários e vírgula final
(JSONC); o arquivo que veio com o projeto explica cada campo no próprio campo, e
vale ler antes de mexer. Ele é **opcional**: sem ele a CLI usa os padrões de
fábrica.

```jsonc
{
  "features": ["tray"],                          // -F de serve e test
  "serve": {
    "wasm":    { "port": 8080, "release": true, "watch": false },
    "desktop": { "release": false, "args": [] }  // args vão ao app, após `--`
  },
  "test": { "release": false, "luau_path": ["services"] }, // pastas extras do `require`
  "configurations": {                            // glacier serve wasm -c dev
    "dev": { "serve": { "wasm": { "release": false, "watch": true } } }
  },
  "default_configuration": "dev",                // vale quando não há -c
  "deps": { "ui-kit": "github:usuario/ui-kit@v1.2.0" } // escrito por `glacier add`
}
```

- **Quem vence:** flag da linha de comando › configuração (`-c nome`) › base do
  arquivo › padrão da CLI. Uma configuração se funde por cima da base campo a
  campo; **lista é trocada, não somada** (`"features": []` zera as da base).
- **Campo desconhecido é erro, não aviso.** `"prot": 3000` para o comando
  listando os campos que existem — é de propósito: o oposto seria uma porta que
  não mudou sem ninguém saber por quê. A mesma preocupação do `.gss`
  (propriedade desconhecida some em silêncio), aplicada onde dá para recusar.
- **`services/` é o `test.luau_path` de exemplo.** O projeto nasce com
  `services/saudacao.luau` (um módulo puro) e `tests/saudacao.test.luau`, que faz
  `require("saudacao")` — sem extensão, e sem caminho, porque a pasta está no
  `luau_path`. Uma pasta listada que não existe é ignorada em silêncio.
- **Isto configura a ferramenta, não o app.** Título, tamanho e ícone da janela
  moram no cabeçalho do `.gv` / no `main.rs`.
- Os campos são só os do exemplo acima; a CLI valida contra essa lista.

### Bibliotecas de UI (`glacier add`)

Componentes prontos de um repositório do GitHub, só markup (`.gv`, `.gss`, `.luau`):

```bash
glacier add usuario/ui-kit.git     # a maior tag; `usuario/ui-kit@v1.2.0` escolhe outra
glacier deps                       # o que o projeto usa e se está baixado
glacier deps sync                  # baixa o que falta, no commit fixado
```

```gv
link(rel = import, href = "@ui-kit/stat_card.gv", as = StatCard)
```

- A cópia vai para `.glacier/libs/<nome>/` e o commit para `.glacier/glacier.lock`. Commite
  os dois. **Não edite a cópia**: o próximo `glacier add` a troca inteira.
- Atualizar é repetir o `glacier add`; o `sync` nunca muda de versão.
- As classes e os componentes da biblioteca não alcançam o app. Ela enxerga as `var(--…)` do
  `app.gss`, que é por onde se ajusta a aparência dela.
- `glacier serve`, `test`, `check` e `fmt` baixam o que faltar, ou estiver em outro commit que o do
  lock, antes de compilar; com tudo em dia, nem usam a rede. Sem rede,
  o app em debug abre com um aviso no lugar do componente; em release é erro.
- Um repositório é uma biblioteca quando tem na raiz um `glacier-lib.toml` com
  `name = "ui-kit"` (e, se quiser, `components`, `luau` e `locales`, as pastas de `href`, `require` e
  traduções).
- Uma biblioteca não usa o `ctx` global (só `props`, `state` e ViewModel), nem `global = true`,
  nem outra biblioteca. O `glacier check` do app confere as instaladas e aponta o arquivo; para
  conferir uma que você escreve, rode `glacier check ../ui-kit` de dentro de um app.
- Estilo comum a todos os componentes de uma biblioteca: `styles = "styles"` no manifesto dela, e
  os `.gss` nessa pasta. Para trocar uma cor dela, declare o mesmo `--token` no `:root` do app.
