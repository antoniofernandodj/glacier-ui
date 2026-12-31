//! O `video` com o motor falso da `glacier-media`: a tela avaliada, o canal de avisos, os
//! comandos e a vida da sessão. O desenho é conferido na janela (`examples/video`).

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use glacier_media::falso::{Falso, Filme};
use glacier_media::{Comando, Erro, TipoDeErro, TipoDeFaixa};
use iced::futures::StreamExt;

use super::*;
use crate::{EngineMessage, GlacierUI, NodeType, UiNode};

const PRAZO: Duration = Duration::from_secs(5);

/// As sessões e o canal são do processo: um teste por vez.
fn vez() -> MutexGuard<'static, ()> {
    static V: Mutex<()> = Mutex::new(());
    trancar(&V)
}

type Fila = std::pin::Pin<Box<dyn iced::futures::Stream<Item = (String, Acontecimento)>>>;

/// O motor de uma janela, com o que o daemon e o widget fariam.
struct Janela {
    motor: GlacierUI,
    fila: Fila,
    presencas: HashMap<String, Presenca>,
    /// Os acontecimentos entregues, com o nome: o fechamento de um teste anterior ainda chega.
    vistos: Vec<(String, Acontecimento)>,
    tela: &'static str,
}

fn nos<'a>(no: &'a UiNode, out: &mut Vec<&'a UiNode>) {
    out.push(no);
    no.children.iter().for_each(|c| nos(c, out));
}

