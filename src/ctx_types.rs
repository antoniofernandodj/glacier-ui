//! O contexto do motor: cada chave guarda um **valor com tipo** (Frente 1 do
//! `TODO.md`), e o texto é a forma de exibição dele.
//!
//! [`ContextMap`] é o armazenamento. Cada entrada leva o tipo ([`Tag`]; sem tag =
//! texto) **junto** do texto canônico — não há mais um mapa de tipos ao lado,
//! com o risco de os dois discordarem. [`Value`] é o valor visto como dado:
//! `Null | Bool | Number | String | List | Object`.
//!
//! A API de mapa (`get`, `insert`, `iter`…) continua falando **texto**, porque é
//! o que o markup, o avaliador de template e os widgets leem. Uma escrita de texto
//! (`insert`) grava uma string — apaga o tipo que a chave tinha, como antes fazia
//! a tag obsoleta. A escrita com tipo é [`ContextMap::insert_tagged`] /
//! [`ContextMap::insert_value`]; a leitura, [`ContextMap::tag`] /
//! [`ContextMap::value`].
//!
//! # Canônicos
//!
//! - `Bool`: `"true"` / `"false"`;
//! - `Json`: o JSON compacto de uma tabela Luau (lista de objetos, objeto). Uma
//!   tabela **vazia sem marca** vira `[]`, não `{}`; `json.object({})` é que dá `{}`;
//! - `Number`: um inteiro sem `.0` quando cabe exato num `f64` (até 2^53), senão
//!   a forma mais curta que volta ao mesmo `f64` (`1e300` em notação científica).
//!   `NaN` e `±inf` não têm representação e não são gravados.

use crate::eval::Fx;
use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// O tipo de um valor do `ctx`. Sem tag = texto (o padrão).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
    Bool,
    Number,
    /// Uma tabela de dados: o texto é o JSON compacto dela.
    Json,
}

/// Um valor do contexto visto como dado. O texto de exibição de cada um é o
/// canônico descrito no módulo ([`Value::to_text`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    List(Vec<serde_json::Value>),
    Object(serde_json::Map<String, serde_json::Value>),
}

impl Value {
    /// O texto de exibição e a tag com que ele é guardado. `None` para um número
    /// que não tem texto (`NaN`, `±inf`). `Null` é o texto vazio, sem tag.
    pub(crate) fn para_entrada(&self) -> Option<(String, Option<Tag>)> {
        Some(match self {
            Value::Null => (String::new(), None),
            Value::Bool(b) => (b.to_string(), Some(Tag::Bool)),
            Value::Number(n) => (numero_para_texto(*n)?, Some(Tag::Number)),
            Value::String(s) => (s.clone(), None),
            Value::List(l) => (
                serde_json::to_string(l).unwrap_or_else(|_| "[]".into()),
                Some(Tag::Json),
            ),
            Value::Object(o) => (
                serde_json::to_string(o).unwrap_or_else(|_| "{}".into()),
                Some(Tag::Json),
            ),
        })
    }

