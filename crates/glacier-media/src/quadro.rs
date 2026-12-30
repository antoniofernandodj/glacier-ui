use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::Erro;
use crate::motor::Pintor;

pub(crate) fn trancar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Em pixels de verdade, já com a escala da tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tamanho {
    pub largura: u32,
    pub altura: u32,
}

impl Tamanho {
    /// Fica entre 1 e 8192 em cada lado.
    pub fn new(largura: u32, altura: u32) -> Self {
        Self {
            largura: largura.clamp(1, 8192),
            altura: altura.clamp(1, 8192),
        }
    }

    /// Reduz, na mesma proporção, até caber em `linhas`.
    pub fn no_maximo(self, linhas: u32) -> Self {
        if self.altura <= linhas {
            return self;
        }
        let largura = u64::from(self.largura) * u64::from(linhas) / u64::from(self.altura);
        Self::new(largura as u32, linhas)
    }
}

/// Um quadro pronto, com 4 bytes por pixel: R, G, B e um que não vale nada.
#[derive(Default)]
pub struct Quadro {
    pub tamanho: Tamanho,
    /// Bytes por linha. Pode ser mais que `largura * 4`.
    pub passo: usize,
    /// Cresce a cada quadro. Zero é "ainda não há quadro".
    pub numero: u64,
    /// Quando ficou pronto.
    pub pronto: Option<Instant>,
    /// Quanto custou pintá-lo.
    pub custo: Duration,
    pub pixels: Vec<u8>,
}

/// O mais que se espera por uma hora: a mpv entrega 50 ms antes.
const ESPERA: Duration = Duration::from_millis(100);

/// O quadro mais novo da sessão. Ler é trocar um ponteiro.
#[derive(Clone, Default)]
pub struct Tela(Arc<Mutex<Arc<Quadro>>>);

impl Tela {
    pub fn atual(&self) -> Arc<Quadro> {
        trancar(&self.0).clone()
    }

    pub(crate) fn limpar(&self) {
        *trancar(&self.0) = Arc::default();
    }
}

/// Reaproveita os buffers: na prática são três, e nenhum quadro aloca.
#[derive(Default)]
pub(crate) struct Estudio {
    buffers: Vec<Arc<Quadro>>,
    numero: u64,
}

impl Estudio {
    pub fn pintar(
        &mut self,
        pintor: &mut dyn Pintor,
        tamanho: Tamanho,
        hora: Option<Instant>,
        tela: &Tela,
    ) -> Result<(), Erro> {
        let livre = self.buffers.iter().position(|b| Arc::strong_count(b) == 1);
        let mut quadro = livre
            .and_then(|i| Arc::try_unwrap(self.buffers.swap_remove(i)).ok())
            .unwrap_or_default();
        // A libmpv pede linhas alinhadas em 64 bytes para usar o caminho rápido.
        let passo = (tamanho.largura as usize * 4).next_multiple_of(64);
        quadro.pixels.resize(passo * tamanho.altura as usize, 0);
        let comeco = Instant::now();
        pintor.pintar(tamanho, passo, &mut quadro.pixels)?;
        quadro.custo = comeco.elapsed();
        if let Some(hora) = hora {
            let falta = hora.saturating_duration_since(Instant::now());
            std::thread::sleep(falta.min(ESPERA));
        }
        self.numero += 1;
        quadro.tamanho = tamanho;
        quadro.passo = passo;
        quadro.numero = self.numero;
        quadro.pronto = Some(Instant::now());
        let quadro = Arc::new(quadro);
        self.buffers.push(quadro.clone());
        *trancar(&tela.0) = quadro;
        // Uma troca de tamanho com quem mostra atrasado pode ter criado mais.
        if self.buffers.len() > 4 {
            self.buffers.retain(|b| Arc::strong_count(b) > 1);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Liso;
    impl Pintor for Liso {
        fn tem_novo(&mut self) -> bool {
            true
        }
        fn pintar(&mut self, t: Tamanho, passo: usize, destino: &mut [u8]) -> Result<(), Erro> {
            assert_eq!(destino.len(), passo * t.altura as usize);
            Ok(())
        }
        fn pular(&mut self) {}
    }

    #[test]
    fn tres_buffers_bastam_e_o_que_esta_em_uso_nao_muda() {
        let (tela, mut estudio) = (Tela::default(), Estudio::default());
        let tamanho = Tamanho::new(100, 10);
        let mut em_uso = tela.atual();
        for n in 1..50 {
            estudio.pintar(&mut Liso, tamanho, None, &tela).unwrap();
            assert!(em_uso.numero < n);
            if n % 2 == 0 {
                em_uso = tela.atual();
            }
        }
        assert!(estudio.buffers.len() <= 3, "{}", estudio.buffers.len());
        assert_eq!(em_uso.passo % 64, 0);
    }

    #[test]
    fn o_teto_de_linhas_mantem_a_proporcao() {
        assert_eq!(
            Tamanho::new(3840, 2160).no_maximo(1080),
            Tamanho::new(1920, 1080)
        );
        assert_eq!(
            Tamanho::new(1600, 900).no_maximo(1080),
            Tamanho::new(1600, 900)
        );
        assert_eq!(
            Tamanho::new(0, 99999),
            Tamanho {
                largura: 1,
                altura: 8192
            }
        );
    }
}
