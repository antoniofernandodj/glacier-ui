use crate::ContextMap;
use crate::ctx_types::Tag;
use crate::error::Result;
use crate::parser::{BoolAttr, NodeType, NumAttr, UiNode};
use crate::stylesheet::{
    Element, Lineage, Medidas, StateStyles, StyleRule, StyleSheet, resolve_classes,
    resolve_classes_in, resolve_state_classes, resolve_state_classes_in,
};
use std::cell::OnceCell;
use std::collections::HashMap;

use glacier_markup::expr::{Pedaco, buraco_unico, pedacos};
pub(crate) use glacier_markup::texto::find_script_open;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use glacier_markup::texto::script_lang_suportada;
pub use glacier_markup::texto::{normalize_bare_directives, strip_script};

/// O contexto **durante a avaliação**: a base (o contexto do motor) mais uma
/// cadeia de camadas com as variáveis locais — as vars de um item de `for-each`
/// (`{item.nome}`) e as props de um componente.
///
/// Existe para não **clonar a base**. A versão anterior fazia
/// `let mut local_context = context.clone()` por **item** de lista: com 45 linhas
/// na tela e um log de 100 KB no contexto, isso é copiar ~5 MB de string por
/// reavaliação — e a reavaliação roda a cada tecla e a cada mensagem do SSE. Era
/// o que fazia uma árvore de 600 nós custar 6,5 ms quando os nós em si custam
/// uma fração disso.
///
/// A busca vai da camada mais **interna** para a mais externa e só então na base,
/// então uma var local sombreia uma chave global de mesmo nome — exatamente o que
/// o `insert` sobre o clone fazia. As camadas têm poucas entradas (os campos de
/// um item), então a varredura linear é mais barata que um `HashMap`.
#[derive(Clone, Copy)]
pub struct EvalCtx<'a> {
    base: &'a ContextMap,
    /// A identidade de instância: só o que diz "qual cópia é esta" — o item de
    /// cada `each` (a `key`, ou a posição) e cada uso de componente. Separada do
    /// caminho de cache, que também carrega classe, estado e cadeia de seletores.
    ident: u64,
    /// A camada mais interna; cada uma aponta para a de fora (lista ligada na
    /// pilha, sem alocação).
    layer: Option<&'a Layer<'a>>,
    /// Registrador de leituras — toda chave consultada por [`EvalCtx::get`] é
    /// anotada aqui. É o que dá o **conjunto de dependências** de uma subárvore,
    /// e portanto o que torna possível saber que ela *não* precisa ser
    /// reconstruída. `None` quando ninguém está rastreando (avaliação avulsa).
    reads: Option<&'a Reads>,
    /// Identidade da **instância** desta posição na árvore avaliada: um hash do
    /// caminho (nó do AST + índice do item, acumulado a cada nível de
    /// `for-each`). Duas linhas de uma lista compartilham o nó do AST mas têm
    /// caminhos distintos — sem isso, uma sobrescreveria a entrada de cache da
    /// outra e o cache nunca acertaria.
    path: u64,
    /// Quantas camadas há sobre a base. É o que dá sentido à profundidade
    /// registrada em cada leitura (ver [`Frame`]).
    depth: u32,
}

/// Coleta as chaves de contexto lidas durante a avaliação, em **quadros**
/// aninhados: um por subárvore candidata a cache.
///
/// Ao fechar um quadro, suas leituras são mescladas no quadro de fora — uma
/// chave lida lá no fundo de uma subárvore também é dependência de todos os
/// ancestrais dela. Sem essa propagação, o cache do pai acharia que não depende
/// de algo de que depende, e serviria uma árvore velha: o pior tipo de bug de
/// UI, silencioso e intermitente. É por isso que o rastreamento vive no
/// [`EvalCtx::get`] — o **único** caminho de leitura — e não numa análise
/// estática do template, que poderia esquecer um caso.
/// As dependências de uma subárvore: cada chave de contexto que ela leu e o
/// valor que a chave tinha na avaliação. A entrada de cache só vale enquanto
/// **todas** ainda casarem.
pub type Deps = Vec<(String, Option<String>)>;

#[derive(Default)]
pub struct Reads {
    frames: std::cell::RefCell<Vec<Frame>>,
    /// Quantas vezes a avaliação dependeu de **onde** a subárvore está, e não de um valor:
    /// expandiu um componente ou um `slot` (o dono das ações e o conteúdo vêm do uso) ou
    /// traduziu a chave de um vínculo (o índice do item). Nada disso é leitura, e uma
    /// subárvore que o faça não é estática. Ver [`eval_filho`].
    do_lugar: std::cell::Cell<u64>,
}

/// Um quadro de leituras: as chaves lidas por uma subárvore, cada uma com o
/// valor visto e a **profundidade da camada que a resolveu** (0 = a base).
///
/// A profundidade é o que impede uma variável local de contaminar quem está por
/// fora. `{l.nome}` só existe na camada do item; se ela subisse até o conjunto de
/// dependências do *template*, o motor iria perguntar "o contexto ainda tem
/// `l.nome` com o valor X?" — e a resposta é sempre não, porque `l.nome` nunca
/// esteve no contexto. O template ficaria **eternamente sujo** e nunca
/// reaproveitaria nada. Ao fechar um quadro de profundidade `d`, só sobem as
/// leituras resolvidas *fora* dele (`src < d`).
struct Frame {
    depth: u32,
    reads: FxMap<String, (Option<String>, u32)>,
    /// Quantas instâncias de ViewModel já estavam coletadas quando o quadro abriu: as que
    /// vierem depois são desta subárvore. Ver [`CacheEntry::montadas`].
    montadas: usize,
}

impl Reads {
    /// Anota a leitura de `key` (o valor visto e a profundidade que a resolveu)
    /// no quadro corrente.
    fn record(&self, key: &str, value: Option<&str>, src: u32) {
        if let Some(frame) = self.frames.borrow_mut().last_mut() {
            // A mesma chave é lida muitas vezes por subárvore, e o `entry` da
            // `std` exige a chave **possuída** — ou seja, alocava uma `String`
            // a cada leitura só para descobrir que já havia uma igual guardada.
            // A consulta antes da inserção troca essa alocação por um segundo
            // hash, e o hash aqui é o [`FxHasher`].
            if frame.reads.contains_key(key) {
                return;
            }
            frame
                .reads
                .insert(key.to_string(), (value.map(str::to_string), src));
        }
    }

    fn push(&self, depth: u32) {
        self.frames.borrow_mut().push(Frame {
            depth,
            reads: FxMap::default(),
            montadas: MONTADAS.with(|m| m.borrow().as_ref().map_or(0, Vec::len)),
        });
    }

    /// As instâncias de ViewModel coletadas desde que o quadro corrente abriu.
    fn montadas(&self) -> std::sync::Arc<[InstanciaMontada]> {
        let inicio = self.frames.borrow().last().map_or(0, |f| f.montadas);
        MONTADAS.with(|m| {
            m.borrow()
                .as_ref()
                .and_then(|v| v.get(inicio..))
                .unwrap_or_default()
                .into()
        })
    }

    /// Fecha o quadro corrente, devolvendo **todas** as suas dependências (é o
    /// que valida a entrada de cache dele, avaliada com as camadas em vigor) e
    /// propagando para o quadro de fora só as que vêm de fora dele.
    fn pop(&self) -> Deps {
        let mut frames = self.frames.borrow_mut();
        let Some(frame) = frames.pop() else {
            return Vec::new();
        };
        if let Some(parent) = frames.last_mut() {
            for (k, (v, src)) in &frame.reads {
                if *src < frame.depth {
                    parent
                        .reads
                        .entry(k.clone())
                        .or_insert_with(|| (v.clone(), *src));
                }
            }
        }
        frame.reads.into_iter().map(|(k, (v, _))| (k, v)).collect()
    }

    /// Propaga as dependências de uma subárvore **reaproveitada do cache** (que
    /// portanto não foi reavaliada, e não registrou leitura nenhuma) para o
    /// quadro corrente — senão o ancestral acharia que não depende delas.
    ///
    /// `depth` é a profundidade da subárvore reusada: mesma regra do `pop`, só
    /// sobe o que foi resolvido fora dela.
    fn merge(&self, deps: &[(String, Option<String>)], depth: u32, ctx: &EvalCtx) {
        let mut frames = self.frames.borrow_mut();
        let Some(frame) = frames.last_mut() else {
            return;
        };
        for (k, v) in deps {
            // A entrada de cache guarda o valor, não a origem — recalculamos a
            // profundidade contra as camadas de agora (as mesmas contra as quais
            // as dependências acabaram de ser validadas).
            // Numa lista reaproveitada, a chave de fora do item é a mesma em toda linha:
            // já registrada, não há o que procurar de novo.
            if frame.reads.contains_key(k) {
                continue;
            }
            let origem = ctx.src_depth(k);
            if origem < depth {
                frame.reads.insert(k.clone(), (v.clone(), origem));
            }
        }
    }
}

/// Subárvores já avaliadas, guardadas entre reavaliações e reaproveitadas quando
/// nada de que dependem mudou.
///
/// Reusar custa um `clone` da subárvore; medido na árvore real do rustploy,
/// clonar é **14× mais barato** que reavaliar (0,75 µs/nó contra 10,5 µs/nó — o
/// grosso de avaliar um nó é resolver o estilo dele e montar um `UiNode` de ~40
/// campos). É essa razão que faz a memoização valer a pena.
#[derive(Default)]
pub struct EvalCache {
    /// A época dos [`crate::render_inputs::RenderInputs`] em que estas entradas
    /// foram construídas. Quando ela avança — folha de estilo nova, viewport
    /// cruzando `@media`, markup recarregado —, tudo aqui pode estar obsoleto e
    /// o cache se descarta sozinho em [`EvalCache::sync`]. É o que tirou essa
    /// invariante das mãos de quem escreve o call-site.
    epoch: u64,
    entries: FxMap<u64, CacheEntry>,
    /// Entradas tocadas na passada corrente. O que sobrar fora daqui ao final é
    /// lixo (uma linha que saiu da lista) e é varrido — senão o cache cresceria
    /// sem limite ao longo da vida do app.
    live: std::collections::HashSet<u64, Fx>,
    /// Arrays de `for-each` **já parseados**, por chave de contexto.
    ///
    /// Uma coleção mora no contexto como **texto** (`"[{...},{...}]"`), e o
    /// `for-each` precisava dela como `Value` — então parseava a lista inteira
    /// a cada reavaliação, mesmo quando nada nela tinha mudado e todos os itens
    /// vinham do cache. Numa lista de 300 linhas isso era ~14% de todo o
    /// trabalho de uma mudança de estado: parse, um `BTreeMap` por objeto, e o
    /// descarte de tudo em seguida.
    ///
    /// A validade é conferida **comparando o texto**, não um hash: a cópia
    /// guardada aqui e a do contexto têm de ser iguais byte a byte. Um `memcmp`
    /// de 20 KB é ordens de grandeza mais barato que o parse, e não abre a
    /// porta para o que um hash de 64 bits abriria — servir a lista velha por
    /// colisão, silenciosamente.
    json: FxMap<String, (String, std::sync::Arc<Vec<serde_json::Value>>)>,
    /// O estilo de folha já resolvido, por [`PedidoDeEstilo`]: as cem linhas de uma lista
    /// pedem o mesmo. As folhas não entram na chave porque a época as cobre.
    estilos: FxMap<u64, EstiloGuardado>,
    /// Os insets da área segura com que [`Self::estilos`] foi resolvido (`var(--safe-top)`),
    /// que mudam sem avançar a época.
    insets: Option<crate::safearea::Insets>,
    /// As subárvores que não leem nada do contexto, já avaliadas. Uma só para todas as
    /// linhas de uma lista: sem leitura, o resultado não depende de quem é o item.
    /// Ver [`eval_filho`].
    estaticas: FxMap<u64, UiNode>,
    /// Os nós (`node_id`) que já se viu lerem alguma coisa: não vale tentar de novo.
    dinamicos: std::collections::HashSet<u64, Fx>,
}

struct CacheEntry {
    /// As chaves de que a subárvore depende, e o valor que tinham quando ela foi
    /// construída. A entrada só vale enquanto **todos** ainda casarem.
    ///
    /// Compartilhada por `Arc` porque um acerto de cache precisa dela **e** do
    /// `&mut` no cache ao mesmo tempo: antes, o jeito de sair dessa disputa era
    /// clonar o vetor inteiro de pares de `String` a cada acerto — trabalho puro
    /// de empréstimo, invisível e pago por item de lista.
    deps: std::sync::Arc<Deps>,
    nodes: crate::parser::Children,
    /// As instâncias de ViewModel que a subárvore contém. Reaproveitar os nós sem
    /// reportá-las faria o motor dá-las por desmontadas: elas continuariam na tela, mas
    /// parariam de receber o que muda nos `app_store` e nos derivados.
    montadas: std::sync::Arc<[InstanciaMontada]>,
}

impl EvalCache {
    /// Alinha o cache com a época atual dos [`crate::render_inputs::RenderInputs`]:
    /// se ela avançou, **descarta tudo** e devolve `true`.
    ///
    /// É o coração da correção do cache. O que ele rastreia são chaves de
    /// *contexto*; folha de estilo, viewport e markup mudam a árvore sem passar
    /// por leitura nenhuma. Em vez de pedir a cada call-site que se lembre de
    /// avisar — oito lembretes espalhados, na primeira versão, e um deles já
    /// estava furado —, os inputs contam as próprias mudanças e o cache confere a
    /// conta.
    pub fn sync(&mut self, epoch: u64) -> bool {
        if self.epoch == epoch {
            return false;
        }
        self.epoch = epoch;
        self.entries.clear();
        self.live.clear();
        self.json.clear();
        self.estilos.clear();
        self.estaticas.clear();
        self.dinamicos.clear();
        true
    }

    /// Remove as entradas não usadas na última passada (itens que sumiram da
    /// lista). Chamado ao fim de cada avaliação de template.
    fn sweep(&mut self) {
        self.entries.retain(|k, _| self.live.contains(k));
        self.live.clear();
    }

    /// O array de `chave` já parseado, reaproveitando o parse anterior quando o
    /// texto no contexto é **exatamente** o mesmo. Devolve `None` quando a
    /// chave não existe ou não guarda um array JSON.
    fn array(
        &mut self,
        chave: &str,
        bruto: &str,
    ) -> Option<std::sync::Arc<Vec<serde_json::Value>>> {
        if let Some((texto, arr)) = self.json.get(chave)
            && texto == bruto
        {
            return Some(std::sync::Arc::clone(arr));
        }
        let serde_json::Value::Array(arr) = serde_json::from_str(bruto).ok()? else {
            // Não é array: não guarda nada (e limpa o que houvesse), para não
            // manter viva a lista antiga de uma chave que virou outra coisa.
            self.json.remove(chave);
            return None;
        };
        let arr = std::sync::Arc::new(arr);
        self.json
            .insert(chave.to_string(), (bruto.to_string(), arr.clone()));
        Some(arr)
    }
}

/// O item de um `for-each` **ainda como JSON**, resolvido campo a campo só
/// quando alguém lê.
///
/// A versão ansiosa disto — materializar `{item.campo}` para todo campo, mais
/// uma serialização do item inteiro para o `{item}` de um `spread=` — rodava
/// por item **antes** da consulta ao cache, ou seja, também para o item que ia
/// ser reaproveitado inteiro. Numa lista de 2000 linhas de 4 campos eram 8000
/// `format!` mais 8000 clones mais 2000 serializações, jogados fora em seguida.
///
/// Preguiçoso, cada leitura paga só por si — e o caso comum não paga nada: um
/// campo de **texto** sai emprestado direto do JSON, sem alocar. O que sobra
/// (número, booleano, o item inteiro) materializa uma vez, numa [`OnceCell`],
/// e fica.
struct ItemVars<'a> {
    /// O nome da variável do laço (`var="l"` → `"l"`).
    var: &'a str,
    /// Os campos do objeto: o nome **emprestado do próprio JSON**, o valor cru,
    /// e a materialização sob demanda de quem não for string.
    campos: Vec<(&'a str, &'a serde_json::Value, OnceCell<String>)>,
    /// O item inteiro (`{item}`, o que um `spread=` repassa a um componente),
    /// serializado só se for lido.
    inteiro: (&'a serde_json::Value, OnceCell<String>),
    /// A chave da lista e a posição do item nela: é o que faz um vínculo
    /// `::value = @linha.campo` gravar no item da lista (`lista.3.campo`), e não
    /// numa chave solta `linha.campo` que ninguém lê. `None` onde a posição não é
    /// a da lista (linhas ordenadas de um `tableview`).
    origem: Option<(String, usize)>,
}

impl ItemVars<'_> {
    /// `var.campo.resto…` descendo direto no JSON já interpretado do item — sem
    /// reserializar o campo para reinterpretá-lo (o caminho geral faria isso a
    /// cada leitura). `None` se a chave não é desta variável ou o caminho não
    /// resolve. Só os caminhos com **dois ou mais** segmentos depois da variável:
    /// `var.campo` é o [`ItemVars::get`].
    fn get_path(&self, key: &str) -> Option<String> {
        let resto = key.strip_prefix(self.var)?.strip_prefix('.')?;
        let (primeiro, caminho) = resto.split_once('.')?;
        let (_, val, _) = self.campos.iter().find(|(k, _, _)| *k == primeiro)?;
        crate::ctx_path::folha_em(val, caminho)
    }

    /// [`ItemVars::get`] com o tipo que o campo tem no JSON do item.
    fn valor(&self, key: &str) -> Option<crate::expr::Valor> {
        if key == self.var {
            return Some(crate::expr::de_json(self.inteiro.0.clone()));
        }
        let campo = key.strip_prefix(self.var)?.strip_prefix('.')?;
        let (_, val, _) = self.campos.iter().find(|(k, _, _)| *k == campo)?;
        Some(crate::expr::de_json((*val).clone()))
    }

    /// [`ItemVars::get_path`] com o tipo da folha.
    fn valor_path(&self, key: &str) -> Option<crate::expr::Valor> {
        let resto = key.strip_prefix(self.var)?.strip_prefix('.')?;
        let (primeiro, caminho) = resto.split_once('.')?;
        let (_, val, _) = self.campos.iter().find(|(k, _, _)| *k == primeiro)?;
        let mut v: &serde_json::Value = val;
        for seg in caminho.split('.') {
            v = match v {
                serde_json::Value::Object(m) => m.get(seg)?,
                serde_json::Value::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(crate::expr::de_json(v.clone()))
    }

    /// O JSON de `key` neste item: ele inteiro, um campo, ou o que o caminho alcança.
    fn cru(&self, key: &str) -> Option<&serde_json::Value> {
        if key == self.var {
            return Some(self.inteiro.0);
        }
        let resto = key.strip_prefix(self.var)?.strip_prefix('.')?;
        if let Some((_, v, _)) = self.campos.iter().find(|(k, _, _)| *k == resto) {
            return Some(v);
        }
        crate::ctx_path::descer(self.inteiro.0, resto)
    }

    /// `true` se [`ItemVars::get`] acharia `key`, sem serializar nada.
    fn tem(&self, key: &str) -> bool {
        key == self.var
            || key
                .strip_prefix(self.var)
                .and_then(|r| r.strip_prefix('.'))
                .is_some_and(|campo| self.campos.iter().any(|(k, _, _)| *k == campo))
    }

    /// O valor de `key` neste item, ou `None` se a chave não é dele.
    fn get(&self, key: &str) -> Option<&str> {
        if key == self.var {
            let (v, memo) = &self.inteiro;
            // `json_scalar` já faz a distinção que importa: uma string sai crua
            // (item escalar), e todo o resto — objeto incluído — sai como JSON,
            // que é o que um `spread=` espera receber de volta.
            return Some(memo.get_or_init(|| json_scalar(v)));
        }
        let campo = key.strip_prefix(self.var)?.strip_prefix('.')?;
        let (_, val, memo) = self.campos.iter().find(|(k, _, _)| *k == campo)?;
        Some(match val {
            // O caso esmagadoramente comum: sai emprestado, zero alocação.
            serde_json::Value::String(s) => s.as_str(),
            outro => memo.get_or_init(|| json_scalar(outro)),
        })
    }
}

/// O hash da `std` é o SipHash, escolhido para resistir a ataque de colisão em
/// mapa alimentado por entrada hostil — um servidor web. Aqui não há nada
/// disso: as chaves são nomes de variável do próprio app e caminhos de nó
/// gerados pelo motor, e o custo aparece no perfil como **18% de todo o
/// trabalho** de uma mudança de estado (hashar um `u64` com SipHash, uma vez
/// por consulta ao cache, é o caso mais absurdo).
///
/// Este é o FxHash do rustc: uma multiplicação e um shift por palavra. Trocado
/// só nos mapas **internos** do avaliador — o `HashMap` do contexto é tipo
/// público (`GlacierUI::context`) e fica como está.
#[derive(Default, Clone, Copy)]
pub struct FxHasher {
    hash: u64,
}

impl FxHasher {
    const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

    #[inline]
    fn adiciona(&mut self, palavra: u64) {
        self.hash = (self.hash.rotate_left(5) ^ palavra).wrapping_mul(Self::SEED);
    }
}

impl std::hash::Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut resto = bytes;
        while resto.len() >= 8 {
            let (a, b) = resto.split_at(8);
            self.adiciona(u64::from_ne_bytes(a.try_into().unwrap()));
            resto = b;
        }
        if !resto.is_empty() {
            let mut buf = [0u8; 8];
            buf[..resto.len()].copy_from_slice(resto);
            self.adiciona(u64::from_ne_bytes(buf));
        }
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.adiciona(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.adiciona(n as u64);
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.adiciona(n as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }
}

/// `BuildHasher` do [`FxHasher`], para os mapas internos do avaliador.
pub type Fx = std::hash::BuildHasherDefault<FxHasher>;

/// `HashMap` com o hash rápido.
pub(crate) type FxMap<K, V> = HashMap<K, V, Fx>;

/// O mesmo, visível fora do avaliador.
pub type FxMapPub<K, V> = HashMap<K, V, Fx>;

/// O texto de uma variável de camada: próprio, ou o de uma chave do contexto que guarda
/// uma lista ou um objeto, que só vira texto (ou só é lida como valor) se alguém pedir.
enum Texto<'a> {
    Pronto(String),
    DoContexto(&'a ContextMap, String),
}

impl Texto<'_> {
    fn as_str(&self) -> &str {
        match self {
            Texto::Pronto(s) => s,
            Texto::DoContexto(ctx, chave) => ctx.get(chave).map_or("", String::as_str),
        }
    }

    /// O contexto e a chave, quando a variável é uma lista ou um objeto dele.
    fn do_contexto(&self) -> Option<(&ContextMap, &str)> {
        match self {
            Texto::Pronto(_) => None,
            Texto::DoContexto(ctx, chave) => Some((ctx, chave)),
        }
    }
}

/// De onde sai uma lista ou um objeto ainda como valor. Ver [`EvalCtx::fonte`].
enum Fonte<'x, 'k> {
    /// Uma chave do contexto (direto, ou pelo estado de uma instância).
    Chave(&'x ContextMap, &'k str),
    /// Existe, mas só como texto (uma prop, um campo de item, um texto comum).
    SoTexto,
    Ausente,
}

/// Os itens de um `each`.
enum Itens<'x> {
    /// Uma lista dentro do item de um `each` de fora.
    DoItem(&'x Vec<serde_json::Value>),
    /// Dentro de uma chave do contexto, no caminho (vazio = a chave inteira).
    DaChave(std::sync::Arc<serde_json::Value>, String),
    /// Interpretada de um texto.
    DoTexto(std::sync::Arc<Vec<serde_json::Value>>),
}

impl Itens<'_> {
    fn lista(&self) -> &[serde_json::Value] {
        match self {
            Itens::DoItem(l) => l,
            Itens::DoTexto(l) => l,
            Itens::DaChave(raiz, caminho) => folha_do_caminho(raiz, caminho)
                .and_then(serde_json::Value::as_array)
                .map_or(&[], Vec::as_slice),
        }
    }
}

fn folha_do_caminho<'v>(
    raiz: &'v serde_json::Value,
    caminho: &str,
) -> Option<&'v serde_json::Value> {
    if caminho.is_empty() {
        Some(raiz)
    } else {
        crate::ctx_path::descer(raiz, caminho)
    }
}

/// Um conjunto de variáveis locais empilhado sobre o contexto. Ver [`EvalCtx`].
pub struct Layer<'a> {
    /// `(chave, texto, tipo)` — o tipo acompanha o valor para dentro do componente
    /// e do item, senão um bool `false` passado como prop viraria o texto
    /// "false", que é verdadeiro.
    vars: Vec<(String, Texto<'a>, Option<Tag>)>,
    /// As variáveis de um item de `for-each`, preguiçosas. Ver [`ItemVars`].
    item: Option<ItemVars<'a>>,
    outer: Option<&'a Layer<'a>>,
    /// Variáveis desta camada que são o **estado de uma instância**: `(nome, chave no
    /// contexto)`. Lê-las dentro da expansão tem de registrar também a chave real
    /// (`__estado.<inst>.<nome>`) como dependência, senão a tela de fora nunca saberia
    /// que o estado mudou. Quase sempre vazio.
    estado: Vec<(String, String)>,
}

impl<'a> Layer<'a> {
    fn new(outer: Option<&'a Layer<'a>>) -> Self {
        Self {
            vars: Vec::new(),
            item: None,
            outer,
            estado: Vec::new(),
        }
    }

    /// A chave do contexto de que `key` é o espelho, se alguma camada da cadeia trouxe
    /// essa variável do estado de uma instância. Só olha a lista `estado` (quase sempre
    /// vazia): sombrear uma variável de estado por outra de mesmo nome, no meio da
    /// cadeia, só acrescentaria uma dependência a mais — nunca perde uma.
    fn chave_de_estado(&self, key: &str) -> Option<&str> {
        // `errors.dominio` lê um caminho dentro do estado `errors`: a variável é a
        // raiz do caminho.
        let raiz = key.split('.').next().unwrap_or(key);
        let mut cur = Some(self);
        while let Some(l) = cur {
            if let Some((_, chave)) = l.estado.iter().find(|(nome, _)| nome == raiz) {
                return Some(chave.as_str());
            }
            cur = l.outer;
        }
        None
    }

    fn set(&mut self, key: String, value: String, tag: Option<Tag>) {
        self.set_texto(key, Texto::Pronto(value), tag);
    }

    fn set_texto(&mut self, key: String, value: Texto<'a>, tag: Option<Tag>) {
        // Uma chave repetida na MESMA camada sobrescreve (semântica de `insert`).
        match self.vars.iter_mut().find(|(k, _, _)| *k == key) {
            Some(slot) => {
                slot.1 = value;
                slot.2 = tag;
            }
            None => self.vars.push((key, value, tag)),
        }
    }

    /// O texto **e o tipo** de `key` na própria camada (sem descer): é o que a
    /// coleta de instâncias de ViewModel grava, porque quer exatamente as props que
    /// este componente recebeu — não as que uma camada de fora sombreia.
    fn texto_local(&self, key: &str) -> Option<(String, Option<Tag>)> {
        self.vars
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, v, t)| (v.as_str().to_string(), *t))
    }

    /// O valor **com tipo** de `key` nas camadas, na mesma ordem de busca do
    /// [`Layer::get`].
    fn valor(&self, key: &str) -> Option<crate::expr::Valor> {
        let mut cur = Some(self);
        while let Some(l) = cur {
            if let Some((_, v, tag)) = l.vars.iter().find(|(k, _, _)| k == key) {
                if *tag == Some(Tag::Json)
                    && let Some((ctx, chave)) = v.do_contexto()
                    && let Some(j) = ctx.container(chave)
                {
                    return Some(crate::expr::de_json((**j).clone()));
                }
                return Some(valor_do_tipo(v.as_str().to_string(), *tag));
            }
            if let Some(v) = l.item.as_ref().and_then(|i| i.valor(key)) {
                return Some(v);
            }
            cur = l.outer;
        }
        None
    }

    /// O mesmo para o caminho aninhado de uma variável de item.
    fn valor_path(&self, key: &str) -> Option<crate::expr::Valor> {
        let mut cur = Some(self);
        while let Some(l) = cur {
            if let Some(v) = l.item.as_ref().and_then(|i| i.valor_path(key)) {
                return Some(v);
            }
            cur = l.outer;
        }
        None
    }

    /// O valor de `key` e a **profundidade** da camada que o resolveu, sabendo
    /// que `self` está em `depth`. Cada passo para fora desce um nível; 0 é a
    /// base. Ver [`Frame`].
    /// O caminho aninhado de uma variável de item (`i.endereco.cidade`), na camada
    /// mais interna que o resolve. Ver [`ItemVars::get_path`].
    fn get_path(&self, key: &str, depth: u32) -> Option<(String, u32)> {
        let mut cur = Some(self);
        let mut d = depth;
        while let Some(l) = cur {
            if let Some(v) = l.item.as_ref().and_then(|i| i.get_path(key)) {
                return Some((v, d));
            }
            cur = l.outer;
            d = d.saturating_sub(1);
        }
        None
    }

    fn get(&self, key: &str, depth: u32) -> Option<(&str, u32)> {
        let mut cur = Some(self);
        let mut d = depth;
        while let Some(l) = cur {
            // `vars` primeiro: é onde mora o que foi escrito por cima do item
            // (o `{var.__dragging}`, por exemplo, que sobrescreve um campo
            // homônimo — a mesma precedência que o `set` ansioso dava).
            if let Some((_, v, _)) = l.vars.iter().find(|(k, _, _)| k == key) {
                return Some((v.as_str(), d));
            }
            if let Some(v) = l.item.as_ref().and_then(|i| i.get(key)) {
                return Some((v, d));
            }
            cur = l.outer;
            d = d.saturating_sub(1);
        }
        None
    }
}

impl<'a> Layer<'a> {
    /// Quem dá `key`, sem montar texto: a variável ou o item, e a profundidade.
    fn fonte(&self, key: &str, depth: u32) -> Option<(Fonte<'_, '_>, u32)> {
        let mut cur = Some(self);
        let mut d = depth;
        while let Some(l) = cur {
            if let Some((_, v, _)) = l.vars.iter().find(|(k, _, _)| k == key) {
                let f = match v.do_contexto() {
                    Some((ctx, chave)) => Fonte::Chave(ctx, chave),
                    None => Fonte::SoTexto,
                };
                return Some((f, d));
            }
            if l.item.as_ref().is_some_and(|i| i.tem(key)) {
                return Some((Fonte::SoTexto, d));
            }
            cur = l.outer;
            d = d.saturating_sub(1);
        }
        None
    }

    /// A lista em `key`, quando ela é (ou está dentro de) um campo de item de `each`.
    fn lista_do_item(&self, key: &str) -> Option<&Vec<serde_json::Value>> {
        let mut cur = Some(self);
        while let Some(l) = cur {
            if l.vars.iter().any(|(k, _, _)| k == key) {
                return None;
            }
            if let Some(v) = l.item.as_ref().and_then(|i| i.cru(key)) {
                return v.as_array();
            }
            cur = l.outer;
        }
        None
    }
}

