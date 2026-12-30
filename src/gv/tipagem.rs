//! O tipo de cada `@caminho` de um `.gv`, para o `glacier check`.
//!
//! O tipo vem de quatro lugares: o `type` do arquivo, o módulo Luau que ele importa, a
//! anotação de `props` e `state`, e o `state` do ViewModel e os `app_store` que ele usa (a
//! anotação ou, na falta, o valor inicial). O que não tem tipo não é conferido, e na dúvida nada é acusado: um
//! falso positivo aqui faria todo mundo desligar a conferência.

use super::{Anotado, Casos, NULO, Node, OrigemDoTipo, Parser, TipoDoArquivo, attr_de};
use crate::expr::{Expr, Op, Parte, Valor};
use crate::handlers::{distancia, split_top};
use crate::parser::TipoProp;
use crate::tipos::{Tabela, Tipo, do_luau, ler_solto};
use crate::viewmodel::Declaracao;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

/// Os tipos que o motor já traz: valem em qualquer arquivo, sem `type`, e são os mesmos do
/// `glacier.d.luau`. Um `type` do app com o mesmo nome vence.
const TIPOS_DO_MOTOR: &str = "
export type VideoState = {
    status: \"idle\" | \"loading\" | \"playing\" | \"paused\" | \"buffering\" | \"ended\" | \"error\",
    position: number, duration: number, buffered: number, seekable: boolean,
    volume: number, muted: boolean, speed: number, error: string,
    subtitle_delay: number, notice: string,
}
export type VideoTrack = {
    id: number, title: string, lang: string, codec: string,
    selected: boolean, default: boolean, forced: boolean, external: boolean, cover: boolean,
    width: number, height: number, fps: number, file: string, encoding: string,
}
export type VideoChapter = { start: number, title: string }
export type VideoTracks = {
    audio: { VideoTrack }, subtitles: { VideoTrack }, video: { VideoTrack },
    chapters: { VideoChapter },
}
";

/// O `arquivo` do nome qualificado de um tipo do motor.
const DO_MOTOR: &str = "glacier";

/// O nome qualificado de `nome`, se é um tipo do motor.
fn do_motor(nome: &str) -> Option<String> {
    matches!(
        nome,
        "VideoState" | "VideoTrack" | "VideoChapter" | "VideoTracks"
    )
    .then(|| format!("{DO_MOTOR}#{nome}"))
}

/// Um achado: a linha, o código e a mensagem.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Problema {
    pub arquivo: PathBuf,
    pub linha: u32,
    pub codigo: &'static str,
    pub msg: String,
}

/// Uma linha do contrato de um componente.
#[derive(Debug, Clone)]
struct Campo {
    nome: String,
    linha: u32,
    estado: bool,
    /// `None` = sem tipo.
    tipo: Option<Tipo>,
    /// Escrito com `nome: T`.
    anotado: bool,
}

/// Um `.gv` lido.
struct Tela {
    caminho: PathBuf,
    /// `link(rel = import, …)`: o nome da tag e o arquivo pedido.
    imports: Vec<(String, String)>,
    /// Os de `global = true`.
    globais: Vec<(String, String)>,
    nodes: Vec<Node>,
    tipos: Vec<TipoDoArquivo>,
    anotados: Vec<Anotado>,
    casos: Vec<Casos>,
    vm: Option<Arc<Declaracao>>,
    /// `component(scope = parent)`: os comandos são os de quem o usa.
    do_pai: bool,
}

/// Os contratos de um arquivo: o do componente que ele é, e os declarados dentro dele.
#[derive(Default)]
struct Contratos {
    raiz: Vec<Campo>,
    /// Em ordem: o `ctx.d.luau` e os achados têm de sair iguais a cada rodada.
    por_nome: BTreeMap<String, Vec<Campo>>,
}

/// O que um módulo Luau diz sobre stores: o que ele carrega, e as anotações dos campos de
/// cada `app_store("nome", { … })` que declara.
struct ModuloDeStores {
    fonte: String,
    requires: Vec<PathBuf>,
    stores: HashMap<String, HashMap<String, String>>,
}

/// Uma função de script chamável por uma ação.
struct DeScript {
    nome: String,
    params: Vec<Option<Tipo>>,
}

pub(crate) struct Conferente {
    raiz: PathBuf,
    estrito: bool,
    tabela: Tabela,
    /// Os tipos de cada módulo Luau já lido: nome → se é exportado.
    modulos: HashMap<String, HashMap<String, bool>>,
    /// O que cada módulo tem de fora do subconjunto, por tipo.
    fora: HashMap<String, Vec<String>>,
    telas: HashMap<PathBuf, Option<Rc<Tela>>>,
    /// O caminho canônico de cada `.gv` da árvore → o que a árvore usa.
    canonicos: HashMap<PathBuf, PathBuf>,
    contratos: HashMap<PathBuf, Rc<Contratos>>,
    /// Componentes que valem no app inteiro: nome → arquivo.
    globais: HashMap<String, PathBuf>,
    scripts: Vec<DeScript>,
    stores: HashMap<PathBuf, Rc<ModuloDeStores>>,
    pub problemas: Vec<Problema>,
}

/// O que um caminho dá.
enum Caminho {
    Desconhecido,
    De(Tipo),
    Erro(String),
}

type Escopo = Vec<(String, Option<Tipo>)>;

/// Confere os `.gv` de uma árvore. `luaus` são os scripts dela, para os argumentos de ação.
pub(crate) fn conferir(
    raiz: &Path,
    gvs: &[PathBuf],
    luaus: &[PathBuf],
    estrito: bool,
) -> Vec<Problema> {
    let mut c = Conferente::novo(raiz, gvs, estrito);
    c.le_scripts(gvs, luaus);
    for p in gvs {
        if let Some(t) = c.tela(p) {
            c.confere_tipos(&t, luaus);
            c.confere_tela(&t);
        }
    }
    let mut out = c.problemas;
    let mut vistos = HashSet::new();
    out.retain(|p| vistos.insert((p.arquivo.clone(), p.linha, p.msg.clone())));
    out
}

impl Conferente {
    pub fn novo(raiz: &Path, gvs: &[PathBuf], estrito: bool) -> Self {
        let mut c = Self {
            raiz: raiz.to_path_buf(),
            estrito,
            tabela: Tabela::default(),
            modulos: HashMap::new(),
            fora: HashMap::new(),
            telas: HashMap::new(),
            canonicos: gvs
                .iter()
                .filter_map(|p| Some((p.canonicalize().ok()?, p.clone())))
                .collect(),
            contratos: HashMap::new(),
            globais: HashMap::new(),
            scripts: Vec::new(),
            stores: HashMap::new(),
            problemas: Vec::new(),
        };
        for t in do_luau(TIPOS_DO_MOTOR) {
            let mut tipo = t.tipo;
            tipo.renomeia(&|n| format!("{DO_MOTOR}#{n}"));
            c.tabela.0.insert(format!("{DO_MOTOR}#{}", t.nome), tipo);
        }
        for p in gvs {
            if let Some(t) = c.tela(p) {
                c.registra_tipos(&t);
                for (nome, href) in &t.globais {
                    if let Some(alvo) = crate::ferramentas::resolve_href(p, href, raiz) {
                        c.globais.insert(nome.clone(), alvo);
                    }
                }
            }
        }
        c
    }

    fn tela(&mut self, p: &Path) -> Option<Rc<Tela>> {
        if let Some(t) = self.telas.get(p) {
            return t.clone();
        }
        let t = std::fs::read_to_string(p)
            .ok()
            .and_then(|src| ler(src, p))
            .map(Rc::new);
        self.telas.insert(p.to_path_buf(), t.clone());
        t
    }

    fn acusa(&mut self, p: &Path, linha: u32, codigo: &'static str, msg: String) {
        self.problemas.push(Problema {
            arquivo: p.to_path_buf(),
            linha,
            codigo,
            msg,
        });
    }

    // — os tipos nomeados —

    /// Põe na tabela os `type` de uma tela, com o nome levando o arquivo.
    fn registra_tipos(&mut self, t: &Tela) {
        let base = chave(&t.caminho);
        for d in &t.tipos {
            let tipo = match &d.origem {
                OrigemDoTipo::Aqui(tipo) => {
                    let mut tipo = tipo.clone();
                    tipo.renomeia(&|n| nome_na_tela(t, &base, n));
                    tipo
                }
                OrigemDoTipo::Modulo(src) => {
                    let Some(alvo) = crate::ferramentas::resolve_href(&t.caminho, src, &self.raiz)
                    else {
                        self.acusa(
                            &t.caminho,
                            d.linha,
                            "tipo-importado",
                            format!("`type {}`: o módulo \"{src}\" não existe", d.nome),
                        );
                        continue;
                    };
                    let fonte = std::fs::read_to_string(&alvo).unwrap_or_default();
                    let m = chave(&alvo);
                    self.modulo(&m, &alvo, &fonte);
                    match self.modulos[&m].get(&d.nome) {
                        Some(true) => {}
                        Some(false) => self.acusa(
                            &t.caminho,
                            d.linha,
                            "tipo-importado",
                            format!("`{}` não é `export type` em \"{src}\"", d.nome),
                        ),
                        None => {
                            let dica = sugestao(
                                &d.nome,
                                self.modulos[&m]
                                    .iter()
                                    .filter(|(_, e)| **e)
                                    .map(|(n, _)| n.as_str()),
                            );
                            self.acusa(
                                &t.caminho,
                                d.linha,
                                "tipo-importado",
                                format!("\"{src}\" não tem `export type {}`{dica}", d.nome),
                            );
                            continue;
                        }
                    }
                    let nome = format!("{m}#{}", d.nome);
                    if self.estrito
                        && let Some(fora) = self.fora.get(&nome)
                    {
                        let msg = format!(
                            "`{}` de \"{src}\" não é conferido por inteiro; o que segue virou `any`: {}",
                            d.nome,
                            fora.join("; ")
                        );
                        self.acusa(&t.caminho, d.linha, "tipo-fora-do-subconjunto", msg);
                    }
                    Tipo::Nome(nome)
                }
            };
            self.tabela.0.insert(format!("{base}#{}", d.nome), tipo);
        }
    }

