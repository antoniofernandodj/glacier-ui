//! Quando a janela redesenha: a cada quadro do vídeo, na hora dele.

use std::collections::BTreeSet;
use std::sync::Mutex;

use super::{Acontecimento, contar, trancar};

type Batidas = iced::futures::channel::mpsc::Sender<()>;
static QUADROS: Mutex<Option<Batidas>> = Mutex::new(None);

/// Redesenha as janelas a cada quadro, enquanto viver. Não passa pelo `update` nem refaz a tela: é
/// uma ação do `iced`, e não uma mensagem. Uma por vez: a nova encerra a anterior.
pub(crate) fn no_ritmo<M: Send + 'static>() -> iced::Task<M> {
    use iced_runtime::{Action, task, window};
    let (envia, recebe) = iced::futures::channel::mpsc::channel(0);
    *trancar(&QUADROS) = Some(envia);
    iced::Task::stream(recebe).then(|()| task::effect(Action::Window(window::Action::RedrawAll)))
}

/// Há um quadro novo. Se o anterior ainda não foi atendido, um pedido só vale pelos dois.
pub(super) fn redesenhar() {
    if let Some(q) = &mut *trancar(&QUADROS) {
        let _ = q.try_send(());
    }
}

/// Quem tem posição nova que a tela ainda não sabe.
static POSICOES: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Avisar a posição refaz e redesenha a tela. Se isso cair pouco antes de um quadro do vídeo, a tela
/// só o mostra um ciclo depois, e o olho vê. Então a posição espera o próximo quadro sair, e usa a
/// folga até o seguinte.
pub(super) fn adiar_posicao(nome: &str) {
    // A anterior ainda espera: não vem quadro (é só som, ou ninguém está olhando).
    if !trancar(&POSICOES).insert(nome.to_string()) {
        soltar_posicao(nome);
    }
}

/// Um quadro de `nome` acaba de ir para a tela.
pub(super) fn soltar_posicao(nome: &str) {
    if trancar(&POSICOES).remove(nome) {
        contar(nome, Acontecimento::Estado);
    }
}
