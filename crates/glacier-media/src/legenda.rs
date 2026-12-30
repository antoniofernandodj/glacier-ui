//! A legenda antes de chegar ao motor: achar o arquivo, tirá-lo de um `.zip` ou `.gz`, descobrir a
//! codificação e o idioma. O motor recebe sempre UTF-8.

use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};

use crate::{Erro, TipoDeErro};

/// Uma legenda maior que isto não é texto nem um PGS de filme. Vale também para o que sai de um
/// arquivo comprimido.
pub(crate) const TETO: u64 = 64 << 20;

/// Quantas legendas entram de um `.zip`, ou da pasta do vídeo.
const MUITAS: usize = 32;

/// As extensões que sei ler, sem o ponto. As duas últimas são comprimidas.
pub const EXTENSOES_DE_LEGENDA: [&str; 11] = [
    "srt", "ass", "ssa", "vtt", "sub", "idx", "smi", "sami", "sup", "zip", "gz",
];

/// Vermelho, verde, azul e opacidade.
pub type Cor = [u8; 4];

/// Como o texto da legenda é desenhado. Uma legenda em imagem (PGS, VobSub) só obedece à
/// `posicao`.
#[derive(Debug, Clone, PartialEq)]
pub struct EstiloDaLegenda {
    /// Vazia é a sem serifa do sistema.
    pub fonte: String,
    /// `1.0` é o normal.
    pub tamanho: f64,
    pub cor: Cor,
    pub negrito: bool,
    /// A espessura, em pontos de uma tela de 720 linhas; zero tira.
    pub contorno: f64,
    pub cor_do_contorno: Cor,
    /// A caixa atrás do texto; com opacidade zero, não há.
    pub fundo: Cor,
    /// Na vertical: `100` é o pé da imagem, `0` é o alto.
    pub posicao: f64,
    /// Também nas legendas que trazem estilo próprio (ASS). Sem isto, o do autor vale.
    pub sobre_o_autor: bool,
}

impl Default for EstiloDaLegenda {
    fn default() -> Self {
        Self {
            fonte: String::new(),
            tamanho: 1.0,
            cor: [255; 4],
            negrito: false,
            contorno: 2.5,
            cor_do_contorno: [0, 0, 0, 255],
            fundo: [0; 4],
            posicao: 100.0,
            sobre_o_autor: false,
        }
    }
}

impl EstiloDaLegenda {
    /// Dentro do que o motor aceita.
    pub(crate) fn conferido(&self) -> Self {
        let entre = |v: f64, de: f64, ate: f64, padrao: f64| {
            if v.is_finite() {
                v.clamp(de, ate)
            } else {
                padrao
            }
        };
        Self {
            fonte: self.fonte.chars().filter(|c| !c.is_control()).collect(),
            tamanho: entre(self.tamanho, 0.25, 4.0, 1.0),
            contorno: entre(self.contorno, 0.0, 10.0, 2.5),
            posicao: entre(self.posicao, 0.0, 100.0, 100.0),
            ..self.clone()
        }
    }
}

/// Qual legenda já começa ligada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LegendaInicial {
    /// A do idioma preferido; sem preferência, a que o arquivo marca como padrão.
    #[default]
    Automatica,
    /// Só uma forçada: a que traduz as falas em outra língua, e mais nada.
    SoForcada,
    Nenhuma,
}