    /// Lê os `type` de um módulo Luau (e os dos módulos que ele cita).
    fn modulo(&mut self, m: &str, arquivo: &Path, fonte: &str) {
        if self.modulos.contains_key(m) {
            return;
        }
        let tipos = do_luau(fonte);
        self.modulos.insert(
            m.to_string(),
            tipos
                .iter()
                .map(|t| (t.nome.clone(), t.exportado))
                .collect(),
        );
        for t in tipos {
            let (tipo, sem) = self.qualifica(t.tipo, m, arquivo, fonte);
            let fora: Vec<String> = t
                .fora
                .into_iter()
                .chain(sem.iter().map(|n| format!("`{n}` não foi encontrado")))
                .collect();
            let nome = format!("{m}#{}", t.nome);
            if !fora.is_empty() {
                self.fora.insert(nome.clone(), fora);
            }
            self.tabela.0.insert(nome, tipo);
        }
    }

    /// Os nomes de um tipo escrito num módulo Luau, com o arquivo de cada um:
    /// `Servicos.Servico` é do módulo que `local Servicos = require(…)` carrega. Devolve
    /// também os que não se achou.
    fn qualifica(
        &mut self,
        mut tipo: Tipo,
        m: &str,
        arquivo: &Path,
        fonte: &str,
    ) -> (Tipo, Vec<String>) {
        let mut citados = Vec::new();
        tipo.nomes(&mut citados);
        let mut novo: HashMap<String, String> = HashMap::new();
        let mut sem = Vec::new();
        for n in citados {
            let achado = match n.split_once('.') {
                None => self
                    .modulos
                    .get(m)
                    .is_some_and(|t| t.contains_key(&n))
                    .then(|| format!("{m}#{n}")),
                Some((local, nome)) => requires(fonte).get(local).and_then(|r| {
                    let alvo = crate::luau::arquivo_do_require(arquivo, r)?;
                    let outro = chave(&alvo);
                    let fonte = std::fs::read_to_string(&alvo).ok()?;
                    self.modulo(&outro, &alvo, &fonte);
                    self.modulos[&outro]
                        .contains_key(nome)
                        .then(|| format!("{outro}#{nome}"))
                }),
            };
            match achado.or_else(|| do_motor(&n)) {
                Some(q) => {
                    novo.insert(n, q);
                }
                None => sem.push(n),
            }
        }
        tipo.renomeia(&|n| novo.get(n).cloned().unwrap_or_else(|| n.to_string()));
        (tipo, sem)
    }

    /// Os nomes que não existem, e o mesmo nome nos dois lados.
    fn confere_tipos(&mut self, t: &Tela, luaus: &[PathBuf]) {
        let conhecidos: Vec<&str> = t.tipos.iter().map(|d| d.nome.as_str()).collect();
        let existe = |n: &str| conhecidos.contains(&n) || do_motor(n).is_some();
        let aqui = t.tipos.iter().filter_map(|d| match &d.origem {
            OrigemDoTipo::Aqui(tipo) => Some((d.linha, tipo)),
            OrigemDoTipo::Modulo(_) => None,
        });
        for (linha, tipo) in aqui.chain(t.anotados.iter().map(|a| (a.linha, &a.tipo))) {
            let mut citados = Vec::new();
            tipo.nomes(&mut citados);
            for n in citados {
                if !existe(&n) {
                    let dica = sugestao(&n, conhecidos.iter().copied());
                    self.acusa(
                        &t.caminho,
                        linha,
                        "tipo-desconhecido",
                        format!(
                            "o tipo `{n}` não foi declarado neste arquivo{dica} — `type {n} = {{ … }}` ou `type {n} from \"modulo.luau\"`"
                        ),
                    );
                }
            }
        }
        if !t
            .tipos
            .iter()
            .any(|d| matches!(d.origem, OrigemDoTipo::Aqui(_)))
        {
            return;
        }
        let usados = modulos_da_tela(t);
        let base = chave(&t.caminho);
        for l in luaus {
            if l.to_string_lossy().ends_with(".d.luau") {
                continue;
            }
            let m = chave(l);
            let fonte = std::fs::read_to_string(l).unwrap_or_default();
            self.modulo(&m, l, &fonte);
            for d in &t.tipos {
                if !matches!(d.origem, OrigemDoTipo::Aqui(_))
                    || self.modulos[&m].get(&d.nome) != Some(&true)
                {
                    continue;
                }
                // Dois módulos sem relação podem ter um `Item` cada um. É repetição quando
                // é cópia, ou quando a tela usa aquele módulo e as duas formas convivem.
                let forma = |q: String| {
                    let tipo = self.tabela.0.get(&q)?;
                    Some(self.tabela.luau(tipo, &HashSet::new()))
                };
                let copia = forma(format!("{base}#{}", d.nome)) == forma(format!("{m}#{}", d.nome));
                if copia || usados.contains(&m) {
                    self.acusa(
                        &t.caminho,
                        d.linha,
                        "tipo-repetido",
                        format!(
                            "`{0}` também é `export type` em {1}: declare num lugar só e traga com `type {0} from \"…\"`",
                            d.nome,
                            l.display()
                        ),
                    );
                }
            }
        }
    }

    // — os contratos —

    fn contratos(&mut self, t: &Tela) -> Rc<Contratos> {
        if let Some(c) = self.contratos.get(&t.caminho) {
            return Rc::clone(c);
        }
        self.registra_tipos_se_falta(t);
        let do_vm = self.estado_do_viewmodel(t);
        let mut c = Contratos::default();
        contratos_em(&t.nodes, t, &do_vm, &mut c);
        let c = Rc::new(c);
        self.contratos.insert(t.caminho.clone(), Rc::clone(&c));
        c
    }

    /// Uma biblioteca só é lida quando alguém usa um componente dela.
    fn registra_tipos_se_falta(&mut self, t: &Tela) {
        let base = chave(&t.caminho);
        if t.tipos
            .iter()
            .any(|d| !self.tabela.0.contains_key(&format!("{base}#{}", d.nome)))
        {
            let antes = self.problemas.len();
            self.registra_tipos(t);
            self.problemas.truncate(antes);
        }
    }

    /// O tipo de cada campo do `state` do ViewModel: a anotação (`json.array({}) ::
    /// { Servico }`) ou, na falta, o que o valor inicial diz com segurança.
    fn estado_do_viewmodel(&mut self, t: &Tela) -> HashMap<String, Tipo> {
        let Some(vm) = &t.vm else {
            return HashMap::new();
        };
        let arquivo = arquivo_do_vm(vm, t);
        self.modulo(&vm.arquivo, &arquivo, &vm.fonte);
        let mut out = HashMap::new();
        let anotacoes = anotacoes_do_estado(&vm.fonte);
        let mut dos_stores = self.anotados_nos_stores(vm, &arquivo);
        for c in vm.estado.iter().chain(&vm.campos_store) {
            let anotado = match anotacoes.get(&c.nome).and_then(|a| ler_solto(a)) {
                Some(tipo) => Some(self.qualifica(tipo, &vm.arquivo, &arquivo, &vm.fonte).0),
                None => dos_stores.remove(&c.nome),
            };
            let tipo = match anotado {
                Some(tipo) => tipo,
                None => match c.tipo.as_str() {
                    "bool" => Tipo::Bool,
                    "number" => Tipo::Numero,
                    // `""` é "ainda sem valor" tanto quanto um texto; uma lista de store
                    // chega como o JSON em texto; um objeto pode ganhar campos depois.
                    "string" if !c.default.is_empty() => Tipo::Texto,
                    _ => continue,
                },
            };
            out.insert(c.nome.clone(), tipo);
        }
        let mut dados = self.dados_das_consultas(t);
        for q in &vm.consultas {
            let status = ["loading", "error", "ready"].map(str::to_string).to_vec();
            let campos = [
                ("status", Tipo::Uniao(status)),
                ("data", dados.remove(&q.nome).unwrap_or(Tipo::Qualquer)),
                ("error", Tipo::Texto),
                ("refreshing", Tipo::Bool),
            ];
            let campos = campos.map(|(nome, tipo)| (nome.to_string(), tipo));
            out.insert(q.nome.clone(), Tipo::Objeto(campos.to_vec()));
        }
        out
    }

    /// O tipo dos campos de store que o ViewModel mostra e que o módulo do store anota:
    /// `app_store("painel", { linhas = json.array({}) :: { Linha } })`.
    fn anotados_nos_stores(&mut self, vm: &Declaracao, arquivo: &Path) -> HashMap<String, Tipo> {
        let mut out = HashMap::new();
        // `store.<nome>.<campo>` → o que falta achar.
        let mut faltam: Vec<(&str, &str)> = vm
            .chaves
            .iter()
            .filter_map(|(campo, chave)| {
                let store = chave.strip_prefix("store.")?.strip_suffix(campo.as_str())?;
                Some((campo.as_str(), store.strip_suffix('.')?))
            })
            .collect();
        // Do módulo mais perto para o mais longe: o ViewModel pode carregar um que só repassa.
        let mut fila: std::collections::VecDeque<PathBuf> = requires_de(&vm.fonte, arquivo).into();
        let mut vistos: HashSet<PathBuf> = fila.iter().cloned().collect();
        while !faltam.is_empty()
            && let Some(p) = fila.pop_front()
        {
            let m = self.modulo_de_stores(&p);
            let mut daqui = Vec::new();
            faltam.retain(|(campo, store)| {
                let Some(anotados) = m.stores.get(*store) else {
                    return true;
                };
                if let Some(tipo) = anotados.get(*campo).and_then(|a| ler_solto(a)) {
                    daqui.push((campo.to_string(), tipo));
                }
                false
            });
            if !daqui.is_empty() {
                let nome = chave(&p);
                self.modulo(&nome, &p, &m.fonte);
                for (campo, tipo) in daqui {
                    let tipo = self.qualifica(tipo, &nome, &p, &m.fonte).0;
                    out.insert(campo, tipo);
                }
            }
            for r in &m.requires {
                if vistos.insert(r.clone()) {
                    fila.push_back(r.clone());
                }
            }
        }
        out
    }

    fn modulo_de_stores(&mut self, p: &Path) -> Rc<ModuloDeStores> {
        if let Some(m) = self.stores.get(p) {
            return Rc::clone(m);
        }
        let fonte = std::fs::read_to_string(p).unwrap_or_default();
        let m = Rc::new(ModuloDeStores {
            requires: requires_de(&fonte, p),
            stores: anotacoes_dos_stores(&fonte),
            fonte,
        });
        self.stores.insert(p.to_path_buf(), Rc::clone(&m));
        m
    }

    /// O tipo do `data` de cada consulta: o retorno anotado do `run`
    /// (`run = function(vm, signal): { Produto }`).
    fn dados_das_consultas(&mut self, t: &Tela) -> HashMap<String, Tipo> {
        let Some(vm) = t.vm.as_ref().filter(|vm| !vm.consultas.is_empty()) else {
            return HashMap::new();
        };
        let arquivo = arquivo_do_vm(vm, t);
        retornos_das_consultas(&vm.fonte)
            .into_iter()
            .map(|(nome, tipo)| {
                let tipo = self.qualifica(tipo, &vm.arquivo, &arquivo, &vm.fonte).0;
                (nome, tipo)
            })
            .collect()
    }