    /// A verdade do valor — a mesma do `if` do markup: falso é `Null`, o bool
    /// `false`, o número `0`, o texto `""` e a lista ou o objeto vazio. Todo outro
    /// texto é verdadeiro, inclusive `"0"` e `"false"`.
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::String(s) => !s.is_empty(),
            Value::List(l) => !l.is_empty(),
            Value::Object(o) => !o.is_empty(),
        }
    }

    /// O texto de exibição (`""` para `Null` e para um número sem texto).
    pub fn to_text(&self) -> String {
        self.para_entrada().map(|(t, _)| t).unwrap_or_default()
    }

    /// O valor que um texto guardado com `tag` representa. Um texto cuja tag não
    /// confere com ele (um `Json` que não é lista nem objeto) volta texto.
    pub(crate) fn de_entrada(texto: &str, tag: Option<Tag>) -> Value {
        match tag {
            None => Value::String(texto.to_string()),
            Some(Tag::Bool) => match texto.trim() {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => Value::String(texto.to_string()),
            },
            Some(Tag::Number) => texto_para_numero(texto)
                .map(Value::Number)
                .unwrap_or_else(|| Value::String(texto.to_string())),
            Some(Tag::Json) => match serde_json::from_str::<serde_json::Value>(texto.trim()) {
                Ok(serde_json::Value::Array(a)) => Value::List(a),
                Ok(serde_json::Value::Object(o)) => Value::Object(o),
                Ok(serde_json::Value::Null) => Value::Null,
                _ => Value::String(texto.to_string()),
            },
        }
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}
impl From<f64> for Value {
    fn from(n: f64) -> Self {
        Value::Number(n)
    }
}
impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Number(n as f64)
    }
}
impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::String(s)
    }
}
impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}
impl From<serde_json::Value> for Value {
    fn from(j: serde_json::Value) -> Self {
        match j {
            serde_json::Value::Null => Value::Null,
            serde_json::Value::Bool(b) => Value::Bool(b),
            serde_json::Value::Number(n) => n
                .as_f64()
                .map(Value::Number)
                .unwrap_or_else(|| Value::String(n.to_string())),
            serde_json::Value::String(s) => Value::String(s),
            serde_json::Value::Array(a) => Value::List(a),
            serde_json::Value::Object(o) => Value::Object(o),
        }
    }
}

/// Uma entrada do contexto: o valor e o tipo dele.
///
/// Uma lista ou um objeto existe em duas formas, o **texto** (JSON compacto) e o **valor**
/// interpretado. Cada uma é montada quando alguém a pede e guardada: uma lista que o
/// script gravou não vira texto se ninguém a ler como texto, e uma que o app gravou como
/// texto é interpretada uma vez só, para o `each`, os widgets e os caminhos.
/// Pelo menos uma das duas formas está sempre preenchida.
#[derive(Clone, Debug)]
struct Entrada {
    texto: OnceLock<String>,
    tag: Option<Tag>,
    /// `Some(None)` = já se tentou, e o texto não é uma lista nem um objeto.
    json: OnceLock<Option<Arc<serde_json::Value>>>,
    /// Muda a cada escrita que muda o conteúdo, e nunca se repete no processo: duas
    /// entradas de mesma versão têm o mesmo valor. É o que uma dependência de lista guarda
    /// no lugar do texto dela.
    versao: u64,
}

pub(crate) static PROXIMA_VERSAO: AtomicU64 = AtomicU64::new(1);

fn nova_versao() -> u64 {
    PROXIMA_VERSAO.fetch_add(1, Ordering::Relaxed)
}

/// `true` se o texto pode ser o JSON de uma lista ou de um objeto.
pub(crate) fn parece_container(texto: &str) -> bool {
    matches!(texto.trim_start().as_bytes().first(), Some(b'[' | b'{'))
}

impl Entrada {
    fn nova(texto: String, tag: Option<Tag>) -> Self {
        Entrada {
            texto: texto.into(),
            tag,
            json: OnceLock::new(),
            versao: nova_versao(),
        }
    }

    fn texto(texto: String) -> Self {
        Self::nova(texto, None)
    }

    /// Uma lista ou um objeto, sem montar o texto.
    fn estruturada(v: Arc<serde_json::Value>) -> Self {
        Entrada {
            texto: OnceLock::new(),
            tag: Some(Tag::Json),
            json: Some(v).into(),
            versao: nova_versao(),
        }
    }

    fn como_texto(&self) -> &String {
        self.texto.get_or_init(|| {
            self.json
                .get()
                .and_then(Option::as_deref)
                .map(|v| v.to_string())
                .unwrap_or_default()
        })
    }

    /// A lista ou o objeto que a entrada guarda.
    fn container(&self) -> Option<&Arc<serde_json::Value>> {
        self.json
            .get_or_init(|| {
                let texto = self.texto.get()?;
                if !parece_container(texto) {
                    return None;
                }
                serde_json::from_str::<serde_json::Value>(texto)
                    .ok()
                    .filter(|v| v.is_array() || v.is_object())
                    .map(Arc::new)
            })
            .as_ref()
    }

