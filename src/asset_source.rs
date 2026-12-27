//! Asset resolution seam — the layer between a logical asset *path* and its
//! *bytes*.
//!
//! Every template (`.gv`), stylesheet (`.gss`), theme/data JSON, Luau
//! script and binary asset (SVG/image) the engine loads at runtime goes through
//! an [`AssetSource`] instead of touching `std::fs` directly. The default
//! [`DiskAssets`] reads from the filesystem exactly as the engine always did,
//! so nothing changes for existing consumers.
//!
//! The point of the seam is to let a consumer swap in an *embedded* source: a
//! standalone release binary can bundle all its assets at compile time (e.g.
//! via `include_dir!`) behind an `AssetSource` and run with the working
//! directory pointing anywhere — the binary becomes fully decoupled from the
//! asset tree on disk. In that mode [`AssetSource::modified`] returns `None`,
//! which naturally disables hot-reload (there is no file to watch).
//!
//! Paths handed to an `AssetSource` are the same logical strings the engine
//! resolves today (CWD-relative, e.g. `crates/app/views/app.gv`, or a Luau
//! module path joined against its caller). A disk source resolves them against
//! the filesystem; an embedded source normalizes and looks them up in its
//! bundle. See [`GlacierDaemon::assets`](crate::GlacierDaemon::assets).

use iced::time::SystemTime;
use std::borrow::Cow;
use std::sync::Arc;

/// [`DiskAssets`] compartilhado: o que [`read_markup`] exige de quem só tinha a
/// unidade (o runner de testes, que lê sempre do disco).
pub(crate) fn arc_disk() -> Arc<dyn AssetSource> {
    Arc::new(DiskAssets)
}

/// Lê um **template** pela fonte de assets, entregando o XML interno que o
/// parser consome.
///
/// Um `.gv` (ver [`crate::gv`]) é dessugarado aqui, na leitura — e é por isso
/// que todo o resto do motor (o `script`, o `style`, as diretivas, o
/// parser) nunca precisa saber a sintaxe em que o autor escreveu. Preserva a
/// contagem de linhas, então o `line` de um erro continua sendo o do `.gv`; só
/// o trecho citado é o do XML gerado. Qualquer outra extensão passa intacta.
///
/// É também aqui que um `viewmodel(src = …)` é lido: o `desugar` é texto-a-texto
/// e não abre arquivo nenhum, mas este sim tem a fonte — e o `src` de um
/// ViewModel é relativo ao `.gv`, como o `href` de um `link`. Por isso a
/// assinatura leva o `Arc` (e não o `&dyn`): montar a VM que lê o módulo precisa
/// de uma fonte compartilhável. Ver `docs/PLANO_VIEWMODEL.md`.
pub(crate) fn read_markup(
    assets: &Arc<dyn AssetSource>,
    path: &str,
) -> std::io::Result<Cow<'static, str>> {
    crate::perf::fase(crate::perf::Fase::Markup, || le_markup(assets, path))
}

fn le_markup(assets: &Arc<dyn AssetSource>, path: &str) -> std::io::Result<Cow<'static, str>> {
    let content = assets.read_to_string(path)?;
    if !crate::gv::eh_gv(path) {
        return Ok(content);
    }
    let leitura = std::sync::Arc::new(crate::viewmodel::ComAssets {
        assets: Arc::clone(assets),
        caminho: std::path::PathBuf::from(path),
    });
    crate::gv::desugar_em_lendo(&content, path, leitura)
        .map(Cow::Owned)
        .map_err(|d| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                crate::error::GlacierError::Xml(Box::new(d.in_file(path, &content))).to_string(),
            )
        })
}

/// Resolves logical asset paths to their contents.
///
/// Implementations must be cheap to share (`Arc<dyn AssetSource>`), thread-safe
/// (`Send + Sync`), and free of interior mutability surprises — the engine may
/// call these from render and from background reload checks.
pub trait AssetSource: Send + Sync + std::fmt::Debug {
    /// Reads a binary asset (image/SVG). `Cow` so an embedded source can hand
    /// back a borrow of its `'static` bundle without copying.
    fn read_bytes(&self, path: &str) -> std::io::Result<Cow<'static, [u8]>>;

    /// Reads a text asset (template/stylesheet/JSON/Luau) as UTF-8.
    fn read_to_string(&self, path: &str) -> std::io::Result<Cow<'static, str>>;

