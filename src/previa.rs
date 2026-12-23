//! `glacier preview`: desenha um `.gv` num PNG, com as folhas, o tema, as fontes e as
//! bibliotecas do app, sem abrir janela. Ver `docs/arquivados/PLANO_PREVIA.md`.
//!
//! Roda **dentro do app**, como o `glacier check`: o CLI faz `cargo run` com
//! [`ENV_PREVIEW`], e o [`crate::GlacierDaemon::run`] atende aqui em vez de abrir a
//! janela. Os scripts do app **não** rodam, a menos de [`Pedido::rodar`]: uma prévia
//! refeita a cada salvamento não pode conectar num servidor nem gravar arquivo.

mod arvore;
use arvore::{No, Tela};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use serde_json::{Map, Value};

use crate::captura::Captura;
use crate::ctx_types::Tag;
use crate::parser::NodeType;
use crate::{AssetSource, GlacierUI, Point, Size, gv, i18n, parse_markup};

/// `glacier preview`: o `.gv` a desenhar (caminho absoluto).
pub const ENV_PREVIEW: &str = "GLACIER_PREVIEW";
/// O PNG de saída.
pub const ENV_SAIDA: &str = "GLACIER_PREVIEW_OUT";
/// `glacier tree`: `texto` ou `json`. Escreve a árvore no `stdout`, no lugar do PNG.
pub const ENV_ARVORE: &str = "GLACIER_TREE";
/// As opções da linha de comando, um objeto JSON no formato do `.preview.json`
/// mais `scale`, `cursor`, `screen`, `theme`, `locale`, `run` e, para uma imagem por
/// combinação, `sizes` e `locales`.
pub const ENV_OPCOES: &str = "GLACIER_PREVIEW_OPTIONS";

/// Sem `size` em lugar nenhum.
const TAMANHO_PADRAO: Size = Size::new(800.0, 600.0);
/// Maior lado da imagem, em pixels físicos: acima disso é engano, e a memória some.
const LADO_MAXIMO: f32 = 8192.0;
/// A tela de uma linha que usa o componente pedido.
const TELA: &str = "__previa";

/// O que desenhar. Vem do `<arquivo>.preview.json` e, por cima, da linha de comando.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Pedido {
    pub tamanho: Option<Size>,
    pub escala: Option<f32>,
    pub cursor: Option<Point>,
    pub tela: Option<String>,
    pub props: Map<String, Value>,
    pub ctx: Map<String, Value>,
    pub estado: Map<String, Value>,
    pub tema: Option<String>,
    pub locale: Option<String>,
    pub rodar: bool,
    pub tamanhos: Vec<Size>,
    pub locales: Vec<String>,
}

impl Pedido {
    /// Aplica um objeto JSON por cima do que já há. Campo desconhecido é erro: um
    /// `"prop"` no lugar de `"props"` ignorado seria uma prévia vazia sem motivo.
    pub fn aplica(&mut self, json: &str) -> Result<(), String> {
        let v: Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let Value::Object(campos) = v else {
            return Err("esperava um objeto JSON".into());
        };
        for (nome, v) in campos {
            match nome.as_str() {
                "size" => {
                    let (l, a) = par(&v).ok_or("`size` é [largura, altura]")?;
                    self.tamanho = Some(Size::new(l, a));
                }
                "sizes" => {
                    let pares = v.as_array().map(|l| l.iter().map(par).collect());
                    let pares: Option<Vec<_>> = pares.flatten();
                    self.tamanhos = pares
                        .ok_or("`sizes` é uma lista de [largura, altura]")?
                        .into_iter()
                        .map(|(l, a)| Size::new(l, a))
                        .collect();
                }
                "locales" => {
                    self.locales =
                        serde_json::from_value(v).map_err(|_| "`locales` é uma lista de textos")?;
                }
                "cursor" => {
                    let (x, y) = par(&v).ok_or("`cursor` é [x, y]")?;
                    self.cursor = Some(Point::new(x, y));
                }
                "scale" => {
                    self.escala = Some(v.as_f64().ok_or("`scale` é um número")? as f32);
                }
                "screen" => self.tela = Some(texto(&nome, v)?),
                "theme" => self.tema = Some(texto(&nome, v)?),
                "locale" => self.locale = Some(texto(&nome, v)?),
                "run" => self.rodar = v.as_bool().ok_or("`run` é true ou false")?,
                "props" => self.props.extend(objeto(&nome, v)?),
                "ctx" => self.ctx.extend(objeto(&nome, v)?),
                "state" => self.estado.extend(objeto(&nome, v)?),
                _ => {
                    return Err(format!(
                        "campo desconhecido: `{nome}` (há size, scale, cursor, screen, props, \
                         ctx, state, theme, locale, run, sizes e locales)"
                    ));
                }
            }
        }
        Ok(())
    }