impl<'a> EvalCtx<'a> {
    /// Quem dá `key` **exata**, sem montar o texto dela, e a profundidade.
    fn fonte<'x: 'k, 'k>(&'x self, key: &'k str) -> (Fonte<'x, 'k>, u32) {
        if let Some(achada) = self.layer.and_then(|l| l.fonte(key, self.depth)) {
            return achada;
        }
        if self.base.versao_do_container(key).is_some() {
            (Fonte::Chave(self.base, key), 0)
        } else if self.base.contains_key(key) {
            (Fonte::SoTexto, 0)
        } else {
            (Fonte::Ausente, 0)
        }
    }

    /// O contexto e a chave da lista ou do objeto que contém `key`, com o caminho que falta
    /// descer (vazio quando `key` é a própria chave). `None` quando `key` não sai de um
    /// valor do contexto: aí vale o texto.
    fn raiz<'x: 'k, 'k>(&'x self, key: &'k str) -> Option<(&'x ContextMap, &'k str, &'k str, u32)> {
        if key.starts_with("media.") {
            return None;
        }
        match self.fonte(key) {
            (Fonte::Chave(ctx, chave), d) => return Some((ctx, chave, "", d)),
            (Fonte::SoTexto, _) => return None,
            (Fonte::Ausente, _) => {}
        }
        // O maior prefixo que existe decide, como em `ctx_path::resolver`.
        for (p, _) in key.rmatch_indices('.') {
            match self.fonte(&key[..p]) {
                (Fonte::Chave(ctx, chave), d) => return Some((ctx, chave, &key[p + 1..], d)),
                (Fonte::SoTexto, _) => return None,
                (Fonte::Ausente, _) => {}
            }
        }
        None
    }

    /// O valor de `key` dentro de uma lista ou de um objeto do contexto, sem passar por
    /// texto, e a profundidade. `None` = não é o caso; `Some((None, _))` = o caminho não
    /// existe lá dentro.
    fn no_valor<'x>(&'x self, key: &str) -> Option<(Option<&'x serde_json::Value>, u32)> {
        let (ctx, chave, caminho, d) = self.raiz(key)?;
        Some((folha_do_caminho(ctx.container(chave)?, caminho), d))
    }

    /// Os itens que `each @key` percorre, registrando a leitura.
    fn itens<'x>(&'x self, key: &str, cache: &mut EvalCache) -> Option<Itens<'x>> {
        if let Some((ctx, chave, caminho, d)) = self.raiz(key)
            && let Some(raiz) = ctx.container(chave)
        {
            if folha_do_caminho(raiz, caminho).is_some() {
                self.leu_versao(key, ctx, chave, d);
            } else {
                self.leu(key, None, d);
            }
            return folha_do_caminho(raiz, caminho)?
                .is_array()
                .then(|| Itens::DaChave(std::sync::Arc::clone(raiz), caminho.to_string()));
        }
        let bruto = self.get(key)?;
        if let Some(l) = self.layer.and_then(|l| l.lista_do_item(key)) {
            return Some(Itens::DoItem(l));
        }
        cache.array(key, &bruto).map(Itens::DoTexto)
    }

    /// Contexto de avaliação sobre `base`, sem camadas nem rastreamento.
    pub fn new(base: &'a ContextMap) -> Self {
        Self {
            base,
            layer: None,
            reads: None,
            path: 0,
            ident: 0,
            depth: 0,
        }
    }

    /// O mesmo, rastreando as leituras em `reads` (o que habilita o cache).
    fn tracked(base: &'a ContextMap, reads: &'a Reads) -> Self {
        Self {
            base,
            layer: None,
            reads: Some(reads),
            path: 0,
            ident: 0,
            depth: 0,
        }
    }

    /// `container.width` (e `height`, `portrait`): o tamanho do container mais próximo.
    ///
    /// Ao contrário de `media`, `container` é um nome comum (a tela de um painel de Docker
    /// itera `@containers as container`), então uma chave ou variável do app com esse nome
    /// vence. `__container.` é a forma interna, que nada sombreia.
    fn campo_do_container<'k>(&self, key: &'k str) -> Option<&'k str> {
        let campo = match key.strip_prefix("__container.") {
            Some(c) => return Some(c),
            None => key.strip_prefix("container.")?,
        };
        (matches!(campo, "width" | "height" | "portrait")
            && matches!(self.fonte("container").0, Fonte::Ausente)
            && self.exata(key).is_none())
        .then_some(campo)
    }

    /// O tamanho do container mais próximo acima do nó em avaliação: o medido ou, antes do
    /// primeiro layout e fora de qualquer container, o da janela.
    ///
    /// A leitura fica registrada pela chave do container, que é a que o motor regrava.
    pub(crate) fn tamanho_do_container(&self) -> Option<(f32, f32)> {
        let medido = container_atual().and_then(|id| {
            let chave = format!("{}{id:x}", crate::container::PREFIXO);
            let texto = self.base.get(&chave).map(String::as_str);
            if let Some(r) = self.reads {
                r.record(&chave, texto, 0);
            }
            crate::container::le_tamanho(texto?)
        });
        medido.or_else(janela_atual)
    }

    /// Resolve `key` sem registrar a leitura: o valor e a profundidade da camada
    /// que o deu (0 = base).
    ///
    /// A chave **exata** vence (camadas, depois base); só se ela não existe e tem
    /// ponto é que se tenta o caminho dentro de um JSON do contexto
    /// (`@msg.ola`, ver [`crate::ctx_path`]). A profundidade do resultado é a do
    /// prefixo que o deu — é o que mantém o rastreamento de dependências correto.
    fn lookup(&self, key: &str) -> (Option<std::borrow::Cow<'_, str>>, u32) {
        if let Some(campo) = key.strip_prefix("media.") {
            let valor = match campo {
                "width" => media_width().map(|v| v.to_string()),
                "height" => media_atual().map(|m| m.height.to_string()),
                "portrait" => media_atual().map(|m| (m.height > m.width).to_string()),
                "platform" => Some(current_platform().to_string()),
                _ => None,
            };
            if let Some(v) = valor {
                return (Some(std::borrow::Cow::Owned(v)), 0);
            }
        }
        if let Some(campo) = self.campo_do_container(key) {
            let valor = self.tamanho_do_container().map(|(l, a)| match campo {
                "width" => l.to_string(),
                "height" => a.to_string(),
                _ => (a > l).to_string(),
            });
            return (valor.map(std::borrow::Cow::Owned), 0);
        }
        if let Some((v, d)) = self.exata(key) {
            return (Some(std::borrow::Cow::Borrowed(v)), d);
        }
        if key.contains('.') {
            // O item de um `for-each` já está interpretado: desce direto nele.
            if let Some((v, d)) = self.layer.and_then(|l| l.get_path(key, self.depth)) {
                return (Some(std::borrow::Cow::Owned(v)), d);
            }
            // Uma tabela do contexto também.
            match self.no_valor(key) {
                Some((Some(serde_json::Value::String(s)), d)) => {
                    return (Some(std::borrow::Cow::Borrowed(s)), d);
                }
                Some((None | Some(serde_json::Value::Null), _)) => {}
                Some((Some(outro), d)) => {
                    return (Some(std::borrow::Cow::Owned(outro.to_string())), d);
                }
                None => {
                    if let Some((v, d)) = crate::ctx_path::resolver(key, |k| {
                        self.exata(k)
                            .map(|(v, d)| (std::borrow::Cow::Borrowed(v), d))
                    }) {
                        return (Some(v), d);
                    }
                }
            }
        }
        // `@app.x` — o global **explícito** (Frente 2 do `TODO.md`): não existe
        // uma chave literal `app.x`, então o prefixo fura as camadas do
        // componente (estado, props, item de `each`) e lê a base. Onde `@x` é o
        // nome local sombreando o global, `@app.x` é a saída visível.
        if let Some(global) = key.strip_prefix("app.")
            && let Some(v) = self.base.get(global)
        {
            return (Some(std::borrow::Cow::Borrowed(v.as_str())), 0);
        }
        (None, 0)
    }

    /// Registra a leitura de `key` — e a da chave global que um `@app.x` abriu.
    fn leu(&self, key: &str, value: Option<&str>, src: u32) {
        let Some(reads) = self.reads else { return };
        // Já registrada por `tamanho_do_container`, com a chave do container.
        if self.campo_do_container(key).is_some() {
            return;
        }
        // Uma lista ou um objeto inteiro entra pela versão, e não pelo texto.
        if value.is_some_and(crate::ctx_types::parece_container)
            && let (Fonte::Chave(ctx, chave), d) = self.fonte(key)
        {
            self.leu_versao(key, ctx, chave, d);
            return;
        }
        reads.record(key, self.assinatura(key, value).as_deref(), src);
        self.leu_por_tras(key, src);
    }

    /// Registra a leitura de `key`, que saiu da lista ou do objeto em `ctx[chave]`.
    fn leu_versao(&self, key: &str, ctx: &ContextMap, chave: &str, src: u32) {
        let Some(reads) = self.reads else { return };
        reads.record(key, assinatura_da_chave(ctx, chave).as_deref(), src);
        self.leu_por_tras(key, src);
    }

    /// As chaves do contexto por trás de uma leitura feita por outro nome.
    fn leu_por_tras(&self, key: &str, src: u32) {
        let Some(reads) = self.reads else { return };
        // O estado de uma instância chega por camada, mas mora no contexto: a leitura é
        // também uma dependência dessa chave, que é a que sobe até a tela e a invalida
        // quando o estado muda. Um caminho (`errors.campo`) resolve a profundidade 0 mesmo
        // vindo da camada, por isso o ponto também dispara a busca.
        if (src != 0 || key.contains('.'))
            && let Some(chave) = self.layer.and_then(|l| l.chave_de_estado(key))
        {
            reads.record(chave, self.assinatura_da_base(chave).as_deref(), 0);
        }
        if src != 0 {
            return;
        }
        if let Some(global) = key.strip_prefix("app.")
            && self.base.contains_key(global)
        {
            reads.record(global, self.assinatura_da_base(global).as_deref(), 0);
        }
    }

    /// A assinatura de uma chave da base, vista **como chave da base** (a camada que a
    /// espelha com outro nome não entra).
    fn assinatura_da_base(&self, chave: &str) -> Option<String> {
        assinatura_da_chave(self.base, chave)
    }

    /// A chave exata, sem caminho: camadas locais primeiro, base depois.
    fn exata(&self, key: &str) -> Option<(&str, u32)> {
        match self.layer.and_then(|l| l.get(key, self.depth)) {
            Some(achado) => Some(achado),
            None => self.base.get(key).map(|v| (v.as_str(), 0)),
        }
    }

    /// A profundidade da camada que resolve `key` hoje (0 = base/ausente).
    fn src_depth(&self, key: &str) -> u32 {
        if !key.starts_with("media.") {
            match self.fonte(key) {
                (Fonte::Ausente, _) => {}
                (_, d) => return d,
            }
        }
        self.lookup(key).1
    }

    /// O valor de `key`: camadas locais (da mais interna para a mais externa)
    /// primeiro, base depois.
    ///
    /// **Único** caminho de leitura do contexto durante a avaliação — é o que
    /// permite ao rastreamento ser completo por construção, em vez de depender
    /// de eu ter lembrado de anotar cada call-site.
    pub fn get(&self, key: &str) -> Option<std::borrow::Cow<'_, str>> {
        let (value, src) = self.lookup(key);
        self.leu(key, value.as_deref(), src);
        value
    }

    /// O valor de `key` **com o tipo** dele: o que o `ctx` gravou, o campo no JSON
    /// de um item de `each`, ou o tipo com que uma prop entrou na camada.
    ///
    /// Continua sendo UMA leitura pelo caminho único de rastreamento.
    pub(crate) fn valor(&self, key: &str) -> Option<crate::expr::Valor> {
        // Uma lista com tipo sai do valor guardado, sem virar texto no caminho.
        if let (Fonte::Chave(ctx, chave), d) = self.fonte(key)
            && !key.starts_with("media.")
            && ctx.tag(chave) == Some(Tag::Json)
            && let Some(v) = ctx.container(chave)
        {
            self.leu_versao(key, ctx, chave, d);
            return Some(crate::expr::de_json((**v).clone()));
        }
        let (value, src) = self.lookup(key);
        self.leu(key, value.as_deref(), src);
        let texto = value?.into_owned();
        Some(self.tipado(key, texto))
    }

    /// O `Valor` do texto que o [`EvalCtx::lookup`] devolveu para `key`, seguindo
    /// a mesma ordem de busca dele.
    fn tipado(&self, key: &str, texto: String) -> crate::expr::Valor {
        use crate::expr::Valor;
        if let Some(campo) = key
            .strip_prefix("media.")
            .or_else(|| self.campo_do_container(key))
        {
            return match campo {
                "width" | "height" => Valor::Num(texto.parse::<f64>().unwrap_or_default()),
                "portrait" => Valor::Bool(texto == "true"),
                _ => Valor::Texto(texto),
            };
        }
        if let Some(v) = self.layer.and_then(|l| l.valor(key)) {
            return v;
        }
        if self.base.contains_key(key) {
            return valor_do_tipo(texto, self.base.tag(key));
        }
        if key.contains('.') {
            if let Some(v) = self.layer.and_then(|l| l.valor_path(key)) {
                return v;
            }
            if let Some((Some(v), _)) = self.no_valor(key) {
                return crate::expr::de_json(v.clone());
            }
            if let Some(v) = crate::ctx_path::folha_tipada(key, |k| {
                self.exata(k)
                    .map(|(v, d)| (std::borrow::Cow::Borrowed(v), d))
            }) {
                return crate::expr::de_json(v);
            }
        }
        if let Some(global) = key.strip_prefix("app.")
            && self.base.contains_key(global)
        {
            return valor_do_tipo(texto, self.base.tag(global));
        }
        Valor::Texto(texto)
    }

    /// A verdade de `key` (ausente = falso), registrando a leitura.
    pub(crate) fn verdade_de(&self, key: &str) -> bool {
        self.valor(key).is_some_and(|v| v.verdadeiro())
    }

    /// O que uma dependência guarda: o texto lido — marcado quando é um texto sem
    /// tipo que se escreve como um valor falso (`"false"` texto × `false` bool),
    /// para a troca de um pelo outro reavaliar a subárvore.
    fn assinatura<'v>(
        &self,
        key: &str,
        value: Option<&'v str>,
    ) -> Option<std::borrow::Cow<'v, str>> {
        let v = value?;
        if crate::ctx_types::texto_ambiguo(v)
            && matches!(
                self.tipado(key, v.to_string()),
                crate::expr::Valor::Texto(_)
            )
        {
            return Some(std::borrow::Cow::Owned(format!("{MARCA_TEXTO}{v}")));
        }
        Some(std::borrow::Cow::Borrowed(v))
    }

    /// O mesmo contexto com a **identidade** estendida por `passo`: o item de um
    /// `each` ou o uso de um componente. Ver [`EvalCtx::ident`].
    fn identificado(mut self, passo: u64) -> Self {
        self.ident = mix(self.ident, passo);
        self
    }

    /// O mesmo contexto com `layer` empilhada, sem mexer no caminho nem na
    /// identidade: é o escopo de um `computed`, que não cria instância nenhuma.
    fn sobre<'c>(&self, layer: &'c Layer<'c>) -> EvalCtx<'c>
    where
        'a: 'c,
    {
        EvalCtx {
            base: self.base,
            layer: Some(layer),
            reads: self.reads,
            path: self.path,
            ident: self.ident,
            depth: self.depth + 1,
        }
    }

    /// O mesmo contexto com `layer` empilhada por cima (a camada precisa viver
    /// no frame do chamador — é isso que torna a operação O(1), sem cópia), o
    /// caminho estendido por `step` (a identidade desta instância; ver
    /// [`EvalCtx::path`]) e a profundidade incrementada.
    /// Quantas camadas há sobre a base — a profundidade da expansão. Lida pela
    /// guarda de recursão de `eval_owned`.
    fn depth(&self) -> u32 {
        self.depth
    }

    fn with<'c>(&self, layer: &'c Layer<'c>, step: u64) -> EvalCtx<'c>
    where
        'a: 'c,
    {
        EvalCtx {
            base: self.base,
            layer: Some(layer),
            reads: self.reads,
            path: mix(self.path, step),
            ident: self.ident,
            depth: self.depth + 1,
        }
    }

    /// A camada corrente, para uma nova ser encadeada sob ela.
    fn layer(&self) -> Option<&'a Layer<'a>> {
        self.layer
    }

    /// Confere se as dependências guardadas numa entrada de cache ainda batem
    /// com o contexto de agora. É a pergunta "algo de que essa subárvore depende
    /// mudou?" — e nada além disso decide um acerto de cache.
    fn deps_hold(&self, deps: &[(String, Option<String>)]) -> bool {
        deps.iter().all(|(k, v)| self.vale(k, v.as_deref()))
    }

    /// A leitura de `key` guardada com a assinatura `guardada` daria o mesmo hoje?
    fn vale(&self, key: &str, guardada: Option<&str>) -> bool {
        // Lida pela versão da lista: basta comparar o número.
        if let Some(versao) = guardada.and_then(|g| g.strip_prefix(MARCA_VERSAO)) {
            return self.raiz(key).is_some_and(|(ctx, chave, _, _)| {
                ctx.versao_do_container(chave)
                    .is_some_and(|v| versao.parse() == Ok(v))
            });
        }
        let atual = self.lookup(key).0;
        // Era texto e hoje é uma lista inteira: mudou, ainda que se escreva igual.
        if guardada.is_some()
            && atual
                .as_deref()
                .is_some_and(crate::ctx_types::parece_container)
            && matches!(self.fonte(key).0, Fonte::Chave(..))
        {
            return false;
        }
        self.assinatura(key, atual.as_deref()).as_deref() == guardada
    }
}

impl EvalCtx<'_> {
    /// A chave de um vínculo de widget (`::value = @x`) vista de dentro de um
    /// `each`: `linha.campo` vira `<lista>.<i>.campo`, o caminho do campo no item
    /// da lista, que o widget lê por [`crate::ctx_path`] e o motor grava no JSON
    /// da lista ([`crate::ContextMap::insert_no_caminho`]). Fora de laço, a chave
    /// como veio.
    /// A chave real de um nome de estado de instância visto pela camada
    /// (`linhas` → `__estado.<inst>.linhas`); o nome como veio se não for estado.
    fn chave_do_estado<'s>(&'s self, nome: &'s str) -> &'s str {
        let mut camada = self.layer();
        if camada.is_some() {
            self.marca_do_lugar();
        }
        while let Some(l) = camada {
            if let Some((_, chave)) = l.estado.iter().find(|(n, _)| n == nome) {
                return chave;
            }
            camada = l.outer;
        }
        nome
    }

    pub(crate) fn chave_de_vinculo(&self, nome: String) -> String {
        let mut camada = self.layer();
        if camada.is_some() {
            self.marca_do_lugar();
        }
        while let Some(l) = camada {
            if let Some(item) = &l.item
                && let Some((lista, i)) = &item.origem
            {
                // A lista de um `state` chega pelo nome (`linhas`); a escrita vai
                // à chave real da instância (`__estado.<inst>.linhas`).
                if nome == item.var {
                    return format!("{}.{i}", self.chave_do_estado(lista));
                }
                if let Some(resto) = nome
                    .strip_prefix(item.var)
                    .and_then(|r| r.strip_prefix('.'))
                {
                    return format!("{}.{i}.{resto}", self.chave_do_estado(lista));
                }
            }
            camada = l.outer;
        }
        nome
    }

    /// Ver [`Reads::do_lugar`].
    fn marca_do_lugar(&self) {
        if let Some(r) = self.reads {
            r.do_lugar.set(r.do_lugar.get() + 1);
        }
    }

    /// Abre um quadro de leituras para a subárvore que vem a seguir (no-op se
    /// não há rastreamento).
    fn push_frame(&self) {
        if let Some(r) = self.reads {
            r.push(self.depth);
        }
    }

    /// Fecha o quadro sem guardar entrada de cache, para a subárvore que abriu
    /// um quadro e no fim **não** é cacheável (o uso de componente com conteúdo
    /// de `slot`).
    ///
    /// O quadro precisa fechar de todo jeito. Ele é a única coisa que restaura
    /// o topo da pilha, e o topo é onde toda leitura seguinte é anotada: um
    /// quadro deixado aberto rouba as leituras de quem vem depois — inclusive
    /// as do quadro da própria tela — e faz [`evaluate_template`] devolver como
    /// dependências da tela um punhado de props locais de um widget. Como essas
    /// props não existem no contexto do app, a comparação "nada mudou?" dá
    /// sempre **sim** e a tela nunca mais é reavaliada.
    ///
    /// O `pop` ainda propaga para fora as leituras resolvidas fora deste quadro,
    /// que é o que o ancestral não cacheável precisa saber; o que se descarta é
    /// só a lista de dependências que iria para uma entrada de cache que não
    /// será criada.
    fn pop_frame(&self) {
        if let Some(r) = self.reads {
            let _ = r.pop();
        }
    }
}

/// Tenta reaproveitar do cache a subárvore desta posição: acerta quando **toda**
/// dependência guardada ainda tem o mesmo valor. Num acerto, empurra os nós
/// (clonados) em `out` e propaga as dependências para o quadro corrente — quem
/// reusa não lê nada, mas continua *dependendo* das mesmas chaves, e o ancestral
/// precisa saber disso.
fn reuse(ctx: &EvalCtx, cache: &mut EvalCache, out: &mut Vec<UiNode>) -> bool {
    let hit = cache
        .entries
        .get(&ctx.path)
        .filter(|e| ctx.deps_hold(&e.deps))
        .map(|e| {
            (
                std::sync::Arc::clone(&e.deps),
                e.nodes.clone(),
                std::sync::Arc::clone(&e.montadas),
            )
        });

    let Some((deps, nodes, montadas)) = hit else {
        return false;
    };
    for m in montadas.iter() {
        registre_instancia(m.clone());
    }
    if let Some(r) = ctx.reads {
        r.merge(&deps, ctx.depth, ctx);
    }
    out.extend(nodes.iter().cloned());
    cache.live.insert(ctx.path);
    true
}

/// Fecha o quadro de leituras aberto por [`EvalCtx::push_frame`] e guarda a
/// subárvore recém-avaliada com as dependências que ela declarou.
fn store(ctx: &EvalCtx, cache: &mut EvalCache, nodes: &[UiNode]) {
    let Some(reads) = ctx.reads else { return };
    let montadas = reads.montadas();
    let deps = reads.pop();
    cache.entries.insert(
        ctx.path,
        CacheEntry {
            deps: std::sync::Arc::new(deps),
            nodes: nodes.to_vec().into(),
            montadas,
        },
    );
    cache.live.insert(ctx.path);
}

/// Mistura um passo no hash de caminho (FNV-1a de 64 bits — suficiente para
/// identidade de instância, não é criptografia).
fn mix(path: u64, step: u64) -> u64 {
    let mut h = path ^ 0xcbf2_9ce4_8422_2325;
    for byte in step.to_le_bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// Um valor JSON como o contexto o guarda: a string crua quando é `String`, o
/// JSON serializado para todo o resto. É o que faz uma lista aninhada
/// atravessar a fronteira e voltar a ser lista num `for-each` de dentro — ele
/// reparseia o valor da chave.
fn json_scalar(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Os `computed` declarados entre `nos`: os do cabeçalho (`raiz`) ou os de bloco.
fn computados(nos: &[UiNode], raiz: bool) -> Vec<&(String, String)> {
    nos.iter()
        .filter_map(|n| match &n.kind {
            NodeType::Computed { decls, raiz: r } if *r == raiz => Some(decls),
            _ => None,
        })
        .flatten()
        .collect()
}

/// A camada com os valores, já tipados, de um bloco `computed`, avaliados em ordem:
/// uma entrada enxerga as anteriores. As leituras das expressões são dependências
/// do quadro em volta; as do nome computado ficam locais.
fn camada_computada<'b>(decls: &[&(String, String)], context: &EvalCtx<'b>) -> Layer<'b> {
    let mut camada = Layer::new(context.layer());
    for (nome, expr) in decls.iter().copied() {
        let (valor, tag) = resolve_tipado(expr, &context.sobre(&camada));
        camada.set(nome.clone(), valor, tag);
    }
    camada
}

/// Os dois passos de um item de `each`: o da **identidade** e o do **cache**.
///
/// Com `key`, o item é a chave: reordenar, filtrar ou inserir no topo leva junto o
/// `state` e a entrada de cache. Sem ela, é a posição. Uma chave repetida na mesma
/// lista é distinguida pela ocorrência (`vistas`) e avisada uma vez. Com
/// `:nth-child` no `.gss`, posição e tamanho entram no cache, porque o estilo
/// depende deles.
fn passos_do_item(
    no: u64,
    indice: usize,
    total: usize,
    chave: Option<&str>,
    estrutural: bool,
    vistas: &mut HashMap<String, u32>,
) -> (u64, u64, Option<String>) {
    let (ident, unica) = match chave {
        Some(c) => {
            let n = vistas.entry(c.to_string()).or_insert(0);
            *n += 1;
            let unica = if *n == 1 {
                c.to_string()
            } else {
                if *n == 2 {
                    avisa_chave_repetida(c);
                }
                format!("{c}~{n}")
            };
            (mix(mix(no, 0x4B), hash_str(&unica)), Some(unica))
        }
        None => (mix(no, indice as u64), None),
    };
    let cache = if estrutural {
        mix(mix(ident, indice as u64), total as u64)
    } else {
        ident
    };
    (ident, cache, unica)
}

/// Avisa, uma vez por chave, que um `each` tem dois itens com a mesma `key`.
fn avisa_chave_repetida(chave: &str) {
    static AVISADAS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    if let Ok(mut ja) = AVISADAS.lock()
        && ja.len() < 32
        && !ja.iter().any(|c| c == chave)
    {
        ja.push(chave.to_string());
        eprintln!(
            "glacier-ui: `each` com `key` repetida (\"{chave}\"): os itens são distinguidos pela ordem em que aparecem"
        );
    }
}

/// Monta a camada de variáveis de **um item** de `for-each`: `{var.campo}` para
/// cada campo de um objeto, ou `{var}` para um escalar. Devolve também a
/// identidade do item (o valor de `reorder_key`), de que o drag-and-drop precisa.
///
/// Substitui o antigo `context.clone()` + `insert` por item — ver [`EvalCtx`].
fn item_layer<'b>(
    item: &'b serde_json::Value,
    var: &'b str,
    reorder_key: Option<&str>,
    context: &EvalCtx<'b>,
    origem: Option<(String, usize)>,
) -> (Layer<'b>, Option<String>) {
    let mut layer = Layer::new(context.layer());

    // Só o campo do `reorder_key` é materializado na hora — o drag precisa da
    // identidade do item antes de qualquer leitura, e é UM campo, numa lista
    // que nem entra no cache.
    let this_key = match (item, reorder_key) {
        (serde_json::Value::Object(obj), Some(rk)) => obj.get(rk).map(json_scalar),
        _ => None,
    };

    layer.item = Some(ItemVars {
        var,
        campos: match item {
            serde_json::Value::Object(obj) => obj
                .iter()
                .map(|(k, v)| (k.as_str(), v, OnceCell::new()))
                .collect(),
            // Escalar não tem campo: só o `{var}` resolve, como sempre resolveu.
            _ => Vec::new(),
        },
        inteiro: (item, OnceCell::new()),
        origem,
    });

    // Drag highlight: expõe se ESTE item é o que está sendo arrastado, para o
    // template poder estilizar a linha agarrada (ver `crate::DRAG_KEY_CONTEXT`).
    if let Some(key) = &this_key {
        let dragging = context.get(crate::DRAG_KEY_CONTEXT).as_deref() == Some(key.as_str());
        layer.set(
            format!("{var}.__dragging"),
            dragging.to_string(),
            Some(Tag::Bool),
        );
    }

    (layer, this_key)
}

/// Os filhos avaliados de um `tableview` com `tablecolumn`s: primeiro uma
/// cabeça por coluna visível (o `tablecolumn` avaliado **sem** o corpo — é
/// dali que o widget lê `key`, `label`, `align` e a trilha, com a `class` e a
/// `@media` já aplicadas), depois, linha a linha e na ordem do `sort`, uma
/// célula por coluna: o corpo da coluna avaliado com a linha em `@<var>.campo`,
/// embrulhado num `Column`. Uma coluna sem corpo ganha a célula vazia, e o
/// widget escreve nela o texto do campo. Sem linha nenhuma, por fim, os
/// filhos que não são coluna — o "carregando"/"nenhum item".
///
/// A ordenação acontece aqui, e não só no widget, porque as células já saem
/// avaliadas: o widget só as encaixa na grade, na ordem em que chegaram.
#[allow(clippy::too_many_arguments)]
fn expand_table(
    node: &UiNode,
    kind: &NodeType,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    slot: Option<&SlotContent>,
    cache: &mut EvalCache,
    out: &mut Vec<UiNode>,
) -> Result<()> {
    let NodeType::TableView {
        items_var,
        sort_var,
        header_only,
        row_var,
        ..
    } = kind
    else {
        return Ok(());
    };

    let mut colunas: Vec<&UiNode> = Vec::new();
    for bruta in node
        .children
        .iter()
        .filter(|c| matches!(c.kind, NodeType::TableColumn { .. }))
    {
        let mut cabeca = bruta.clone();
        cabeca.children = Vec::new().into();
        let cabeca = eval_owned(
            &cabeca, context, templates, styles, scope, owner, None, None, slot, cache,
        )?;
        if cabeca.hidden == Some(true) {
            continue;
        }
        colunas.push(bruta);
        out.push(cabeca);
    }
    if *header_only || colunas.is_empty() {
        return Ok(());
    }

    let itens = context.itens(items_var, cache);
    let linhas = itens.as_ref().map_or(&[][..], Itens::lista);
    let ordem = context.get(sort_var);
    let ordenadas = ordem.as_deref().filter(|o| !o.is_empty()).map(|o| {
        let mut copia = linhas.to_vec();
        crate::widget::ordena_tabela(&mut copia, Some(o));
        copia
    });
    let linhas = ordenadas.as_deref().unwrap_or(linhas);

    for (i, linha) in linhas.iter().enumerate() {
        let (layer, _) = item_layer(linha, row_var, None, context, None);
        let passo = mix(node.node_id, i as u64);
        let linha_ctx = context.with(&layer, passo).identificado(passo);
        for coluna in &colunas {
            let mut celula = Vec::new();
            expand_children(
                &coluna.children,
                &linha_ctx,
                templates,
                styles,
                scope,
                owner,
                &mut celula,
                slot,
                cache,
            )?;
            out.push(crate::parser::empty_node(NodeType::Column, celula));
        }
    }
    // O que não é coluna: o conteúdo de "sem linhas", no contexto da tela.
    // Só é avaliado quando vai aparecer.
    if linhas.is_empty() {
        let resto: Vec<UiNode> = node
            .children
            .iter()
            .filter(|c| !matches!(c.kind, NodeType::TableColumn { .. }))
            .cloned()
            .collect();
        expand_children(
            &resto, context, templates, styles, scope, owner, out, slot, cache,
        )?;
    }
    Ok(())
}

/// Process string template by replacing `{key}` placeholders with values from context
pub fn process_template(template: &str, context: &ContextMap) -> String {
    process_tpl(template, &EvalCtx::new(context))
}

/// O que o `:missing()` dos testes quer ignorar numa avaliação: chaves ausentes
/// que **não são esquecimento do autor**. Duas famílias, ambas opcionais por
/// construção:
///
/// - lidas com valor padrão (`{k|padrão}`);
/// - lidas **dentro do template de um builtin** (`card`, `spinbox`…), onde as
///   props de estilo (`title_class`, `field_class`) são lidas sem padrão e vêm
///   do uso quando o app quer injetá-las.
///
/// O que o autor escreveu na própria tela — `{total}`, `if="{status}"`,
/// `:value="nome"` — continua contando.
#[derive(Default)]
struct Rastreio {
    builtins: std::collections::HashSet<String>,
    ignoradas: std::collections::HashSet<String>,
    /// Quantos templates de builtin estão sendo avaliados agora (aninham).
    dentro: u32,
}

thread_local! {
    /// Ligado só durante [`rastrear_ausentes`]; fora dele é `None` e o custo é
    /// um acesso a `thread_local` no caminho raro "chave ausente".
    static RASTREIO: std::cell::RefCell<Option<Rastreio>> = const { std::cell::RefCell::new(None) };
}

/// Roda `f` anotando as chaves ausentes que `missing_keys` deve ignorar (ver
/// [`Rastreio`]). `builtins` são os nomes de componente que o motor registra
/// como seus. Só o runner de testes usa.
pub(crate) fn rastrear_ausentes<R>(
    builtins: std::collections::HashSet<String>,
    f: impl FnOnce() -> R,
) -> (R, std::collections::HashSet<String>) {
    RASTREIO.with(|r| {
        *r.borrow_mut() = Some(Rastreio {
            builtins,
            ..Default::default()
        })
    });
    let resultado = f();
    let ignoradas = RASTREIO
        .with(|r| r.borrow_mut().take())
        .map(|r| r.ignoradas)
        .unwrap_or_default();
    (resultado, ignoradas)
}

thread_local! {
    /// Ligado só pelo runner de testes (ver [`manter_identidade`]).
    static MANTER_IDENTIDADE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Uma instância de componente com ViewModel, como a avaliação a montou.
#[derive(Debug, Clone)]
pub(crate) struct InstanciaMontada {
    /// `Comp@@<inst>` — a mesma forma que o `namespace_action` escreve na ação e que
    /// o `route_to_owner` relê: é a chave com que o despacho acha esta instância, e
    /// ela já carrega a componente e o id — por isso não há campos separados aqui.
    pub dono: String,
    /// As props recebidas, `nome → (texto, tipo)`. São o que `vm.props.x` lê: o
    /// valor e o tipo que a view passou a ESTA instância.
    pub props: Vec<(String, String, Option<Tag>)>,
}

thread_local! {
    /// As instâncias de ViewModel da avaliação em curso. `None` = ninguém coletando,
    /// e aí o único custo é um `if` no ramo que já tinha um ViewModel para cuidar —
    /// tela sem ViewModel não paga nada. Ver [`coletando_instancias`].
    static MONTADAS: std::cell::RefCell<Option<Vec<InstanciaMontada>>> =
        const { std::cell::RefCell::new(None) };
}

/// Roda `f` coletando as instâncias de ViewModel montadas por ela. Um `take` no fim,
/// como [`rastrear_ausentes`]; aninhamento (uma avaliação dentro de outra) devolve o
/// coletor de fora intacto, senão a avaliação interna esvaziaria a externa.
pub(crate) fn coletando_instancias<R>(f: impl FnOnce() -> R) -> (R, Vec<InstanciaMontada>) {
    let antes = MONTADAS.with(|m| m.borrow_mut().replace(Vec::new()));
    let r = f();
    let coletadas = MONTADAS.with(|m| m.borrow_mut().take()).unwrap_or_default();
    MONTADAS.with(|m| *m.borrow_mut() = antes);
    (r, coletadas)
}

/// Uma instância com `state`: o id dela e os campos que declara.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
type EstadoMontado = (String, Vec<String>);

thread_local! {
    /// As instâncias com `state` da avaliação em curso. `None` = ninguém coletando.
    static ESTADOS: std::cell::RefCell<Option<Vec<EstadoMontado>>> =
        const { std::cell::RefCell::new(None) };
}

/// Roda `f` coletando as instâncias com `state`, na ordem em que aparecem (a de fora
/// antes das de dentro). É como a prévia acha a chave do estado de um componente.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn coletando_estados<R>(f: impl FnOnce() -> R) -> (R, Vec<EstadoMontado>) {
    ESTADOS.with(|e| *e.borrow_mut() = Some(Vec::new()));
    let r = f();
    (
        r,
        ESTADOS.with(|e| e.borrow_mut().take()).unwrap_or_default(),
    )
}

fn registre_instancia(i: InstanciaMontada) {
    MONTADAS.with(|m| {
        if let Some(v) = &mut *m.borrow_mut() {
            v.push(i);
        }
    });
}

/// Roda `f` com a avaliação **mantendo** `class` e `id` nos nós avaliados.
///
/// Por padrão a avaliação os zera: já foram resolvidos nos campos de estilo e
/// nada depois deles lê. O `tela:find({ class = … })` dos testes precisa deles
/// para achar um nó, então o runner liga isto à volta da avaliação. Fora do
/// runner o custo é a leitura de um `thread_local` por nó.
pub(crate) fn manter_identidade<R>(f: impl FnOnce() -> R) -> R {
    MANTER_IDENTIDADE.with(|m| m.set(true));
    let r = f();
    MANTER_IDENTIDADE.with(|m| m.set(false));
    r
}