    /// `true` se a entrada **pode** ser uma lista ou um objeto, sem interpretar o texto.
    fn e_container(&self) -> bool {
        match self.texto.get() {
            Some(t) => parece_container(t),
            None => true,
        }
    }

    /// O mesmo conteúdo e o mesmo tipo? Sem montar a forma que falta quando as duas
    /// entradas têm uma em comum.
    fn igual(&self, outra: &Self) -> bool {
        if self.versao == outra.versao {
            return true;
        }
        if self.tag != outra.tag {
            return false;
        }
        match (self.texto.get(), outra.texto.get()) {
            (Some(a), Some(b)) => a == b,
            _ => match (self.json.get(), outra.json.get()) {
                (Some(Some(a)), Some(Some(b))) => Arc::ptr_eq(a, b) || a == b,
                _ => self.como_texto() == outra.como_texto(),
            },
        }
    }
}

impl PartialEq for Entrada {
    fn eq(&self, outra: &Self) -> bool {
        self.igual(outra)
    }
}

/// O contexto de estado: `chave → valor com tipo`, com o hash rápido do
/// avaliador (a leitura de contexto é o caminho mais quente do motor — uma por
/// `{chave}` de cada nó, mais uma por dependência de cada entrada de cache).
///
/// A API de mapa fala texto (`get` devolve a forma de exibição; `insert` grava
/// uma string e apaga o tipo). O tipo é [`ContextMap::tag`] /
/// [`ContextMap::value`] na leitura e [`ContextMap::insert_value`] na escrita.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContextMap {
    m: HashMap<String, Entrada, Fx>,
}

