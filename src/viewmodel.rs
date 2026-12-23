//! O ViewModel por componente: a fronteira entre o `.gv` e o `.vm.luau`.
//!
//! Existe por um motivo estreito. O `desugar` é texto-a-texto e não lê arquivo
//! nenhum, mas é ali que `::value = @domain` vira `__estado.{__inst}.domain` — e os
//! nomes desse estado moram no `.vm.luau`. Então este módulo lê o módulo pela
//! [`AssetSource`] e o avalia numa VM descartável só para devolver **nomes, padrões
//! e tipos**, e é com isso que [`crate::gv`] **materializa** o estado do ViewModel
//! como `prop(nome, default = …, type = …, estado)` no contrato do componente — o
//! mesmo formato que um `state { }` escrito no `.gv` produz.
//!
//! Materializar, e não dar ao ViewModel uma máquina de estado própria, é o que faz
//! a instância (`Comp@@<id>`), a camada de props, a assinatura do cache e o vínculo
//! do widget continuarem pelo caminho de sempre: o `eval` nunca vê a palavra
//! "viewmodel", vê `estado`. Ver `docs/PLANO_VIEWMODEL.md`, seção 0.1.
//!
//! O que este módulo **não** faz: executar comando nenhum. Carregar o módulo na VM
//! da tela e chamar o comando é do [`crate::luau`].

use crate::asset_source::AssetSource;
use crate::luau::LuauComponent;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Um campo do `state` do ViewModel: nome, padrão como texto e o nome do tipo — as
/// mesmas palavras (`string`|`number`|`bool`|`list`|`object`) que `tipo_do_valor`,
/// em [`crate::gv`], deduz de um `state { }` escrito no `.gv`.
#[derive(Debug, Clone)]
pub(crate) struct Campo {
    pub nome: String,
    pub default: String,
    pub tipo: String,
}

/// O que um `.vm.luau` declara, na parte que o motor precisa antes de haver Lua na
/// jogada: os nomes (para o dessugar materializar e para o `check` conferir) e o
/// caminho do módulo (para a VM da tela carregá-lo).
/// Um comando do ViewModel, na parte que o motor precisa ANTES de haver Lua: se ele
/// tem `can` (e portanto desabilita o botão sozinho e bloqueia o despacho) e se tem
/// `validate` (e portanto marca a tentativa e roda os validadores antes do `run`).
#[derive(Debug, Clone)]
pub(crate) struct Comando {
    pub nome: String,
    pub tem_can: bool,
    /// `true` para `validate = true`, ou a lista de campos em `validate = { … }`.
    pub valida: Valida,
}

/// Uma consulta de `queries`. O `run` e o `debounce` só interessam à VM da tela.
#[derive(Debug, Clone)]
pub(crate) struct Consulta {
    pub nome: String,
    /// O que refaz a consulta quando muda: campo do `state`, `computed` ou prop.
    pub chaves: Vec<String>,
}

/// O valor de uma consulta que ainda não começou — a mesma forma que o prelúdio grava.
pub(crate) const CONSULTA_INICIAL: &str = r#"{"error":"","refreshing":false,"status":"loading"}"#;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Valida {
    Nada,
    Tudo,
    Campos(Vec<String>),
}

