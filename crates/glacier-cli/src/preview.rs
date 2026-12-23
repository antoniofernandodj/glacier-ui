//! `glacier preview <arquivo.gv>`: um PNG da tela ou do componente, sem abrir janela.
//!
//! Quem desenha é o motor da versão do projeto (`glacier_ui::previa`), por um
//! `cargo run` com `GLACIER_PREVIEW`, como o `glacier check`. Aqui ficam os argumentos.

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::config::{self, Config};
use crate::json;
use crate::prompt::Estilo;
use crate::serve::{carregar_config, exigir_sucesso, invalido, localizar_acima, passo};

/// A primeira versão do motor que conhece `GLACIER_PREVIEW`. Uma anterior ignoraria a
/// variável e abriria o app.
const MOTOR_MINIMO: (u32, u32) = (0, 194);
/// A primeira que aceita vários tamanhos e idiomas, e que conhece o `glacier tree`.
const MOTOR_DAS_LISTAS: (u32, u32) = (0, 195);

const USO: &str = "uso: `glacier preview <arquivo.gv> [-o saida.png] [--size LxA] \
                   [--prop nome=valor]…` (veja `glacier --help`)";

#[derive(Debug, Default, PartialEq)]
struct Opcoes {
    arquivo: String,
    saida: Option<String>,
    release: bool,
    features: Option<String>,
    /// Os campos do JSON que o motor lê, já escritos (`"size":[1,2]`).
    campos: Vec<String>,
}

pub fn preview(e: &Estilo, argv: Vec<String>) -> io::Result<()> {
    desenha(e, argv, None)
}

/// `glacier tree <arquivo.gv> [--json]`: as opções da prévia, mas o que sai é a árvore
/// semântica, no `stdout`.
pub fn arvore(e: &Estilo, mut argv: Vec<String>) -> io::Result<()> {
    let n = argv.len();
    argv.retain(|a| a != "--json");
    let formato = if argv.len() < n { "json" } else { "texto" };
    desenha(e, argv, Some(formato))
}

fn desenha(e: &Estilo, argv: Vec<String>, arvore: Option<&str>) -> io::Result<()> {
    let (escolhida, argv) = config::extrair_configuracao(argv)?;
    let op = opcoes(argv)?;
    if arvore.is_some() && op.saida.is_some() {
        return Err(invalido(
            "`glacier tree` escreve no terminal; `-o` é do `preview`".into(),
        ));
    }

    let cwd = std::env::current_dir()?;
    let arquivo = cwd.join(&op.arquivo).canonicalize().map_err(|erro| {
        io::Error::new(erro.kind(), format!("não abri `{}`: {erro}", op.arquivo))
    })?;
    if arquivo.extension().is_none_or(|x| x != "gv") {
        return Err(invalido(format!("`{}` não é um .gv", op.arquivo)));
    }
    // O projeto é o do arquivo, e não o de onde o comando foi digitado.
    let raiz = localizar_acima(&arquivo, "Cargo.toml")
        .and_then(|m| m.parent().map(Path::to_path_buf))
        .ok_or_else(|| {
            invalido(format!(
                "nenhum Cargo.toml acima de {}: a prévia usa o app do projeto",
                arquivo.display()
            ))
        })?;
    let varias = |c: &String| c.starts_with("\"sizes\"") || c.starts_with("\"locales\"");
    if arvore.is_some() {
        exigir_motor(&raiz, MOTOR_DAS_LISTAS, "o `glacier tree`")?;
    } else if op.campos.iter().any(varias) {
        exigir_motor(
            &raiz,
            MOTOR_DAS_LISTAS,
            "a prévia com vários tamanhos ou idiomas",
        )?;
    } else {
        exigir_motor(&raiz, MOTOR_MINIMO, "a prévia")?;
    }

    let saida = match &op.saida {
        Some(s) => cwd.join(s),
        None => saida_padrao(&raiz, &arquivo),
    };
    // O `stdout` do `tree` é só da árvore.
    let cfg = match arvore {
        Some(_) => Config::carregar(&raiz, escolhida.as_deref())?,
        None => carregar_config(e, &raiz, escolhida.as_deref())?,
    };
    crate::deps::antes_do_build(e, &raiz, op.release)?;

    let mut cmd = Command::new("cargo");
    // Sem `--quiet`: a primeira prévia compila o app inteiro, e minutos em silêncio
    // parecem um travamento.
    cmd.arg("run").current_dir(&raiz);
    if op.release {
        cmd.arg("--release");
    }
    if let Some(features) = op.features.or_else(|| cfg.features(&["test"])) {
        cmd.args(["--features", &features]);
    }
    cmd.env("GLACIER_PREVIEW", &arquivo)
        .env("GLACIER_PREVIEW_OUT", &saida)
        .env(
            "GLACIER_PREVIEW_OPTIONS",
            format!("{{{}}}", op.campos.join(",")),
        );
    if let Some(formato) = arvore {
        cmd.env("GLACIER_TREE", formato);
        return exigir_sucesso(cmd.status(), "glacier tree");
    }
    passo(e, "cargo run (glacier preview)");
    exigir_sucesso(cmd.status(), "glacier preview")
}

