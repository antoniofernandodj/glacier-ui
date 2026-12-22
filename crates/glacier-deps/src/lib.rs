//! As bibliotecas de UI de um app glacier-ui: a chave `deps` do `glacier.jsonc`,
//! a cópia em `.glacier/libs/` e o commit fixado em `.glacier/glacier.lock`.
//!
//! O download só acontece por comando (`glacier add`, `glacier deps sync`) ou no
//! build, nunca com o app rodando. A pasta e o lock são feitos para o commit do
//! app: com eles em dia, nada aqui usa a rede. Ver
//! `docs/PLANO_EXTENSIBILIDADE.md`.

pub mod json;

use json::Valor;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

/// O arquivo do projeto onde a chave `deps` mora.
pub const CONFIG: &str = "glacier.jsonc";
/// O manifesto que toda biblioteca tem na raiz.
pub const MANIFESTO: &str = "glacier-lib.toml";
const LIBS: &str = ".glacier/libs";
const LOCK: &str = ".glacier/glacier.lock";
/// O arquivo, dentro de cada cópia, com o commit de onde ela saiu. É o que deixa
/// conferir a pasta contra o lock sem rede: um `git pull` pode trazer o lock novo e
/// deixar a pasta velha (se ela estiver no `.gitignore`).
const CARIMBO: &str = ".glacier-commit";

/// O que se copia de um repositório: markup, script, imagem, fonte e texto. O
/// resto (código nativo, binário, configuração de CI) não teria uso no app e só
/// encheria o diff que alguém precisa revisar.
const EXTENSOES: &[&str] = &[
    "gv", "gss", "luau", "lua", "json", "toml", "md", "txt", "svg", "png", "jpg", "jpeg", "webp",
    "ttf", "otf", "woff2",
];

type Res<T> = Result<T, String>;

// ── a origem: `github:dono/repo@ref` ─────────────────────────────────────────

/// De onde vem uma biblioteca.
#[derive(Debug, Clone, PartialEq)]
pub struct Origem {
    pub dono: String,
    pub repo: String,
    /// Tag, branch ou commit. `None`: o branch padrão.
    pub referencia: Option<String>,
}

impl Origem {
    /// Aceita `dono/repo`, `dono/repo.git`, `github:dono/repo`, a URL do GitHub e a
    /// forma SSH, cada uma com `@ref` opcional no fim.
    pub fn ler(texto: &str) -> Res<Self> {
        let texto = texto.trim();
        let resto = [
            "github:",
            "https://github.com/",
            "http://github.com/",
            "ssh://git@github.com/",
            "git@github.com:",
            "github.com/",
        ]
        .iter()
        .find_map(|p| texto.strip_prefix(p))
        .unwrap_or(texto);
        let erro = || {
            format!(
                "`{texto}` não é um repositório do GitHub: escreva `dono/repo` ou `dono/repo@v1.2.0`"
            )
        };
        let (caminho, referencia) = match resto.split_once('@') {
            Some((c, r)) => (c, Some(r)),
            None => (resto, None),
        };
        let caminho = caminho.trim_end_matches('/');
        let caminho = caminho.strip_suffix(".git").unwrap_or(caminho);
        let (dono, repo) = caminho.split_once('/').ok_or_else(erro)?;
        // Vão para a linha de comando do `git` e para uma URL: só o que o GitHub
        // aceita num nome, e nada que comece por `-` (seria lido como opção).
        let nome_ok = |s: &str| {
            !s.is_empty()
                && !s.starts_with(['-', '.'])
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        };
        if !nome_ok(dono) || !nome_ok(repo) {
            return Err(erro());
        }
        if let Some(r) = referencia {
            let ok = !r.is_empty()
                && !r.starts_with('-')
                && !r.contains("..")
                && r.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/' | b'+')
                });
            if !ok {
                return Err(format!("`{r}` não é uma tag, um branch nem um commit"));
            }
        }
        Ok(Self {
            dono: dono.to_string(),
            repo: repo.to_string(),
            referencia: referencia.map(str::to_string),
        })
    }

    /// `github:dono/repo`, sem a referência.
    pub fn fonte(&self) -> String {
        format!("github:{}/{}", self.dono, self.repo)
    }

    /// A forma que vai para o `glacier.jsonc`.
    pub fn canonica(&self) -> String {
        match &self.referencia {
            Some(r) => format!("{}@{r}", self.fonte()),
            None => self.fonte(),
        }
    }
}

/// Uma entrada da chave `deps`.
#[derive(Debug, Clone, PartialEq)]
pub struct Dep {
    pub nome: String,
    pub origem: Origem,
}

/// Uma biblioteca no `glacier.lock`.
#[derive(Debug, Clone, PartialEq)]
struct Travada {
    nome: String,
    fonte: String,
    pedida: String,
    commit: String,
}