    /// Um pedido por combinação de tamanho e idioma, com o pedaço do nome do arquivo que
    /// a distingue (`.360x640.pt-BR`; vazio quando é uma imagem só).
    fn combinacoes(&self) -> Vec<(String, Pedido)> {
        let tamanhos: Vec<Option<Size>> = match self.tamanhos.as_slice() {
            [] => vec![None],
            l => l.iter().copied().map(Some).collect(),
        };
        let locales: Vec<Option<&String>> = match self.locales.as_slice() {
            [] => vec![None],
            l => l.iter().map(Some).collect(),
        };
        let mut out = Vec::new();
        for t in &tamanhos {
            for l in &locales {
                let mut p = self.clone();
                let mut sufixo = String::new();
                if let Some(t) = t {
                    sufixo.push_str(&format!(".{}x{}", t.width, t.height));
                    p.tamanho = Some(*t);
                }
                if let Some(l) = l {
                    sufixo.push_str(&format!(".{l}"));
                    p.locale = Some((*l).clone());
                }
                out.push((sufixo, p));
            }
        }
        out
    }
}

/// `cartao.png` com `.360x640` → `cartao.360x640.png`.
fn com_sufixo(saida: &Path, sufixo: &str) -> PathBuf {
    if sufixo.is_empty() {
        return saida.to_path_buf();
    }
    let nome = saida.file_stem().unwrap_or_default().to_string_lossy();
    let ext = saida.extension().unwrap_or("png".as_ref());
    saida.with_file_name(format!("{nome}{sufixo}.{}", ext.to_string_lossy()))
}

fn par(v: &Value) -> Option<(f32, f32)> {
    match v.as_array()?.as_slice() {
        [a, b] => Some((a.as_f64()? as f32, b.as_f64()? as f32)),
        _ => None,
    }
}

fn texto(nome: &str, v: Value) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s),
        _ => Err(format!("`{nome}` é um texto")),
    }
}

fn objeto(nome: &str, v: Value) -> Result<Map<String, Value>, String> {
    match v {
        Value::Object(m) => Ok(m),
        _ => Err(format!("`{nome}` é um objeto")),
    }
}

/// O `.main(…)` do daemon.
type Gancho = Rc<dyn Fn(&mut GlacierUI)>;

/// O que o daemon sabe do app e a prévia usa.
pub(crate) struct App {
    /// O template principal, quando ele é um arquivo.
    pub principal: Option<String>,
    /// O `.main(…)`: código do app, só com `run`.
    pub gancho: Option<Gancho>,
    pub estilo: Option<crate::style::Style>,
    pub assets: Arc<dyn AssetSource>,
}

/// O arquivo dos dados de exemplo: `stat_card.gv` → `stat_card.preview.json`.
fn arquivo_de_exemplo(gv: &Path) -> PathBuf {
    gv.with_extension("preview.json")
}

