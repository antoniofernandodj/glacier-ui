## O que o Rust te dá

Só é necessário quando o comportamento quer tipos de verdade, uma thread, ou
uma crate. Um app inteiro pode não ter Rust nenhum além do `main`.

```rust
use glacier_ui::{Component, Context, Template};

pub struct Contador { valor: i32 }

impl Component for Contador {
    fn name(&self) -> &str { "contador" }                       // o nome da tag/tela
    fn template(&self) -> Template { Template::File("views/contador.gv".into()) }

    fn init(&mut self, ctx: &mut Context) {                      // uma vez, ao montar
        ctx.set("contador", self.valor.to_string());
    }

    fn update(&mut self, acao: &str, valor: Option<&str>, ctx: &mut Context) {
        match acao {
            "somar"    => self.valor += 1,
            "subtrair" => self.valor -= 1,
            "passo" => {                                        // ação com valor
                let Some(t) = valor else { return };
                if let Ok(n) = t.trim().parse::<i32>() { self.valor = n; }
            }
            _ => return,
        }
        ctx.set("contador", self.valor.to_string());             // publique ao fim
    }
}
```

O `GlacierDaemon` é o que abre a janela. Moldura, ícone, geometria lembrada,
diretório de dados e bandeja se declaram no `screen`/`app`/`tray` do
template; o builder fica com o que o markup não expressa:

```rust
GlacierDaemon::new()
    .font_named("Inter", include_bytes!("Inter.ttf"))   // `font="Inter"` no .gv/.gss
    .main_template("views/app.gv")   // título e tamanho: `screen(title = "…", size = "…")`
    .run()

// uma tela cuja lógica é um `impl Component` em Rust é a exceção que pede `.main`:
GlacierDaemon::new()
    .main(|motor| {
        motor.register(Box::new(Contador::new())).ok();
        motor.set_initial_screen("contador");
    })
    .run()
```

A tabela completa do que cada chamada vira no markup está em "O `main.rs`: o
mínimo de Rust".

Rust e Luau convivem: um componente Rust cujo `.gv` tenha `script` roda o
Luau **primeiro** e cai no `update` do Rust só para as ações que o script não
define.

### Expor uma função ou objeto Rust ao `script`

O motor injeta um punhado de globais no Luau (`fetch`, `json`, `storage`, …). O
app acrescenta os seus com `GlacierDaemon::lua_extension` — um closure
`Fn(&mlua::Lua) -> mlua::Result<()>` que roda em **cada VM Luau nova** (uma por
componente com `script`, em qualquer janela), **depois** dos globais do motor e
**antes** do `script` do usuário. É a ponte para acoplar um banco de dados, um
cofre de segredos, um SDK — coisas que o motor não traz e não deveria. O `mlua`
sai reexportado como `glacier_ui::mlua`, então o app não fixa uma versão dele.

Uma **função** solta:

```rust
use glacier_ui::{mlua, GlacierDaemon};

GlacierDaemon::new()
    .lua_extension(|lua: &mlua::Lua| {
        let somar = lua.create_function(|_, (a, b): (i64, i64)| Ok(a + b))?;
        lua.globals().set("somar", somar)      // → `somar(2, 3)` no `script`
    })
    // …
```

Um **objeto** com métodos (o padrão de um client): uma `struct` que implementa
`mlua::UserData`, devolvida por uma função-fábrica registrada como global.

```rust
use std::cell::RefCell;
use glacier_ui::mlua::{self, UserData, UserDataMethods};

struct Kv(RefCell<std::collections::HashMap<String, String>>);

impl UserData for Kv {
    fn add_methods<M: UserDataMethods<Self>>(m: &mut M) {
        m.add_method("get", |_, this, k: String| {
            Ok(this.0.borrow().get(&k).cloned())          // Option<String> → string | nil
        });
        m.add_method("set", |_, this, (k, v): (String, String)| {
            this.0.borrow_mut().insert(k, v);
            Ok(())
        });
    }
}

// no builder:
.lua_extension(|lua: &mlua::Lua| {
    let abrir = lua.create_function(|lua, ()| {
        lua.create_userdata(Kv(RefCell::new(Default::default())))
    })?;
    let kv = lua.create_table()?;
    kv.set("abrir", abrir)?;
    lua.globals().set("kv", kv)                 // → `local d = kv.abrir(); d:set("a","1")`
})
```