impl ContextMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(n: usize) -> Self {
        ContextMap {
            m: HashMap::with_capacity_and_hasher(n, Fx::default()),
        }
    }

    /// O texto de exibição de `k`.
    pub fn get<Q>(&self, k: &Q) -> Option<&String>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k).map(Entrada::como_texto)
    }

    /// O texto de `k` para editar no lugar. Editar o texto é uma escrita de
    /// texto: o tipo da chave é apagado.
    pub fn get_mut<Q>(&mut self, k: &Q) -> Option<&mut String>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get_mut(k).map(texto_editavel)
    }

    /// O tipo com que `k` foi gravado (`None` = texto ou ausente).
    pub(crate) fn tag<Q>(&self, k: &Q) -> Option<Tag>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k)?.tag
    }

    /// O valor de `k` com o tipo com que foi gravado.
    pub fn value<Q>(&self, k: &Q) -> Option<Value>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let e = self.m.get(k)?;
        if e.tag == Some(Tag::Json)
            && let Some(v) = e.container()
        {
            return Some(Value::from((**v).clone()));
        }
        Some(Value::de_entrada(e.como_texto(), e.tag))
    }

    /// A verdade de `k` pelo tipo com que foi gravado ([`Value::is_truthy`]);
    /// chave ausente é falsa.
    pub fn is_truthy<Q>(&self, k: &Q) -> bool
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        match self.m.get(k) {
            None => false,
            // O caso comum, sem montar o `Value`: texto só é falso quando vazio.
            Some(e) if e.tag.is_none() => !e.como_texto().is_empty(),
            Some(e) if e.tag == Some(Tag::Json) && e.container().is_some() => {
                match e.container().map(|v| &**v) {
                    Some(serde_json::Value::Array(a)) => !a.is_empty(),
                    Some(serde_json::Value::Object(o)) => !o.is_empty(),
                    _ => true,
                }
            }
            Some(e) => Value::de_entrada(e.como_texto(), e.tag).is_truthy(),
        }
    }

    pub fn contains_key<Q>(&self, k: &Q) -> bool
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.contains_key(k)
    }

    /// Escrita **de texto**: grava `v` como string e apaga o tipo que `k` tinha.
    /// Devolve o texto anterior.
    pub fn insert(&mut self, k: String, v: String) -> Option<String> {
        self.grava(k, Entrada::texto(v)).map(texto_da)
    }

    /// Toda escrita passa por aqui. Gravar o que já estava lá não muda a versão (nem joga
    /// fora o JSON interpretado): é o que faz um servidor que repete o mesmo snapshot não
    /// custar uma reavaliação.
    fn grava(&mut self, k: String, mut nova: Entrada) -> Option<Entrada> {
        match self.m.entry(k) {
            std::collections::hash_map::Entry::Occupied(mut o) => {
                let velha = o.get();
                if velha.igual(&nova) {
                    nova.versao = velha.versao;
                    // A forma que só a velha tinha continua valendo.
                    if nova.json.get().is_none()
                        && let Some(j) = velha.json.get()
                    {
                        let _ = nova.json.set(j.clone());
                    }
                    if nova.texto.get().is_none()
                        && let Some(t) = velha.texto.get()
                    {
                        let _ = nova.texto.set(t.clone());
                    }
                }
                Some(o.insert(nova))
            }
            std::collections::hash_map::Entry::Vacant(v) => {
                v.insert(nova);
                None
            }
        }
    }

    /// Grava uma lista ou um objeto sem montar o texto dele.
    pub(crate) fn insert_json(&mut self, k: String, v: serde_json::Value) {
        self.grava(k, Entrada::estruturada(Arc::new(v)));
    }

    /// A lista ou o objeto de `k`, interpretado uma vez por escrita.
    pub(crate) fn container<Q>(&self, k: &Q) -> Option<&Arc<serde_json::Value>>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k)?.container()
    }

    /// A versão de `k`, seja qual for o tipo: mudou o conteúdo, mudou a versão.
    pub(crate) fn versao<Q>(&self, k: &Q) -> Option<u64>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k).map(|e| e.versao)
    }

    /// A lista ou o objeto de `k` **se já está interpretado**, sem pagar por isso agora.
    pub(crate) fn container_pronto<Q>(&self, k: &Q) -> Option<&Arc<serde_json::Value>>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k)?.json.get()?.as_ref()
    }

    /// A versão de `k` quando ela guarda (ou parece guardar) uma lista ou um objeto. Mudou
    /// o conteúdo, mudou a versão; a mesma versão é o mesmo conteúdo.
    pub(crate) fn versao_do_container<Q>(&self, k: &Q) -> Option<u64>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.get(k).filter(|e| e.e_container()).map(|e| e.versao)
    }

    /// Grava `texto` com o tipo `tag` (`None` = string). O texto tem de ser o
    /// canônico do tipo — quem chama é que garante.
    pub(crate) fn insert_tagged(&mut self, k: String, texto: String, tag: Option<Tag>) {
        self.grava(k, Entrada::nova(texto, tag));
    }

    /// Grava `texto` num campo de uma lista ou objeto JSON pelo caminho
    /// (`linhas.2.nome`): é a escrita de um vínculo de widget feito dentro de um
    /// `each` ([`crate::eval`], `chave_de_vinculo`). Só quando a chave exata NÃO
    /// existe e um prefixo dela (o maior) guarda um JSON de lista ou objeto; o
    /// item e o campo têm de existir. `false` = nada gravado (quem chama grava a
    /// chave plana, como antes). A folha leva o tipo de `tag` (bool, número) ou
    /// fica texto.
    pub(crate) fn insert_no_caminho(&mut self, k: &str, texto: &str, tag: Option<Tag>) -> bool {
        if self.m.contains_key(k) {
            return false;
        }
        let mut corte = k.len();
        while let Some(ponto) = k[..corte].rfind('.') {
            let (prefixo, resto) = (&k[..ponto], &k[ponto + 1..]);
            corte = ponto;
            let Some(e) = self.m.get(prefixo) else {
                continue;
            };
            if !e.e_container() {
                return false;
            }
            // Confere o caminho antes de escrever: uma falha não pode deixar a lista mexida.
            let Some(raiz) = e.container() else {
                return false;
            };
            if crate::ctx_path::descer(raiz, resto).is_none() {
                return false;
            }
            // O item é alterado no lugar: sem reinterpretar nem remontar a lista (o texto
            // sai de novo só se alguém o ler). `make_mut` copia se alguém ainda a segura.
            let Some(e) = self.m.get_mut(prefixo) else {
                return false;
            };
            let Some(Some(raiz)) = e.json.get_mut() else {
                return false;
            };
            let mut alvo = Arc::make_mut(raiz);
            for seg in resto.split('.') {
                let proximo = match alvo {
                    serde_json::Value::Array(a) => {
                        seg.parse::<usize>().ok().and_then(|i| a.get_mut(i))
                    }
                    serde_json::Value::Object(o) => o.get_mut(seg),
                    _ => None,
                };
                let Some(p) = proximo else {
                    return false;
                };
                alvo = p;
            }
            let novo = match tag {
                Some(Tag::Bool) => serde_json::Value::Bool(texto == "true"),
                // Direto do texto: `2` continua inteiro, e não vira `2.0`.
                Some(Tag::Number) => serde_json::from_str::<serde_json::Number>(texto)
                    .ok()
                    .or_else(|| serde_json::Number::from_f64(texto.parse().ok()?))
                    .map_or_else(
                        || serde_json::Value::String(texto.to_string()),
                        serde_json::Value::Number,
                    ),
                _ => serde_json::Value::String(texto.to_string()),
            };
            if *alvo == novo {
                return true;
            }
            *alvo = novo;
            e.texto = OnceLock::new();
            e.versao = nova_versao();
            return true;
        }
        false
    }

    /// Grava um valor com o tipo dele. `false` (nada gravado) para um número sem
    /// texto (`NaN`, `±inf`).
    pub fn insert_value(&mut self, k: String, v: impl Into<Value>) -> bool {
        let v = match v.into() {
            Value::List(l) => {
                self.insert_json(k, serde_json::Value::Array(l));
                return true;
            }
            Value::Object(o) => {
                self.insert_json(k, serde_json::Value::Object(o));
                return true;
            }
            v => v,
        };
        match v.para_entrada() {
            Some((texto, tag)) => {
                self.insert_tagged(k, texto, tag);
                true
            }
            None => false,
        }
    }

    pub fn remove<Q>(&mut self, k: &Q) -> Option<String>
    where
        String: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.m.remove(k).map(texto_da)
    }

    pub fn len(&self) -> usize {
        self.m.len()
    }

    pub fn is_empty(&self) -> bool {
        self.m.is_empty()
    }

    pub fn clear(&mut self) {
        self.m.clear();
    }

    pub fn reserve(&mut self, n: usize) {
        self.m.reserve(n);
    }

    /// `(chave, texto)` de cada entrada.
    pub fn iter(&self) -> Iter<'_> {
        Iter(self.m.iter())
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> + '_ {
        self.m.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &String> + '_ {
        self.m.values().map(Entrada::como_texto)
    }

    /// Mantém as entradas para as quais `f(chave, texto)` é verdadeiro. Editar o
    /// texto dentro de `f` é escrita de texto (apaga o tipo).
    pub fn retain(&mut self, mut f: impl FnMut(&String, &mut String) -> bool) {
        self.m.retain(|k, e| {
            let antes = e.como_texto().clone();
            let mut texto = antes.clone();
            let fica = f(k, &mut texto);
            if texto != antes {
                *e = Entrada::texto(texto);
            }
            fica
        });
    }

    /// Copia as entradas de `outro` **com o tipo** (o `extend` com pares de texto
    /// grava strings).
    pub fn extend_from(&mut self, outro: &ContextMap) {
        for (k, e) in &outro.m {
            self.m.insert(k.clone(), e.clone());
        }
    }

    /// A entrada de `k` para inserir se faltar — escrita de texto.
    pub fn entry(&mut self, k: String) -> Entry<'_> {
        Entry(self.m.entry(k))
    }
}

