//! `glacier docs` — a referência da lib, embutida no binário.
//!
//! O `AGENTS.md` de um projeto gerado é curto e aponta para cá: o agente (ou a
//! pessoa) carrega só a entrada de que precisa, na versão do motor que esta CLI
//! acompanha, sem rede.

use std::io::{self, Write};

use crate::embedded::VERSAO_MOTOR;

struct Topico {
    nome: &'static str,
    resumo: &'static str,
    texto: &'static str,
}

macro_rules! topicos {
    ($($nome:literal => $resumo:literal),+ $(,)?) => {
        &[$(Topico {
            nome: $nome,
            resumo: $resumo,
            texto: include_str!(concat!("../referencia/", $nome, ".md")),
        }),+]
    };
}

const TOPICOS: &[Topico] = topicos![
    "sintaxe" => "a gramática do .gv",
    "conceitos" => "contexto, MVVM, ações, navegação, condicionais, responsivo",
    "projeto" => "onde cada arquivo vai; glacier.jsonc",
    "bibliotecas" => "glacier add: usar, ajustar, entregar e escrever uma biblioteca de UI",
    "exemplo" => "um app inteiro, comentado, e o main.rs",
    "estilo" => "as convenções de escrita do .gv e do .gss",
    "catalogo" => "o esqueleto de um .gv e o que vale em qualquer tag",
    "layout" => "column, row, grid, scrollable, splitter…",
    "texto" => "text, prose, markdown, imagem, progresso, avisos",
    "entrada" => "campos, botões, form e validação",
    "escolha" => "select, combo, listas, paginação",
    "data-hora" => "calendário e seletores de data e hora",
    "graficos" => "medidores, gráficos e canvas",
    "tabelas" => "tableview e treeview",
    "navegacao" => "abas, wizard, accordion, molduras",
    "sobreposicao" => "popover, dialog flutuante, drag and drop, dock",
    "menus" => "menus, toolbar, barra de status, janela",
    "template" => "if, each, slots, state, lazy_import, render",
    "dialogos" => "o dialog com corpo em markup",
    "gss" => "seletores, propriedades, variáveis, @media",
    "tema" => "theme.json, claro e escuro",
    "convencoes" => "o que atravessa o catálogo inteiro; acessibilidade",
    "scripts" => "onde vai cada código, ganchos do motor, erros, módulos",
    "api" => "funções Luau: avisos, i18n, áudio, janelas, tempo, arquivos",
    "rede" => "fetch, http, sse, websocket",
    "api-dialogos" => "confirm, prompt, seletores de arquivo, progresso",
    "cli" => "check, fmt, serve, new: as opções, os códigos do check, variáveis de ambiente",
    "testes" => "glacier test e a árvore avaliada",
    "previa" => "glacier preview: ver uma tela ou um componente num PNG",
    "viewmodel" => "estado, derivados, validação, comandos, `queries` e `app_store`",
    "rust" => "o que o Rust dá; expor funções ao script",
    "receitas" => "soluções prontas",
    "desempenho" => "o que custa num quadro e como medir",
    "armadilhas" => "o que já custou diagnóstico errado",
];

/// As outras grafias que o parser aceita, e a tag sob a qual cada uma está
/// documentada.
const APELIDOS: &[(&str, &str)] = &[
    ("busy_indicator", "spinner"),
    ("busyindicator", "spinner"),
    ("collapse", "reveal"),
    ("completer", "autocomplete"),
    ("datepicker", "dateedit"),
    ("datetimepicker", "datetimeedit"),
    ("editablecombo", "comboedit"),
    ("editableselect", "comboedit"),
    ("editor", "textarea"),
    ("keysequenceedit", "shortcutinput"),
    ("knob", "dial"),
    ("miller", "columnview"),
    ("panegrid", "splitter"),
    ("picklist", "select"),
    ("radiobutton", "radio"),
    ("seletor", "select"),
    ("spacer", "space"),
    ("switch", "toggle"),
    ("texteditor", "textarea"),
    ("timepicker", "timeedit"),
    ("toggler", "toggle"),
    ("wizard_nav", "wizardnav"),
    ("wrap", "flow"),
];