/// Marca a entrada no template do componente `nome`, se for um builtin e o
/// rastreio estiver ligado. Devolve se contou, para [`sair_de_builtin`].
fn entrar_em_builtin(nome: &str) -> bool {
    RASTREIO.with(|r| match r.borrow_mut().as_mut() {
        Some(r) if r.builtins.contains(nome) => {
            r.dentro += 1;
            true
        }
        _ => false,
    })
}

fn sair_de_builtin(contou: bool) {
    if contou {
        RASTREIO.with(|r| {
            if let Some(r) = r.borrow_mut().as_mut() {
                r.dentro -= 1;
            }
        });
    }
}

/// Anota uma chave ausente que acabou de ser lida (`com_padrao` = a leitura
/// tinha `|padrão`), se o rastreio mandar ignorá-la.
fn anotar_ausente(chave: &str, com_padrao: bool) {
    RASTREIO.with(|r| {
        if let Some(r) = r.borrow_mut().as_mut()
            && (com_padrao || r.dentro > 0)
        {
            r.ignoradas.insert(chave.to_string());
        }
    });
}

/// O `process_template` de verdade, sobre o [`EvalCtx`] (o público acima é a
/// casca para quem só tem um `HashMap` em mãos).
fn process_tpl(template: &str, context: &EvalCtx) -> String {
    // Caminho mais quente do motor: sem `{`, o texto é literal.
    if !template.contains('{') {
        return template.to_string();
    }
    let mut result = String::new();
    if let Some(t) = crate::aot::acha(template) {
        (t.texto)(context, &mut result);
        return result;
    }
    for p in pedacos(template) {
        match p {
            Pedaco::Texto(t) => result.push_str(t),
            Pedaco::Buraco(k) => interpola_chave(k, context, &mut result),
        }
    }
    result
}

/// O que vai entre `{` e `}` num texto do template:
///
/// - `{chave}` / `{@chave}` — o valor da chave (caminho rápido, sem parser);
/// - `{chave|padrão}` — o padrão quando a chave está ausente (o texto depois do
///   primeiro `|`). É o que deixa um componente ter padrão por instância sem
///   semear — nem poluir — o contexto global;
/// - qualquer outra coisa é uma **expressão** (`src/expr.rs`): `{@n > 80 ? '⚠' :
///   ''}`, `{t('chave', n = @total)}`, `{num(x, 2)}`. As chamadas do i18n são
///   expressões também; a locale ativa é lida do contexto (`__locale`), então a
///   dependência fica registrada e a troca de idioma reavalia a subárvore.
///
/// Toda leitura passa por `context.get`, o que registra a dependência.
fn interpola_chave(key: &str, context: &EvalCtx, result: &mut String) {
    let k = key.trim();
    if crate::expr::eh_caminho(k) {
        poe_chave(k.strip_prefix('@').unwrap_or(k), context, result);
        return;
    }
    match crate::expr::parse_cached(k) {
        Ok(expr) => {
            if let crate::expr::Expr::Padrao(chave, padrao) = &*expr {
                poe_chave_ou(chave, padrao, context, result);
                return;
            }
            let mut ler = |k: &str| context.valor(k);
            let valor = crate::expr::avalia_tipado(&expr, &mut ler);
            result.push_str(&valor.texto());
        }
        Err(erro) => {
            // Não é nome nem expressão válida: o comportamento de sempre (uma
            // chave com esse nome, que quase nunca existe → vazio), com um aviso
            // único por texto — antes isso sumia calado.
            avisar_expressao_invalida(k, &erro);
            if let Some(val) = context.get(k) {
                result.push_str(&val);
            }
        }
    }
}

/// `{chave}`: o valor, ou nada. Com [`poe_chave_ou`], [`chave_lida`] e [`chave_lida_ou`], é o
/// que o código compilado ([`crate::aot`]) também chama.
pub(crate) fn poe_chave(chave: &str, context: &EvalCtx, result: &mut String) {
    match context.get(chave) {
        Some(val) => result.push_str(&val),
        None => anotar_ausente(chave, false),
    }
}

/// `{chave|padrão}`.
pub(crate) fn poe_chave_ou(chave: &str, padrao: &str, context: &EvalCtx, result: &mut String) {
    match context.get(chave) {
        Some(val) => result.push_str(&val),
        None => {
            anotar_ausente(chave, true);
            result.push_str(padrao);
        }
    }
}

/// O valor com tipo de `{chave}`.
pub(crate) fn chave_lida(chave: &str, context: &EvalCtx) -> Option<crate::expr::Valor> {
    let v = context.valor(chave);
    if v.is_none() {
        anotar_ausente(chave, false);
    }
    v
}

/// O valor com tipo de `{chave|padrão}`.
pub(crate) fn chave_lida_ou(chave: &str, padrao: &str, context: &EvalCtx) -> crate::expr::Valor {
    context.valor(chave).unwrap_or_else(|| {
        anotar_ausente(chave, true);
        valor_do_tipo(padrao.to_string(), crate::ctx_types::tag_do_literal(padrao))
    })
}

/// Ver [`crate::aot::prova`].
pub(crate) fn prova(texto: &str, base: &ContextMap) -> (String, bool, String, Deps) {
    let reads = Reads::default();
    reads.push(0);
    let ctx = EvalCtx::tracked(base, &reads);
    let r = (
        process_tpl(texto, &ctx),
        verdade_tpl(texto, &ctx),
        format!("{:?}", resolve_tipado(texto, &ctx)),
    );
    (r.0, r.1, r.2, reads.pop())
}

fn avisar_expressao_invalida(texto: &str, erro: &crate::expr::ErroExpr) {
    thread_local! {
        static AVISADOS: std::cell::RefCell<std::collections::HashSet<String>> =
            std::cell::RefCell::new(std::collections::HashSet::new());
    }
    AVISADOS.with(|a| {
        if a.borrow_mut().insert(texto.to_string()) {
            eprintln!("glacier-ui: expressão inválida em `{{{texto}}}`: {erro}");
        }
    });
}

/// O aviso de prop com valor do tipo errado vindo do contexto: um por
/// (componente, prop), para uma lista de cem linhas não inundar o terminal.
fn avisar_tipo_de_prop(componente: &str, prop: &str, tipo: &str, valor: &str) {
    static VISTOS: std::sync::Mutex<Option<std::collections::HashSet<String>>> =
        std::sync::Mutex::new(None);
    let mut g = VISTOS.lock().unwrap_or_else(|e| e.into_inner());
    if g.get_or_insert_with(Default::default)
        .insert(format!("{componente}\0{prop}"))
    {
        eprintln!(
            "glacier-ui: a prop '{prop}' de '{componente}' é do tipo {tipo} e recebeu '{valor}' do contexto"
        );
    }
}

static COR_CSS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// `true` se `scope` é o template de um componente embutido da lib (o nome com
/// que ele é registrado). Os builtins são escritos no sentido do CSS.
fn escopo_builtin(scope: Option<&str>) -> bool {
    static NOMES: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    let Some(scope) = scope else {
        return false;
    };
    NOMES
        .get_or_init(|| {
            crate::builtins::builtin_aliases()
                .iter()
                .chain(crate::builtins::builtin_components().iter())
                .map(|c| c.name().to_string())
                .collect()
        })
        .contains(scope)
}

/// A semântica de cor do CSS (Frente 8 do `TODO.md`, padrão desde a 0.171):
/// `background` é o fundo e `color` a cor do conteúdo em todo widget.
/// Desligada (`app(gss_color = legacy)`, depreciado) é o sentido antigo, em que
/// o `color` de um `button` pinta o fundo.
pub fn set_cor_css(sim: bool) {
    COR_CSS.store(sim, std::sync::atomic::Ordering::Relaxed);
}

/// O modo de cor CSS está ligado?
pub fn cor_css() -> bool {
    COR_CSS.load(std::sync::atomic::Ordering::Relaxed)
}

static BUSY_BUTTONS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Liga/desliga o botão ocupado automático — o `app(busy_buttons = true)`.
pub fn set_busy_buttons(sim: bool) {
    BUSY_BUTTONS.store(sim, std::sync::atomic::Ordering::Relaxed);
}

/// O `app(busy_buttons = true)` está ligado? (A guarda de reentrada do despacho
/// Luau consulta — Frente 4 do `TODO.md`.)
pub fn busy_buttons() -> bool {
    BUSY_BUTTONS.load(std::sync::atomic::Ordering::Relaxed)
}

/// `app(busy_release = toast)`: o primeiro `toast` de uma corrotina libera o
/// handler dela, em vez de esperar a corrotina terminar (o comportamento do
/// `busy.luau` do rustploy — Frente 4 do `TODO.md`).
static BUSY_RELEASE_TOAST: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn set_busy_release_toast(sim: bool) {
    BUSY_RELEASE_TOAST.store(sim, std::sync::atomic::Ordering::Relaxed);
}

/// O botão ocupado libera no toast?
pub fn busy_release_toast() -> bool {
    BUSY_RELEASE_TOAST.load(std::sync::atomic::Ordering::Relaxed)
}

/// O prefixo das chaves de ocupação que o runtime Luau grava enquanto a
/// corrotina de um handler está suspensa: `__busy.<handler>`.
pub const BUSY_PREFIX: &str = "__busy.";

/// O nome do handler de uma ação: o que vem antes de `(` (forma de chamada) ou
/// de `:` (forma antiga), sem o prefixo de dono (`Comp::`).
pub fn nome_do_handler(acao: &str) -> &str {
    let a = acao.rsplit_once("::").map_or(acao, |(_, h)| h);
    let fim = a.find(['(', ':']).unwrap_or(a.len());
    &a[..fim]
}

/// `Some(true)` se o nó deve ficar desabilitado por ocupação: `busy = @x`
/// explícito manda; sem ele, com `busy_buttons` ligado, o handler do `on_click`
/// do botão estar rodando. `None` = nada a dizer (fica o `disabled` normal).
///
/// Um `button(type = submit)` é ocupado pelo `on_submit` do `form` (Frente 4 do
/// `TODO.md`): o `form_submit_action` já vem hidratado no nó pela expansão do
/// form, e era exatamente o caso que o motor não cobria.
fn ocupado(node: &UiNode, context: &EvalCtx, owner: Option<&str>) -> Option<bool> {
    if let Some(b) = node.busy_attr() {
        let sim = verdade_tpl(b, context);
        if !sim {
            // `busy = false` é o opt-out do nó: o botão continua clicável enquanto
            // a ação roda, e a guarda de reentrada do despacho o deixa passar.
            if let Some(nome) = acao_do_botao(node, context) {
                anotar_acao_livre(&nome);
            }
        }
        return Some(sim);
    }
    if !BUSY_BUTTONS.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let nome = acao_do_botao(node, context)?;
    if nome.is_empty() {
        return None;
    }
    // O dono `Comp@@<inst>` é o que a ação do nó vai ganhar ao ser avaliada.
    let instancia = owner.and_then(|o| o.split_once("@@")).map(|(_, i)| i);
    let do_comando = instancia.is_some_and(|i| {
        context.verdade_de(&format!("{}{i}.busy.{nome}", crate::gv::PREFIXO_ESTADO))
    });
    Some(do_comando || context.verdade_de(&format!("{BUSY_PREFIX}{nome}")))
}

/// A ação que um clique neste nó dispara, em forma de nome de handler: o
/// `on_click` do botão comum, o `on_submit` do form para um `type = submit`.
fn acao_do_botao(node: &UiNode, context: &EvalCtx) -> Option<String> {
    let NodeType::Button {
        on_click,
        button_type,
        ..
    } = &node.kind
    else {
        return None;
    };
    let acao = match button_type {
        Some(crate::parser::ButtonType::Submit) => node.form_submit_action(),
        _ => on_click.as_deref(),
    }?;
    Some(nome_do_handler(&process_tpl(acao, context)).to_string())
}

/// Os handlers que algum nó liberou com `busy = false` — a guarda de reentrada do
/// despacho Luau consulta e nunca remove (um `busy = false` é dito de markup, uma
/// vez por avaliação, e vale enquanto o app viver).
static ACOES_LIVRES: std::sync::RwLock<Option<std::collections::HashSet<String>>> =
    std::sync::RwLock::new(None);

fn anotar_acao_livre(nome: &str) {
    if nome.is_empty() {
        return;
    }
    let mut g = ACOES_LIVRES.write().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(Default::default)
        .insert(nome.to_string());
}

/// A reentrada deste handler é permitida (`busy = false` em algum nó)?
pub fn acao_livre_para_reentrada(nome: &str) -> bool {
    ACOES_LIVRES
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|g| g.contains(nome))
}

// ─────────────────────── os tipos do contexto ───────────────────────
//
// O tipo mora na própria entrada do `ContextMap` (`ctx_types`): o avaliador o lê
// direto do mapa que está avaliando.

/// O prefixo de uma dependência que leu um texto ambíguo (ver
/// [`EvalCtx::assinatura`]).
const MARCA_TEXTO: char = '\u{1}';

/// O prefixo de uma dependência que é uma lista ou um objeto do contexto: o que vem depois
/// é a versão da entrada ([`ContextMap::versao_do_container`]), e não o texto dela.
const MARCA_VERSAO: char = '\u{2}';

/// O que uma dependência guarda de `ctx[chave]`: a versão, numa lista ou num objeto; o
/// texto, no resto. O texto que se escreve como um valor falso leva a [`MARCA_TEXTO`]
/// quando a chave não tem tipo.
fn assinatura_da_chave(ctx: &ContextMap, chave: &str) -> Option<String> {
    if let Some(v) = ctx.versao_do_container(chave) {
        return Some(format!("{MARCA_VERSAO}{v}"));
    }
    let texto = ctx.get(chave)?;
    if ctx.tag(chave).is_none() && crate::ctx_types::texto_ambiguo(texto) {
        return Some(format!("{MARCA_TEXTO}{texto}"));
    }
    Some(texto.clone())
}

/// A comparação "a dependência guardada ainda vale?" contra a base, para o motor
/// (que confere as dependências da tela sem um [`EvalCtx`] em mãos).
pub(crate) fn dependencia_vale(base: &ContextMap, key: &str, guardada: Option<&str>) -> bool {
    // `media.*` sai do viewport da última avaliação, que pode ser a de outra janela.
    !key.starts_with("media.") && EvalCtx::new(base).vale(key, guardada)
}

/// O texto guardado volta ao tipo com que foi gravado: `Bool` é booleano, `Number`
/// é número, `Json` é lista ou objeto. Sem tag, é texto.
fn valor_do_tipo(texto: String, tag: Option<Tag>) -> crate::expr::Valor {
    use crate::expr::Valor;
    match tag {
        Some(Tag::Bool) => Valor::Bool(texto.trim() == "true"),
        Some(Tag::Number) => {
            crate::ctx_types::texto_para_numero(&texto).map_or(Valor::Texto(texto), Valor::Num)
        }
        // O nulo guardado: ver `gv::NULO`.
        Some(Tag::Json) if texto.is_empty() => Valor::Nulo,
        Some(Tag::Json) => match serde_json::from_str::<serde_json::Value>(texto.trim()) {
            Ok(v) => crate::expr::de_json(v),
            Err(_) => Valor::Texto(texto),
        },
        None => Valor::Texto(texto),
    }
}

/// A verdade de um **atributo de condição** já em XML (`if`, `hidden`, `disabled`,
/// `busy`, `class:x`):
///
/// - um buraco só (`{@x}`, `{x|false}`, `{@a && !@b}`) é avaliado **com o tipo**;
/// - um literal escrito no markup segue [`crate::ctx_types::literal_verdadeiro`];
/// - texto misturado com buracos é texto: falso só quando sai vazio.
fn verdade_tpl(template: &str, context: &EvalCtx) -> bool {
    let t = template.trim();
    if !t.contains('{') {
        return crate::ctx_types::literal_verdadeiro(t);
    }
    if let Some(verdade) = crate::aot::acha(t).and_then(|t| t.verdade) {
        return verdade(context);
    }
    match buraco_unico(t) {
        Some(k) => valor_do_buraco(k, context).is_some_and(|v| v.verdadeiro()),
        None => !process_tpl(template, context).is_empty(),
    }
}

/// A verdade de um atributo de condição para quem está fora do avaliador (o
/// `checked` de um item da `tray`).
pub(crate) fn verdade_do_template(template: &str, context: &ContextMap) -> bool {
    verdade_tpl(template, &EvalCtx::new(context))
}

/// O valor com tipo do conteúdo de um buraco; `None` quando é uma chave ausente.
fn valor_do_buraco(k: &str, context: &EvalCtx) -> Option<crate::expr::Valor> {
    if crate::expr::eh_caminho(k) {
        return chave_lida(k.strip_prefix('@').unwrap_or(k), context);
    }
    match crate::expr::parse_cached(k) {
        Ok(expr) => {
            if let crate::expr::Expr::Padrao(chave, padrao) = &*expr {
                return Some(chave_lida_ou(chave, padrao, context));
            }
            let mut ler = |k: &str| context.valor(k);
            Some(crate::expr::avalia_tipado(&expr, &mut ler))
        }
        Err(erro) => {
            avisar_expressao_invalida(k, &erro);
            context.valor(k)
        }
    }
}

/// O valor que um template entrega a uma camada (prop, `default`, estado): o texto
/// de sempre, **mais o tipo** — o do literal escrito no markup, ou o do que o buraco
/// único leu. Texto misturado é texto.
fn resolve_tipado(template: &str, context: &EvalCtx) -> (String, Option<Tag>) {
    let texto = process_tpl(template, context);
    if !template.contains('{') {
        let tag = crate::ctx_types::tag_do_literal(&texto);
        return (texto, tag);
    }
    use crate::expr::Valor;
    let t = template.trim();
    let valor = match crate::aot::acha(t) {
        Some(c) => c.valor.and_then(|valor| valor(context)),
        None => buraco_unico(t).and_then(|k| valor_do_buraco(k, context)),
    };
    let tag = valor
        .and_then(|v| match v {
            Valor::Bool(_) => Some(Tag::Bool),
            Valor::Num(_) => Some(Tag::Number),
            Valor::Lista(_) | Valor::Objeto(_) => Some(Tag::Json),
            Valor::Nulo if texto.is_empty() => Some(Tag::Json),
            Valor::Texto(_) | Valor::Nulo => None,
        })
        .filter(|tag| texto.is_empty() || texto_serve(*tag, &texto));
    (texto, tag)
}

/// O texto é a forma canônica de um valor desse tipo?
fn texto_serve(tag: Tag, texto: &str) -> bool {
    match tag {
        Tag::Bool => matches!(texto, "true" | "false"),
        Tag::Number => crate::ctx_types::texto_para_numero(texto).is_some(),
        Tag::Json => texto.trim_start().starts_with(['[', '{']),
    }
}

/// O `prop(type = …)` manda no tipo: `string` é texto mesmo que se escreva
/// `false`; `bool` aceita `"1"`/`"0"` do markup e os guarda como `true`/`false`.
fn pelo_contrato(
    tipo: Option<crate::parser::TipoProp>,
    (texto, tag): (String, Option<Tag>),
) -> (String, Option<Tag>) {
    use crate::parser::TipoProp as T;
    if texto.is_empty() && tag == Some(Tag::Json) {
        return (texto, tag); // o nulo não tem tipo a conferir
    }
    match tipo {
        None => (texto, tag),
        Some(T::Bool) => match texto.trim() {
            "true" | "1" => ("true".to_string(), Some(Tag::Bool)),
            "false" | "0" => ("false".to_string(), Some(Tag::Bool)),
            _ => (texto, None),
        },
        Some(T::Numero) => {
            let tag = texto_serve(Tag::Number, &texto).then_some(Tag::Number);
            (texto, tag)
        }
        Some(T::Lista | T::Objeto) => {
            let tag = texto_serve(Tag::Json, &texto).then_some(Tag::Json);
            (texto, tag)
        }
        Some(_) => (texto, None),
    }
}

/// Um valor já gravado no contexto, com o tipo dele.
fn resolve_gravado(chave: &str, texto: String, context: &EvalCtx) -> (String, Option<Tag>) {
    let tag = if context.base.contains_key(chave) {
        context.base.tag(chave)
    } else {
        None
    };
    (texto, tag)
}

/// O tipo com que um valor JSON (um campo de `spread`) entra na camada.
fn tag_do_json(v: &serde_json::Value) -> Option<Tag> {
    match v {
        serde_json::Value::Bool(_) => Some(Tag::Bool),
        serde_json::Value::Number(_) => Some(Tag::Number),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) | serde_json::Value::Null => {
            Some(Tag::Json)
        }
        serde_json::Value::String(_) => None,
    }
}

/// Evaluate an `if` condition against the context.
/// With `equals`/`not_equals` it compares strings; otherwise it is a truthy check.
#[allow(clippy::too_many_arguments)]
fn eval_condition(
    cond: &str,
    equals: Option<&str>,
    not_equals: Option<&str>,
    one_of: Option<&str>,
    contains: Option<&str>,
    matches: Option<&str>,
    empty: bool,
    not_empty: bool,
    context: &EvalCtx,
) -> bool {
    if equals.is_none()
        && not_equals.is_none()
        && one_of.is_none()
        && contains.is_none()
        && matches.is_none()
        && !empty
        && !not_empty
    {
        return verdade_tpl(cond, context);
    }
    let value = process_tpl(cond, context);
    if let Some(eq) = equals {
        return value == process_tpl(eq, context);
    }
    if let Some(ne) = not_equals {
        return value != process_tpl(ne, context);
    }
    if let Some(list) = one_of {
        // Uma única interpolação sobre a lista inteira (não token a token) —
        // cobre tanto o caso comum (literal: `one_of="a b c"`) quanto uma
        // lista dinâmica vinda de uma var (`one_of="{allowed}"`), sem
        // inventar gramática de expressão nova.
        return process_tpl(list, context)
            .split_whitespace()
            .any(|tok| tok == value);
    }
    if let Some(item) = contains {
        // O **simétrico** do `one_of` acima: lá a lista está no markup e o
        // valor da chave é um item; aqui a lista está na chave
        // (`abertas="rede,proxy"`) e o item está no markup. Mesmo ponto do
        // eval, comparação invertida — e é isso que dá ao motor o conjunto
        // nomeado (`Accordion`, seleção múltipla, filtros por tag) sem estado
        // por instância.
        //
        // Os três separadores valem ao mesmo tempo porque quem monta o
        // conjunto é código de app: um `concat` com vírgula e um `table.concat`
        // com espaço são igualmente naturais, e escolher um só seria uma
        // pegadinha sem contrapartida.
        let alvo = process_tpl(item, context);
        let alvo = alvo.trim();
        return value
            .split([',', ';', ' ', '\t', '\n'])
            .map(str::trim)
            .any(|tok| !tok.is_empty() && tok == alvo);
    }
    if let Some(agulha) = matches {
        return casa_busca(&value, &process_tpl(agulha, context));
    }
    if empty {
        return json_array_is_empty(&value);
    }
    // Sobrou o `not_empty`.
    !json_array_is_empty(&value)
}

/// O teste do `matches=`: cada palavra da `agulha` aparece em `palheiro`, sem
/// diferenciar maiúsculas. Agulha vazia (ou só espaço) casa sempre — a lista
/// inteira aparece antes de alguém digitar. Por palavra, e não pela frase
/// inteira, para que "nova jan" ache "Nova janela" e "janela nova".
pub(crate) fn casa_busca(palheiro: &str, agulha: &str) -> bool {
    let palheiro = palheiro.to_lowercase();
    agulha
        .split_whitespace()
        .all(|palavra| palheiro.contains(&palavra.to_lowercase()))
}

/// `cond` já é o JSON cru de uma lista no contexto (`ctx.proj_secrets =
/// "[...]"`) — usado por `empty`/`not_empty`. Não é um array JSON válido
/// (chave ainda não populada, JSON malformado) conta como vazio: é a
/// leitura honesta de "sem lista nenhuma ainda", o mesmo estado que um
/// `*_count` inexistente/"0" cobria.
fn json_array_is_empty(value: &str) -> bool {
    match serde_json::from_str::<serde_json::Value>(value) {
        Ok(serde_json::Value::Array(items)) => items.is_empty(),
        _ => true,
    }
}

/// The platform glacier-ui is compiled for — `"desktop"` for every target
/// that exists today (the engine only ever runs via native iced), `"web"`
/// once/if a browser (`wasm32`) target is added. Backs
/// `platform="desktop"`/`"web"` on any element (see the gate in
/// [`expand_children`]) — lets desktop-only chrome (borderless titlebar,
/// resize handles) and web-only chrome (PWA/service-worker bits) live in
/// the SAME template instead of forcing a whole second file just for that.
///
/// A compile-time `cfg`, not a runtime setting: nothing today builds
/// glacier-ui for `wasm32`, so this is `"desktop"` unconditionally in
/// practice — the `cfg` exists so the day a web target shows up, templates
/// written against `platform=` today start discriminating for free, no
/// migration.
pub fn current_platform() -> &'static str {
    #[cfg(target_arch = "wasm32")]
    {
        "web"
    }
    #[cfg(all(target_os = "android", not(target_arch = "wasm32")))]
    {
        "android"
    }
    #[cfg(all(not(target_os = "android"), not(target_arch = "wasm32")))]
    {
        "desktop"
    }
}

/// O viewport e os breakpoints que o **template** vê em `@media.*`.
#[derive(Debug, Clone, PartialEq)]
pub struct MediaAtual {
    pub width: f32,
    pub height: f32,
    pub breakpoints: Vec<crate::stylesheet::Breakpoint>,
}

thread_local! {
    static MEDIA: std::cell::RefCell<Option<MediaAtual>> = const { std::cell::RefCell::new(None) };
}

/// Instala o `@media` atual para a avaliação chamada depois. O motor chama isto
/// em `evaluate_template`/`evaluate_node`; os testes também podem injetar.
pub fn set_media_atual(width: f32, height: f32, breakpoints: Vec<crate::stylesheet::Breakpoint>) {
    MEDIA.with(|m| {
        *m.borrow_mut() = Some(MediaAtual {
            width,
            height,
            breakpoints,
        });
    });
}

thread_local! {
    /// A instância do container mais próximo acima do nó em avaliação. `None` fora de um.
    static CONTAINER: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// O tamanho da janela da avaliação em curso.
fn janela_atual() -> Option<(f32, f32)> {
    MEDIA.with(|m| m.borrow().as_ref().map(|m| (m.width, m.height)))
}

fn container_atual() -> Option<u64> {
    CONTAINER.with(|c| c.get())
}

pub fn media_atual() -> Option<MediaAtual> {
    MEDIA.with(|m| m.borrow().clone())
}

pub(crate) fn media_width() -> Option<f32> {
    media_atual().map(|m| m.width)
}

pub(crate) fn media_is(nome: &str) -> bool {
    janela_atual().is_some_and(|(l, _)| faixa_casa(nome, l))
}

/// `largura` está na faixa `nome` do `@breakpoints` em vigor?
pub(crate) fn faixa_casa(nome: &str, largura: f32) -> bool {
    MEDIA.with(|m| {
        m.borrow()
            .as_ref()
            .is_some_and(|m| crate::stylesheet::breakpoint_casa(&m.breakpoints, nome, largura))
    })
}

/// Resultado da coleta estática de `@media` e de `@container` de um template.
#[derive(Debug, Default, PartialEq)]
pub struct MediaTemplate {
    /// O que ele pergunta da janela.
    pub media: Limiares,
    /// O que ele pergunta do container.
    pub container: Limiares,
}

/// O que um template pergunta de um tamanho.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Limiares {
    /// Limiares que viram media queries sintéticas (invalidação barata).
    pub condicoes: Vec<crate::stylesheet::MediaCondition>,
    /// Leitura de tamanho que não tem limiar extraível: reavalia a cada resize.
    pub crua: bool,
}

/// Coleta as media queries sintéticas de um template já lido. Percorre o Debug
/// porque as expressões moram em campos de `NodeType` muito diferentes; a busca
/// é só de texto, mas o AST é a fonte, e cada template só é lido na carga.
pub fn media_do_template(node: &UiNode) -> MediaTemplate {
    let fonte = format!("{node:?}");
    MediaTemplate {
        media: limiares(&fonte, "@media."),
        container: limiares(&fonte, "@container."),
    }
}

/// Os limiares das leituras `<prefixo>width < 600`, `<prefixo>between(a, b)`… de `fonte`.
fn limiares(fonte: &str, prefixo: &str) -> Limiares {
    use crate::stylesheet::MediaCondition;
    let mut out = Limiares::default();
    // Quase todo template (e todo componente embutido) não tem nenhuma.
    for (i, _) in fonte.match_indices(prefixo) {
        let resto = &fonte[i + prefixo.len()..];
        let argumentos = |nome: &str| {
            let dentro = resto.strip_prefix(nome)?.strip_prefix('(')?;
            Some(&dentro[..dentro.find(')')?])
        };
        if let Some(args) = argumentos("between") {
            if let Some((a, b)) = args.split_once(',')
                && let (Ok(a), Ok(b)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>())
            {
                out.condicoes.push(MediaCondition {
                    min_width: Some(a),
                    max_width: Some(b),
                    max_exclusive: true,
                    ..Default::default()
                });
            }
        } else if let Some(args) = argumentos("is") {
            // No Debug, as aspas do nome saem escapadas.
            let nome = args.trim().trim_matches(['"', '\'', '\\']);
            if !nome.is_empty() {
                out.condicoes.push(MediaCondition {
                    breakpoint: Some(nome.to_string()),
                    ..Default::default()
                });
            }
        } else if resto.starts_with("portrait") {
            out.condicoes.push(MediaCondition {
                portrait: true,
                ..Default::default()
            });
        } else if let Some(depois) = resto.strip_prefix("width") {
            limiar_lado(depois, true, &mut out);
        } else if let Some(depois) = resto.strip_prefix("height") {
            limiar_lado(depois, false, &mut out);
        }
    }
    out
}

/// O limiar de `@media.width (<|<=|>|>=) n`. Sem operador, a leitura é crua.
fn limiar_lado(depois: &str, width: bool, out: &mut Limiares) {
    use crate::stylesheet::MediaCondition;
    let depois = depois.trim_start();
    let limiar = ["<=", ">=", "<", ">"].iter().find_map(|op| {
        let resto = depois.strip_prefix(op)?.trim_start();
        let fim = resto
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(resto.len());
        Some((*op, resto[..fim].parse::<f32>().ok()?))
    });
    let Some((op, n)) = limiar else {
        out.crua = true;
        return;
    };
    // Só importa **quando** a resposta muda: `< 600` muda onde `>= 600` muda, e `> 600`,
    // onde `<= 600`.
    let (minimo, maximo) = match op {
        "<" | ">=" => (Some(n), None),
        _ => (None, Some(n)),
    };
    out.condicoes.push(match width {
        true => MediaCondition {
            min_width: minimo,
            max_width: maximo,
            ..Default::default()
        },
        false => MediaCondition {
            min_height: minimo,
            max_height: maximo,
            ..Default::default()
        },
    });
}

/// The stylesheets in effect during evaluation, split by scope.
///
/// `global` sheets apply everywhere: loaded via `GlacierUI::load_stylesheet`,
/// via a `link(rel = stylesheet)`, or an inline `style(global = true)` block —
/// all three land in the same set. `by_component` holds the sheets that are
/// local to a component — its `style` and `link(…, scoped = true)` —, keyed by
/// component name; they apply only inside that component's subtree, layered
/// *on top of* the global ones so a scoped class can override a global one
/// locally.
pub struct StyleContext<'a> {
    pub global: &'a [StyleSheet],
    pub by_component: &'a HashMap<String, Vec<StyleSheet>>,
    /// Tamanho atual do viewport `(largura, altura)` em px lógicos, para avaliar
    /// blocos `@media`. `None` = sem info (nenhuma media query ativa).
    pub viewport: Option<(f32, f32)>,
    /// `true` se qualquer sheet ativo (global ou de escopo) declara seletor de
    /// **tag** — atalho para pular a resolução de estilo em nós sem `class`/`id`
    /// quando não há nenhuma regra de tag para casar (ver `eval_owned`).
    pub has_tag_rules: bool,
    /// `true` se algum sheet ativo declara seletor composto ou combinado
    /// (`row.p-2 > text`). Só então a avaliação mantém [`Self::ancestors`] —
    /// sem nenhum, ninguém pergunta quem é o pai de quem.
    pub has_complex_rules: bool,
    /// `true` se algum sheet usa `:first-child`/`:last-child`/`:nth-child()`: só então a
    /// avaliação calcula a posição de cada nó entre os irmãos.
    pub has_structural: bool,
    /// Os compostos de um `:hover` em ancestral (Frente 5): o nó que casa um
    /// deles tem o ponteiro rastreado (`__hover.<inst>`), e o `Element` dele
    /// leva o estado para os seletores dos descendentes.
    pub hover_ancestral: Vec<crate::stylesheet::Compound>,
    /// A posição `(de 1 a n, n)` do **próximo** nó a avaliar entre os irmãos, posta por
    /// `expand_children` e retirada pelo `eval_owned` (como [`Self::pending_root`]).
    pub posicao: std::cell::Cell<Option<(usize, usize)>>,
    /// O `foreach` já fixou [`Self::posicao`] para o item que vai avaliar: o laço de
    /// `expand_children` que o recebe (com um filho só) não a sobrescreve.
    pub posicao_fixa: std::cell::Cell<bool>,
    /// Os elementos de cima do nó em avaliação, da raiz até o pai. Empilhado em
    /// volta da avaliação dos filhos de cada nó; é o que um seletor `a > b` ou
    /// `a b` consulta. Ver [`Lineage`].
    pub ancestors: std::cell::RefCell<Ancestrais>,
    /// A identidade do USO de um componente (`Card`, a classe e o id escritos
    /// nele), à espera da raiz avaliada do template — que é o mesmo elemento
    /// na tela. Posto logo antes de avaliar o template e consumido pelo
    /// primeiro `eval_owned` que vier (ver o topo dele).
    pub pending_root: std::cell::RefCell<Option<Element>>,
    /// Dentro de um item de lista reordenável, cujo corpo leva a ordem da lista escrita nos
    /// próprios nós ([`hydrate_drag_item`]): nada ali é estático.
    pub arrasto: std::cell::Cell<bool>,
    /// As condições de `@container` em uso. Ver [`crate::container`].
    pub container: std::sync::Arc<crate::container::Regras>,
}

