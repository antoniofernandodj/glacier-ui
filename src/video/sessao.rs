//! As sessões da `glacier-media`, por nome. Nada daqui espera por elas.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use glacier_media::{
    Aviso, Comando, Fabrica, Faixa, Midia, Sessoes, Status, Tamanho, Tela, TipoDeFaixa,
};
use serde_json::{Value, json};

use super::{Acontecimento, Encaixe, Montagem, Retrato, contar, faixas_vazias, trancar};

/// Sem ninguém desenhando por este tempo, o vídeo não é mais pintado (o som segue).
const SEM_OLHAR: Duration = Duration::from_secs(1);

struct Registro {
    montagem: Montagem,
    /// Único no processo: dois quadros de número igual podem ser de sessões diferentes.
    id: u64,
    abertura: u64,
    /// Quanto dura um quadro, para o widget mirar o próximo.
    periodo: Duration,
    desenhado: Instant,
    olhando: bool,
    /// O último volume pedido por degrau: a roda pede vários antes de o primeiro ser confirmado.
    volume: Option<(f64, Instant)>,
    /// A legenda que o `toggle_subtitles` desligou.
    legenda: Option<i64>,
}

struct Servico {
    sessoes: Sessoes,
    registros: HashMap<String, Registro>,
    contador: u64,
}

fn servico() -> MutexGuard<'static, Servico> {
    static S: OnceLock<Mutex<Servico>> = OnceLock::new();
    trancar(S.get_or_init(|| {
        let fabrica: Fabrica = Arc::new(|sinais| {
            let f = trancar(motor_escolhido()).clone();
            f.unwrap_or_else(glacier_media::mpv::motor)(sinais)
        });
        Mutex::new(Servico {
            sessoes: Sessoes::nova(fabrica, |nome, aviso| {
                let a = match aviso {
                    Aviso::Estado => Acontecimento::Estado,
                    Aviso::Faixas => Acontecimento::Faixas,
                    Aviso::Terminou => Acontecimento::Terminou,
                    Aviso::Falhou(_) => Acontecimento::Falhou,
                    Aviso::Quadro => Acontecimento::Quadro,
                    Aviso::ComandoRecusado(e) => {
                        return eprintln!("[glacier-ui] video `{nome}`: {e}");
                    }
                    _ => return,
                };
                contar(nome, a);
            }),
            registros: HashMap::new(),
            contador: 0,
        })
    }))
}

fn motor_escolhido() -> &'static Mutex<Option<Fabrica>> {
    static M: Mutex<Option<Fabrica>> = Mutex::new(None);
    &M
}

/// Troca quem decodifica, para as sessões que ainda não abriram: o motor falso dos testes, ou um
/// do app. O padrão é a libmpv.
pub fn usar_motor(fabrica: Fabrica) {
    *trancar(motor_escolhido()) = Some(fabrica);
}

/// Se dá para tocar vídeo aqui; senão, o que falta.
pub fn available() -> Result<(), String> {
    if trancar(motor_escolhido()).is_some() {
        return Ok(());
    }
    glacier_media::mpv::disponivel()
        .map(drop)
        .map_err(|e| e.to_string())
}

fn encaixe(e: Encaixe) -> glacier_media::Encaixe {
    match e {
        Encaixe::Contain => glacier_media::Encaixe::Caber,
        Encaixe::Cover => glacier_media::Encaixe::Cobrir,
        Encaixe::Fill => glacier_media::Encaixe::Esticar,
        Encaixe::None => glacier_media::Encaixe::Original,
    }
}

