use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::motor::{Comando, Evento, Fabrica, Faixas, Motor, Pintor, Recursos, Sinais};
use crate::quadro::{Estudio, Tamanho, Tela, trancar};
use crate::{Erro, Midia, TipoDeErro};

/// A posição muda a cada quadro, e vira aviso no máximo quatro vezes por segundo.
static MEDIR: AtomicBool = AtomicBool::new(false);

/// Liga [`Sessao::tecnicos`] em todas as sessões. Cada leitura interrompe a mpv por um instante.
pub fn medir(sim: bool) {
    MEDIR.store(sim, Relaxed);
}

const ENTRE_POSICOES: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Ociosa,
    Abrindo,
    Tocando,
    Pausada,
    /// Queria tocar, e faltam dados.
    Esperando,
    Terminada,
    Falhou,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Estado {
    pub status: Status,
    /// Em segundos, como todo tempo daqui.
    pub posicao: f64,
    /// `None` numa transmissão ao vivo, ou antes de abrir.
    pub duracao: Option<f64>,
    pub carregado: f64,
    pub pode_avancar: bool,
    pub volume: f64,
    pub mudo: bool,
    pub velocidade: f64,
    /// Em segundos; positivo atrasa a legenda.
    pub atraso_da_legenda: f64,
    pub erro: Option<Erro>,
}