/// O que um `add` ou `sync` trouxe.
#[derive(Debug, Clone, PartialEq)]
pub struct Baixada {
    pub nome: String,
    pub origem: Origem,
    pub commit: String,
}

/// O nome vira pasta e prefixo de `href`; a regra é a mesma do motor.
fn nome_valido(nome: &str) -> bool {
    !nome.is_empty()
        && nome
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

// ── o projeto ────────────────────────────────────────────────────────────────

/// Um projeto glacier e como falar com o GitHub por ele.
#[derive(Debug, Clone)]
pub struct Projeto {
    raiz: PathBuf,
    base_url: String,
    prazo: Duration,
}

impl Projeto {
    pub fn new(raiz: impl Into<PathBuf>) -> Self {
        Self {
            raiz: raiz.into(),
            base_url: "https://github.com".to_string(),
            prazo: Duration::from_secs(60),
        }
    }

    /// O tempo máximo de cada chamada ao `git`.
    pub fn prazo(mut self, prazo: Duration) -> Self {
        self.prazo = prazo;
        self
    }

    /// As bibliotecas declaradas. Sem `glacier.jsonc`, nenhuma.
    pub fn deps(&self) -> Res<Vec<Dep>> {
        let caminho = self.raiz.join(CONFIG);
        let texto = match fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("lendo {}: {e}", caminho.display())),
        };
        deps_do_texto(&texto)
    }

    /// As declaradas que não estão na pasta, ou estão em outra versão que a do lock. Só
    /// lê o disco: é o que faz um build em dia não baixar nada.
    pub fn pendentes(&self) -> Res<Vec<Dep>> {
        let lock = self.lock()?;
        let mut deps = self.deps()?;
        deps.retain(|d| !travada(&lock, d).is_some_and(|t| self.instalada(&d.nome, &t.commit)));
        Ok(deps)
    }

    /// Há uma cópia de `nome` na pasta, de qualquer versão.
    pub fn presente(&self, nome: &str) -> bool {
        self.raiz.join(LIBS).join(nome).join(MANIFESTO).is_file()
    }

    /// A cópia de `nome` está na pasta e saiu de `commit`.
    fn instalada(&self, nome: &str, commit: &str) -> bool {
        self.presente(nome)
            && fs::read_to_string(self.raiz.join(LIBS).join(nome).join(CARIMBO))
                .is_ok_and(|c| c.trim() == commit)
    }

    /// Baixa o que falta. Nunca troca a versão do que está no lock: com a pasta
    /// apagada, volta o **mesmo commit**, ainda que a tag tenha sido movida.
    /// Uma falha não impede as outras; saem as baixadas e os erros.
    pub fn sincronizar(&self) -> Res<(Vec<Baixada>, Vec<String>)> {
        if self.pendentes()?.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let obra = Obra::abrir(&self.raiz)?;
        let (mut feitas, mut erros) = (Vec::new(), Vec::new());
        // De novo, já com a trava: outro processo pode ter acabado de baixar.
        for dep in self.pendentes()? {
            let fixado = travada(&self.lock()?, &dep).map(|t| t.commit);
            let baixada = self
                .baixar(&obra, &dep.origem, fixado.as_deref())
                .and_then(|copia| {
                    if copia.nome != dep.nome {
                        return Err(format!(
                            "o {MANIFESTO} dela diz `name = \"{}\"`; use esse nome em `deps`",
                            copia.nome
                        ));
                    }
                    self.instalar(&obra, &dep.origem, copia)
                });
            match baixada {
                Ok(b) => feitas.push(b),
                Err(e) => erros.push(format!("{} ({}): {e}", dep.nome, dep.origem.canonica())),
            }
        }
        Ok((feitas, erros))
    }

    /// `glacier add`: baixa, instala e declara em `deps`. Sem referência, usa a maior
    /// tag de versão; sem tag nenhuma, o branch padrão. Repetir o comando atualiza.
    pub fn adicionar(&self, pedido: &str) -> Res<Baixada> {
        let mut origem = Origem::ler(pedido)?;
        let obra = Obra::abrir(&self.raiz)?;
        if origem.referencia.is_none() {
            origem.referencia = self.maior_tag(&obra, &origem)?;
        }
        let copia = self.baixar(&obra, &origem, None)?;
        let nome = copia.nome.clone();
        if let Some(outra) = self.deps()?.into_iter().find(|d| d.nome == nome)
            && outra.origem.fonte() != origem.fonte()
        {
            return Err(format!(
                "já existe uma biblioteca `{nome}`, de {}; tire-a de `deps` antes de trocar",
                outra.origem.fonte()
            ));
        }
        // O texto novo é montado antes de instalar: um `glacier.jsonc` quebrado não
        // pode deixar a pasta e o lock mudados pela metade.
        let caminho = self.raiz.join(CONFIG);
        let atual = match fs::read_to_string(&caminho) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => "{\n}\n".to_string(),
            Err(e) => return Err(format!("lendo {}: {e}", caminho.display())),
        };
        let novo = json::com_campo(&atual, "deps", &nome, &origem.canonica())
            .map_err(|e| format!("{CONFIG}:{e}"))?;
        let baixada = self.instalar(&obra, &origem, copia)?;
        fs::write(&caminho, novo).map_err(|e| format!("gravando {}: {e}", caminho.display()))?;
        Ok(baixada)
    }

    /// O sync de um `build.rs`. Devolve os avisos; `Err` é para derrubar o build.
    ///
    /// Em desenvolvimento nada derruba: segue com a cópia que houver, ou sem ela (o
    /// motor desenha um aviso no lugar). No release, o que está declarado tem de
    /// estar na pasta, na versão declarada. `so_confere` é para onde não se escreve
    /// no fonte (`cargo package`, CI); `falhou` marca a última falha, para um build
    /// offline não esperar a rede a cada vez.
    pub fn no_build(&self, release: bool, so_confere: bool, falhou: &Path) -> Res<Vec<String>> {
        let mut avisos = Vec::new();
        match self.pendentes() {
            Ok(p) if p.is_empty() => return Ok(avisos),
            Ok(_) => {}
            Err(e) if release => return Err(e),
            Err(e) => return Ok(vec![e]),
        }
        let ha_pouco = fs::metadata(falhou)
            .and_then(|m| m.modified())
            .is_ok_and(|t| idade(t) < Duration::from_secs(300));
        if !so_confere && (release || !ha_pouco) {
            match self.sincronizar() {
                Ok((_, erros)) => avisos = erros,
                Err(e) => avisos.push(e),
            }
            if avisos.is_empty() {
                let _ = fs::remove_file(falhou);
            } else {
                let _ = fs::write(falhou, "");
            }
        }
        // Um `embed_dirs!` da pasta não compila se ela não existir.
        if !so_confere {
            let _ = fs::create_dir_all(self.raiz.join(LIBS));
        }
        for dep in self.pendentes().unwrap_or_default() {
            avisos.push(if self.presente(&dep.nome) {
                format!(
                    "a biblioteca `{}` em {LIBS} não é a versão declarada ({}); rode `glacier deps sync`",
                    dep.nome,
                    dep.origem.canonica()
                )
            } else {
                format!(
                    "a biblioteca `{}` não está em {LIBS}; rode `glacier deps sync`",
                    dep.nome
                )
            });
        }
        if release && !avisos.is_empty() {
            return Err(avisos.join("\n"));
        }
        Ok(avisos)
    }

    /// Os arquivos que, mudando, pedem outra conferência do build.
    pub fn vigiar(&self) -> Vec<PathBuf> {
        let mut v = vec![self.raiz.join(CONFIG)];
        let deps = self.deps().unwrap_or_default();
        if !deps.is_empty() {
            v.push(self.raiz.join(LOCK));
        }
        for d in &deps {
            let pasta = self.raiz.join(LIBS).join(&d.nome);
            v.extend([pasta.join(MANIFESTO), pasta.join(CARIMBO)]);
        }
        v
    }

    /// Os `.gv` que o app pode importar de `nome`, na forma do `href`:
    /// `@ui-kit/stat_card.gv`.
    pub fn componentes(&self, nome: &str) -> Vec<String> {
        fn anda(dir: &Path, prefixo: &str, out: &mut Vec<String>) {
            for e in fs::read_dir(dir).into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if e.path().is_dir() {
                    anda(&e.path(), &format!("{prefixo}{n}/"), out);
                } else if n.ends_with(".gv") {
                    out.push(format!("{prefixo}{n}"));
                }
            }
        }
        let base = self.raiz.join(LIBS).join(nome);
        let manifesto = fs::read_to_string(base.join(MANIFESTO)).unwrap_or_default();
        let pasta = campo_do_manifesto(&manifesto, "components").unwrap_or_default();
        let mut out = Vec::new();
        anda(&base.join(pasta), &format!("@{nome}/"), &mut out);
        out.sort();
        out
    }

    // ── git ──────────────────────────────────────────────────────────────────

    fn url(&self, o: &Origem) -> String {
        format!("{}/{}/{}.git", self.base_url, o.dono, o.repo)
    }

    fn maior_tag(&self, obra: &Obra, o: &Origem) -> Res<Option<String>> {
        let saida = self.git(obra, &["ls-remote", "--tags", "--refs", &self.url(o)])?;
        Ok(maior_versao(saida.lines().filter_map(|l| {
            l.split_once("refs/tags/").map(|(_, tag)| tag.trim())
        })))
    }

    /// Traz um commit só (`--depth 1`) para uma pasta temporária e separa o markup.
    fn baixar(&self, obra: &Obra, o: &Origem, commit: Option<&str>) -> Res<Copia> {
        let clone = obra.pasta.join("clone");
        let limpa = obra.pasta.join("copia");
        for p in [&clone, &limpa] {
            if p.exists() {
                fs::remove_dir_all(p).map_err(|e| e.to_string())?;
            }
        }
        let c = clone.to_string_lossy().into_owned();
        let alvo = commit.or(o.referencia.as_deref()).unwrap_or("HEAD");
        self.git(obra, &["init", "--quiet", &c])?;
        self.git(
            obra,
            &[
                "-C",
                &c,
                "fetch",
                "--quiet",
                "--depth",
                "1",
                &self.url(o),
                alvo,
            ],
        )?;
        self.git(
            obra,
            &["-C", &c, "checkout", "--quiet", "--detach", "FETCH_HEAD"],
        )?;
        let commit = self
            .git(obra, &["-C", &c, "rev-parse", "HEAD"])?
            .trim()
            .to_string();
        let manifesto = fs::read_to_string(clone.join(MANIFESTO)).map_err(|_| {
            format!("o repositório não tem um {MANIFESTO} na raiz, então não é uma biblioteca")
        })?;
        let nome = campo_do_manifesto(&manifesto, "name")
            .filter(|n| nome_valido(n))
            .ok_or_else(|| {
                format!("o {MANIFESTO} precisa de `name = \"…\"` só com a-z, 0-9, `-` e `_`")
            })?;
        copiar_markup(&clone, &limpa).map_err(|e| format!("copiando: {e}"))?;
        // `copiar_markup` pula o que começa por ponto: o carimbo é sempre o nosso.
        fs::write(limpa.join(CARIMBO), format!("{commit}\n")).map_err(|e| e.to_string())?;
        Ok(Copia { nome, commit })
    }

    /// Troca a pasta da biblioteca pela cópia nova e grava o lock.
    fn instalar(&self, obra: &Obra, origem: &Origem, copia: Copia) -> Res<Baixada> {
        let erro = |e: io::Error| format!("instalando `{}`: {e}", copia.nome);
        let mut lock = self.lock()?;
        let destino = self.raiz.join(LIBS).join(&copia.nome);
        fs::create_dir_all(self.raiz.join(LIBS)).map_err(erro)?;
        let velha = obra.pasta.join("velha");
        let havia = destino.exists();
        if havia {
            fs::rename(&destino, &velha).map_err(erro)?;
        }
        if let Err(e) = fs::rename(obra.pasta.join("copia"), &destino) {
            if havia {
                let _ = fs::rename(&velha, &destino);
            }
            return Err(erro(e));
        }
        if havia {
            let _ = fs::remove_dir_all(&velha);
        }
        lock.retain(|t| t.nome != copia.nome);
        lock.push(Travada {
            nome: copia.nome.clone(),
            fonte: origem.fonte(),
            pedida: origem.referencia.clone().unwrap_or_default(),
            commit: copia.commit.clone(),
        });
        lock.sort_by(|a, b| a.nome.cmp(&b.nome));
        fs::write(self.raiz.join(LOCK), escrever_lock(&lock)).map_err(erro)?;
        Ok(Baixada {
            nome: copia.nome,
            origem: origem.clone(),
            commit: copia.commit,
        })
    }

    fn lock(&self) -> Res<Vec<Travada>> {
        match fs::read_to_string(self.raiz.join(LOCK)) {
            Ok(t) => Ok(ler_lock(&t)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(e) => Err(format!("lendo {LOCK}: {e}")),
        }
    }

    /// Roda o `git` sem nunca esperar por alguém: sem pergunta de senha no terminal
    /// ou em janela, e morto no fim do prazo.
    fn git(&self, obra: &Obra, args: &[&str]) -> Res<String> {
        let (out, err) = (obra.pasta.join("saida"), obra.pasta.join("erro"));
        // Em arquivo e não em pipe: um pipe cheio travaria o `git`, e um neto dele
        // segurando a ponta travaria a nossa leitura depois do prazo.
        let arquivo = |p: &Path| fs::File::create(p).map_err(|e| e.to_string());
        let mut filho = Command::new("git")
            .args(["-c", "core.askPass=", "-c", "core.autocrlf=false"])
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("GIT_ASKPASS")
            .env_remove("SSH_ASKPASS")
            // Um `cargo build` disparado por um hook herda estas do repositório do
            // app, e o `git` mexeria nele em vez da pasta temporária.
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env_remove("GIT_OBJECT_DIRECTORY")
            .stdin(Stdio::null())
            .stdout(arquivo(&out)?)
            .stderr(arquivo(&err)?)
            .spawn()
            .map_err(|e| match e.kind() {
                io::ErrorKind::NotFound => "o `git` não está instalado".to_string(),
                _ => format!("rodando o git: {e}"),
            })?;
        let inicio = Instant::now();
        let status = loop {
            match filho.try_wait() {
                Ok(Some(s)) => break s,
                Ok(None) if inicio.elapsed() < self.prazo => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Ok(None) => {
                    let _ = filho.kill();
                    let _ = filho.wait();
                    return Err(format!(
                        "o GitHub não respondeu em {} s",
                        self.prazo.as_secs()
                    ));
                }
                Err(e) => return Err(format!("esperando o git: {e}")),
            }
        };
        if status.success() {
            return fs::read_to_string(&out).map_err(|e| e.to_string());
        }
        let erro = fs::read(&err).unwrap_or_default();
        let erro = String::from_utf8_lossy(&erro);
        // Um repositório que não existe e um privado dão a mesma resposta.
        if erro.contains("could not read Username") || erro.contains("Repository not found") {
            return Err("o repositório não existe, ou é privado e o git não tem acesso".into());
        }
        let linha = erro
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("sem mensagem");
        Err(format!("git: {}", linha.trim()))
    }
}