fn texto_da(e: Entrada) -> String {
    e.como_texto();
    e.texto.into_inner().unwrap_or_default()
}

/// O texto para editar no lugar: vira uma entrada de texto, sem tipo.
fn texto_editavel(e: &mut Entrada) -> &mut String {
    e.tag = None;
    texto_do_entry(e)
}

/// O texto para editar no lugar, conservando o tipo.
fn texto_do_entry(e: &mut Entrada) -> &mut String {
    e.como_texto();
    e.json = OnceLock::new();
    e.versao = nova_versao();
    e.texto.get_mut().expect("montado acima")
}

/// Ver [`ContextMap::entry`].
pub struct Entry<'a>(std::collections::hash_map::Entry<'a, String, Entrada>);

impl<'a> Entry<'a> {
    pub fn or_insert(self, v: String) -> &'a mut String {
        texto_do_entry(self.0.or_insert_with(|| Entrada::texto(v)))
    }
    pub fn or_insert_with(self, f: impl FnOnce() -> String) -> &'a mut String {
        texto_do_entry(self.0.or_insert_with(|| Entrada::texto(f())))
    }
    pub fn or_default(self) -> &'a mut String {
        texto_do_entry(self.0.or_insert_with(|| Entrada::texto(String::new())))
    }
}

/// Ver [`ContextMap::iter`].
pub struct Iter<'a>(std::collections::hash_map::Iter<'a, String, Entrada>);