/// A cadeia de ancestrais do nó em avaliação, com o hash dela acumulado a cada nível:
/// quem pergunta por ele (todo nó, para a chave do estilo) não percorre a cadeia.
#[derive(Default)]
pub struct Ancestrais {
    elementos: Vec<Element>,
    hashes: Vec<u64>,
}

impl Ancestrais {
    fn push(&mut self, el: Element) {
        self.hashes.push(hash_do_elemento(self.assinatura(), &el));
        self.elementos.push(el);
    }

    fn pop(&mut self) {
        self.hashes.pop();
        self.elementos.pop();
    }

    /// Tira e devolve os elementos a partir do nível `n`.
    fn corta(&mut self, n: usize) -> Self {
        Self {
            elementos: self.elementos.split_off(n),
            hashes: self.hashes.split_off(n),
        }
    }

    /// Zero na raiz.
    fn assinatura(&self) -> u64 {
        self.hashes.last().copied().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.elementos.is_empty()
    }
}

/// Mistura em `h` tudo de um elemento que um seletor pode perguntar.
fn hash_do_elemento(mut h: u64, el: &Element) -> u64 {
    for (marca, partes) in [(1, &el.tags), (2, &el.classes), (3, &el.ids)] {
        for parte in partes {
            h = mix(mix(h, marca), hash_str(parte));
        }
    }
    if let Some((i, n)) = el.posicao {
        h = mix(mix(h, i as u64), n as u64);
    }
    mix(h, 0x2f00 | (el.hover as u64) << 1 | el.active as u64)
}

/// O estilo que as folhas dão a um nó: a regra base e os pseudo-estados que existem.
#[derive(Clone, Default, PartialEq, Debug)]
struct EstiloResolvido {
    base: StyleRule,
    estados: Option<std::sync::Arc<crate::parser::Pseudo>>,
}

impl EstiloResolvido {
    fn novo(base: StyleRule, estados: StateStyles) -> Self {
        let caixa = |r: StyleRule| (r != StyleRule::default()).then(|| Box::new(r));
        let p = crate::parser::Pseudo {
            hover_style: caixa(estados.hover),
            focus_style: caixa(estados.focus),
            active_style: caixa(estados.active),
            disabled_style: caixa(estados.disabled),
            invalid_style: caixa(estados.invalid),
        };
        Self {
            base,
            estados: (p != Default::default()).then(|| std::sync::Arc::new(p)),
        }
    }

    /// Sobrepõe `outro` campo a campo ([`StyleRule::merge_from`]).
    fn sobrepoe(&mut self, outro: &Self) {
        self.base.merge_from(&outro.base);
        let Some(de) = &outro.estados else { return };
        let Some(em) = &mut self.estados else {
            self.estados = Some(std::sync::Arc::clone(de));
            return;
        };
        let em = std::sync::Arc::make_mut(em);
        for (em, de) in [
            (&mut em.hover_style, &de.hover_style),
            (&mut em.focus_style, &de.focus_style),
            (&mut em.active_style, &de.active_style),
            (&mut em.disabled_style, &de.disabled_style),
            (&mut em.invalid_style, &de.invalid_style),
        ] {
            if let Some(de) = de {
                em.get_or_insert_with(Default::default).merge_from(de);
            }
        }
    }

    /// Fase 7 — a semântica de cor do CSS nos quatro widgets que pintam o próprio fundo:
    /// o fundo da classe vira o `color` do widget, e a cor da classe, o rótulo.
    fn para_cor_css(&mut self) {
        let fundo = self.base.background.take();
        let rotulo = self.base.text_color.take().or(self.base.color.take());
        self.base.color = fundo;
        self.base.text_color = rotulo;
        let Some(p) = &mut self.estados else { return };
        let p = std::sync::Arc::make_mut(p);
        for r in [
            &mut p.hover_style,
            &mut p.focus_style,
            &mut p.active_style,
            &mut p.disabled_style,
            &mut p.invalid_style,
        ]
        .into_iter()
        .flatten()
        {
            if let Some(c) = r.color.take() {
                r.text_color.get_or_insert(c);
            }
        }
    }
}

/// O que decide o estilo de folha de um nó, além das próprias folhas (que são da época
/// do cache): dois nós com o mesmo pedido têm o mesmo [`EstiloResolvido`].
#[derive(Clone, Copy)]
struct PedidoDeEstilo<'p> {
    escopo: Option<&'p str>,
    tag: Option<&'p str>,
    classes: &'p str,
    id: Option<&'p str>,
    /// O nó como elemento, quando há regra composta. Os ancestrais vêm do contexto.
    sujeito: Option<&'p Element>,
    /// Ver [`EstiloResolvido::para_cor_css`].
    cor_css: bool,
}

/// Uma entrada do cache de estilo. Os textos são conferidos por igualdade, e não só pelo
/// hash; a cadeia de ancestrais vale pelo hash, como em [`StyleContext::salt`].
struct EstiloGuardado {
    /// O tamanho de container com que foi resolvido. `None` se não depende dele.
    container: Option<(f32, f32)>,
    escopo: Option<String>,
    tag: Option<String>,
    classes: String,
    id: Option<String>,
    linhagem: u64,
    cor_css: bool,
    estilo: std::sync::Arc<EstiloResolvido>,
}

/// Quantos estilos distintos o cache guarda antes de recomeçar. Uma classe interpolada com
/// um valor sempre novo (`class = "c-{@id}"`) o encheria sem fim.
const MAX_ESTILOS: usize = 4096;

/// Quantas subárvores estáticas o cache guarda antes de recomeçar (o dono das ações, que
/// entra na chave, traz o id de instância de um componente).
const MAX_ESTATICAS: usize = 8192;

/// O estilo de folha de `p`, do cache quando um nó igual já o pediu nesta época.
fn estilo_de(
    p: PedidoDeEstilo,
    context: &EvalCtx,
    styles: &StyleContext,
    cache: &mut EvalCache,
) -> std::sync::Arc<EstiloResolvido> {
    use std::hash::{Hash, Hasher};
    // Só um nó que casa alguma regra de `@container` lê o tamanho dele: os outros não
    // reavaliam quando ele muda.
    let container = (!styles.container.vazias() && depende(p, styles))
        .then(|| context.tamanho_do_container())
        .flatten();
    let linhagem = match p.sujeito {
        Some(el) => mix(
            hash_do_elemento(styles.ancestors.borrow().assinatura(), el),
            1,
        ),
        None => 0,
    };
    let mut h = FxHasher::default();
    (p.escopo, p.tag, p.classes, p.id, linhagem, p.cor_css).hash(&mut h);
    container
        .map(|(l, a)| (l.to_bits(), a.to_bits()))
        .hash(&mut h);
    let chave = h.finish();
    if let Some(g) = cache.estilos.get(&chave)
        && g.classes == p.classes
        && g.tag.as_deref() == p.tag
        && g.escopo.as_deref() == p.escopo
        && g.id.as_deref() == p.id
        && g.linhagem == linhagem
        && g.cor_css == p.cor_css
        && g.container == container
    {
        return std::sync::Arc::clone(&g.estilo);
    }
    let estilo = std::sync::Arc::new(resolve_estilo(p, styles, container));
    if cache.estilos.len() >= MAX_ESTILOS {
        cache.estilos.clear();
    }
    cache.estilos.insert(
        chave,
        EstiloGuardado {
            container,
            escopo: p.escopo.map(str::to_string),
            tag: p.tag.map(str::to_string),
            classes: p.classes.to_string(),
            id: p.id.map(str::to_string),
            linhagem,
            cor_css: p.cor_css,
            estilo: std::sync::Arc::clone(&estilo),
        },
    );
    estilo
}

/// O estilo de `p` direto das folhas, sem cache.
fn resolve_estilo(
    p: PedidoDeEstilo,
    styles: &StyleContext,
    container: Option<(f32, f32)>,
) -> EstiloResolvido {
    let medidas = Medidas {
        janela: styles.viewport,
        container,
    };
    let folhas = styles.active(p.escopo);
    let ancestrais = styles.ancestors.borrow();
    let linhagem = p.sujeito.map(|subject| Lineage {
        subject,
        ancestors: &ancestrais.elementos,
    });
    let mut e = EstiloResolvido::novo(
        resolve_classes_in(p.tag, p.classes, p.id, linhagem, &folhas, medidas),
        resolve_state_classes_in(p.tag, p.classes, p.id, linhagem, &folhas, medidas),
    );
    if p.cor_css {
        e.para_cor_css();
    }
    e
}

/// O estilo de `p` depende do tamanho do container?
fn depende(p: PedidoDeEstilo, styles: &StyleContext) -> bool {
    let ancestrais = styles.ancestors.borrow();
    let linhagem = p.sujeito.map(|subject| Lineage {
        subject,
        ancestors: &ancestrais.elementos,
    });
    crate::stylesheet::depende_do_container(
        p.tag,
        p.classes,
        p.id,
        linhagem,
        &styles.active(p.escopo),
    )
}

impl<'a> StyleContext<'a> {
    /// Hash da cadeia de ancestrais, para as chaves de cache. Uma subárvore
    /// cujo estilo depende de `row.x > text` depende da classe do pai — que foi
    /// lida FORA dela e por isso não está entre as dependências que o cache
    /// confere. Misturar a cadeia no caminho faz uma classe de ancestral
    /// diferente ocupar outra entrada. Zero quando não há regra composta.
    fn salt(&self, path: u64) -> u64 {
        match self.lineage_sig() {
            0 => path,
            sig => mix(path, sig),
        }
    }

    fn lineage_sig(&self) -> u64 {
        let ancestrais = match self.has_complex_rules {
            true => self.ancestors.borrow().assinatura(),
            false => 0,
        };
        // O conteúdo de um `slot` pode ser avaliado sob dois containers (ver
        // [`Uso::refaz`]), e cada um tem a sua árvore.
        match container_atual() {
            Some(id) if !self.container.vazias() => mix(ancestrais, id),
            _ => ancestrais,
        }
    }

    /// As medidas que as regras condicionais de um nó consultam agora.
    fn medidas(&self, context: &EvalCtx) -> Medidas {
        Medidas {
            janela: self.viewport,
            container: (!self.container.vazias())
                .then(|| context.tamanho_do_container())
                .flatten(),
        }
    }

    /// The ordered sheets that apply for the given component scope: global
    /// first (lowest priority), then that component's own scoped sheets.
    fn active(&self, scope: Option<&str>) -> Vec<&StyleSheet> {
        let mut sheets: Vec<&StyleSheet> = self.global.iter().collect();
        if let Some(name) = scope
            && let Some(scoped) = self.by_component.get(name)
        {
            sheets.extend(scoped.iter());
        }
        sheets
    }
}

/// Expands a sibling list of children into evaluated nodes, applying the
/// structural rules: `if`/`else` are resolved against the context (binding
/// `else` to the immediately preceding `if`), `ForEach` is unrolled over
/// its JSON array (re-expanding its own body so nested `if`/`else`/`ForEach`
/// work at any depth), and `import`/`link` are dropped. Everything else is
/// evaluated normally and pushed to `out`.
#[allow(clippy::too_many_arguments)]
fn expand_children(
    children: &[UiNode],
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    out: &mut Vec<UiNode>,
    // Repassado a cada filho para que um `slot` a qualquer profundidade do
    // template (dentro de um `if`, de um `Row`, …) ainda o enxergue.
    slot: Option<&SlotContent>,
    cache: &mut EvalCache,
) -> Result<()> {
    let decls = computados(children, false);
    let camada;
    let escopo;
    let context = if decls.is_empty() {
        context
    } else {
        camada = camada_computada(&decls, context);
        escopo = context.sobre(&camada);
        &escopo
    };
    // Tracks the result of the immediately preceding `if`, so an `else`
    // can bind to it. Reset by any other (non-else) node.
    let mut last_if: Option<bool> = None;
    for (idx_filho, child) in children.iter().enumerate() {
        // A posição deste filho entre os irmãos escritos, para `:nth-child` & cia. (um
        // `foreach` já a fixou para o item; ver `StyleContext::posicao_fixa`).
        if styles.has_structural && !styles.posicao_fixa.replace(false) {
            styles.posicao.set(Some((idx_filho + 1, children.len())));
        }
        if matches!(
            child.kind,
            NodeType::Import { .. }
                | NodeType::Link { .. }
                | NodeType::Style { .. }
                | NodeType::Screen(_)
                | NodeType::ComponentRoot
                | NodeType::Define { .. }
                | NodeType::DialogDef(_)
                | NodeType::Resources
                | NodeType::Props(_)
                | NodeType::ViewModel { .. }
                | NodeType::Computed { .. }
                | NodeType::Prop
                | NodeType::App(_)
                | NodeType::Tray(_)
        ) {
            continue;
        }

        // 0. Platform gate — independent of if/else-if/else (doesn't touch
        // `last_if`, doesn't need a `cond`): `platform="desktop"`/`"web"` on
        // ANY element, alone or combined with another directive on the same
        // node. A mismatch makes the node vanish entirely, same treatment
        // as the `import`/`link`/`style` skip just above — so it's
        // checked here, before for-each/else/else-if/if even see the node.
        if let Some(platform) = child.if_platform()
            && platform != current_platform()
        {
            continue;
        }

        // 1. Process for-each attribute directive (outer precedence)
        if let Some(items) = child.for_each() {
            let var = child.for_each_var().unwrap_or("item");
            let items_evaluated = process_tpl(items, context);
            // Drag-and-drop: resolved once per for-each, reused by every item.
            let reorder_key = child.reorder_key().map(|s| process_tpl(s, context));
            let on_reorder = child
                .on_reorder()
                .map(|s| namespace_action(process_tpl(s, context), owner));
            if let Some(itens) = context.itens(&items_evaluated, cache) {
                let arr = itens.lista();
                // Full identity snapshot, needed by the handle's `DragStart`.
                let full_order: Vec<String> = match &reorder_key {
                    Some(rk) => arr
                        .iter()
                        .filter_map(|item| item.get(rk).map(json_scalar))
                        .collect(),
                    None => Vec::new(),
                };
                // Uma lista reordenável NÃO entra no cache: o corpo de cada
                // item carrega `drag_order` — a ordem inteira da lista —
                // INJETADO por `hydrate_drag_item`, não lido do contexto.
                // Como o rastreamento só enxerga leituras, uma entrada de
                // cache não teria como perceber que a ordem mudou, e serviria
                // um item com a ordem velha. São listas pequenas (env vars);
                // reavaliá-las sempre não custa nada.
                let cacheable = on_reorder.is_none();
                let mut vistas = HashMap::new();
                // O corpo do laço, sem as diretivas: um só para todos os itens, a menos que
                // o arrasto precise escrever nele.
                let mut corpo = child.clone();
                corpo.set_for_each(None);
                corpo.set_for_each_var(None);
                corpo.set_on_reorder(None);
                corpo.set_reorder_key(None);

                for (index, item) in arr.iter().enumerate() {
                    // Variáveis do item numa CAMADA sobre o contexto, sem
                    // clonar a base (ver `EvalCtx`).
                    let (layer, this_key) = item_layer(
                        item,
                        var,
                        reorder_key.as_deref(),
                        context,
                        Some((items_evaluated.clone(), index)),
                    );
                    let (ident, passo, chave_unica) = passos_do_item(
                        child.node_id,
                        index,
                        arr.len(),
                        this_key.as_deref(),
                        styles.has_structural,
                        &mut vistas,
                    );
                    let item_ctx = context.with(&layer, styles.salt(passo)).identificado(ident);

                    if cacheable && reuse(&item_ctx, cache, out) {
                        continue;
                    }

                    let mut do_item = None;
                    if let (Some(on_reorder), Some(key), Some(rk)) =
                        (&on_reorder, &this_key, &reorder_key)
                    {
                        hydrate_drag_item(
                            std::slice::from_mut(do_item.insert(corpo.clone())),
                            &items_evaluated,
                            key,
                            &full_order,
                            on_reorder,
                            rk,
                        );
                    }

                    // Expand the single child in the new context (which will evaluate its if condition if present)
                    let mut item_out = Vec::new();
                    if cacheable {
                        item_ctx.push_frame();
                    }
                    // A posição do item NA LISTA, para `:nth-child` & cia.
                    if styles.has_structural {
                        styles.posicao.set(Some((index + 1, arr.len())));
                        styles.posicao_fixa.set(true);
                    }
                    let arrasto = styles.arrasto.get();
                    styles.arrasto.set(arrasto || do_item.is_some());
                    let feito = expand_children(
                        std::slice::from_ref(do_item.as_ref().unwrap_or(&corpo)),
                        &item_ctx,
                        templates,
                        styles,
                        scope,
                        owner,
                        &mut item_out,
                        slot,
                        cache,
                    );
                    styles.arrasto.set(arrasto);
                    feito?;
                    marca_chave_de_item(&mut item_out, chave_unica.as_deref());
                    if cacheable {
                        store(&item_ctx, cache, &item_out);
                    }
                    out.extend(item_out);
                }
            }
            last_if = None;
            continue;
        }

        // 2. Process else attribute directive
        if child.is_else {
            if last_if == Some(false) {
                out.push(eval_filho(
                    child, context, templates, styles, scope, owner, slot, cache,
                )?);
            }
            last_if = None;
            continue;
        }

        // 2.5. Process else-if attribute directive — chains off the SAME
        // `last_if` an `if`/`else-if` before it left behind. Only
        // evaluates its own condition when the chain is still open
        // (`last_if == Some(false)`); once something upstream matched
        // (`Some(true)`), every further `else-if`/`else` in the chain is
        // skipped without even reading its condition — same short-circuit an
        // `if/else if/else` chain has in any imperative language. A stray
        // `else-if` with no `if` before it (`last_if == None`) is likewise a
        // no-op, matching the defensive behaviour of a stray `else` above.
        if let Some(cond) = child.else_if_cond() {
            if last_if == Some(false) {
                let truthy = eval_condition(
                    cond,
                    child.if_equals(),
                    child.if_not_equals(),
                    child.if_one_of(),
                    child.if_contains(),
                    child.if_matches(),
                    child.if_empty,
                    child.if_not_empty,
                    context,
                );
                if truthy {
                    out.push(eval_filho(
                        child, context, templates, styles, scope, owner, slot, cache,
                    )?);
                }
                last_if = Some(truthy);
            }
            continue;
        }

        // 3. Process if attribute directive
        if let Some(cond) = child.if_cond() {
            let truthy = eval_condition(
                cond,
                child.if_equals(),
                child.if_not_equals(),
                child.if_one_of(),
                child.if_contains(),
                child.if_matches(),
                child.if_empty,
                child.if_not_empty,
                context,
            );
            if truthy {
                out.push(eval_filho(
                    child, context, templates, styles, scope, owner, slot, cache,
                )?);
            }
            last_if = Some(truthy);
            continue;
        }

        // 4. Fallback to legacy tag-based conditionals/loops
        match &child.kind {
            // `import`/`link`/`style` declarations are skipped above.
            NodeType::Import { .. }
            | NodeType::Link { .. }
            | NodeType::Style { .. }
            | NodeType::Screen(_)
            | NodeType::ComponentRoot
            | NodeType::Define { .. }
            | NodeType::DialogDef(_)
            | NodeType::Resources
            | NodeType::Props(_)
            | NodeType::ViewModel { .. }
            | NodeType::Computed { .. }
            | NodeType::Prop
            | NodeType::App(_)
            | NodeType::Tray(_) => {}
            NodeType::ForEach {
                items,
                var,
                fallback,
            } => {
                let items_evaluated = process_tpl(items, context);
                let fallback = resolve_fallback(fallback.as_deref(), context, templates)?;
                // Drag-and-drop: `onReorder`/`reorderKey` on the `ForEach` tag
                // itself (a plain node attribute, same as `onPress`/`cursor`).
                let reorder_key = child.reorder_key().map(|s| process_tpl(s, context));
                let on_reorder = child
                    .on_reorder()
                    .map(|s| namespace_action(process_tpl(s, context), owner));
                // Lista vazia e chave sem array são o mesmo caso para o
                // `fallback` — a mesma leitura do `if(empty)`.
                let itens = context.itens(&items_evaluated, cache);
                let arr = itens.as_ref().map_or(&[][..], Itens::lista);
                if !arr.is_empty() {
                    let full_order: Vec<String> = match &reorder_key {
                        Some(rk) => arr
                            .iter()
                            .filter_map(|item| item.get(rk).map(json_scalar))
                            .collect(),
                        None => Vec::new(),
                    };
                    // Ver o porquê no `for-each` de atributo, acima.
                    let cacheable = on_reorder.is_none();
                    let mut vistas = HashMap::new();

                    for (index, item) in arr.iter().enumerate() {
                        // Variáveis do item numa CAMADA sobre o contexto, sem
                        // clonar a base (ver `EvalCtx`).
                        let (layer, this_key) = item_layer(
                            item,
                            var,
                            reorder_key.as_deref(),
                            context,
                            Some((items_evaluated.clone(), index)),
                        );
                        let (ident, passo, chave_unica) = passos_do_item(
                            child.node_id,
                            index,
                            arr.len(),
                            this_key.as_deref(),
                            styles.has_structural,
                            &mut vistas,
                        );
                        let item_ctx = context.with(&layer, styles.salt(passo)).identificado(ident);

                        if cacheable && reuse(&item_ctx, cache, out) {
                            continue;
                        }

                        // O corpo é o do bloco, sem cópia; só o arrasto escreve nele.
                        let mut do_item = None;
                        if let (Some(on_reorder), Some(key), Some(rk)) =
                            (&on_reorder, &this_key, &reorder_key)
                        {
                            hydrate_drag_item(
                                do_item.insert(child.children.to_vec()),
                                &items_evaluated,
                                key,
                                &full_order,
                                on_reorder,
                                rk,
                            );
                        }
                        let body: &[UiNode] = do_item.as_deref().unwrap_or(&child.children);
                        // Re-run the structural expansion on the body so that
                        // nested `if`/`else`/`ForEach` are honoured per item.
                        let mut item_out = Vec::new();
                        if cacheable {
                            item_ctx.push_frame();
                        }
                        // A posição do item NA LISTA (`:nth-child` & cia.). Com um nó por
                        // item — o caso comum — ela vai para esse nó; com mais de um, cada
                        // um é irmão dos outros do corpo, e vale a posição entre eles.
                        if styles.has_structural && body.len() == 1 {
                            styles.posicao.set(Some((index + 1, arr.len())));
                            styles.posicao_fixa.set(true);
                        }
                        let arrasto = styles.arrasto.get();
                        styles.arrasto.set(arrasto || do_item.is_some());
                        let feito = expand_children(
                            body,
                            &item_ctx,
                            templates,
                            styles,
                            scope,
                            owner,
                            &mut item_out,
                            slot,
                            cache,
                        );
                        styles.arrasto.set(arrasto);
                        feito?;
                        marca_chave_de_item(&mut item_out, chave_unica.as_deref());
                        if cacheable {
                            store(&item_ctx, cache, &item_out);
                        }
                        out.extend(item_out);
                    }
                } else if let Some(nome) = fallback {
                    expand_fallback(
                        child, &nome, context, templates, styles, scope, owner, out, cache,
                    )?;
                }
                last_if = None;
            }
            NodeType::If {
                cond,
                equals,
                not_equals,
                one_of,
                contains,
                matches,
                empty,
                not_empty,
            } => {
                let truthy = eval_condition(
                    cond,
                    equals.as_deref(),
                    not_equals.as_deref(),
                    one_of.as_deref(),
                    contains.as_deref(),
                    matches.as_deref(),
                    *empty,
                    *not_empty,
                    context,
                );
                if truthy {
                    expand_children(
                        &child.children,
                        context,
                        templates,
                        styles,
                        scope,
                        owner,
                        out,
                        slot,
                        cache,
                    )?;
                }
                last_if = Some(truthy);
            }
            NodeType::ElseIf {
                cond,
                equals,
                not_equals,
                one_of,
                contains,
                matches,
                empty,
                not_empty,
            } => {
                // Same short-circuit as the attribute form (`else-if="…"`
                // above): only rolls its own condition when the chain is
                // still open; once something upstream matched, `last_if`
                // stays `Some(true)` and every further branch is skipped.
                if last_if == Some(false) {
                    let truthy = eval_condition(
                        cond,
                        equals.as_deref(),
                        not_equals.as_deref(),
                        one_of.as_deref(),
                        contains.as_deref(),
                        matches.as_deref(),
                        *empty,
                        *not_empty,
                        context,
                    );
                    if truthy {
                        expand_children(
                            &child.children,
                            context,
                            templates,
                            styles,
                            scope,
                            owner,
                            out,
                            slot,
                            cache,
                        )?;
                    }
                    last_if = Some(truthy);
                }
            }
            NodeType::Else => {
                if last_if == Some(false) {
                    expand_children(
                        &child.children,
                        context,
                        templates,
                        styles,
                        scope,
                        owner,
                        out,
                        slot,
                        cache,
                    )?;
                }
                last_if = None;
            }
            _ => {
                let n = eval_filho(child, context, templates, styles, scope, owner, slot, cache)?;
                // A `Fragment` (a multi-root component template, or an explicit
                // `Fragment { … }`) is transparent: splice its already-evaluated
                // children into this list instead of pushing a wrapper node, so
                // e.g. a component that is an `if`/`else` pair renders as two
                // siblings of the surrounding layout.
                if matches!(n.kind, NodeType::Fragment) {
                    out.extend(n.children.into_vec());
                } else {
                    out.push(n);
                }
                last_if = None;
            }
        }
    }
    Ok(())
}

/// FNV-1a de uma string. Mistura um nome de componente resolvido na avaliação
/// ao `node_id` do nó que o escreveu (ver [`expand_fallback`] e o `render` em
/// [`eval_owned`]): o cache de componente é chaveado pelo caminho, e dois
/// componentes diferentes pelo mesmo nó não podem dividir uma entrada.
fn hash_str(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// O nome do componente de `fallback` de um `foreach`, já interpolado.
/// `None` quando o atributo não veio ou resolveu para vazio — um `fallback`
/// opcional recebido por prop (`fallback="{vazio}"` com `vazio=""`).
///
/// A checagem de registro roda **sempre**, e não só quando a lista esvazia: um
/// `fallback="LsitaVazia"` numa lista que nasce cheia só erraria no dia em que
/// ela esvaziasse, que é o pior momento para descobrir um typo.
fn resolve_fallback(
    bruto: Option<&str>,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
) -> Result<Option<String>> {
    let Some(bruto) = bruto else {
        return Ok(None);
    };
    let nome = process_tpl(bruto, context);
    let nome = nome.trim();
    if nome.is_empty() {
        return Ok(None);
    }
    if crate::render_inputs::modelo(templates, nome).is_none() {
        return Err(crate::error::GlacierError::UnknownComponent(
            nome.to_string(),
        ));
    }
    Ok(Some(nome.to_string()))
}

/// Desenha o componente `nome` no lugar de uma lista vazia, como se `Nome`
/// (sem props) estivesse escrito ali: no contexto e com o dono de quem escreveu
/// o `foreach`, então ele enxerga as chaves e as props de fora.
#[allow(clippy::too_many_arguments)]
fn expand_fallback(
    lista: &UiNode,
    nome: &str,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    out: &mut Vec<UiNode>,
    cache: &mut EvalCache,
) -> Result<()> {
    let mut uso = crate::parser::empty_node(
        NodeType::Component {
            name: nome.to_string(),
            props: Default::default(),
        },
        Vec::new(),
    );
    // Estável entre reavaliações (deriva do nó da lista, não do contador de
    // ids), que é o que o cache de componente precisa para reaproveitar.
    uso.node_id = mix(lista.node_id, hash_str(nome));
    let n = eval_owned(
        &uso, context, templates, styles, scope, owner, None, None, None, cache,
    )?;
    if matches!(n.kind, NodeType::Fragment) {
        out.extend(n.children.into_vec());
    } else {
        out.push(n);
    }
    Ok(())
}

/// Recursively evaluate a UiNode tree, resolving templates and placeholders.
///
/// `styles` are the loaded `.gss` documents; any `class="..."` on a node is
/// resolved against them and merged underneath the node's inline attributes.
/// `scope` is the name of the component being evaluated, used to pick up its
/// `link`-scoped stylesheets.
pub fn evaluate_node(
    node: &UiNode,
    context: &ContextMap,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
) -> Result<UiNode> {
    // A fronteira: o motor tem um `HashMap`; a avaliação por dentro trabalha
    // sobre o [`EvalCtx`] em camadas, para não clonar a base por item de lista.
    // Sem cache nem rastreamento — é a avaliação avulsa, para quem só quer a
    // árvore uma vez. O motor usa [`evaluate_template`].
    let folhas = styles
        .global
        .iter()
        .chain(styles.by_component.values().flatten())
        .collect::<Vec<_>>();
    if let Some((w, h)) = styles.viewport {
        set_media_atual(w, h, crate::stylesheet::breakpoints_ativas(&folhas));
    } else {
        MEDIA.with(|m| *m.borrow_mut() = None);
    }
    CONTAINER.with(|c| c.set(None));
    let ctx = EvalCtx::new(context);
    let mut cache = EvalCache::default();
    eval_owned(
        node, &ctx, templates, styles, scope, None, None, None, None, &mut cache,
    )
}

/// Avalia um template **rastreando** as chaves de contexto que ele lê e
/// reaproveitando de `cache` as subárvores cujas dependências não mudaram.
///
/// Devolve a árvore e o conjunto de dependências dela — que é o que permite ao
/// motor responder, na próxima mudança de contexto, a pergunta que interessa:
/// *"isto que mudou é lido por esta tela?"*. Se não for, não há o que
/// reconstruir. Ver [`crate::GlacierUI::reevaluate_all`].
pub fn evaluate_template(
    node: &UiNode,
    context: &ContextMap,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    cache: &mut EvalCache,
) -> Result<(UiNode, Deps)> {
    let folhas = styles
        .global
        .iter()
        .chain(styles.by_component.values().flatten())
        .collect::<Vec<_>>();
    if let Some((w, h)) = styles.viewport {
        set_media_atual(w, h, crate::stylesheet::breakpoints_ativas(&folhas));
    } else {
        MEDIA.with(|m| *m.borrow_mut() = None);
    }
    let insets = crate::safearea::current();
    if cache.insets != Some(insets) {
        cache.insets = Some(insets);
        cache.entries.clear();
        cache.estilos.clear();
        cache.estaticas.clear();
    }
    let reads = Reads::default();
    reads.push(0);
    CONTAINER.with(|c| c.set(None));
    let ctx = EvalCtx::tracked(context, &reads);
    let tree = eval_owned(
        node, &ctx, templates, styles, scope, None, None, None, None, cache,
    )?;
    let deps = reads.pop();
    // A pilha de quadros tem de terminar vazia: cada `push_frame` fecha no
    // `store` (ou no `pop_frame` de quem não guarda). Um quadro que sobra vira
    // o topo da pilha e passa a receber as leituras de TODO o resto da
    // avaliação — e o `pop` acima devolve as dependências dele, não as da tela.
    // Foi exatamente esse o bug do `accordion` na 0.90 (ver `pop_frame`), e
    // ele é silencioso: a tela simplesmente para de reavaliar. A asserção custa
    // um `len()` por avaliação e só existe em debug, onde os testes rodam.
    debug_assert!(
        reads.frames.borrow().is_empty(),
        "quadro de leituras vazado: um push_frame sem store/pop_frame"
    );
    // Entradas de subárvores que sumiram (uma linha removida da lista) viram
    // lixo; varrer aqui mantém o cache do tamanho da tela, não do histórico.
    cache.sweep();
    Ok((tree, deps))
}

/// Prefixes an action with its owning component, so `dispatch` can route it.
/// Actions inside a `Component(name = X)` subtree become `X::action`.
/// Empty actions and navigation are left untouched.
/// Prefixos de ações built-in tratadas pelo próprio motor (`dispatch`) antes de
/// qualquer roteamento a componente — ver `GlacierUI::dispatch`. São globais, não
/// pertencem a componente algum, então **não** podem ser namespaceadas: senão o
/// `strip_prefix("clipboard:")`/`"open:"`/`"window:"` erra dentro de um
/// componente importado (ex.: `ServiceDetail::clipboard:foo`).
///
/// `dialog:` entra aqui pelo mesmo motivo — um `button(on_click = "dialog:x")`
/// dentro de um `component` com `script` virava `Comp::dialog:x`, e aí o
/// `strip_prefix("dialog:")` do dispatch não casava e o modal não abria. É o
/// caso de um componente que **encapsula o próprio `dialog`**.
const BUILTIN_ACTION_PREFIXES: [&str; 7] = [
    "clipboard:",
    "open:",
    "window:",
    "style:",
    "audio:",
    "video:",
    DIALOG_ACTION_PREFIX,
];

/// Marca uma ação como **do aplicativo**, não do componente que a escreveu:
/// `app:` é removido no lugar do prefixo de dono, então a ação sai "nua" da
/// avaliação e o `dispatch` a entrega à tela atual.
///
/// Existe para o caso do **widget composto que delega**: um builtin como o
/// `TimePicker` recebe `on_pick="abrir_modal"` por prop e repassa ao
/// `Button` interno. Sem escape, o `namespace_action` prefixaria com o dono
/// (`TimePicker::abrir_modal`), o `dispatch` acharia o `TimePicker` no mapa de
/// componentes e chamaria o `update` **dele** — que não conhece ação nenhuma do
/// app. O handler do app nunca rodava, sem erro nenhum: o botão simplesmente
/// não fazia nada. Com `on_click="app:{on_pick}"` a ação volta a ser
/// `abrir_modal` e chega em quem a definiu.
///
/// Escopo: "do app" quer dizer **a tela atual** (é onde o `dispatch` cai quando
/// não há dono), não o componente intermediário que porventura tenha usado o
/// widget. Um componente que delega para outro componente ainda depende de um
/// `ctx.dispatch` no motor, que não existe.
pub const APP_ACTION_PREFIX: &str = "app:";

/// `dialog:` — o prefixo que abre um `dialog(name = "…")` declarado no markup
/// (Onda 8), e que `dialog:close`/`dialog:fechar` usam para fechar o que
/// estiver aberto.
///
/// Mora aqui, ao lado do [`APP_ACTION_PREFIX`], porque é da mesma família: um
/// prefixo que o motor consome e que **nunca** chega ao `update` de um
/// componente. A diferença é onde cada um é consumido — o `app:` some na
/// avaliação (ele é sobre *de quem* é a ação), o `dialog:` some no dispatch
/// (ele é sobre *o que o motor faz* com ela).
pub const DIALOG_ACTION_PREFIX: &str = "dialog:";

/// Interpola os trechos de um `prose` escrito no markup: `{nome}` no texto, no `href` e
/// na cor, e o namespace do dono na ação de um link (como num `button`).
fn interpola_spans(
    spans: &[crate::parser::TextSpan],
    context: &EvalCtx<'_>,
    owner: Option<&str>,
) -> Vec<crate::parser::TextSpan> {
    spans
        .iter()
        .map(|sp| crate::parser::TextSpan {
            content: process_tpl(&sp.content, context),
            color: sp.color.as_ref().map(|c| process_tpl(c, context)),
            link: sp.link.as_ref().map(|l| crate::parser::SpanLink {
                href: l.href.as_ref().map(|h| process_tpl(h, context)),
                navigate: l.navigate.as_ref().map(|n| process_tpl(n, context)),
                on_click: l
                    .on_click
                    .as_ref()
                    .map(|o| namespace_action(process_tpl(o, context), owner)),
            }),
            ..sp.clone()
        })
        .collect()
}

fn interpola_bloco(
    b: &crate::prose::Bloco,
    context: &EvalCtx<'_>,
    owner: Option<&str>,
) -> crate::prose::Bloco {
    use crate::prose::Bloco;
    let sp = |s: &[crate::parser::TextSpan]| interpola_spans(s, context, owner);
    match b {
        Bloco::Paragrafo(s) => Bloco::Paragrafo(sp(s)),
        Bloco::Titulo { nivel, spans } => Bloco::Titulo {
            nivel: *nivel,
            spans: sp(spans),
        },
        Bloco::Citacao {
            paragrafos,
            autoria,
        } => Bloco::Citacao {
            paragrafos: paragrafos.iter().map(|p| sp(p)).collect(),
            autoria: sp(autoria),
        },
        Bloco::Lista { ordenada, itens } => Bloco::Lista {
            ordenada: *ordenada,
            itens: itens.iter().map(|i| sp(i)).collect(),
        },
        Bloco::Figura { src, alt, legenda } => Bloco::Figura {
            src: process_tpl(src, context),
            alt: process_tpl(alt, context),
            legenda: sp(legenda),
        },
        outro => outro.clone(),
    }
}

/// Prefixo das chaves de buffer dos textos estáticos selecionáveis.
pub(crate) const PREFIXO_SELECIONAVEL: &str = "__sel_";

/// A chave do buffer de um texto selecionável: o hash do próprio texto.
fn chave_selecionavel(texto: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    texto.hash(&mut h);
    format!("{PREFIXO_SELECIONAVEL}{:016x}", h.finish())
}

/// A ação já começa pelo dono: `Nome::…` ou `Nome@@instância::…`, com `Nome` sem
/// espaço, parêntese, aspas nem `:`. Um argumento com `::` (`abrir("a::b")`) não
/// conta, porque o trecho antes dele tem o `(`.
fn tem_dono(action: &str) -> bool {
    action.split_once("::").is_some_and(|(dono, _)| {
        !dono.is_empty()
            && dono
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '@' | '.' | '/'))
    })
}