impl Servico {
    /// Com `antes`, o volume, o mudo e a velocidade que a pessoa escolheu seguem na mídia nova, se
    /// não foi o markup que os trocou: o próximo episódio não volta ao volume do começo.
    fn abrir(&mut self, nome: &str, pausada: bool, antes: Option<&Montagem>) {
        let atual = self.sessoes.obter(nome).map(|s| s.estado());
        let Some(r) = self.registros.get_mut(nome) else {
            return;
        };
        let m = &r.montagem;
        let mut midia = Midia::endereco(m.src.as_str())
            .rede(m.rede)
            .inicio(m.inicio)
            .pausada(pausada)
            .repetir(m.repetir);
        midia.volume = m.volume;
        midia.mudo = m.mudo;
        midia.velocidade = m.velocidade;
        if let (Some(a), Some(e)) = (antes, atual) {
            if a.volume == m.volume {
                midia.volume = e.volume;
            }
            if a.mudo == m.mudo {
                midia.mudo = e.mudo;
            }
            if a.velocidade == m.velocidade {
                midia.velocidade = e.velocidade;
            }
        }
        midia.encaixe = encaixe(m.encaixe);
        midia.idiomas_de_audio = m.idiomas_de_audio.clone();
        midia.idiomas_de_legenda = m.idiomas_de_legenda.clone();
        if !m.legenda.is_empty() {
            midia = midia.legenda(&m.legenda);
        }
        self.contador += 1;
        r.abertura = self.contador;
        self.sessoes.abrir(nome, midia, false);
        contar(nome, Acontecimento::Estado);
    }

    fn comando(&mut self, nome: &str, c: Comando) {
        if !self.sessoes.comando(nome, c) && !self.registros.contains_key(nome) {
            super::avisar_uma_vez(&format!("não há `video(name = {nome})` na tela"));
        }
    }

    fn status(&self, nome: &str) -> Status {
        self.sessoes
            .obter(nome)
            .map_or(Status::Ociosa, |s| s.estado().status)
    }

    /// Tocar o que foi parado, ou o que falhou, abre de novo.
    fn reabrir(&mut self, nome: &str) -> bool {
        let parada = matches!(self.status(nome), Status::Ociosa | Status::Falhou);
        let tem = self
            .registros
            .get(nome)
            .is_some_and(|r| !r.montagem.src.is_empty());
        if parada && tem {
            let m = self.registros.get(nome).map(|r| r.montagem.clone());
            self.abrir(nome, false, m.as_ref());
        }
        parada && tem
    }
}

/// Um `video` apareceu numa janela, ou algum atributo dele mudou. Só o `src` reabre a mídia; os
/// outros são aplicados no que já toca, e só se foram eles que mudaram: um volume escolhido pela
/// pessoa não volta ao do markup porque a legenda trocou.
pub(crate) fn montar(m: &Montagem) -> Vec<Acontecimento> {
    let mut s = servico();
    let nome = m.nome.as_str();
    let antes = s.registros.get(nome).map(|r| r.montagem.clone());
    match s.registros.get_mut(nome) {
        Some(r) => r.montagem = m.clone(),
        None => {
            s.contador += 1;
            let registro = Registro {
                montagem: m.clone(),
                id: s.contador,
                abertura: 0,
                periodo: Duration::from_millis(33),
                desenhado: Instant::now(),
                olhando: false,
                volume: None,
                legenda: None,
            };
            s.registros.insert(nome.to_string(), registro);
        }
    }
    let mesma = antes
        .as_ref()
        .is_some_and(|a| a.src == m.src && a.rede == m.rede);
    let Some(antes) = antes.clone().filter(|_| mesma) else {
        if m.src.is_empty() {
            s.sessoes.comando(nome, Comando::Parar);
        } else {
            s.abrir(nome, !m.autoplay, antes.as_ref());
        }
        return vec![Acontecimento::Estado, Acontecimento::Faixas];
    };
    let mudancas = [
        (antes.volume != m.volume, Comando::Volume(m.volume)),
        (
            antes.velocidade != m.velocidade,
            Comando::Velocidade(m.velocidade),
        ),
        (antes.mudo != m.mudo, Comando::Mudo(m.mudo)),
        (antes.repetir != m.repetir, Comando::Repetir(m.repetir)),
        (
            antes.encaixe != m.encaixe,
            Comando::Encaixar(encaixe(m.encaixe)),
        ),
        (
            antes.legenda != m.legenda,
            if m.legenda.is_empty() {
                Comando::Selecionar(TipoDeFaixa::Legenda, None)
            } else {
                Comando::AdicionarLegenda {
                    arquivo: PathBuf::from(&m.legenda),
                    titulo: None,
                    idioma: None,
                    selecionar: true,
                }
            },
        ),
    ];
    for (_, c) in mudancas.into_iter().filter(|(mudou, _)| *mudou) {
        s.sessoes.comando(nome, c);
    }
    vec![Acontecimento::Estado, Acontecimento::Faixas]
}