impl Valida {
    pub fn sim(&self) -> bool {
        !matches!(self, Valida::Nada)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Declaracao {
    /// O `.vm.luau` já resolvido contra o arquivo que o declarou, na forma de
    /// chave do `AssetSource`.
    pub arquivo: String,
    /// O texto do módulo. Guarda-lo aqui é o que deixa a VM da tela carregar o
    /// ViewModel sem o `LuauComponent` conhecer o `AssetSource` — e o chunk é nomeado
    /// por este arquivo, que é o que faz um `require` relativo dele resolver no
    /// diretório certo.
    pub fonte: Arc<str>,
    pub estado: Vec<Campo>,
    pub derivados: Vec<String>,
    /// Os derivados que vêm de um `store`, com a chave de cada um: são os que aceitam
    /// vínculo de widget.
    pub chaves: Vec<(String, String)>,
    /// Os campos dos stores com o padrão e o tipo (o `glacier check --tipos` gera o
    /// tipo do `vm` com eles).
    pub campos_store: Vec<Campo>,
    pub validadores: Vec<String>,
    pub comandos: Vec<Comando>,
    /// As consultas assíncronas (`queries`).
    pub consultas: Vec<Consulta>,
    /// Nomes de prop que, mudando, devolvem o estado ao padrão.
    pub reset_on: Vec<String>,
    pub tem_init: bool,
    /// O módulo lê o `ctx` global em algum lugar fora de comentário. O rastreio de
    /// dependências só enxerga o que passa pelo `vm`; quem lê o global não pode ser
    /// pulado, porque a mudança dele é invisível ao motor. Ver `docs/PLANO_VIEWMODEL.md`.
    pub le_global: bool,
}

/// `true` se o texto usa o identificador `ctx` fora de comentário de linha. Conservador
/// de propósito: uma palavra `ctx` numa string também conta, e o custo é só perder o
/// atalho de pular passadas daquele ViewModel.
fn usa_ctx_global(fonte: &str) -> bool {
    fonte.lines().any(|linha| {
        let codigo = linha.split("--").next().unwrap_or("");
        let bytes = codigo.as_bytes();
        codigo.match_indices("ctx").any(|(i, _)| {
            let antes = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let fim = i + 3;
            let depois =
                fim >= bytes.len() || !(bytes[fim].is_ascii_alphanumeric() || bytes[fim] == b'_');
            antes && depois
        })
    })
}

impl Declaracao {
    pub fn e_comando(&self, nome: &str) -> bool {
        self.comandos.iter().any(|c| c.nome == nome)
    }

    pub fn comando(&self, nome: &str) -> Option<&Comando> {
        self.comandos.iter().find(|c| c.nome == nome)
    }

    pub fn e_derivado(&self, nome: &str) -> bool {
        self.derivados.iter().any(|d| d == nome)
    }

    pub fn e_consulta(&self, nome: &str) -> bool {
        self.consultas.iter().any(|c| c.nome == nome)
    }

    /// A consulta que uma ação refaz: `produtos.reload()` chega ao despacho como
    /// `produtos:reload`, a forma de toda ação com ponto.
    pub fn recarga<'a>(&self, acao: &'a str) -> Option<&'a str> {
        let (nome, metodo) = acao.split_once(':')?;
        (metodo == "reload" && self.e_consulta(nome)).then_some(nome)
    }

    /// Há o que recalcular a cada passada: derivado, `can`, validador ou as chaves de uma
    /// consulta.
    pub fn tem_calculo(&self) -> bool {
        !self.derivados.is_empty() || self.tem_status() || !self.consultas.is_empty()
    }

    /// Há `can` ou `errors` para a passada de status escrever.
    pub fn tem_status(&self) -> bool {
        !self.validadores.is_empty() || self.comandos.iter().any(|c| c.tem_can)
    }

    /// Os comandos que têm `can`: é o que o dessugar escreve no nó `viewmodel` para o
    /// `eval` desabilitar o botão sozinho.
    pub fn can(&self) -> Vec<String> {
        self.comandos
            .iter()
            .filter(|c| c.tem_can)
            .map(|c| c.nome.clone())
            .collect()
    }
}

/// Quem consegue ler um `.vm.luau` a partir do `src` escrito num `resources`. É o
/// furo que o `desugar` (puro texto) abre para os arquivos sem o parser importar
/// [`AssetSource`]: [`crate::asset_source::read_markup`] passa [`ComAssets`], e um
/// template embutido em Rust passa [`SemLeitura`] — caso em que declarar um
/// `viewmodel` é erro, e não estado vazio.
pub(crate) trait Leitura {
    /// `false` para as ferramentas que olham só o texto do `.gv`: sem onde ler, o
    /// `viewmodel` fica como está em vez de ser erro.
    fn obrigatoria(&self) -> bool {
        true
    }