pub(crate) enum Conteudo {
    /// Já em UTF-8, e o nome da codificação de origem.
    Texto(Vec<u8>, &'static str),
    /// Uma legenda em imagem que veio de dentro de um arquivo comprimido.
    Imagem(Vec<u8>),
    /// Uma legenda em imagem que o motor abre sozinho.
    Arquivo(PathBuf),
}

pub(crate) struct Lida {
    /// O nome sem a extensão.
    pub nome: String,
    pub extensao: String,
    /// O nome dentro do `.zip`.
    pub entrada: Option<String>,
    pub conteudo: Conteudo,
}

fn ruim(m: impl Into<String>) -> Erro {
    Erro::new(TipoDeErro::Formato, m)
}

fn leitura(caminho: &Path, e: impl std::fmt::Display) -> Erro {
    Erro::new(TipoDeErro::Leitura, format!("{}: {e}", caminho.display()))
}

fn extensao(nome: &str) -> String {
    let nome = Path::new(nome);
    nome.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

fn sem_extensao(nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    base.rsplit_once('.').map_or(base, |(n, _)| n).to_string()
}

fn ler_tudo(fonte: impl Read, caminho: &Path) -> Result<Vec<u8>, Erro> {
    let mut dados = vec![];
    let lidos = fonte
        .take(TETO + 1)
        .read_to_end(&mut dados)
        .map_err(|e| leitura(caminho, e))?;
    if lidos as u64 > TETO {
        return Err(Erro::new(
            TipoDeErro::Recusado,
            format!("legenda grande demais: {}", caminho.display()),
        ));
    }
    Ok(dados)
}

/// Lê a legenda de `caminho`, que já foi conferido. Um `.zip` pode trazer várias; com `entrada`,
/// só aquela.
pub(crate) fn ler(
    caminho: &Path,
    entrada: Option<&str>,
    codificacao: Option<&str>,
) -> Result<Vec<Lida>, Erro> {
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let abrir = || File::open(caminho).map_err(|e| leitura(caminho, e));
    let mut comeco = vec![];
    abrir()?
        .take(4)
        .read_to_end(&mut comeco)
        .map_err(|e| leitura(caminho, e))?;
    if comeco.starts_with(b"PK\x03\x04") {
        return do_zip(ler_tudo(abrir()?, caminho)?, caminho, entrada, codificacao);
    }
    if comeco.starts_with(&[0x1f, 0x8b]) {
        let dados = ler_tudo(flate2::read::MultiGzDecoder::new(abrir()?), caminho)?;
        // `filme.srt.gz`
        let dentro = if extensao(&nome) == "gz" {
            sem_extensao(&nome)
        } else {
            nome
        };
        return Ok(vec![interpretar(&dentro, dados, None, codificacao)?]);
    }
    if let Some(conteudo) = em_imagem(caminho, &nome, &comeco)? {
        return Ok(vec![Lida {
            nome: sem_extensao(&nome),
            extensao: extensao(&nome),
            entrada: None,
            conteudo,
        }]);
    }
    let dados = ler_tudo(abrir()?, caminho)?;
    Ok(vec![interpretar(&nome, dados, None, codificacao)?])
}

const VOBSUB: &[u8] = &[0, 0, 1, 0xba];

/// PGS e VobSub não têm codificação a descobrir: o motor abre o próprio arquivo. O VobSub são
/// dois, e é o `.idx` que se abre.
fn em_imagem(caminho: &Path, nome: &str, comeco: &[u8]) -> Result<Option<Conteudo>, Erro> {
    if comeco.starts_with(b"PG") {
        return Ok(Some(Conteudo::Arquivo(caminho.into())));
    }
    let par = |extensoes: [&str; 2]| {
        extensoes
            .iter()
            .map(|e| caminho.with_extension(e))
            .find(|p| p.is_file())
    };
    if comeco.starts_with(VOBSUB) {
        let idx = par(["idx", "IDX"]).ok_or_else(|| {
            ruim(format!(
                "falta o arquivo {}.idx, que vem junto com este",
                sem_extensao(nome)
            ))
        })?;
        return Ok(Some(Conteudo::Arquivo(idx)));
    }
    if extensao(nome) == "idx" {
        par(["sub", "SUB"]).ok_or_else(|| {
            ruim(format!(
                "falta o arquivo {}.sub, que vem junto com este",
                sem_extensao(nome)
            ))
        })?;
        return Ok(Some(Conteudo::Arquivo(caminho.into())));
    }
    Ok(None)
}

fn do_zip(
    dados: Vec<u8>,
    caminho: &Path,
    entrada: Option<&str>,
    codificacao: Option<&str>,
) -> Result<Vec<Lida>, Erro> {
    let mut zip = zip::ZipArchive::new(Cursor::new(dados)).map_err(|e| leitura(caminho, e))?;
    let mut nomes: Vec<String> = zip
        .file_names()
        .filter(|n| match entrada {
            Some(e) => *n == e,
            None => {
                let extensao = extensao(n);
                EXTENSOES_DE_LEGENDA.contains(&extensao.as_str())
                    && !matches!(extensao.as_str(), "zip" | "gz")
                    // O lixo que o macOS põe em todo `.zip`.
                    && !n.starts_with("__MACOSX/")
            }
        })
        .map(str::to_string)
        .collect();
    nomes.sort();
    let mut lidas = vec![];
    let mut falha = None;
    // O teto vale para a soma, e não para cada um.
    let mut sobra = TETO;
    for n in nomes.into_iter().take(MUITAS) {
        let lida = zip
            .by_name(&n)
            .map_err(|e| leitura(caminho, e))
            .and_then(|f| ler_tudo(f.take(sobra), caminho))
            .and_then(|d| {
                sobra = sobra.saturating_sub(d.len() as u64);
                interpretar(&n, d, Some(n.clone()), codificacao)
            });
        match lida {
            Ok(l) => lidas.push(l),
            Err(e) => falha = Some(e),
        }
    }
    if lidas.is_empty() {
        return Err(falha
            .unwrap_or_else(|| ruim(format!("não há legenda dentro de {}", caminho.display()))));
    }
    Ok(lidas)
}

fn interpretar(
    nome: &str,
    dados: Vec<u8>,
    entrada: Option<String>,
    codificacao: Option<&str>,
) -> Result<Lida, Erro> {
    let conteudo = if dados.starts_with(b"PG") {
        Conteudo::Imagem(dados)
    } else if dados.starts_with(VOBSUB) || extensao(nome) == "idx" {
        return Err(ruim(format!(
            "{nome}: uma legenda de DVD são dois arquivos; tire-os do arquivo comprimido"
        )));
    } else {
        let (texto, origem) = decodificar(&dados, codificacao)?;
        Conteudo::Texto(texto.into_bytes(), origem)
    };
    Ok(Lida {
        nome: sem_extensao(nome),
        extensao: extensao(nome),
        entrada,
        conteudo,
    })
}

/// O texto, e o nome da codificação que o explicou.
fn decodificar(dados: &[u8], pedida: Option<&str>) -> Result<(String, &'static str), Erro> {
    let pedida = pedida
        .map(str::trim)
        .filter(|p| !p.is_empty() && *p != "auto");
    // A marca no começo do arquivo não deixa dúvida, nem se pediram outra.
    let codificacao = if let Some((marcada, _)) = Encoding::for_bom(dados) {
        marcada
    } else if let Some(p) = pedida {
        // `cp1251` e `windows1251` são o mesmo nome escrito de outro jeito.
        let nome = p.to_ascii_lowercase().replace('_', "-");
        let numero = nome
            .strip_prefix("cp")
            .or_else(|| nome.strip_prefix("windows"))
            .map(|n| n.trim_start_matches('-'));
        numero
            .and_then(|n| Encoding::for_label(format!("windows-{n}").as_bytes()))
            .or_else(|| Encoding::for_label(nome.as_bytes()))
            .ok_or_else(|| ruim(format!("não conheço a codificação {p:?}")))?
    } else if let Some(sem_marca) = utf16_sem_marca(dados) {
        sem_marca
    } else if std::str::from_utf8(dados).is_ok() {
        UTF_8
    } else {
        let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Allow);
        detector.feed(dados, true);
        detector.guess(None, chardetng::Utf8Detection::Allow)
    };
    let (texto, codificacao, _) = codificacao.decode(dados);
    // Um byte nulo em texto é lixo, ou um arquivo que não é legenda.
    if texto.contains('\0') {
        return Err(ruim("isto não é uma legenda"));
    }
    Ok((texto.into_owned(), codificacao.name()))
}

/// Uma legenda tem muito número e sinal, e em UTF-16 cada um deles leva um byte zero, sempre do
/// mesmo lado.
fn utf16_sem_marca(dados: &[u8]) -> Option<&'static Encoding> {
    let amostra = &dados[..dados.len().min(4096) & !1];
    if amostra.len() < 8 {
        return None;
    }
    let zeros = |resto: usize| {
        amostra
            .iter()
            .skip(resto)
            .step_by(2)
            .filter(|b| **b == 0)
            .count()
    };
    let (altos, baixos) = (zeros(0), zeros(1));
    let muitos = amostra.len() / 2 / 4;
    if baixos > muitos && altos == 0 {
        Some(UTF_16LE)
    } else if altos > muitos && baixos == 0 {
        Some(UTF_16BE)
    } else {
        None
    }
}