pub(super) fn existe(nome: &str) -> bool {
    servico().registros.contains_key(nome)
}

pub(super) fn fechar(nome: &str) {
    let mut s = servico();
    s.registros.remove(nome);
    s.sessoes.fechar(nome);
    super::acordado::manter(nome, false);
}

/// O que se vê da sessão `nome`. `None` se não há um `video` com esse nome na tela.
pub fn retrato(nome: &str) -> Option<Retrato> {
    let s = servico();
    let r = s.registros.get(nome)?;
    let Some(sessao) = s.sessoes.obter(nome) else {
        return Some(Retrato {
            estado: super::estado_ocioso(""),
            aberta: false,
            abertura: 0,
        });
    };
    let e = sessao.estado();
    let status = match e.status {
        Status::Ociosa => "idle",
        Status::Abrindo => "loading",
        Status::Tocando => "playing",
        Status::Pausada => "paused",
        Status::Esperando => "buffering",
        Status::Terminada => "ended",
        Status::Falhou => "error",
    };
    Some(Retrato {
        estado: json!({
            "status": status,
            "position": centesimos(e.posicao),
            "duration": centesimos(e.duracao.unwrap_or(0.0)),
            "buffered": centesimos(e.carregado),
            "seekable": e.pode_avancar,
            "volume": centesimos(e.volume),
            "muted": e.mudo,
            "speed": centesimos(e.velocidade),
            "error": e.erro.map(|e| e.to_string()).unwrap_or_default(),
        }),
        aberta: !matches!(e.status, Status::Ociosa | Status::Abrindo | Status::Falhou),
        abertura: r.abertura,
    })
}

/// Com duas casas, e inteiro quando é inteiro: `{@filme.position}` é `10`, e não `10.0`.
fn centesimos(s: f64) -> Value {
    let n = (s * 100.0).round() / 100.0;
    if n.fract() == 0.0 {
        json!(n as i64)
    } else {
        json!(n)
    }
}

/// O `VideoTracks` da sessão `nome`.
pub fn tracks(nome: &str) -> Value {
    let s = servico();
    let Some(faixas) = s.sessoes.obter(nome).map(|s| s.faixas()) else {
        return faixas_vazias();
    };
    let de = |tipo| faixas.de(tipo).map(faixa).collect::<Vec<_>>();
    json!({
        "audio": de(TipoDeFaixa::Audio),
        "subtitles": de(TipoDeFaixa::Legenda),
        "video": de(TipoDeFaixa::Video),
        "chapters": faixas.capitulos.iter().map(|c| json!({
            "start": centesimos(c.inicio),
            "title": c.titulo.as_deref().unwrap_or(""),
        })).collect::<Vec<_>>(),
    })
}

fn faixa(f: &Faixa) -> Value {
    let (largura, altura) = f.tamanho.unwrap_or_default();
    json!({
        "id": f.id,
        "title": f.titulo.as_deref().unwrap_or(""),
        "lang": f.idioma.as_deref().unwrap_or(""),
        "codec": f.codec.as_deref().unwrap_or(""),
        "selected": f.selecionada,
        "default": f.padrao,
        "forced": f.forcada,
        "external": f.externa,
        "cover": f.capa,
        "width": largura,
        "height": altura,
        "fps": centesimos(f.quadros_por_segundo.unwrap_or(0.0)),
    })
}

// ── O que o widget usa ───────────────────────────────────────────────────────

/// O que o widget precisa para desenhar e para saber quando voltar.
pub(super) struct Vista {
    pub id: u64,
    pub tela: Tela,
    pub tocando: bool,
    pub periodo: Duration,
    pub erro: Option<String>,
}

pub(super) fn vista(nome: &str) -> Option<Vista> {
    let s = servico();
    let r = s.registros.get(nome)?;
    let sessao = s.sessoes.obter(nome)?;
    let e = sessao.estado();
    Some(Vista {
        id: r.id,
        tela: sessao.tela(),
        tocando: e.status == Status::Tocando,
        periodo: r.periodo.div_f64(e.velocidade.max(0.1)),
        erro: e.erro.map(|e| e.to_string()),
    })
}