struct Copia {
    nome: String,
    commit: String,
}

fn idade(t: SystemTime) -> Duration {
    SystemTime::now().duration_since(t).unwrap_or_default()
}

/// A pasta temporária de uma operação, que também é a trava dela: dois builds do
/// mesmo projeto não baixam ao mesmo tempo. Some no fim, mesmo com erro.
struct Obra {
    pasta: PathBuf,
}

impl Obra {
    fn abrir(raiz: &Path) -> Res<Self> {
        let pai = raiz.join(".glacier");
        fs::create_dir_all(&pai).map_err(|e| format!("criando {}: {e}", pai.display()))?;
        // Dentro do projeto, e não em /tmp: o `rename` do fim só é atômico no mesmo
        // sistema de arquivos.
        let pasta = pai.join(".baixando");
        let inicio = Instant::now();
        loop {
            match fs::create_dir(&pasta) {
                Ok(()) => return Ok(Self { pasta }),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    let parada = fs::metadata(&pasta)
                        .and_then(|m| m.modified())
                        .is_ok_and(|t| idade(t) > Duration::from_secs(600));
                    if parada {
                        // Sobra de um processo morto.
                        let _ = fs::remove_dir_all(&pasta);
                    } else if inicio.elapsed() > Duration::from_secs(20) {
                        return Err(format!(
                            "outro processo está baixando bibliotecas (se não estiver, apague {})",
                            pasta.display()
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => return Err(format!("criando {}: {e}", pasta.display())),
            }
        }
    }
}

impl Drop for Obra {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.pasta);
    }
}

/// Copia o que está em [`EXTENSOES`] (e a licença). Pula uma pasta com `Cargo.toml` (o app
/// de demonstração da biblioteca, que não é parte dela), o que começa por ponto e
/// todo link simbólico, que poderia apontar para fora do repositório.
fn copiar_markup(de: &Path, para: &Path) -> io::Result<()> {
    fs::create_dir_all(para)?;
    for entrada in fs::read_dir(de)? {
        let entrada = entrada?;
        let nome = entrada.file_name();
        let texto = nome.to_string_lossy();
        if texto.starts_with('.') {
            continue;
        }
        let tipo = entrada.file_type()?;
        let alvo = para.join(&nome);
        if tipo.is_dir() {
            if entrada.path().join("Cargo.toml").is_file() {
                continue;
            }
            copiar_markup(&entrada.path(), &alvo)?;
            // Uma pasta só de coisa que não se copia não fica vazia.
            let _ = fs::remove_dir(&alvo);
        } else if tipo.is_file() {
            let ext = Path::new(&nome)
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase());
            let licenca = texto.starts_with("LICENSE") || texto.starts_with("NOTICE");
            if licenca || ext.is_some_and(|e| EXTENSOES.contains(&e.as_str())) {
                // Só o conteúdo: uma permissão de execução não tem o que fazer aqui.
                fs::write(&alvo, fs::read(entrada.path())?)?;
            }
        }
    }
    Ok(())
}