impl<'a> Iterator for Iter<'a> {
    type Item = (&'a String, &'a String);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, e)| (k, e.como_texto()))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<'a> IntoIterator for &'a ContextMap {
    type Item = (&'a String, &'a String);
    type IntoIter = Iter<'a>;
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

/// Ver [`ContextMap`] como `IntoIterator`: `(chave, texto)`.
pub struct IntoIter(std::collections::hash_map::IntoIter<String, Entrada>);

impl Iterator for IntoIter {
    type Item = (String, String);
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(k, e)| (k, texto_da(e)))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl IntoIterator for ContextMap {
    type Item = (String, String);
    type IntoIter = IntoIter;
    fn into_iter(self) -> IntoIter {
        IntoIter(self.m.into_iter())
    }
}

impl FromIterator<(String, String)> for ContextMap {
    fn from_iter<I: IntoIterator<Item = (String, String)>>(it: I) -> Self {
        let mut m = ContextMap::default();
        m.extend(it);
        m
    }
}

impl Extend<(String, String)> for ContextMap {
    fn extend<I: IntoIterator<Item = (String, String)>>(&mut self, it: I) {
        for (k, v) in it {
            self.insert(k, v);
        }
    }
}

impl<S> From<HashMap<String, String, S>> for ContextMap {
    fn from(h: HashMap<String, String, S>) -> Self {
        h.into_iter().collect()
    }
}

impl<const N: usize> From<[(String, String); N]> for ContextMap {
    fn from(a: [(String, String); N]) -> Self {
        a.into_iter().collect()
    }
}

impl<Q> std::ops::Index<&Q> for ContextMap
where
    String: Borrow<Q>,
    Q: Hash + Eq + ?Sized,
{
    type Output = String;
    fn index(&self, k: &Q) -> &String {
        self.get(k).expect("chave ausente no ContextMap")
    }
}

impl serde::Serialize for ContextMap {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut m = s.serialize_map(Some(self.m.len()))?;
        for (k, e) in &self.m {
            m.serialize_entry(k, e.como_texto())?;
        }
        m.end()
    }
}

impl<'de> serde::Deserialize<'de> for ContextMap {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let h: HashMap<String, String> = HashMap::deserialize(d)?;
        Ok(h.into_iter().collect())
    }
}

/// O tipo de um **literal escrito no markup** (`ativo = false`, o `default` de um
/// prop, o `|0` de um padrão). No XML do `.gv` o `false` com e sem aspas é a mesma
/// coisa, então `true`/`false` é booleano e um número na forma canônica é número.
/// Texto vindo do `ctx` não passa por aqui: lá o tipo é o que foi gravado.
pub(crate) fn tag_do_literal(texto: &str) -> Option<Tag> {
    match texto {
        "true" | "false" => Some(Tag::Bool),
        _ => (texto_para_numero(texto)
            .and_then(numero_para_texto)
            .as_deref()
            == Some(texto))
        .then_some(Tag::Number),
    }
}

