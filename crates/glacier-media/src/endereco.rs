//! O que pode ser aberto. Toda origem passa por aqui antes de chegar ao motor.

use std::path::{Path, PathBuf};

use crate::{Erro, TipoDeErro};

/// Uma legenda maior que isto não é texto nem um PGS de filme.
const TETO_DA_LEGENDA: u64 = 64 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Destino {
    /// Absoluto, e já conferido que é um arquivo.
    Arquivo(PathBuf),
    Http {
        url: String,
        local: bool,
    },
}

fn recusado(m: impl Into<String>) -> Erro {
    Erro::new(TipoDeErro::Recusado, m)
}

pub(crate) fn conferir(endereco: &str, rede: bool) -> Result<Destino, Erro> {
    if endereco.chars().any(|c| c.is_control()) {
        return Err(recusado("o endereço tem um caractere de controle"));
    }
    let Some((esquema, resto)) = endereco.split_once("://") else {
        return arquivo(Path::new(endereco), rede);
    };
    match esquema.to_ascii_lowercase().as_str() {
        "file" => {
            // `file://servidor/…` é um caminho de rede.
            let caminho = resto.strip_prefix("localhost").unwrap_or(resto);
            if !caminho.starts_with('/') {
                return Err(recusado(format!(
                    "não é um arquivo desta máquina: {endereco}"
                )));
            }
            let caminho = decodificar(caminho)?;
            // `file:///C:/filme.mkv`
            let caminho = if cfg!(windows) {
                &caminho[1..]
            } else {
                &caminho
            };
            arquivo(Path::new(caminho), rede)
        }
        esquema @ ("http" | "https") => {
            let local = e_local(resto);
            if !local && !rede {
                return Err(recusado(format!(
                    "endereço de fora da máquina, sem a rede liberada: {endereco}"
                )));
            }
            Ok(Destino::Http {
                url: format!("{esquema}://{resto}"),
                local,
            })
        }
        outro => Err(recusado(format!("não abro endereços {outro}://"))),
    }
}

/// Só as três formas exatas. Qualquer outra (um `usuario@`, um `127.1`) conta como de fora: na
/// dúvida, quem abre tem de liberar a rede.
fn e_local(resto: &str) -> bool {
    let fim = resto.find(['/', '?', '#', '\\']).unwrap_or(resto.len());
    let autoridade = resto[..fim].to_ascii_lowercase();
    ["127.0.0.1", "localhost", "[::1]"].iter().any(|nome| {
        autoridade.strip_prefix(nome).is_some_and(|porta| {
            porta.is_empty()
                || porta
                    .strip_prefix(':')
                    .is_some_and(|p| p.parse::<u16>().is_ok())
        })
    })
}

pub(crate) fn arquivo(caminho: &Path, rede: bool) -> Result<Destino, Erro> {
    // `\\servidor\pasta`: abrir já manda a senha do Windows para o servidor.
    let texto = caminho.to_string_lossy();
    if cfg!(windows) && !rede && (texto.starts_with(r"\\") || texto.starts_with("//")) {
        return Err(recusado(format!(
            "pasta de rede, sem a rede liberada: {texto}"
        )));
    }
    let leitura = |m: String| Erro::new(TipoDeErro::Leitura, m);
    // Absoluto também para que um nome como `memory:` ou `-x` não seja lido como outra coisa.
    let absoluto = std::path::absolute(caminho).map_err(|e| leitura(format!("{texto}: {e}")))?;
    let dados = std::fs::metadata(&absoluto).map_err(|e| leitura(format!("{texto}: {e}")))?;
    if !dados.is_file() {
        return Err(leitura(format!("não é um arquivo: {texto}")));
    }
    Ok(Destino::Arquivo(absoluto))
}

pub(crate) fn legenda(caminho: &Path, rede: bool) -> Result<PathBuf, Erro> {
    let Destino::Arquivo(caminho) = arquivo(caminho, rede)? else {
        return Err(recusado("a legenda precisa ser um arquivo"));
    };
    let tamanho = std::fs::metadata(&caminho).map_or(0, |d| d.len());
    if tamanho > TETO_DA_LEGENDA {
        return Err(recusado(format!(
            "legenda grande demais: {}",
            caminho.display()
        )));
    }
    Ok(caminho)
}

fn decodificar(texto: &str) -> Result<String, Erro> {
    let ruim = || recusado(format!("endereço malformado: {texto}"));
    let mut bytes = Vec::with_capacity(texto.len());
    let mut resto = texto.as_bytes();
    while let [b, fim @ ..] = resto {
        resto = fim;
        if *b != b'%' {
            bytes.push(*b);
            continue;
        }
        let par = fim
            .get(..2)
            .filter(|p| p.iter().all(u8::is_ascii_hexdigit))
            .ok_or_else(ruim)?;
        let par = std::str::from_utf8(par).map_err(|_| ruim())?;
        bytes.push(u8::from_str_radix(par, 16).map_err(|_| ruim())?);
        resto = &fim[2..];
    }
    if bytes.contains(&0) {
        return Err(ruim());
    }
    String::from_utf8(bytes).map_err(|_| ruim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn local(e: &str) -> Option<bool> {
        match conferir(e, true) {
            Ok(Destino::Http { local, .. }) => Some(local),
            _ => None,
        }
    }

    #[test]
    fn so_as_formas_exatas_sao_locais() {
        for e in [
            "http://127.0.0.1:8080/a",
            "HTTP://LocalHost/a",
            "http://[::1]:1?x",
            "http://127.0.0.1",
        ] {
            assert_eq!(local(e), Some(true), "{e}");
            assert!(conferir(e, false).is_ok(), "{e}");
        }
        for e in [
            "http://127.0.0.1@fora.com/a",
            "http://127.0.0.1:80@fora.com/a",
            "http://127.0.0.1.fora.com/",
            "http://localhost.fora.com/",
            "http://localhost:99999/",
            "http://fora.com/#@127.0.0.1",
            "https://fora.com/a.mp4",
        ] {
            assert_eq!(local(e), Some(false), "{e}");
            assert_eq!(
                conferir(e, false).unwrap_err().tipo,
                TipoDeErro::Recusado,
                "{e}"
            );
        }
    }

    #[test]
    fn esquemas_da_mpv_nao_passam_nem_com_rede() {
        for e in [
            "edl:///etc/passwd",
            "lavf://x",
            "av://lavfi:testsrc",
            "memory://x",
            "glacier://1",
            "smb://a/b",
        ] {
            assert_eq!(
                conferir(e, true).unwrap_err().tipo,
                TipoDeErro::Recusado,
                "{e}"
            );
        }
        assert!(conferir("http://127.0.0.1/a\nb", true).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn arquivo_vira_absoluto_e_tem_de_existir() {
        let nome = format!("glacier media {}.txt", std::process::id());
        let caminho = std::env::temp_dir().join(nome);
        std::fs::write(&caminho, "x").unwrap();
        let url = format!("file://{}", caminho.display()).replace(' ', "%20");
        assert_eq!(conferir(&url, false), Ok(Destino::Arquivo(caminho.clone())));
        std::fs::remove_file(&caminho).unwrap();
        assert_eq!(conferir(&url, false).unwrap_err().tipo, TipoDeErro::Leitura);
        assert_eq!(
            conferir("/dev/zero", false).unwrap_err().tipo,
            TipoDeErro::Leitura
        );
        assert!(conferir("file://servidor/a", false).is_err());
        assert!(conferir("file:///a%2", false).is_err());
        assert!(conferir("file:///a%+1", false).is_err());
        assert!(conferir("file:///a%00", false).is_err());
    }
}