// ── O idioma ─────────────────────────────────────────────────────────────────

/// Os códigos de duas letras que aparecem em nome de legenda.
const DOIS: &str = "af am ar az be bg bn bs ca cs cy da de el en eo es et eu fa fi fr ga gl gu he hi hr hu hy id is it ja ka kk km kn ko ku lt lv mk ml mn mr ms my nb ne nl nn no pa pl pt ro ru si sk sl sq sr sv sw ta te th tl tr uk ur uz vi zh";

/// O mesmo idioma por outros nomes: os códigos de três letras, e as palavras que os lançamentos
/// usam.
const OUTROS: &[(&str, &str)] = &[
    ("pob", "pt-BR"),
    ("ptbr", "pt-BR"),
    ("brazilian", "pt-BR"),
    ("por", "pt"),
    ("portuguese", "pt"),
    ("eng", "en"),
    ("english", "en"),
    ("spa", "es"),
    ("spanish", "es"),
    ("fre", "fr"),
    ("fra", "fr"),
    ("french", "fr"),
    ("ger", "de"),
    ("deu", "de"),
    ("german", "de"),
    ("ita", "it"),
    ("italian", "it"),
    ("jpn", "ja"),
    ("japanese", "ja"),
    ("kor", "ko"),
    ("korean", "ko"),
    ("chi", "zh"),
    ("zho", "zh"),
    ("chinese", "zh"),
    ("rus", "ru"),
    ("russian", "ru"),
    ("ara", "ar"),
    ("arabic", "ar"),
    ("heb", "he"),
    ("tur", "tr"),
    ("pol", "pl"),
    ("dut", "nl"),
    ("nld", "nl"),
    ("swe", "sv"),
    ("nor", "no"),
    ("dan", "da"),
    ("fin", "fi"),
    ("cze", "cs"),
    ("ces", "cs"),
    ("gre", "el"),
    ("ell", "el"),
    ("hun", "hu"),
    ("rum", "ro"),
    ("ron", "ro"),
    ("ukr", "uk"),
    ("hin", "hi"),
    ("tha", "th"),
    ("vie", "vi"),
    ("ind", "id"),
];