    /// O arquivo em disco de `path`, se é de lá que [`Self::read_bytes`] o lê. Deixa o motor
    /// abrir uma imagem fora da thread da tela. `None` (o padrão) lê por `read_bytes`.
    fn disk_path(&self, _path: &str) -> Option<std::path::PathBuf> {
        None
    }

    /// Whether an asset exists at `path`. Used by the Luau module resolver to
    /// probe candidate module files without reading them.
    fn exists(&self, path: &str) -> bool;

    /// Os nomes dos arquivos direto na pasta `dir`, sem ordem garantida. Serve para
    /// achar os catálogos (`locales/*.json`) de uma biblioteca de UI. Uma fonte que não
    /// sabe listar fica com o padrão, vazio.
    fn list(&self, _dir: &str) -> Vec<String> {
        Vec::new()
    }

    /// Last-modified time, or `None` when the source cannot change under the
    /// running process (an embedded bundle). Hot-reload keys off this: a `None`
    /// means "never reloads", so [`GlacierUI::check_reload`](crate::GlacierUI::check_reload)
    /// becomes a no-op for embedded assets.
    fn modified(&self, path: &str) -> Option<SystemTime>;

    /// Whether this source can ever report a file change — i.e. whether
    /// hot-reload is structurally possible at all. `true` by default (matches
    /// [`DiskAssets`]). An embedded source should override this to `false`:
    /// [`GlacierDaemon`](crate::GlacierDaemon)'s hot-reload tick uses it to skip
    /// scheduling that subscription entirely, instead of firing on a timer
    /// forever just to call [`modified`](Self::modified) and find `None` every
    /// time — a real cost on a fully software-rendered fallback, where every
    /// dispatched message forces a full redraw of the current screen.
    fn supports_reload(&self) -> bool {
        true
    }
}

/// The default [`AssetSource`]: reads straight from the filesystem, preserving
/// the engine's original behavior (CWD-relative paths, live hot-reload).
#[derive(Debug, Default, Clone, Copy)]
pub struct DiskAssets;

impl AssetSource for DiskAssets {
    fn read_bytes(&self, path: &str) -> std::io::Result<Cow<'static, [u8]>> {
        std::fs::read(path).map(Cow::Owned)
    }

    fn disk_path(&self, path: &str) -> Option<std::path::PathBuf> {
        Some(path.into())
    }

    fn read_to_string(&self, path: &str) -> std::io::Result<Cow<'static, str>> {
        std::fs::read_to_string(path).map(Cow::Owned)
    }

    fn exists(&self, path: &str) -> bool {
        std::path::Path::new(path).is_file()
    }

    fn list(&self, dir: &str) -> Vec<String> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn modified(&self, path: &str) -> Option<SystemTime> {
        std::fs::metadata(path).and_then(|m| m.modified()).ok()
    }

    // Sem disco no navegador (o `metadata` sempre falharia); e o `SystemTime`
    // do `std` nem é o mesmo tipo do `iced::time` lá.
    #[cfg(target_arch = "wasm32")]
    fn modified(&self, _path: &str) -> Option<SystemTime> {
        None
    }
}

/// Assets embutidos no binário em tempo de compilação — o que o alvo web
/// precisa, porque o navegador não tem disco para o [`DiskAssets`] ler. Serve
/// igual para um binário nativo standalone.
///
/// Monte com [`embed_assets!`](crate::embed_assets), que chama `include_bytes!`
/// para cada caminho e guarda o mesmo texto de caminho que o markup usa: o
/// `Template::File("examples/app/app.gv")` e o `link(href = "examples/app/app.gss")`
/// acham seus arquivos sem mudar uma letra.
///
/// Um arquivo que ficou fora da lista é um erro de leitura igual ao de um
/// arquivo que falta no disco — o registro do componente diz qual.
/// [`modified`](AssetSource::modified) é sempre `None`: sem hot-reload.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedAssets {
    arquivos: &'static [(&'static str, &'static [u8])],
}

impl EmbeddedAssets {
    /// Prefira [`embed_assets!`](crate::embed_assets); este construtor é para
    /// quem já tem a tabela montada de outro jeito (um `build.rs`, por exemplo).
    pub const fn new(arquivos: &'static [(&'static str, &'static [u8])]) -> Self {
        Self { arquivos }
    }