/// `GLACIER_PREVIEW=arquivo.gv`: desenha e devolve o código de saída do processo.
pub(crate) fn run_from_env(app: impl FnOnce() -> App) -> Option<i32> {
    let arquivo = std::env::var(ENV_PREVIEW).ok()?;
    let comando = match std::env::var_os(ENV_ARVORE) {
        Some(_) => "glacier tree",
        None => "glacier preview",
    };
    match atende(&arquivo, app) {
        Ok(linha) => {
            println!("{linha}");
            Some(0)
        }
        Err(e) => {
            eprintln!("{comando}: {e}");
            Some(1)
        }
    }
}

fn atende(arquivo: &str, app: impl FnOnce() -> App) -> Result<String, String> {
    let mut pedido = Pedido::default();
    let exemplo = arquivo_de_exemplo(Path::new(arquivo));
    if exemplo.is_file() {
        std::fs::read_to_string(&exemplo)
            .map_err(|e| e.to_string())
            .and_then(|json| pedido.aplica(&json))
            .map_err(|e| format!("{}: {e}", exemplo.display()))?;
    }
    if let Ok(json) = std::env::var(ENV_OPCOES) {
        pedido.aplica(&json)?;
    }

    let app = app();
    let arquivo = relativo_a_pasta_atual(arquivo);
    if let Ok(formato) = std::env::var(ENV_ARVORE) {
        return arvore(&app, &arquivo, &pedido, formato == "json");
    }
    let saida = std::env::var(ENV_SAIDA).map_err(|_| format!("falta {ENV_SAIDA}"))?;
    let mut linhas = Vec::new();
    for (sufixo, pedido) in pedido.combinacoes() {
        let saida = com_sufixo(Path::new(&saida), &sufixo);
        let captura = desenha(&app, &arquivo, &pedido)?;
        let png = captura.png().map_err(|e| e.to_string())?;
        grava(&saida, &png).map_err(|e| format!("{}: {e}", saida.display()))?;
        linhas.push(format!(
            "{}: {}x{}",
            saida.display(),
            captura.largura,
            captura.altura
        ));
    }
    Ok(linhas.join("\n"))
}

/// O `glacier tree`: a árvore semântica de cada combinação do pedido.
fn arvore(app: &App, arquivo: &str, pedido: &Pedido, json: bool) -> Result<String, String> {
    let mut telas = Vec::new();
    for (_, pedido) in pedido.combinacoes() {
        telas.push(tela_semantica(app, arquivo, &pedido)?);
    }
    if json {
        let telas: Vec<Value> = telas.iter().map(Tela::json).collect();
        return Ok(Value::from(telas).to_string());
    }
    let telas: Vec<String> = telas.iter().map(Tela::to_string).collect();
    Ok(telas.join("\n\n"))
}

fn tela_semantica(app: &App, arquivo: &str, pedido: &Pedido) -> Result<Tela, String> {
    let mut p = prepara(app, arquivo, pedido)?;
    p.ui.set_viewport(p.tamanho.width, p.tamanho.height);
    let sem_area =
        p.ui.layout_collapses(&p.tela, p.tamanho)
            .map_err(|e| e.to_string())?;
    let ctx = &p.ui.context_data;
    let raiz =
        p.ui.evaluated_templates
            .get(&p.tela)
            .ok_or("a tela não foi avaliada")?;
    let nos = crate::a11y::percorre(raiz, &|k| ctx.get(k).cloned());
    Ok(Tela {
        arquivo: arquivo.to_string(),
        tamanho: p.tamanho,
        locale: pedido.locale.clone(),
        nos: nos.iter().map(No::de).collect(),
        sem_area,
    })
}

/// Grava ao lado e renomeia: quem olha o arquivo (o editor) nunca lê metade.
fn grava(saida: &Path, png: &[u8]) -> std::io::Result<()> {
    if let Some(pasta) = saida.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let mut temporario = saida.as_os_str().to_owned();
    temporario.push(format!(".{}", std::process::id()));
    std::fs::write(&temporario, png)?;
    std::fs::rename(&temporario, saida)
}