pub fn docs(argv: Vec<String>) -> io::Result<()> {
    avisar_versao();
    let saida = match argv.first().map(String::as_str) {
        None => indice(),
        Some("buscar") => buscar(&argv[1..].join(" "))?,
        Some(nome) => consultar(nome)?,
    };
    // `glacier docs api | head` fecha o pipe no meio: não é erro.
    match io::stdout().write_all(saida.as_bytes()) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        outro => outro,
    }
}

fn indice() -> String {
    let mut s = format!("Referência do glacier-ui {VERSAO_MOTOR}\n\n");
    for t in TOPICOS {
        s.push_str(&format!("  {:<14}{}\n", t.nome, t.resumo));
    }
    s.push_str(
        "\n  glacier docs <tópico>        o tópico inteiro\
         \n  glacier docs <widget|função> só a entrada (ex.: button, fetch)\
         \n  glacier docs buscar <termo>  onde o termo aparece\n",
    );
    s
}

fn consultar(nome: &str) -> io::Result<String> {
    if let Some(t) = TOPICOS.iter().find(|t| t.nome == nome) {
        return Ok(t.texto.to_string());
    }
    if let Some((_, tag)) = APELIDOS.iter().find(|(a, _)| a.eq_ignore_ascii_case(nome)) {
        return Ok(format!(
            "'{nome}' é outra grafia de '{tag}'.\n\n{}",
            consultar(tag)?
        ));
    }
    let achadas: Vec<String> = TOPICOS
        .iter()
        .flat_map(|t| {
            entradas(t.texto, nome)
                .into_iter()
                .map(move |e| format!("[tópico: {}]\n\n{e}", t.nome))
        })
        .collect();
    if achadas.is_empty() {
        // Tags (`hr`, `md`) citadas só dentro de outra entrada: as
        // linhas que as nomeiam entre crases ainda levam ao lugar certo.
        let mencoes = buscar(&format!("`{nome}"))?;
        return Ok(format!(
            "sem entrada própria para '{nome}'; onde é citado:\n\n{mencoes}"
        ));
    }
    Ok(achadas.join("\n"))
}

fn buscar(termo: &str) -> io::Result<String> {
    if termo.is_empty() {
        return Err(nao_achado("`glacier docs buscar` precisa do termo".into()));
    }
    let alvo = termo.to_lowercase();
    let mut s = String::new();
    for t in TOPICOS {
        for linha in t.texto.lines() {
            if linha.to_lowercase().contains(&alvo) {
                s.push_str(&format!("{}: {}\n", t.nome, linha.trim()));
            }
        }
    }
    if s.is_empty() {
        return Err(nao_achado(format!("nada sobre '{termo}' na referência")));
    }
    Ok(s)
}

fn nao_achado(msg: String) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, msg)
}

/// A linha abre a entrada de um widget (`**`nome(…)`**`) ou de uma função
/// (`#### `nome(…)``)?
fn abre_entrada(linha: &str) -> bool {
    linha.starts_with("**`") || (linha.starts_with("####") && linha.contains('`'))
}

/// O título nomeia `nome`? Vale qualquer trecho entre crases dele, comparado até
/// o primeiro caractere que não é de identificador (`grid(columns = …)` é
/// `grid`). Em `**…**`, só os trechos em negrito são título: o resto é prosa.
fn nomeia(linha: &str, nome: &str) -> bool {
    let titulos: Vec<&str> = if linha.starts_with("**") {
        linha.split("**").skip(1).step_by(2).collect()
    } else {
        vec![linha]
    };
    let mut trechos = titulos.iter().flat_map(|t| t.split('`').skip(1).step_by(2));
    trechos.any(|trecho| {
        let ident = trecho
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
            .next()
            .unwrap_or("");
        ident.eq_ignore_ascii_case(nome)
    })
}

/// Os blocos de `texto` que documentam `nome`, cada um até a próxima entrada ou
/// seção.
fn entradas(texto: &str, nome: &str) -> Vec<String> {
    let linhas: Vec<&str> = texto.lines().collect();
    let mut saida = Vec::new();
    let mut cercado = false;
    let mut i = 0;
    while i < linhas.len() {
        cercado ^= linhas[i].trim_start().starts_with("```");
        if cercado || !abre_entrada(linhas[i]) || !nomeia(linhas[i], nome) {
            i += 1;
            continue;
        }
        let funcao = linhas[i].starts_with('#');
        let mut fim = i + 1;
        let mut dentro = false;
        while fim < linhas.len() {
            let l = linhas[fim];
            dentro ^= l.trim_start().starts_with("```");
            // Uma entrada de widget leva junto os próprios `####` (o `form` tem
            // três); a de função acaba no título seguinte.
            let corta = !dentro
                && (l.starts_with("## ")
                    || l.starts_with("### ")
                    || l.starts_with("**`")
                    || (funcao && l.starts_with("####")));
            if corta {
                break;
            }
            fim += 1;
        }
        saida.push(format!("{}\n", linhas[i..fim].join("\n").trim_end()));
        i = fim;
    }
    saida
}