    /// `Ok(None)` = não há onde ler o `src`. `Err` = há, mas o módulo é inválido.
    fn ler(&self, src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String>;

    /// O ViewModel escrito DENTRO do `.gv` (`viewmodel { … }`). Devolve a chave sob a
    /// qual a declaração fica registrada — o que o `viewmodel(src = …)` carrega no lugar
    /// do caminho de um arquivo. `Ok(None)` = não há de onde resolver o `require`.
    /// `linha` é a linha do `.gv` onde o corpo começa, para o erro do Luau apontar para
    /// o `.gv` e não para um arquivo que não existe.
    fn ler_inline(
        &self,
        _corpo: &str,
        _linha: u32,
    ) -> std::result::Result<Option<(String, Arc<Declaracao>)>, String> {
        Ok(None)
    }
}

/// Nenhum lugar de onde ler: o `.gv` não veio de um arquivo.
pub(crate) struct SemLeitura;

impl Leitura for SemLeitura {
    fn ler(&self, _src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String> {
        Ok(None)
    }
}

/// A leitura das ferramentas de texto (`fmt`, migrações): não há arquivo, e não faz
/// falta.
pub(crate) struct SoTexto;

impl Leitura for SoTexto {
    fn obrigatoria(&self) -> bool {
        false
    }