fn saida_padrao(raiz: &Path, arquivo: &Path) -> PathBuf {
    let nome = arquivo.file_stem().unwrap_or_default().to_string_lossy();
    raiz.join("target/glacier-preview")
        .join(format!("{nome}.png"))
}

fn opcoes(argv: Vec<String>) -> io::Result<Opcoes> {
    let mut op = Opcoes::default();
    let (mut props, mut ctx, mut estado) = (Vec::new(), Vec::new(), Vec::new());
    let mut args = argv.into_iter();
    while let Some(arg) = args.next() {
        let mut valor = || {
            args.next()
                .ok_or_else(|| invalido(format!("`{arg}` precisa de um valor")))
        };
        match arg.as_str() {
            "-o" | "--output" => op.saida = Some(valor()?),
            "-F" | "--features" => op.features = Some(valor()?),
            "--release" => op.release = true,
            "--run" => op.campos.push("\"run\":true".into()),
            "--size" => op.campos.push(tamanhos(&valor()?)?),
            "--cursor" => op.campos.push(par("cursor", &valor()?, [',', ','])?),
            "--scale" => {
                let v = valor()?;
                let n = numero(&v).ok_or_else(|| invalido(format!("`--scale {v}`: um número")))?;
                op.campos.push(format!("\"scale\":{n}"));
            }
            "--locale" => {
                let v = valor()?;
                op.campos.push(if v.contains(',') {
                    let itens: Vec<_> = v.split(',').map(|l| texto(l.trim())).collect();
                    format!("\"locales\":[{}]", itens.join(","))
                } else {
                    format!("\"locale\":{}", texto(&v))
                });
            }
            "--screen" | "--theme" => {
                let v = valor()?;
                op.campos
                    .push(format!("{}:{}", texto(&arg[2..]), texto(&v)));
            }
            "--prop" => props.push(atribuicao(&arg, &valor()?)?),
            "--ctx" => ctx.push(atribuicao(&arg, &valor()?)?),
            "--state" => estado.push(atribuicao(&arg, &valor()?)?),
            outro if outro.starts_with('-') => {
                return Err(invalido(format!(
                    "opção desconhecida de `preview`: '{outro}'"
                )));
            }
            _ if op.arquivo.is_empty() => op.arquivo = arg,
            _ => return Err(invalido(USO.into())),
        }
    }
    if op.arquivo.is_empty() {
        return Err(invalido(USO.into()));
    }
    for (nome, itens) in [("props", props), ("ctx", ctx), ("state", estado)] {
        if !itens.is_empty() {
            op.campos
                .push(format!("\"{nome}\":{{{}}}", itens.join(",")));
        }
    }
    Ok(op)
}