    /// O contrato do componente que `tag` nomeia nesta tela.
    fn contrato_de(&mut self, t: &Tela, tag: &str) -> Option<Vec<Campo>> {
        if let Some(c) = self.contratos(t).por_nome.get(tag) {
            return Some(c.clone());
        }
        let alvo = t
            .imports
            .iter()
            .find(|(nome, _)| nome == tag)
            .and_then(|(_, href)| crate::ferramentas::resolve_href(&t.caminho, href, &self.raiz))
            .or_else(|| self.globais.get(tag).cloned())?;
        let alvo = self.canonicos.get(&alvo).cloned().unwrap_or(alvo);
        let outra = self.tela(&alvo)?;
        Some(self.contratos(&outra).raiz.clone())
    }

    // — a árvore —

    fn confere_tela(&mut self, t: &Tela) {
        let contratos = self.contratos(t);
        for campos in std::iter::once(&contratos.raiz).chain(contratos.por_nome.values()) {
            self.confere_contrato(t, campos);
        }
        self.anda(t, &t.nodes, &mut Vec::new());
    }

    fn confere_contrato(&mut self, t: &Tela, campos: &[Campo]) {
        for (i, c) in campos.iter().enumerate() {
            if let Some(antes) = campos[..i].iter().find(|a| a.nome == c.nome) {
                let onde = |c: &Campo| if c.estado { "state" } else { "props" };
                let msg = if antes.estado == c.estado {
                    format!("`{}` foi declarado duas vezes em `{}`", c.nome, onde(c))
                } else {
                    format!(
                        "`{}` está em `props` e em `state`: `@{}` só pode ser um dos dois",
                        c.nome, c.nome
                    )
                };
                self.acusa(&t.caminho, c.linha.max(antes.linha), "nome-repetido", msg);
            }
        }
    }

    fn anda(&mut self, t: &Tela, nodes: &[Node], escopo: &mut Escopo) {
        for n in nodes {
            if matches!(n.tag.as_str(), "style" | "script" | "link" | "props") {
                if n.tag == "props" {
                    self.confere_padroes(t, n);
                }
                continue;
            }
            // Um `component` não enxerga o escopo de quem o declara.
            let mut proprio = Vec::new();
            let escopo: &mut Escopo = if n.tag == "component" {
                let contratos = self.contratos(t);
                let campos = match attr_de(n, "name") {
                    Some(nome) => contratos.por_nome.get(nome),
                    None => Some(&contratos.raiz),
                };
                proprio.extend(
                    campos
                        .into_iter()
                        .flatten()
                        .map(|c| (c.nome.clone(), c.tipo.clone())),
                );
                &mut proprio
            } else {
                &mut *escopo
            };
            let base = escopo.len();
            for bloco in n.children.iter().filter(|c| c.tag == "computed") {
                for d in &bloco.children {
                    if let (Some(nome), Some(v)) = (attr_de(d, "name"), attr_de(d, "value")) {
                        let tipo = self.tipo_do_valor(v, escopo);
                        escopo.push((nome.to_string(), tipo));
                    }
                }
            }
            self.confere_laco(t, n, escopo);
            self.confere_atributos(t, n, escopo);
            self.confere_match(t, n, escopo);
            self.anda(t, &n.children, escopo);
            escopo.truncate(base);
        }
    }

    /// O padrão de cada `nome: T` contra o tipo dele.
    fn confere_padroes(&mut self, t: &Tela, props: &Node) {
        for p in props.children.iter().filter(|c| c.tag == "prop") {
            let (Some(nome), Some(padrao)) = (attr_de(p, "name"), attr_de(p, "default")) else {
                continue;
            };
            let Some(a) = t
                .anotados
                .iter()
                .find(|a| a.linha == p.line && a.nome == nome)
            else {
                continue;
            };
            if padrao == NULO || padrao.contains('{') {
                continue;
            }
            let tipo = qualificado(&a.tipo, t);
            if let Some(m) = self.literal_nao_serve(padrao, &tipo) {
                self.acusa(
                    &t.caminho,
                    p.line,
                    "tipo-incompativel",
                    format!("o valor inicial de `{nome}` {m}"),
                );
            }
        }
    }

    /// `each`, e todo nó que dá nome a um item (`tableview(items = x, var = v)`).
    fn confere_laco(&mut self, t: &Tela, n: &Node, escopo: &mut Escopo) {
        let Some(var) = attr_de(n, "var").filter(|v| !v.is_empty()) else {
            return;
        };
        let each = n.tag == "foreach" || attr_de(n, ":for_each").is_some();
        let lista = [":for_each", "items", ":items"]
            .iter()
            .find_map(|a| attr_de(n, a))
            .filter(|l| crate::expr::eh_caminho(l));
        let mut item = None;
        if let Some(lista) = lista {
            match self.caminho(lista, escopo) {
                Caminho::De(tipo) => match self.tabela.resolve(&tipo).cloned() {
                    Some(Tipo::Lista(t)) => item = Some(*t),
                    None | Some(Tipo::Qualquer) => {}
                    // Um texto pode ser o JSON de uma lista: só a anotação diz que não é.
                    Some(Tipo::Texto) if !self.anotado(t, lista, &tipo) => {}
                    Some(_) if each => {
                        let msg = format!("`each @{lista}`: é `{tipo}`, e não uma lista");
                        self.acusa(&t.caminho, n.line, "each-sem-lista", msg);
                    }
                    Some(_) => {}
                },
                Caminho::Erro(msg) => {
                    self.acusa(&t.caminho, n.line, "campo-inexistente", msg);
                }
                Caminho::Desconhecido => {}
            }
        }
        if each
            && let (Some(item), Some(k)) = (&item, attr_de(n, "reorder_key"))
            && k.chars().all(|c| c.is_alphanumeric() || c == '_')
        {
            let erro = match self.tabela.resolve(item) {
                Some(Tipo::Objeto(campos)) if !campos.iter().any(|(c, _)| c == k) => {
                    let dica = sugestao(k, campos.iter().map(|(n, _)| n.as_str()));
                    Some(format!("`key = {k}`: `{item}` não tem o campo `{k}`{dica}"))
                }
                Some(Tipo::Texto | Tipo::Numero | Tipo::Bool | Tipo::Uniao(_)) => Some(format!(
                    "`key = {k}`: o item é `{item}`, que não tem campos"
                )),
                _ => None,
            };
            if let Some(msg) = erro {
                self.acusa(&t.caminho, n.line, "campo-inexistente", msg);
            }
        }
        escopo.push((var.to_string(), item));
    }

    /// `lista` é um nome anotado com `nome: T` (e não a forma `prop(type = string)`).
    fn anotado(&mut self, t: &Tela, lista: &str, tipo: &Tipo) -> bool {
        if lista.contains('.') {
            return true;
        }
        let c = self.contratos(t);
        std::iter::once(&c.raiz)
            .chain(c.por_nome.values())
            .flatten()
            .any(|c| c.nome == lista && c.anotado && c.tipo.as_ref() == Some(tipo))
    }

    fn confere_atributos(&mut self, t: &Tela, n: &Node, escopo: &Escopo) {
        let contrato = if n.tag.starts_with(char::is_uppercase) {
            self.contrato_de(t, &n.tag)
        } else {
            None
        };
        let texto = n.text.iter().map(|x| ("", x.value.as_str(), x.line));
        let valores: Vec<(&str, &str, u32)> = n
            .attrs
            .iter()
            .filter(|a| !matches!(a.name.as_str(), "var" | "__chave"))
            .map(|a| (a.name.as_str(), a.value.as_str(), a.line))
            .chain(texto)
            .collect();
        for (nome, valor, linha) in valores {
            for trecho in super::trechos_de_expressao(valor) {
                if let Ok(e) = crate::expr::parse(&trecho) {
                    self.confere_expr(t, linha, &e, escopo);
                }
            }
            if let Some((handler, args)) = chamada(valor) {
                self.confere_acao(t, linha, handler, &args, escopo);
            } else if let Some(c) = contrato
                .iter()
                .flatten()
                .find(|c| !c.estado && c.nome == nome)
                && let Some(esperado) = &c.tipo
            {
                self.confere_prop(t, n, linha, (nome, valor), esperado, escopo);
            }
        }
    }

    fn confere_prop(
        &mut self,
        t: &Tela,
        n: &Node,
        linha: u32,
        (nome, valor): (&str, &str),
        esperado: &Tipo,
        escopo: &Escopo,
    ) {
        if matches!(
            self.tabela.resolve(esperado),
            None | Some(Tipo::Acao | Tipo::Componente | Tipo::Qualquer)
        ) {
            return;
        }
        let motivo = if valor.contains('{') {
            self.tipo_do_valor(valor, escopo)
                .and_then(|dado| self.tabela.cabe(&dado, esperado).err())
        } else {
            self.literal_nao_serve(valor, esperado)
        };
        if let Some(m) = motivo {
            let msg = format!(
                "a prop `{nome}` de `{}` pede `{esperado}`: o valor {m}",
                n.tag
            );
            self.acusa(&t.caminho, linha, "tipo-incompativel", msg);
        }
    }

    /// Por que o literal `v` não serve a `esperado`. Vazio é "não passou nada".
    fn literal_nao_serve(&self, v: &str, esperado: &Tipo) -> Option<String> {
        if v.trim().is_empty() {
            return None;
        }
        if let Some(Tipo::Uniao(casos)) = self.tabela.resolve(esperado) {
            return (!casos.iter().any(|c| c == v)).then(|| {
                let dica = sugestao(v, casos.iter().map(String::as_str));
                format!("é \"{v}\", e se espera {esperado}{dica}")
            });
        }
        let raso = esperado.raso(&self.tabela)?;
        (!raso.aceita(v)).then(|| format!("é \"{v}\", e se espera `{esperado}`"))
    }

    // — as expressões —