/// O motor reconhece um arquivo de biblioteca pelo começo do caminho
/// (`.glacier/libs/…`), que é relativo à raiz do projeto.
fn relativo_a_pasta_atual(arquivo: &str) -> String {
    let relativo = || {
        let abs = Path::new(arquivo).canonicalize().ok()?;
        let raiz = std::env::current_dir().ok()?.canonicalize().ok()?;
        Some(abs.strip_prefix(raiz).ok()?.to_string_lossy().into_owned())
    };
    relativo().unwrap_or_else(|| arquivo.to_string())
}

/// Um app montado com o que o pedido descreve, pronto para desenhar ou medir.
struct Preparada {
    ui: GlacierUI,
    tela: String,
    tamanho: Size,
    /// O `storage` de quem usa o app não é lugar de prévia escrever.
    _pasta: Option<StorageTemporario>,
}

/// Monta um motor com o que é do app, registra `arquivo` e o desenha.
pub(crate) fn desenha(app: &App, arquivo: &str, pedido: &Pedido) -> Result<Captura, String> {
    let mut p = prepara(app, arquivo, pedido)?;
    let tamanho = p.tamanho;
    let escala = pedido.escala.unwrap_or(1.0);
    let cabe = |lado: f32| (1.0..=LADO_MAXIMO).contains(&(lado * escala));
    if !(cabe(tamanho.width) && cabe(tamanho.height)) {
        return Err(format!(
            "{}x{} na escala {escala} não dá uma imagem de 1 a {LADO_MAXIMO} pixels de lado",
            tamanho.width, tamanho.height
        ));
    }
    p.ui.screenshot(&p.tela, tamanho, escala, pedido.cursor)
        .map_err(|e| e.to_string())
}

fn prepara(app: &App, arquivo: &str, pedido: &Pedido) -> Result<Preparada, String> {
    let mut ui = GlacierUI::new().with_asset_source(app.assets.clone());
    ui.sem_codigo = !pedido.rodar;
    let _pasta = pedido.rodar.then(StorageTemporario::novo);
    if let Some(estilo) = &app.estilo {
        ui.set_style(estilo).map_err(|e| e.to_string())?;
    }
    match pedido.tema.as_deref() {
        None => {}
        Some("light") => ui.set_system_appearance(crate::widget::SystemAppearance::Light),
        Some("dark") => ui.set_system_appearance(crate::widget::SystemAppearance::Dark),
        Some(outro) => return Err(format!("tema desconhecido: `{outro}` (light ou dark)")),
    }
    semeia(&mut ui, "", &pedido.ctx);

    let tela = monta(&mut ui, app, arquivo, pedido)?;

    let tamanho = pedido
        .tamanho
        .or_else(|| {
            let tamanho = |m: &crate::parser::ScreenMeta| m.effective_size();
            // O `size` do app é da janela inteira, não de um componente solto.
            let (l, a) = ui.current_screen_meta().and_then(tamanho).or_else(|| {
                let janela = (tela != TELA).then(|| ui.app_window()).flatten()?;
                tamanho(janela)
            })?;
            Some(Size::new(l, a))
        })
        .unwrap_or(TAMANHO_PADRAO);
    Ok(Preparada {
        ui,
        tela,
        tamanho,
        _pasta,
    })
}

/// Um componente escrito em Rust só existe depois que o `.main(…)` do app o registra.
fn explica(e: crate::GlacierError, rodou: bool) -> String {
    match e {
        crate::GlacierError::UnknownComponent(_) if !rodou => {
            format!("{e}\n  (se ele é registrado em Rust, use `--run`)")
        }
        _ => e.to_string(),
    }
}