fn namespace_action(action: String, owner: Option<&str>) -> String {
    // `app::nome` chama uma função do SCRIPT DO APP (ver `route_to_owner`) e já é um
    // roteamento completo: passa intacto, sem dono e sem o escape logo abaixo —
    // que, por começar com `app:`, o comeria e deixaria `:nome`, uma ação que
    // ninguém trata (o botão simplesmente não fazia nada).
    if action.starts_with("app::") {
        return action;
    }
    // O escape vem antes de tudo: quem escreveu `app:` está dizendo que a ação
    // não é dele, então nem o dono nem os prefixos built-in se aplicam.
    if let Some(bare) = action.strip_prefix(APP_ACTION_PREFIX) {
        return bare.trim().to_string();
    }
    // Já tem dono (`Servico::deploy`, `Cartao@@3f2a::bater`): veio de quem a
    // escreveu, como prop de ação de um componente, e o widget que a repassa não
    // vira dono dela.
    if tem_dono(&action) {
        return action;
    }
    match owner {
        Some(name)
            if !action.is_empty()
                && !BUILTIN_ACTION_PREFIXES
                    .iter()
                    .any(|p| action.starts_with(p)) =>
        {
            format!("{}::{}", name, action)
        }
        _ => action,
    }
}

/// Teto de aninhamento da expansão (componentes + itens de `for-each`, que
/// compartilham o mesmo contador de profundidade). Ver a guarda em `eval_owned`.
///
/// O número é baixo de propósito. `eval_owned` é uma função grande, com muitos
/// locais gordos (duas `StyleRule`, dezenas de `Option<String>`, vários `Vec`),
/// e cada nível de componente empilha um quadro dele **mais** um de
/// `expand_children`. Com 128, a recursão infinita ainda estourava a pilha de
/// 2 MiB de uma thread de teste antes de a guarda disparar — o teto tem de
/// caber na pilha, não só existir.
///
/// 16 continua folgado para markup honesto: profundidade aqui é
/// **aninhamento**, não contagem — um `for-each` de 500 itens abre um nível, não
/// 500. Uma tela densa de verdade chega a uma dúzia.
///
/// Este teto é só a rede de segurança para **ciclos indiretos**; a
/// auto-referência direta (o caso real) é pega por nome, no primeiro nível, sem
/// gastar pilha nenhuma.
const PROFUNDIDADE_MAXIMA: u32 = 16;

/// O conteúdo que um uso de componente escreveu entre as tags, **já avaliado**
/// e repartido pelo destino: o balde anônimo (o que ninguém etiquetou) e um por
/// `slot="nome"`.
///
/// Existe porque um único `Vec` não bastava a partir do momento em que um
/// widget passou a ter mais de uma região — o rodapé de um `card`, as ações
/// no cabeçalho de um `groupbox`. A partição acontece uma vez, na fronteira
/// do componente, sobre os filhos **crus** (é neles que o atributo `slot`
/// ainda existe); cada balde é expandido no contexto e com o dono de quem
/// escreveu, exatamente como antes.
#[derive(Default)]
pub(crate) struct SlotContent<'a> {
    /// O que não foi etiquetado — o que um `slot` sem `name` recebe.
    anonimo: Vec<UiNode>,
    /// `nome -> conteúdo`. Vec de pares, não mapa: são dois ou três slots por
    /// widget, e a busca linear numa lista desse tamanho é mais barata que o
    /// hash (além de preservar a ordem em que o uso escreveu).
    nomeados: Vec<(String, Vec<UiNode>)>,
    /// Como avaliar o conteúdo de novo. Só quando alguém usa `@container`.
    uso: Option<Uso<'a>>,
}

/// O lugar em que o conteúdo de um `slot` foi escrito.
///
/// Ele é avaliado antes do template, e por isso com o container de quem usou o componente.
/// Quando o template o põe dentro de um container dele (um `Painel` cuja raiz tem
/// `container: true`), é esse que vale, e o `slot` o avalia de novo.
struct Uso<'a> {
    baldes: Vec<(Option<String>, Vec<UiNode>)>,
    context: &'a EvalCtx<'a>,
    scope: Option<&'a str>,
    owner: Option<&'a str>,
    slot: Option<&'a SlotContent<'a>>,
    container: Option<u64>,
    /// O uso como elemento, e quantos ancestrais havia acima dele.
    elemento: Option<Element>,
    nivel: usize,
}

impl Uso<'_> {
    /// O conteúdo do destino `nome` avaliado sob o container de agora.
    fn refaz(
        &self,
        nome: Option<&str>,
        templates: &HashMap<String, UiNode>,
        styles: &StyleContext,
        cache: &mut EvalCache,
    ) -> Result<Vec<UiNode>> {
        let mut saida = Vec::new();
        let Some((_, crus)) = self.baldes.iter().find(|(d, _)| d.as_deref() == nome) else {
            return Ok(saida);
        };
        // Os ancestrais do conteúdo são os de onde foi escrito, como na primeira vez.
        let do_template = styles.ancestors.borrow_mut().corta(self.nivel);
        if let Some(el) = &self.elemento {
            styles.ancestors.borrow_mut().push(el.clone());
        }
        let feito = expand_children(
            crus,
            self.context,
            templates,
            styles,
            self.scope,
            self.owner,
            &mut saida,
            self.slot,
            cache,
        );
        let mut ancestrais = styles.ancestors.borrow_mut();
        ancestrais.corta(self.nivel);
        ancestrais.elementos.extend(do_template.elementos);
        ancestrais.hashes.extend(do_template.hashes);
        feito.map(|()| saida)
    }
}

impl SlotContent<'_> {
    /// O conteúdo de um slot, ou `None` se o uso não preencheu esse destino —
    /// caso em que o `slot` cai no conteúdo de reserva dele.
    fn get(&self, name: Option<&str>) -> Option<&[UiNode]> {
        let bucket = match name {
            None => &self.anonimo,
            Some(n) => &self.nomeados.iter().find(|(k, _)| k == n).map(|(_, v)| v)?[..],
        };
        (!bucket.is_empty()).then_some(bucket)
    }

    fn is_empty(&self) -> bool {
        self.anonimo.is_empty() && self.nomeados.iter().all(|(_, v)| v.is_empty())
    }
}

/// Os nomes de `slot` que um template declara. `dinamico` quando algum nome
/// interpola (`slot(name = @aba)`): aí qualquer etiqueta pode casar.
fn nomes_de_slot(n: &UiNode, out: &mut Vec<String>, dinamico: &mut bool) {
    if let NodeType::Slot { name: Some(nome) } = &n.kind {
        if nome.contains('{') {
            *dinamico = true;
        } else if !out.contains(nome) {
            out.push(nome.clone());
        }
    }
    for c in &n.children {
        nomes_de_slot(c, out, dinamico);
    }
}

/// O aviso de conteúdo etiquetado para um slot que o componente não declara —
/// uma vez por componente/slot.
fn avisa_slot_desconhecido(componente: &str, slot: &str, declarados: &[String]) {
    use std::sync::{Mutex, OnceLock};
    static VISTOS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    let novo = VISTOS
        .get_or_init(Default::default)
        .lock()
        .map(|mut v| v.insert(format!("{componente}#{slot}")))
        .unwrap_or(false);
    if novo {
        let lista = if declarados.is_empty() {
            "nenhum slot nomeado".to_string()
        } else {
            declarados.join(", ")
        };
        eprintln!(
            "glacier-ui: '{componente}' não tem o slot '{slot}' — o conteúdo etiquetado \
             `slot = {slot}` não é desenhado. O template declara: {lista}"
        );
    }
}

/// O aviso de um campo do `spread` que não é prop do componente — uma vez por
/// par componente/campo, para uma lista de mil itens não repetir mil vezes.
fn avisa_campo_de_spread(componente: &str, campo: &str) {
    use std::sync::{Mutex, OnceLock};
    static VISTOS: OnceLock<Mutex<std::collections::HashSet<String>>> = OnceLock::new();
    let chave = format!("{componente}.{campo}");
    let novo = VISTOS
        .get_or_init(Default::default)
        .lock()
        .map(|mut v| v.insert(chave))
        .unwrap_or(false);
    if novo {
        eprintln!(
            "glacier-ui: o spread de '{componente}' traz o campo '{campo}', que o props dele não \
             declara — ignorado (declare a prop para usá-lo, ou tire o campo do objeto)"
        );
    }
}

/// [`eval_no`] dentro do escopo do `computed` do cabeçalho, quando o nó é a raiz
/// de um template que o declara: os atributos e os filhos dele já enxergam os nomes.
#[allow(clippy::too_many_arguments)]
fn eval_owned(
    node: &UiNode,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    // Underlay de **tag-de-componente** (`Card {}`), passado só para a raiz
    // avaliada do template de um componente: entra como o tier de MENOR
    // especificidade (abaixo de tag builtin/classe/id/inline). `None` no caso
    // comum. Aninhamento: o componente interno recebe o do externo já mesclado.
    underlay: Option<&EstiloResolvido>,
    // Overlay de **classe/id escritos no USO** de um componente, passado só para
    // a raiz avaliada do template dele. Gêmeo do `underlay` acima, no outro
    // extremo: entra ACIMA da classe do template e ABAIXO dos atributos inline
    // dele. A regra em uma frase: a classe escrita no uso vence as classes do
    // template, e perde para o que o template cravou inline. `None` no caso
    // comum. Ver `PLANO_CLASS_EM_COMPONENTE.md`.
    overlay: Option<&EstiloResolvido>,
    // Conteúdo escrito entre as tags do componente que está sendo expandido —
    // **já avaliado**, no contexto e com o dono de QUEM USOU, repartido por
    // destino. É o que um `slot` no template devolve. `None` fora de um
    // componente. Ver [`SlotContent`] e [`crate::parser::NodeType::Slot`].
    slot: Option<&SlotContent>,
    cache: &mut EvalCache,
) -> Result<UiNode> {
    let decls = computados(&node.children, true);
    if decls.is_empty() {
        return eval_no(
            node, context, templates, styles, scope, owner, underlay, overlay, slot, cache,
        );
    }
    let camada = camada_computada(&decls, context);
    let context = &context.sobre(&camada);
    eval_no(
        node, context, templates, styles, scope, owner, underlay, overlay, slot, cache,
    )
}

/// Um filho comum de uma lista de irmãos. As diretivas dele (`if =`, `else`) já foram
/// resolvidas por [`expand_children`], e o [`eval_no`] não as olha.
///
/// Uma subárvore que terminou sem ler nada do contexto é guardada e devolvida nas próximas
/// avaliações. Quem diz se ela é estática é a própria leitura, como no resto do cache, e não
/// uma análise do markup. Além do contexto, um nó só depende do que está na chave: o escopo
/// das folhas, o dono das ações, os ancestrais e a posição entre os irmãos.
#[allow(clippy::too_many_arguments)]
fn eval_filho(
    node: &UiNode,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    slot: Option<&SlotContent>,
    cache: &mut EvalCache,
) -> Result<UiNode> {
    let tenta = !styles.arrasto.get()
        && !cache.dinamicos.contains(&node.node_id)
        && crate::aot::guarda_estaticas();
    let Some(reads) = context.reads.filter(|_| tenta) else {
        return eval_owned(
            node, context, templates, styles, scope, owner, None, None, slot, cache,
        );
    };
    let chave = {
        use std::hash::{Hash, Hasher};
        let mut h = FxHasher::default();
        let posicao = styles
            .has_structural
            .then(|| styles.posicao.get())
            .flatten();
        (node.node_id, scope, owner, styles.lineage_sig(), posicao).hash(&mut h);
        h.finish()
    };
    if let Some(pronta) = cache.estaticas.get(&chave) {
        styles.posicao.take();
        return Ok(pronta.clone());
    }
    let do_lugar = reads.do_lugar.get();
    // Um quadro da mesma camada: tudo o que ele lê é leitura de quem está em volta.
    reads.push(u32::MAX);
    let n = eval_owned(
        node, context, templates, styles, scope, owner, None, None, slot, cache,
    );
    let deps = reads.pop();
    let n = n?;
    if deps.is_empty() && reads.do_lugar.get() == do_lugar {
        if cache.estaticas.len() >= MAX_ESTATICAS {
            cache.estaticas.clear();
        }
        cache.estaticas.insert(chave, n.clone());
    } else {
        cache.dinamicos.insert(node.node_id);
    }
    Ok(n)
}