impl Default for Estado {
    fn default() -> Self {
        Self {
            status: Status::Ociosa,
            posicao: 0.0,
            duracao: None,
            carregado: 0.0,
            pode_avancar: false,
            volume: 1.0,
            mudo: false,
            velocidade: 1.0,
            atraso_da_legenda: 0.0,
            erro: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Aviso {
    /// [`Sessao::estado`] mudou.
    Estado,
    /// Do [`Sessao::estado`], só a posição e o carregado andaram, com o vídeo tocando. No máximo
    /// quatro por segundo.
    Posicao,
    /// [`Sessao::faixas`] mudou.
    Faixas,
    Terminou,
    Falhou(Erro),
    /// A mídia segue como estava.
    ComandoRecusado(Erro),
    /// Há um quadro novo na [`Tela`], e é a hora de mostrá-lo. Vem a cada quadro: quem ouve só pede
    /// para redesenhar.
    Quadro,
}

/// O que ainda não aparece no [`Estado`], e decide o `status`.
#[derive(Default)]
struct Situacao {
    aberta: bool,
    pausada: bool,
    esperando: bool,
    fim: bool,
}

#[derive(Default)]
struct Publico {
    estado: Estado,
    situacao: Situacao,
    faixas: Faixas,
    recursos: Recursos,
    tecnicos: String,
    /// Sobe a cada mídia. Um evento da anterior não mexe no estado da nova.
    geracao: u64,
}

impl Publico {
    /// `None` quando nada do que se vê mudou, fora a posição.
    fn aplicar(&mut self, evento: Evento) -> Option<Aviso> {
        let antes = self.estado.clone();
        let (e, s) = (&mut self.estado, &mut self.situacao);
        let mut aviso = Some(Aviso::Estado);
        match evento {
            Evento::Abriu => s.aberta = true,
            Evento::Fechou => {
                *s = Situacao::default();
                *e = Estado {
                    volume: e.volume,
                    mudo: e.mudo,
                    velocidade: e.velocidade,
                    ..Estado::default()
                };
                self.faixas = Faixas::default();
                return aviso;
            }
            Evento::Falhou(erro) => {
                *s = Situacao::default();
                e.status = Status::Falhou;
                e.erro = Some(erro.clone());
                return Some(Aviso::Falhou(erro));
            }
            Evento::Recusou(erro) => return Some(Aviso::ComandoRecusado(erro)),
            Evento::Posicao(p) => e.posicao = p,
            Evento::Carregado(c) => e.carregado = c,
            Evento::Duracao(d) => e.duracao = d,
            Evento::PodeAvancar(p) => e.pode_avancar = p,
            Evento::Pausada(p) => s.pausada = p,
            Evento::Esperando(x) => s.esperando = x,
            Evento::Fim(f) => {
                if f && !s.fim {
                    aviso = Some(Aviso::Terminou);
                }
                s.fim = f;
            }
            Evento::Faixas(f) => {
                self.faixas = f;
                aviso = Some(Aviso::Faixas);
            }
        }
        if !matches!(e.status, Status::Falhou | Status::Ociosa) {
            e.status = if !s.aberta {
                Status::Abrindo
            } else if s.fim {
                Status::Terminada
            } else if s.pausada {
                Status::Pausada
            } else if s.esperando {
                Status::Esperando
            } else {
                Status::Tocando
            };
        }
        let igual = Estado {
            posicao: e.posicao,
            carregado: e.carregado,
            ..antes
        } == *e;
        aviso.filter(|a| *a != Aviso::Estado || !igual)
    }
}

struct Comum {
    publico: Mutex<Publico>,
    mudou: Condvar,
    tela: Tela,
    /// `largura << 32 | altura`; zero é "ninguém está olhando".
    tamanho: AtomicU64,
    avisar: Box<dyn Fn(Aviso) + Send + Sync>,
}

enum Recado {
    Abrir(Box<Midia>, u64),
    Comando(Comando),
    Som(bool),
    /// O motor tem eventos.
    Eventos,
    Fechar,
}

enum Sinal {
    Novo,
    Redesenhar,
    Limpar,
    Fim,
}

/// Uma mídia tocando. Nenhum método espera pelo motor, salvo [`esperar`](Self::esperar) e
/// [`fechar`](Self::fechar). Largar a sessão a fecha, sem esperar.
pub struct Sessao {
    comum: Arc<Comum>,
    recados: Sender<Recado>,
    sinais: Sender<Sinal>,
    thread: Option<JoinHandle<()>>,
}

impl Sessao {
    /// `avisar` é chamado das threads da sessão: não deve demorar. O motor só é criado na primeira
    /// mídia.
    pub fn nova(fabrica: Fabrica, avisar: impl Fn(Aviso) + Send + Sync + 'static) -> Self {
        let (recados, recebe) = channel();
        let (sinais, recebe_sinais) = channel();
        let comum = Arc::new(Comum {
            publico: Mutex::default(),
            mudou: Condvar::new(),
            tela: Tela::default(),
            tamanho: AtomicU64::new(0),
            avisar: Box::new(avisar),
        });
        let comando = Comandante {
            comum: comum.clone(),
            recados: recados.clone(),
            sinais: sinais.clone(),
            fabrica,
            motor: None,
            pintura: None,
            recebe_sinais: Some(recebe_sinais),
            geracao: 0,
            com_som: true,
            ao_abrir: vec![],
            avisada: None,
            devendo: false,
        };
        let thread = std::thread::Builder::new()
            .name("glacier-media".into())
            .spawn(move || comando.rodar(recebe))
            .expect("o sistema não criou a thread do player");
        Self {
            comum,
            recados,
            sinais,
            thread: Some(thread),
        }
    }

    /// Troca o que está tocando.
    pub fn abrir(&self, midia: Midia) {
        let geracao = {
            let mut p = trancar(&self.comum.publico);
            p.geracao += 1;
            p.situacao = Situacao {
                pausada: midia.pausada,
                ..Situacao::default()
            };
            p.faixas = Faixas::default();
            p.estado = Estado {
                status: Status::Abrindo,
                posicao: positivo(midia.inicio),
                volume: volume(midia.volume),
                mudo: midia.mudo,
                velocidade: velocidade(midia.velocidade),
                atraso_da_legenda: atraso(midia.atraso_da_legenda),
                ..Estado::default()
            };
            p.geracao
        };
        let _ = self.sinais.send(Sinal::Limpar);
        let _ = self.recados.send(Recado::Abrir(Box::new(midia), geracao));
    }

    pub fn comando(&self, comando: Comando) {
        let _ = self.recados.send(Recado::Comando(comando));
    }

    /// Cala ou devolve o som sem mexer no [`Estado::mudo`], que é da pessoa. Ver [`Sessoes`](crate::Sessoes).
    pub fn com_som(&self, som: bool) {
        let _ = self.recados.send(Recado::Som(som));
    }

    /// O tamanho do quadro. O vídeo entra inteiro nele, com faixas pretas se a proporção for outra.
    /// `None` quando ninguém está olhando: o som segue, e nenhum quadro é pintado.
    pub fn tamanho(&self, tamanho: Option<Tamanho>) {
        let novo = tamanho.map_or(0, |t| u64::from(t.largura) << 32 | u64::from(t.altura));
        if self.comum.tamanho.swap(novo, Relaxed) != novo && novo != 0 {
            let _ = self.sinais.send(Sinal::Redesenhar);
        }
    }

    pub fn tela(&self) -> Tela {
        self.comum.tela.clone()
    }

    pub fn estado(&self) -> Estado {
        trancar(&self.comum.publico).estado.clone()
    }

    pub fn faixas(&self) -> Faixas {
        trancar(&self.comum.publico).faixas.clone()
    }

    /// O decodificador, o vídeo e os quadros perdidos, numa linha. Vazio sem [`medir`].
    pub fn tecnicos(&self) -> String {
        trancar(&self.comum.publico).tecnicos.clone()
    }

    /// Tudo falso até a primeira mídia abrir.
    pub fn recursos(&self) -> Recursos {
        trancar(&self.comum.publico).recursos
    }

    /// Bloqueia até `basta`, ou `None` no fim do prazo. Para testes e programas de terminal.
    pub fn esperar(
        &self,
        prazo: Duration,
        mut basta: impl FnMut(&Estado) -> bool,
    ) -> Option<Estado> {
        let p = trancar(&self.comum.publico);
        let (p, fim) = self
            .comum
            .mudou
            .wait_timeout_while(p, prazo, |p| !basta(&p.estado))
            .unwrap_or_else(|e| e.into_inner());
        (!fim.timed_out()).then(|| p.estado.clone())
    }

    /// Fecha e espera as threads acabarem.
    pub fn fechar(mut self) {
        let _ = self.recados.send(Recado::Fechar);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Sessao {
    fn drop(&mut self) {
        let _ = self.recados.send(Recado::Fechar);
    }
}

fn positivo(n: f64) -> f64 {
    if n.is_finite() { n.max(0.0) } else { 0.0 }
}

fn volume(v: f64) -> f64 {
    positivo(v).min(2.0)
}

/// Dez minutos já não é atraso, é outro filme. Em milésimos: a soma de vários `0.1` não acumula
/// `0.30000000000000004`.
fn atraso(s: f64) -> f64 {
    if s.is_finite() {
        (s * 1000.0).round().clamp(-600_000.0, 600_000.0) / 1000.0
    } else {
        0.0
    }
}

fn recuo(r: f64) -> f64 {
    positivo(r).min(0.9)
}

fn velocidade(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(0.25, 4.0)
    } else {
        1.0
    }
}

/// A thread que fala com o motor.
struct Comandante {
    comum: Arc<Comum>,
    recados: Sender<Recado>,
    sinais: Sender<Sinal>,
    fabrica: Fabrica,
    motor: Option<Box<dyn Motor>>,
    pintura: Option<JoinHandle<()>>,
    /// Vai para a thread da pintura quando ela nasce.
    recebe_sinais: Option<Receiver<Sinal>>,
    geracao: u64,
    com_som: bool,
    /// O que foi pedido antes de a mídia abrir, e só vale com ela aberta.
    ao_abrir: Vec<Comando>,
    /// Quando a posição foi avisada, e se há uma nova por avisar.
    avisada: Option<Instant>,
    devendo: bool,
}

impl Comandante {
    fn rodar(mut self, recebe: Receiver<Recado>) {
        let mut eventos = vec![];
        loop {
            let recado = if self.devendo {
                let falta = ENTRE_POSICOES
                    .saturating_sub(self.avisada.map_or(ENTRE_POSICOES, |a| a.elapsed()));
                match recebe.recv_timeout(falta) {
                    Err(RecvTimeoutError::Timeout) => {
                        self.avisar_posicao();
                        continue;
                    }
                    r => r.ok(),
                }
            } else {
                recebe.recv().ok()
            };
            match recado {
                Some(Recado::Abrir(midia, geracao)) => {
                    self.geracao = geracao;
                    self.ao_abrir.clear();
                    if let Err(e) = self.abrir(&midia) {
                        self.publicar(Evento::Falhou(e));
                    }
                }
                Some(Recado::Comando(c)) => self.comando(c),
                Some(Recado::Som(som)) => {
                    self.com_som = som;
                    self.acertar_o_mudo();
                }
                Some(Recado::Eventos) => {
                    if let Some(m) = &mut self.motor {
                        m.eventos(&mut eventos);
                    }
                    for e in eventos.drain(..) {
                        self.publicar(e);
                    }
                }
                Some(Recado::Fechar) | None => break,
            }
        }
        // O pintor larga a parte dele antes de o motor ser destruído.
        if let Some(m) = &mut self.motor {
            let _ = m.comando(&Comando::Parar);
        }
        let _ = self.sinais.send(Sinal::Fim);
        if let Some(t) = self.pintura.take() {
            let _ = t.join();
        }
    }

    fn abrir(&mut self, midia: &Midia) -> Result<(), Erro> {
        if self.motor.is_none() {
            let (recados, sinais) = (self.recados.clone(), self.sinais.clone());
            let ligacao = Sinais {
                eventos: Arc::new(move || drop(recados.send(Recado::Eventos))),
                quadro: Arc::new(move || drop(sinais.send(Sinal::Novo))),
            };
            let (motor, pintor) = (self.fabrica)(ligacao)?;
            trancar(&self.comum.publico).recursos = motor.recursos();
            if let Some(recebe) = self.recebe_sinais.take() {
                let comum = self.comum.clone();
                let thread = std::thread::Builder::new()
                    .name("glacier-quadro".into())
                    .spawn(move || pintar(pintor, &recebe, &comum))
                    .map_err(|e| Erro::new(TipoDeErro::Biblioteca, e.to_string()))?;
                self.pintura = Some(thread);
            }
            self.motor = Some(motor);
        }
        let midia = Midia {
            inicio: positivo(midia.inicio),
            volume: volume(midia.volume),
            velocidade: velocidade(midia.velocidade),
            mudo: midia.mudo || !self.com_som,
            estilo_da_legenda: midia.estilo_da_legenda.conferido(),
            recuo_da_legenda: recuo(midia.recuo_da_legenda),
            atraso_da_legenda: atraso(midia.atraso_da_legenda),
            ..midia.clone()
        };
        self.motor.as_mut().map_or(Ok(()), |m| m.abrir(&midia))
    }

    fn comando(&mut self, comando: Comando) {
        let (status, atrasada) = {
            let p = trancar(&self.comum.publico);
            (p.estado.status, p.estado.atraso_da_legenda)
        };
        let comando = match comando {
            Comando::Alternar if matches!(status, Status::Pausada | Status::Terminada) => {
                Comando::Tocar
            }
            Comando::Alternar => Comando::Pausar,
            Comando::Volume(v) => Comando::Volume(volume(v)),
            Comando::Velocidade(v) => Comando::Velocidade(velocidade(v)),
            Comando::IrPara(p) => Comando::IrPara(positivo(p)),
            Comando::Avancar(n) if !n.is_finite() => return,
            Comando::AtrasoDaLegenda(s) => Comando::AtrasoDaLegenda(atraso(s)),
            Comando::AtrasarLegenda(s) => Comando::AtrasoDaLegenda(atraso(atrasada + s)),
            Comando::EstiloDaLegenda(e) => Comando::EstiloDaLegenda(Box::new(e.conferido())),
            Comando::RecuoDaLegenda(r) => Comando::RecuoDaLegenda(recuo(r)),
            c => c,
        };
        match (&comando, status) {
            // Ordens da pessoa: valem para a próxima mídia mesmo sem uma aberta.
            (Comando::Volume(v), _) => self.no_estado(|e| e.volume = *v),
            (Comando::Velocidade(v), _) => self.no_estado(|e| e.velocidade = *v),
            (Comando::Mudo(m), _) => {
                self.no_estado(|e| e.mudo = *m);
                return self.acertar_o_mudo();
            }
            (_, Status::Ociosa | Status::Falhou) => return,
            (Comando::IrPara(_) | Comando::Avancar(_), Status::Abrindo) => {
                // Só o último pulo conta.
                self.ao_abrir
                    .retain(|c| !matches!(c, Comando::IrPara(_) | Comando::Avancar(_)));
                self.ao_abrir.push(comando);
                return;
            }
            (
                Comando::AdicionarLegenda { .. } | Comando::CodificacaoDaLegenda(_),
                Status::Abrindo,
            ) => {
                self.ao_abrir.push(comando);
                return;
            }
            (Comando::AtrasoDaLegenda(s), _) => self.no_estado(|e| e.atraso_da_legenda = *s),
            (Comando::Tocar, Status::Terminada) => self.mandar(&Comando::IrPara(0.0)),
            _ => {}
        }
        self.mandar(&comando);
    }

    fn no_estado(&self, mudar: impl FnOnce(&mut Estado)) {
        mudar(&mut trancar(&self.comum.publico).estado);
        self.comum.mudou.notify_all();
        (self.comum.avisar)(Aviso::Estado);
    }

    fn acertar_o_mudo(&mut self) {
        let mudo = trancar(&self.comum.publico).estado.mudo || !self.com_som;
        self.mandar(&Comando::Mudo(mudo));
    }

    fn mandar(&mut self, comando: &Comando) {
        if let Some(Err(e)) = self.motor.as_mut().map(|m| m.comando(comando)) {
            (self.comum.avisar)(Aviso::ComandoRecusado(e));
        }
    }

    fn publicar(&mut self, evento: Evento) {
        let abriu = evento == Evento::Abriu;
        let andou = matches!(evento, Evento::Posicao(_) | Evento::Carregado(_));
        let aviso = {
            let mut p = trancar(&self.comum.publico);
            if p.geracao != self.geracao {
                return;
            }
            p.aplicar(evento)
        };
        self.comum.mudou.notify_all();
        match aviso {
            Some(a) => {
                let estado = matches!(a, Aviso::Terminou);
                (self.comum.avisar)(a);
                if estado {
                    (self.comum.avisar)(Aviso::Estado);
                }
            }
            None if !andou => {}
            None if self.avisada.is_none_or(|a| a.elapsed() >= ENTRE_POSICOES) => {
                self.avisar_posicao()
            }
            None => self.devendo = true,
        }
        if abriu {
            for c in std::mem::take(&mut self.ao_abrir) {
                self.mandar(&c);
            }
        }
    }

    fn avisar_posicao(&mut self) {
        self.avisada = Some(Instant::now());
        if MEDIR.load(Relaxed)
            && let Some(m) = &self.motor
        {
            let texto = m.tecnicos();
            trancar(&self.comum.publico).tecnicos = texto;
        }
        self.devendo = false;
        let tocando = trancar(&self.comum.publico).estado.status == Status::Tocando;
        (self.comum.avisar)(if tocando {
            Aviso::Posicao
        } else {
            Aviso::Estado
        });
    }
}

/// A thread do quadro.
fn pintar(mut pintor: Box<dyn Pintor>, sinais: &Receiver<Sinal>, comum: &Comum) {
    let mut estudio = Estudio::default();
    let mut tem_quadro = false;
    while let Ok(primeiro) = sinais.recv() {
        let mut redesenhar = false;
        // Os sinais se acumulam, e um quadro responde por todos.
        for sinal in std::iter::once(primeiro).chain(sinais.try_iter()) {
            match sinal {
                Sinal::Novo => {}
                Sinal::Redesenhar => redesenhar = true,
                Sinal::Limpar => {
                    comum.tela.limpar();
                    tem_quadro = false;
                }
                Sinal::Fim => return,
            }
        }
        let novo = pintor.tem_novo();
        tem_quadro |= novo;
        let hora = if novo { pintor.hora() } else { None };
        if !tem_quadro || !(novo || redesenhar) {
            continue;
        }
        let tamanho = comum.tamanho.load(Relaxed);
        if tamanho == 0 {
            pintor.pular();
            continue;
        }
        let tamanho = Tamanho::new((tamanho >> 32) as u32, tamanho as u32);
        if let Err(e) = estudio.pintar(&mut *pintor, tamanho, hora, &comum.tela) {
            (comum.avisar)(Aviso::ComandoRecusado(e));
            continue;
        }
        (comum.avisar)(Aviso::Quadro);
    }
}