/// Um tamanho é o `size` de sempre; uma lista (`360x640,1280x820`), uma imagem de cada.
fn tamanhos(v: &str) -> io::Result<String> {
    if !v.contains(',') {
        return par("size", v, ['x', 'X']);
    }
    let itens: Vec<String> = v
        .split(',')
        .map(|t| Ok(par("size", t, ['x', 'X'])?["\"size\":".len()..].to_string()))
        .collect::<io::Result<_>>()?;
    Ok(format!("\"sizes\":[{}]", itens.join(",")))
}

/// `360x240` → `"size":[360,240]`.
fn par(campo: &str, v: &str, separador: [char; 2]) -> io::Result<String> {
    v.split_once(separador)
        .and_then(|(a, b)| Some((numero(a.trim())?, numero(b.trim())?)))
        .map(|(a, b)| format!("\"{campo}\":[{a},{b}]"))
        .ok_or_else(|| {
            invalido(format!(
                "`--{campo} {v}`: use dois números separados por `{}`",
                separador[0]
            ))
        })
}

/// `nome=valor` → `"nome":valor`. O valor é lido como JSON quando é `true`, `false`, um
/// número, uma lista, um objeto ou um texto entre aspas; qualquer outra coisa é texto.
fn atribuicao(opcao: &str, v: &str) -> io::Result<String> {
    let (nome, valor) = v
        .split_once('=')
        .filter(|(nome, _)| !nome.is_empty())
        .ok_or_else(|| invalido(format!("`{opcao} {v}`: use nome=valor")))?;
    let cru = matches!(valor, "true" | "false")
        || numero(valor).is_some()
        || (valor.starts_with(['[', '{', '"']) && json::parse(valor).is_ok());
    let valor = if cru { valor.to_string() } else { texto(valor) };
    Ok(format!("{}:{valor}", texto(nome)))
}

/// `v`, se for um número na grafia do JSON (`007` e `1.` não são).
fn numero(v: &str) -> Option<&str> {
    let digitos = v.strip_prefix('-').unwrap_or(v);
    let ok = digitos.starts_with(|c: char| c.is_ascii_digit())
        && !(digitos.len() > 1
            && digitos.starts_with('0')
            && digitos[1..].starts_with(|c: char| c.is_ascii_digit()))
        && !digitos.ends_with('.')
        && !digitos.contains(".e")
        && !digitos.contains(".E")
        && v.parse::<f64>().is_ok_and(f64::is_finite);
    ok.then_some(v)
}