/// O `video` `nome` acaba de ser desenhado neste tamanho, em pixels de verdade.
pub(super) fn olhar(nome: &str, largura: u32, altura: u32, teto: u32) {
    let mut s = servico();
    let Some(r) = s.registros.get_mut(nome) else {
        return;
    };
    r.desenhado = Instant::now();
    r.olhando = true;
    let mut tamanho = Tamanho::new(largura, altura);
    // Sem escalar, um quadro menor mostraria só um pedaço do filme, ampliado.
    if r.montagem.encaixe != Encaixe::None {
        tamanho = tamanho.no_maximo(teto);
    }
    if let Some(sessao) = s.sessoes.obter(nome) {
        sessao.tamanho(Some(tamanho));
    }
}

/// Chamado a cada mudança de estado: atualiza o que o widget usa, e para de pintar para uma
/// janela que ninguém desenha mais (minimizada, ou com o vídeo rolado para fora).
pub(crate) fn conferir_quem_olha(nome: &str) {
    let mut s = servico();
    let Some((status, fps)) = s.sessoes.obter(nome).map(|s| {
        let fps = s
            .faixas()
            .selecionada(TipoDeFaixa::Video)
            .and_then(|f| f.quadros_por_segundo);
        (s.estado().status, fps)
    }) else {
        return;
    };
    let Some(r) = s.registros.get_mut(nome) else {
        return;
    };
    super::acordado::manter(
        nome,
        r.montagem.acordado && r.olhando && matches!(status, Status::Tocando | Status::Esperando),
    );
    let fps = fps.filter(|f| (1.0..=240.0).contains(f)).unwrap_or(30.0);
    r.periodo = Duration::from_secs_f64(1.0 / fps);
    if status == Status::Tocando && r.olhando && r.desenhado.elapsed() > SEM_OLHAR {
        r.olhando = false;
        if let Some(sessao) = s.sessoes.obter(nome) {
            sessao.tamanho(None);
        }
    }
}

// ── Os comandos ──────────────────────────────────────────────────────────────

/// Toca. Uma mídia que foi parada, ou que falhou, é aberta de novo.
pub fn play(nome: &str) {
    let mut s = servico();
    if !s.reabrir(nome) {
        s.comando(nome, Comando::Tocar);
    }
}

pub fn pause(nome: &str) {
    servico().comando(nome, Comando::Pausar);
}

pub fn toggle(nome: &str) {
    let mut s = servico();
    if !s.reabrir(nome) {
        s.comando(nome, Comando::Alternar);
    }
}

/// Fecha a mídia. O `play` a abre de novo, do `start`.
pub fn stop(nome: &str) {
    servico().comando(nome, Comando::Parar);
}

/// Em segundos, do começo.
pub fn seek(nome: &str, segundos: f64) {
    servico().comando(nome, Comando::IrPara(segundos));
}

/// Em segundos, a partir de onde está; negativo volta.
pub fn skip(nome: &str, segundos: f64) {
    servico().comando(nome, Comando::Avancar(segundos));
}

/// De `0.0` a `2.0`; `1.0` é o normal.
pub fn set_volume(nome: &str, volume: f64) {
    servico().comando(nome, Comando::Volume(volume));
}

/// De `0.25` a `4.0`, sem mudar o tom.
pub fn set_speed(nome: &str, velocidade: f64) {
    servico().comando(nome, Comando::Velocidade(velocidade));
}

/// Soma `quanto` ao volume. Aumentar também tira o mudo.
pub fn volume_by(nome: &str, quanto: f64) {
    let mut s = servico();
    let Some(e) = s.sessoes.obter(nome).map(|s| s.estado()) else {
        return s.comando(nome, Comando::Volume(1.0));
    };
    let pedido = s.registros.get(nome).and_then(|r| r.volume);
    let atual = pedido
        .filter(|(_, quando)| quando.elapsed() < Duration::from_millis(400))
        .map_or(e.volume, |(v, _)| v);
    let novo = (((atual + quanto) * 100.0).round() / 100.0).clamp(0.0, 2.0);
    if let Some(r) = s.registros.get_mut(nome) {
        r.volume = Some((novo, Instant::now()));
    }
    s.comando(nome, Comando::Volume(novo));
    if quanto > 0.0 && e.mudo {
        s.comando(nome, Comando::Mudo(false));
    }
}

