//! A sessão, com o motor falso: rápido e sem biblioteca.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use glacier_media::falso::{Falso, Filme};
use glacier_media::{
    Aviso, Comando, Erro, Estado, Midia, Sessao, Sessoes, Status, Tamanho, TipoDeErro, TipoDeFaixa,
};

const PRAZO: Duration = Duration::from_secs(5);

fn abrir(filme: Filme, midia: Midia) -> (Falso, Sessao, Receiver<Aviso>) {
    let falso = Falso::novo(filme);
    let (envia, avisos) = channel();
    let sessao = Sessao::nova(falso.motor(), move |a| drop(envia.send(a)));
    sessao.abrir(midia);
    (falso, sessao, avisos)
}

fn esperar(sessao: &Sessao, basta: impl FnMut(&Estado) -> bool) -> Estado {
    sessao
        .esperar(PRAZO, basta)
        .unwrap_or_else(|| panic!("parou em {:?}", sessao.estado()))
}

fn ate(avisos: &Receiver<Aviso>, basta: impl Fn(&Aviso) -> bool) -> Vec<Aviso> {
    let mut vistos = vec![];
    loop {
        vistos.push(
            avisos
                .recv_timeout(PRAZO)
                .unwrap_or_else(|_| panic!("só vieram {vistos:?}")),
        );
        if basta(vistos.last().unwrap()) {
            return vistos;
        }
    }
}

#[test]
fn do_comeco_ao_fim_e_de_novo() {
    let (falso, s, avisos) = abrir(Filme::de(100.0), Midia::arquivo("f.mkv").inicio(30.0));
    assert_eq!(s.estado().status, Status::Abrindo);
    let e = esperar(&s, |e| e.status == Status::Tocando && e.posicao == 30.0);
    assert_eq!((e.duracao, e.pode_avancar), (Some(100.0), true));

    s.comando(Comando::Velocidade(2.0));
    s.comando(Comando::Alternar);
    esperar(&s, |e| e.status == Status::Pausada);
    falso.passar(10.0);
    s.comando(Comando::Alternar);
    esperar(&s, |e| e.status == Status::Tocando);
    falso.passar(10.0);
    esperar(&s, |e| e.posicao == 50.0);
    falso.esperando(true);
    esperar(&s, |e| e.status == Status::Esperando);
    falso.esperando(false);
    esperar(&s, |e| e.status == Status::Tocando);

    falso.passar(1000.0);
    esperar(&s, |e| e.status == Status::Terminada);
    let vistos = ate(&avisos, |a| *a == Aviso::Terminou);
    assert!(vistos.contains(&Aviso::Faixas));
    s.comando(Comando::Alternar);
    esperar(&s, |e| e.status == Status::Tocando && e.posicao == 0.0);

    s.comando(Comando::Parar);
    let e = esperar(&s, |e| e.status == Status::Ociosa);
    assert_eq!((e.velocidade, e.duracao), (2.0, None));
}

#[test]
fn valores_sem_sentido_sao_acertados() {
    let mut midia = Midia::arquivo("f").inicio(f64::NAN);
    midia.volume = 9.0;
    midia.velocidade = f64::INFINITY;
    let (falso, s, _) = abrir(Filme::de(10.0), midia);
    let e = esperar(&s, |e| e.status == Status::Tocando);
    assert_eq!((e.volume, e.velocidade, e.posicao), (2.0, 1.0, 0.0));
    s.comando(Comando::Avancar(f64::NAN));
    s.comando(Comando::IrPara(-5.0));
    s.comando(Comando::Velocidade(99.0));
    esperar(&s, |e| e.velocidade == 4.0);
    s.fechar();
    assert_eq!(
        falso.comandos()[..],
        [
            Comando::IrPara(0.0),
            Comando::Velocidade(4.0),
            Comando::Parar
        ]
    );
}

#[test]
fn a_midia_nova_nao_herda_a_velha() {
    let (falso, s, _) = abrir(Filme::de(10.0), Midia::arquivo("a"));
    esperar(&s, |e| e.status == Status::Tocando);
    // Os eventos do fim da primeira ficam na fila quando a segunda é pedida.
    falso.passar(10.0);
    s.abrir(Midia::arquivo("b").pausada(true));
    assert_eq!(s.estado().status, Status::Abrindo);
    let e = esperar(&s, |e| e.status != Status::Abrindo);
    assert_eq!((e.status, e.posicao), (Status::Pausada, 0.0));
}

