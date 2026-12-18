//! Área segura nativa (`safearea`) e plataforma (`@media.platform`).
//!
//! O app roda por trás das barras do Android, então um container `safearea`
//! reserva o espaço real do sistema. Os insets chegam do backend Android;
//! fora do Android são sempre zero, e o `glacier test` pode injetar valores
//! para avaliar a árvore sem abrir janela.

use std::sync::atomic::{AtomicU32, Ordering};

/// Insets do sistema, em px lógicos.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl Insets {
    pub const ZERO: Self = Self {
        top: 0.0,
        bottom: 0.0,
        left: 0.0,
        right: 0.0,
    };

    pub fn padding(&self, sides: [bool; 4]) -> String {
        // O parser do motor espera `top right bottom left` (ordem do CSS).
        let lado = |on: bool, inset: f32| if on { inset } else { 0.0 };
        let top = lado(sides[0], self.top);
        let right = lado(sides[1], self.right);
        let bottom = lado(sides[2], self.bottom);
        let left = lado(sides[3], self.left);
        format!("{top} {right} {bottom} {left}")
    }
}

static TOP: AtomicU32 = AtomicU32::new(0);
static BOTTOM: AtomicU32 = AtomicU32::new(0);
static LEFT: AtomicU32 = AtomicU32::new(0);
static RIGHT: AtomicU32 = AtomicU32::new(0);

/// Injeta os insets lidos pela camada Android/JNI. `None` deixa o lado em zero.
/// Escala (density) e atualização em rotação/teclado são responsabilidade do
/// backend; o motor só expõe os px lógicos já prontos.
pub fn set(insets: Insets) {
    TOP.store(insets.top.max(0.0).to_bits(), Ordering::Relaxed);
    BOTTOM.store(insets.bottom.max(0.0).to_bits(), Ordering::Relaxed);
    LEFT.store(insets.left.max(0.0).to_bits(), Ordering::Relaxed);
    RIGHT.store(insets.right.max(0.0).to_bits(), Ordering::Relaxed);
}

pub fn current() -> Insets {
    #[cfg(target_os = "android")]
    if let Some(insets) = crate::android::insets_reais() {
        return insets;
    }
    let u = |a: &AtomicU32| f32::from_bits(a.load(Ordering::Relaxed));
    Insets {
        top: u(&TOP),
        bottom: u(&BOTTOM),
        left: u(&LEFT),
        right: u(&RIGHT),
    }
}