    fn caminho(&self, k: &str, escopo: &Escopo) -> Caminho {
        let k = k.trim_start_matches('@');
        let mut partes = k.split('.');
        let raiz = partes.next().unwrap_or_default();
        let Some((_, Some(tipo))) = escopo.iter().rev().find(|(n, _)| n == raiz) else {
            return Caminho::Desconhecido;
        };
        let mut atual = tipo;
        let mut lido = raiz.to_string();
        for seg in partes {
            // O motor põe os dele no item (`s.__dragging`).
            if seg.starts_with("__") {
                return Caminho::Desconhecido;
            }
            atual = match self.tabela.resolve(atual) {
                // Um texto pode ser o JSON de um objeto.
                None | Some(Tipo::Qualquer | Tipo::Texto | Tipo::Acao | Tipo::Componente) => {
                    return Caminho::Desconhecido;
                }
                Some(Tipo::Mapa(t)) => t,
                Some(Tipo::Lista(t)) if seg.chars().all(|c| c.is_ascii_digit()) => t,
                Some(Tipo::Lista(_)) => {
                    return Caminho::Erro(format!(
                        "`@{k}`: `{lido}` é uma lista (`{atual}`), que não tem o campo `{seg}` — percorra com `each`, ou leia um item (`@{lido}.0`)"
                    ));
                }
                Some(Tipo::Objeto(campos)) => match campos.iter().find(|(n, _)| n == seg) {
                    Some((_, t)) => t,
                    None => {
                        let dica = sugestao(seg, campos.iter().map(|(n, _)| n.as_str()));
                        return Caminho::Erro(format!(
                            "`@{k}`: `{atual}` não tem o campo `{seg}`{dica}"
                        ));
                    }
                },
                Some(_) => {
                    return Caminho::Erro(format!(
                        "`@{k}`: `{lido}` é `{atual}`, que não tem campos"
                    ));
                }
            };
            lido.push('.');
            lido.push_str(seg);
        }
        Caminho::De(atual.clone())
    }

    fn confere_expr(&mut self, t: &Tela, linha: u32, e: &Expr, escopo: &Escopo) {
        let mut chaves = Vec::new();
        match e {
            Expr::Lit(_) => {}
            Expr::Ref(k) | Expr::Padrao(k, _) => chaves.push(k),
            Expr::Interp(partes) => chaves.extend(partes.iter().filter_map(|p| match p {
                Parte::Chave(k) => Some(k),
                Parte::Texto(_) => None,
            })),
            Expr::Lista(v) => v
                .iter()
                .for_each(|x| self.confere_expr(t, linha, x, escopo)),
            Expr::Nao(x) | Expr::Vazio(x, _) => self.confere_expr(t, linha, x, escopo),
            Expr::E(a, b) | Expr::Ou(a, b) | Expr::Senao(a, b) => {
                self.confere_expr(t, linha, a, escopo);
                self.confere_expr(t, linha, b, escopo);
            }
            Expr::Cmp(op, a, b) => {
                self.confere_expr(t, linha, a, escopo);
                self.confere_expr(t, linha, b, escopo);
                if matches!(op, Op::Igual | Op::Diferente) {
                    let nunca = self
                        .nunca_igual(a, b, escopo)
                        .or_else(|| self.nunca_igual(b, a, escopo));
                    if let Some(m) = nunca {
                        let sempre = if *op == Op::Igual { "nunca" } else { "sempre" };
                        let msg = format!("{m}: a comparação {sempre} é verdadeira");
                        self.acusa(&t.caminho, linha, "comparacao-impossivel", msg);
                    }
                }
            }
            Expr::Em(item, lista) => {
                self.confere_expr(t, linha, item, escopo);
                self.confere_expr(t, linha, lista, escopo);
                if let Expr::Lista(v) = &**lista {
                    for x in v {
                        if let Some(m) = self.nunca_igual(item, x, escopo) {
                            let msg = format!("{m}: este caso nunca acontece");
                            self.acusa(&t.caminho, linha, "comparacao-impossivel", msg);
                        }
                    }
                }
            }
            Expr::Se(c, a, b) => {
                self.confere_expr(t, linha, c, escopo);
                self.confere_expr(t, linha, a, escopo);
                if let Some(b) = b {
                    self.confere_expr(t, linha, b, escopo);
                }
            }
            Expr::Chamada(_, pos, nomeados) => {
                for x in pos.iter().chain(nomeados.iter().map(|(_, x)| x)) {
                    self.confere_expr(t, linha, x, escopo);
                }
            }
        }
        for k in chaves {
            if let Caminho::Erro(msg) = self.caminho(k, escopo) {
                self.acusa(&t.caminho, linha, "campo-inexistente", msg);
            }
        }
    }

    /// Por que `dado` nunca é igual ao literal `lit`. O motor compara o texto, então
    /// `@n == "3"` pode valer.
    fn nunca_igual(&self, dado: &Expr, lit: &Expr, escopo: &Escopo) -> Option<String> {
        let (Expr::Ref(k), Expr::Lit(v)) = (dado, lit) else {
            return None;
        };
        let texto = v.texto();
        // `""` e `null` perguntam se há valor, e um dado de execução pode não ter.
        if texto.is_empty() {
            return None;
        }
        let Caminho::De(tipo) = self.caminho(k, escopo) else {
            return None;
        };
        let k = k.trim_start_matches('@');
        match self.tabela.resolve(&tipo)? {
            Tipo::Uniao(casos) if !casos.iter().any(|c| *c == texto) => {
                let dica = sugestao(&texto, casos.iter().map(String::as_str));
                let mostra = Tipo::Uniao(casos.clone());
                Some(format!("`@{k}` é {mostra}, e não \"{texto}\"{dica}"))
            }
            Tipo::Bool if !matches!(&*texto, "true" | "false") => {
                Some(format!("`@{k}` é `bool`, e não \"{texto}\""))
            }
            Tipo::Numero if v.num().is_none() => {
                Some(format!("`@{k}` é `number`, e não \"{texto}\""))
            }
            _ => None,
        }
    }

    /// O tipo de um atributo que é uma expressão só (`{@s.nome}`). Texto misturado é texto.
    fn tipo_do_valor(&self, valor: &str, escopo: &Escopo) -> Option<Tipo> {
        let v = valor.trim();
        let trechos = super::trechos_de_expressao(v);
        match trechos.as_slice() {
            [um] if v.len() == um.len() + 2 => {
                self.tipo_da_expr(&crate::expr::parse(um).ok()?, escopo)
            }
            _ => Some(Tipo::Texto),
        }
    }

