//! Compilado e interpretado têm de dar a mesma árvore e as mesmas dependências, na primeira
//! avaliação e depois de cada mudança. Cada modo tem o seu motor, com o seu cache: é na
//! segunda passada que uma dependência esquecida aparece.

use glacier_equivalencia::{TELAS, gerador};
use glacier_ui::{AssetSource, GlacierUI, aot};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

/// Os contadores de nó são do processo: um motor por vez.
fn um_por_vez() -> MutexGuard<'static, ()> {
    static UM: Mutex<()> = Mutex::new(());
    let g = UM.lock().unwrap_or_else(|e| e.into_inner());
    aot::instala(TELAS());
    g
}

/// O repositório, com os marcadores dos presets trocados.
#[derive(Debug)]
struct Repo(PathBuf);

impl AssetSource for Repo {
    fn read_bytes(&self, p: &str) -> std::io::Result<Cow<'static, [u8]>> {
        std::fs::read(self.0.join(p)).map(Cow::Owned)
    }
    fn read_to_string(&self, p: &str) -> std::io::Result<Cow<'static, str>> {
        std::fs::read_to_string(self.0.join(p)).map(|s| Cow::Owned(gerador::sem_marcadores(&s)))
    }
    fn exists(&self, p: &str) -> bool {
        self.0.join(p).exists()
    }
    fn modified(&self, _: &str) -> Option<std::time::SystemTime> {
        None
    }
}

fn raiz() -> PathBuf {
    let r = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    r.canonicalize().unwrap()
}

#[derive(Debug, Clone)]
enum Passo {
    Grava(String, Value),
    Texto(String, String),
    Largura(f32),
}

fn aplica(m: &mut GlacierUI, p: &Passo) {
    match p {
        Passo::Grava(k, v) => {
            m.define_value(k, v.clone());
        }
        Passo::Texto(k, v) => m.define_data(k, v),
        Passo::Largura(w) => {
            m.set_viewport(*w, 700.0);
        }
    }
}

/// Uma mudança para a chave, a partir do valor que ela tem: numa lista, tira, inverte,
/// repete ou altera um item.
fn mudanca(r: &mut gerador::Acaso, k: &str, atual: &str) -> Passo {
    let k = k.to_string();
    match serde_json::from_str::<Value>(atual) {
        Ok(Value::Array(mut l)) if !l.is_empty() => {
            let i = r.ate(l.len());
            match r.ate(4) {
                0 => drop(l.remove(i)),
                1 => l.reverse(),
                2 => l.push(l[i].clone()),
                _ => match &mut l[i] {
                    Value::Object(o) if !o.is_empty() => {
                        let c = o.keys().nth(r.ate(o.len())).unwrap().clone();
                        o.insert(c, valor(r));
                    }
                    outro => *outro = valor(r),
                },
            }
            Passo::Grava(k, Value::Array(l))
        }
        Ok(Value::Object(mut o)) if !o.is_empty() => {
            let c = o.keys().nth(r.ate(o.len())).unwrap().clone();
            o.insert(c, valor(r));
            Passo::Grava(k, Value::Object(o))
        }
        Ok(Value::Bool(b)) => Passo::Grava(k, json!(!b)),
        Ok(Value::Number(_)) => Passo::Grava(k, json!([0, 1, 7, 88, -3][r.ate(5)])),
        _ if r.ate(2) == 0 => Passo::Grava(k, valor(r)),
        _ => Passo::Texto(k, r.um(&["", "0", "false", "x", "não"]).to_string()),
    }
}

fn valor(r: &mut gerador::Acaso) -> Value {
    match r.ate(8) {
        0 => json!(true),
        1 => json!(false),
        2 => json!(3),
        3 => json!("false"),
        4 => json!(null),
        5 => json!([{ "id": 1, "nome": "a" }, { "id": 2, "nome": "b" }]),
        6 => json!({ "x": 1, "f": { "y": "2" } }),
        _ => json!("texto"),
    }
}

/// O retrato da tela depois de cada passo.
struct Corrida {
    retratos: Vec<String>,
    passos: Vec<Passo>,
    achou: usize,
    faltou: Vec<String>,
}

type Monta<'a> = &'a dyn Fn() -> Result<GlacierUI, String>;

const PASSOS: usize = 16;