// ── textos ───────────────────────────────────────────────────────────────────

fn deps_do_texto(texto: &str) -> Res<Vec<Dep>> {
    let raiz = json::parse(texto).map_err(|e| format!("{CONFIG}:{e}"))?;
    let pares = match raiz.get("deps") {
        None => return Ok(Vec::new()),
        Some(Valor::Obj(p)) => p,
        Some(v) => {
            return Err(format!(
                "{CONFIG}: `deps` deve ser objeto, não {}",
                v.tipo()
            ));
        }
    };
    pares
        .iter()
        .map(|(nome, v)| {
            if !nome_valido(nome) {
                return Err(format!(
                    "{CONFIG}: `deps.{nome}`: o nome só tem a-z, 0-9, `-` e `_`"
                ));
            }
            let texto = v
                .como_str()
                .ok_or_else(|| format!("{CONFIG}: `deps.{nome}` deve ser texto"))?;
            let origem = Origem::ler(texto).map_err(|e| format!("{CONFIG}: `deps.{nome}`: {e}"))?;
            Ok(Dep {
                nome: nome.clone(),
                origem,
            })
        })
        .collect()
}

/// A entrada do lock que atende `dep`: mesma fonte e mesma referência pedida.
fn travada(lock: &[Travada], dep: &Dep) -> Option<Travada> {
    lock.iter()
        .find(|t| {
            t.nome == dep.nome
                && t.fonte == dep.origem.fonte()
                && t.pedida == dep.origem.referencia.as_deref().unwrap_or("")
        })
        .cloned()
}

