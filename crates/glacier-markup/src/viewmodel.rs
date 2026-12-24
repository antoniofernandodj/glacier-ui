//! O que um `.vm.luau` declara, e quem o lê para o dessugar. A leitura de verdade (a VM
//! do Luau) é do motor.

use std::sync::Arc;

/// Um campo do `state` do ViewModel: nome, padrão como texto e o nome do tipo — as
/// mesmas palavras (`string`|`number`|`bool`|`list`|`object`) que `tipo_do_valor`,
/// em [`crate::gv`], deduz de um `state { }` escrito no `.gv`.
#[derive(Debug, Clone)]
pub struct Campo {
    pub nome: String,
    pub default: String,
    pub tipo: String,
}

/// O que um `.vm.luau` declara, na parte que o motor precisa antes de haver Lua na
/// jogada: os nomes (para o dessugar materializar e para o `check` conferir) e o
/// caminho do módulo (para a VM da tela carregá-lo).
/// Um comando do ViewModel, na parte que o motor precisa ANTES de haver Lua: se ele
/// tem `can` (e portanto desabilita o botão sozinho e bloqueia o despacho) e se tem
/// `validate` (e portanto marca a tentativa e roda os validadores antes do `run`).
#[derive(Debug, Clone)]
pub struct Comando {
    pub nome: String,
    pub tem_can: bool,
    /// `true` para `validate = true`, ou a lista de campos em `validate = { … }`.
    pub valida: Valida,
}

/// Uma consulta de `queries`. O `run` e o `debounce` só interessam à VM da tela.
#[derive(Debug, Clone)]
pub struct Consulta {
    pub nome: String,
    /// O que refaz a consulta quando muda: campo do `state`, `computed` ou prop.
    pub chaves: Vec<String>,
}

/// O valor de uma consulta que ainda não começou — a mesma forma que o prelúdio grava.
pub const CONSULTA_INICIAL: &str = r#"{"error":"","refreshing":false,"status":"loading"}"#;

#[derive(Debug, Clone, PartialEq)]
pub enum Valida {
    Nada,
    Tudo,
    Campos(Vec<String>),
}

impl Valida {
    pub fn sim(&self) -> bool {
        !matches!(self, Valida::Nada)
    }
}

#[derive(Debug, Clone)]
pub struct Declaracao {
    /// O `.vm.luau` já resolvido contra o arquivo que o declarou, na forma de
    /// chave do `AssetSource`.
    pub arquivo: String,
    /// O texto do módulo. Guarda-lo aqui é o que deixa a VM da tela carregar o
    /// ViewModel sem o `LuauComponent` conhecer o `AssetSource` — e o chunk é nomeado
    /// por este arquivo, que é o que faz um `require` relativo dele resolver no
    /// diretório certo.
    pub fonte: Arc<str>,
    pub estado: Vec<Campo>,
    pub derivados: Vec<String>,
    /// Os derivados que vêm de um `store`, com a chave de cada um: são os que aceitam
    /// vínculo de widget.
    pub chaves: Vec<(String, String)>,
    /// Os campos dos stores com o padrão e o tipo (o `glacier check --tipos` gera o
    /// tipo do `vm` com eles).
    pub campos_store: Vec<Campo>,
    pub validadores: Vec<String>,
    pub comandos: Vec<Comando>,
    /// As consultas assíncronas (`queries`).
    pub consultas: Vec<Consulta>,
    /// Nomes de prop que, mudando, devolvem o estado ao padrão.
    pub reset_on: Vec<String>,
    pub tem_init: bool,
    /// O módulo lê o `ctx` global em algum lugar fora de comentário. O rastreio de
    /// dependências só enxerga o que passa pelo `vm`; quem lê o global não pode ser
    /// pulado, porque a mudança dele é invisível ao motor. Ver `docs/PLANO_VIEWMODEL.md`.
    pub le_global: bool,
}