#[test]
fn falha_conta_o_motivo_e_deixa_tentar_de_novo() {
    let (_, s, avisos) = abrir(Filme::de(10.0), Midia::endereco("https://fora.com/a.mp4"));
    let e = esperar(&s, |e| e.status == Status::Falhou);
    assert_eq!(e.erro.unwrap().tipo, TipoDeErro::Recusado);
    ate(&avisos, |a| matches!(a, Aviso::Falhou(_)));
    s.abrir(Midia::endereco("https://fora.com/a.mp4").rede(true));
    assert_eq!(esperar(&s, |e| e.status == Status::Tocando).erro, None);

    let erro = Erro::new(TipoDeErro::Leitura, "caiu");
    let filme = Filme {
        erro: Some(erro.clone()),
        ..Filme::de(1.0)
    };
    let (_, s, _) = abrir(filme, Midia::arquivo("a"));
    assert_eq!(esperar(&s, |e| e.status == Status::Falhou).erro, Some(erro));
}

#[test]
fn faixas_e_legenda_externa() {
    let filme = Filme::de(10.0)
        .faixa(TipoDeFaixa::Audio, "en")
        .faixa(TipoDeFaixa::Legenda, "pt");
    let (_, s, avisos) = abrir(filme, Midia::arquivo("a"));
    esperar(&s, |e| e.status == Status::Tocando);
    ate(&avisos, |a| *a == Aviso::Faixas);
    s.comando(Comando::Selecionar(TipoDeFaixa::Audio, Some(2)));
    ate(&avisos, |a| *a == Aviso::Faixas);
    assert_eq!(
        s.faixas()
            .selecionada(TipoDeFaixa::Audio)
            .unwrap()
            .idioma
            .as_deref(),
        Some("en")
    );
    s.comando(Comando::AdicionarLegenda {
        arquivo: "l.srt".into(),
        titulo: Some("Baixada".into()),
        idioma: None,
        codificacao: None,
        selecionar: true,
    });
    ate(&avisos, |a| *a == Aviso::Faixas);
    let faixas = s.faixas();
    let legenda = faixas.selecionada(TipoDeFaixa::Legenda).unwrap();
    assert!(legenda.externa && legenda.id == 2);
}

#[test]
fn o_quadro_so_e_pintado_para_quem_olha() {
    let (falso, s, avisos) = abrir(Filme::de(100.0), Midia::arquivo("a").pausada(true));
    esperar(&s, |e| e.status == Status::Pausada);
    assert_eq!(s.tela().atual().numero, 0);
    // Parado, mudar o tamanho pinta de novo e avisa.
    s.tamanho(Some(Tamanho::new(30, 20)));
    ate(&avisos, |a| *a == Aviso::Quadro);
    let q = s.tela().atual();
    assert_eq!(
        (q.tamanho, q.pixels[0], q.pixels.len()),
        (Tamanho::new(30, 20), 0, 128 * 20)
    );
    s.comando(Comando::IrPara(100.0));
    ate(&avisos, |a| *a == Aviso::Quadro);
    assert_eq!(s.tela().atual().pixels[0], 255);
    // Tocando, um aviso por quadro, e a posição avisa no máximo quatro vezes por segundo.
    s.comando(Comando::IrPara(0.0));
    s.comando(Comando::Tocar);
    esperar(&s, |e| e.status == Status::Tocando);
    std::thread::sleep(Duration::from_millis(300));
    avisos.try_iter().for_each(drop);
    for _ in 0..50 {
        falso.passar(0.1);
        std::thread::sleep(Duration::from_millis(5));
    }
    esperar(&s, |e| e.posicao > 4.9);
    std::thread::sleep(Duration::from_millis(300));
    let vistos: Vec<_> = avisos.try_iter().collect();
    let quantos = |qual| vistos.iter().filter(|a| **a == qual).count();
    let quadros = quantos(Aviso::Quadro);
    assert!((25..=50).contains(&quadros), "{quadros} quadros");
    assert_eq!(quantos(Aviso::Estado), 0, "{vistos:?}");
    let posicoes = quantos(Aviso::Posicao);
    assert!((1..=5).contains(&posicoes), "{posicoes} avisos de posição");
}