fn idioma(palavra: &str) -> Option<&'static str> {
    DOIS.split(' ').find(|d| *d == palavra).or_else(|| {
        let achado = OUTROS.iter().find(|(de, _)| *de == palavra)?;
        Some(achado.1)
    })
}

/// O idioma e se é forçada, pelo nome do arquivo depois do nome do vídeo. `None` se sobra uma
/// palavra que não é nem um nem outro: o arquivo é de outro vídeo.
fn sufixo(resto: &str) -> Option<(Option<String>, bool)> {
    let resto = resto.to_lowercase();
    let palavras: Vec<&str> = resto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let (mut lingua, mut forcada, mut i) = (None, false, 0);
    while let Some(p) = palavras.get(i) {
        i += 1;
        if matches!(*p, "forced" | "forcada" | "forçada" | "foreign") {
            forcada = true;
        } else if matches!(*p, "sdh" | "cc" | "hi" | "full" | "default") && lingua.is_some() {
            // `hi` sozinho é híndi; depois de um idioma, é a de surdos.
        } else if matches!(*p, "sdh" | "cc" | "full" | "default") {
        } else {
            let l = idioma(p).filter(|_| lingua.is_none())?;
            // `pt-BR`: a região vem logo depois, e só ela é escrita em maiúsculas.
            let regiao = palavras.get(i).filter(|r| {
                l.len() == 2
                    && matches!(
                        **r,
                        "br" | "pt" | "us" | "gb" | "mx" | "cn" | "tw" | "hk" | "ca"
                    )
            });
            lingua = Some(match regiao {
                Some(r) => {
                    i += 1;
                    format!("{l}-{}", r.to_uppercase())
                }
                None => l.to_string(),
            });
        }
    }
    Some((lingua, forcada))
}