/// A verdade de um literal do markup (ver [`tag_do_literal`]), para quem só tem o
/// texto já resolvido em mãos: falso é `""`, `false` e `0`.
pub(crate) fn literal_verdadeiro(texto: &str) -> bool {
    let t = texto.trim();
    !(t.is_empty() || t == "false" || t == "0")
}

/// `true` quando um texto **sem tipo** se escreve igual a um valor falso (`"0"`,
/// `"false"`, `"[]"`…): é o caso em que o cache de avaliação precisa distinguir os
/// dois, porque o texto é o mesmo e a verdade não.
pub(crate) fn texto_ambiguo(texto: &str) -> bool {
    matches!(texto, "" | "false" | "null" | "[]" | "{}")
        || (texto.starts_with(['0', '-']) && texto.parse::<f64>() == Ok(0.0))
}

/// O texto canônico de um número, ou `None` para `NaN`/`±inf`.
pub(crate) fn numero_para_texto(n: f64) -> Option<String> {
    if !n.is_finite() {
        return None;
    }
    // 2^53: acima disso um f64 inteiro já não representa todo inteiro.
    const EXATO: f64 = 9_007_199_254_740_992.0;
    if n.fract() == 0.0 && n.abs() <= EXATO {
        // `-0.0` vira "0": o Luau não distingue, e "-0" confundiria quem compara texto.
        return Some(format!("{}", n as i64));
    }
    let abs = n.abs();
    Some(if abs >= 1e16 || (abs != 0.0 && abs < 1e-5) {
        format!("{n:e}")
    } else {
        format!("{n}")
    })
}

/// O número que `texto` guarda (o inverso de [`numero_para_texto`]).
pub(crate) fn texto_para_numero(texto: &str) -> Option<f64> {
    texto.parse::<f64>().ok().filter(|n| n.is_finite())
}

#[cfg(test)]
mod tests {

