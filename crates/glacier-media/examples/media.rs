//! Um player de terminal, sem janela: abre, pinta, avança, troca de faixa e fecha.
//!
//! ```sh
//! cargo run -p glacier-media --example media -- filme.mkv outro.avi
//! cargo run -p glacier-media --example media -- --repetir 200 curto.mp4
//! ```

use std::time::{Duration, Instant};

use glacier_media::mpv::{Opcoes, motor_com};
use glacier_media::{Comando, Estado, Midia, Sessao, Status, Tamanho, TipoDeFaixa};

const PRAZO: Duration = Duration::from_secs(20);

fn main() {
    let mut vezes = 1;
    let mut midias = vec![];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--repetir" => {
                vezes = args
                    .next()
                    .and_then(|n| n.parse().ok())
                    .expect("--repetir N")
            }
            _ => midias.push(a),
        }
    }
    if midias.is_empty() {
        eprintln!("uso: media [--repetir N] ARQUIVO...");
        std::process::exit(2);
    }
    let mut falhas = 0;
    for m in &midias {
        let inicio = Instant::now();
        let mut fim = String::new();
        let mut marca = None;
        for n in 1..=vezes {
            fim = tocar(m).unwrap_or_else(|e| {
                falhas += 1;
                format!("FALHOU: {e}")
            });
            // As primeiras enchem os caches da biblioteca, que não são vazamento.
            if n == vezes / 4 {
                marca = Some(recursos());
            }
        }
        println!("{m}: {fim} ({:.1?})", inicio.elapsed());
        if let Some((threads, memoria)) = marca {
            let (t, k) = recursos();
            println!("  em {vezes} vezes: threads {threads} -> {t}, memória {memoria} -> {k} KiB");
        }
    }
    std::process::exit(i32::from(falhas > 0));
}

/// As threads e a memória do processo. Só no Linux.
fn recursos() -> (u64, u64) {
    let texto = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let campo = |nome: &str| {
        let linha = texto.lines().find_map(|l| l.strip_prefix(nome))?;
        linha.split_whitespace().next()?.parse().ok()
    };
    (campo("Threads:").unwrap_or(0), campo("VmRSS:").unwrap_or(0))
}

fn tocar(endereco: &str) -> Result<String, String> {
    // Sem som, para rodar em qualquer máquina.
    let sessao = Sessao::nova(
        motor_com(Opcoes {
            som: false,
            ..Opcoes::default()
        }),
        |_| {},
    );
    let resultado = percorrer(&sessao, endereco);
    sessao.fechar();
    resultado
}

fn percorrer(sessao: &Sessao, endereco: &str) -> Result<String, String> {
    let esperar = |o_que: &str, basta: &dyn Fn(&Estado) -> bool| {
        let e = sessao
            .esperar(PRAZO, |e| e.status == Status::Falhou || basta(e))
            .ok_or_else(|| format!("esperei demais: {o_que}; {:?}", sessao.estado()))?;
        e.erro.clone().map_or(Ok(e), |erro| Err(erro.to_string()))
    };
    sessao.tamanho(Some(Tamanho::new(640, 360)));
    sessao.abrir(Midia::endereco(endereco));
    esperar("abrir", &|e| e.status == Status::Tocando && e.posicao > 0.0)?;
    let faixas = sessao.faixas();
    if faixas.de(TipoDeFaixa::Video).any(|f| !f.capa) {
        let prazo = Instant::now() + PRAZO;
        while sessao.tela().atual().numero == 0 {
            if Instant::now() > prazo {
                return Err("nenhum quadro".into());
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    if let Some(outra) = faixas.de(TipoDeFaixa::Audio).find(|f| !f.selecionada) {
        sessao.comando(Comando::Selecionar(TipoDeFaixa::Audio, Some(outra.id)));
    }
    let estado = sessao.estado();
    if let Some(duracao) = estado.duracao.filter(|_| estado.pode_avancar) {
        let meio = duracao / 2.0;
        sessao.comando(Comando::IrPara(meio));
        esperar("avançar", &|e| e.posicao >= meio * 0.9)?;
    }
    let codecs: Vec<_> = faixas
        .faixas
        .iter()
        .map(|f| f.codec.as_deref().unwrap_or("?"))
        .collect();
    Ok(format!(
        "{} s, {}",
        estado.duracao.unwrap_or(0.0).round(),
        codecs.join(" + ")
    ))
}
