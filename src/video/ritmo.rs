//! O ritmo dos quadros, medido onde eles vão para a placa. Ligado pelo `GLACIER_PERF`, como o
//! [`perf`](crate::perf):
//!
//! ```text
//! [glacier video] filme: 23.9/s (de 24.0) | pintar 6.0 méd 9.1 p95 | atraso 3.1 méd 6.0 p95 9.2 máx ms |
//!                 fora do ritmo 0 | pulados 0 | repetidos 2
//!                 hevc 1920x1080 yuv420p10 | placa: no | pintura: Mesa Intel… | bits/s … | perdidos: …
//! ```
//!
//! **Pintar** é a mpv converter e reduzir o quadro, e trazê-lo para a memória. O **atraso** é de o
//! quadro ficar pronto até ele ir para a placa. **Fora do ritmo** é o que veio meio ciclo de 60 Hz
//! antes ou depois do que o vídeo pede: é o que se vê como arrasto.
//! **Pulado** foi pintado e nunca mostrado. **Repetido** é um desenho da janela sem quadro novo.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use glacier_media::Quadro;

const INTERVALO: Duration = Duration::from_secs(2);
/// Meio ciclo de uma tela de 60 Hz.
const TOLERA: Duration = Duration::from_micros(8300);

#[derive(Default)]
struct Conta {
    desde: Option<Instant>,
    /// Quando o último quadro foi mostrado.
    ultimo: Option<Instant>,
    atrasos: Vec<Duration>,
    custos: Vec<Duration>,
    fora: u32,
    pulados: u64,
    repetidos: u32,
}

static CONTAS: Mutex<Option<HashMap<String, Conta>>> = Mutex::new(None);

fn com(nome: &str, f: impl FnOnce(&mut Conta)) {
    if crate::perf::ligado() {
        let mut contas = super::trancar(&CONTAS);
        let contas = contas.get_or_insert_default();
        f(contas.entry(nome.to_string()).or_default());
    }
}

pub(super) fn repetiu(nome: &str) {
    com(nome, |c| c.repetidos += 1);
}

/// `antes` é o número do último mostrado.
pub(super) fn mostrou(nome: &str, q: &Quadro, antes: u64) {
    com(nome, |c| {
        let agora = Instant::now();
        let Some((pronto, periodo)) = q.pronto.zip(super::servico::periodo(nome)) else {
            return;
        };
        if let Some(u) = c.ultimo.replace(agora)
            && (agora - u).abs_diff(periodo) > TOLERA
        {
            c.fora += 1;
        }
        c.atrasos.push(agora - pronto);
        c.custos.push(q.custo);
        if antes != 0 {
            c.pulados += (q.numero - antes).saturating_sub(1);
        }
        let desde = *c.desde.get_or_insert(agora);
        if agora - desde >= INTERVALO {
            relatar(nome, c, agora - desde, periodo);
            *c = Conta {
                desde: Some(agora),
                ultimo: Some(agora),
                ..Conta::default()
            };
        }
    });
}

fn relatar(nome: &str, c: &mut Conta, passou: Duration, periodo: Duration) {
    let n = c.atrasos.len();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    c.atrasos.sort_unstable();
    c.custos.sort_unstable();
    eprintln!(
        "[glacier video] {nome}: {:.1}/s (de {:.1}) | pintar {:.1} méd {:.1} p95 | atraso {:.1} méd {:.1} p95 {:.1} máx ms | \
         fora do ritmo {} | pulados {} | repetidos {}\n                {}",
        n as f64 / passou.as_secs_f64(),
        1.0 / periodo.as_secs_f64(),
        ms(c.custos.iter().sum::<Duration>()) / n as f64,
        ms(c.custos[(n - 1) * 95 / 100]),
        ms(c.atrasos.iter().sum::<Duration>()) / n as f64,
        ms(c.atrasos[(n - 1) * 95 / 100]),
        ms(c.atrasos[n - 1]),
        c.fora,
        c.pulados,
        c.repetidos,
        super::servico::tecnicos(nome),
    );
}