/// Avisa, no stderr, quando o projeto pede outro `MAJOR.MINOR` do motor: a
/// referência embutida é a desta CLI, não a do app.
fn avisar_versao() {
    let Ok(mut dir) = std::env::current_dir() else {
        return;
    };
    loop {
        if let Ok(manifesto) = std::fs::read_to_string(dir.join("Cargo.toml"))
            && let Some(pedida) = versao_pedida(&manifesto)
        {
            if pedida != VERSAO_MOTOR {
                eprintln!(
                    "aviso: o projeto usa glacier-ui {pedida} e esta referência é da \
                     {VERSAO_MOTOR}. Atualize a CLI (`cargo install glacier-cli`) ou o projeto."
                );
            }
            return;
        }
        if !dir.pop() {
            return;
        }
    }
}

/// O `MAJOR.MINOR` de `glacier-ui` num `Cargo.toml`, se declarado com versão.
fn versao_pedida(manifesto: &str) -> Option<String> {
    let valor = manifesto.lines().find_map(|l| {
        l.trim()
            .strip_prefix("glacier-ui")?
            .trim_start()
            .strip_prefix('=')
    })?;
    let depois = match valor.find("version") {
        Some(i) => &valor[i..],
        None if valor.trim_start().starts_with('"') => valor,
        None => return None,
    };
    let versao = depois
        .split('"')
        .nth(1)?
        .trim_start_matches(['^', '=', '~']);
    let mut partes = versao.split('.');
    Some(format!("{}.{}", partes.next()?, partes.next()?))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn entrada_de_widget_e_de_funcao() {
        for nome in [
            "button",
            "donut",
            "grid",
            "tableview",
            "form",
            "Badge",
            "fetch",
            "video",
            "videoplayer",
            "seekbar",
            "idlearea",
            "flash",
            "filedrop",
            "subtitlestyle",
            "subtitlesample",
            "confirm",
            "app_store",
            "app_reset",
            "copy",
        ] {
            assert!(consultar(nome).is_ok(), "sem entrada para {nome}");
        }
        let grid = consultar("grid").unwrap();
        assert!(grid.contains("row_spacing"));
        assert!(
            !grid.contains("**`flow`**"),
            "vazou para a entrada seguinte"
        );
        assert!(consultar("button").unwrap().contains("[tópico: entrada]"));
        assert!(consultar("nao_existe").is_err());
    }

    /// O `AGENTS.md` gerado é o índice: um tópico que ele cite e não exista
    /// manda o agente para um erro.
    #[test]
    fn agents_md_e_curto_e_cita_so_o_que_existe() {
        let agents = include_str!("../templates/_comum/AGENTS.md");
        assert!(
            agents.lines().count() <= 120,
            "o AGENTS.md voltou a crescer"
        );
        for citado in [
            "sintaxe",
            "conceitos",
            "catalogo",
            "layout",
            "gss",
            "tema",
            "scripts",
            "viewmodel",
            "testes",
            "bibliotecas",
            "armadilhas",
        ] {
            assert!(agents.contains(&format!("`{citado}`")), "{citado}");
            assert!(TOPICOS.iter().any(|t| t.nome == citado), "{citado}");
        }
    }

    #[test]
    fn todo_apelido_leva_a_algum_lugar() {
        for (apelido, _) in APELIDOS {
            assert!(consultar(apelido).is_ok(), "{apelido}");
        }
    }

    #[test]
    fn le_a_versao_do_manifesto() {
        let v = |s| versao_pedida(s);
        assert_eq!(v("glacier-ui = \"0.192\""), Some("0.192".into()));
        assert_eq!(
            v("glacier-ui = { version = \"0.180.2\", features = [\"x\"] }"),
            Some("0.180".into())
        );
        assert_eq!(v("glacier-ui = { path = \"../..\" }"), None);
    }
}