/// Core of [`evaluate_node`]. `owner` is the name of the nearest enclosing
/// `Component`/`Include` reference, used to namespace its actions. `scope`
/// is the component whose `link`-scoped stylesheets are currently in effect
/// (it follows the same component boundaries as `owner`).
#[allow(clippy::too_many_arguments)]
fn eval_no(
    node: &UiNode,
    context: &EvalCtx,
    templates: &HashMap<String, UiNode>,
    styles: &StyleContext,
    scope: Option<&str>,
    owner: Option<&str>,
    // Underlay de **tag-de-componente** (`Card {}`), passado só para a raiz
    // avaliada do template de um componente: entra como o tier de MENOR
    // especificidade (abaixo de tag builtin/classe/id/inline). `None` no caso
    // comum. Aninhamento: o componente interno recebe o do externo já mesclado.
    underlay: Option<&EstiloResolvido>,
    // Overlay de **classe/id escritos no USO** de um componente, passado só para
    // a raiz avaliada do template dele. Gêmeo do `underlay` acima, no outro
    // extremo: entra ACIMA da classe do template e ABAIXO dos atributos inline
    // dele. A regra em uma frase: a classe escrita no uso vence as classes do
    // template, e perde para o que o template cravou inline. `None` no caso
    // comum. Ver `PLANO_CLASS_EM_COMPONENTE.md`.
    overlay: Option<&EstiloResolvido>,
    // Conteúdo escrito entre as tags do componente que está sendo expandido —
    // **já avaliado**, no contexto e com o dono de QUEM USOU, repartido por
    // destino. É o que um `slot` no template devolve. `None` fora de um
    // componente. Ver [`SlotContent`] e [`crate::parser::NodeType::Slot`].
    slot: Option<&SlotContent>,
    cache: &mut EvalCache,
) -> Result<UiNode> {
    // `slot`: devolve o conteúdo do uso (ou, se ele não veio, o conteúdo de
    // reserva escrito dentro do próprio `slot`) embrulhado num `Fragment`,
    // que `expand_children` espalha na lista do pai. Vem antes de tudo porque
    // o conteúdo já foi avaliado — reavaliá-lo aqui o namespaçaria de novo,
    // desta vez com o dono errado (o componente, não quem chamou).
    // A identidade do uso de um componente que espera por esta raiz de template
    // (ver [`StyleContext::pending_root`]). Retirada AQUI, antes de qualquer
    // ramo, para não vazar para o próximo nó avaliado se este não a usar.
    let pendente = styles.pending_root.borrow_mut().take();
    let posicao = if styles.has_structural {
        styles.posicao.take()
    } else {
        None
    };
    if matches!(
        node.kind,
        NodeType::Slot { .. }
            | NodeType::Render { .. }
            | NodeType::Include { .. }
            | NodeType::Component { .. }
    ) {
        context.marca_do_lugar();
    }
    if let NodeType::Slot { name } = &node.kind {
        // **Nome dinâmico** (habilitador A da Onda 5): o nome interpola antes da
        // busca, no contexto do componente — que é onde as props dele vivem.
        // `slot(name = @active)` num `tabs` resolve para `geral` e vai
        // buscar o balde que o uso etiquetou com `slot="geral"`.
        //
        // Sem isto, os nomes de slot eram literais de template (0.67) e um
        // widget não conseguia escolher a região por um valor de contexto — que
        // é exatamente o que separa a `tabbar` (só a fileira) do
        // `QTabWidget` (a fileira mais a página).
        //
        // Um nome que interpola para vazio volta a ser o slot **anônimo**: é o
        // que faz `slot(name = @aba)` cair no conteúdo sem etiqueta enquanto
        // a chave não foi semeada, em vez de sumir da tela.
        let name: Option<String> = match name {
            Some(n) if n.contains('{') => {
                let resolvido = process_tpl(n, context);
                (!resolvido.trim().is_empty()).then_some(resolvido)
            }
            outro => outro.clone(),
        };
        let conteudo: Vec<UiNode> = match slot.and_then(|s| s.get(name.as_deref())) {
            Some(nodes) => match slot.and_then(|s| s.uso.as_ref()) {
                Some(uso) if uso.container != container_atual() => {
                    uso.refaz(name.as_deref(), templates, styles, cache)?
                }
                _ => nodes.to_vec(),
            },
            // Reserva: os filhos do `slot` são do componente, então avaliam
            // no contexto dele — inclusive enxergando as props da instância.
            _ => {
                let mut reserva = Vec::new();
                expand_children(
                    &node.children,
                    context,
                    templates,
                    styles,
                    scope,
                    owner,
                    &mut reserva,
                    None,
                    cache,
                )?;
                reserva
            }
        };
        return Ok(crate::parser::empty_node(NodeType::Fragment, conteudo));
    }
    // `<render component="{x}" …/>`: resolve o nome e segue exatamente como a
    // tag `<X …/>` seguiria — props, slot, overlay de classe, guarda de
    // recursão. Ver [`NodeType::Render`].
    if let NodeType::Render { component, props } = &node.kind {
        let nome = process_tpl(component, context);
        let nome = nome.trim();
        if nome.is_empty() {
            return Ok(crate::parser::empty_node(NodeType::Fragment, Vec::new()));
        }
        let mut uso = node.clone();
        uso.kind = NodeType::Component {
            name: nome.to_string(),
            props: props.clone(),
        };
        // `{x}` que troca de componente ocupa outra entrada do cache, em vez
        // de servir a árvore do componente anterior.
        uso.node_id = mix(node.node_id, hash_str(nome));
        *styles.pending_root.borrow_mut() = pendente;
        return eval_owned(
            &uso, context, templates, styles, scope, owner, underlay, overlay, slot, cache,
        );
    }
    // A component reference — either the legacy `Include(src = "...")` or a tag
    // named after a registered component (e.g. `PerfilCard(...)`) — is replaced
    // with the evaluated template root, with its attributes passed in as props.
    let reference: Option<(&String, &ContextMap)> = match &node.kind {
        NodeType::Include { src, props } => Some((src, props)),
        NodeType::Component { name, props } => Some((name, props)),
        _ => None,
    };
    if let Some((name, props)) = reference {
        // Guarda de recursão, em duas camadas. Sem ela, um componente que se
        // referencia estoura a pilha — `SIGABRT`, sem mensagem nem nome.
        //
        // 1. **Auto-referência direta**, o caso que de fato acontece: o dono da
        //    subárvore que está sendo avaliada é o próprio componente que a tag
        //    invoca. Pega no primeiro nível, sem gastar pilha, e é exato — não
        //    depende de teto nenhum.
        if owner.map(|o| o.split_once("@@").map_or(o, |(c, _)| c)) == Some(name.as_str()) {
            return Err(crate::error::GlacierError::ComponentRecursion {
                name: name.clone(),
                limite: PROFUNDIDADE_MAXIMA,
            });
        }
        // 2. **Ciclo indireto** (A usa B, B usa A) e aninhamento absurdo: teto de
        //    profundidade, como rede de segurança.
        if context.depth() >= PROFUNDIDADE_MAXIMA {
            return Err(crate::error::GlacierError::ComponentRecursion {
                name: name.clone(),
                limite: PROFUNDIDADE_MAXIMA,
            });
        }
        let template_ast = match crate::render_inputs::modelo(templates, name) {
            Some(t) => t,
            None => {
                // `app(imports = local)`: o nome existe, importado por OUTRO
                // arquivo (`Nome@…`). A mensagem diz o que falta, não só "não sei".
                let prefixo = format!("{name}@");
                let de_outro = templates
                    .keys()
                    .filter_map(|k| k.strip_prefix(&prefixo))
                    .min()
                    .map(str::to_string);
                return Err(match de_outro {
                    Some(arquivo) => crate::error::GlacierError::Link {
                        component: name.clone(),
                        message: format!(
                            "`{name}` é usado sem import neste arquivo — com `app(imports = local)` o \
                             import vale só para quem importou. Acrescente no `resources`: \
                             link(rel = import, href = \"…\", as = {name}) (outro arquivo o \
                             importa de `{arquivo}`), ou importe com `global = true` no app.gv"
                        ),
                    },
                    None => crate::error::GlacierError::UnknownComponent(name.clone()),
                });
            }
        };

        // O conteúdo entre as tags (`GroupBoxISTO</GroupBox>`) é avaliado
        // AQUI, ainda no contexto e com o dono de quem escreveu — antes de
        // qualquer camada de props entrar em cena. É o que garante que
        // `GroupBoxButton(on_click = salvar)` despache `salvar`
        // para a tela, e não `GroupBox::salvar` para o `update` do builtin.
        //
        // Um `slot` escrito no uso pertence ao componente que envolve ESTE uso:
        // resolve-se contra o conteúdo DELE (o `slot` desta chamada), e o que
        // sai entra no balde deste uso — `Interno { slot() }` repassa o anônimo,
        // `slot(name = x, slot = y)` repassa o `x` de fora para o `y` de dentro.
        //
        // A partição por destino roda sobre os filhos **crus**, porque é neles
        // que o atributo `slot="footer"` ainda existe (a avaliação o consome).
        // Cada balde é expandido por sua conta, o que preserva a semântica de
        // um `if`/`for-each` dentro de um slot nomeado.
        // Classe/id escritos NO USO (`spinbox(class = campo_num)`). Resolvidos
        // aqui, no escopo de QUEM USOU — é lá que a folha com `.campo_num` mora,
        // não no escopo do componente — e entregues à raiz do template como
        // `overlay`. Sem isto, `class` numa tag de componente era lida pelo
        // parser, viajava no mapa de props e não pintava nada: falha silenciosa.
        // Ver `PLANO_CLASS_EM_COMPONENTE.md`.
        //
        // A interpolação acontece contra o contexto de FORA (`context`), então
        // um `class="{estado}"` registra a leitura no quadro de quem chamou,
        // que é a quem a dependência de fato pertence.
        let uso_class = node
            .class
            .as_deref()
            .map(|c| process_tpl(c, context))
            .unwrap_or_default();
        let uso_id = node.id.as_deref().map(|i| process_tpl(i, context));

        // O uso como elemento, para os seletores compostos: `Card`, mais a
        // classe e o id escritos nele, somados à identidade de um componente de
        // fora de que esta tag seja a raiz. É o pai do conteúdo de slot (como
        // no markup) e se funde à raiz avaliada do template.
        let uso_el = styles.has_complex_rules.then(|| {
            let mut el = pendente.unwrap_or_default();
            el.absorb(
                Element::new(
                    Some(crate::nome_visivel(name)),
                    &uso_class,
                    uso_id.as_deref(),
                )
                .com_posicao(posicao),
            );
            el
        });

        let mut slot_conteudo = SlotContent::default();
        let mut refazer = Vec::new();
        if !node.children.is_empty() {
            let mut baldes: Vec<(Option<String>, Vec<&UiNode>)> = Vec::new();
            for filho in &node.children {
                // O nome do destino também interpola, pelo mesmo motivo que
                // o do `slot` (habilitador A da Onda 5) — só que deste lado
                // o contexto é o de QUEM USA, então `slot="{item.id}"` dentro
                // de um `for-each` etiqueta cada página com o id do seu item.
                let destino = filho.slot_name().map(|d| {
                    if d.contains('{') {
                        process_tpl(d, context)
                    } else {
                        d.to_string()
                    }
                });
                match baldes.iter_mut().find(|(k, _)| *k == destino) {
                    Some((_, v)) => v.push(filho),
                    None => baldes.push((destino, vec![filho])),
                }
            }
            // Um balde nomeado que o template não declara: o conteúdo não vai a
            // lugar nenhum (Frente 3 do `TODO.md`) — avisado uma vez. Só com os nomes do template
            // todos fixos — um `slot(name = @aba)` pode casar com qualquer um.
            if baldes
                .iter()
                .any(|(d, _)| d.as_deref().is_some_and(|n| !n.is_empty()))
            {
                let mut declarados = Vec::new();
                let mut dinamico = false;
                nomes_de_slot(template_ast, &mut declarados, &mut dinamico);
                if !dinamico {
                    for (destino, _) in &baldes {
                        if let Some(n) = destino.as_deref().filter(|n| !n.is_empty())
                            && !declarados.iter().any(|d| d == n)
                        {
                            // Aviso, não erro: um app que hoje perde esse conteúdo
                            // calado continua desenhando — agora sabendo por quê.
                            avisa_slot_desconhecido(name, n, &declarados);
                        }
                    }
                }
            }
            for (destino, filhos) in baldes {
                let crus: Vec<UiNode> = filhos
                    .into_iter()
                    .map(|f| {
                        // A diretiva já foi consumida pela partição; deixá-la
                        // no clone faria um `card(slot = footer)` aninhado
                        // reetiquetar o conteúdo do componente de dentro.
                        let mut c = f.clone();
                        c.set_slot_name(None);
                        c
                    })
                    .collect();
                let mut saida = Vec::new();
                if let Some(el) = &uso_el {
                    styles.ancestors.borrow_mut().push(el.clone());
                }
                // `slot` (o do componente que ENVOLVE este uso), não `None`: um
                // `slot()` escrito entre as tags deste uso é o repasse — o
                // conteúdo de quem usou o de fora vira o conteúdo do de dentro
                // (Frente 3 do `TODO.md`). Antes ele não achava balde nenhum e
                // a página saía em branco, sem erro.
                let r = expand_children(
                    &crus, context, templates, styles, scope, owner, &mut saida, slot, cache,
                );
                if uso_el.is_some() {
                    styles.ancestors.borrow_mut().pop();
                }
                r?;
                if !styles.container.vazias() {
                    refazer.push((destino.clone(), crus));
                }
                match destino {
                    None => slot_conteudo.anonimo = saida,
                    Some(nome) => slot_conteudo.nomeados.push((nome, saida)),
                }
            }
        }
        if !refazer.is_empty() {
            slot_conteudo.uso = Some(Uso {
                baldes: refazer,
                context,
                scope,
                owner,
                slot,
                container: container_atual(),
                nivel: styles.ancestors.borrow().elementos.len(),
                elemento: uso_el.clone(),
            });
        }

        // Contrato do componente, quando ele declara um (`props` no cabeçalho).
        // Declarar é opcional; a partir do momento em que existe, ele é a
        // verdade — ver `PropDecl`.
        let declaradas = template_ast.children.iter().find_map(|c| match &c.kind {
            NodeType::Props(p) => Some(p),
            _ => None,
        });

        // As props do componente entram numa CAMADA sobre o contexto do uso (que
        // o template do componente enxerga por baixo), sem clonar a base — ver
        // [`EvalCtx`]. Uma prop de mesmo nome que uma chave global a sombreia,
        // como antes.
        let mut layer = Layer::new(context.layer());

        // Frente 2: a identidade desta INSTÂNCIA — o item de cada `each` e cada
        // uso de componente de fora ([`EvalCtx::ident`]) mais o nó do uso.
        //
        // Um componente com ViewModel SEMPRE tem instância, declare ou não campos de
        // `state`: é o id dela que carrega o estado do comando e as props de
        // `vm.props`. Normalmente ele já tem `estado` — o dessugar materializa o
        // `state` do `.vm.luau` no contrato (ver `gv::materializar_viewmodel`) —, mas
        // um ViewModel de só comandos não tem nada a materializar.
        let tem_viewmodel = template_ast
            .children
            .iter()
            .any(|c| matches!(c.kind, NodeType::ViewModel { .. }));
        let tem_estado = tem_viewmodel || declaradas.is_some_and(|d| d.iter().any(|x| x.estado));
        let instancia = tem_estado.then(|| format!("{:x}", mix(context.ident, node.node_id)));
        let dono_da_instancia = instancia.as_ref().map(|i| format!("{name}@@{i}"));

        // `spread="{c}"`: o objeto inteiro no lugar de um atributo por campo.
        // Existe porque o call-site de um card em lista era uma parede de
        // mapeamentos IDENTIDADE (`id="{c.id}" nome="{c.nome}" …`) — ruído de
        // digitação, sem informação nenhuma.
        //
        // O que ele deliberadamente NÃO faz é virar uma prop-objeto (`{card.id}`
        // dentro do componente): ali o `props` passaria a declarar `card` e
        // mais nada, e `{card.nmae}` voltaria a renderizar vazio em silêncio —
        // o typo invisível que o contrato existe para fechar. Semeando as props
        // DECLARADAS, o dentro do componente não muda (`{id}`, `{nome}`), todas
        // seguem verificadas, e a checagem ainda ganha alcance: uma obrigatória
        // que o DADO não trouxe passa a errar, não só a que o markup esqueceu.
        let spread_raw = props
            .iter()
            .find(|(k, _)| crate::parser::SPREAD_ATTRS.contains(&k.as_str()))
            .map(|(_, v)| process_tpl(v, context));
        let spread: serde_json::Map<String, serde_json::Value> = match spread_raw.as_deref() {
            // Vazio é "nenhum campo", não um erro: a chave ainda não carregou.
            // Se alguma prop obrigatória depender dela, o `MissingProp` abaixo
            // erra apontando QUAL — melhor mensagem do que um spread inválido.
            None | Some("") => serde_json::Map::new(),
            Some(raw) => match serde_json::from_str(raw.trim()) {
                Ok(serde_json::Value::Object(obj)) => obj,
                _ => {
                    return Err(crate::error::GlacierError::InvalidSpread {
                        component: name.clone(),
                        value: raw.to_string(),
                    });
                }
            },
        };

        if let Some(declaradas) = declaradas {
            for campo in spread.keys() {
                if !declaradas.iter().any(|d| &d.name == campo) {
                    avisa_campo_de_spread(name, campo);
                }
            }
            // Prop passada que não existe no contrato: é aqui que um typo para
            // de ser invisível. Sem isto, `labl="CPU"` não casa com nada, o
            // `{label}` do template atravessa a camada e pega o `label` do
            // contexto de baixo — renderizando um valor plausível e errado.
            for chave in props.keys() {
                // As diretivas (`for-each`, `var`, `if`…) chegam no mesmo mapa,
                // porque `from_node` encaminha TODO atributo como prop — mas
                // quem as lê é o `expand_children`, antes daqui. Ver
                // `parser::DIRECTIVE_ATTRS`.
                if crate::parser::DIRECTIVE_ATTRS.contains(&chave.as_str())
                    || crate::parser::SPREAD_ATTRS.contains(&chave.as_str())
                {
                    continue;
                }
                if !declaradas.iter().any(|d| &d.name == chave) {
                    return Err(crate::error::GlacierError::UnknownProp {
                        component: name.clone(),
                        prop: chave.clone(),
                        declaradas: declaradas.iter().map(|d| d.name.clone()).collect(),
                    });
                }
            }
            // O caminho inverso: prop declarada sem `default` é obrigatória.
            // Com `default`, ele é semeado na camada — o que também impede a
            // queda para o contexto de baixo quando quem chama omite a prop.
            for decl in declaradas {
                if props.contains_key(&decl.name) {
                    continue;
                }
                // Estado local (`state { … }`) NÃO entra na camada: quem escreve é
                // o widget (a ligação é por nome) e o script, e os dois escrevem no
                // contexto. Sombrear a chave aqui deixaria o `toggle(::checked =
                // @aberto)` do componente gravando num lugar que ele mesmo não lê.
                // O default do estado é semeado no contexto ao registrar o
                // componente (`GlacierUI::semeia_estado`, em `lib.rs`).
                // Estado local (`state { … }`): o valor é o DESTA instância, na
                // chave `__estado.<inst>.<nome>` — que é onde o vínculo do widget
                // grava (o `.gv` reescreveu o `::checked = @aberto` para ela) e
                // onde o script do componente escreve. Sem valor ainda, o default.
                if decl.estado {
                    let inst = instancia.as_deref().unwrap_or_default();
                    let chave = format!("{}{inst}.{}", crate::gv::PREFIXO_ESTADO, decl.name);
                    // Lido SEM registrar no quadro de fora: o valor entra na camada, e é a
                    // leitura de `{nome}` DENTRO da expansão que o cache da instância
                    // valida (a mesma regra de uma prop comum). Registrar aqui fazia a
                    // tela toda depender da chave digitada, e cada tecla reavaliava tudo.
                    if context.base.versao_do_container(&chave).is_some() {
                        let tag = context.base.tag(&chave);
                        layer.set_texto(
                            decl.name.clone(),
                            Texto::DoContexto(context.base, chave.clone()),
                            tag,
                        );
                        layer.estado.push((decl.name.clone(), chave));
                        continue;
                    }
                    let (valor, tag) = match context.lookup(&chave).0 {
                        Some(v) => resolve_gravado(&chave, v.into_owned(), context),
                        None => pelo_contrato(
                            decl.tipo,
                            decl.default
                                .as_deref()
                                .map(|d| resolve_tipado(d, context))
                                .unwrap_or_default(),
                        ),
                    };
                    layer.set(decl.name.clone(), valor, tag);
                    layer.estado.push((decl.name.clone(), chave));
                    continue;
                }
                // O spread entra ANTES do default, e depois do atributo escrito
                // à mão (que o laço final sobrescreve por cima): escrever a prop
                // explicitamente ao lado de um `spread` é como se sobrepõe um
                // campo do objeto.
                if let Some(v) = spread.get(&decl.name) {
                    layer.set(decl.name.clone(), json_scalar(v), tag_do_json(v));
                    continue;
                }
                match &decl.default {
                    Some(v) => {
                        let valor = process_tpl(v, context);
                        if let Some(tipo) = decl.tipo
                            && !v.contains('{')
                            && !tipo.aceita(&valor)
                        {
                            return Err(crate::error::GlacierError::PropType {
                                component: name.clone(),
                                prop: decl.name.clone(),
                                tipo: tipo.nome(),
                                value: format!("{valor} (o default do prop)"),
                            });
                        }
                        let (valor, tag) = pelo_contrato(decl.tipo, resolve_tipado(v, context));
                        layer.set(decl.name.clone(), valor, tag)
                    }
                    None => {
                        return Err(crate::error::GlacierError::MissingProp {
                            component: name.clone(),
                            prop: decl.name.clone(),
                        });
                    }
                }
            }
        } else {
            // Sem `props` não há contrato, e portanto não há o que filtrar:
            // todo campo do objeto entra, do mesmo jeito que o `item_layer` faz
            // com um item de `for-each`. Mantém valendo a regra da 0.61 — quem
            // não declara não é checado.
            for (key, val) in &spread {
                layer.set(key.clone(), json_scalar(val), tag_do_json(val));
            }
        }
        for (key, val_template) in props {
            // O spread não é uma prop: deixá-lo entrar sombrearia uma chave de
            // mesmo nome do contexto de baixo com um blob de JSON.
            if crate::parser::SPREAD_ATTRS.contains(&key.as_str()) {
                continue;
            }
            let valor = process_tpl(val_template, context);
            // `prop(type = …)`: literal do tipo errado é erro (engano no markup);
            // valor vindo do contexto avisa uma vez (dado de tempo de execução).
            if let Some(tipo) = declaradas
                .and_then(|d| d.iter().find(|p| &p.name == key))
                .and_then(|p| p.tipo)
                && !tipo.aceita(&valor)
            {
                if !val_template.contains('{') {
                    return Err(crate::error::GlacierError::PropType {
                        component: name.clone(),
                        prop: key.clone(),
                        tipo: tipo.nome(),
                        value: valor,
                    });
                }
                avisar_tipo_de_prop(name, key, tipo.nome(), &valor);
            }
            let tipo = declaradas
                .and_then(|d| d.iter().find(|p| &p.name == key))
                .and_then(|p| p.tipo);
            let (valor, tag) = pelo_contrato(tipo, resolve_tipado(val_template, context));
            // Uma ação passada a um componente (`on_click`, `on_action`…) é de
            // QUEM A ESCREVEU: leva o dono daqui, do uso. Lá dentro, o widget a
            // repassa com `app:{on_click}` (que tira o dono DELE) ou com
            // `@on_click` (e o `namespace_action` não põe um segundo dono por
            // cima de uma ação que já tem). Sem isto, um `dropdownbutton` usado
            // dentro de um componente com ViewModel mandava o clique principal
            // para a tela de fora, que não o conhece — e nada acontecia.
            let valor = if key.starts_with("on_") && owner.is_some() && !valor.is_empty() {
                namespace_action(valor, owner)
            } else {
                valor
            };
            layer.set(key.clone(), valor, tag);
        }

        // Um componente com ViewModel é uma instância com contrato, e o despacho do
        // comando precisa das props que ESTA recebeu (`vm.props.x`: o valor e o tipo
        // que a view passou). Elas só existem aqui — a camada morre no fim da
        // expansão. É esta a lista que a avaliação entrega ao `GlacierUI`.
        if tem_viewmodel {
            // `dono_da_instancia` existe exatamente quando a instância existe.
            if let Some(dono) = &dono_da_instancia {
                let mut resolvidas = Vec::new();
                match declaradas {
                    Some(declaradas) => {
                        for decl in declaradas {
                            if decl.estado {
                                continue;
                            }
                            if let Some((texto, tag)) = layer.texto_local(&decl.name) {
                                resolvidas.push((decl.name.clone(), texto, tag));
                            }
                        }
                    }
                    // Sem contrato não há lista de nomes: o que chegou é o que há.
                    None => {
                        for (key, _) in props {
                            if let Some((texto, tag)) = layer.texto_local(key) {
                                resolvidas.push((key.clone(), texto, tag));
                            }
                        }
                    }
                }
                registre_instancia(InstanciaMontada {
                    dono: dono.clone(),
                    props: resolvidas,
                });
            }
        }

        // `prop(component, name = vazio)`: o valor é o NOME de um componente.
        // Conferido aqui, na fronteira, e não só quando alguém o desenha — um
        // `vazio="FilaVasia"` numa lista que nunca esvazia passaria meses sem
        // errar. Vazio é "nenhum componente" (a prop opcional, `default=""`).
        if let Some(declaradas) = declaradas {
            for decl in declaradas.iter().filter(|d| d.component) {
                let valor = match props.get(&decl.name) {
                    Some(v) => process_tpl(v, context),
                    None => match spread.get(&decl.name) {
                        Some(v) => json_scalar(v),
                        None => decl
                            .default
                            .as_deref()
                            .map(|d| process_tpl(d, context))
                            .unwrap_or_default(),
                    },
                };
                let valor = valor.trim();
                if !valor.is_empty() && crate::render_inputs::modelo(templates, valor).is_none() {
                    return Err(crate::error::GlacierError::NotAComponent {
                        component: name.clone(),
                        prop: decl.name.clone(),
                        value: valor.to_string(),
                    });
                }
            }
        }

        // `{slot_footer}` = "true" quando o uso preencheu `slot="footer"`.
        //
        // Sem isto, um widget não consegue **decorar** um slot opcional: o
        // `card` quer uma linha divisória acima do rodapé só quando existe
        // rodapé, e o template não tem como perguntar isso — o nome do slot não
        // é uma prop, e o conteúdo dele nem chega ao interpolador. O marcador é
        // a resposta mínima: um booleano por slot nomeado preenchido, que o
        // `template(if)` já sabe ler.
        //
        // Entra DEPOIS das props de propósito: uma prop escrita à mão com o
        // mesmo nome vence, em vez de o motor sobrescrever o que o app pediu.
        for (nome, conteudo) in &slot_conteudo.nomeados {
            if !conteudo.is_empty() {
                layer.set(format!("slot_{nome}"), "true".to_string(), Some(Tag::Bool));
            }
        }

        // A classe do uso entra na CHAVE do cache. O cache de componente é
        // indexado pelo caminho (derivado do `node_id`), e as dependências que
        // ele guarda são as lidas DENTRO da expansão — a leitura de `{estado}`
        // acima ficou no quadro de fora e não estaria entre elas. Sem misturar
        // o valor resolvido aqui, um `class="{estado}"` que mudasse serviria a
        // árvore antiga, com o estilo velho, para sempre. Mesma armadilha que
        // tirou o uso COM conteúdo de slot do cache na 0.65 — aqui, porém, dá
        // para manter o cache: basta que valores diferentes ocupem entradas
        // diferentes.
        let mut assinatura_estilo = 0u64;
        if !uso_class.is_empty() || uso_id.is_some() {
            for b in uso_class
                .bytes()
                .chain(uso_id.iter().flat_map(|i| i.bytes()))
            {
                assinatura_estilo ^= b as u64;
                assinatura_estilo = assinatura_estilo.wrapping_mul(0x100_0000_01b3);
            }
        }
        if let Some(i) = &instancia {
            layer.set("__inst".to_string(), i.clone(), None);
            // O que um `component(scope = parent)` aqui dentro pode vincular. Os
            // nomes de um dono de fora voltam a ser globais: quem manda é o mais
            // próximo.
            let donas: Vec<&crate::parser::PropDecl> = declaradas
                .into_iter()
                .flatten()
                .filter(|d| d.estado)
                .collect();
            let proprios: Vec<&str> = donas.iter().map(|d| d.name.as_str()).collect();
            ESTADOS.with(|e| {
                if let Some(v) = &mut *e.borrow_mut() {
                    let campos = proprios.iter().map(|n| n.to_string()).collect();
                    v.push((i.clone(), campos));
                }
            });
            if let Some(de_fora) = context.get("__bind_names") {
                for nome in de_fora.split(',').filter(|n| !proprios.contains(n)) {
                    layer.set(format!("__bind_{nome}"), nome.to_string(), None);
                }
            }
            for decl in &donas {
                let nome = &decl.name;
                let chave = decl
                    .chave
                    .clone()
                    .unwrap_or_else(|| format!("{}{i}.{nome}", crate::gv::PREFIXO_ESTADO));
                layer.set(format!("__bind_{nome}"), chave, None);
            }
            layer.set("__bind_names".to_string(), proprios.join(","), None);
        }
        // `scope = parent`: as ações são da instância que usa o componente.
        let herda =
            declaradas.is_some_and(|d| d.iter().any(|x| x.name == crate::gv::PROP_ESCOPO_DO_PAI));
        let dono_herdado = owner.filter(|o| herda && o.contains("@@"));
        let local_context = context
            .with(&layer, styles.salt(mix(node.node_id, assinatura_estilo)))
            .identificado(node.node_id);

        // O uso de um componente é uma fronteira natural de cache: é uma
        // subárvore inteira com uma entrada de dados bem definida (as props). É
        // o que faz uma linha de log nova não reconstruir a sidebar — cada
        // `NavItem` dela é um componente cujas props não mudaram.
        //
        // **Exceção do `slot`:** um uso COM conteúdo fica de fora do cache.
        // A entrada é chaveada pelas dependências lidas dentro da expansão, e
        // o conteúdo do slot foi avaliado do lado de fora — suas leituras
        // pertencem ao quadro de quem chamou. Uma entrada aqui não teria como
        // perceber que o conteúdo mudou e serviria a versão velha. Mesmo
        // raciocínio (e mesmo custo desprezível: são os containers da tela) da
        // lista reordenável em `expand_children`.
        let mut reused = Vec::new();
        if slot_conteudo.is_empty() && reuse(&local_context, cache, &mut reused) {
            // O cache guarda uma lista de nós; um componente sempre rende
            // exatamente um (a raiz avaliada do seu template).
            if let Some(root) = reused.pop() {
                return Ok(root);
            }
        }
        local_context.push_frame();

        // Underlay de tag-de-componente: `Card {}` (minúsculo) casa o *nome* do
        // componente no seu uso. Como o componente é inlinado, o estilo é
        // resolvido aqui (sheets do escopo do USO) e passado como underlay de
        // menor especificidade para a raiz avaliada do template. Herda o
        // underlay do componente externo (aninhamento), com este por cima.
        let pela_tag = styles.has_tag_rules.then(|| {
            let tag = crate::nome_visivel(name).to_lowercase();
            estilo_de(
                PedidoDeEstilo {
                    escopo: scope,
                    tag: Some(&tag),
                    classes: "",
                    id: None,
                    sujeito: None,
                    cor_css: false,
                },
                context,
                styles,
                cache,
            )
        });
        let underlay_do_uso = match (underlay, pela_tag) {
            (Some(de_fora), Some(daqui)) => {
                let mut u = de_fora.clone();
                u.sobrepoe(&daqui);
                Some(std::sync::Arc::new(u))
            }
            (Some(de_fora), None) => Some(std::sync::Arc::new(de_fora.clone())),
            (None, daqui) => daqui,
        };

        // Overlay: a classe/id do uso, resolvida no escopo do uso (`scope`), no
        // outro extremo da escada de especificidade em relação ao underlay
        // acima. Só custa a busca quando alguém de fato escreveu uma.
        let overlay_do_uso = (!uso_class.is_empty() || uso_id.is_some()).then(|| {
            estilo_de(
                PedidoDeEstilo {
                    escopo: scope,
                    tag: None,
                    classes: &uso_class,
                    id: uso_id.as_deref(),
                    sujeito: None,
                    cor_css: false,
                },
                context,
                styles,
                cache,
            )
        });

        // The referenced subtree's actions and scoped styles belong to `name`
        // (innermost wins).
        *styles.pending_root.borrow_mut() = uso_el;
        let em_builtin = entrar_em_builtin(name);
        let root = eval_owned(
            template_ast,
            &local_context,
            templates,
            styles,
            Some(name),
            // Com estado, o dono das ações carrega a instância (`Cartao@@3f2a::bater`):
            // é como o handler acha o estado DESTA instância.
            Some(
                dono_da_instancia
                    .as_deref()
                    .or(dono_herdado)
                    .unwrap_or(name),
            ),
            underlay_do_uso.as_deref(),
            overlay_do_uso.as_deref(),
            (!slot_conteudo.is_empty()).then_some(&slot_conteudo),
            cache,
        );
        sair_de_builtin(em_builtin);
        let root = root?;
        if slot_conteudo.is_empty() {
            store(&local_context, cache, std::slice::from_ref(&root));
        } else {
            // Sem entrada de cache (o motivo está na nota do `reuse` acima),
            // mas o quadro aberto logo antes tem de fechar mesmo assim — ver
            // [`EvalCtx::pop_frame`] para o que acontece quando ele não fecha.
            local_context.pop_frame();
        }
        return Ok(root);
    }

    // Resolve `class="..."` into a merged style rule that sits *underneath* the
    // node's inline attributes (inline wins, per CSS precedence). Global sheets
    // apply first, then the current component's scoped sheets. Pseudo-state
    // overlays (`.classe:hover { }` etc.) are resolved alongside the base rule
    // from the very same class list/sheets/viewport, so they stay consistent.
    // Style resolution, by ascending specificity (each overriding the previous):
    //   component-tag underlay  <  builtin-tag  <  class  <  id  <  inline
    // The underlay (from an enclosing `Card`, if any) is the base; the tag
    // (this node's builtin kind), classes and id are merged on top by
    // `resolve_classes`; inline attrs win last, in the per-field match below.
    // `class`/`id` are interpolated (`id="item-{i}"` works). The `styles.active`
    // allocation is skipped for a node whose class list resolves to nothing,
    // unless a tag rule is in play.
    let mut subject: Option<Element> = styles
        .has_complex_rules
        .then(|| pendente.unwrap_or_default());
    let mut hover_key: Option<String> = None;
    let mut active_key: Option<String> = None;
    // Fase 7 — semântica de cor do CSS (`app(gss_color = css)`): `background` é o
    // fundo e `color` a cor do conteúdo, em TODO widget. Quatro widgets pintam o
    // próprio fundo e guardam a cor dele no campo `color` (o sentido antigo do
    // `.gss`): `button`, `select`, `comboedit` e `menu`. Para eles a regra é
    // traduzida para o formato interno ([`EstiloResolvido::para_cor_css`]), e o
    // resto do motor segue igual. Os builtins da lib são escritos no sentido do
    // CSS: dentro de um deles a regra vale mesmo num app que ainda pede
    // `gss_color = legacy`.
    let css_proprio = (cor_css() || escopo_builtin(scope))
        && matches!(
            node.kind,
            NodeType::Button { .. }
                | NodeType::Select { .. }
                | NodeType::ComboEdit { .. }
                | NodeType::Menu { .. }
        );
    // `None` = nenhuma folha diz nada deste nó.
    let resolvido: Option<std::sync::Arc<EstiloResolvido>> = {
        let tag = node.kind.tag_name();
        // A interpolação vem ANTES da decisão de buscar folhas: os builtins
        // escrevem `class="{item_class}"` em nós internos para que o app possa
        // injetar uma classe neles, e na esmagadora maioria dos usos essa prop
        // não vem — o `class` existe, mas resolve para vazio. Decidir por
        // `node.class.is_some()` faria cada um desses nós pagar o `Vec` do
        // `styles.active` e duas varreduras de folha por quadro, sem nenhuma
        // classe para casar. Interpolar primeiro custa uma `String` curta e
        // devolve o nó ao caminho barato quando ninguém injetou nada.
        let processed = node
            .class
            .as_deref()
            .map(|c| process_tpl(c, context))
            .unwrap_or_default();
        let id = node.id.as_deref().map(|i| process_tpl(i, context));
        // O nó como elemento, para os seletores compostos — fundido ao uso do
        // componente quando este nó é a raiz de um template.
        if let Some(el) = subject.as_mut() {
            el.absorb(Element::new(tag, &processed, id.as_deref()).com_posicao(posicao));
            // `:hover` num ancestral: este nó é um dos que o `.gss` pergunta se
            // está sob o ponteiro. A resposta mora no contexto (o desenho a grava
            // ao entrar e sair) e é lida aqui — então reavaliar recolore os filhos.
            // `:active` num ancestral segue o mesmo caminho, com a sua chave.
            if !styles.hover_ancestral.is_empty() {
                let (mut quer_hover, mut quer_active) = (false, false);
                for c in &styles.hover_ancestral {
                    if (c.hover || c.active) && c.casa_identidade(el) {
                        quer_hover |= c.hover;
                        quer_active |= c.active;
                    }
                }
                let inst = mix(context.path, node.node_id);
                if quer_hover {
                    let chave = format!("__hover.{inst:x}");
                    el.hover = context.get(&chave).as_deref() == Some("true");
                    hover_key = Some(chave);
                }
                if quer_active {
                    let chave = format!("__active.{inst:x}");
                    el.active = context.get(&chave).as_deref() == Some("true");
                    active_key = Some(chave);
                }
            }
        }
        let needs_lookup =
            !processed.trim().is_empty() || id.is_some() || (tag.is_some() && styles.has_tag_rules);
        // O underlay (a tag do componente de fora) e o overlay (a classe escrita no
        // USO) só existem na raiz de um template. Sem eles, o estilo guardado é o do
        // nó, sem copiar nada.
        let puro = underlay.is_none() && overlay.is_none();
        let das_folhas = needs_lookup.then(|| {
            estilo_de(
                PedidoDeEstilo {
                    escopo: scope,
                    tag,
                    classes: &processed,
                    id: id.as_deref(),
                    sujeito: subject.as_ref(),
                    cor_css: css_proprio && puro,
                },
                context,
                styles,
                cache,
            )
        });
        if puro {
            das_folhas
        } else {
            // O overlay entra por ÚLTIMO entre os tiers de folha — depois da classe
            // e do id deste nó — porque ele é a classe que quem USOU o componente
            // escreveu, e ela precisa poder redefinir o que o template deixou como
            // padrão. Os atributos inline do template ainda vencem: eles são
            // aplicados no `match` por campo mais abaixo, sobre este resultado.
            let mut e = underlay.cloned().unwrap_or_default();
            if let Some(f) = &das_folhas {
                e.sobrepoe(f);
            }
            if let Some(o) = overlay {
                e.sobrepoe(o);
            }
            if css_proprio {
                e.para_cor_css();
            }
            Some(std::sync::Arc::new(e))
        }
    };
    let sem_estilo = StyleRule::default();
    let style = resolvido.as_ref().map_or(&sem_estilo, |r| &r.base);

    // O fundo de um desses quatro, no modo CSS: o `background` inline, ou o da
    // classe (já traduzido para `style.color` acima). No modo antigo, o `color`.
    let fundo_proprio = |color: &Option<String>| -> Option<String> {
        let inline = if css_proprio {
            node.background.as_deref().map(|b| process_tpl(b, context))
        } else {
            color.as_ref().map(|c| process_tpl(c, context))
        };
        inline
            .filter(|c| !c.trim().is_empty())
            .or_else(|| style.color.clone())
    };

    // Resolve a numeric attribute whose XML value was a `{...}` template (see
    // `NumAttr`): interpolate against the context and parse to f32. `None` if
    // the node had no template for `attr`, or it resolved to a non-number.
    let num_template = |attr: NumAttr| -> Option<f32> {
        node.numeric_templates
            .iter()
            .find(|(a, _)| *a == attr)
            .and_then(|(_, t)| process_tpl(t, context).trim().parse::<f32>().ok())
    };

    // O mesmo para `hidden`/`disabled` escritos com placeholder (ver
    // `BoolAttr`): interpola e aplica o mesmo teste de verdade do `if`
    // (`true`/`1`/`yes`/`on`/`sim`), para os dois concordarem sobre o que é
    // "ligado". `None` se o nó não tinha template para `attr`.
    let bool_template = |attr: BoolAttr| -> Option<bool> {
        node.bool_templates
            .iter()
            .find(|(a, _)| *a == attr)
            .map(|(_, t)| verdade_tpl(t, context))
    };

    // A cor de um nó que se DESENHA (os sete da Onda 7): o atributo, ou a cor
    // da classe `.gss` quando o atributo está vazio. É o mesmo fallback que o
    // `button`, o `progressbar` e o `rating` já faziam à mão — aqui virou
    // uma linha porque sete nós o repetiriam.
    let cor_ou_classe = |color: &str| -> String {
        let c = process_tpl(color, context);
        if c.is_empty() {
            style.color.clone().unwrap_or_default()
        } else {
            c
        }
    };

    // Evaluate current node attributes
    let mut kind_eval = match &node.kind {
        NodeType::Container => NodeType::Container,
        NodeType::Column => NodeType::Column,
        NodeType::Row => NodeType::Row,
        NodeType::Stack => NodeType::Stack,
        NodeType::Text {
            content,
            size,
            bold,
            color,
        } => NodeType::Text {
            content: process_tpl(content, context),
            size: num_template(NumAttr::Size).or(*size).or(style.size),
            bold: *bold || style.bold.unwrap_or(false),
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Markdown { content, size } => NodeType::Markdown {
            content: process_tpl(content, context),
            size: num_template(NumAttr::Size).or(*size).or(style.size),
        },
        NodeType::Prose {
            blocos,
            fonte,
            size,
            color,
        } => NodeType::Prose {
            blocos: match fonte {
                // Conteúdo dinâmico: interpola o `content` (a chave do contexto vira o
                // texto) e só então lê o resultado. O valor entra LITERAL — um `{x}`
                // ou um `<b>` dentro dele não é reinterpretado —, e a leitura é a de
                // conteúdo não-confiável (ver `crate::prose`).
                Some(f) => crate::prose::de_conteudo(f.sintaxe, &process_tpl(&f.content, context)),
                None => blocos
                    .iter()
                    .map(|b| interpola_bloco(b, context, owner))
                    .collect(),
            },
            fonte: None,
            size: num_template(NumAttr::Size).or(*size).or(style.size),
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Button {
            text,
            on_click,
            navigate_to,
            navigate_back,
            color,
            button_type,
        } => NodeType::Button {
            text: process_tpl(text, context),
            on_click: on_click
                .as_ref()
                .map(|o| namespace_action(process_tpl(o, context), owner)),
            navigate_to: navigate_to.as_ref().map(|n| process_tpl(n, context)),
            navigate_back: *navigate_back,
            color: fundo_proprio(color),
            button_type: *button_type,
        },
        NodeType::TextInput {
            placeholder,
            value_var,
            on_change,
            secure,
            autofocus,
            menu_class,
            on_blur,
            commit_on_blur,
            readonly,
        } => NodeType::TextInput {
            on_blur: namespace_action(process_tpl(on_blur, context), owner),
            commit_on_blur: *commit_on_blur,
            placeholder: process_tpl(placeholder, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            secure: *secure,
            autofocus: *autofocus,
            menu_class: menu_class.clone(),
            readonly: *readonly,
        },
        NodeType::TextArea {
            fixo: Some(f),
            menu_class,
            ..
        } => {
            // Texto estático selecionável: o buffer é endereçado pelo próprio
            // texto já interpolado, então dois nós com o mesmo texto (um
            // `foreach`, por exemplo) dividem o buffer sem se atrapalhar, e um
            // texto que muda ganha um buffer novo.
            let content = process_tpl(&f.content, context);
            NodeType::TextArea {
                placeholder: String::new(),
                value_var: chave_selecionavel(&content),
                on_change: String::new(),
                readonly: true,
                menu_class: menu_class.clone(),
                on_submit: String::new(),
                autofocus: false,
                fixo: Some(crate::parser::TextoFixo {
                    content,
                    size: num_template(NumAttr::Size).or(f.size).or(style.size),
                    bold: f.bold || style.bold.unwrap_or(false),
                    color: f
                        .color
                        .as_ref()
                        .map(|c| process_tpl(c, context))
                        .filter(|c| !c.trim().is_empty())
                        .or_else(|| style.color.clone()),
                }),
            }
        }
        NodeType::TextArea {
            placeholder,
            value_var,
            on_change,
            readonly,
            menu_class,
            on_submit,
            autofocus,
            fixo: None,
        } => NodeType::TextArea {
            placeholder: process_tpl(placeholder, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            readonly: *readonly,
            menu_class: menu_class.clone(),
            on_submit: namespace_action(process_tpl(on_submit, context), owner),
            autofocus: *autofocus,
            fixo: None,
        },
        NodeType::Image {
            source,
            clip_circle,
            zoom,
            on_zoom,
        } => NodeType::Image {
            on_zoom: namespace_action(process_tpl(on_zoom, context), owner),
            source: process_tpl(source, context),
            clip_circle: *clip_circle,
            zoom: process_tpl(zoom, context),
        },
        NodeType::MdiArea => NodeType::MdiArea,
        NodeType::MdiSubWindow {
            title,
            x_var,
            y_var,
            w_var,
            h_var,
            default_w,
            default_h,
        } => NodeType::MdiSubWindow {
            title: process_tpl(title, context),
            // As quatro chaves são NOMES, como `value_var` do `slider` — mas
            // interpolam do mesmo jeito que ele: um `mdisubwindow(:x = "{id}_x")`
            // dentro de um `for-each` compõe um nome de chave por janela.
            x_var: process_tpl(x_var, context),
            y_var: process_tpl(y_var, context),
            w_var: process_tpl(w_var, context),
            h_var: process_tpl(h_var, context),
            default_w: *default_w,
            default_h: *default_h,
        },
        NodeType::QrCode { content, color } => NodeType::QrCode {
            content: process_tpl(content, context),
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Svg { source, color } => NodeType::Svg {
            source: process_tpl(source, context),
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Scrollable {
            direction,
            on_end,
            end_margin,
            has_more,
            follow_end,
        } => NodeType::Scrollable {
            direction: direction.clone(),
            on_end: namespace_action(process_tpl(on_end, context), owner),
            end_margin: *end_margin,
            has_more: has_more.as_ref().map(|v| process_tpl(v, context)),
            follow_end: follow_end.as_ref().map(|v| process_tpl(v, context)),
        },
        NodeType::Checkbox {
            label,
            checked_var,
            on_toggle,
            tristate,
        } => NodeType::Checkbox {
            label: process_tpl(label, context),
            checked_var: context.chave_de_vinculo(process_tpl(checked_var, context)),
            on_toggle: namespace_action(process_tpl(on_toggle, context), owner),
            tristate: *tristate,
        },
        NodeType::Toggle {
            label,
            checked_var,
            on_toggle,
        } => NodeType::Toggle {
            label: process_tpl(label, context),
            checked_var: context.chave_de_vinculo(process_tpl(checked_var, context)),
            on_toggle: namespace_action(process_tpl(on_toggle, context), owner),
        },
        NodeType::Rule { horizontal } => NodeType::Rule {
            horizontal: *horizontal,
        },
        NodeType::ProgressBar {
            value_var,
            min,
            max,
            vertical,
            show_value,
            color,
        } => NodeType::ProgressBar {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            min: *min,
            max: *max,
            vertical: *vertical,
            show_value: *show_value,
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::DateTimeEdit {
            value_var,
            date,
            time,
            seconds,
            day_first,
            on_change,
            popup,
            today,
            min,
            max,
        } => NodeType::DateTimeEdit {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            date: *date,
            time: *time,
            seconds: *seconds,
            day_first: *day_first,
            on_change: namespace_action(process_tpl(on_change, context), owner),
            popup: *popup,
            today: process_tpl(today, context),
            min: process_tpl(min, context),
            max: process_tpl(max, context),
        },
        NodeType::Calendar {
            value_var,
            end_var,
            month_var,
            today,
            min,
            max,
            mode,
            monday_first,
            months,
            range,
            month_names,
            day_names,
            on_change,
        } => NodeType::Calendar {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            end_var: process_tpl(end_var, context),
            month_var: process_tpl(month_var, context),
            today: process_tpl(today, context),
            min: process_tpl(min, context),
            max: process_tpl(max, context),
            mode: *mode,
            monday_first: *monday_first,
            months: *months,
            range: *range,
            month_names: process_tpl(month_names, context),
            day_names: process_tpl(day_names, context),
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::Pagination {
            value_var,
            total,
            window,
            ends,
            on_change,
            dots,
        } => NodeType::Pagination {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            total: process_tpl(total, context),
            window: *window,
            ends: *ends,
            on_change: namespace_action(process_tpl(on_change, context), owner),
            dots: *dots,
        },
        NodeType::WizardNav {
            value_var,
            steps,
            titles,
            valid,
            on_finish,
            on_cancel,
            back_label,
            next_label,
            finish_label,
            cancel_label,
            show_header,
        } => NodeType::WizardNav {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            steps: process_tpl(steps, context),
            titles: process_tpl(titles, context),
            valid: process_tpl(valid, context),
            // As duas ações levam o namespace do dono, como qualquer outra: um
            // `on_finish="salvar"` dentro de um componente é `Componente::salvar`.
            on_finish: namespace_action(process_tpl(on_finish, context), owner),
            on_cancel: namespace_action(process_tpl(on_cancel, context), owner),
            back_label: process_tpl(back_label, context),
            next_label: process_tpl(next_label, context),
            finish_label: process_tpl(finish_label, context),
            cancel_label: process_tpl(cancel_label, context),
            show_header: *show_header,
        },
        NodeType::ColorWheel {
            value_var,
            size,
            on_change,
            readonly,
        } => NodeType::ColorWheel {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            size: *size,
            on_change: namespace_action(process_tpl(on_change, context), owner),
            readonly: *readonly,
        },
        NodeType::Rating {
            value_var,
            max,
            filled,
            empty,
            size,
            color,
            readonly,
            on_change,
        } => NodeType::Rating {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            max: process_tpl(max, context),
            filled: process_tpl(filled, context),
            empty: process_tpl(empty, context),
            size: *size,
            // A cor cai na classe `.gss` quando o atributo não a dá — o mesmo
            // fallback do `color` do `Button` e do `ProgressBar`.
            color: {
                let c = process_tpl(color, context);
                if c.is_empty() {
                    style.color.clone().unwrap_or_default()
                } else {
                    c
                }
            },
            readonly: *readonly,
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        // ── Onda 7 ──────────────────────────────────────────────────────────
        //
        // A `cor` das sete cai na classe `.gss` quando o atributo não a dá — o
        // mesmo fallback do `rating` logo acima, e a razão de um painel
        // inteiro poder trocar de cor por folha de estilo.
        NodeType::Dial {
            value_var,
            min,
            max,
            step,
            size,
            notches,
            color,
            show_value,
            decimals,
            readonly,
            on_change,
            on_release,
        } => NodeType::Dial {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            min: *min,
            max: *max,
            step: *step,
            size: *size,
            notches: *notches,
            color: cor_ou_classe(color),
            show_value: *show_value,
            decimals: *decimals,
            readonly: *readonly,
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_release: namespace_action(process_tpl(on_release, context), owner),
        },
        // ── Onda 9 ──────────────────────────────────────────────────────────
        //
        // A `cor` das quatro que desenham cai na classe `.gss` quando o
        // atributo não a dá — o mesmo fallback do `dial` acima. As chaves
        // passam pelo `process_tpl` porque o nome de uma chave pode vir de uma
        // prop (`sizes="{painel}"`), e as ações pelo `namespace_action` porque
        // uma ação escrita dentro de um componente pertence a ele.
        NodeType::Splitter {
            sizes_var,
            vertical,
            handle,
            min,
            max,
        } => NodeType::Splitter {
            max: process_tpl(max, context),
            sizes_var: process_tpl(sizes_var, context),
            vertical: *vertical,
            handle: *handle,
            min: *min,
        },
        NodeType::Dock {
            mode_var,
            edge,
            on_change,
            size_var,
            float_x_var,
            float_y_var,
            title,
            min,
            handle,
            float_w,
            float_h,
        } => NodeType::Dock {
            mode_var: process_tpl(mode_var, context),
            edge: edge.clone(),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            size_var: process_tpl(size_var, context),
            float_x_var: process_tpl(float_x_var, context),
            float_y_var: process_tpl(float_y_var, context),
            title: process_tpl(title, context),
            min: *min,
            handle: *handle,
            float_w: *float_w,
            float_h: *float_h,
        },
        NodeType::SwipeView {
            value_var,
            threshold,
            on_change,
        } => NodeType::SwipeView {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            threshold: *threshold,
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::RangeSlider {
            start_var,
            end_var,
            min,
            max,
            step,
            size,
            color,
            on_change,
            on_release,
            readonly,
        } => NodeType::RangeSlider {
            start_var: process_tpl(start_var, context),
            end_var: process_tpl(end_var, context),
            min: *min,
            max: *max,
            step: *step,
            size: *size,
            color: cor_ou_classe(color),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_release: namespace_action(process_tpl(on_release, context), owner),
            readonly: *readonly,
        },
        NodeType::Tumbler {
            value_var,
            items,
            visible,
            row,
            size,
            on_change,
        } => NodeType::Tumbler {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            items: process_tpl(items, context),
            visible: *visible,
            row: *row,
            size: *size,
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::DelayButton {
            text,
            action,
            delay,
            size,
            color,
        } => NodeType::DelayButton {
            text: process_tpl(text, context),
            action: namespace_action(process_tpl(action, context), owner),
            delay: *delay,
            size: *size,
            color: cor_ou_classe(color),
        },
        NodeType::RubberBand {
            items,
            selection_var,
            on_select,
            color,
        } => NodeType::RubberBand {
            items: process_tpl(items, context),
            selection_var: process_tpl(selection_var, context),
            on_select: namespace_action(process_tpl(on_select, context), owner),
            color: cor_ou_classe(color),
        },
        NodeType::Surface {
            items,
            columns,
            cell_width,
            cell_height,
            on_move,
            on_select,
            color,
        } => NodeType::Surface {
            items: context.chave_de_vinculo(process_tpl(items, context)),
            columns: process_tpl(columns, context),
            cell_width: process_tpl(cell_width, context),
            cell_height: process_tpl(cell_height, context),
            on_move: namespace_action(process_tpl(on_move, context), owner),
            on_select: namespace_action(process_tpl(on_select, context), owner),
            color: cor_ou_classe(color),
        },
        NodeType::Draggable { kind, data, label } => NodeType::Draggable {
            kind: process_tpl(kind, context),
            data: process_tpl(data, context),
            label: process_tpl(label, context),
        },
        NodeType::Dropzone {
            accepts,
            on_drop,
            color,
        } => NodeType::Dropzone {
            accepts: process_tpl(accepts, context),
            on_drop: namespace_action(process_tpl(on_drop, context), owner),
            color: cor_ou_classe(color),
        },
        NodeType::ShortcutInput {
            value_var,
            placeholder,
            on_change,
        } => NodeType::ShortcutInput {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            placeholder: process_tpl(placeholder, context),
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::OtpInput {
            value_var,
            length,
            mode,
            secure,
            size,
            on_change,
            on_complete,
        } => NodeType::OtpInput {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            length: process_tpl(length, context),
            mode: process_tpl(mode, context),
            secure: *secure,
            size: process_tpl(size, context),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_complete: namespace_action(process_tpl(on_complete, context), owner),
        },
        NodeType::Shortcut { key, action } => NodeType::Shortcut {
            key: process_tpl(key, context),
            action: namespace_action(process_tpl(action, context), owner),
        },
        NodeType::Gauge {
            value_var,
            min,
            max,
            size,
            thickness,
            start,
            sweep,
            color,
            bands,
            needle,
            show_value,
            decimals,
            unit,
            label,
        } => NodeType::Gauge {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            min: *min,
            max: *max,
            size: *size,
            thickness: *thickness,
            start: *start,
            sweep: *sweep,
            color: cor_ou_classe(color),
            // `bands` NÃO interpola: ele é ou o nome de uma chave ou um JSON
            // com chaves `{}` dentro, e passar um JSON pelo interpolador
            // transformaria `{"to":60}` numa busca por uma variável chamada
            // `"to":60`. É a mesma razão de `items` nunca interpolar.
            bands: bands.clone(),
            needle: *needle,
            show_value: *show_value,
            decimals: *decimals,
            unit: process_tpl(unit, context),
            label: process_tpl(label, context),
        },
        NodeType::LcdNumber {
            value_var,
            digits,
            size,
            color,
            decimals,
            pad_zeros,
            ghost,
        } => NodeType::LcdNumber {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            digits: *digits,
            size: *size,
            color: cor_ou_classe(color),
            decimals: *decimals,
            pad_zeros: *pad_zeros,
            ghost: *ghost,
        },
        NodeType::LineChart {
            items_var,
            series_var,
            min,
            max,
            color,
            area,
            points,
            axes,
            grid,
            thickness,
        } => NodeType::LineChart {
            items_var: process_tpl(items_var, context),
            series_var: process_tpl(series_var, context),
            min: process_tpl(min, context),
            max: process_tpl(max, context),
            color: cor_ou_classe(color),
            area: *area,
            points: *points,
            axes: *axes,
            grid: *grid,
            thickness: *thickness,
        },
        NodeType::BarChart {
            items_var,
            min,
            max,
            color,
            colorful,
            axes,
            grid,
        } => NodeType::BarChart {
            items_var: process_tpl(items_var, context),
            min: process_tpl(min, context),
            max: process_tpl(max, context),
            color: cor_ou_classe(color),
            colorful: *colorful,
            axes: *axes,
            grid: *grid,
        },
        NodeType::PieChart {
            items_var,
            size,
            donut,
            percentages,
            colors,
        } => NodeType::PieChart {
            items_var: process_tpl(items_var, context),
            size: *size,
            donut: *donut,
            percentages: *percentages,
            // Como o `bands` do `gauge`: nome de chave ou JSON, nunca
            // template.
            colors: colors.clone(),
        },
        // Onda 13: o `canvas` só empilha; cada valor de geometria de uma
        // forma interpola aqui (`cx="{x}"`, `d="{traçado}"`), como o
        // `background="{cor}"` de qualquer nó.
        NodeType::Canvas => NodeType::Canvas,
        NodeType::Shape { kind, geo } => NodeType::Shape {
            kind: *kind,
            geo: geo
                .iter()
                .map(|(k, v)| (k.clone(), process_tpl(v, context)))
                .collect(),
        },
        NodeType::MaskedInput {
            value_var,
            mask,
            placeholder,
            on_change,
        } => NodeType::MaskedInput {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            // A máscara também interpola, e o resultado volta a passar pelos
            // presets: `mask="{formato}"` com `formato="cpf"` funciona.
            mask: crate::parser::mascara_preset(&process_tpl(mask, context)),
            placeholder: process_tpl(placeholder, context),
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::Popover {
            value_var,
            placement,
            align,
            offset,
            largura,
            dismiss,
            trigger,
            on_close,
        } => NodeType::Popover {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            placement: *placement,
            align: *align,
            offset: *offset,
            largura: *largura,
            dismiss: *dismiss,
            trigger: *trigger,
            on_close: namespace_action(process_tpl(on_close, context), owner),
        },
        NodeType::Autocomplete {
            value_var,
            items_var,
            placeholder,
            min_chars,
            max_items,
            filter,
            on_change,
            on_select,
        } => NodeType::Autocomplete {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            items_var: process_tpl(items_var, context),
            placeholder: process_tpl(placeholder, context),
            min_chars: *min_chars,
            max_items: *max_items,
            filter: *filter,
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_select: namespace_action(process_tpl(on_select, context), owner),
        },
        NodeType::Grid {
            columns,
            row_spacing,
        } => NodeType::Grid {
            columns: process_tpl(columns, context),
            row_spacing: *row_spacing,
        },
        NodeType::Flow {
            row_spacing,
            item_width,
        } => NodeType::Flow {
            row_spacing: *row_spacing,
            item_width: num_template(NumAttr::ItemWidth).or(*item_width),
        },
        NodeType::TableView {
            items_var,
            columns_var,
            value_var,
            multi,
            sort_var,
            widths_var,
            header_only,
            row_height,
            on_select,
            on_sort,
            row_var,
            row_key,
            header_class,
            row_class,
            look: _,
        } => {
            let header_class = process_tpl(header_class, context);
            let row_class = process_tpl(row_class, context);
            // As classes da faixa do cabeçalho e da linha são resolvidas AQUI,
            // contra as mesmas folhas (e a mesma `@media`) que um nó comum —
            // o widget só recebe o resultado. Sem nenhuma das duas, `look`
            // fica `None` e a tabela desenha como sempre desenhou.
            let look =
                (!header_class.trim().is_empty() || !row_class.trim().is_empty()).then(|| {
                    let active = styles.active(scope);
                    let medidas = styles.medidas(context);
                    let resolve = |c: &str| resolve_classes(None, c, None, &active, medidas);
                    Box::new(crate::parser::TableLook {
                        header: resolve(&header_class),
                        row: resolve(&row_class),
                        row_hover: resolve_state_classes(None, &row_class, None, &active, medidas)
                            .hover,
                    })
                });
            NodeType::TableView {
                items_var: process_tpl(items_var, context),
                columns_var: process_tpl(columns_var, context),
                value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
                multi: *multi,
                sort_var: process_tpl(sort_var, context),
                widths_var: process_tpl(widths_var, context),
                header_only: *header_only,
                row_height: *row_height,
                on_select: namespace_action(process_tpl(on_select, context), owner),
                on_sort: namespace_action(process_tpl(on_sort, context), owner),
                row_var: process_tpl(row_var, context),
                row_key: process_tpl(row_key, context),
                header_class,
                row_class,
                look,
            }
        }
        NodeType::TableColumn {
            key,
            label,
            align,
            sort_key,
        } => NodeType::TableColumn {
            key: process_tpl(key, context),
            label: process_tpl(label, context),
            align: process_tpl(align, context),
            sort_key: process_tpl(sort_key, context),
        },
        NodeType::TreeView {
            items_var,
            value_var,
            open_var,
            indent,
            on_select,
        } => NodeType::TreeView {
            items_var: process_tpl(items_var, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            open_var: process_tpl(open_var, context),
            indent: *indent,
            on_select: namespace_action(process_tpl(on_select, context), owner),
        },
        NodeType::ColumnView {
            items_var,
            value_var,
            column_width,
            on_select,
        } => NodeType::ColumnView {
            items_var: process_tpl(items_var, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            column_width: *column_width,
            on_select: namespace_action(process_tpl(on_select, context), owner),
        },
        NodeType::Radio {
            label,
            value,
            group_var,
            on_change,
        } => NodeType::Radio {
            label: process_tpl(label, context),
            value: process_tpl(value, context),
            group_var: process_tpl(group_var, context),
            on_change: namespace_action(process_tpl(on_change, context), owner),
        },
        NodeType::Slider {
            value_var,
            on_change,
            on_release,
            min,
            max,
            step,
            step_raw,
            shift_step,
            default,
            vertical,
            color,
        } => NodeType::Slider {
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_release: on_release
                .as_ref()
                .map(|a| namespace_action(process_tpl(a, context), owner)),
            min: *min,
            max: *max,
            step: *step,
            step_raw: step_raw.clone(),
            shift_step: *shift_step,
            default: *default,
            vertical: *vertical,
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Space => NodeType::Space,
        NodeType::Spinner { color } => NodeType::Spinner {
            color: color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .filter(|c| !c.trim().is_empty())
                .or_else(|| style.color.clone()),
        },
        NodeType::Audio {
            name,
            src,
            autoplay,
            looping,
            volume,
            controls,
            on_ended,
            on_error,
        } => {
            let src = process_tpl(src, context);
            let name = process_tpl(name, context);
            let volume = process_tpl(volume, context);
            let on_ended = on_ended
                .as_ref()
                .map(|a| namespace_action(process_tpl(a, context), owner));
            let on_error = on_error
                .as_ref()
                .map(|a| namespace_action(process_tpl(a, context), owner));
            // Registrar é idempotente (mesmo `name` e `src` = no-op), então reavaliar a
            // tela a cada quadro não reabre o arquivo.
            if !src.trim().is_empty() {
                crate::audio::registra_acoes(
                    &name,
                    crate::audio::Acoes {
                        ao_terminar: on_ended.clone(),
                        ao_errar: on_error.clone(),
                    },
                );
                crate::audio::registra(
                    &name,
                    src.trim(),
                    crate::audio::Opcoes {
                        autoplay: *autoplay,
                        repetir: *looping,
                        volume: volume.trim().parse().unwrap_or(1.0),
                    },
                );
            }
            NodeType::Audio {
                name,
                src,
                autoplay: *autoplay,
                looping: *looping,
                volume,
                controls: *controls,
                on_ended,
                on_error,
            }
        }
        NodeType::Video(v) => {
            use crate::video::Campo;
            NodeType::Video(Box::new(v.mapear(|campo, s| match campo {
                Campo::Texto => process_tpl(s, context),
                Campo::Chave => context.chave_de_vinculo(process_tpl(s, context)),
                Campo::Acao => namespace_action(process_tpl(s, context), owner),
            })))
        }
        NodeType::Seekbar(s) => NodeType::Seekbar(Box::new(crate::blocos::SeekbarNode {
            position: process_tpl(&s.position, context),
            duration: process_tpl(&s.duration, context),
            buffered: process_tpl(&s.buffered, context),
            hover: context.chave_de_vinculo(process_tpl(&s.hover, context)),
            live: verdade_tpl(&s.live, context).to_string(),
            on_seek: namespace_action(process_tpl(&s.on_seek, context), owner),
            color: s
                .color
                .as_ref()
                .map(|c| process_tpl(c, context))
                .or_else(|| style.color.clone()),
        })),
        NodeType::IdleArea(i) => NodeType::IdleArea(Box::new(crate::blocos::IdleNode {
            idle: context.chave_de_vinculo(process_tpl(&i.idle, context)),
            after: process_tpl(&i.after, context),
            hold: verdade_tpl(&i.hold, context).to_string(),
            hide_cursor: (i.hide_cursor.is_empty() || verdade_tpl(&i.hide_cursor, context))
                .to_string(),
            on_idle: namespace_action(process_tpl(&i.on_idle, context), owner),
            on_active: namespace_action(process_tpl(&i.on_active, context), owner),
        })),
        NodeType::FileDrop(f) => NodeType::FileDrop(Box::new(crate::blocos::FileDropNode {
            accepts: process_tpl(&f.accepts, context),
            over: context.chave_de_vinculo(process_tpl(&f.over, context)),
            on_drop: namespace_action(process_tpl(&f.on_drop, context), owner),
        })),
        NodeType::SubtitleSample {
            text,
            subtitle_style,
        } => NodeType::SubtitleSample {
            text: process_tpl(text, context),
            subtitle_style: process_tpl(subtitle_style, context),
        },
        NodeType::Flash { value, duration } => NodeType::Flash {
            value: process_tpl(value, context),
            duration: process_tpl(duration, context),
        },
        NodeType::Reveal {
            open,
            duration,
            horizontal,
        } => NodeType::Reveal {
            // `open` guarda o VALOR (`"true"`, ou um `{var}` a interpolar), não
            // o nome de uma chave — ver o comentário da variante em `parser.rs`.
            open: verdade_tpl(open, context).to_string(),
            duration: duration
                .as_ref()
                .map(|d| process_tpl(d, context))
                .filter(|d| !d.trim().is_empty()),
            horizontal: *horizontal,
        },
        NodeType::Select {
            options,
            value_var,
            on_change,
            placeholder,
            label_field,
            value_field,
            color,
        } => NodeType::Select {
            options: process_tpl(options, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            placeholder: process_tpl(placeholder, context),
            label_field: label_field.clone(),
            value_field: value_field.clone(),
            color: fundo_proprio(color),
        },
        NodeType::ComboEdit {
            options,
            value_var,
            on_change,
            on_select,
            placeholder,
            label_field,
            value_field,
            color,
        } => NodeType::ComboEdit {
            options: process_tpl(options, context),
            value_var: context.chave_de_vinculo(process_tpl(value_var, context)),
            on_change: namespace_action(process_tpl(on_change, context), owner),
            on_select: namespace_action(process_tpl(on_select, context), owner),
            placeholder: process_tpl(placeholder, context),
            label_field: label_field.clone(),
            value_field: value_field.clone(),
            color: fundo_proprio(color),
        },
        NodeType::MenuBar => NodeType::MenuBar,
        NodeType::Menu {
            label,
            icon,
            disabled,
            items,
            variant,
            on_click,
            color,
        } => NodeType::Menu {
            color: fundo_proprio(color),
            label: process_tpl(label, context),
            icon: icon.as_ref().map(|i| process_tpl(i, context)),
            disabled: *disabled,
            items: items.as_ref().map(|i| process_tpl(i, context)),
            variant: variant
                .as_ref()
                .map(|v| process_tpl(v, context))
                .filter(|v| !v.trim().is_empty()),
            on_click: on_click
                .as_ref()
                .map(|a| namespace_action(process_tpl(a, context), owner))
                .filter(|a| !a.trim().is_empty()),
        },
        NodeType::MenuItem {
            label,
            icon,
            on_click,
            checked_var,
            disabled,
        } => NodeType::MenuItem {
            label: process_tpl(label, context),
            icon: icon.as_ref().map(|i| process_tpl(i, context)),
            on_click: on_click
                .as_ref()
                .map(|o| namespace_action(process_tpl(o, context), owner)),
            checked_var: checked_var.as_ref().map(|c| process_tpl(c, context)),
            disabled: *disabled,
        },
        NodeType::MenuSeparator => NodeType::MenuSeparator,
        NodeType::ContextMenu { items } => NodeType::ContextMenu {
            items: items.as_ref().map(|i| process_tpl(i, context)),
        },
        NodeType::Form {
            on_submit,
            on_validation_error,
            name,
            validate_on,
            error_prefix,
        } => NodeType::Form {
            on_submit: on_submit
                .as_ref()
                .map(|s| namespace_action(process_tpl(s, context), owner)),
            on_validation_error: on_validation_error
                .as_ref()
                .map(|s| namespace_action(process_tpl(s, context), owner)),
            name: name.as_ref().map(|n| process_tpl(n, context)),
            validate_on: validate_on.as_ref().map(|s| process_tpl(s, context)),
            error_prefix: error_prefix.as_ref().map(|s| process_tpl(s, context)),
        },
        // A `Fragment` carries through evaluation as-is; its children are
        // spliced into the parent by `expand_children` (below), so it stays
        // transparent instead of collapsing into a `Container` box.
        NodeType::Fragment => NodeType::Fragment,
        // Um `slot` só vira conteúdo dentro da expansão de um componente
        // (tratado no topo de `eval_owned`). Chegar aqui significa `slot`
        // escrito fora de um componente: vira `Fragment`, ou seja, some e
        // deixa no lugar o próprio conteúdo de reserva que ele embrulha.
        NodeType::Slot { .. } => NodeType::Fragment,
        NodeType::Include { .. }
        | NodeType::Component { .. }
        | NodeType::Render { .. }
        | NodeType::Import { .. }
        | NodeType::ForEach { .. }
        | NodeType::If { .. }
        | NodeType::Else
        | NodeType::ElseIf { .. }
        | NodeType::Link { .. }
        | NodeType::Style { .. }
        | NodeType::Screen(_)
        | NodeType::ComponentRoot
        | NodeType::Define { .. }
        | NodeType::DialogDef(_)
        | NodeType::Resources
        | NodeType::Props(_)
        | NodeType::ViewModel { .. }
        | NodeType::Computed { .. }
        | NodeType::Prop
        | NodeType::App(_)
        | NodeType::Tray(_) => NodeType::Container,
    };
    // Parte A do plano responsivo: o `.gss` rearranja a MESMA árvore. O
    // inline vence a folha, então só troca quando o markup não cravou a prop.
    if !node.direction_inline
        && let Some(direction) = style.direction
        && matches!(kind_eval, NodeType::Row | NodeType::Column)
    {
        kind_eval = match direction {
            crate::stylesheet::Direction::Row => NodeType::Row,
            crate::stylesheet::Direction::Column => NodeType::Column,
        };
    }
    if !node.columns_inline
        && let Some(columns) = style.columns
        && let NodeType::Grid {
            columns: atual,
            row_spacing,
        } = kind_eval
    {
        let _ = atual;
        kind_eval = NodeType::Grid {
            columns: columns.to_string(),
            row_spacing,
        };
    }
    // Ações de evento do app passam pelo mesmo roteamento de dono das ações
    // de widget: `on_app_event` num componente pertence ao componente.
    let on_app_event = node
        .on_app_event
        .as_deref()
        .map(|a| namespace_action(process_tpl(a, context), owner));

    // For each style field, the node's inline attribute wins; a `class` value
    // (if any) fills in only where the inline attribute is absent — or onde ele
    // resolveu para **vazio**, que é o caso de um `background="{bg}"` cuja prop
    // não veio.
    //
    // O `filter` é o que torna a injeção de classe num builtin utilizável. Sem
    // ele, um template que escreve `background="{bg}"` para aceitar a prop
    // apagava a classe mesmo quando `bg` não existia: o campo ficava `Some("")`
    // e o `or_else` nem era consultado — o widget saía sem fundo nenhum, e uma
    // classe injetada nunca pintava nada. Vazio não é um valor para nenhum
    // destes campos (largura, cor, padding, alinhamento…), então tratá-lo como
    // ausência não perde nada e devolve a escada documentada: templado →
    // inline → classe.
    let resolve = |inline: Option<&str>, class: &Option<String>| -> Option<String> {
        inline
            .map(|s| process_tpl(s, context))
            .filter(|s| !s.trim().is_empty())
            .or_else(|| class.clone())
    };

    let width_eval = resolve(node.width.as_deref(), &style.width);
    let height_eval = resolve(node.height.as_deref(), &style.height);
    let padding_eval = match node.area_segura {
        Some(lados) => Some(crate::safearea::current().padding(lados)),
        None => resolve(node.padding.as_deref(), &style.padding),
    };
    let align_x_eval = resolve(node.align_x(), &style.align_x);
    let align_y_eval = resolve(node.align_y(), &style.align_y);
    // No modo CSS, o fundo de `button`/`select`/`comboedit`/`menu` é pintado
    // pelo próprio widget (ver `fundo_proprio`), não pelo embrulho genérico.
    let background_eval = if css_proprio {
        None
    } else {
        resolve(node.background.as_deref(), &style.background)
    };
    let border_color_eval = resolve(node.border_color(), &style.border_color);
    let spacing_eval = num_template(NumAttr::Spacing)
        .or(node.spacing)
        .or(style.spacing);
    let border_radius_templado = num_template(NumAttr::BorderRadius);
    // Os cantos andam com o raio que venceu: o inline (templado ou literal)
    // leva os cantos inline; senão vale a classe, com os cantos dela.
    let border_radius_corners_eval = if border_radius_templado.is_some() {
        None
    } else if node.border_radius.is_some() {
        node.border_radius_corners()
    } else {
        style.border_radius_corners
    };
    let border_radius_eval = border_radius_templado
        .or(node.border_radius)
        .or(style.border_radius);
    let border_width_eval = num_template(NumAttr::BorderWidth)
        .or(node.border_width)
        .or(style.border_width);
    let font_eval = resolve(node.font(), &style.font);
    let gradient_eval = resolve(node.gradient(), &style.gradient);
    let text_align_eval = resolve(node.text_align(), &style.text_align);
    // `on_press` is behavior, not a style field; interpolate it directly so
    // actions like `onPress="window:{cmd}"` can bind context values.
    // Leva o dono de quem a escreveu, como o `on_click`: sem ele, a ação de um
    // componente ia para a tela de fora e sumia.
    let on_press_eval = node
        .on_press()
        .map(|s| namespace_action(process_tpl(s, context), owner));
    let on_double_click_eval = node
        .on_double_click()
        .map(|s| namespace_action(process_tpl(s, context), owner));
    let cursor_eval = resolve(node.cursor(), &style.cursor);
    // No modo CSS, o `color` inline de um `button` (& cia.) é o do rótulo.
    let text_color_eval = if css_proprio && node.text_color().is_none() {
        let inline = match &node.kind {
            NodeType::Button { color, .. }
            | NodeType::Select { color, .. }
            | NodeType::ComboEdit { color, .. }
            | NodeType::Menu { color, .. } => color.as_deref(),
            _ => None,
        };
        resolve(inline, &style.text_color)
    } else {
        resolve(node.text_color(), &style.text_color)
    };
    // `x`/`y`/`anchor` (Onda 11, habilitador A): dado, não estilo — sem
    // equivalente `.classe { }`, interpolados direto como `on_press`/`tooltip`.
    let pin_x_eval = node.pin_x().map(|s| process_tpl(s, context));
    let pin_y_eval = node.pin_y().map(|s| process_tpl(s, context));
    let anchor_eval = node.anchor().map(|s| process_tpl(s, context));
    // `tooltip` é conteúdo, não estilo (sem equivalente `.classe { }`, como
    // `on_press`) — interpolado direto pra suportar `tooltip="{var}"`.
    let tooltip_eval = node.tooltip().map(|s| process_tpl(s, context));
    let tooltip_position_eval = node.tooltip_position().map(str::to_string);
    let tooltip_delay_eval = node.tooltip_delay().map(|s| process_tpl(s, context));
    let whats_this_eval = node.whats_this().map(|s| process_tpl(s, context));
    let role_eval = node.role().map(str::to_string);
    let aria_label_eval = node.aria_label().map(|s| process_tpl(s, context));
    let aria_hidden_eval = node.aria_hidden();
    let max_width_eval = num_template(NumAttr::MaxWidth)
        .or(node.max_width)
        .or(style.max_width);
    let max_height_eval = num_template(NumAttr::MaxHeight)
        .or(node.max_height)
        .or(style.max_height);
    // `hidden` resolvido: o inline vence a classe/`@media` (mesma precedência
    // dos demais campos), e um `hidden="{chave}"` vence os dois — é o mais
    // específico que o autor pôde escrever. Consumido em `widget::render_node`
    // (pulado no layout).
    let hidden_eval = bool_template(BoolAttr::Hidden)
        .or(node.hidden)
        .or(style.hidden);
    // `disabled` só existe como atributo inline (sem equivalente `.classe { }`),
    // carregado direto, como `drag_handle` — mas também aceita placeholder.
    let disabled_eval = bool_template(BoolAttr::Disabled).or(node.disabled);
    // Botão ocupado automático (`app(busy_buttons = true)`): o `on_click` cujo
    // handler está rodando desabilita o botão, sem `disabled = @busy_x` à mão.
    let disabled_eval = match ocupado(node, context, owner) {
        Some(true) => Some(true),
        _ => disabled_eval,
    };
    // Evaluate children recursively. ForEach/if/else/Import are structural:
    // they are expanded or dropped rather than rendered directly.
    let mut children_eval = Vec::new();
    // Este nó é o pai dos filhos que vêm a seguir (ver
    // [`StyleContext::ancestors`]). Desempilhado logo depois, com erro ou sem.
    if let Some(el) = subject {
        styles.ancestors.borrow_mut().push(el);
    }
    // Daqui para dentro, o `@container` é este nó. Ele mesmo responde ao de fora: um
    // container que muda com o próprio tamanho não teria onde parar.
    let instancia = (style.container == Some(true) && !styles.container.vazias())
        .then(|| mix(context.ident, node.node_id));
    let de_fora = container_atual();
    if instancia.is_some() {
        CONTAINER.with(|c| c.set(instancia));
    }
    let filhos = if matches!(kind_eval, NodeType::TableView { .. })
        && node
            .children
            .iter()
            .any(|c| matches!(c.kind, NodeType::TableColumn { .. }))
    {
        expand_table(
            node,
            &kind_eval,
            context,
            templates,
            styles,
            scope,
            owner,
            slot,
            cache,
            &mut children_eval,
        )
    } else {
        expand_children(
            &node.children,
            context,
            templates,
            styles,
            scope,
            owner,
            &mut children_eval,
            // Um `slot` a qualquer profundidade do template do componente ainda
            // recebe o conteúdo do uso: `ColumnRowslot</Row>`.
            slot,
            cache,
        )
    };
    CONTAINER.with(|c| c.set(de_fora));
    if styles.has_complex_rules {
        styles.ancestors.borrow_mut().pop();
    }
    filhos?;

    // A `Form` hydrates every `formControl`-bound descendant (at any depth,
    // through nested Rows/Columns) with the shared scope, its evaluated
    // `onSubmit`/`onValidationError` actions, the error prefix and validate-on
    // mode, and — per control, in document order — the name of the next one,
    // mirroring how a reorderable for-each hydrates its `dragHandle` (see
    // `hydrate_drag_item` below). Submit/reset `button`s get the same form
    // context (minus the per-control bits) so a click knows which form it fires.
    if let NodeType::Form {
        on_submit,
        on_validation_error,
        name,
        validate_on,
        error_prefix,
    } = &kind_eval
    {
        let form_scope = format!("{}::{}", owner.unwrap_or(""), name.as_deref().unwrap_or(""));
        let submit_action = on_submit.clone().unwrap_or_default();
        let error_action = on_validation_error.clone().unwrap_or_default();
        let prefix = match error_prefix.as_deref() {
            Some(p) if !p.is_empty() => p.to_string(),
            _ => "erro_".to_string(),
        };
        let validate_on = match validate_on.as_deref() {
            Some("change") => "change".to_string(),
            _ => "submit".to_string(),
        };
        let mut order = Vec::new();
        collect_form_control_names(&children_eval, &mut order);
        hydrate_form_controls(
            &mut children_eval,
            &order,
            &form_scope,
            &submit_action,
            &error_action,
            &prefix,
            &validate_on,
            context,
        );
    }

    // Só o runner de testes liga isto (ver `manter_identidade`): reinterpola a
    // classe para devolvê-la no nó avaliado.
    let identidade = MANTER_IDENTIDADE.with(|m| m.get()).then(|| {
        node.class
            .as_deref()
            .map(|c| process_tpl(c, context))
            .unwrap_or_default()
    });
    let mut saida = UiNode {
        node_id: node.node_id,
        kind: kind_eval,
        children: children_eval.into(),
        // Numeric templates are resolved into the f32 fields below; nothing left.
        numeric_templates: Vec::new(),
        // Idem para os booleanos: já viraram `hidden_eval`/`disabled_eval`.
        bool_templates: Vec::new(),
        width: width_eval,
        height: height_eval,
        padding: padding_eval,
        spacing: spacing_eval,
        virtualize: num_template(NumAttr::Virtualize).or(node.virtualize),
        background: background_eval,
        border_radius: border_radius_eval,
        border_width: border_width_eval,
        // Classes and id are fully resolved into the fields above; nothing to
        // carry on — a menos que o runner de testes peça (`manter_identidade`),
        // para `tela:find` poder achar o nó por elas.
        class: identidade
            .as_ref()
            .and_then(|c| (!c.trim().is_empty()).then(|| c.clone())),
        // O `id` fica: é por ele que a tela cheia de um nó só o acha.
        id: node.id.as_deref().map(|i| process_tpl(i, context)),
        max_width: max_width_eval,
        max_height: max_height_eval,
        hidden: hidden_eval,
        invisivel: style.visibility_hidden == Some(true),
        disabled: disabled_eval,
        direction_inline: false,
        columns_inline: false,
        on_app_event,
        if_empty: false,
        if_not_empty: false,
        is_else: false,
        // `drag_handle` is a static marker (no template to resolve); carried
        // through unevaluated so a reorderable item's handle survives eval.
        drag_handle: node.drag_handle,
        area_segura: node.area_segura,
        look: crate::parser::caixa(crate::parser::Look {
            align_x: align_x_eval,
            align_y: align_y_eval,
            border_color: border_color_eval,
            font: font_eval,
            gradient: gradient_eval,
            text_align: text_align_eval,
            text_color: text_color_eval,
            // Só o `Button` e o `TextInput` leem: o tipo deles não tem
            // `size`/`bold`, então o `.gss` chega ao rótulo/texto por aqui.
            text_size: if matches!(
                node.kind,
                NodeType::Button { .. } | NodeType::TextInput { .. }
            ) {
                node.text_size().or(style.size)
            } else {
                None
            },
            text_bold: if matches!(
                node.kind,
                NodeType::Button { .. } | NodeType::TextInput { .. }
            ) {
                node.text_bold().or(style.bold)
            } else {
                None
            },
            pin_x: pin_x_eval,
            pin_y: pin_y_eval,
            anchor: anchor_eval,
            // A diretiva de destino é consumida na fronteira do componente, ao
            // repartir o conteúdo do uso (a partição roda sobre os filhos
            // **crus** e limpa a etiqueta antes de avaliá-los), então nada do
            // que era destino de slot chega aqui ainda etiquetado.
            //
            // O que sobra — e por isso a etiqueta atravessa a avaliação desde a
            // Onda 5 — é o `slot` escrito num filho de uma **primitiva**, que
            // não tem fronteira de componente para consumi-lo. É como o
            // `popover` separa o gatilho do painel:
            //
            // ```xml
            // popover(:value = menu)
            //     <button slot="anchor" text="Antônio ▾" … />
            //     column(class = painel) …
            //
            // ```
            slot_name: node.slot_name().map(|d| {
                if d.contains('{') {
                    process_tpl(d, context)
                } else {
                    d.to_string()
                }
            }),
            border_radius_corners: border_radius_corners_eval,
            transition: style.transition.clone(),
            font_weight: style.font_weight,
            italic: style.font_style.as_deref() == Some("italic")
                || style.font_style.as_deref() == Some("oblique"),
            line_height: style.line_height.clone(),
            box_shadow: style.box_shadow.clone(),
        }),
        interact: crate::parser::caixa(crate::parser::Interact {
            on_press: on_press_eval,
            on_double_click: on_double_click_eval,
            cursor: cursor_eval,
            tooltip: tooltip_eval,
            tooltip_position: tooltip_position_eval,
            tooltip_delay: tooltip_delay_eval,
            whats_this: whats_this_eval,
            role: role_eval,
            aria_label: aria_label_eval,
            aria_hidden: aria_hidden_eval,
            busy: node.busy_attr().map(|b| process_tpl(b, context)),
        }),
        // Os overlays por pseudo-estado são os do estilo guardado, divididos entre todos
        // os nós iguais.
        pseudo: resolvido.as_ref().and_then(|r| r.estados.clone()),
        // As diretivas de fluxo são consumidas pela própria avaliação — o que
        // sai daqui já é o resultado delas, nunca a condição.
        cond: None,
        // Hydrated (if at all) by the *parent* for-each's expansion, onto this
        // very node, before it reached this call — carried through as-is
        // (nothing here to interpolate; identities are already resolved).
        // `on_reorder`/`reorder_key` are only meaningful on a for-each node,
        // consumed (and interpolated) directly by `expand_children`'s for-each
        // handling below — nothing to carry on past evaluation.
        drag: crate::parser::caixa(crate::parser::Drag {
            on_reorder: None,
            reorder_key: None,
            drag_list: node.drag_list().map(str::to_string),
            drag_item_key: node.drag_item_key().map(str::to_string),
            drag_order: node.drag_order().map(<[String]>::to_vec),
            drag_on_reorder: node.drag_on_reorder().map(str::to_string),
            drag_reorder_key: node.drag_reorder_key().map(str::to_string),
            item_key: node.item_key().map(str::to_string),
            hover_key: hover_key.clone(),
            active_key: active_key.clone(),
            container: instancia.map(|id| crate::container::Marca {
                id: format!("{id:x}").into(),
                regras: std::sync::Arc::clone(&styles.container),
            }),
        }),
        form: crate::parser::caixa(crate::parser::FormBits {
            form_control: node.form_control().map(|s| process_tpl(s, context)),
            // `rules`/`msg`/`pattern` are authored in the markup and interpolated
            // here — a builtin forwards its props into these attributes
            // (`SpinBox`'s inner `TextInput(rules = "{rules|}")`), and a hand
            // written `minlen:{n}` is legal too. `{rules|}` with no prop
            // collapses to `""`, which `parse_rules` treats as "no rules".
            rules: node.rules().map(|s| process_tpl(s, context)),
            msg: node.form_msg().map(|s| process_tpl(s, context)),
            pattern: node.form_pattern().map(|s| process_tpl(s, context)),
            // Hydrated (if at all) by the enclosing `Form`'s post-pass above,
            // on this very (already evaluated) node — carried through as a
            // default of `None`/`false` here, same as the drag_* fields are for
            // a plain for-each item.
            form_scope: node.form_scope().map(str::to_string),
            form_submit_action: node.form_submit_action().map(str::to_string),
            form_next_focus: node.form_next_focus().map(str::to_string),
            form_error_action: node.form_error_action().map(str::to_string),
            form_error_prefix: node.form_error_prefix().map(str::to_string),
            form_validate_on: node.form_validate_on().map(str::to_string),
            form_invalid: node.form_invalid(),
        }),
    };
    if let Some(o) = style.opacity {
        aplica_opacidade(&mut saida, o);
    }
    Ok(saida)
}

/// `opacity` do `.gss`: multiplica o alfa das cores do **próprio** nó — fundo, borda,
/// texto e a `color` do tipo (rótulo de `text`, fundo de `button`). Os filhos não
/// entram: o `iced` não compõe um grupo com opacidade, então ela vale onde o nó pinta
/// algo. Um gradiente não é alterado.
fn aplica_opacidade(n: &mut UiNode, o: f32) {
    let o = o.clamp(0.0, 1.0);
    if (o - 1.0).abs() < f32::EPSILON {
        return;
    }
    let escala = |c: &str| -> Option<String> {
        let cor = crate::widget::parse_hex_color(c)?;
        let a = (cor.a * o * 255.0).round().clamp(0.0, 255.0) as u8;
        Some(format!(
            "#{:02X}{:02X}{:02X}{a:02X}",
            (cor.r * 255.0).round() as u8,
            (cor.g * 255.0).round() as u8,
            (cor.b * 255.0).round() as u8
        ))
    };
    if let Some(c) = n.background.as_deref().and_then(escala) {
        n.background = Some(c);
    }
    if let Some(c) = n.border_color().and_then(escala) {
        n.set_border_color(Some(c));
    }
    if let Some(c) = n.text_color().and_then(escala) {
        n.set_text_color(Some(c));
    }
    match &mut n.kind {
        NodeType::Text { color, .. }
        | NodeType::Prose { color, .. }
        | NodeType::Button { color, .. } => {
            if let Some(c) = color.as_deref().and_then(escala) {
                *color = Some(c);
            }
        }
        _ => {}
    }
}

/// Collects the `form_control` name of every node across `nodes` (a `Form`'s
/// already-evaluated subtree) in document order — the tab/Enter order used to
/// find each control's "next" one.
fn collect_form_control_names(nodes: &[UiNode], out: &mut Vec<String>) {
    for node in nodes {
        if let Some(name) = node.form_control() {
            out.push(name.to_string());
        }
        collect_form_control_names(&node.children, out);
    }
}

/// Hydrates every `form_control`-bound node across `nodes` with the enclosing
/// `Form`'s `scope` (used to build a stable focus id), its evaluated
/// `on_submit`/`on_validation_error` actions, the error-key prefix and
/// validate-on mode, plus the name of the next control in `order` (`None` on
/// the last one). A control whose `{prefix}{name}` context key is already
/// non-empty is marked `form_invalid` so `:invalid` styling shows on the next
/// frame. Submit/reset `button`s get the form context too (no per-control
/// bits) so a click can find its form.
#[allow(clippy::too_many_arguments)]
fn hydrate_form_controls(
    nodes: &mut [UiNode],
    order: &[String],
    scope: &str,
    on_submit: &str,
    on_error: &str,
    prefix: &str,
    validate_on: &str,
    context: &EvalCtx,
) {
    for node in nodes.iter_mut() {
        if let Some(name) = node.form_control() {
            let name = name.to_string();
            let next = order
                .iter()
                .position(|n| *n == name)
                .and_then(|i| order.get(i + 1))
                .cloned();
            let invalid = context
                .get(&format!("{prefix}{name}"))
                .map(|v| !v.is_empty())
                .unwrap_or(false);
            node.set_form_scope(Some(scope.to_string()));
            node.set_form_submit_action(Some(on_submit.to_string()));
            node.set_form_next_focus(next);
            node.set_form_error_action(Some(on_error.to_string()));
            node.set_form_error_prefix(Some(prefix.to_string()));
            node.set_form_validate_on(Some(validate_on.to_string()));
            node.set_form_invalid(invalid);
        } else if !on_submit.is_empty()
            && matches!(
                &node.kind,
                NodeType::TextInput { .. } | NodeType::MaskedInput { .. }
            )
        {
            // Campo sem `form_control` (ligado por `::value`, como num
            // ViewModel): Enter também envia o formulário. Sem o "próximo
            // campo" nem o `:invalid`, que dependem do nome do controle.
            node.set_form_scope(Some(scope.to_string()));
            node.set_form_submit_action(Some(on_submit.to_string()));
            node.set_form_error_action(Some(on_error.to_string()));
            node.set_form_error_prefix(Some(prefix.to_string()));
        } else if matches!(
            &node.kind,
            NodeType::Button {
                button_type: Some(_),
                ..
            }
        ) {
            node.set_form_scope(Some(scope.to_string()));
            node.set_form_submit_action(Some(on_submit.to_string()));
            node.set_form_error_action(Some(on_error.to_string()));
            node.set_form_error_prefix(Some(prefix.to_string()));
        }
        hydrate_form_controls(
            node.children.to_mut(),
            order,
            scope,
            on_submit,
            on_error,
            prefix,
            validate_on,
            context,
        );
    }
}

/// Frente 5: o nó (ou os nós) de um item de `each` com `key` levam a identidade
/// do item — é o que deixa a coluna em volta ser um `keyed_column`. Com mais de
/// um nó por item, cada um ganha um sufixo de posição dentro do item.
fn marca_chave_de_item(nodes: &mut [UiNode], chave: Option<&str>) {
    let Some(chave) = chave else { return };
    let varios = nodes.len() > 1;
    for (i, n) in nodes.iter_mut().enumerate() {
        n.set_item_key(Some(if varios {
            format!("{chave}#{i}")
        } else {
            chave.to_string()
        }));
    }
}

fn hydrate_drag_item(
    nodes: &mut [UiNode],
    list: &str,
    key: &str,
    order: &[String],
    on_reorder: &str,
    reorder_key: &str,
) {
    for node in nodes.iter_mut() {
        node.set_drag_list(Some(list.to_string()));
        node.set_drag_item_key(Some(key.to_string()));
    }
    // Hydrate EVERY `dragHandle` in the item body, not just the first. An item
    // whose body branches on a directive — e.g. `if {e.__dragging} { …handle… }
    // else { …handle… }` — defines the handle once per branch. Only one branch
    // renders per item, and it may not be the first one found; stopping at the
    // first match (the old `find_handle` + `break`) left the *rendered* branch's
    // handle without drag metadata, so `DragStart` fired with no order and the
    // reorder silently did nothing.
    fn hydrate_handles(
        node: &mut UiNode,
        list: &str,
        key: &str,
        order: &[String],
        on_reorder: &str,
        reorder_key: &str,
    ) {
        if node.drag_handle {
            node.set_drag_list(Some(list.to_string()));
            node.set_drag_item_key(Some(key.to_string()));
            node.set_drag_reorder_key(Some(reorder_key.to_string()));
            node.set_drag_order(Some(order.to_vec()));
            node.set_drag_on_reorder(Some(on_reorder.to_string()));
        }
        for c in node.children.to_mut().iter_mut() {
            hydrate_handles(c, list, key, order, on_reorder, reorder_key);
        }
    }
    for node in nodes.iter_mut() {
        hydrate_handles(node, list, key, order, on_reorder, reorder_key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- normalize_bare_directives ---------------------------------------

    /// `else` sem valor vira `else=""` — o mecanismo que
    /// deixa `text(else)` valer como XML.
    #[test]
    fn normalize_bare_directives_reescreve_else_sem_valor() {
        assert_eq!(
            normalize_bare_directives(r#"<text else>D</Text>"#),
            r#"<text else="">D</Text>"#
        );
    }

    /// Regressão: um atributo mais longo que só COMEÇA com "else"
    /// (`else-if`) não pode ser confundido com o `else` desacompanhado —
    /// virava `else=""-if="…"`, XML inválido ("expected a whitespace not
    /// '-'"). Achado ao implementar `else-if` (Fase 1, item 2 do plano de
    /// convergência de templates do rustploy).
    #[test]
    fn normalize_bare_directives_nao_mexe_em_else_if() {
        let input = r#"<text else_if="{x}" equals="b">B</Text>"#;
        assert_eq!(normalize_bare_directives(input), input);
    }

    /// `else=""` já explícito (com valor) passa direto, sem virar
    /// `else=""=""`.
    #[test]
    fn normalize_bare_directives_nao_mexe_em_else_com_valor_ja_presente() {
        let input = r#"<text else="">D</Text>"#;
        assert_eq!(normalize_bare_directives(input), input);
    }

    /// `empty`/`not_empty` sem valor viram `empty=""`/`not_empty=""` — o
    /// mesmo mecanismo do `else`, generalizado (Fase 1, item 4 do plano de
    /// convergência de templates do rustploy).
    #[test]
    fn normalize_bare_directives_reescreve_empty_e_not_empty_sem_valor() {
        assert_eq!(
            normalize_bare_directives(r#"<text if="{proj_secrets}" empty>vazio</Text>"#),
            r#"<text if="{proj_secrets}" empty="">vazio</Text>"#
        );
        assert_eq!(
            normalize_bare_directives(r#"<text if="{proj_secrets}" not_empty>tem</Text>"#),
            r#"<text if="{proj_secrets}" not_empty="">tem</Text>"#
        );
    }

    /// Regressão do mesmo tipo do `else-if`: `not_empty` embute a palavra
    /// `empty` no meio (`not_€mpty`) — o scanner passa por ela caractere a
    /// caractere e não pode confundir esse `empty` interno (precedido por
    /// `_`, não espaço) com um atributo `empty` desacompanhado de verdade.
    #[test]
    fn normalize_bare_directives_nao_confunde_empty_dentro_de_not_empty() {
        let input = r#"<text if="{x}" not_empty>A</Text>"#;
        assert_eq!(
            normalize_bare_directives(input),
            r#"<text if="{x}" not_empty="">A</Text>"#
        );
    }

    #[test]
    fn script_lang_so_aceita_luau() {
        let com = |lang: &str| format!(r#"<screen><script lang="{lang}">x</script></screen>"#);
        assert!(script_lang_suportada("<screen><script>x</script></screen>").is_ok());
        assert!(script_lang_suportada(&com("lua")).is_ok());
        assert!(script_lang_suportada(&com("Luau")).is_ok());
        let e = script_lang_suportada(&com("python")).unwrap_err();
        assert!(e.contains("python") && e.contains("só Luau"), "{e}");
    }

    #[test]
    fn json_array_is_empty_cobre_lista_vazia_cheia_e_json_invalido() {
        assert!(json_array_is_empty("[]"));
        assert!(!json_array_is_empty(r#"[{"name":"x"}]"#));
        // Chave ainda não populada / JSON malformado: "sem lista" também
        // conta como vazio — é a leitura honesta do estado, não um erro.
        assert!(json_array_is_empty(""));
        assert!(json_array_is_empty("not json"));
        assert!(json_array_is_empty("{}")); // objeto, não array
    }

    #[test]
    fn namespace_action_prefixes_component_actions() {
        assert_eq!(
            namespace_action("connect".to_string(), Some("Login")),
            "Login::connect"
        );
    }

    #[test]
    fn namespace_action_leaves_top_level_actions_untouched() {
        assert_eq!(namespace_action("connect".to_string(), None), "connect");
    }

    #[test]
    fn namespace_action_keeps_an_action_that_already_has_an_owner() {
        // A prop de ação chega ao widget já com o dono de quem a escreveu; o widget
        // que a repassa (`@on_click`) não vira um segundo dono.
        assert_eq!(
            namespace_action("Servico::deploy".to_string(), Some("roundbutton")),
            "Servico::deploy"
        );
        assert_eq!(
            namespace_action("Cartao@@3f2a::bater".to_string(), Some("chip")),
            "Cartao@@3f2a::bater"
        );
        // `::` dentro de um argumento não é dono.
        assert_eq!(
            namespace_action(r#"abrir("a::b")"#.to_string(), Some("Login")),
            r#"Login::abrir("a::b")"#
        );
    }

    #[test]
    fn namespace_action_never_namespaces_builtin_prefixes() {
        // Built-ins (`clipboard:`/`open:`/`window:`) são globais e resolvidos por
        // `GlacierUI::dispatch` via `strip_prefix` — se um componente importado os
        // namespaceasse (ex.: `ServiceDetail::clipboard:foo`), o strip falharia e o
        // clipboard/open/window nunca dispararia. Trava essa regressão.
        for action in ["clipboard:svc_external_url", "open:my_url", "window:close"] {
            assert_eq!(
                namespace_action(action.to_string(), Some("ServiceDetail")),
                action,
                "ação built-in não pode ser namespaceada"
            );
        }
    }

    // --- Seletor de tag (builtin + componente), fim-a-fim pelo eval ------------

    fn parse(xml: &str) -> UiNode {
        UiNode::parse_xml(xml).unwrap()
    }

    /// Avalia `xml` com `sheet` como sheet global e um mapa de componentes.
    fn eval_with(xml: &str, gss: &str, templates: &HashMap<String, UiNode>) -> UiNode {
        let global = vec![StyleSheet::parse(gss).unwrap()];
        let by_component: HashMap<String, Vec<StyleSheet>> = HashMap::default();
        let styles = StyleContext {
            global: &global,
            by_component: &by_component,
            viewport: None,
            has_tag_rules: global.iter().any(|s| s.has_tag_rules()),
            has_complex_rules: global.iter().any(|s| s.has_complex_rules()),
            has_structural: global.iter().any(|s| s.has_structural()),
            hover_ancestral: global.iter().flat_map(|s| s.compostos_de_hover()).collect(),
            posicao: Default::default(),
            posicao_fixa: Default::default(),
            ancestors: Default::default(),
            pending_root: Default::default(),
            arrasto: Default::default(),
            container: Default::default(),
        };
        evaluate_node(
            &parse(xml),
            &crate::ContextMap::default(),
            templates,
            &styles,
            None,
        )
        .unwrap()
    }

    /// Frente 5: `.cartao:hover .titulo` — o cartão tem o ponteiro rastreado, e o
    /// título só recolore com o estado gravado no contexto.
    #[test]
    fn hover_em_ancestral_recolore_o_descendente() {
        let global = vec![StyleSheet::parse(".cartao:hover .titulo { color: #ff0000; }").unwrap()];
        let by_component: HashMap<String, Vec<StyleSheet>> = HashMap::default();
        let styles = || StyleContext {
            global: &global,
            by_component: &by_component,
            viewport: None,
            has_tag_rules: false,
            has_complex_rules: true,
            has_structural: false,
            hover_ancestral: global.iter().flat_map(|s| s.compostos_de_hover()).collect(),
            posicao: Default::default(),
            posicao_fixa: Default::default(),
            ancestors: Default::default(),
            pending_root: Default::default(),
            arrasto: Default::default(),
            container: Default::default(),
        };
        assert_eq!(styles().hover_ancestral.len(), 1);
        let xml = parse(r#"<column class="cartao"><text class="titulo" content="t"/></column>"#);
        let templates = HashMap::default();
        let cor = |n: &UiNode| {
            let d = format!("{:?}", n.children[0]);
            d.contains("ff0000").then_some(())
        };

        let fora = evaluate_node(
            &xml,
            &crate::ContextMap::default(),
            &templates,
            &styles(),
            None,
        )
        .unwrap();
        let chave = fora.hover_key().expect("o cartão é rastreado").to_string();
        assert!(
            fora.children[0].hover_key().is_none(),
            "o título não precisa"
        );
        assert_eq!(cor(&fora), None);

        let mut ctx: ContextMap = crate::ContextMap::default();
        ctx.insert(chave, "true".into());
        let dentro = evaluate_node(&xml, &ctx, &templates, &styles(), None).unwrap();
        assert!(cor(&dentro).is_some(), "{:?}", dentro.children[0]);
    }

    /// `.cartao:active .titulo` — o cartão tem o botão rastreado (só ele, e só o
    /// `:active`: sem `:hover` no `.gss`, nada de `__hover`).
    #[test]
    fn active_em_ancestral_recolore_o_descendente() {
        let global = vec![StyleSheet::parse(".cartao:active .titulo { color: #ff0000; }").unwrap()];
        let by_component: HashMap<String, Vec<StyleSheet>> = HashMap::default();
        let styles = || StyleContext {
            global: &global,
            by_component: &by_component,
            viewport: None,
            has_tag_rules: false,
            has_complex_rules: true,
            has_structural: false,
            hover_ancestral: global.iter().flat_map(|s| s.compostos_de_hover()).collect(),
            posicao: Default::default(),
            posicao_fixa: Default::default(),
            ancestors: Default::default(),
            pending_root: Default::default(),
            arrasto: Default::default(),
            container: Default::default(),
        };
        let xml = parse(r#"<column class="cartao"><text class="titulo" content="t"/></column>"#);
        let templates = HashMap::default();
        let cor = |n: &UiNode| format!("{:?}", n.children[0]).contains("ff0000");

        let solto = evaluate_node(
            &xml,
            &crate::ContextMap::default(),
            &templates,
            &styles(),
            None,
        )
        .unwrap();
        assert!(solto.hover_key().is_none(), "só `:active` no .gss");
        let chave = solto
            .active_key()
            .expect("o cartão é rastreado")
            .to_string();
        assert!(chave.starts_with("__active."), "{chave}");
        assert!(solto.children[0].active_key().is_none());
        assert!(!cor(&solto));

        let mut ctx: ContextMap = crate::ContextMap::default();
        ctx.insert(chave, "true".into());
        let apertado = evaluate_node(&xml, &ctx, &templates, &styles(), None).unwrap();
        assert!(cor(&apertado), "{:?}", apertado.children[0]);
    }

    /// Avalia `node` contra `ctx`, sem stylesheet nenhum.
    fn eval_ctx(node: &UiNode, ctx: &ContextMap) -> UiNode {
        let global: Vec<StyleSheet> = Vec::new();
        let by_component: HashMap<String, Vec<StyleSheet>> = HashMap::default();
        let styles = StyleContext {
            global: &global,
            by_component: &by_component,
            viewport: None,
            has_tag_rules: false,
            has_complex_rules: false,
            has_structural: false,
            hover_ancestral: Vec::new(),
            posicao: Default::default(),
            posicao_fixa: Default::default(),
            ancestors: Default::default(),
            pending_root: Default::default(),
            arrasto: Default::default(),
            container: Default::default(),
        };
        evaluate_node(node, ctx, &HashMap::default(), &styles, None).unwrap()
    }

    #[test]
    fn builtin_tag_selector_applies_to_node() {
        // `Button { padding: 7 }` casa o kind builtin, sem class/id no nó.
        let out = eval_with(
            r#"<button text="x" />"#,
            "Button { padding: 7; }",
            &HashMap::default(),
        );
        assert_eq!(out.padding.as_deref(), Some("7"));
    }

    #[test]
    fn inline_wins_over_builtin_tag() {
        let out = eval_with(
            r#"<button text="x" padding="20" />"#,
            "Button { padding: 7; }",
            &HashMap::default(),
        );
        assert_eq!(out.padding.as_deref(), Some("20"));
    }

    #[test]
    fn component_tag_selector_underlays_inlined_root() {
        // `Card {}` casa o NOME do componente e vira underlay na raiz (Column) do
        // template inlinado. O `background` da raiz (via classe) vence o underlay,
        // mas o `padding`, que só o underlay declara, sobrevive.
        let mut templates = HashMap::default();
        templates.insert(
            "card".to_string(),
            parse(r#"<column class="root"><text content="oi" /></column>"#),
        );
        let out = eval_with(
            r#"<card />"#,
            ".root { background: #101010; } card { padding: 24; background: #ffffff; }",
            &templates,
        );
        // A raiz avaliada é a Column do template.
        assert!(matches!(out.kind, NodeType::Column));
        assert_eq!(out.padding.as_deref(), Some("24")); // só o underlay declara
        assert_eq!(out.background.as_deref(), Some("#101010")); // classe vence o underlay
    }

    // --- Seletores compostos e combinados, fim-a-fim pelo eval ---------------
    //
    // Todos olham a ÁRVORE AVALIADA: o filho certo recebeu o estilo e o irmão
    // que não casa ficou sem ele. Um teste que só olhasse o sheet passaria com o
    // rastreio de ancestrais quebrado.

    #[test]
    fn filho_composto_casa_pai_e_classe() {
        let out = eval_with(
            r#"<column>
                 <row class="p-2"><text class="r_text">a</text><text>b</text></row>
                 <row><text class="r_text">c</text></row>
               </column>"#,
            "row.p-2 > text.r_text { padding: 5; }",
            &HashMap::default(),
        );
        let casa = &out.children[0].children[0];
        let sem_classe = &out.children[0].children[1];
        let pai_errado = &out.children[1].children[0];
        assert_eq!(casa.padding.as_deref(), Some("5"));
        assert_eq!(sem_classe.padding, None);
        assert_eq!(pai_errado.padding, None, "o pai não tem .p-2");
    }

    #[test]
    fn filho_exige_pai_imediato_e_descendente_nao() {
        let xml = r#"<column class="lista"><row><text>a</text></row><text>b</text></column>"#;
        let filho = eval_with(xml, ".lista > text { padding: 1; }", &HashMap::default());
        assert_eq!(
            filho.children[0].children[0].padding, None,
            "neto não é filho"
        );
        assert_eq!(filho.children[1].padding.as_deref(), Some("1"));

        let desc = eval_with(xml, ".lista text { padding: 2; }", &HashMap::default());
        assert_eq!(desc.children[0].children[0].padding.as_deref(), Some("2"));
        assert_eq!(desc.children[1].padding.as_deref(), Some("2"));
    }

    #[test]
    fn descendente_com_retrocesso() {
        // `.a .b text`: o primeiro `.b` acima do text não tem `.a` acima dele; o
        // segundo `.b`, mais alto, tem. Casar exige tentar os dois.
        let out = eval_with(
            r#"<column class="a"><column class="b"><column class="x"><column class="b">
                 <text>t</text>
               </column></column></column></column>"#,
            ".a > .b text { padding: 3; }",
            &HashMap::default(),
        );
        let t = &out.children[0].children[0].children[0].children[0];
        assert_eq!(t.padding.as_deref(), Some("3"));
    }

    #[test]
    fn especificidade_do_composto_vence_a_classe_simples() {
        // `row > .r` (0,1,1) vence `.r` (0,1,0) mesmo declarado antes; e o id
        // simples ainda vence os dois.
        let gss = "row > .r { padding: 2; } .r { padding: 1; } #fim { padding: 9; }";
        let out = eval_with(
            r#"<row><text class="r">a</text><text class="r" id="fim">b</text></row>"#,
            gss,
            &HashMap::default(),
        );
        assert_eq!(out.children[0].padding.as_deref(), Some("2"));
        assert_eq!(out.children[1].padding.as_deref(), Some("9"));
    }

    #[test]
    fn inline_vence_o_composto() {
        let out = eval_with(
            r#"<row><text padding="7">a</text></row>"#,
            "row > text { padding: 2; }",
            &HashMap::default(),
        );
        assert_eq!(out.children[0].padding.as_deref(), Some("7"));
    }

    #[test]
    fn composto_alcanca_por_dentro_e_por_fora_de_componente() {
        // A raiz do template é o `Card` na tela: `Card > text` casa o filho
        // da raiz, e `.lista > Card` casa a própria raiz — com a classe do uso.
        let mut templates = HashMap::default();
        templates.insert(
            "card".to_string(),
            parse(r#"<column><text>dentro</text></column>"#),
        );
        let out = eval_with(
            r#"<column class="lista"><card class="destaque" /></column>"#,
            "card > text { padding: 4; } .lista > card.destaque { background: #123456; }",
            &templates,
        );
        let raiz = &out.children[0];
        assert!(matches!(raiz.kind, NodeType::Column));
        assert_eq!(raiz.background.as_deref(), Some("#123456"));
        assert_eq!(raiz.children[0].padding.as_deref(), Some("4"));
    }

    #[test]
    fn conteudo_de_slot_tem_o_uso_como_pai() {
        let mut templates = HashMap::default();
        templates.insert(
            "Caixa".to_string(),
            parse(r#"<column class="moldura"><row><slot/></row></column>"#),
        );
        let out = eval_with(
            r#"<Caixa class="c"><text>x</text></Caixa>"#,
            ".c > text { padding: 6; }",
            &templates,
        );
        // column > row > (fragment do slot espalhado) text
        let t = &out.children[0].children[0];
        assert!(matches!(t.kind, NodeType::Text { .. }));
        assert_eq!(t.padding.as_deref(), Some("6"));
    }

    #[test]
    fn classe_dinamica_do_ancestral_nao_serve_cache_velho() {
        // O item da lista é cacheado; o estilo dele depende da classe do pai,
        // lida FORA da entrada de cache. Trocar a classe tem de trocar o estilo.
        let ast = parse(
            r#"<column class="{modo}">
                 <foreach items="itens" var="i"><text>{i}</text></foreach>
               </column>"#,
        );
        let global = vec![StyleSheet::parse(".escuro > text { padding: 8; }").unwrap()];
        let by_component: HashMap<String, Vec<StyleSheet>> = HashMap::default();
        let styles = StyleContext {
            global: &global,
            by_component: &by_component,
            viewport: None,
            has_tag_rules: true,
            has_complex_rules: true,
            has_structural: false,
            hover_ancestral: Vec::new(),
            posicao: Default::default(),
            posicao_fixa: Default::default(),
            ancestors: Default::default(),
            pending_root: Default::default(),
            arrasto: Default::default(),
            container: Default::default(),
        };
        let mut ctx: ContextMap = crate::ContextMap::default();
        ctx.insert("itens".to_string(), r#"["a","b"]"#.to_string());
        ctx.insert("modo".to_string(), "claro".to_string());
        let mut cache = EvalCache::default();
        let (t, _) =
            evaluate_template(&ast, &ctx, &HashMap::default(), &styles, None, &mut cache).unwrap();
        assert_eq!(t.children[0].padding, None);

        ctx.insert("modo".to_string(), "escuro".to_string());
        let (t, _) =
            evaluate_template(&ast, &ctx, &HashMap::default(), &styles, None, &mut cache).unwrap();
        assert_eq!(t.children.len(), 2);
        assert_eq!(t.children[0].padding.as_deref(), Some("8"));
        assert_eq!(t.children[1].padding.as_deref(), Some("8"));
        assert!(
            styles.ancestors.borrow().is_empty(),
            "pilha tem de voltar vazia"
        );
    }

    #[test]
    fn tag_selector_ignored_without_any_tag_rule() {
        // Sem regra de tag no sheet, um nó pelado não paga resolução e nada muda.
        let out = eval_with(
            r#"<button text="x" />"#,
            ".unused { padding: 9; }",
            &HashMap::default(),
        );
        assert_eq!(out.padding, None);
    }

    /// Regressão: `hidden`/`disabled` com placeholder eram resolvidos no PARSE,
    /// comparando a string crua (`"{oculto}"` != `"true"`), então o data binding
    /// que a documentação promete nunca ligava — um `hidden="{parado}"` deixava
    /// o spinner girando para sempre. Agora a string vai para `bool_templates` e
    /// é interpolada aqui, com o mesmo teste de verdade do `if`.
    #[test]
    fn hidden_e_disabled_resolvem_placeholder_do_contexto() {
        let mut ctx = crate::ContextMap::default();
        ctx.insert("oculto".to_string(), "true".to_string());
        ctx.insert_value("travado".to_string(), false);

        let node = parse(r#"<button text="x" hidden="{oculto}" disabled="{travado}" />"#);
        let out = eval_ctx(&node, &ctx);
        assert_eq!(out.hidden, Some(true), "hidden deve seguir o contexto");
        assert_eq!(out.disabled, Some(false), "disabled deve seguir o contexto");

        // A mesma árvore com o contexto invertido produz o inverso — é o ponto
        // todo do binding: o valor acompanha o estado, não o texto do template.
        ctx.insert_value("oculto".to_string(), false);
        ctx.insert("travado".to_string(), "yes".to_string());
        let out = eval_ctx(&node, &ctx);
        assert_eq!(out.hidden, Some(false));
        assert_eq!(
            out.disabled,
            Some(true),
            "`yes` também é verdade, como no `if`"
        );
    }

    /// Valor literal continua valendo (o caminho antigo não pode ter regredido),
    /// e uma chave ausente resolve para vazio, que não é verdade.
    #[test]
    fn hidden_literal_e_chave_ausente_seguem_valendo() {
        let ctx = crate::ContextMap::default();
        let node = parse(r#"<button text="x" hidden="true" />"#);
        let out = eval_ctx(&node, &ctx);
        assert_eq!(out.hidden, Some(true));

        let node = parse(r#"<button text="x" hidden="{nao_existe}" />"#);
        let out = eval_ctx(&node, &ctx);
        assert_eq!(out.hidden, Some(false));
    }
}