#[test]
fn so_a_ultima_tem_som() {
    let (a, b) = (Falso::novo(Filme::de(10.0)), Falso::novo(Filme::de(10.0)));
    let fila = std::sync::Mutex::new(vec![b.motor(), a.motor()]);
    let fabrica = std::sync::Arc::new(move |s| fila.lock().unwrap().pop().unwrap()(s));
    let mut todas = Sessoes::nova(fabrica, |_, _| {});
    let mudo = |f: &Falso| {
        let ultimo = f.comandos().into_iter().rev().find_map(|c| match c {
            Comando::Mudo(m) => Some(m),
            _ => None,
        });
        ultimo.unwrap_or_else(|| f.midia().unwrap().mudo)
    };
    let mut conferir = |fazer: &dyn Fn(&mut Sessoes), esperado: (bool, bool)| {
        fazer(&mut todas);
        let prazo = std::time::Instant::now() + PRAZO;
        while a.midia().is_none()
            || (b.midia().is_none() && esperado.0)
            || (mudo(&a), mudo_ou(&b, &mudo)) != esperado
        {
            assert!(std::time::Instant::now() < prazo, "esperava {esperado:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    fn mudo_ou(f: &Falso, mudo: &dyn Fn(&Falso) -> bool) -> bool {
        f.midia().is_some() && mudo(f)
    }
    conferir(
        &|t| t.abrir("a", Midia::arquivo("a"), false),
        (false, false),
    );
    conferir(&|t| t.abrir("b", Midia::arquivo("b"), false), (true, false));
    conferir(&|t| assert!(t.comando("a", Comando::Tocar)), (false, true));
    conferir(
        &|t| t.comando("b", Comando::Tocar).then_some(()).unwrap(),
        (true, false),
    );
    // O mudo da pessoa não se confunde com a falta do som.
    todas
        .obter("a")
        .unwrap()
        .esperar(PRAZO, |e| e.status == Status::Tocando)
        .unwrap();
    assert!(!todas.obter("a").unwrap().estado().mudo);
    todas.fechar("b");
    let prazo = std::time::Instant::now() + PRAZO;
    while mudo(&a) {
        assert!(std::time::Instant::now() < prazo, "o som não voltou");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(!todas.comando("b", Comando::Tocar));
}

#[test]
fn o_atraso_da_legenda_soma_e_recomeca_a_cada_midia() {
    let mut m = Midia::endereco("a.mkv");
    m.atraso_da_legenda = 0.5;
    let (falso, s, _avisos) = abrir(Filme::de(100.0), m);
    esperar(&s, |e| e.status == Status::Tocando);
    assert_eq!(s.estado().atraso_da_legenda, 0.5);
    for _ in 0..3 {
        s.comando(Comando::AtrasarLegenda(0.1));
    }
    // Três vezes `0.1` em ponto flutuante não dá `0.3`.
    esperar(&s, |e| e.atraso_da_legenda == 0.8);
    // O estado muda um instante antes de o motor receber o comando.
    let fim = std::time::Instant::now() + Duration::from_secs(5);
    while !falso.comandos().contains(&Comando::AtrasoDaLegenda(0.8)) {
        assert!(std::time::Instant::now() < fim, "{:?}", falso.comandos());
        std::thread::sleep(Duration::from_millis(2));
    }
    s.abrir(Midia::endereco("b.mkv"));
    assert_eq!(s.estado().atraso_da_legenda, 0.0);
}

#[test]
fn uma_legenda_pedida_antes_de_abrir_espera() {
    let (_falso, s, avisos) = abrir(Filme::de(100.0), Midia::endereco("a.mkv"));
    s.comando(Comando::AdicionarLegenda {
        arquivo: "l.srt".into(),
        titulo: None,
        idioma: None,
        codificacao: None,
        selecionar: true,
    });
    while s.faixas().selecionada(TipoDeFaixa::Legenda).is_none() {
        ate(&avisos, |a| *a == Aviso::Faixas);
    }
}