/// `chave = "valor"` de uma linha TOML simples.
fn par_toml(linha: &str) -> Option<(&str, &str)> {
    let (chave, valor) = linha.split_once('=')?;
    let valor = valor.trim();
    let aspa = valor.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let (valor, _) = valor[1..].split_once(aspa)?;
    Some((chave.trim(), valor))
}

fn campo_do_manifesto(texto: &str, campo: &str) -> Option<String> {
    texto
        .lines()
        .map(str::trim)
        .take_while(|l| !l.starts_with('['))
        .filter_map(par_toml)
        .find(|(k, _)| *k == campo)
        .map(|(_, v)| v.to_string())
}

fn ler_lock(texto: &str) -> Vec<Travada> {
    texto
        .split("[[lib]]")
        .skip(1)
        .filter_map(|bloco| {
            let campo = |nome: &str| {
                bloco
                    .lines()
                    .filter_map(par_toml)
                    .find(|(k, _)| *k == nome)
                    .map(|(_, v)| v.to_string())
            };
            // O commit volta para a linha de comando do `git`.
            let commit = campo("commit")
                .filter(|c| c.len() >= 40 && c.bytes().all(|b| b.is_ascii_hexdigit()))?;
            Some(Travada {
                nome: campo("name")?,
                fonte: campo("source")?,
                pedida: campo("requested")?,
                commit,
            })
        })
        .collect()
}