impl Janela {
    fn nova(nome: &str, gv: &str) -> Self {
        let d = std::env::temp_dir().join(format!("glacier_video_{nome}"));
        std::fs::create_dir_all(&d).unwrap();
        let arquivo = d.join("tela.gv");
        std::fs::write(d.join("peca.component.gv"), gv).unwrap();
        let tela = "component {\n  resources {\n    link(rel = import, href = \"peca.component.gv\", as = Peca)\n    script(src = \"tela.luau\")\n  }\n  column { Peca() }\n}\n";
        std::fs::write(&arquivo, tela).unwrap();
        std::fs::write(d.join("tela.luau"), "function nada() end\n").unwrap();
        let mut motor = GlacierUI::new();
        motor
            .register_component("tela", arquivo.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{e}"));
        motor.navigate_to("tela");
        motor.reevaluate_all().unwrap();
        Self {
            motor,
            fila: Box::pin(avisos()),
            presencas: HashMap::new(),
            vistos: vec![],
            tela: "tela",
        }
    }

    fn videos(&mut self) -> Vec<VideoNode> {
        let mut v = vec![];
        nos(self.motor.evaluated(self.tela).unwrap(), &mut v);
        v.iter()
            .filter_map(|n| match &n.kind {
                NodeType::Video(v) => Some((**v).clone()),
                _ => None,
            })
            .collect()
    }

    fn textos(&mut self) -> Vec<String> {
        let mut v = vec![];
        nos(self.motor.evaluated(self.tela).unwrap(), &mut v);
        v.iter()
            .filter_map(|n| match &n.kind {
                NodeType::Text { content, .. } => Some(content.clone()),
                _ => None,
            })
            .collect()
    }

    /// O que o widget faz a cada quadro.
    fn quadro(&mut self) {
        let videos = self.videos();
        self.presencas
            .retain(|n, _| videos.iter().any(|v| v.name == *n));
        for v in videos {
            self.presencas
                .entry(v.name.clone())
                .or_insert_with(|| Presenca::nova(&v.name));
            let m = Montagem::from(&v).into();
            let _ = self.motor.dispatch(&EngineMessage::VideoMontado(m));
        }
    }

    /// Entrega os avisos até `basta`.
    #[track_caller]
    fn ate(&mut self, o_que: &str, mut basta: impl FnMut(&mut Self) -> bool) {
        let fim = Instant::now() + PRAZO;
        while !basta(self) {
            assert!(
                Instant::now() < fim,
                "{o_que}: {:?} {:?} {:?}",
                self.textos(),
                self.vistos.clone(),
                self.videos()
            );
            let aviso = iced::futures::FutureExt::now_or_never(self.fila.next());
            if let Some(Some((nome, aviso))) = aviso {
                self.vistos.push((nome.clone(), aviso.clone()));
                let _ = self
                    .motor
                    .dispatch(&EngineMessage::VideoAviso { nome, aviso });
            } else {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }

    #[track_caller]
    fn ate_o_texto(&mut self, texto: &str) {
        self.ate(texto, |j| j.textos().iter().any(|t| t == texto));
    }

    fn clica(&mut self, acao: &str) {
        let _ = self.motor.dispatch(&EngineMessage::UiClick(acao.into()));
    }
}

fn filme() -> Falso {
    let f = Falso::novo(Filme::de(100.0).faixa(TipoDeFaixa::Legenda, "pt"));
    usar_motor(f.motor());
    f
}

const TELA: &str = r#"component {
  viewmodel {
    return {
      state = { filme = {}, faixas = {}, url = "http://127.0.0.1/a.mkv", diario = "", tamanho = 1 },
      commands = {
        abriu = function(vm) vm.diario = vm.diario .. "[abriu " .. vm.filme.status .. "]" end,
        acabou = function(vm) vm.diario = vm.diario .. "[fim " .. vm.filme.status .. "]" end,
        falhou = function(vm) vm.diario = vm.diario .. "[erro " .. vm.filme.error .. "]" end,
        outro = function(vm) vm.url = "http://127.0.0.1/b.mkv" end,
        sem_legenda = function(vm, id) video.select("NOME", "subtitles", id) end,
        mexer = function(vm)
          video.set("NOME", { volume = 0.5, speed = 2 })
          video.seek("NOME", -5, { relative = true })
          video.select("NOME", "audio", nil)
        end,
        errado = function(vm)
          local ok, e = pcall(video.set, "NOME", { velocidade = 2 })
          vm.diario = tostring(ok) .. " " .. tostring(e)
        end,
        pelo_script = function(vm)
          vm.diario = video.state("NOME").status .. " " .. #video.tracks("NOME").subtitles
        end,
      },
    }
  }
  column {
    video(name = NOME, src = @url, autoplay = true, loop = false, start = 10, volume = 0.8,
      subtitle_lang = "pt-BR, pt", fit = cover, ::state = @filme, ::tracks = @faixas,
      on_ready = abriu(), on_ended = acabou(), on_error = falhou())
    text("{@filme.status} {@filme.position}")
    text("volume {@filme.volume}")
    each @faixas.subtitles as l (key = id) { text("legenda {@l.lang}") }
    text(@diario)
    button("alternar", on_click = video.toggle("NOME"))
    button("mexer", on_click = mexer())
    button("outro", on_click = outro())
    button("sem legenda", on_click = sem_legenda(null))
    button("errado", on_click = errado())
    button("pelo_script", on_click = pelo_script())
  }
}
"#;

/// O exemplo do repositório, inteiro: o volume lê um campo do estado, e o atalho de tela
/// cheia chega ao daemon.
#[test]
fn o_exemplo_toca_e_tem_tela_cheia() {
    let _vez = vez();
    let f = filme();
    let mut j = Janela {
        motor: GlacierUI::new(),
        fila: Box::pin(avisos()),
        presencas: HashMap::new(),
        vistos: vec![],
        tela: "filme",
    };
    crate::register_lua_extension(|lua: &crate::mlua::Lua| {
        lua.globals().set("ARQUIVO", "http://127.0.0.1/a.mkv")
    });
    j.motor.register_app("examples/video/app.gv").unwrap();
    j.motor.set_initial_screen("filme");
    j.quadro();
    j.ate_o_texto("0:00 / 1:40");
    let volume = |j: &mut Janela| {
        let mut v = vec![];
        nos(j.motor.evaluated("filme").unwrap(), &mut v);
        let chave = v.iter().find_map(|n| match &n.kind {
            NodeType::Slider { value_var, .. } => Some(value_var.clone()),
            _ => None,
        });
        crate::ctx_path::get(&j.motor.context_data, &chave.unwrap()).map(|v| v.into_owned())
    };
    assert_eq!(volume(&mut j).as_deref(), Some("1"));
    let _ = j.motor.dispatch(&EngineMessage::UiInputTyped {
        action: "video:volume:filme".into(),
        value: "0.40".into(),
        kind: crate::widget::InputKind::Number,
    });
    j.ate("volume", |j| volume(j).as_deref() == Some("0.4"));
    assert!(f.comandos().contains(&Comando::Volume(0.4)));
    let _ = j.motor.dispatch(&EngineMessage::ShortcutKey {
        combo: "f".into(),
        capturado: false,
    });
    let pedido = j.motor.take_fullscreen_requested();
    assert_eq!(pedido, Some(crate::component::FullscreenRequest::Toggle));
}

/// A ação do botão `rotulo`, como a árvore avaliada a tem.
fn acao(j: &mut Janela, rotulo: &str) -> String {
    let mut v = vec![];
    nos(j.motor.evaluated(j.tela).unwrap(), &mut v);
    v.iter()
        .find_map(|n| match &n.kind {
            NodeType::Button { text, on_click, .. } if text == rotulo => on_click.clone(),
            _ => None,
        })
        .unwrap()
}

#[test]
fn da_tela_a_sessao_e_de_volta() {
    let _vez = vez();
    let f = filme();
    let mut j = Janela::nova("ida", &TELA.replace("NOME", "ida"));
    // Avaliar não abre nada: quem abre é o widget.
    assert_eq!(j.videos().len(), 1);
    assert!(!existe("ida") && f.midia().is_none());

    j.quadro();
    j.ate_o_texto("playing 10");
    j.ate_o_texto("legenda pt");
    j.ate_o_texto("[abriu playing]");
    let m = f.midia().unwrap();
    assert_eq!((m.volume, m.inicio), (0.8, 10.0));
    assert_eq!(m.idiomas_de_legenda, ["pt-BR", "pt"]);
    assert_eq!(m.encaixe, glacier_media::Encaixe::Cobrir);

    // Redesenhar a mesma tela não manda nada.
    let antes = f.comandos().len();
    j.quadro();
    assert_eq!(f.comandos().len(), antes);

    let (alternar, mexer, outro) = (
        acao(&mut j, "alternar"),
        acao(&mut j, "mexer"),
        acao(&mut j, "outro"),
    );
    // Dentro de um componente com dono, a ação continua sendo do motor.
    assert_eq!(alternar, "video:toggle:ida");
    j.clica(&alternar);
    j.ate_o_texto("paused 10");
    j.clica(&mexer);
    let sem_legenda = acao(&mut j, "sem legenda");
    j.clica(&sem_legenda);
    j.ate_o_texto("paused 5");
    j.ate_o_texto("volume 0.5");
    let pedidos = f.comandos();
    for c in [
        Comando::Velocidade(2.0),
        Comando::Avancar(-5.0),
        Comando::Selecionar(TipoDeFaixa::Audio, None),
        Comando::Selecionar(TipoDeFaixa::Legenda, None),
    ] {
        assert!(pedidos.contains(&c), "{c:?}: {pedidos:?}");
    }
    j.clica(&alternar);
    j.ate_o_texto("playing 5");
    f.passar(200.0);
    j.ate_o_texto("[abriu playing][fim ended]");

    // Outra mídia: o volume que a pessoa escolheu fica, e o `on_ready` dispara de novo.
    j.clica(&outro);
    j.quadro();
    j.ate_o_texto("[abriu playing][fim ended][abriu playing]");
    assert_eq!(f.midia().unwrap().volume, 0.5);

    let (errado, script) = (acao(&mut j, "errado"), acao(&mut j, "pelo_script"));
    j.clica(&errado);
    let diario = j.textos().join("|");
    assert!(
        diario.contains("false") && diario.contains("não conhece \"velocidade\""),
        "{diario}"
    );
    j.clica(&script);
    j.ate_o_texto("playing 1");
}

#[test]
fn a_sessao_dura_enquanto_ha_um_video_na_tela() {
    let _vez = vez();
    let f = filme();
    let gv = r#"component {
  state { mostrar = true, cheia = false, filme = {} }
  column {
    if @mostrar {
      if @cheia { video(name = vida, src = "http://127.0.0.1/a.mkv", autoplay = true, ::state = @filme) }
      else { row { video(name = vida, src = "http://127.0.0.1/a.mkv", autoplay = true, ::state = @filme) } }
    }
    text(@filme.status)
  }
}
"#;
    let mut j = Janela::nova("vida", gv);
    j.quadro();
    j.ate_o_texto("playing");
    // O widget muda de lugar na árvore: um sai e outro entra, com a mesma sessão.
    let antiga = j.presencas.remove("vida");
    drop(antiga);
    j.quadro();
    std::thread::sleep(CARENCIA * 2);
    assert!(existe("vida"), "fechou com o vídeo na tela");
    assert!(!f.comandos().contains(&Comando::Parar));

    // Saiu da tela: a sessão fecha, e o motor solta o nome.
    j.presencas.clear();
    j.ate("não fechou", |j| {
        j.vistos.contains(&("vida".into(), Acontecimento::Fechou))
    });
    assert!(!existe("vida"));
    j.ate_o_texto("idle");
    assert!(j.motor.videos.is_empty());
}

#[test]
fn o_erro_chega_ao_estado_e_tocar_tenta_de_novo() {
    let _vez = vez();
    let erro = Erro::new(TipoDeErro::Biblioteca, "falta a libmpv");
    let falha = Falso::novo(Filme {
        erro: Some(erro),
        ..Filme::de(10.0)
    });
    usar_motor(falha.motor());
    let mut j = Janela::nova("erro", &TELA.replace("NOME", "erro"));
    j.quadro();
    j.ate("não falhou", |j| {
        j.textos()
            .iter()
            .any(|t| t.contains("[erro ") && t.contains("falta a libmpv"))
    });
    assert!(j.textos().iter().any(|t| t.starts_with("error ")));
    assert!(!j.textos().iter().any(|t| t.contains("[abriu")));
    // O motor já existe nesta sessão, e segue falhando: basta que tenha tentado.
    let antes = retrato("erro").unwrap().abertura;
    j.clica("video:play:erro");
    assert!(retrato("erro").unwrap().abertura > antes);
}

#[test]
fn so_o_que_mudou_no_markup_vira_comando() {
    let _vez = vez();
    let f = filme();
    let no = VideoNode {
        name: "muda".into(),
        src: "http://127.0.0.1/a.mkv".into(),
        volume: "0.9".into(),
        ..VideoNode::default()
    };
    montar(&(&no).into());
    let fim = Instant::now() + PRAZO;
    while !retrato("muda").unwrap().aberta && Instant::now() < fim {
        std::thread::sleep(Duration::from_millis(2));
    }
    // Sem `autoplay`, abre pausada.
    assert_eq!(retrato("muda").unwrap().estado["status"], "paused");
    set_volume("muda", 0.2);
    montar(
        &(&VideoNode {
            speed: "1.5".into(),
            ..no.clone()
        })
            .into(),
    );
    let volumes = || {
        f.comandos()
            .iter()
            .filter(|c| matches!(c, Comando::Volume(_)))
            .count()
    };
    while !f.comandos().contains(&Comando::Velocidade(1.5)) && Instant::now() < fim {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(f.comandos().contains(&Comando::Velocidade(1.5)));
    assert_eq!(volumes(), 1, "o volume da pessoa voltou ao do markup");
    fechar("muda");
}

#[test]
fn as_legendas_vao_do_markup_a_sessao() {
    let _vez = vez();
    let f = filme();
    let no = VideoNode {
        name: "leg".into(),
        src: "http://127.0.0.1/a.mkv".into(),
        subtitles: "forced".into(),
        subtitle_sidecar: "false".into(),
        subtitle_delay: "0.5".into(),
        subtitle_style: r##"{ "size": 1.4, "color": "#FFFF00", "font": "mono" }"##.into(),
        subtitle_inset: "50".into(),
        ..VideoNode::default()
    };
    montar(&(&no).into());
    let fim = Instant::now() + PRAZO;
    let espera = |o_que: &str, basta: &dyn Fn() -> bool| {
        while !basta() {
            assert!(Instant::now() < fim, "{o_que}: {:?}", f.comandos());
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    espera("abrir", &|| retrato("leg").unwrap().aberta);
    let m = f.midia().unwrap();
    assert!(!m.legendas_ao_lado);
    assert_eq!(m.legenda_inicial, glacier_media::LegendaInicial::SoForcada);
    assert_eq!(m.atraso_da_legenda, 0.5);
    let e = m.estilo_da_legenda;
    assert_eq!(
        (e.tamanho, e.cor, e.fonte.as_str()),
        (1.4, [255, 255, 0, 255], "monospace")
    );

    // Os pontos cobertos viram a parte do vídeo que eles são, no tamanho desenhado.
    olhar_do_teste("leg", 200.0);
    espera("recuo", &|| {
        f.comandos().contains(&Comando::RecuoDaLegenda(0.25))
    });

    // O estilo muda ao vivo.
    let no = VideoNode {
        subtitle_style: String::new(),
        ..no
    };
    montar(&(&no).into());
    espera("estilo", &|| {
        f.comandos()
            .contains(&Comando::EstiloDaLegenda(Box::default()))
    });
    aplica_acao("video:subtitle_delay_by:leg:-0.1", None);
    espera("atraso", &|| {
        retrato("leg").unwrap().estado["subtitle_delay"] == 0.4
    });
    // O arquivo do `filedrop` chega como o valor, com os `:` que tiver.
    aplica_acao("video:add_subtitle:leg", Some("/a:b/x.srt"));
    espera("somar", &|| {
        f.comandos().iter().any(|c| {
            matches!(c, Comando::AdicionarLegenda { arquivo, codificacao: None, selecionar: true, .. }
                if arquivo.to_str() == Some("/a:b/x.srt"))
        })
    });
    aplica_acao("video:subtitle_encoding:leg:windows-1251", None);
    aplica_acao("video:subtitle_encoding:leg:auto", None);
    espera("codificação", &|| {
        let c = f.comandos();
        c.contains(&Comando::CodificacaoDaLegenda(Some("windows-1251".into())))
            && c.contains(&Comando::CodificacaoDaLegenda(None))
    });
    fechar("leg");
}

#[test]
fn listas_e_encaixe() {
    assert_eq!(lista("pt-BR, pt,en"), ["pt-BR", "pt", "en"]);
    assert_eq!(lista(r#"["pt-BR","en"]"#), ["pt-BR", "en"]);
    assert!(lista("").is_empty());
    assert_eq!(Encaixe::ler("Cover"), Some(Encaixe::Cover));
    assert_eq!(Encaixe::ler("esticado"), None);
}

#[test]
fn a_posicao_espera_um_quadro_sair() {
    let _um = vez();
    let mut fila = super::avisos();
    let mut chegou = || {
        iced::futures::FutureExt::now_or_never(fila.next())
            .flatten()
            .is_some_and(|(nome, a)| nome == "p" && a == Acontecimento::Estado)
    };
    quadros::soltar_posicao("p");
    assert!(!chegou(), "um quadro sem posição nova não refaz a tela");
    quadros::adiar_posicao("p");
    assert!(!chegou());
    quadros::soltar_posicao("p");
    assert!(chegou());
    // Sem quadro nenhum (é só som), a seguinte solta a anterior.
    quadros::adiar_posicao("p");
    quadros::adiar_posicao("p");
    assert!(chegou());
    assert!(!chegou());
}

#[test]
fn um_quadro_novo_redesenha_sem_mandar_mensagem() {
    let _um = vez();
    let mut acoes = iced_runtime::task::into_stream(quadros::no_ritmo::<()>()).unwrap();
    let mut proxima = || {
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        (0..4).find_map(|_| match acoes.poll_next_unpin(&mut cx) {
            std::task::Poll::Ready(a) => a,
            _ => None,
        })
    };
    assert!(proxima().is_none());
    quadros::redesenhar();
    quadros::redesenhar();
    use iced_runtime::{Action, window::Action::RedrawAll};
    assert!(matches!(proxima(), Some(Action::Window(RedrawAll))));
}