`RefCell` (não `&mut self`) porque `add_method` entrega `&self`; o app é
single-thread (a thread da UI), então não há disputa. Um `Err` na extensão
aborta a construção do componente com a mesma cara de um `script` malformado —
melhor que um componente meio-instalado.

Também há a função livre `glacier_ui::register_lua_extension(ext)`, idêntica, para
quem não tem o builder à mão. Registrar duas vezes instala duas vezes.

O exemplo `sqlite_crud` do repositório do glacier-ui leva isso ao fim: um global
`sqlite` com `connect`/`execute`/`query`/`begin`/`commit`/`close`, e um CRUD
escrito só no `script`.

### Arquivos embutidos e bibliotecas de UI

Por padrão o app lê `views/` e `.glacier/libs/` do disco. Para levá-los no binário (web, Android,
standalone; sem hot-reload):

```rust
GlacierDaemon::new()
    .assets(std::sync::Arc::new(glacier_ui::embed_dirs! {
        "views/" => "$CARGO_MANIFEST_DIR/views",
        ".glacier/libs/" => "$CARGO_MANIFEST_DIR/.glacier/libs",   // só com `glacier add`
    }))
```

`embed_assets!["views/app.gv", …]` faz o mesmo listando arquivo por arquivo. `.libs("pasta")`
troca a pasta das bibliotecas. Um `AssetSource` próprio precisa implementar `list(dir)`, ou as
traduções e a folha comum das bibliotecas não carregam.

Para o `cargo build` baixar as bibliotecas que faltam (o `glacier serve` já faz isso), no `build.rs`,
com `glacier-build = "0.2"` em `[build-dependencies]`:

```rust
fn main() {
    glacier_build::sync_deps();   // falha: aviso em desenvolvimento, erro em release
}
```

### Telas compiladas no release

No release, os textos, as expressões e as condições dos `.gv` viram código Rust. No debug a tela
segue interpretada, com hot-reload. Os presets já vêm assim; num app existente:

```toml
[build-dependencies]
glacier-build = { version = "0.2", default-features = false }
```

```rust
// build.rs
fn main() {
    glacier_build::compile_views(&["views"]);   // inclui .glacier/libs
}

// main.rs
GlacierDaemon::new()
    .compiled_views(glacier_ui::compiled_views!())
```

- O estilo, o Luau e os arquivos de `views/` seguem como antes: continue a embuti-los ou a levá-los
  ao lado do binário.
- `cargo build --release -vv` lista os textos por arquivo. O que não foi compilado vira aviso do Cargo,
  com o motivo, e o interpretador o avalia.
- `GLACIER_AOT=1 cargo run` usa o compilado no debug; `GLACIER_AOT=0` faz um release interpretar.
  `glacier test --aot` roda os testes sobre as telas compiladas.

### Testar e capturar uma tela em Rust

- `GlacierUI::screenshot(…)` devolve os pixels de uma tela sem abrir janela (tamanho, escala, posição
  do mouse); `Captura::png()` e `Captura::pixel(x, y)` leem o resultado. Exemplo: `gv_png`.
- `GlacierUI::settle_containers` repete avaliação e layout até a tela com `@container` assentar.
- `Context::minimize_window(…)`, `Context::back_unhandled()` (o `return false` do `on_back`) e
  `glacier_ui::android::diretorio_externo()` (a pasta do app no armazenamento compartilhado, para
  arquivos grandes) são as formas em Rust do que o script faz ou lê.

### i18n, áudio e acessibilidade no `GlacierDaemon`

```rust
GlacierDaemon::new()
    .locales_dir("locales")                                   // pt-BR.json, en.json… (só nativo)
    .locale_json("es", include_str!("../locales/es.json"))    // embutido: serve na web também
    .default_locale("pt-BR")                                  // padrão: o primeiro carregado
```

`ctx.set("__locale", "en".into())` troca o idioma num `Component`. Áudio: a API pública é
`glacier_ui::audio::{play, pause, toggle, stop, seek, set_volume, status}`; as features do
`Cargo.toml` do app são `audio` (o `audio`), `video` (o `video`, pela libmpv) e `a11y` (a árvore
no AT-SPI, só Linux): `glacier-ui = { version = "…", features = ["audio", "video", "a11y"] }`.
Vídeo: `glacier_ui::video::{play, pause, toggle, stop, seek, skip, set_volume, set_speed, select,
add_subtitle, retrato, tracks, available}`.