/// Monta o motor e roda os passos. Sem `roteiro`, eles são sorteados do que a tela lê.
fn corre(
    compilado: bool,
    monta: Monta,
    semente: u64,
    roteiro: Option<&[Passo]>,
) -> Result<Corrida, String> {
    aot::zera_contadores();
    let (r, (achou, faltou)) = aot::com_modo(compilado, || {
        let mut m = monta()?;
        let mut r = gerador::Acaso(semente);
        let mut passos = Vec::new();
        let mut retratos = vec![retrato(&mut m)];
        for i in 0..PASSOS {
            let p = match roteiro {
                Some(ps) => ps.get(i).cloned(),
                None if i % 5 == 4 => Some(Passo::Largura([500.0, 710.0, 1300.0][r.ate(3)])),
                None => sorteia(&m, &mut r),
            };
            let Some(p) = p else { break };
            aplica(&mut m, &p);
            passos.push(p);
            retratos.push(retrato(&mut m));
        }
        Ok::<_, String>((retratos, passos))
    });
    r.map(|(retratos, passos)| Corrida {
        retratos,
        passos,
        achou,
        faltou,
    })
}

fn sorteia(m: &GlacierUI, r: &mut gerador::Acaso) -> Option<Passo> {
    let mut lidas: Vec<&str> = m
        .dependencias(m.current_screen()?)?
        .iter()
        .map(|(k, _)| k.split('.').next().unwrap_or(k))
        .filter(|k| !k.starts_with("__") && *k != "media")
        .collect();
    lidas.sort();
    lidas.dedup();
    if lidas.is_empty() {
        return None;
    }
    let k = lidas[r.ate(lidas.len())];
    let atual = m.context().get(k).cloned().unwrap_or_default();
    Some(mudanca(r, k, &atual))
}

/// A árvore inteira, campo a campo, e as dependências. Um erro também é um resultado.
fn retrato(m: &mut GlacierUI) -> String {
    let nome = m.current_screen().unwrap_or_default().to_string();
    // Com `@container`, a árvore é a de depois do layout.
    let assentada = m
        .reevaluate_all()
        .and_then(|()| m.settle_containers(&nome, glacier_ui::Size::new(1000.0, 800.0)));
    if let Err(e) = assentada {
        return format!("erro: {e}");
    }
    let arvore = match m.evaluated(&nome) {
        Ok(a) => format!("{a:?}"),
        Err(e) => return format!("erro: {e}"),
    };
    let mut deps = m.dependencias(&nome).cloned().unwrap_or_default();
    deps.sort();
    // A dependência de uma lista guarda a versão dela, e o número depende da ordem em que o
    // ViewModel publicou os campos (um mapa). Se é a versão certa, a árvore diz.
    for (_, v) in &mut deps {
        if v.as_ref().is_some_and(|v| v.starts_with('\u{2}')) {
            *v = Some("(versão)".into());
        }
    }
    format!("{arvore}\n{deps:?}")
}

/// Quantas buscas do modo compilado acharam função, e quantas não.
fn compara(nome: &str, monta: Monta, semente: u64) -> (usize, Vec<String>) {
    let interpretada = match corre(false, monta, semente, None) {
        Ok(c) => c,
        Err(e) => {
            let outra = corre(true, monta, semente, None).err();
            assert_eq!(outra.as_ref(), Some(&e), "{nome}: só um dos modos falha");
            return (0, Vec::new());
        }
    };
    let compilada = corre(true, monta, semente, Some(&interpretada.passos))
        .unwrap_or_else(|e| panic!("{nome}: só o compilado falha: {e}"));
    assert_eq!(interpretada.retratos.len(), compilada.retratos.len());
    for (i, (a, b)) in interpretada
        .retratos
        .iter()
        .zip(&compilada.retratos)
        .enumerate()
    {
        if a != b {
            let i_dif = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
            let trecho = |s: &str| -> String {
                s.chars()
                    .skip(i_dif.saturating_sub(120))
                    .take(240)
                    .collect()
            };
            let (la, lb) = (trecho(a), trecho(b));
            panic!(
                "{nome}, passo {i} ({:?}):\n  interpretado: {la}\n  compilado:    {lb}",
                i.checked_sub(1).map(|i| &interpretada.passos[i])
            );
        }
    }
    (compilada.achou, compilada.faltou)
}

fn gvs(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            gvs(&p, out);
        } else if p.extension().is_some_and(|e| e == "gv") {
            out.push(p);
        }
    }
}