    fn ler(&self, _src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String> {
        Ok(None)
    }
}

/// Lê por um [`AssetSource`], resolvendo `src` relativo ao `.gv` que o escreveu —
/// a mesma regra do `link(rel = import, href = …)`, para o caminho se escrever
/// como se escreve num `link`.
pub(crate) struct ComAssets {
    pub assets: Arc<dyn AssetSource>,
    pub caminho: PathBuf,
}

impl Leitura for ComAssets {
    fn ler(&self, src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String> {
        Ok(Some(ler_por_arquivo(
            &self.assets,
            &resolver(&self.caminho, src),
        )?))
    }

    fn ler_inline(
        &self,
        corpo: &str,
        linha: u32,
    ) -> std::result::Result<Option<(String, Arc<Declaracao>)>, String> {
        let (chave, fonte) = chave_inline(&self.caminho, corpo, linha);
        INLINE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(chave.clone(), fonte);
        let d = ler_por_arquivo(&self.assets, &chave)?;
        Ok(Some((chave, d)))
    }
}

/// Os ViewModels escritos dentro de um `.gv`, por chave. Global (e não por thread, como o
/// cache): o dessugar escreve e o registro lê, e nada garante que sejam a mesma thread.
static INLINE: std::sync::Mutex<std::collections::BTreeMap<String, String>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

/// A chave da lógica inline (`viewmodel { … }`): `<.gv>#viewmodel-<hash do corpo>`. O hash é o que faz
/// o hot reload ver um corpo novo (a chave não é um arquivo, não há `mtime`); o
/// diretório do `.gv` é o de que o `require` do corpo é relativo. O corpo é o que está entre as
/// chaves de `viewmodel { … }`, que é um módulo Luau comum (devolve a tabela do ViewModel); a fonte é o corpo,
/// com `linha - 1` quebras na frente: o número de linha de um erro do Luau passa a ser o do `.gv`.
fn chave_inline(caminho_do_gv: &Path, corpo: &str, linha: u32) -> (String, String) {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    corpo.hash(&mut h);
    linha.hash(&mut h);
    let base = crate::asset_source::normalize_key(caminho_do_gv);
    let chave = format!("{base}#viewmodel-{:08x}", h.finish() as u32);
    let fonte = format!("{}{corpo}", "\n".repeat(linha.saturating_sub(1) as usize));
    (chave, fonte)
}

/// `src` de um `viewmodel` resolve como href de um `link`: relativo ao arquivo que
/// o escreve, ou absoluto do `/` desde a raiz dos assets.
pub(crate) fn resolver(caminho_do_gv: &Path, src: &str) -> String {
    if src.starts_with('/') {
        return src.to_string();
    }
    let dir = caminho_do_gv
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new(""));
    crate::asset_source::normalize_key(&dir.join(src))
}

/// Cache por `(arquivo, mtime)`. O mesmo módulo é lido pelo dessugar e, depois, pelo
/// registro — e montar uma VM por leitura não é barato. O mtime é o que faz o hot
/// reload ver o arquivo novo; fonte embutida devolve `None` e é imutável de
/// propósito, então o cache dela vale para sempre.
type Chave = (String, Option<std::time::SystemTime>);

thread_local! {
    static CACHE: std::cell::RefCell<std::collections::HashMap<Chave, Arc<Declaracao>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

/// O `src` do ViewModel de um template já parseado — a declaração que o dessugar
/// materializou e reescreveu para o caminho resolvido. Uma por arquivo (o parser
/// recusa mais de uma), então a primeira achada é a resposta.
pub(crate) fn do_ast(ast: &crate::parser::UiNode) -> Option<String> {
    fn anda(n: &crate::parser::UiNode) -> Option<String> {
        if let crate::parser::NodeType::ViewModel { src, .. } = &n.kind
            && !src.is_empty()
        {
            return Some(src.clone());
        }
        for c in n.children.iter() {
            if let Some(s) = anda(c) {
                return Some(s);
            }
        }
        None
    }
    anda(ast)
}

/// O leitura com o caminho já resolvido. Chamado pelo `desugar` (via [`ComAssets`]),
/// pelo registro e pelo hot reload — os três pelo mesmo cache, então a VM se monta
/// uma vez por arquivo por rodada de edição.
pub(crate) fn ler_por_arquivo(
    assets: &Arc<dyn AssetSource>,
    arquivo: &str,
) -> std::result::Result<Arc<Declaracao>, String> {
    let chave = (arquivo.to_string(), assets.modified(arquivo));
    if let Some(hit) = CACHE.with(|c| c.borrow().get(&chave).cloned()) {
        return Ok(hit);
    }
    let inline = INLINE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(arquivo)
        .cloned();
    let fonte = match inline {
        Some(f) => std::borrow::Cow::Owned(f),
        None => assets
            .read_to_string(arquivo)
            .map_err(|e| format!("{arquivo}: {e}"))?,
    };
    let declaracao = Arc::new(declaracoes(assets, arquivo, &fonte)?);
    CACHE.with(|c| c.borrow_mut().insert(chave, declaracao.clone()));
    Ok(declaracao)
}

/// Descarta o cache de um arquivo. O hot reload chama quando o `.vm.luau` mudou:
/// sem isto o `desugar` reaproveitaria os nomes velhos para sempre.
pub(crate) fn invalida(arquivo: &str) {
    CACHE.with(|c| c.borrow_mut().retain(|(a, _), _| a != arquivo));
}

/// A VM descartável e a extração das chaves.
///
/// A VM é a de um `LuauComponent` com script vazio — o que dá, de graça e por
/// construção, o mesmo ambiente da tela: prelúdio, `require` relativo ao arquivo e
/// `json`. Um `.vm.luau` cujo topo faz mais que `require` e tabela (lê `ctx`, pede
/// rede) falha aqui com a linha do arquivo, que é o erro certo: o topo é puro por
/// contrato. As chaves que `viewmodel{}` aceita são validadas no prelúdio, onde a
/// linha do autor ainda existe.
fn declaracoes(
    assets: &Arc<dyn AssetSource>,
    arquivo: &str,
    fonte: &str,
) -> std::result::Result<Declaracao, String> {
    use mlua::Value;
    let maquina = LuauComponent::from_source_with("", arquivo, arquivo, Arc::clone(assets))
        .map_err(|e| format!("{e}"))?;
    let lua = maquina.lua();
    let valor: Value = lua
        .load(fonte)
        .set_name(format!("@{arquivo}"))
        .eval()
        .map_err(|e| format!("{e}"))?;
    let Value::Table(modulo) = valor else {
        return Err(format!(
            "{arquivo}: o módulo precisa terminar em `return {{ state = …, commands = … }}`, devolveu {}",
            valor.type_name()
        ));
    };
    // `return { … }` e `return viewmodel { … }` valem igual: a forma é conferida aqui.
    let confere: mlua::Function = lua.globals().get("viewmodel").map_err(|e| format!("{e}"))?;
    let modulo: mlua::Table = confere.call(modulo).map_err(|e| format!("{e}"))?;

    let mut d = Declaracao {
        arquivo: arquivo.to_string(),
        fonte: Arc::from(fonte),
        estado: Vec::new(),
        derivados: Vec::new(),
        chaves: Vec::new(),
        campos_store: Vec::new(),
        validadores: Vec::new(),
        comandos: Vec::new(),
        consultas: Vec::new(),
        reset_on: Vec::new(),
        tem_init: false,
        le_global: usa_ctx_global(fonte),
    };
    for par in pares(&modulo, "state", arquivo)? {
        let (nome, valor) = par?;
        let (default, tipo) = padrao_do_valor(lua, &valor).ok_or_else(|| {
            format!("{arquivo}: state.{nome} não é um valor de estado (só o que é dado)")
        })?;
        d.estado.push(Campo {
            nome,
            default,
            tipo: tipo.to_string(),
        });
    }
    nomes(&mut d.derivados, &modulo, "computed", arquivo)?;
    for par in pares(&modulo, "__chaves", arquivo)? {
        let (nome, valor) = par?;
        if let Value::String(chave) = valor {
            d.chaves.push((nome, chave.to_string_lossy()));
        }
    }
    for par in pares(&modulo, "__padroes_store", arquivo)? {
        let (nome, valor) = par?;
        if let Some((default, tipo)) = padrao_do_valor(lua, &valor) {
            d.campos_store.push(Campo {
                nome,
                default,
                tipo: tipo.to_string(),
            });
        }
    }
    nomes(&mut d.validadores, &modulo, "validate", arquivo)?;
    for par in pares(&modulo, "commands", arquivo)? {
        let (nome, valor) = par?;
        // A forma curta é função nua; a longa é tabela `{ run, can, validate }`.
        let (tem_can, valida) = match &valor {
            Value::Table(t) => {
                let valida = match t.get::<Value>("validate") {
                    Ok(Value::Boolean(true)) => Valida::Tudo,
                    Ok(Value::Table(campos)) => {
                        let lista: Vec<String> = campos
                            .clone()
                            .sequence_values::<String>()
                            .filter_map(|c| c.ok())
                            .collect();
                        if lista.is_empty() {
                            // `validate = {}` num array vazio não diz campos: vale para
                            // todos, que é o que `validate = true` também significa.
                            Valida::Tudo
                        } else {
                            Valida::Campos(lista)
                        }
                    }
                    _ => Valida::Nada,
                };
                (
                    t.get::<Value>("can")
                        .is_ok_and(|v| !matches!(v, Value::Nil)),
                    valida,
                )
            }
            _ => (false, Valida::Nada),
        };
        d.comandos.push(Comando {
            nome,
            tem_can,
            valida,
        });
    }
    for par in pares(&modulo, "queries", arquivo)? {
        let (nome, valor) = par?;
        // A forma já foi conferida pelo prelúdio, na linha do autor.
        let chaves = match &valor {
            Value::Table(t) => t
                .get::<Option<Vec<String>>>("keys")
                .map_err(|e| format!("{arquivo}: queries.{nome}.keys: {e}"))?
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        d.consultas.push(Consulta { nome, chaves });
    }
    // `reset_on = { "id", "servico" }` é uma LISTA: o nome da prop está no valor, não
    // na chave. Ler como `pairs` daria os índices (`1`, `2`) como nomes, e a lista de
    // reset não casaria com prop nenhuma — em silêncio.
    if let Ok(t) = modulo.get::<mlua::Table>("reset_on") {
        for item in t.sequence_values::<String>() {
            d.reset_on
                .push(item.map_err(|e| format!("{arquivo}: reset_on: {e}"))?);
        }
    }
    d.tem_init = matches!(
        modulo.get::<Value>("init").unwrap_or(Value::Nil),
        Value::Function(_)
    );
    // `pairs` do Luau não tem ordem. O contrato do componente não liga para ela, mas
    // a chave do cache e a mensagem do `check` ligam: ordenar faz a materialização
    // sair igual entre duas rodadas do mesmo arquivo.
    d.estado.sort_by(|a, b| a.nome.cmp(&b.nome));
    d.derivados.sort();
    d.campos_store.sort_by(|a, b| a.nome.cmp(&b.nome));
    d.validadores.sort();
    d.comandos.sort_by(|a, b| a.nome.cmp(&b.nome));
    d.consultas.sort_by(|a, b| a.nome.cmp(&b.nome));
    d.reset_on.sort();
    Ok(d)
}

/// Os pares `nome → valor` de um campo da tabela que `viewmodel{}` devolve. Um
/// campo ausente não é erro aqui (quase tudo é opcional); um campo que não é
/// Um par `nome → valor` do `.vm.luau`, já com o erro convertido para mensagem com
/// caminho. A forma aninhada dos `Result` é o que clippy chama de tipo complexo.
type Par = std::result::Result<(String, mlua::Value), String>;

/// tabela já foi barrado pelo prelúdio, na linha do autor.
fn pares(
    modulo: &mlua::Table,
    campo: &str,
    arquivo: &str,
) -> std::result::Result<Vec<Par>, String> {
    use mlua::Value;
    let Ok(Value::Table(t)) = modulo.get::<Value>(campo) else {
        return Ok(Vec::new());
    };
    let t = t.clone();
    Ok(t.pairs::<String, Value>()
        .map(|par| par.map_err(|e| format!("{arquivo}: {campo}: {e}")))
        .collect())
}

fn nomes(
    saida: &mut Vec<String>,
    modulo: &mlua::Table,
    campo: &str,
    arquivo: &str,
) -> std::result::Result<(), String> {
    for par in pares(modulo, campo, arquivo)? {
        let (nome, _) = par?;
        saida.push(nome);
    }
    Ok(())
}

/// O padrão de um campo de estado como texto + o nome do tipo, nas mesmas palavras
/// de `tipo_do_valor`. `None` para o que não é dado (`function`, `nil`, userdata):
/// o `state` do ViewModel é o mesmo contrato de um `state { }` escrito no `.gv`.
///
/// Lista e objeto viram o JSON compacto — que é a forma que `pelo_contrato` lê para
/// `type = list|object`.
fn padrao_do_valor(lua: &mlua::Lua, v: &mlua::Value) -> Option<(String, &'static str)> {
    use mlua::Value;
    Some(match v {
        Value::Boolean(b) => (b.to_string(), "bool"),
        Value::Integer(n) => (crate::ctx_types::numero_para_texto(*n as f64)?, "number"),
        Value::Number(n) => (crate::ctx_types::numero_para_texto(*n)?, "number"),
        Value::String(s) => (s.to_string_lossy(), "string"),
        Value::Table(t) => {
            let json = crate::luau::json_de_tabela(lua, t)?;
            let tipo = if json.trim_start().starts_with('[') {
                "list"
            } else {
                "object"
            };
            (json, tipo)
        }
        _ => return None,
    })
}
