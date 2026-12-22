## Bibliotecas de UI (`glacier add`)

Componentes prontos de um repositório do GitHub, só markup (`.gv`, `.gss`, `.luau`, traduções).
Nada de Rust, e nada é baixado com o app rodando. Pede o motor 0.193 ou mais novo.

### Usar uma

```bash
glacier add usuario/ui-kit.git     # a maior tag; `usuario/ui-kit@v1.2.0` escolhe outra
glacier deps                       # o que o projeto usa e se está baixado
glacier deps sync                  # baixa o que falta, no commit fixado
```

```gv
component {
  resources {
    link(rel = import, href = "@ui-kit/stat_card.gv", as = StatCard)
  }
  StatCard(label = "Vendas", value = @total)
}
```

- `@ui-kit/…` vale em `link`, `import`, `style(href)` e em `require("@ui-kit/formato")`. O nome é
  o do manifesto da biblioteca, não o do repositório.
- **As props e os slots de um componente estão no próprio `.gv`**, em
  `.glacier/libs/<nome>/`: leia o `props { … }` do topo antes de usar.
- A cópia vai para `.glacier/libs/<nome>/`, a declaração para `deps` no `glacier.jsonc` e o commit
  para `.glacier/glacier.lock`. Commite os três. **Não edite a cópia**: o próximo `glacier add` a
  troca inteira. Para mudar um componente, copie-o para `views/components/` e importe de lá.
- Atualizar é repetir o `glacier add`; o `sync` nunca muda de versão.
- `glacier serve`, `test`, `check` e `fmt` baixam o que faltar, ou estiver em outro commit que o do
  lock, antes de compilar; com tudo em dia, nem usam a rede. No `build.rs`, o mesmo é
  `glacier_build::sync_deps()`.
- Sem a cópia, o app em debug abre com um aviso no lugar do componente; em release é erro.

### Ajustar a aparência e o texto

- **Cor:** declare o mesmo `--token` no `:root` do `app.gss`. O `:root` da biblioteca é só o
  padrão; o do app manda.
- **As classes e os componentes dela não alcançam o app.** `class = titulo` no seu `.gv` não pega
  uma `.titulo` da biblioteca. O contrário vale: ela enxerga o que é global no `app.gss`, então
  uma classe sua de mesmo nome entra nela, por baixo das folhas dela.
- **Texto:** `t("ui-kit.salvar")`. Para trocar a frase, ponha `{ "ui-kit": { "salvar": "Gravar" } }`
  no catálogo do app.

### Entregar o app com ela

- Lido do disco (os presets de desktop), o pacote leva `.glacier/libs/` ao lado de `views/`. O
  `make linux-dist` e o `windows-dist` já copiam; para o `.deb`, descomente a linha dela em
  `[package.metadata.deb]`.
- Embutido no binário (web, Android, standalone), a pasta entra também:

```rust
daemon.assets(std::sync::Arc::new(glacier_ui::embed_dirs! {
    "views/" => "$CARGO_MANIFEST_DIR/views",
    ".glacier/libs/" => "$CARGO_MANIFEST_DIR/.glacier/libs",
}))
```

### Escrever uma

Um repositório é uma biblioteca quando tem na raiz um `glacier-lib.toml`:

```toml
name = "ui-kit"              # o @ui-kit/… de quem usa
glacier = ">=0.193"          # opcional: a versão mínima do motor
components = "components"    # opcional: a raiz dos href
luau = "luau"                # opcional: a raiz dos require
locales = "locales"          # opcional: locales/pt-BR.json, en.json…
styles = "styles"            # opcional: os .gss que valem em todos os componentes dela
```

- Só `props`, `state` e ViewModel. O `ctx` global, `global = true`, `rel = theme`, `rel = data` e
  outra biblioteca são proibidos.
- `styles` é para o que é comum aos componentes dela; o que é de um só vai num `style { … }` ou em
  `link(rel = stylesheet, href = "card.gss")` no arquivo dele. Tudo isso é local à biblioteca.
- Nas traduções, use o nome dela até dentro dela: `t("ui-kit.periodo")`.
- Confira com `glacier check ../ui-kit` de dentro de um app. Uma subpasta com `Cargo.toml` (o app
  de demonstração) não é copiada para quem usa.
- Marque versões com tags `v1.2.0`: é o que o `glacier add` procura. Sem tag, vem o branch padrão.