fn escrever_lock(lock: &[Travada]) -> String {
    let mut out =
        String::from("# Escrito por `glacier add` e `glacier deps sync`. Commite este arquivo.\n");
    for t in lock {
        out.push_str(&format!(
            "\n[[lib]]\nname = \"{}\"\nsource = \"{}\"\nrequested = \"{}\"\ncommit = \"{}\"\n",
            t.nome, t.fonte, t.pedida, t.commit
        ));
    }
    out
}

/// A maior tag `1.2.3` ou `v1.2.3`; pré-lançamento (`-rc1`) não concorre.
fn maior_versao<'a>(tags: impl Iterator<Item = &'a str>) -> Option<String> {
    tags.filter_map(|tag| {
        let partes: Vec<u64> = tag
            .strip_prefix('v')
            .unwrap_or(tag)
            .split('.')
            .map(|p| p.parse().ok())
            .collect::<Option<_>>()?;
        (partes.len() == 3).then_some((partes, tag))
    })
    .max()
    .map(|(_, tag)| tag.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um "GitHub" em disco (`<base>/dono/kit.git`) e um projeto vazio.
    struct Cena {
        base: PathBuf,
        repo: PathBuf,
        projeto: Projeto,
    }

    impl Cena {
        fn nova(nome: &str) -> Self {
            let base =
                std::env::temp_dir().join(format!("glacier_deps_{nome}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&base);
            let repo = base.join("github/dono/kit.git");
            let app = base.join("app");
            fs::create_dir_all(&repo).unwrap();
            fs::create_dir_all(&app).unwrap();
            let c = Self {
                projeto: Projeto {
                    raiz: app,
                    base_url: base.join("github").display().to_string(),
                    prazo: Duration::from_secs(30),
                },
                base,
                repo,
            };
            c.git(&["init", "--quiet"]);
            c.publica("um", Some("v1.0.0"));
            c
        }

        fn git(&self, args: &[&str]) {
            let s = Command::new("git")
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(["-c", "tag.gpgsign=false"])
                .args(args)
                .current_dir(&self.repo)
                .stdout(Stdio::null())
                .status()
                .unwrap();
            assert!(s.success(), "{args:?}");
        }

        fn publica(&self, texto: &str, tag: Option<&str>) {
            fs::write(self.repo.join(MANIFESTO), "name = \"kit\"\n").unwrap();
            fs::write(self.repo.join("a.gv"), texto).unwrap();
            self.git(&["add", "-A"]);
            self.git(&["commit", "--quiet", "--allow-empty", "-m", texto]);
            if let Some(t) = tag {
                self.git(&["tag", "-f", t]);
            }
        }

        fn app(&self, p: &str) -> PathBuf {
            self.projeto.raiz.join(p)
        }

        fn copia(&self) -> String {
            fs::read_to_string(self.app(".glacier/libs/kit/a.gv")).unwrap_or_default()
        }

        /// Tira o "GitHub" do ar.
        fn derruba(&self) {
            fs::rename(self.base.join("github"), self.base.join("fora")).unwrap();
        }
    }

    impl Drop for Cena {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn origem_aceita_as_formas_que_se_copiam_do_github() {
        for t in [
            "dono/repo",
            "dono/repo.git",
            "github:dono/repo",
            "https://github.com/dono/repo",
            "https://github.com/dono/repo.git",
            "https://github.com/dono/repo/",
            "git@github.com:dono/repo.git",
        ] {
            let o = Origem::ler(t).unwrap();
            assert_eq!(o.canonica(), "github:dono/repo", "{t}");
            let o = Origem::ler(&format!("{t}@v1.0")).unwrap();
            assert_eq!(o.canonica(), "github:dono/repo@v1.0", "{t}");
        }
        for ruim in [
            "",
            "repo",
            "a/b/c",
            "https://gitlab.com/a/b",
            "--upload-pack=x/y",
            "a/b@--x",
            "a/b@",
            "a/b@x y",
            "../x",
        ] {
            assert!(Origem::ler(ruim).is_err(), "{ruim:?}");
        }
    }

    #[test]
    fn maior_versao_compara_numero_e_ignora_o_resto() {
        let tags = ["v1.9.0", "v1.10.0", "2.0.0-rc1", "nightly", "v1.2"];
        assert_eq!(maior_versao(tags.into_iter()).as_deref(), Some("v1.10.0"));
        assert_eq!(maior_versao(["x"].into_iter()), None);
    }

    #[test]
    fn add_baixa_a_maior_tag_declara_e_trava() {
        let c = Cena::nova("add");
        c.publica("dois", Some("v1.1.0"));
        c.publica("sem tag", None);
        fs::write(
            c.app(CONFIG),
            "{\n  // meu comentário\n  \"features\": []\n}\n",
        )
        .unwrap();
        fs::write(c.repo.join("build.rs"), "fn main() {}").unwrap();

        let b = c.projeto.adicionar("dono/kit.git").unwrap();
        assert_eq!((b.nome.as_str(), c.copia().as_str()), ("kit", "dois"));
        assert_eq!(c.projeto.componentes("kit"), ["@kit/a.gv"]);
        let cfg = fs::read_to_string(c.app(CONFIG)).unwrap();
        assert!(cfg.contains("// meu comentário"), "{cfg}");
        assert_eq!(
            c.projeto.deps().unwrap()[0].origem.canonica(),
            "github:dono/kit@v1.1.0"
        );
        assert!(c.projeto.pendentes().unwrap().is_empty());
        assert!(fs::read_to_string(c.app(LOCK)).unwrap().contains(&b.commit));
        assert!(!c.app(".glacier/.baixando").exists());
        assert!(!c.app(".glacier/libs/kit/.git").exists());

        // Repetir com outra referência troca a versão no mesmo lugar.
        c.projeto.adicionar("dono/kit@v1.0.0").unwrap();
        assert_eq!(c.copia(), "um");
        assert_eq!(c.projeto.deps().unwrap().len(), 1);
    }

    #[test]
    fn add_que_falha_nao_deixa_rastro() {
        let c = Cena::nova("falha");
        assert!(c.projeto.adicionar("dono/nao-existe").is_err());
        fs::write(c.app(CONFIG), "{ quebrado").unwrap();
        assert!(c.projeto.adicionar("dono/kit").is_err());
        assert!(!c.app(LOCK).exists() && !c.app(".glacier/libs/kit").exists());
        fs::write(c.app(CONFIG), "{ \"deps\": { \"kit\": \"outro/kit\" } }").unwrap();
        let e = c.projeto.adicionar("dono/kit").unwrap_err();
        assert!(e.contains("outro/kit"), "{e}");
        fs::remove_file(c.repo.join(MANIFESTO)).unwrap();
        c.git(&["commit", "--quiet", "-am", "x"]);
        c.git(&["tag", "v2.0.0"]);
        let e = c.projeto.adicionar("dono/kit").unwrap_err();
        assert!(e.contains(MANIFESTO), "{e}");
    }

    #[test]
    fn sync_volta_ao_commit_do_lock_mesmo_com_a_tag_movida() {
        let c = Cena::nova("lock");
        c.projeto.adicionar("dono/kit").unwrap();
        c.publica("tag movida", Some("v1.0.0"));
        // O GitHub entrega um commit pelo hash; um repositório em disco, só com isto.
        c.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
        fs::remove_dir_all(c.app(".glacier/libs/kit")).unwrap();
        let (feitas, erros) = c.projeto.sincronizar().unwrap();
        assert_eq!((feitas.len(), erros), (1, vec![]));
        assert_eq!(c.copia(), "um");
    }

    #[test]
    fn build_em_dia_nao_baixa_e_pasta_velha_com_lock_novo_baixa() {
        let c = Cena::nova("carimbo");
        c.git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
        c.publica("dois", Some("v1.1.0"));
        c.projeto.adicionar("dono/kit@v1.0.0").unwrap();
        let velha = c.base.join("velha");
        fs::rename(c.app(".glacier/libs/kit"), &velha).unwrap();
        c.projeto.adicionar("dono/kit@v1.1.0").unwrap();

        // Em dia: o arquivo da pasta nem é tocado.
        let marca = c.base.join("falhou");
        let quando = || {
            fs::metadata(c.app(".glacier/libs/kit/a.gv"))
                .and_then(|m| m.modified())
                .unwrap()
        };
        let antes = quando();
        assert_eq!(
            c.projeto.no_build(false, false, &marca).unwrap(),
            Vec::<String>::new()
        );
        assert_eq!((quando(), c.copia().as_str()), (antes, "dois"));

        // O `glacier.jsonc` e o lock são da 1.1.0; a pasta ficou na 1.0.0.
        fs::remove_dir_all(c.app(".glacier/libs/kit")).unwrap();
        fs::rename(&velha, c.app(".glacier/libs/kit")).unwrap();
        assert_eq!(c.projeto.pendentes().unwrap().len(), 1);
        c.projeto.no_build(false, false, &marca).unwrap();
        assert_eq!(c.copia(), "dois");
    }

    #[test]
    fn build_de_desenvolvimento_avisa_e_o_de_release_falha() {
        let c = Cena::nova("build");
        let marca = c.base.join("falhou");
        let build = |release| c.projeto.no_build(release, false, &marca);
        fs::write(
            c.app(CONFIG),
            "{ \"deps\": { \"kit\": \"dono/kit@v1.0.0\" } }",
        )
        .unwrap();

        // Primeira vez, com rede: baixa sozinho.
        assert_eq!(build(true).unwrap(), Vec::<String>::new());
        assert_eq!(c.copia(), "um");

        // Em dia e sem rede: nem percebe.
        c.derruba();
        assert_eq!(build(true).unwrap(), Vec::<String>::new());

        // Pediram outra versão, sem rede: o debug segue com a cópia antiga.
        fs::write(
            c.app(CONFIG),
            "{ \"deps\": { \"kit\": \"dono/kit@v2.0.0\" } }",
        )
        .unwrap();
        let avisos = build(false).unwrap();
        assert!(
            avisos.iter().any(|a| a.contains("não é a versão")),
            "{avisos:?}"
        );
        assert!(marca.exists());
        assert_eq!(c.copia(), "um");
        assert!(build(true).is_err());

        // Sem cópia nenhuma.
        fs::remove_dir_all(c.app(".glacier/libs/kit")).unwrap();
        let avisos = build(false).unwrap();
        // A falha é recente: não tentou de novo, só avisou do que falta.
        assert_eq!(avisos.len(), 1, "{avisos:?}");
        assert!(build(true).unwrap_err().contains("`kit` não está"));
    }

    #[test]
    fn so_confere_nao_escreve_no_projeto() {
        let c = Cena::nova("confere");
        fs::write(
            c.app(CONFIG),
            "{ \"deps\": { \"kit\": \"dono/kit@v1.0.0\" } }",
        )
        .unwrap();
        let marca = c.base.join("falhou");
        assert_eq!(c.projeto.no_build(false, true, &marca).unwrap().len(), 1);
        assert!(c.projeto.no_build(true, true, &marca).is_err());
        assert!(!c.app(".glacier").exists());
    }

    #[test]
    #[cfg(unix)]
    fn copia_so_markup_e_nunca_um_link_simbolico() {
        let c = Cena::nova("filtro");
        fs::write(c.repo.join("build.rs"), "x").unwrap();
        fs::write(c.repo.join("LICENSE-MIT"), "x").unwrap();
        fs::create_dir(c.repo.join("src")).unwrap();
        fs::write(c.repo.join("src/lib.rs"), "x").unwrap();
        fs::create_dir(c.repo.join("demo")).unwrap();
        fs::write(c.repo.join("demo/Cargo.toml"), "x").unwrap();
        fs::write(c.repo.join("demo/app.gv"), "x").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", c.repo.join("dados.json")).unwrap();
        c.publica("um", Some("v1.0.0"));
        c.projeto.adicionar("dono/kit").unwrap();
        let mut nomes: Vec<String> = fs::read_dir(c.app(".glacier/libs/kit"))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        nomes.sort();
        assert_eq!(nomes, [CARIMBO, "LICENSE-MIT", "a.gv", MANIFESTO]);
    }
}