fn texto(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn exigir_motor(raiz: &Path, minimo: (u32, u32), quem: &str) -> io::Result<()> {
    if localizar_acima(raiz, "Cargo.lock").is_none() {
        // O `cargo run` o criaria de qualquer jeito, mas tarde demais para conferir.
        let _ = Command::new("cargo")
            .args(["metadata", "--quiet", "--format-version", "1"])
            .current_dir(raiz)
            .stdout(Stdio::null())
            .status();
    }
    let lock = localizar_acima(raiz, "Cargo.lock")
        .and_then(|l| std::fs::read_to_string(l).ok())
        .unwrap_or_default();
    let (maior, menor) = minimo;
    match versao_do_motor(&lock) {
        Some((versao, numeros)) if numeros < minimo => Err(invalido(format!(
            "o projeto usa o glacier-ui {versao}, e {quem} precisa do {maior}.{menor}: \
             troque a versão no Cargo.toml e rode `cargo update -p glacier-ui`"
        ))),
        Some(_) => Ok(()),
        None => Err(invalido(format!(
            "não achei o glacier-ui no Cargo.lock de {}: {quem} usa o app do projeto",
            raiz.display()
        ))),
    }
}

/// A versão do `glacier-ui` num `Cargo.lock` (a menor, se houver duas).
fn versao_do_motor(lock: &str) -> Option<(&str, (u32, u32))> {
    let mut linhas = lock.lines();
    let mut achadas = Vec::new();
    while let Some(linha) = linhas.next() {
        if linha.trim() != "name = \"glacier-ui\"" {
            continue;
        }
        let versao = linhas
            .next()?
            .trim()
            .strip_prefix("version = \"")?
            .strip_suffix('"')?;
        let mut partes = versao.split('.').map(|p| p.parse().ok());
        achadas.push((versao, (partes.next()??, partes.next()??)));
    }
    achadas.into_iter().min_by_key(|(_, n)| *n)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn le(args: &[&str]) -> io::Result<Opcoes> {
        opcoes(args.iter().map(|a| a.to_string()).collect())
    }

    #[test]
    fn as_opcoes_viram_o_json_do_motor() {
        let op = le(&[
            "a.gv",
            "--size",
            "360x240",
            "--cursor",
            "3,4",
            "--prop",
            "titulo=Olá \"x\"",
            "--prop",
            "n=42",
            "--state",
            "aberto=true",
            "--run",
        ])
        .unwrap();
        assert_eq!(op.arquivo, "a.gv");
        let json = format!("{{{}}}", op.campos.join(","));
        assert_eq!(
            json,
            r#"{"size":[360,240],"cursor":[3,4],"run":true,"props":{"titulo":"Olá \"x\"","n":42},"state":{"aberto":true}}"#
        );
        assert!(json::parse(&json).is_ok());
    }

    #[test]
    fn varios_tamanhos_e_idiomas_viram_listas() {
        let op = le(&["a.gv", "--size", "360x640,1280x820", "--locale", "pt-BR,en"]).unwrap();
        assert_eq!(
            op.campos,
            [
                r#""sizes":[[360,640],[1280,820]]"#,
                r#""locales":["pt-BR","en"]"#
            ]
        );
        let op = le(&["a.gv", "--size", "1x2", "--locale", "en"]).unwrap();
        assert_eq!(op.campos, [r#""size":[1,2]"#, r#""locale":"en""#]);
        assert!(le(&["a.gv", "--size", "1x2,"]).is_err());
    }

    #[test]
    fn so_o_que_e_json_deixa_de_ser_texto() {
        for (v, esperado) in [
            ("a=1.5", r#""a":1.5"#),
            ("a=-2", r#""a":-2"#),
            ("a=007", r#""a":"007""#),
            ("a=1.234.567", r#""a":"1.234.567""#),
            ("a=1.", r#""a":"1.""#),
            ("a=inf", r#""a":"inf""#),
            ("a=\"42\"", r#""a":"42""#),
            ("a=[1,2]", r#""a":[1,2]"#),
            ("a=[x", r#""a":"[x""#),
            ("a=b=c", r#""a":"b=c""#),
            ("a=", r#""a":"""#),
        ] {
            assert_eq!(atribuicao("--prop", v).unwrap(), esperado, "{v}");
        }
        assert!(atribuicao("--prop", "sem").is_err());
    }

    #[test]
    fn argumento_errado_e_erro() {
        assert!(le(&[]).is_err());
        assert!(le(&["a.gv", "b.gv"]).is_err());
        assert!(le(&["a.gv", "--size", "360"]).is_err());
        assert!(le(&["a.gv", "--sise", "1x1"]).is_err());
        assert!(le(&["a.gv", "-o"]).is_err());
    }

    #[test]
    fn a_versao_do_motor_sai_do_lock() {
        let lock = "[[package]]\nname = \"glacier-ui-x\"\nversion = \"9.0.0\"\n\n\
                    [[package]]\nname = \"glacier-ui\"\nversion = \"0.193.1\"\n";
        let (versao, numeros) = versao_do_motor(lock).unwrap();
        assert_eq!((versao, numeros), ("0.193.1", (0, 193)));
        assert!(numeros < MOTOR_MINIMO);
        assert!(versao_do_motor("").is_none());
    }
}