    fn tipo_da_expr(&self, e: &Expr, escopo: &Escopo) -> Option<Tipo> {
        match e {
            Expr::Lit(Valor::Bool(_)) => Some(Tipo::Bool),
            Expr::Lit(Valor::Num(_)) => Some(Tipo::Numero),
            Expr::Lit(Valor::Texto(_)) | Expr::Interp(_) => Some(Tipo::Texto),
            Expr::Ref(k) => match self.caminho(k, escopo) {
                Caminho::De(t) => Some(t),
                _ => None,
            },
            Expr::Nao(_)
            | Expr::E(..)
            | Expr::Ou(..)
            | Expr::Cmp(..)
            | Expr::Em(..)
            | Expr::Vazio(..) => Some(Tipo::Bool),
            Expr::Se(_, a, Some(b)) => {
                let (a, b) = (self.tipo_da_expr(a, escopo)?, self.tipo_da_expr(b, escopo)?);
                (a == b).then_some(a)
            }
            Expr::Senao(a, b) => {
                let (a, b) = (self.tipo_da_expr(a, escopo)?, self.tipo_da_expr(b, escopo)?);
                let a = match a {
                    Tipo::Opcional(t) => *t,
                    t => t,
                };
                (a == b).then_some(a)
            }
            Expr::Chamada(nome, ..) => match nome.as_str() {
                "len" | "num" => Some(Tipo::Numero),
                "t" | "lower" | "upper" | "trim" | "date" | "duration" | "percent" => {
                    Some(Tipo::Texto)
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// `match` sobre uma união que deixa um caso de fora e não tem `else`.
    fn confere_match(&mut self, t: &Tela, n: &Node, escopo: &Escopo) {
        let Some(cond) = attr_de(n, "if") else { return };
        let Some(m) = t
            .casos
            .iter()
            .find(|c| c.primeiro.0 == n.line && c.primeiro.1 == cond)
        else {
            return;
        };
        if m.senao {
            return;
        }
        let Ok(Expr::Ref(k)) = crate::expr::parse(&m.sujeito) else {
            return;
        };
        let Caminho::De(tipo) = self.caminho(&k, escopo) else {
            return;
        };
        let Some(Tipo::Uniao(casos)) = self.tabela.resolve(&tipo) else {
            return;
        };
        let falta: Vec<String> = casos
            .iter()
            .filter(|c| !m.literais.iter().any(|v| v.texto() == c.as_str()))
            .map(|c| format!("\"{c}\""))
            .collect();
        if !falta.is_empty() {
            let msg = format!(
                "`match {}` não trata {} e não tem `else`: nesse caso nada aparece",
                m.sujeito,
                falta.join(", ")
            );
            self.acusa(&t.caminho, m.linha, "match-incompleto", msg);
        }
    }

    // — as ações —

    fn le_scripts(&mut self, gvs: &[PathBuf], luaus: &[PathBuf]) {
        for l in luaus {
            if l.to_string_lossy().ends_with(".d.luau") {
                continue;
            }
            let fonte = std::fs::read_to_string(l).unwrap_or_default();
            self.le_script(&chave(l), l, &fonte);
        }
        for p in gvs {
            let Some(t) = self.tela(p) else { continue };
            let mut corpos = Vec::new();
            scripts_em(&t.nodes, &mut corpos);
            for (i, corpo) in corpos.into_iter().enumerate() {
                self.le_script(&format!("{}#script{i}", chave(p)), p, &corpo);
            }
        }
    }

    fn le_script(&mut self, m: &str, arquivo: &Path, fonte: &str) {
        self.modulo(m, arquivo, fonte);
        for funcao in crate::handlers::assinaturas(fonte) {
            let params = funcao
                .anotacoes
                .iter()
                // Um texto num tipo sai em branco da leitura das assinaturas.
                .map(|a| (!a.contains('"')).then(|| ler_solto(a)).flatten())
                .collect::<Vec<_>>()
                .into_iter()
                .map(|t| Some(self.qualifica(t?, m, arquivo, fonte).0))
                .collect();
            self.scripts.push(DeScript {
                nome: funcao.nome,
                params,
            });
        }
    }

    /// Os parâmetros anotados do handler, já com o tipo resolvido; `None` por posição sem
    /// anotação. Só quando não há dúvida de qual função é.
    fn parametros(&mut self, t: &Tela, handler: &str) -> Vec<Option<Tipo>> {
        if let Some(vm) = &t.vm
            && vm.e_comando(handler)
        {
            let textos = crate::ferramentas::parametros_do_comando(&vm.fonte, handler);
            let arquivo = arquivo_do_vm(vm, t);
            self.modulo(&vm.arquivo, &arquivo, &vm.fonte);
            // O primeiro parâmetro é o `vm`.
            return textos
                .iter()
                .skip(1)
                .map(|a| {
                    let tipo = ler_solto(a)?;
                    Some(self.qualifica(tipo, &vm.arquivo, &arquivo, &vm.fonte).0)
                })
                .collect();
        }
        // Qual é o comando depende de quem usa a peça; uma função de módulo com o
        // mesmo nome não é ele.
        if t.do_pai {
            return Vec::new();
        }
        let mut achadas = self.scripts.iter().filter(|s| s.nome == handler);
        match (achadas.next(), achadas.next()) {
            (Some(s), None) => s.params.clone(),
            _ => Vec::new(),
        }
    }

    fn confere_acao(
        &mut self,
        t: &Tela,
        linha: u32,
        handler: &str,
        args: &[Expr],
        escopo: &Escopo,
    ) {
        let params = self.parametros(t, handler);
        for (i, (arg, esperado)) in args.iter().zip(&params).enumerate() {
            let (Expr::Ref(k), Some(esperado)) = (arg, esperado) else {
                continue;
            };
            let Caminho::De(dado) = self.caminho(k, escopo) else {
                continue;
            };
            let motivo = match (self.tabela.resolve(&dado), self.tabela.resolve(esperado)) {
                // Até o handler o valor vai com o tipo: aqui nada é convertido.
                (Some(a), Some(b))
                    if matches!(a, Tipo::Texto | Tipo::Numero | Tipo::Bool | Tipo::Uniao(_))
                        && matches!(b, Tipo::Texto | Tipo::Numero | Tipo::Bool)
                        && a != b
                        && !matches!((a, b), (Tipo::Uniao(_), Tipo::Texto)) =>
                {
                    Some(format!("é `{dado}`, e se espera `{esperado}`"))
                }
                _ => self.tabela.cabe(&dado, esperado).err(),
            };
            if let Some(m) = motivo {
                let msg = format!(
                    "o argumento {} de `{handler}` (`@{}`) não serve na assinatura: {m}",
                    i + 1,
                    k.trim_start_matches('@')
                );
                self.acusa(&t.caminho, linha, "argumento-incompativel", msg);
            }
        }
    }
}

// — a exportação (`glacier check --tipos`) —

/// O que o `ctx.d.luau` ganha com os tipos da tela.
#[derive(Default)]
pub(crate) struct Exportados {
    /// Os `type` escritos em `.gv`: nome → (arquivo, tipo em Luau).
    pub tipos: BTreeMap<String, (PathBuf, String)>,
    /// `nome: T` de cada arquivo: (nome, é estado, tipo em Luau).
    pub campos: HashMap<PathBuf, Vec<(String, bool, String)>>,
    /// O `state` anotado do ViewModel de cada arquivo.
    pub do_vm: HashMap<PathBuf, HashMap<String, String>>,
}

pub(crate) fn exportar(raiz: &Path, gvs: &[PathBuf]) -> Exportados {
    let mut c = Conferente::novo(raiz, gvs, false);
    let mut out = Exportados::default();
    let telas: Vec<Rc<Tela>> = gvs.iter().filter_map(|p| c.tela(p)).collect();
    // Um nome sai uma vez. O segundo arquivo com o mesmo nome e outra forma fica por
    // extenso onde é usado.
    let mut exportados = HashSet::new();
    let mut vistos = HashSet::new();
    for t in &telas {
        for d in &t.tipos {
            if matches!(d.origem, OrigemDoTipo::Aqui(_)) && vistos.insert(d.nome.clone()) {
                exportados.insert(format!("{}#{}", chave(&t.caminho), d.nome));
            }
        }
    }
    for t in &telas {
        for d in &t.tipos {
            let q = format!("{}#{}", chave(&t.caminho), d.nome);
            if exportados.contains(&q)
                && let Some(tipo) = c.tabela.0.get(&q)
            {
                let texto = c.tabela.luau(tipo, &exportados);
                out.tipos.insert(d.nome.clone(), (t.caminho.clone(), texto));
            }
        }
        let contratos = c.contratos(t);
        let campos = std::iter::once(&contratos.raiz)
            .chain(contratos.por_nome.values())
            .flatten()
            .filter(|f| f.anotado)
            .filter_map(|f| {
                let tipo = f.tipo.as_ref()?;
                Some((f.nome.clone(), f.estado, c.tabela.luau(tipo, &exportados)))
            })
            .collect();
        out.campos.insert(t.caminho.clone(), campos);
        if let Some(vm) = &t.vm {
            let anotacoes = anotacoes_do_estado(&vm.fonte);
            let tipos = c.estado_do_viewmodel(t);
            out.do_vm.insert(
                t.caminho.clone(),
                tipos
                    .iter()
                    .filter(|(n, _)| anotacoes.contains_key(*n))
                    .map(|(n, tipo)| (n.clone(), tipo.clone()))
                    // De uma consulta vai só o tipo do `data`.
                    .chain(c.dados_das_consultas(t))
                    .map(|(n, tipo)| (n, c.tabela.luau(&tipo, &exportados)))
                    .collect(),
            );
        }
    }
    out
}

// — leitura —

fn ler(src: String, caminho: &Path) -> Option<Tela> {
    let mut p = Parser::new(&src).com_leitura(super::leitura_de_arquivo(caminho));
    let nodes = p.file().ok()?;
    let vm = viewmodel_em(&nodes)
        .and_then(|a| crate::viewmodel::ler_por_arquivo(&crate::asset_source::arc_disk(), &a).ok());
    let Parser {
        tipos,
        anotados,
        casos,
        ..
    } = p;
    let links = crate::ferramentas::links_de_import(&src);
    let par = |l: &crate::ferramentas::LinkDeImport| (nome_do_import(l), l.href.clone());
    Some(Tela {
        caminho: caminho.to_path_buf(),
        globais: links.iter().filter(|l| l.global).map(par).collect(),
        imports: links.iter().map(par).collect(),
        nodes,
        tipos,
        anotados,
        casos,
        vm,
        do_pai: crate::ferramentas::e_scope_parent(&src),
    })
}

/// O `src` do ViewModel, já resolvido pelo dessugar.
fn viewmodel_em(nodes: &[Node]) -> Option<String> {
    nodes.iter().find_map(|n| {
        (n.tag == "viewmodel")
            .then(|| attr_de(n, "src").map(str::to_string))
            .flatten()
            .or_else(|| viewmodel_em(&n.children))
    })
}

/// Os módulos que o ViewModel e os scripts da tela pedem.
fn modulos_da_tela(t: &Tela) -> HashSet<String> {
    let mut fontes = Vec::new();
    scripts_em(&t.nodes, &mut fontes);
    let mut out = HashSet::new();
    let mut junta = |fonte: &str, de: &Path| {
        out.extend(
            requires(fonte)
                .values()
                .filter_map(|r| crate::luau::arquivo_do_require(de, r))
                .map(|p| chave(&p)),
        );
    };
    for f in &fontes {
        junta(f, &t.caminho);
    }
    if let Some(vm) = &t.vm {
        junta(&vm.fonte, &arquivo_do_vm(vm, t));
    }
    out
}

/// O arquivo de que os `require` do ViewModel são relativos.
fn arquivo_do_vm(vm: &Declaracao, t: &Tela) -> PathBuf {
    if vm.arquivo.contains("#viewmodel-") {
        t.caminho.clone()
    } else {
        PathBuf::from(&vm.arquivo)
    }
}

fn scripts_em(nodes: &[Node], out: &mut Vec<String>) {
    for n in nodes {
        if n.tag == "script" && attr_de(n, "lang").is_none_or(|l| l.contains("lua")) {
            out.extend(n.text.as_ref().map(|t| t.value.clone()));
        }
        scripts_em(&n.children, out);
    }
}

fn contratos_em(nodes: &[Node], t: &Tela, do_vm: &HashMap<String, Tipo>, out: &mut Contratos) {
    for n in nodes {
        if n.tag == "component" {
            let raiz = attr_de(n, "name").is_none();
            let campos: Vec<Campo> = n
                .children
                .iter()
                .filter(|c| c.tag == "props")
                .flat_map(|p| p.children.iter())
                .filter(|p| p.tag == "prop")
                .filter_map(|p| campo(p, t, raiz.then_some(do_vm)))
                .collect();
            match attr_de(n, "name") {
                Some(nome) => {
                    out.por_nome.insert(nome.to_string(), campos);
                }
                None => out.raiz = campos,
            }
        }
        contratos_em(&n.children, t, do_vm, out);
    }
}

fn campo(p: &Node, t: &Tela, do_vm: Option<&HashMap<String, Tipo>>) -> Option<Campo> {
    let nome = attr_de(p, "name").filter(|n| !n.is_empty())?.to_string();
    let estado = attr_de(p, "estado").is_some();
    let anotado = t
        .anotados
        .iter()
        .find(|a| a.linha == p.line && a.nome == nome);
    let tipo = match anotado {
        Some(a) => Some(qualificado(&a.tipo, t)),
        // Só o `state` do ViewModel tem linha nenhuma no `.gv` dizendo o tipo.
        None if t.vm.is_some() && do_vm.is_some() && estado => {
            do_vm.and_then(|d| d.get(&nome)).cloned()
        }
        None => attr_de(p, "type")
            .and_then(TipoProp::parse)
            .map(Tipo::do_raso)
            // `state { nome = "" }`: um texto vazio não promete que será sempre texto.
            .filter(|t| !(estado && *t == Tipo::Texto)),
    };
    Some(Campo {
        nome,
        linha: p.line,
        estado,
        tipo,
        anotado: anotado.is_some(),
    })
}

fn qualificado(tipo: &Tipo, t: &Tela) -> Tipo {
    let base = chave(&t.caminho);
    let mut tipo = tipo.clone();
    tipo.renomeia(&|n| nome_na_tela(t, &base, n));
    tipo
}

/// O nome qualificado de um tipo que a tela cita: o do arquivo, ou o do motor.
fn nome_na_tela(t: &Tela, base: &str, nome: &str) -> String {
    let do_arquivo = t.tipos.iter().any(|d| d.nome == nome);
    do_motor(nome)
        .filter(|_| !do_arquivo)
        .unwrap_or_else(|| format!("{base}#{nome}"))
}

/// A chave de um arquivo na tabela: a mesma por qualquer caminho que chegue a ele.
fn chave(p: &Path) -> String {
    p.canonicalize()
        .unwrap_or_else(|_| p.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn nome_do_import(l: &crate::ferramentas::LinkDeImport) -> String {
    l.nome.clone().unwrap_or_else(|| {
        let stem = crate::file_stem(&l.href);
        crate::ferramentas::nome_de_arquivo(stem.strip_suffix(".component").unwrap_or(&stem))
    })
}

/// `; você quis dizer `x`?`, se algum nome está perto o bastante.
fn sugestao<'a>(nome: &str, outros: impl Iterator<Item = &'a str>) -> String {
    let n = nome.chars().count();
    let teto = if n <= 3 { 1 } else { (n / 3).max(2) };
    outros
        .map(|o| (distancia(nome, o), o))
        .filter(|(d, _)| *d <= teto)
        .min()
        .map_or_else(String::new, |(_, o)| format!("; você quis dizer `{o}`?"))
}

/// `salvar({json(@a, 1)})` → o nome e os argumentos.
fn chamada(valor: &str) -> Option<(&str, Vec<Expr>)> {
    let (nome, resto) = valor.split_once('(')?;
    let dentro = resto.strip_prefix('{')?.strip_suffix("})")?;
    if nome.is_empty() || !nome.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    match crate::expr::parse(dentro).ok()? {
        Expr::Chamada(f, pos, _) if f == "json" => Some((nome, pos)),
        _ => None,
    }
}

/// `local X = require("…")` de um módulo: nome local → o que foi pedido.
fn requires(fonte: &str) -> HashMap<String, String> {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r#"(?m)^\s*local\s+(\w+)\s*=\s*require\s*\(?\s*["']([^"']+)["']"#)
            .expect("regex")
    })
    .captures_iter(fonte)
    .map(|c| (c[1].to_string(), c[2].to_string()))
    .collect()
}

/// Os arquivos que um módulo carrega, na ordem dos caminhos.
fn requires_de(fonte: &str, arquivo: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = requires(fonte)
        .values()
        .filter_map(|r| crate::luau::arquivo_do_require(arquivo, r))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// `state = { itens = json.array({}) :: { Servico } }`: campo → a anotação.
fn anotacoes_do_estado(fonte: &str) -> HashMap<String, String> {
    let cs: Vec<char> = fonte.chars().collect();
    tabela_do_modulo(&cs, "state")
        .map(|corpo| anotacoes_da_tabela(&corpo))
        .unwrap_or_default()
}

/// `app_store("painel", { linhas = json.array({}) :: { Linha } })`: store → campo → a
/// anotação.
fn anotacoes_dos_stores(fonte: &str) -> HashMap<String, HashMap<String, String>> {
    let mut out = HashMap::new();
    if !fonte.contains("app_store") {
        return out;
    }
    let cs: Vec<char> = fonte.chars().collect();
    let abre =
        regex::Regex::new(r#"^app_store\s*\(\s*["']([^"']+)["']\s*,\s*\{"#).expect("regex fixa");
    let mut i = 0;
    while i < cs.len() {
        if let Some(fim) = pula_texto(&cs, i) {
            i = fim;
            continue;
        }
        let palavra = i == 0 || !(cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], '_' | '.'));
        if palavra && cs[i] == 'a' {
            let trecho: String = cs[i..].iter().take(200).collect();
            if let Some(c) = abre.captures(&trecho) {
                let depois = i + c[0].chars().count();
                if let Some(corpo) = miolo(&cs, depois) {
                    out.insert(c[1].to_string(), anotacoes_da_tabela(&corpo));
                }
                i = depois;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// O miolo de uma tabela: campo → o tipo depois do `::`.
fn anotacoes_da_tabela(corpo: &str) -> HashMap<String, String> {
    split_top(corpo, ',')
        .iter()
        .flat_map(|c| split_top(c, ';'))
        .filter_map(|c| {
            let (nome, valor) = c.split_once('=')?;
            let (_, tipo) = valor.rsplit_once("::")?;
            Some((nome.trim().to_string(), tipo.trim().to_string()))
        })
        // O `::` de dentro de um valor (`f(x :: T)`) deixa um resto que não é tipo.
        .filter(|(_, t)| ler_solto(t).is_some())
        .collect()
}

/// `queries = { produtos = { run = function(vm, signal): { Produto } … } }`: consulta → o
/// retorno anotado do `run`.
fn retornos_das_consultas(fonte: &str) -> HashMap<String, Tipo> {
    let cs: Vec<char> = fonte.chars().collect();
    let Some(corpo) = tabela_do_modulo(&cs, "queries") else {
        return HashMap::new();
    };
    let run = regex::Regex::new(r"\brun\s*=\s*function\s*\([^)]*\)\s*:\s*").expect("regex fixa");
    split_top(&corpo, ',')
        .iter()
        .filter_map(|c| {
            let (nome, valor) = c.split_once('=')?;
            let resto = &valor[run.find(valor)?.end()..];
            // O tipo vai até o fim da linha, ou até a chave que ele abriu fechar.
            let mut prof = 0i32;
            let fim = resto
                .char_indices()
                .find(|(_, ch)| {
                    match ch {
                        '{' | '(' | '[' => prof += 1,
                        '}' | ')' | ']' => prof -= 1,
                        _ => {}
                    }
                    *ch == '\n' && prof <= 0
                })
                .map_or(resto.len(), |(i, _)| i);
            Some((nome.trim().to_string(), ler_solto(resto[..fim].trim())?))
        })
        .collect()
}

/// O miolo de `<nome> = { … }` do módulo (`state`, `queries`), sem comentários.
fn tabela_do_modulo(cs: &[char], nome: &str) -> Option<String> {
    let nome: Vec<char> = nome.chars().collect();
    let espaco = |mut j: usize| {
        while cs.get(j).is_some_and(|c| c.is_whitespace()) {
            j += 1;
        }
        j
    };
    let mut i = 0;
    while i < cs.len() {
        if let Some(fim) = pula_texto(cs, i) {
            i = fim;
            continue;
        }
        let palavra = cs[i..].starts_with(&nome)
            && (i == 0 || !(cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], '_' | '.')));
        if palavra {
            let igual = espaco(i + nome.len());
            let abre = espaco(igual + 1);
            if cs.get(igual) == Some(&'=') && cs.get(abre) == Some(&'{') {
                return miolo(cs, abre + 1);
            }
        }
        i += 1;
    }
    None
}

/// De `i`, logo depois de um `{`, até o `}` que o fecha, sem comentários.
fn miolo(cs: &[char], mut i: usize) -> Option<String> {
    let mut prof = 0i32;
    let mut out = String::new();
    while i < cs.len() {
        if let Some(fim) = pula_texto(cs, i) {
            if cs[i] != '-' {
                out.extend(&cs[i..fim]);
            }
            i = fim;
            continue;
        }
        match cs[i] {
            '{' => prof += 1,
            '}' if prof == 0 => return Some(out),
            '}' => prof -= 1,
            _ => {}
        }
        out.push(cs[i]);
        i += 1;
    }
    None
}

/// Se em `i` começa um comentário ou um texto entre aspas, onde ele acaba.
fn pula_texto(cs: &[char], mut i: usize) -> Option<usize> {
    if cs[i..].starts_with(&['-', '-']) {
        let bloco = cs[i..].starts_with(&['-', '-', '[', '[']);
        while i < cs.len() {
            if bloco && cs[i..].starts_with(&[']', ']']) {
                return Some(i + 2);
            }
            if !bloco && cs[i] == '\n' {
                break;
            }
            i += 1;
        }
        return Some(i);
    }
    let q @ ('"' | '\'' | '`') = cs[i] else {
        return None;
    };
    i += 1;
    while i < cs.len() && cs[i] != q {
        i += if cs[i] == '\\' { 2 } else { 1 };
    }
    Some((i + 1).min(cs.len()))
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Escreve os arquivos numa pasta e devolve o que a conferência acusa, em ordem.
    fn acha_em(nome: &str, arquivos: &[(&str, &str)]) -> Vec<(String, u32, &'static str, String)> {
        let dir = pasta(nome, arquivos);
        let lista = |ext: &str| -> Vec<PathBuf> {
            arquivos
                .iter()
                .filter(|(n, _)| n.ends_with(ext))
                .map(|(n, _)| dir.join(n))
                .collect()
        };
        for p in lista(".gv") {
            let src = std::fs::read_to_string(&p).unwrap();
            let mut lido = Parser::new(&src).com_leitura(crate::gv::leitura_de_arquivo(&p));
            if let Err(e) = lido.file() {
                panic!("{}:{}: {}", p.display(), e.line, e.msg);
            }
        }
        let out = conferir(&dir, &lista(".gv"), &lista(".luau"), true)
            .into_iter()
            .map(|p| {
                let nome = p
                    .arquivo
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                (nome, p.linha, p.codigo, p.msg)
            })
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        out
    }

    fn pasta(nome: &str, arquivos: &[(&str, &str)]) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("glacier_tipagem_{nome}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (n, s) in arquivos {
            let p = dir.join(n);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, s).unwrap();
        }
        dir
    }

    const CABECA: &str = "type Servico = {\n  id: number\n  nome: string\n  situacao: \"live\" | \"stopped\" | \"failed\"\n  dono: { email: string }?\n}\ncomponent {\n  props {\n    servicos: {Servico}\n    um: Servico\n    compacto: bool = false\n    porta: number = 80\n    mapa: { [string]: Servico }\n  }\n  state {\n    filtro: string = \"\"\n    escolhido: Servico? = null\n  }\n  column {\n";

    /// `corpo` entra na linha 20 de uma tela com props e state anotados.
    fn acha(nome: &str, corpo: &str) -> Vec<(u32, &'static str, String)> {
        let src = format!("{CABECA}{corpo}\n  }}\n}}\n");
        acha_em(nome, &[("t.component.gv", &src)])
            .into_iter()
            .map(|(_, l, c, m)| (l, c, m))
            .collect()
    }

    #[track_caller]
    fn uma(achados: Vec<(u32, &'static str, String)>, linha: u32, codigo: &str, trecho: &str) {
        assert_eq!(achados.len(), 1, "{achados:?}");
        let (l, c, m) = &achados[0];
        assert_eq!((*l, *c), (linha, codigo), "{m}");
        assert!(m.contains(trecho), "{m}");
    }

    #[test]
    fn os_tipos_do_video_ja_vem_no_motor() {
        let tela = |corpo: &str| {
            format!(
                "component {{\n  state {{\n    filme: VideoState? = null\n    faixas: VideoTracks? = null\n  }}\n  column {{\n{corpo}\n  }}\n}}\n"
            )
        };
        let certa = tela(
            "    video(name = f, ::state = @filme, ::tracks = @faixas)\n    if @filme.status == \"playing\" { text(@filme.position) }\n    each @faixas.audio as a (key = id) { text(@a.lang) }",
        );
        let achados = acha_em("video_certa", &[("t.component.gv", &certa)]);
        assert!(achados.is_empty(), "{achados:?}");
        for (nome, corpo, trecho) in [
            ("video_campo", "    text(@filme.posicao)", "posicao"),
            (
                "video_status",
                "    if @filme.status == \"tocando\" { text(\"x\") }",
                "tocando",
            ),
            (
                "video_faixa",
                "    each @faixas.audio as a (key = id) { text(@a.idioma) }",
                "idioma",
            ),
        ] {
            let achados = acha_em(nome, &[("t.component.gv", &tela(corpo))]);
            assert_eq!(achados.len(), 1, "{achados:?}");
            assert!(achados[0].3.contains(trecho), "{achados:?}");
        }
        // No ViewModel, e um tipo do app com o mesmo nome.
        let vm = "component {\n  viewmodel {\n    return { state = { filme = {} :: VideoState } }\n  }\n  text(@filme.posicao)\n}\n";
        assert_eq!(acha_em("video_vm", &[("t.component.gv", vm)]).len(), 1);
        let meu = "type VideoState = { posicao: number }\ncomponent {\n  props { filme: VideoState }\n  text(@filme.posicao)\n}\n";
        assert!(acha_em("video_meu", &[("t.component.gv", meu)]).is_empty());
    }

    #[test]
    fn a_tela_certa_nao_acusa_nada() {
        let corpo = r#"
    text(@um.nome)
    text("{@servicos.0.nome} e @um.id")
    text(@mapa.qualquer.nome)
    text(@escolhido.dono.email ?? "sem dono")
    if @escolhido == null || @um.situacao != "" { text("x") }
    if @porta == "80" || @compacto == "true" { text("y") }
    if @um.situacao in ["live", "failed"] { text("z") }
    each @servicos as s (key = id) {
      text(@s.nome, class:apagado = @s.situacao == "stopped")
      if @s.__dragging { text("arrastando") }
      match @s.situacao {
        "live" { text("a") }
        "stopped", "failed" { text("b") }
      }
      each @s.dono as nada { text("w") }
    }
    row(each = @servicos as r, key = nome) { text(@r.nome) }
    each @desconhecida as d (key = id) { text(@d.qualquer.coisa) }
"#;
        // `@s.dono` é um objeto: a única acusação esperada.
        uma(acha("certa", corpo), 35, "each-sem-lista", "@s.dono");
    }

    #[test]
    fn campo_inexistente_com_o_nome_mais_proximo() {
        uma(
            acha("campo", "each @servicos as s {\n  text(@s.nmoe)\n}"),
            21,
            "campo-inexistente",
            "você quis dizer `nome`?",
        );
        uma(
            acha("campo_texto", "text(\"serviço @um.nmoe aqui\")"),
            20,
            "campo-inexistente",
            "`Servico` não tem o campo `nmoe`",
        );
        uma(
            acha("campo_fundo", "text(@escolhido.dono.telefone)"),
            20,
            "campo-inexistente",
            "telefone",
        );
        uma(
            acha("campo_lista", "text(@servicos.nome)"),
            20,
            "campo-inexistente",
            "é uma lista",
        );
        uma(
            acha("campo_num", "text(@porta.x)"),
            20,
            "campo-inexistente",
            "não tem campos",
        );
    }

    #[test]
    fn each_sobre_o_que_nao_e_lista_e_key_que_nao_e_campo() {
        uma(
            acha("each", "each @um as s { text(\"a\") }"),
            20,
            "each-sem-lista",
            "Servico",
        );
        uma(
            acha("each_txt", "each @filtro as s { text(\"a\") }"),
            20,
            "each-sem-lista",
            "string",
        );
        uma(
            acha("key", "each @servicos as s (key = idd) { text(\"a\") }"),
            20,
            "campo-inexistente",
            "você quis dizer `id`?",
        );
        uma(
            acha(
                "key_curta",
                "text(\"a\", each = @servicos as s, key = uuid)",
            ),
            20,
            "campo-inexistente",
            "`uuid`",
        );
    }

    #[test]
    fn comparacao_que_nunca_da_verdadeiro() {
        uma(
            acha("cmp", "if @um.situacao == \"liv\" { text(\"a\") }"),
            20,
            "comparacao-impossivel",
            "você quis dizer `live`?",
        );
        uma(
            acha(
                "cmp_in",
                "text(\"a\", if = @um.situacao in [\"live\", \"parado\"])",
            ),
            20,
            "comparacao-impossivel",
            "parado",
        );
        uma(
            acha("cmp_num", "if @porta != \"abc\" { text(\"a\") }"),
            20,
            "comparacao-impossivel",
            "sempre",
        );
        uma(
            acha("cmp_bool", "if @compacto == \"sim\" { text(\"a\") }"),
            20,
            "comparacao-impossivel",
            "bool",
        );
    }

    #[test]
    fn match_que_esquece_um_caso() {
        uma(
            acha(
                "match",
                "\nmatch @um.situacao {\n  \"live\" { text(\"a\") }\n  \"failed\" { text(\"b\") }\n}",
            ),
            21,
            "match-incompleto",
            "\"stopped\"",
        );
        assert!(
            acha(
                "match_else",
                "match @um.situacao {\n  \"live\" { text(\"a\") }\n  else { text(\"b\") }\n}"
            )
            .is_empty()
        );
    }

    #[test]
    fn prop_de_tipo_incompativel_pela_forma() {
        let filho = "type Curto = { nome: string }\ntype Outro = { nome: string, porta: number }\ncomponent {\n  props {\n    itens: {Curto} = []\n    um: Curto? = null\n    outro: Outro? = null\n    nivel: \"alto\" | \"baixo\" = \"alto\"\n    aberto: bool = false\n    titulo: string = \"\"\n    ao_abrir: action?\n  }\n  text(@titulo)\n}\n";
        let usa = |nome: &str, uso: &str| {
            let src = format!(
                "component {{\n  resources {{ link(rel = import, href = \"f.component.gv\", as = Filho) }}\n{}  Filho({uso})\n  }}\n}}\n",
                CABECA.split_once("component {\n").unwrap().1
            );
            let src = format!("{}{src}", CABECA.split_once("component {\n").unwrap().0);
            acha_em(nome, &[("t.component.gv", &src), ("f.component.gv", filho)])
                .into_iter()
                .map(|(_, l, c, m)| (l, c, m))
                .collect::<Vec<_>>()
        };
        for (i, certo) in [
            "itens = @servicos, um = @um, titulo = @porta, aberto = @compacto",
            "um = @escolhido, nivel = baixo, ao_abrir = abrir(@um.nome)",
            "titulo = \"n {@porta}\", aberto = @porta > 3, itens = @sem_tipo",
            "titulo = @filtro ?? \"x\"",
        ]
        .into_iter()
        .enumerate()
        {
            let achados = usa(&format!("prop_ok{i}"), certo);
            assert!(achados.is_empty(), "{certo}: {achados:?}");
        }
        for (i, (errado, trecho)) in [
            ("itens = @um", "se espera `{Curto}`"),
            ("um = @servicos", "`um`"),
            ("outro = @um", "não tem o campo `porta`"),
            ("nivel = altoo", "você quis dizer `alto`?"),
            ("aberto = @porta", "`aberto`"),
            ("um = @filtro", "`um`"),
        ]
        .into_iter()
        .enumerate()
        {
            uma(
                usa(&format!("prop_err{i}"), errado),
                21,
                "tipo-incompativel",
                trecho,
            );
        }
    }

    #[test]
    fn nome_repetido_e_valor_inicial_errado() {
        let achados = acha_em(
            "repetido",
            &[(
                "t.component.gv",
                "component {\n  props {\n    a: string\n    n: number = abc\n  }\n  state {\n    a: string = \"\"\n  }\n  text(@a)\n}\n",
            )],
        );
        let codigos: Vec<_> = achados.iter().map(|(_, l, c, _)| (*l, *c)).collect();
        assert_eq!(
            codigos,
            [(7, "nome-repetido"), (4, "tipo-incompativel")],
            "{achados:?}"
        );
    }

    const MODELO: &str = "--!strict\nexport type Servico = {\n  id: number,\n  nome: string,\n  avisa: (string) -> (),\n}\ntype Interno = { x: number }\nlocal M = {}\nfunction M.novo(): Servico return nil :: any end\nreturn M\n";

    #[test]
    fn tipo_do_modulo_luau() {
        let t = |cabeca: &str, corpo: &str| {
            format!("{cabeca}\ncomponent {{\n  props {{ um: Servico }}\n  text({corpo})\n}}\n")
        };
        let src = t("type Servico from \"models/s.luau\"", "@um.nome");
        let achados = acha_em(
            "mod_ok",
            &[("t.component.gv", &src), ("models/s.luau", MODELO)],
        );
        // Só o aviso do que ficou de fora, com o motivo.
        assert_eq!(achados.len(), 1, "{achados:?}");
        assert_eq!(achados[0].2, "tipo-fora-do-subconjunto");
        assert!(achados[0].3.contains("campo `avisa`"), "{}", achados[0].3);

        for (i, (cabeca, corpo, linha, codigo, trecho)) in [
            (
                "type Servico from \"models/s.luau\"",
                "@um.nmoe",
                4,
                "campo-inexistente",
                "nome",
            ),
            (
                "type Servico from \"models/z.luau\"",
                "@um.x",
                1,
                "tipo-importado",
                "não existe",
            ),
            (
                "type Servic from \"models/s.luau\"",
                "@um.x",
                1,
                "tipo-importado",
                "você quis dizer `Servico`?",
            ),
            (
                "type Interno from \"models/s.luau\"",
                "@um.x",
                1,
                "tipo-importado",
                "não é `export type`",
            ),
            (
                "type Servico = { id: number, nome: string, avisa: any }",
                "@um.nome",
                1,
                "tipo-repetido",
                "models/s.luau",
            ),
            ("", "@um.x", 3, "tipo-desconhecido", "`Servico`"),
        ]
        .into_iter()
        .enumerate()
        {
            let src = t(cabeca, corpo);
            let achados = acha_em(
                &format!("mod{i}"),
                &[("t.component.gv", &src), ("models/s.luau", MODELO)],
            );
            assert!(
                achados
                    .iter()
                    .any(|(_, l, c, m)| (*l, *c) == (linha, codigo) && m.contains(trecho)),
                "{cabeca}: {achados:?}"
            );
        }
    }

    #[test]
    fn o_mesmo_nome_num_modulo_sem_relacao_nao_e_repeticao() {
        let src = |script: &str| {
            format!(
                "type Servico = {{ nome: string }}\ncomponent {{\n  props {{ um: Servico }}\n  text(@um.nome)\n{script}}}\n"
            )
        };
        let com = |nome: &str, script: &str| {
            let tela = src(script);
            acha_em(
                nome,
                &[("t.component.gv", &tela), ("models/s.luau", MODELO)],
            )
        };
        let solto = com("homonimo", "");
        assert!(solto.is_empty(), "{solto:?}");
        let usa = com(
            "homonimo_usado",
            "  script \"\"\"\n    local S = require(\"models/s\")\n  \"\"\"\n",
        );
        assert_eq!(usa.len(), 1, "{usa:?}");
        assert_eq!((usa[0].1, usa[0].2), (1, "tipo-repetido"));
    }

    #[test]
    fn consulta_tem_status_fechado_e_o_dado_do_run() {
        let tela = |corpo: &str| {
            format!(
                "component {{\n  viewmodel {{\n    local S = require(\"models/s\")\n    return {{\n      queries = {{\n        lista = {{\n          debounce = 200,\n          run = function(vm, signal): {{ S.Servico }}\n            local a, b = 1, 2\n            return fetch(\"x\", {{ signal = signal }})\n          end,\n        }},\n        solta = {{ run = function(vm) end }},\n      }},\n    }}\n  }}\n  column {{\n{corpo}\n  }}\n}}\n"
            )
        };
        let com = |nome: &str, corpo: &str| {
            acha_em(
                nome,
                &[("t.component.gv", &tela(corpo)), ("models/s.luau", MODELO)],
            )
        };
        let certo = "    match @lista.status {\n      \"loading\" { text(\"…\") }\n      \"error\" { text(@lista.error) }\n      \"ready\" { each @lista.data as s { text(@s.nome) } }\n    }\n    each @solta.data as x { text(@x.qualquer) }\n    text(\"…\", if = @solta.refreshing)";
        let achados = com("consulta_certa", certo);
        assert!(achados.is_empty(), "{achados:?}");
        for (i, (corpo, codigo, trecho)) in [
            (
                "    match @lista.status {\n      \"loading\" { text(\"…\") }\n      \"ready\" { text(\"ok\") }\n    }",
                "match-incompleto",
                "\"error\"",
            ),
            (
                "    each @lista.data as s { text(@s.nmoe) }",
                "campo-inexistente",
                "nome",
            ),
            (
                "    text(\"x\", if = @lista.status == \"redy\")",
                "comparacao-impossivel",
                "ready",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let achados = com(&format!("consulta{i}"), corpo);
            assert!(
                achados
                    .iter()
                    .any(|(_, _, c, m)| *c == codigo && m.contains(trecho)),
                "{corpo}: {achados:?}"
            );
        }
    }

    #[test]
    fn viewmodel_anotado_e_argumento_de_comando() {
        let tela = |corpo: &str| {
            format!(
                "component {{\n  viewmodel {{\n    --!strict\n    local S = require(\"models/s\")\n    return {{\n      state = {{\n        itens = json.array({{}}) :: {{ S.Servico }}, -- a lista\n        solta = json.array({{}}),\n        aberto = false,\n        nome = \"\",\n      }},\n      commands = {{\n        abrir = function(vm, s: S.Servico) end,\n        marcar = {{ run = function(vm, id: number) end }},\n      }},\n    }}\n  }}\n  column {{\n    each @itens as i {{\n      {corpo}\n    }}\n    each @solta as x {{ text(@x.qualquer) }}\n    text(@nome.x)\n  }}\n}}\n"
            )
        };
        let com = |nome: &str, corpo: &str| {
            acha_em(
                nome,
                &[("t.component.gv", &tela(corpo)), ("models/s.luau", MODELO)],
            )
            .into_iter()
            .map(|(_, l, c, m)| (l, c, m))
            .collect::<Vec<_>>()
        };
        for (i, certo) in [
            "text(@i.nome)",
            "button(@i.nome, on_click = abrir(@i))",
            "button(@i.nome, on_click = marcar(@i.id))",
        ]
        .into_iter()
        .enumerate()
        {
            let achados = com(&format!("vm_ok{i}"), certo);
            assert!(achados.is_empty(), "{certo}: {achados:?}");
        }
        uma(
            com("vm1", "text(@i.nmoe)"),
            20,
            "campo-inexistente",
            "Servico",
        );
        uma(
            com("vm2", "button(@i.nome, on_click = abrir(@i.nome))"),
            20,
            "argumento-incompativel",
            "`S.Servico`"
                .trim_start_matches("`S.")
                .trim_end_matches('`'),
        );
        uma(
            com("vm3", "button(@i.nome, on_click = marcar(@i.nome))"),
            20,
            "argumento-incompativel",
            "number",
        );
    }

    const STORES: &str = r#"--!strict
local S = require("./s")
-- app_store("painel", { itens = 1 :: { S.Outro } }) num comentário não conta.
export type Linha = { cor: string }
local M = {}
M.painel = app_store("painel", {
    itens = json.array({}) :: { S.Servico }, -- { a lista }
    linhas = json.array {} :: { Linha },
    solta = json.array({}),
    ativo = false,
})
M.outro = app_store("outro", { itens = json.array({}) :: { Linha } })
return M
"#;

    #[test]
    fn a_lista_de_um_store_tem_o_tipo_anotado_no_modulo_dele() {
        let tela = |corpo: &str| {
            format!(
                "component {{\n  viewmodel {{\n    local Lojas = require(\"models/ponte\")\n    return {{ store = Lojas.painel }}\n  }}\n  column {{\n    {corpo}\n  }}\n}}\n"
            )
        };
        let com = |nome: &str, corpo: &str| {
            acha_em(
                nome,
                &[
                    ("t.component.gv", &tela(corpo)),
                    // O ViewModel carrega um módulo que só repassa o dos stores.
                    (
                        "models/ponte.luau",
                        "local L = require(\"./lojas\")\nreturn L\n",
                    ),
                    ("models/lojas.luau", STORES),
                    ("models/s.luau", MODELO),
                ],
            )
            .into_iter()
            .map(|(_, l, c, m)| (l, c, m))
            .collect::<Vec<_>>()
        };
        let certo = "each @itens as i { text(@i.nome) }\n    each @linhas as l { text(@l.cor) }\n    each @solta as x { text(@x.qualquer) }";
        let achados = com("store_certo", certo);
        assert!(achados.is_empty(), "{achados:?}");
        uma(
            com("store_importado", "each @itens as i { text(@i.nmoe) }"),
            7,
            "campo-inexistente",
            "nome",
        );
        uma(
            com("store_local", "each @linhas as l { text(@l.nome) }"),
            7,
            "campo-inexistente",
            "Linha",
        );
    }

    /// Dois componentes no mesmo arquivo: a ordem não pode depender do hash do mapa.
    #[test]
    fn as_props_exportadas_saem_sempre_na_mesma_ordem() {
        let src = "component(name = Relacao) {\n  props { de: string, para: string }\n  text(@de)\n}\ncomponent(name = Cartao) {\n  props { titulo: string, icone: string }\n  text(@titulo)\n}\ncomponent {\n  props { raiz: string }\n  Relacao(de = a, para = b)\n}\n";
        let dir = pasta("ordem", &[("t.component.gv", src)]);
        let gv = dir.join("t.component.gv");
        for _ in 0..20 {
            let campos = exportar(&dir, std::slice::from_ref(&gv)).campos;
            let nomes: Vec<&str> = campos[&gv].iter().map(|(n, ..)| n.as_str()).collect();
            assert_eq!(nomes, ["raiz", "titulo", "icone", "de", "para"]);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `abrir` é o comando do pai; a função de módulo com o mesmo nome não é ele.
    #[test]
    fn uma_peca_scope_parent_nao_confere_o_comando_por_uma_funcao_de_modulo() {
        let tela = |abre: &str| {
            format!(
                "{abre} {{\n  props {{ um: string }}\n  button(\"a\", on_click = abrir(@um))\n}}\n"
            )
        };
        let modulo =
            "type S = { id: number }\nlocal M = {}\nfunction M.abrir(s: S) end\nreturn M\n";
        let acha = |nome: &str, abre: &str| {
            acha_em(nome, &[("t.component.gv", &tela(abre)), ("m.luau", modulo)])
        };
        assert_eq!(acha("solta", "component").len(), 1);
        assert_eq!(acha("do_pai", "component(scope = parent)"), []);
    }

    #[test]
    fn argumento_de_handler_de_script() {
        let src = "type Servico = { id: number }\ncomponent {\n  props { um: Servico }\n  script \"\"\"\n    type S = { id: number, nome: string }\n    function abrir(s: S) end\n    function contar(n: number) end\n  \"\"\"\n  column {\n    button(\"a\", on_click = contar(@um.id))\n    button(\"b\", on_click = abrir(@um))\n  }\n}\n";
        let achados = acha_em("script", &[("t.component.gv", src)]);
        assert_eq!(achados.len(), 1, "{achados:?}");
        assert_eq!((achados[0].1, achados[0].2), (11, "argumento-incompativel"));
        assert!(
            achados[0].3.contains("não tem o campo `nome`"),
            "{}",
            achados[0].3
        );
    }

    #[test]
    fn a_forma_antiga_sem_tipo_nao_e_conferida() {
        let src = "component {\n  props {\n    prop(name = lista, type = string)\n    prop(name = obj, type = object)\n    prop(name = solta)\n  }\n  state { sel = \"\" }\n  column {\n    each @lista as l (key = id) { text(@l.nome) }\n    text(@obj.a.b)\n    text(@solta.x)\n    if @sel.id == \"3\" { text(\"a\") }\n  }\n}\n";
        let achados = acha_em("antiga", &[("t.component.gv", src)]);
        assert!(achados.is_empty(), "{achados:?}");
    }

    #[test]
    fn exporta_para_o_luau() {
        let dir = pasta(
            "exporta",
            &[(
                "t.component.gv",
                "type No = { nome: string, filhos: {No}, cor: \"a\" | \"b\" }\ncomponent {\n  props { raiz: No, ao_abrir: action }\n  state { sel: No? = null }\n  text(@raiz.nome)\n}\n",
            )],
        );
        let e = exportar(&dir, &[dir.join("t.component.gv")]);
        assert_eq!(
            e.tipos["No"].1,
            "{ nome: string, filhos: { No }, cor: \"a\" | \"b\" }"
        );
        assert_eq!(
            e.campos[&dir.join("t.component.gv")],
            [
                ("raiz".to_string(), false, "No".to_string()),
                ("ao_abrir".to_string(), false, "string".to_string()),
                ("sel".to_string(), true, "No?".to_string()),
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