/// O que o nome conta de uma legenda qualquer: o fim dele, até onde se entende.
pub(crate) fn do_nome(nome: &str) -> (Option<String>, bool) {
    let cortes = nome
        .char_indices()
        .filter(|(_, c)| matches!(c, '.' | '_' | ' ' | '[' | '('));
    // O maior fim que se entende inteiro. Um nome todo entendido ("english") também vale.
    std::iter::once(0)
        .chain(cortes.map(|(i, _)| i))
        .find_map(|i| sufixo(&nome[i..]).filter(|(l, f)| l.is_some() || *f))
        .unwrap_or_default()
}

/// O lugar de `lingua` nas preferências; menor é melhor. `pt-BR` na lista aceita uma faixa `por`,
/// mas depois da que é `pt-BR` de verdade.
pub(crate) fn preferencia(lingua: Option<&str>, preferidas: &[String]) -> Option<usize> {
    let normal = |l: &str| {
        let l = l.trim().replace('_', "-").to_lowercase();
        let (base, regiao) = l.split_once('-').unwrap_or((&l, ""));
        let inteira = idioma(base).unwrap_or(base).to_lowercase();
        if regiao.is_empty() {
            inteira
        } else {
            format!("{}-{regiao}", inteira.split('-').next().unwrap_or(base))
        }
    };
    let base = |l: &str| l.split('-').next().unwrap_or(l).to_string();
    let lingua = normal(lingua.filter(|l| !l.is_empty())?);
    preferidas.iter().enumerate().find_map(|(i, p)| {
        let p = normal(p);
        if p == lingua {
            Some(i * 2)
        } else {
            (base(&p) == base(&lingua)).then_some(i * 2 + 1)
        }
    })
}

// ── Ao lado do vídeo ─────────────────────────────────────────────────────────

/// Uma legenda achada na pasta do vídeo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegendaAoLado {
    pub arquivo: PathBuf,
    pub idioma: Option<String>,
    pub forcada: bool,
}

const VIDEOS: &str = "mkv mp4 m4v avi mov webm wmv flv ts m2ts mpg mpeg ogv 3gp vob divx rmvb";

/// As legendas que acompanham `video`: as de mesmo nome (`filme.srt`, `filme.pt-BR.srt`,
/// `filme.en.forced.srt`) na pasta dele e numa `Subs`, `Subtitles` ou `Legendas` ao lado. Se ele
/// é o único vídeo da pasta, tudo o que houver nessa subpasta é dele.
pub fn legendas_ao_lado(video: &Path) -> Vec<LegendaAoLado> {
    let (Some(pasta), Some(nome)) = (video.parent(), video.file_stem()) else {
        return vec![];
    };
    let nome = nome.to_string_lossy().to_lowercase();
    let mut subpastas = vec![];
    let mut achadas = vec![];
    let mut videos = 0;
    // Uma pasta de downloads enorme não segura a abertura.
    for item in std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .flatten()
        .take(5000)
    {
        let arquivo = item.file_name().to_string_lossy().into_owned();
        if ["subs", "subtitles", "legendas"].contains(&arquivo.to_lowercase().as_str()) {
            subpastas.push(item.path());
        } else if VIDEOS.split(' ').any(|v| v == extensao(&arquivo)) {
            videos += 1;
        } else {
            achadas.extend(e_do_video(&item.path(), &nome, false));
        }
    }
    for sub in subpastas {
        for (pasta, qualquer) in [
            (sub.join(video.file_stem().unwrap_or_default()), true),
            (sub, videos == 1),
        ] {
            for item in std::fs::read_dir(pasta)
                .into_iter()
                .flatten()
                .flatten()
                .take(500)
            {
                achadas.extend(e_do_video(&item.path(), &nome, qualquer));
            }
        }
    }
    achadas.sort_by(|a, b| a.arquivo.cmp(&b.arquivo));
    achadas.truncate(MUITAS);
    achadas
}