    /// O vínculo feito dentro de `each` grava no item da lista (F4.1).
    #[test]
    fn insert_no_caminho_grava_no_item_da_lista() {
        let mut m = ContextMap::new();
        m.insert_tagged(
            "lista".into(),
            r#"[{"nome":"a","ativo":true},{"nome":"b","ativo":false}]"#.into(),
            Some(Tag::Json),
        );
        assert!(m.insert_no_caminho("lista.1.nome", "novo", None));
        assert!(m.insert_no_caminho("lista.0.ativo", "false", Some(Tag::Bool)));
        assert_eq!(
            m.get("lista").map(String::as_str),
            Some(r#"[{"ativo":false,"nome":"a"},{"ativo":false,"nome":"novo"}]"#)
        );
        assert_eq!(m.tag("lista"), Some(Tag::Json));
        // Item que não existe, chave exata presente e prefixo que não é JSON: nada.
        assert!(!m.insert_no_caminho("lista.5.nome", "x", None));
        m.insert("plana.x".into(), "1".into());
        assert!(!m.insert_no_caminho("plana.x", "2", None));
        m.insert("texto".into(), "abc".into());
        assert!(!m.insert_no_caminho("texto.0", "z", None));
    }

    use super::*;

    #[test]
    fn a_versao_muda_so_quando_o_conteudo_muda() {
        let mut m = ContextMap::new();
        m.insert_json("l".into(), serde_json::json!([1, 2]));
        let v = m.versao_do_container("l").unwrap();
        m.insert_json("l".into(), serde_json::json!([1, 2]));
        assert_eq!(m.versao_do_container("l"), Some(v), "o mesmo valor");
        m.insert_tagged("l".into(), "[1,2]".into(), Some(Tag::Json));
        assert_eq!(m.versao_do_container("l"), Some(v), "o mesmo, como texto");
        m.insert("l".into(), "[1,2]".into());
        assert_ne!(m.versao_do_container("l"), Some(v), "perdeu o tipo");

        m.insert_json("l".into(), serde_json::json!([1, 3]));
        let v = m.versao_do_container("l").unwrap();
        assert!(m.insert_no_caminho("l.0", "1", Some(Tag::Number)));
        assert_eq!(m.versao_do_container("l"), Some(v), "o item já era 1");
        assert!(m.insert_no_caminho("l.0", "7", Some(Tag::Number)));
        assert_ne!(m.versao_do_container("l"), Some(v));
        assert_eq!(m.get("l").map(String::as_str), Some("[7,3]"));

        m.get_mut("l").unwrap().push(' ');
        assert_ne!(m.versao_do_container("l"), Some(v));
        assert_eq!(m.tag("l"), None);
        m.insert("t".into(), "texto".into());
        assert_eq!(m.versao_do_container("t"), None);
    }

    /// Alterar um item não copia a lista, a menos que alguém ainda a segure.
    #[test]
    fn alterar_um_item_nao_mexe_em_quem_segura_a_lista() {
        let mut m = ContextMap::new();
        m.insert_json("l".into(), serde_json::json!([{"a": 1}]));
        let p = Arc::as_ptr(m.container("l").unwrap());
        assert!(m.insert_no_caminho("l.0.a", "2", Some(Tag::Number)));
        assert_eq!(Arc::as_ptr(m.container("l").unwrap()), p, "no lugar");
        let segura = m.container("l").unwrap().clone();
        assert!(m.insert_no_caminho("l.0.a", "3", Some(Tag::Number)));
        assert_eq!(*segura, serde_json::json!([{"a": 2}]));
        assert_eq!(m.get("l").map(String::as_str), Some(r#"[{"a":3}]"#));
    }

    #[test]
    fn numeros_canonicos() {
        assert_eq!(numero_para_texto(3.0).as_deref(), Some("3"));
        assert_eq!(numero_para_texto(-0.0).as_deref(), Some("0"));
        assert_eq!(numero_para_texto(3.5).as_deref(), Some("3.5"));
        assert_eq!(numero_para_texto(0.1).as_deref(), Some("0.1"));
        assert_eq!(numero_para_texto(1e300).as_deref(), Some("1e300"));
        assert_eq!(numero_para_texto(1.5e-9).as_deref(), Some("1.5e-9"));
        assert_eq!(numero_para_texto(f64::NAN), None);
        assert_eq!(numero_para_texto(f64::INFINITY), None);
        // O grande acima de 2^53 não vira `i64::MAX`.
        assert_eq!(numero_para_texto(1e20).as_deref(), Some("1e20"));
    }

    #[test]
    fn numero_volta_ao_mesmo_valor() {
        for n in [
            0.0,
            1.0,
            -7.0,
            3.5,
            0.1,
            1e300,
            1.5e-9,
            9_007_199_254_740_992.0,
        ] {
            let t = numero_para_texto(n).unwrap();
            assert_eq!(texto_para_numero(&t), Some(n), "{t}");
        }
    }

    #[test]
    fn escrita_de_texto_apaga_o_tipo() {
        let mut data = ContextMap::default();
        data.insert_value("ativo".into(), true);
        assert_eq!(data.tag("ativo"), Some(Tag::Bool));
        assert_eq!(data.get("ativo").map(String::as_str), Some("true"));
        assert_eq!(data.value("ativo"), Some(Value::Bool(true)));
        // Um widget (ou o Rust) escreveu texto: a chave volta a ser string.
        data.insert("ativo".into(), "true".into());
        assert_eq!(data.tag("ativo"), None);
        assert_eq!(data.value("ativo"), Some(Value::String("true".into())));
        // Lista e objeto guardam o JSON compacto como exibição.
        data.insert_value("l".into(), serde_json::json!([1, 2]));
        assert_eq!(data.get("l").map(String::as_str), Some("[1,2]"));
        assert!(matches!(data.value("l"), Some(Value::List(v)) if v.len() == 2));
        // Copiar com `extend_from` leva o tipo junto.
        let mut outro = ContextMap::default();
        outro.extend_from(&data);
        assert_eq!(outro.tag("l"), Some(Tag::Json));
        // NaN não tem texto: não grava.
        assert!(!data.insert_value("n".into(), f64::NAN));
        assert!(!data.contains_key("n"));
    }
}