    /// Compara pela chave normalizada, para `./a/b.gv` e `a/x/../b.gv` acharem
    /// o `a/b.gv` embutido — as mesmas grafias que chegam de um `href` relativo.
    fn buscar(&self, path: &str) -> Option<&'static [u8]> {
        let chave = normalize_key(std::path::Path::new(path));
        self.arquivos
            .iter()
            .find(|(caminho, _)| normalize_key(std::path::Path::new(caminho)) == chave)
            .map(|(_, bytes)| *bytes)
    }

    fn faltando(path: &str) -> std::io::Error {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("'{path}' não está entre os assets embutidos (faltou no embed_assets!?)"),
        )
    }
}

impl AssetSource for EmbeddedAssets {
    fn read_bytes(&self, path: &str) -> std::io::Result<Cow<'static, [u8]>> {
        self.buscar(path)
            .map(Cow::Borrowed)
            .ok_or_else(|| Self::faltando(path))
    }

    fn read_to_string(&self, path: &str) -> std::io::Result<Cow<'static, str>> {
        let bytes = self.buscar(path).ok_or_else(|| Self::faltando(path))?;
        std::str::from_utf8(bytes)
            .map(Cow::Borrowed)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    fn exists(&self, path: &str) -> bool {
        self.buscar(path).is_some()
    }

    fn list(&self, dir: &str) -> Vec<String> {
        let dir = normalize_key(std::path::Path::new(dir));
        self.arquivos
            .iter()
            .filter_map(|(caminho, _)| {
                let chave = normalize_key(std::path::Path::new(caminho));
                let (pasta, nome) = chave.rsplit_once('/').unwrap_or(("", &chave));
                (pasta == dir).then(|| nome.to_string())
            })
            .collect()
    }

    fn modified(&self, _path: &str) -> Option<SystemTime> {
        None
    }

    fn supports_reload(&self) -> bool {
        false
    }
}

/// Monta um [`EmbeddedAssets`] a partir de caminhos relativos à raiz do crate
/// que chama a macro (`CARGO_MANIFEST_DIR`), que é de onde o `cargo run` resolve
/// os mesmos caminhos no disco.
///
/// ```ignore
/// GlacierDaemon::new().assets(std::sync::Arc::new(glacier_ui::embed_assets![
///     "views/app.gv",
///     "views/app.gss",
/// ]))
/// ```
#[macro_export]
macro_rules! embed_assets {
    ($($caminho:literal),* $(,)?) => {
        $crate::EmbeddedAssets::new(&[
            $((
                $caminho,
                include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $caminho)) as &'static [u8],
            )),*
        ])
    };
}

/// Um [`AssetSource`] que serve **pastas inteiras** embutidas, cada uma sob um
/// prefixo lógico (`"views/"`, `"assets/icons/"`…). Monte com
/// [`embed_dirs!`](crate::embed_dirs). Onde [`EmbeddedAssets`] lista arquivo por
/// arquivo, este varre a pasta na compilação — é o que um app com centenas de
/// templates/ícones precisa. Sem hot-reload.
#[derive(Debug)]
pub struct EmbeddedDirs {
    rotas: Vec<(&'static str, &'static include_dir::Dir<'static>)>,
}

impl EmbeddedDirs {
    /// Prefira [`embed_dirs!`](crate::embed_dirs). A ordem das rotas é a de busca.
    pub fn new(rotas: Vec<(&'static str, &'static include_dir::Dir<'static>)>) -> Self {
        Self { rotas }
    }

    fn buscar(&self, path: &str) -> Option<&'static include_dir::File<'static>> {
        let chave = normalize_key(std::path::Path::new(path));
        self.rotas.iter().find_map(|(prefixo, dir)| {
            chave
                .strip_prefix(prefixo.trim_start_matches("./"))
                .and_then(|resto| dir.get_file(resto))
        })
    }

    fn faltando(path: &str) -> std::io::Error {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("asset embutido não encontrado: {path}"),
        )
    }
}

impl AssetSource for EmbeddedDirs {
    fn read_bytes(&self, path: &str) -> std::io::Result<Cow<'static, [u8]>> {
        self.buscar(path)
            .map(|f| Cow::Borrowed(f.contents()))
            .ok_or_else(|| Self::faltando(path))
    }