fn e_do_video(arquivo: &Path, video: &str, qualquer: bool) -> Option<LegendaAoLado> {
    let completo = arquivo.file_name()?.to_string_lossy();
    let extensao = extensao(&completo);
    // O `.sub` do VobSub entra pelo `.idx`, e um `.zip` ao lado pode ser qualquer coisa.
    if !EXTENSOES_DE_LEGENDA.contains(&extensao.as_str())
        || matches!(extensao.as_str(), "zip" | "gz")
        || (extensao == "sub" && arquivo.with_extension("idx").is_file())
        || !arquivo.is_file()
    {
        return None;
    }
    let nome = sem_extensao(&completo);
    let resto = nome.to_lowercase().strip_prefix(video).map(str::to_string);
    let achado = resto
        // `filme2.srt` não é do `filme.mkv`.
        .filter(|r| !r.starts_with(char::is_alphanumeric))
        .and_then(|r| sufixo(&r))
        .or_else(|| qualquer.then(|| do_nome(&nome)));
    achado.map(|(idioma, forcada)| LegendaAoLado {
        arquivo: arquivo.into(),
        idioma,
        forcada,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const FALA: &str = "1\n00:00:01,000 --> 00:00:04,000\n";

    fn pasta(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("glacier-leg-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn a_codificacao_e_descoberta() {
        let em = |e: &'static Encoding, t: &str| e.encode(t).0.into_owned();
        let pt = format!("{FALA}Não é possível, você já está aí? Então não há solução.\n");
        let ru = format!("{FALA}Привет, как дела? Я не знаю, что сказать тебе.\n");
        let utf16 = |t: &str, le: bool, marca: bool| -> Vec<u8> {
            let marca = marca.then_some(0xfeffu16);
            let bytes = |u: u16| if le { u.to_le_bytes() } else { u.to_be_bytes() };
            marca
                .into_iter()
                .chain(t.encode_utf16())
                .flat_map(bytes)
                .collect()
        };
        for (dados, texto, nome) in [
            (pt.clone().into_bytes(), &pt, "UTF-8"),
            (em(encoding_rs::WINDOWS_1252, &pt), &pt, "windows-1252"),
            (em(encoding_rs::WINDOWS_1251, &ru), &ru, "windows-1251"),
            (utf16(&pt, true, true), &pt, "UTF-16LE"),
            (utf16(&pt, true, false), &pt, "UTF-16LE"),
            (utf16(&ru, false, false), &ru, "UTF-16BE"),
        ] {
            let (lido, qual) = decodificar(&dados, None).unwrap();
            assert_eq!((lido.as_str(), qual), (texto.as_str(), nome));
        }
    }

    #[test]
    fn a_codificacao_pedida_vence_menos_a_marca() {
        let dados = encoding_rs::WINDOWS_1251.encode("Привет").0.into_owned();
        for nome in ["cp1251", "windows-1251", "Windows1251", "CP_1251"] {
            assert_eq!(
                decodificar(&dados, Some(nome)).unwrap().0,
                "Привет",
                "{nome}"
            );
        }
        assert_eq!(decodificar(&dados, Some("latin1")).unwrap().0, "Ïðèâåò");
        assert!(decodificar(&dados, Some("klingon")).is_err());
        let marcado = b"\xef\xbb\xbfa\xc3\xa7\xc3\xa3o";
        assert_eq!(decodificar(marcado, Some("latin1")).unwrap().0, "ação");
        assert!(decodificar(b"\0\x01\0\0lixo\0", None).is_err());
    }

    #[test]
    fn sai_do_zip_e_do_gz() {
        let p = pasta("zip");
        let mut z = zip::ZipWriter::new(File::create(p.join("l.zip")).unwrap());
        let opcoes = zip::write::SimpleFileOptions::default();
        for (nome, texto) in [
            ("leia-me.txt", "nada"),
            ("__MACOSX/._b.srt", "lixo"),
            ("pasta/b.en.srt", "b"),
            ("a.pt-BR.srt", "a"),
        ] {
            z.start_file(nome, opcoes).unwrap();
            z.write_all(texto.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let lidas = ler(&p.join("l.zip"), None, None).unwrap();
        let nomes: Vec<_> = lidas.iter().map(|l| l.nome.as_str()).collect();
        assert_eq!(nomes, ["a.pt-BR", "b.en"]);
        let so = ler(&p.join("l.zip"), Some("pasta/b.en.srt"), None).unwrap();
        assert!(matches!(&so[..], [Lida { conteudo: Conteudo::Texto(t, _), .. }] if t == b"b"));

        let gz = File::create(p.join("c.srt.gz")).unwrap();
        let mut gz = flate2::write::GzEncoder::new(gz, flate2::Compression::default());
        gz.write_all(b"c").unwrap();
        gz.finish().unwrap();
        let l = ler(&p.join("c.srt.gz"), None, None).unwrap();
        assert_eq!((l[0].nome.as_str(), l[0].extensao.as_str()), ("c", "srt"));

        std::fs::write(p.join("v.zip"), b"PK\x03\x04lixo").unwrap();
        assert!(ler(&p.join("v.zip"), None, None).is_err());
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn um_gz_que_explode_para_no_teto() {
        let p = pasta("bomba");
        let gz = File::create(p.join("b.srt.gz")).unwrap();
        let mut gz = flate2::write::GzEncoder::new(gz, flate2::Compression::fast());
        let bloco = vec![b'a'; 1 << 20];
        for _ in 0..65 {
            gz.write_all(&bloco).unwrap();
        }
        gz.finish().unwrap();
        let erro = ler(&p.join("b.srt.gz"), None, None).err().unwrap();
        assert_eq!(erro.tipo, TipoDeErro::Recusado);
        std::fs::remove_dir_all(p).unwrap();
    }

    #[test]
    fn o_nome_conta_o_idioma() {
        for (nome, lingua, forcada) in [
            ("Filme.2024.1080p.WEB.pt-BR", Some("pt-BR"), false),
            ("Filme.pt_BR.forced", Some("pt-BR"), true),
            ("2_English", Some("en"), false),
            ("filme.por", Some("pt"), false),
            ("filme.en.hi", Some("en"), false),
            ("Filme.2024", None, false),
            ("O.Homem.do.Norte", None, false),
        ] {
            let esperado = (lingua.map(str::to_string), forcada);
            assert_eq!(do_nome(nome), esperado, "{nome}");
        }
    }

    #[test]
    fn a_preferencia_casa_os_nomes_do_mesmo_idioma() {
        let p = ["pt-BR".to_string(), "en".to_string()];
        let de = |l| preferencia(Some(l), &p);
        assert_eq!(de("pt-br"), Some(0));
        assert_eq!(de("pob"), Some(0));
        assert_eq!(de("por"), Some(1));
        assert_eq!(de("eng"), Some(2));
        assert_eq!(de("en-US"), Some(3));
        assert_eq!(de("fr"), None);
        assert_eq!(preferencia(None, &p), None);
    }

    #[test]
    fn acha_as_que_estao_ao_lado() {
        let p = pasta("lado");
        std::fs::create_dir_all(p.join("Subs")).unwrap();
        for n in [
            "Filme.mkv",
            "Filme.srt",
            "filme.pt-BR.srt",
            "Filme.en.forced.ass",
            "Filme 2.srt",
            "Filme.comentarios.srt",
            "Outro.srt",
            "Filme.txt",
            "Subs/2_English.srt",
        ] {
            std::fs::write(p.join(n), "x").unwrap();
        }
        let achar = || -> Vec<(String, Option<String>, bool)> {
            let nome = |a: &Path| a.file_name().unwrap().to_string_lossy().into_owned();
            legendas_ao_lado(&p.join("Filme.mkv"))
                .into_iter()
                .map(|l| (nome(&l.arquivo), l.idioma, l.forcada))
                .collect()
        };
        let mut achadas = achar();
        achadas.sort();
        let en = Some("en".to_string());
        assert_eq!(
            achadas,
            [
                ("2_English.srt".to_string(), en.clone(), false),
                ("Filme.en.forced.ass".into(), en, true),
                ("Filme.srt".into(), None, false),
                ("filme.pt-BR.srt".into(), Some("pt-BR".into()), false),
            ]
        );
        // Com outro vídeo na pasta, a `Subs` pode ser dele.
        std::fs::write(p.join("Outro.mkv"), "x").unwrap();
        assert_eq!(achar().len(), 3);
        std::fs::remove_dir_all(p).unwrap();
    }
}