/// Anda `passos` nos degraus de [`super::VELOCIDADES`]; negativo desacelera.
pub fn speed_by(nome: &str, passos: i32) {
    let mut s = servico();
    let atual = s.sessoes.obter(nome).map_or(1.0, |s| s.estado().velocidade);
    s.comando(nome, Comando::Velocidade(super::degrau(atual, passos)));
}

/// Passa à próxima faixa de áudio; depois da última, volta à primeira.
pub fn next_audio(nome: &str) {
    let mut s = servico();
    let Some(faixas) = s.sessoes.obter(nome).map(|s| s.faixas()) else {
        return;
    };
    let ids: Vec<(i64, bool)> = faixas
        .de(TipoDeFaixa::Audio)
        .map(|f| (f.id, f.selecionada))
        .collect();
    let atual = ids.iter().position(|(_, s)| *s);
    if ids.len() > 1 {
        let (id, _) = ids[atual.map_or(0, |i| (i + 1) % ids.len())];
        s.comando(nome, Comando::Selecionar(TipoDeFaixa::Audio, Some(id)));
    }
}

/// Desliga a legenda, ou liga de novo a que estava; sem nenhuma antes, a primeira.
pub fn toggle_subtitles(nome: &str) {
    let mut s = servico();
    let Some(faixas) = s.sessoes.obter(nome).map(|s| s.faixas()) else {
        return;
    };
    let mut de = faixas.de(TipoDeFaixa::Legenda);
    let ligada = faixas.selecionada(TipoDeFaixa::Legenda).map(|f| f.id);
    let guardada = s.registros.get(nome).and_then(|r| r.legenda);
    let alvo = match ligada {
        Some(_) => None,
        None => {
            let ids: Vec<i64> = de.by_ref().map(|f| f.id).collect();
            let Some(id) = guardada
                .filter(|g| ids.contains(g))
                .or_else(|| ids.first().copied())
            else {
                return;
            };
            Some(id)
        }
    };
    if let (Some(id), Some(r)) = (ligada, s.registros.get_mut(nome)) {
        r.legenda = Some(id);
    }
    s.comando(nome, Comando::Selecionar(TipoDeFaixa::Legenda, alvo));
}

pub fn set_muted(nome: &str, mudo: bool) {
    servico().comando(nome, Comando::Mudo(mudo));
}

pub fn toggle_mute(nome: &str) {
    let mut s = servico();
    let mudo = s.sessoes.obter(nome).is_some_and(|s| s.estado().mudo);
    s.comando(nome, Comando::Mudo(!mudo));
}

pub fn set_loop(nome: &str, repetir: bool) {
    servico().comando(nome, Comando::Repetir(repetir));
}

/// Em segundos; positivo atrasa a legenda.
pub fn set_subtitle_delay(nome: &str, segundos: f64) {
    servico().comando(nome, Comando::AtrasoDaLegenda(segundos));
}

/// Troca a faixa `tipo` (`audio`, `subtitles`, `video`); `None` desliga.
pub fn select(nome: &str, tipo: &str, id: Option<i64>) -> Result<(), String> {
    let tipo = match tipo {
        "audio" => TipoDeFaixa::Audio,
        "subtitles" => TipoDeFaixa::Legenda,
        "video" => TipoDeFaixa::Video,
        _ => {
            return Err(format!(
                "não há faixa do tipo {tipo:?}; os aceitos: \"audio\", \"subtitles\", \"video\""
            ));
        }
    };
    servico().comando(nome, Comando::Selecionar(tipo, id));
    Ok(())
}

pub fn add_subtitle(
    nome: &str,
    arquivo: &str,
    titulo: Option<String>,
    idioma: Option<String>,
    selecionar: bool,
) {
    servico().comando(
        nome,
        Comando::AdicionarLegenda {
            arquivo: arquivo.into(),
            titulo,
            idioma,
            selecionar,
        },
    );
}
