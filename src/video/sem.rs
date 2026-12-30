//! O `video` de um build sem a feature `video`, ou do navegador: a mesma API, e um erro que diz o
//! que falta.

use super::{Acontecimento, Legenda, Montagem, Retrato, estado_ocioso, faixas_vazias};

pub(crate) const ERRO: &str = if cfg!(target_arch = "wasm32") {
    "o `video` ainda não toca no navegador"
} else {
    "este app foi compilado sem a feature `video` do glacier-ui"
};

pub(crate) fn montar(_: &Montagem) -> Vec<Acontecimento> {
    vec![Acontecimento::Estado, Acontecimento::Falhou]
}

pub(super) fn existe(_: &str) -> bool {
    false
}
pub(super) fn fechar(_: &str) {}

pub fn retrato(_: &str) -> Option<Retrato> {
    Some(Retrato {
        estado: estado_ocioso(ERRO),
        aberta: false,
        abertura: 0,
    })
}
pub fn tracks(_: &str) -> serde_json::Value {
    faixas_vazias()
}
pub(crate) fn conferir_quem_olha(_: &str) {}
pub(crate) fn no_ritmo<M>() -> iced::Task<M> {
    iced::Task::none()
}

pub fn play(_: &str) {}
pub fn pause(_: &str) {}
pub fn toggle(_: &str) {}
pub fn stop(_: &str) {}
pub fn toggle_mute(_: &str) {}
pub fn seek(_: &str, _: f64) {}
pub fn skip(_: &str, _: f64) {}
pub fn set_volume(_: &str, _: f64) {}
pub fn set_speed(_: &str, _: f64) {}
pub fn volume_by(_: &str, _: f64) {}
pub fn speed_by(_: &str, _: i32) {}
pub fn next_audio(_: &str) {}
pub fn toggle_subtitles(_: &str) {}
pub fn set_muted(_: &str, _: bool) {}
pub fn set_loop(_: &str, _: bool) {}
pub fn set_subtitle_delay(_: &str, _: f64) {}
pub fn select(_: &str, _: &str, _: Option<i64>) -> Result<(), String> {
    Ok(())
}
pub fn subtitle_delay_by(_: &str, _: f64) {}
pub fn set_subtitle_encoding(_: &str, _: &str) {}
pub fn add_subtitle(_: &str, _: &str, _: Legenda) {}
pub(crate) fn pasta_do_video(_: &str) -> Option<String> {
    None
}

/// Se dá para tocar vídeo aqui; senão, o que falta.
pub fn available() -> Result<(), String> {
    Err(ERRO.to_string())
}

#[cfg(test)]
mod testes {
    use crate::{EngineMessage, GlacierUI};

    #[test]
    fn sem_a_feature_o_estado_e_a_acao_dizem_o_erro() {
        let d = std::env::temp_dir().join("glacier_video_sem");
        std::fs::create_dir_all(&d).unwrap();
        let arquivo = d.join("tela.gv");
        let tela = "component {\n  resources {\n    link(rel = import, href = \"peca.component.gv\", as = Peca)\n    script(src = \"tela.luau\")\n  }\n  column { Peca() }\n}\n";
        std::fs::write(&arquivo, tela).unwrap();
        std::fs::write(d.join("tela.luau"), "function nada() end\n").unwrap();
        std::fs::write(
            d.join("peca.component.gv"),
            r#"component {
  viewmodel {
    return {
      state = { filme = {}, viu = "" },
      commands = { falhou = function(vm) vm.viu = vm.filme.status end },
    }
  }
  column {
    video(name = f, src = "a.mkv", ::state = @filme, on_error = falhou())
    text(@viu)
  }
}
"#,
        )
        .unwrap();
        let mut motor = GlacierUI::new();
        motor
            .register_component("tela", arquivo.to_str().unwrap())
            .unwrap();
        motor.navigate_to("tela");
        motor.reevaluate_all().unwrap();
        let no = crate::video::VideoNode {
            name: "f".into(),
            ..achar(motor.evaluated("tela").unwrap()).unwrap()
        };
        let m = crate::video::Montagem::from(&no).into();
        let _ = motor.dispatch(&EngineMessage::VideoMontado(m));
        let tela = format!("{:?}", motor.evaluated("tela").unwrap());
        assert!(tela.contains(r#"content: "error""#), "{tela}");
    }

    fn achar(no: &crate::UiNode) -> Option<crate::video::VideoNode> {
        if let crate::NodeType::Video(v) = &no.kind {
            return Some((**v).clone());
        }
        no.children.iter().find_map(achar)
    }
}