    fn read_to_string(&self, path: &str) -> std::io::Result<Cow<'static, str>> {
        let file = self.buscar(path).ok_or_else(|| Self::faltando(path))?;
        file.contents_utf8().map(Cow::Borrowed).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("asset embutido não é UTF-8 válido: {path}"),
            )
        })
    }

    fn exists(&self, path: &str) -> bool {
        self.buscar(path).is_some()
    }

    fn list(&self, dir: &str) -> Vec<String> {
        let chave = format!("{}/", normalize_key(std::path::Path::new(dir)));
        self.rotas
            .iter()
            .filter_map(|(prefixo, raiz)| {
                let resto = chave.strip_prefix(prefixo.trim_start_matches("./"))?;
                match resto.trim_end_matches('/') {
                    "" => Some(*raiz),
                    sub => raiz.get_dir(sub),
                }
            })
            .flat_map(|d| d.files())
            .filter_map(|f| Some(f.path().file_name()?.to_str()?.to_string()))
            .collect()
    }

    fn modified(&self, _path: &str) -> Option<SystemTime> {
        None
    }

    fn supports_reload(&self) -> bool {
        false
    }
}

/// Monta um [`EmbeddedDirs`]: `prefixo_lógico => pasta`. O caminho da pasta
/// aceita `$CARGO_MANIFEST_DIR` e `$OUT_DIR` (o `include_dir!` expande).
///
/// ```ignore
/// GlacierDaemon::new().assets(std::sync::Arc::new(glacier_ui::embed_dirs! {
///     "views/"        => "$CARGO_MANIFEST_DIR/views",
///     "assets/icons/" => "$CARGO_MANIFEST_DIR/assets/icons",
/// }))
/// ```
#[macro_export]
macro_rules! embed_dirs {
    ($($prefixo:literal => $pasta:tt),* $(,)?) => {
        $crate::EmbeddedDirs::new(::std::vec![
            $((
                $prefixo,
                {
                    // O `include_dir!` expande para caminhos `include_dir::…`: o `use`
                    // os resolve no crate do app sem ele declarar a dependência.
                    #[allow(unused_imports)]
                    use $crate::include_dir;
                    static DIR: include_dir::Dir<'static> = include_dir::include_dir!($pasta);
                    &DIR
                },
            )),*
        ])
    };
}

/// Acha a pasta de assets de um app em **debug** (o release embute) e entra
/// nela com `chdir`, para os caminhos relativos (`views/app.gv`…) resolverem.
/// Ordem: a variável `env_var`; o diretório do executável; o diretório atual
/// (já serve: não muda nada); `system_prefix` (ex.: `/usr/share/meuapp`, do
/// `.deb`). Uma pasta só vale se contém `marker` (ex.: `views/app.gv`).
pub fn locate_assets_and_chdir(marker: &str, env_var: &str, system_prefix: Option<&str>) {
    let has = |base: &std::path::Path| base.join(marker).is_file();
    let found = (|| {
        if let Ok(dir) = std::env::var(env_var) {
            let p = std::path::PathBuf::from(dir);
            if has(&p) {
                return Some(p);
            }
        }
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
            && has(dir)
        {
            return Some(dir.to_path_buf());
        }
        if let Ok(cwd) = std::env::current_dir()
            && has(&cwd)
        {
            return None;
        }
        system_prefix
            .map(std::path::PathBuf::from)
            .filter(|p| has(p))
    })();
    if let Some(base) = found
        && let Err(e) = std::env::set_current_dir(&base)
    {
        eprintln!("assets: falha ao entrar em {}: {e}", base.display());
    }
}

