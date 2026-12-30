use std::sync::Arc;

use crate::{Aviso, Comando, Fabrica, Midia, Sessao};

type Avisar = Arc<dyn Fn(&str, Aviso) + Send + Sync>;

/// Sessões por nome. Só uma tem som: a última que abriu ou tocou.
pub struct Sessoes {
    fabrica: Fabrica,
    avisar: Avisar,
    /// A última tem o som.
    abertas: Vec<Aberta>,
}

struct Aberta {
    nome: String,
    sessao: Sessao,
    /// Toca junto com as outras.
    junto: bool,
}

impl Sessoes {
    pub fn nova(fabrica: Fabrica, avisar: impl Fn(&str, Aviso) + Send + Sync + 'static) -> Self {
        Self {
            fabrica,
            avisar: Arc::new(avisar),
            abertas: vec![],
        }
    }

    /// Abre na sessão desse nome, que nasce se não existir. Com `junto`, ela não tira o som das
    /// outras nem perde o seu.
    pub fn abrir(&mut self, nome: &str, midia: Midia, junto: bool) {
        if self.obter(nome).is_none() {
            let (avisar, dono) = (self.avisar.clone(), nome.to_string());
            let sessao = Sessao::nova(self.fabrica.clone(), move |a| avisar(&dono, a));
            self.abertas.push(Aberta {
                nome: nome.into(),
                sessao,
                junto,
            });
        }
        for a in self.abertas.iter_mut().filter(|a| a.nome == nome) {
            a.junto = junto;
        }
        self.dar_som(nome);
        if let Some(s) = self.obter(nome) {
            s.abrir(midia);
        }
    }

    pub fn obter(&self, nome: &str) -> Option<&Sessao> {
        self.abertas
            .iter()
            .find(|a| a.nome == nome)
            .map(|a| &a.sessao)
    }

    /// `false` se não há sessão com esse nome.
    pub fn comando(&mut self, nome: &str, comando: Comando) -> bool {
        if matches!(comando, Comando::Tocar | Comando::Alternar) {
            self.dar_som(nome);
        }
        self.obter(nome).map(|s| s.comando(comando)).is_some()
    }

    /// Fecha sem esperar. O som volta para a que tocava antes.
    pub fn fechar(&mut self, nome: &str) {
        self.abertas.retain(|a| a.nome != nome);
        self.repartir();
    }

    pub fn nomes(&self) -> impl Iterator<Item = &str> {
        self.abertas.iter().map(|a| a.nome.as_str())
    }

    fn dar_som(&mut self, nome: &str) {
        if let Some(i) = self.abertas.iter().position(|a| a.nome == nome) {
            let a = self.abertas.remove(i);
            self.abertas.push(a);
            self.repartir();
        }
    }

    fn repartir(&self) {
        let dona = self.abertas.iter().rposition(|a| !a.junto);
        for (i, a) in self.abertas.iter().enumerate() {
            a.sessao.com_som(a.junto || Some(i) == dona);
        }
    }
}