/// `true` se o texto usa o identificador `ctx` fora de comentário de linha. Conservador
/// de propósito: uma palavra `ctx` numa string também conta, e o custo é só perder o
/// atalho de pular passadas daquele ViewModel.
pub fn usa_ctx_global(fonte: &str) -> bool {
    fonte.lines().any(|linha| {
        let codigo = linha.split("--").next().unwrap_or("");
        let bytes = codigo.as_bytes();
        codigo.match_indices("ctx").any(|(i, _)| {
            let antes = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let fim = i + 3;
            let depois =
                fim >= bytes.len() || !(bytes[fim].is_ascii_alphanumeric() || bytes[fim] == b'_');
            antes && depois
        })
    })
}

impl Declaracao {
    pub fn e_comando(&self, nome: &str) -> bool {
        self.comandos.iter().any(|c| c.nome == nome)
    }

    pub fn comando(&self, nome: &str) -> Option<&Comando> {
        self.comandos.iter().find(|c| c.nome == nome)
    }

    pub fn e_derivado(&self, nome: &str) -> bool {
        self.derivados.iter().any(|d| d == nome)
    }

    pub fn e_consulta(&self, nome: &str) -> bool {
        self.consultas.iter().any(|c| c.nome == nome)
    }

    /// A consulta que uma ação refaz: `produtos.reload()` chega ao despacho como
    /// `produtos:reload`, a forma de toda ação com ponto.
    pub fn recarga<'a>(&self, acao: &'a str) -> Option<&'a str> {
        let (nome, metodo) = acao.split_once(':')?;
        (metodo == "reload" && self.e_consulta(nome)).then_some(nome)
    }

    /// Há o que recalcular a cada passada: derivado, `can`, validador ou as chaves de uma
    /// consulta.
    pub fn tem_calculo(&self) -> bool {
        !self.derivados.is_empty() || self.tem_status() || !self.consultas.is_empty()
    }

    /// Há `can` ou `errors` para a passada de status escrever.
    pub fn tem_status(&self) -> bool {
        !self.validadores.is_empty() || self.comandos.iter().any(|c| c.tem_can)
    }

    /// Os comandos que têm `can`: é o que o dessugar escreve no nó `viewmodel` para o
    /// `eval` desabilitar o botão sozinho.
    pub fn can(&self) -> Vec<String> {
        self.comandos
            .iter()
            .filter(|c| c.tem_can)
            .map(|c| c.nome.clone())
            .collect()
    }
}

/// Quem consegue ler um `.vm.luau` a partir do `src` escrito num `resources`. É o
/// furo que o `desugar` (puro texto) abre para os arquivos sem o parser importar
/// `AssetSource`: `crate::asset_source::read_markup` passa `ComAssets`, e um
/// template embutido em Rust passa [`SemLeitura`] — caso em que declarar um
/// `viewmodel` é erro, e não estado vazio.
pub trait Leitura {
    /// `false` para as ferramentas que olham só o texto do `.gv`: sem onde ler, o
    /// `viewmodel` fica como está em vez de ser erro.
    fn obrigatoria(&self) -> bool {
        true
    }

    /// `Ok(None)` = não há onde ler o `src`. `Err` = há, mas o módulo é inválido.
    fn ler(&self, src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String>;

    /// O ViewModel escrito DENTRO do `.gv` (`viewmodel { … }`). Devolve a chave sob a
    /// qual a declaração fica registrada — o que o `viewmodel(src = …)` carrega no lugar
    /// do caminho de um arquivo. `Ok(None)` = não há de onde resolver o `require`.
    /// `linha` é a linha do `.gv` onde o corpo começa, para o erro do Luau apontar para
    /// o `.gv` e não para um arquivo que não existe.
    fn ler_inline(
        &self,
        _corpo: &str,
        _linha: u32,
    ) -> std::result::Result<Option<(String, Arc<Declaracao>)>, String> {
        Ok(None)
    }
}

/// Nenhum lugar de onde ler: o `.gv` não veio de um arquivo.
pub struct SemLeitura;

impl Leitura for SemLeitura {
    fn ler(&self, _src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String> {
        Ok(None)
    }
}

/// A leitura das ferramentas de texto (`fmt`, migrações): não há arquivo, e não faz
/// falta.
pub struct SoTexto;

impl Leitura for SoTexto {
    fn obrigatoria(&self) -> bool {
        false
    }

    fn ler(&self, _src: &str) -> std::result::Result<Option<Arc<Declaracao>>, String> {
        Ok(None)
    }
}