/// Colapsa `.`/`..` **lexicalmente** e unifica separadores em `/`, produzindo
/// uma chave estável de identidade sem tocar o filesystem. Usado tanto pelo
/// cache de `require` (deste módulo) quanto por
/// [`GlacierUI::resolve_import_href`](crate::GlacierUI::resolve_import_href)
/// (`href` de `link(rel = import)` relativo ao arquivo importador — mesma
/// ideia de resolução, fora do universo Luau).
///
/// Antes o cache de `require` usava [`Path::canonicalize`], que exige o arquivo
/// existir no disco; com uma fonte de assets embutida não há disco, então a
/// identidade tem de ser derivada só do texto do caminho. Preserva uma `/`
/// inicial (caminho absoluto vindo de `GLACIER_LUAU_PATH`).
pub(crate) fn normalize_key(path: &std::path::Path) -> String {
    use std::path::Component;
    let mut absolute = false;
    let mut parts: Vec<String> = Vec::new();
    for comp in path.components() {
        match comp {
            Component::RootDir => absolute = true,
            Component::Prefix(p) => parts.push(p.as_os_str().to_string_lossy().into_owned()),
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(parts.last().map(String::as_str), Some(s) if s != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..".into());
                }
            }
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static ARQUIVOS: &[(&str, &[u8])] = &[
        ("views/app.gv", b"<screen/>"),
        ("views/binario.png", &[0xff, 0xfe]),
    ];

    #[test]
    fn acha_o_arquivo_pelas_grafias_de_um_href_relativo() {
        let assets = EmbeddedAssets::new(ARQUIVOS);
        for grafia in ["views/app.gv", "./views/app.gv", "views/outra/../app.gv"] {
            assert_eq!(
                assets.read_to_string(grafia).unwrap(),
                "<screen/>",
                "{grafia}"
            );
            assert!(assets.exists(grafia), "{grafia}");
        }
    }

    #[test]
    fn lista_so_os_arquivos_da_propria_pasta() {
        static A: &[(&str, &[u8])] = &[
            ("l/pt.json", b"{}"),
            ("./l/en.json", b"{}"),
            ("l/sub/x.json", b"{}"),
            ("l2/y.json", b"{}"),
        ];
        assert_eq!(EmbeddedAssets::new(A).list("./l"), ["pt.json", "en.json"]);

        let dirs = crate::embed_dirs! {
            "libs/" => "$CARGO_MANIFEST_DIR/examples/biblioteca/libs",
        };
        let ordena = |mut v: Vec<String>| {
            v.sort();
            v
        };
        let pasta = "libs/ui-kit/locales";
        assert_eq!(ordena(dirs.list(pasta)), ["en.json", "pt-BR.json"]);
        assert_eq!(
            ordena(DiskAssets.list("examples/biblioteca/libs/ui-kit/locales")),
            ["en.json", "pt-BR.json"]
        );
        assert!(dirs.list("libs/nada").is_empty());
    }

    #[test]
    fn arquivo_fora_da_lista_e_not_found_com_o_caminho_na_mensagem() {
        let erro = EmbeddedAssets::new(ARQUIVOS)
            .read_to_string("views/falta.gss")
            .unwrap_err();
        assert_eq!(erro.kind(), std::io::ErrorKind::NotFound);
        assert!(erro.to_string().contains("views/falta.gss"), "{erro}");
    }

    #[test]
    fn binario_nao_utf8_le_como_bytes_e_falha_como_texto() {
        let assets = EmbeddedAssets::new(ARQUIVOS);
        assert_eq!(
            &*assets.read_bytes("views/binario.png").unwrap(),
            &[0xff, 0xfe]
        );
        assert_eq!(
            assets
                .read_to_string("views/binario.png")
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn embutido_nunca_recarrega() {
        let assets = EmbeddedAssets::new(ARQUIVOS);
        assert!(assets.modified("views/app.gv").is_none());
        assert!(!assets.supports_reload());
    }

    #[test]
    fn embed_dirs_serve_a_pasta_inteira_sob_o_prefixo() {
        let assets = crate::embed_dirs! {
            "gv/" => "$CARGO_MANIFEST_DIR/examples/web_contador",
        };
        assert!(assets.exists("gv/app.gv"));
        assert!(assets.exists("./gv/x/../app.gv"));
        assert!(
            assets
                .read_to_string("gv/app.gv")
                .unwrap()
                .contains("screen(")
        );
        assert!(!assets.exists("outro/app.gv"));
        assert_eq!(
            assets.read_to_string("gv/nao_existe").unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        assert!(!assets.supports_reload());
    }

    #[test]
    fn a_macro_embute_pelo_caminho_relativo_ao_crate() {
        let assets = crate::embed_assets!["examples/web_contador/app.gv"];
        let gv = assets
            .read_to_string("examples/web_contador/app.gv")
            .unwrap();
        assert!(gv.contains("screen("), "{gv}");
    }
}