/// Registra o app e o arquivo; devolve o nome da tela a desenhar.
fn monta(ui: &mut GlacierUI, app: &App, arquivo: &str, pedido: &Pedido) -> Result<String, String> {
    let e_app = ui.is_app_file(arquivo);
    if !e_app {
        if let Some(principal) = &app.principal
            && app.assets.exists(principal)
            && let Err(e) = ui.registra_globais(principal)
        {
            eprintln!("glacier preview: {principal}: {e}");
        }
        if pedido.tela.is_some() {
            return Err(format!("`--screen` é para um app(...), e {arquivo} não é"));
        }
    }
    if pedido.rodar
        && let Some(gancho) = &app.gancho
    {
        gancho(ui);
    }

    let tela = if e_app {
        if !pedido.props.is_empty() || !pedido.estado.is_empty() {
            return Err("`props` e `state` são de um componente, não de um app(...)".into());
        }
        match &pedido.tela {
            Some(tela) => {
                ui.register_app_screen(arquivo, tela)
                    .map_err(|e| explica(e, pedido.rodar))?;
            }
            None => ui
                .register_app(arquivo)
                .map_err(|e| explica(e, pedido.rodar))?,
        }
        ui.current_screen()
            .map(str::to_string)
            .ok_or("o app não declara nenhuma tela")?
    } else {
        registra_arquivo(ui, arquivo, pedido)?
    };

    if let Some(locale) = &pedido.locale
        && i18n::set_active(locale).is_none()
    {
        return Err(format!(
            "sem tradução para `{locale}` (há: {})",
            i18n::available().join(", ")
        ));
    }
    if let Some(locale) = i18n::active()
        && pedido.locale.is_some()
    {
        ui.define_data(i18n::CHAVE_LOCALE, &locale);
    }
    ui.set_initial_screen(&tela);
    // De novo: com `run`, o `init` pode ter escrito por cima do exemplo.
    semeia(ui, "", &pedido.ctx);
    ui.reevaluate_all().map_err(|e| explica(e, pedido.rodar))?;
    if !pedido.estado.is_empty() {
        semeia_estado(ui, &tela, &pedido.estado)?;
        ui.reevaluate_all().map_err(|e| explica(e, pedido.rodar))?;
    }
    Ok(tela)
}

/// Um `.gv` que não é o app: uma tela entra como está; um componente, dentro de uma
/// tela de uma linha que o usa, para as props passarem pelo contrato dele.
fn registra_arquivo(ui: &mut GlacierUI, arquivo: &str, pedido: &Pedido) -> Result<String, String> {
    let mut nome = nome_de_componente(arquivo);
    if ui.is_registered(&nome) {
        nome.push_str("Previa");
    }
    ui.register_component(&nome, arquivo)
        .map_err(|e| explica(e, pedido.rodar))?;
    let e_tela = ui.parsed(&nome).is_some_and(|n| {
        n.children
            .iter()
            .any(|c| matches!(c.kind, NodeType::Screen(_)))
    });
    if e_tela {
        if !pedido.props.is_empty() || !pedido.estado.is_empty() {
            return Err("`props` e `state` são de um componente, e o arquivo é uma tela".into());
        }
        return Ok(nome);
    }

    let mut args = Vec::new();
    for (i, prop) in pedido.props.keys().enumerate() {
        let valido = prop.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && prop.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !valido {
            return Err(format!("nome de prop inválido: `{prop}`"));
        }
        // Por uma chave, e não pelo valor escrito: um texto com aspas ou `@` não
        // precisa de escape, e o tipo do JSON chega à prop.
        args.push(format!("{prop} = @{TELA}_{i}"));
    }
    for (i, v) in pedido.props.values().enumerate() {
        poe(ui, format!("{TELA}_{i}"), v);
    }
    let gv = format!("component {{\n  {nome}({})\n}}\n", args.join(", "));
    ui.registra_inline(TELA, &gv)
        .map_err(|e| explica(e, pedido.rodar))?;
    Ok(TELA.to_string())
}

fn semeia(ui: &mut GlacierUI, prefixo: &str, valores: &Map<String, Value>) {
    for (k, v) in valores {
        poe(ui, format!("{prefixo}{k}"), v);
    }
}

/// Grava `v` no contexto com o tipo dele.
fn poe(ui: &mut GlacierUI, chave: String, v: &Value) {
    let (texto, tag) = match v {
        Value::String(s) => (s.clone(), None),
        Value::Bool(b) => (b.to_string(), Some(Tag::Bool)),
        Value::Number(n) => (n.to_string(), Some(Tag::Number)),
        _ => (v.to_string(), Some(Tag::Json)),
    };
    ui.context_data.insert_tagged(chave, texto, tag);
}