/// Em debug, cada nível da árvore gasta uns 180 KB de pilha: a thread de um teste (2 MB) não chega
/// para as telas mais fundas. A principal de um app tem 8 MB no Linux.
#[test]
fn toda_tela_do_repositorio_da_a_mesma_arvore() {
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(toda_tela)
        .unwrap()
        .join()
        .unwrap();
}

fn toda_tela() {
    let _g = um_por_vez();
    let raiz = raiz();
    let mut arquivos = Vec::new();
    for d in ["examples", "crates/glacier-cli/templates"] {
        gvs(&raiz.join(d), &mut arquivos);
    }
    arquivos.sort();
    let assets: Arc<dyn AssetSource> = Arc::new(Repo(raiz.clone()));
    let (mut achou, mut faltou, mut abriram) = (0, 0, 0);
    let mut textos = std::collections::BTreeSet::new();
    for (i, a) in arquivos.iter().enumerate() {
        let rel = a
            .strip_prefix(&raiz)
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let e_app = std::fs::read_to_string(a)
            .unwrap()
            .lines()
            .any(|l| l.starts_with("app"));
        let monta = || {
            let mut m = GlacierUI::new().with_asset_source(assets.clone());
            m.set_viewport(1000.0, 700.0);
            if e_app {
                m.register_app(&rel).map_err(|e| e.to_string())?;
            } else {
                m.register_component("Tela", &rel)
                    .map_err(|e| e.to_string())?;
                m.navigate_to("Tela");
            }
            Ok(m)
        };
        let (s, n) = compara(&rel, &monta, i as u64);
        achou += s;
        faltou += n.len();
        textos.extend(n);
        abriram += usize::from(s > 0);
    }
    eprintln!(
        "{} arquivos, {abriram} com texto compilado; {achou} buscas acharam, {faltou} não",
        arquivos.len()
    );
    assert!(
        abriram * 2 > arquivos.len(),
        "poucas telas usaram o compilado: {abriram}"
    );
    // Só fica interpretado o que não é expressão, e a chave de estado que o motor compõe.
    let mut c = glacier_markup::aot::Coleta::default();
    textos.iter().for_each(|t| c.texto(t));
    c.textos.retain(|t| !t.starts_with("__estado.{__inst}."));
    assert!(c.textos.is_empty(), "sem compilar: {:#?}", c.textos);
}

#[test]
fn a_tela_de_prova_em_muitas_sequencias() {
    let _g = um_por_vez();
    let assets: Arc<dyn AssetSource> = Arc::new(Repo(raiz()));
    let monta = || {
        let mut m = GlacierUI::new().with_asset_source(assets.clone());
        m.set_viewport(1000.0, 700.0);
        m.define_value("ligado", json!(true));
        m.define_value(
            "itens",
            json!([
                { "id": 1, "nome": "Ana", "status": "pago", "preco": 12.5, "travado": false, "tags": ["x", "y"] },
                { "id": 2, "nome": "Bia", "status": "novo", "preco": 3, "travado": true, "tags": [] },
                { "id": 3, "nome": "", "status": "", "preco": "9", "tags": ["z"] },
            ]),
        );
        m.register_component("Tela", "crates/glacier-equivalencia/src/tela.gv")
            .map_err(|e| e.to_string())?;
        m.navigate_to("Tela");
        Ok(m)
    };
    monta().unwrap_or_else(|e| panic!("{e}"));
    for semente in 0..60 {
        let (s, n) = compara("tela.gv", &monta, semente);
        assert!(s > 100 && n.is_empty(), "{s} buscas acharam; faltam {n:?}");
    }
}

#[test]
fn expressoes_ao_acaso_dao_o_mesmo_valor() {
    let _g = um_por_vez();
    let mut r = gerador::Acaso(7);
    let textos = gerador::textos();
    let mut n = 0;
    for volta in 0..40 {
        let mut m = GlacierUI::new();
        for k in ["a", "b", "n", "s", "lista", "obj"] {
            if r.ate(6) > 0 {
                let p = mudanca(&mut r, k, "");
                aplica(&mut m, &p);
            }
        }
        for t in &textos {
            let (a, _) = aot::com_modo(false, || aot::prova(t, m.context()));
            let (b, (achou, _)) = aot::com_modo(true, || aot::prova(t, m.context()));
            assert_eq!(a, b, "volta {volta}: {t}");
            n += usize::from(achou > 0);
        }
    }
    let total = textos.len() * 40;
    assert!(n * 100 >= total * 95, "só {n} de {total} compiladas");
}