/// O `state` é da **instância**, cuja chave só a avaliação conhece.
fn semeia_estado(
    ui: &mut GlacierUI,
    tela: &str,
    estado: &Map<String, Value>,
) -> Result<(), String> {
    // Uma subárvore reaproveitada do cache não diria as instâncias que contém.
    ui.eval_cache = Default::default();
    let (r, instancias) = crate::eval::coletando_estados(|| ui.evaluate_into_cache(tela));
    r.map_err(|e| e.to_string())?;
    let Some((inst, campos)) = instancias.into_iter().next() else {
        return Err("o componente não tem `state` nem ViewModel".into());
    };
    if let Some(errado) = estado.keys().find(|k| !campos.contains(k)) {
        return Err(format!(
            "o estado do componente não tem `{errado}` (tem: {})",
            campos.join(", ")
        ));
    }
    semeia(ui, &format!("{}{inst}.", gv::PREFIXO_ESTADO), estado);
    Ok(())
}

/// `stat_card.gv` → `StatCard`: em `CamelCase` a tag é sempre de um componente.
fn nome_de_componente(arquivo: &str) -> String {
    let base = Path::new(arquivo).file_name().unwrap_or_default();
    let base = base.to_string_lossy();
    let base = base.strip_suffix(".gv").unwrap_or(&base);
    let base = base.strip_suffix(".component").unwrap_or(base);
    let nome: String = base
        .split(|c: char| !c.is_ascii_alphanumeric())
        .flat_map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|i| i.to_ascii_uppercase())
                .into_iter()
                .chain(c)
        })
        .collect();
    if nome.starts_with(|c: char| c.is_ascii_uppercase()) {
        nome
    } else {
        format!("Previa{nome}")
    }
}

/// As fontes do app para o renderizador de software, que não passa pelo iced.
pub(crate) fn carrega_fontes(fontes: &[&'static [u8]]) {
    if let Ok(mut sistema) = iced::advanced::graphics::text::font_system().write() {
        for bytes in fontes {
            sistema.load_font(Cow::Borrowed(bytes));
        }
    }
}

/// O `storage` do processo numa pasta temporária enquanto existir.
struct StorageTemporario(PathBuf);

impl StorageTemporario {
    fn novo() -> Self {
        let pasta = std::env::temp_dir().join(format!("glacier-preview-{}", std::process::id()));
        crate::luau::set_test_storage(Some(pasta.clone()));
        Self(pasta)
    }
}

impl Drop for StorageTemporario {
    fn drop(&mut self) {
        crate::luau::set_test_storage(None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl GlacierUI {
    /// Só o que o template principal declara para o app inteiro (folhas, tema,
    /// imports, traduções), sem tela nenhuma. Um principal que é uma tela, e não um
    /// `app(...)`, é registrado: as folhas dele também são globais.
    fn registra_globais(&mut self, path: &str) -> crate::Result<()> {
        if self.is_app_file(path) {
            self.carrega_globais(path, true).map(|_| ())
        } else {
            self.register_component_inner("__principal", path)
        }
    }

    /// Registra um template escrito em Rust, sem arquivo.
    pub(crate) fn registra_inline(&mut self, name: &str, gv: &str) -> crate::Result<()> {
        let markup = gv::desugar_inline(gv).map_err(|e| e.in_component(name))?;
        let (ast, _) = parse_markup(None, &markup).map_err(|e| e.in_component(name))?;
        self.inputs.insert_template(name.to_string(), ast);
        if !self.sem_codigo {
            // A VM que atende os ViewModels da tela (ver `garante_vm_da_tela`).
            let vm =
                crate::luau::LuauComponent::from_markup_with("", name, name, self.assets.clone())?;
            self.install_component(name, Box::new(vm));
        }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::EmbeddedAssets;

    static ARQUIVOS: &[(&str, &[u8])] = &[
        (
            "views/app.gv",
            b"app(id = teste, size = [300, 200]) {
  resources { link(rel = stylesheet, href = \"views/app.gss\") }
  screen(name = inicio, initial = true) {
    resources { script \"\"\"
      function init() ctx.rodou = true end
    \"\"\" }
    column(class = caixa) { column(if = @rodou, class = azul) { } }
  }
  screen(name = outra) { column(class = azul) { } }
}",
        ),
        (
            "views/app.gss",
            b".caixa { width: 100; height: 100; background: #1F6FEB; }
.azul { width: 100; height: 100; background: #238636; }",
        ),
        (
            "views/selo.gv",
            b"component {
  props {
    prop(name = ligado, type = bool, default = false)
    prop(name = nome, type = string)
  }
  state { aberto = false }
  column {
    column(if = @ligado || @aberto, class = azul) { }
    column(if = !@ligado && !@aberto, class = caixa) { }
  }
}",
        ),
    ];

    const AZUL: [u8; 3] = [0x1F, 0x6F, 0xEB];
    const VERDE: [u8; 3] = [0x23, 0x86, 0x36];

    fn previa(arquivo: &str, json: &str) -> Result<Captura, String> {
        let app = App {
            principal: Some("views/app.gv".into()),
            gancho: None,
            estilo: None,
            assets: Arc::new(EmbeddedAssets::new(ARQUIVOS)),
        };
        let mut pedido = Pedido::default();
        pedido.aplica(json)?;
        desenha(&app, arquivo, &pedido)
    }

    #[track_caller]
    fn confere(c: &Captura, cor: [u8; 3]) {
        let p = c.pixel(20, 20).unwrap();
        assert!(
            p.iter().zip(cor).all(|(a, b)| a.abs_diff(b) <= 2),
            "{p:?}, esperava {cor:?}"
        );
    }

    #[test]
    fn a_folha_do_app_e_a_prop_chegam_ao_componente() {
        confere(
            &previa("views/selo.gv", r#"{"props": {"nome": "a \"b\" @c"}}"#).unwrap(),
            AZUL,
        );
        confere(
            &previa(
                "views/selo.gv",
                r#"{"props": {"nome": "x", "ligado": true}}"#,
            )
            .unwrap(),
            VERDE,
        );
    }

    #[test]
    fn o_state_do_exemplo_vale_para_a_instancia() {
        let json = r#"{"props": {"nome": "x"}, "state": {"aberto": true}}"#;
        confere(&previa("views/selo.gv", json).unwrap(), VERDE);
        let e = previa(
            "views/selo.gv",
            r#"{"props": {"nome": "x"}, "state": {"abeto": 1}}"#,
        );
        assert!(e.unwrap_err().contains("aberto"));
    }

    #[test]
    fn o_contrato_de_props_e_conferido() {
        assert!(previa("views/selo.gv", "{}").unwrap_err().contains("nome"));
        let e = previa(
            "views/selo.gv",
            r#"{"props": {"nome": "x", "lgado": true}}"#,
        );
        assert!(e.unwrap_err().contains("lgado"));
    }

    #[test]
    fn o_script_so_roda_quando_pedido() {
        confere(&previa("views/app.gv", "{}").unwrap(), AZUL);
        confere(&previa("views/app.gv", r#"{"run": true}"#).unwrap(), VERDE);
        confere(
            &previa("views/app.gv", r#"{"ctx": {"rodou": true}}"#).unwrap(),
            VERDE,
        );
    }

    #[test]
    fn a_matriz_da_uma_imagem_por_combinacao() {
        let mut p = Pedido::default();
        p.aplica(
            r#"{"size": [9, 9], "sizes": [[360, 640], [50, 40]], "locales": ["pt-BR", "en"]}"#,
        )
        .unwrap();
        let nomes: Vec<_> = p
            .combinacoes()
            .iter()
            .map(|(s, p)| {
                let t = p.tamanho.unwrap();
                assert!(s.contains(&format!("{}x{}", t.width, t.height)));
                assert!(s.ends_with(p.locale.as_deref().unwrap()));
                com_sufixo(Path::new("a/cartao.png"), s)
            })
            .collect();
        assert_eq!(nomes.len(), 4);
        assert_eq!(nomes[0], Path::new("a/cartao.360x640.pt-BR.png"));

        let uma = Pedido::default().combinacoes();
        assert_eq!(uma.len(), 1);
        assert_eq!(
            com_sufixo(Path::new("x.png"), &uma[0].0),
            Path::new("x.png")
        );
        assert!(Pedido::default().aplica(r#"{"sizes": [[1]]}"#).is_err());
    }

    #[test]
    fn a_arvore_diz_o_que_a_tela_oferece_e_o_que_sumiu() {
        static TELA: &[(&str, &[u8])] = &[(
            "views/t.gv",
            br#"component {
  props { prop(name = nome, type = string) }
  column {
    text("Ola, {nome}")
    button("Salvar", on_click = salvar(), disabled = true)
    button("+", class = mais, on_click = somar())
    button("x", hidden = true, on_click = nada())
    text("enfeite", aria_hidden = true)
    row(width = shrink) { column(width = fill) { text("sumiu", width = fill) } }
  }
}"#,
        )];
        let app = App {
            principal: None,
            gancho: None,
            estilo: None,
            assets: Arc::new(EmbeddedAssets::new(TELA)),
        };
        let mut p = Pedido::default();
        p.aplica(r#"{"size": [400, 300], "props": {"nome": "Ana"}}"#)
            .unwrap();
        let texto = arvore(&app, "views/t.gv", &p, false).unwrap();
        assert!(
            texto.starts_with("views/t.gv 400x300\n  text \"Ola, Ana\"\n"),
            "{texto}"
        );
        assert!(
            texto.contains("button \"Salvar\" desabilitado -> T::salvar"),
            "{texto}"
        );
        assert!(
            texto.contains("button \"+\" (sem nome) -> T::somar"),
            "{texto}"
        );
        assert!(texto.contains("<button.mais>"), "{texto}");
        assert!(
            !texto.contains("nada") && !texto.contains("enfeite"),
            "{texto}"
        );
        assert!(texto.contains("sem área"), "{texto}");

        let json = arvore(&app, "views/t.gv", &p, true).unwrap();
        let v: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v[0]["nos"][0]["nome"], "Ola, Ana");
        assert_eq!(v[0]["nos"][2]["sem_nome"], true);
        assert_eq!(v[0]["sem_area"].as_array().unwrap().len(), 1, "{json}");
    }

    #[test]
    fn o_tamanho_sai_do_pedido_da_tela_ou_do_app() {
        let lados = |c: Captura| (c.largura, c.altura);
        assert_eq!(lados(previa("views/app.gv", "{}").unwrap()), (300, 200));
        let outra = previa("views/app.gv", r#"{"screen": "outra", "scale": 2}"#).unwrap();
        assert_eq!(lados(outra), (600, 400));
        let pedida = previa("views/app.gv", r#"{"size": [50, 40]}"#).unwrap();
        assert_eq!(lados(pedida), (50, 40));
        assert!(previa("views/app.gv", r#"{"size": [99999, 40]}"#).is_err());
        assert!(previa("views/app.gv", r#"{"screen": "nenhuma"}"#).is_err());
    }

    #[test]
    fn campo_desconhecido_no_json_e_erro() {
        let e = Pedido::default().aplica(r#"{"prop": {}}"#).unwrap_err();
        assert!(e.contains("props"), "{e}");
    }

    #[test]
    fn o_nome_da_tag_sai_do_arquivo() {
        for (arquivo, nome) in [
            ("a/stat_card.gv", "StatCard"),
            ("stat-card.component.gv", "StatCard"),
            ("Selo.gv", "Selo"),
            ("2fatores.gv", "Previa2fatores"),
        ] {
            assert_eq!(nome_de_componente(arquivo), nome);
        }
    }
}
