//! A avaliação das expressões do `.gv`. A sintaxe (a árvore e o parser) mora no
//! `glacier-markup`, que o `build.rs` de um app também usa; aqui fica o que depende do
//! motor: as funções do i18n e as de media.

pub use glacier_markup::expr::*;

pub(crate) fn iguais(a: &Valor, b: &Valor) -> bool {
    if a.texto() == b.texto() {
        return true;
    }
    match (a.num(), b.num()) {
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// `a op b`.
pub(crate) fn compara(op: Op, a: &Valor, b: &Valor) -> bool {
    match op {
        Op::Igual => return iguais(a, b),
        Op::Diferente => return !iguais(a, b),
        _ => {}
    }
    let (Some(x), Some(y)) = (a.num(), b.num()) else {
        return false;
    };
    match op {
        Op::Menor => x < y,
        Op::MenorIgual => x <= y,
        Op::Maior => x > y,
        _ => x >= y,
    }
}

/// `item in lista`.
pub(crate) fn contido(item: &Valor, lista: &Valor) -> bool {
    lista.itens().iter().any(|v| iguais(v, item))
}

/// `json(a, b)`: os argumentos com o tipo num array JSON.
pub(crate) fn json(itens: &[Valor]) -> Valor {
    let itens: Vec<serde_json::Value> = itens.iter().map(Valor::json).collect();
    Valor::Texto(serde_json::Value::Array(itens).to_string())
}

// ───────────────────────────── avaliação ─────────────────────────────

/// Avalia `e` lendo o contexto como **texto** (o contexto do motor é
/// `String → String`). Uma chave volta como `Valor::Texto`, e o tipo é inferido
/// na operação — o comportamento de sempre.
pub fn avalia(e: &Expr, ler: &mut dyn FnMut(&str) -> Option<String>) -> Valor {
    let mut l = |k: &str| ler(k).map(Valor::Texto);
    avalia_tipado(e, &mut l)
}

/// Avalia `e` com o **tipo** de cada chave à mão: `ler` devolve o `Valor` da
/// chave, refeito da tag que o `ctx_types` guardou (`@ativo` é `Bool`, `@n` é
/// `Num`, `@lista` é `Lista`). É o caminho do `eval` desde a Frente 1 do
/// `TODO.md`: `if @ativo` testa o booleano, `@n > 3` testa o número, e uma lista
/// é lista sem passar por `json.encode`.
///
/// A leitura continua passando por uma única closure, e é ela que registra a
/// dependência — ver o doc do módulo.
pub fn avalia_tipado(e: &Expr, ler: &mut dyn FnMut(&str) -> Option<Valor>) -> Valor {
    match e {
        Expr::Lit(v) => v.clone(),
        Expr::Ref(k) => ler(k).unwrap_or(Valor::Nulo),
        Expr::Lista(itens) => Valor::Lista(itens.iter().map(|i| avalia_tipado(i, ler)).collect()),
        Expr::Nao(x) => Valor::Bool(!avalia_tipado(x, ler).verdadeiro()),
        Expr::E(a, b) => {
            Valor::Bool(avalia_tipado(a, ler).verdadeiro() && avalia_tipado(b, ler).verdadeiro())
        }
        Expr::Ou(a, b) => {
            Valor::Bool(avalia_tipado(a, ler).verdadeiro() || avalia_tipado(b, ler).verdadeiro())
        }
        Expr::Cmp(op, a, b) => {
            let (a, b) = (avalia_tipado(a, ler), avalia_tipado(b, ler));
            Valor::Bool(compara(*op, &a, &b))
        }
        Expr::Em(item, lista) => {
            let item = avalia_tipado(item, ler);
            let lista = avalia_tipado(lista, ler);
            Valor::Bool(contido(&item, &lista))
        }
        Expr::Vazio(x, negado) => Valor::Bool(avalia_tipado(x, ler).vazio() != *negado),
        Expr::Se(c, a, b) => {
            if avalia_tipado(c, ler).verdadeiro() {
                avalia_tipado(a, ler)
            } else {
                match b {
                    Some(b) => avalia_tipado(b, ler),
                    None => Valor::Texto(String::new()),
                }
            }
        }
        // `@a ?? @b`: o lado esquerdo só cede quando a chave **não existe**. Uma
        // chave existente com texto vazio é o que o app gravou, não um ausente.
        Expr::Senao(a, b) => match avalia_tipado(a, ler) {
            Valor::Nulo => avalia_tipado(b, ler),
            v => v,
        },
        Expr::Interp(partes) => {
            let mut out = String::new();
            for p in partes {
                match p {
                    Parte::Texto(t) => out.push_str(t),
                    Parte::Chave(k) => {
                        if let Some(v) = ler(k) {
                            out.push_str(&v.texto());
                        }
                    }
                }
            }
            Valor::Texto(out)
        }
        Expr::Padrao(k, padrao) => match ler(k) {
            Some(v) => v,
            None => Valor::Texto(padrao.clone()),
        },
        // `json(a, b)`: os argumentos COM o tipo (literal `true` é booleano, `3` é
        // número; uma chave tipada do contexto chega com o tipo dela desde a
        // Frente 1) num array JSON — é o que a ação `nome(a, b)` do `.gv` carrega
        // até o handler Luau.
        Expr::Chamada(nome, pos, _) if nome == "json" => {
            let itens: Vec<Valor> = pos.iter().map(|p| avalia_tipado(p, ler)).collect();
            json(&itens)
        }
        // `value_of(@qual, "campo")`, com o tipo da chave lida, como o `@chave` escrito direto.
        Expr::Chamada(nome, pos, _) if nome == "value_of" => {
            let partes: Vec<String> = pos
                .iter()
                .map(|p| avalia_tipado(p, ler).texto().into_owned())
                .collect();
            ler(&partes.join(".")).unwrap_or(Valor::Nulo)
        }
        Expr::Chamada(nome, pos, nomeados) => {
            let pos: Vec<String> = pos
                .iter()
                .map(|p| avalia_tipado(p, ler).texto().into_owned())
                .collect();
            let nomeados: Vec<(String, String)> = nomeados
                .iter()
                .map(|(k, v)| (k.clone(), avalia_tipado(v, ler).texto().into_owned()))
                .collect();
            chama(nome, &pos, &nomeados, &mut |k| {
                ler(k).map(|v| v.texto().into_owned())
            })
        }
    }
}

/// As funções da linguagem. `t`/`num`/`date` são do i18n; as outras, daqui.
pub(crate) fn chama(
    nome: &str,
    pos: &[String],
    nomeados: &[(String, String)],
    ler: &mut dyn FnMut(&str) -> Option<String>,
) -> Valor {
    let primeiro = pos.first().map(String::as_str).unwrap_or("");
    match nome {
        "media.between" => {
            let (Some(a), Some(b)) = (pos.first(), pos.get(1)) else {
                return Valor::Nulo;
            };
            let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) else {
                return Valor::Nulo;
            };
            Valor::Bool(
                a <= b
                    && crate::eval::media_width()
                        .is_some_and(|w| (a as f32..b as f32).contains(&w)),
            )
        }
        "media.is" => {
            let Some(nome) = pos.first() else {
                return Valor::Nulo;
            };
            Valor::Bool(crate::eval::media_is(nome))
        }
        // A largura do container é uma leitura do contexto, e passa por `ler` para a
        // avaliação saber que depende dela.
        "container.between" | "container.is" => {
            let largura = ler("__container.width").and_then(|l| l.parse::<f32>().ok());
            let (Some(l), Some(a)) = (largura, pos.first()) else {
                return Valor::Nulo;
            };
            if nome == "container.is" {
                return Valor::Bool(crate::eval::faixa_casa(a, l));
            }
            let limite = |t: &str| t.trim().parse::<f32>().ok();
            match (limite(a), pos.get(1).and_then(|b| limite(b))) {
                (Some(a), Some(b)) => Valor::Bool((a..b).contains(&l)),
                _ => Valor::Nulo,
            }
        }
        "t" | "num" | "date" => {
            Valor::Texto(crate::i18n::chama(nome, pos, nomeados, ler).unwrap_or_default())
        }
        "len" => Valor::Num(match Valor::Texto(primeiro.to_string()) {
            v if primeiro.trim_start().starts_with('[') => v.itens().len() as f64,
            _ => primeiro.chars().count() as f64,
        }),
        "lower" => Valor::Texto(primeiro.to_lowercase()),
        "upper" => Valor::Texto(primeiro.to_uppercase()),
        "trim" => Valor::Texto(primeiro.trim().to_string()),
        "percent" => Valor::Texto(
            primeiro
                .trim()
                .parse::<f64>()
                .map(|n| format!("{}%", (n * 100.0).round()))
                .unwrap_or_default(),
        ),
        // Um tempo que ainda não se sabe fica vazio, e não `0:00`.
        "duration" => Valor::Texto(
            primeiro
                .trim()
                .parse()
                .map(crate::blocos::relogio)
                .unwrap_or_default(),
        ),
        _ => Valor::Nulo,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn ctx(pares: &[(&str, &str)]) -> impl FnMut(&str) -> Option<String> {
        let m: HashMap<String, String> = pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| m.get(k).cloned()
    }

    fn ev(src: &str, pares: &[(&str, &str)]) -> String {
        let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut l = ctx(pares);
        avalia(&e, &mut l).texto().into_owned()
    }

    #[test]
    fn texto_entre_aspas_interpola_chave() {
        // O `TabButton` do rustploy: `if @current == "@target"` compara valores.
        assert_eq!(
            ev(
                r#"@current == "@target""#,
                &[("current", "logs"), ("target", "logs")]
            ),
            "true"
        );
        assert_eq!(
            ev(
                r#"@current == "@target""#,
                &[("current", "logs"), ("target", "env")]
            ),
            "false"
        );
        assert_eq!(
            ev(r#"@aba == "@tab.id""#, &[("aba", "web"), ("tab.id", "web")]),
            "true"
        );
        assert_eq!(ev(r#""v@versao.""#, &[("versao", "1.2")]), "v1.2.");
        assert_eq!(ev(r#"'@@admin'"#, &[("admin", "x")]), "@admin");
        assert_eq!(ev(r#""sem chave""#, &[]), "sem chave");
        assert_eq!(ev(r#""@ausente""#, &[]), "");
        assert_eq!(ev(r#""@3""#, &[]), "@3");
    }

    #[test]
    fn precedencia_e_ou_nao() {
        assert_eq!(
            ev("@a || @b && @c", &[("a", ""), ("b", "true"), ("c", "")]),
            "false"
        );
        assert_eq!(ev("(@a || @b) && !@c", &[("a", "true"), ("c", "")]), "true");
        assert_eq!(ev("!@a", &[]), "true");
    }

    #[test]
    fn comparacao_numerica_e_de_texto() {
        assert_eq!(ev("@n > 80", &[("n", "81")]), "true");
        assert_eq!(ev("@n >= 80", &[("n", "79.5")]), "false");
        assert_eq!(ev("@n == 1", &[("n", "1.0")]), "true");
        assert_eq!(ev("@s == \"api\"", &[("s", "api")]), "true");
        assert_eq!(ev("@s != 'api'", &[("s", "web")]), "true");
        // Texto contra número em `<`: falso, nunca comparação lexicográfica.
        assert_eq!(ev("@s < 3", &[("s", "abc")]), "false");
        // `"true"` do contexto é igual ao literal `true`.
        assert_eq!(ev("@b == true", &[("b", "true")]), "true");
    }

    #[test]
    fn verdade_de_texto() {
        assert_eq!(ev("@x ? 'v' : 'f'", &[("x", "")]), "f");
        for texto in ["true", "1", "abc", "false", "0", "no", "off", "null", "[]"] {
            assert_eq!(ev("@x ? 'v' : 'f'", &[("x", texto)]), "v", "{texto:?}");
        }
        assert_eq!(ev("@ausente ? 'v' : 'f'", &[]), "f");
    }

    #[test]
    fn is_empty_em_cada_tipo() {
        assert_eq!(ev("@x is empty", &[("x", "")]), "true");
        assert_eq!(ev("@x is empty", &[("x", "[]")]), "false");
        assert_eq!(ev("[] is empty", &[]), "true");
        assert_eq!(ev("@x is empty", &[]), "true");
        // A armadilha antiga: um texto comum contava como vazio.
        assert_eq!(ev("@x is empty", &[("x", "olá")]), "false");
        assert_eq!(ev("@x is not empty", &[("x", "[1,2]")]), "true");
    }

    #[test]
    fn in_com_os_tres_formatos_de_lista() {
        assert_eq!(
            ev("@k in [\"int\", \"double\"]", &[("k", "double")]),
            "true"
        );
        assert_eq!(
            ev("@k in @l", &[("k", "b"), ("l", "[\"a\",\"b\"]")]),
            "true"
        );
        assert_eq!(ev("@k in @l", &[("k", "b"), ("l", "a, b c")]), "true");
        assert_eq!(ev("\"x\" in @l", &[("l", "a b")]), "false");
        assert_eq!(ev("3 in [1, 2, 3]", &[]), "true");
    }

    #[test]
    fn ternario_e_padrao() {
        assert_eq!(ev("@n > 80 ? '⚠ ' : ''", &[("n", "90")]), "⚠ ");
        assert_eq!(ev("@ok ? 'sim'", &[("ok", "")]), "");
        assert_eq!(ev("largura|fill", &[]), "fill");
        assert_eq!(ev("largura|fill", &[("largura", "200")]), "200");
        assert_eq!(ev("@a ? @b ? 1 : 2 : 3", &[("a", "true"), ("b", "")]), "2");
    }

    #[test]
    fn nome_nu_e_arroba_sao_a_mesma_leitura() {
        assert_eq!(ev("projeto", &[("projeto", "rp")]), "rp");
        assert_eq!(ev("@item.nome", &[("item.nome", "x")]), "x");
        assert_eq!(ev("__dialog.message", &[("__dialog.message", "m")]), "m");
    }

    #[test]
    fn funcoes() {
        assert_eq!(ev("len(@l)", &[("l", "[1,2,3]")]), "3");
        assert_eq!(ev("len(@s) > 2", &[("s", "abc")]), "true");
        assert_eq!(ev("upper(@s)", &[("s", "abc")]), "ABC");
        for (s, texto) in [
            ("0", "0:00"),
            ("9.9", "0:09"),
            ("123", "2:03"),
            ("3723.4", "1:02:03"),
            ("-65", "-1:05"),
            ("", ""),
        ] {
            assert_eq!(ev("duration(@s)", &[("s", s)]), texto);
        }
        assert_eq!(ev("percent(@v)", &[("v", "0.8")]), "80%");
        assert_eq!(ev("percent(@v)", &[]), "");
    }

    #[test]
    fn json_guarda_o_tipo_dos_literais() {
        assert_eq!(
            ev("json(@k, true, 3, 'x')", &[("k", "abc")]),
            r#"["abc",true,3,"x"]"#
        );
        assert_eq!(ev("json()", &[]), "[]");
    }

    #[test]
    fn curto_circuito_nao_le_o_outro_lado() {
        let e = parse("@a && @b").unwrap();
        let mut lidas = Vec::new();
        let mut ler = |k: &str| {
            lidas.push(k.to_string());
            if k == "a" {
                Some(String::new())
            } else {
                Some("true".to_string())
            }
        };
        assert!(!avalia(&e, &mut ler).verdadeiro());
        assert_eq!(lidas, vec!["a"]);
    }

    #[test]
    fn erros_com_posicao() {
        let e = parse("@a && ").unwrap_err();
        assert!(e.msg.contains("acabou"), "{e}");
        let e = parse("@a ==").unwrap_err();
        assert!(e.msg.contains("acabou"), "{e}");
        let e = parse("@a is cheio").unwrap_err();
        assert!(e.msg.contains("empty"), "{e}");
        let e = parse("foo(@a)").unwrap_err();
        assert!(e.msg.contains("função desconhecida"), "{e}");
        let e = parse("@a @b").unwrap_err();
        assert_eq!(e.pos, 3);
    }

    #[test]
    fn fim_do_atributo_respeita_aspas_e_parenteses() {
        let cs: Vec<char> = "@a ? \"x, y\" : t('k', n = @b), outro = 1"
            .chars()
            .collect();
        let fim = fim_no_atributo(&cs, 0);
        assert_eq!(
            cs[..fim].iter().collect::<String>(),
            "@a ? \"x, y\" : t('k', n = @b)"
        );
    }

    #[test]
    fn eh_caminho_reconhece_so_nomes() {
        assert!(eh_caminho("projeto"));
        assert!(eh_caminho("item.nome"));
        assert!(eh_caminho("@x"));
        assert!(!eh_caminho("a && b"));
        assert!(!eh_caminho("true"));
        assert!(!eh_caminho("t('x')"));
    }

    // ── Frente 1 (TODO.md): valor com tipo, não com texto ──────────────────

    /// O contexto com tags: cada par `(chave, Valor)` existe de verdade.
    fn ctx_tipado(pares: &[(&str, Valor)]) -> impl FnMut(&str) -> Option<Valor> {
        let m: HashMap<String, Valor> = pares
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect();
        move |k| m.get(k).cloned()
    }

    fn evt(src: &str, pares: &[(&str, Valor)]) -> Valor {
        let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let mut l = ctx_tipado(pares);
        avalia_tipado(&e, &mut l)
    }

    #[test]
    fn chave_tipada_chega_com_o_tipo() {
        // O `@x == "true"` do rustploy: com o tipo à mão, o teste é direto.
        assert_eq!(
            evt("@ativo", &[("ativo", Valor::Bool(true))]),
            Valor::Bool(true)
        );
        assert!(!evt("@ativo", &[("ativo", Valor::Bool(false))]).verdadeiro());
        // O texto "false" não é o bool `false`: é texto, e texto é verdadeiro.
        assert!(evt("@t", &[("t", Valor::Texto("false".into()))]).verdadeiro());
        assert_eq!(evt("@n > 3", &[("n", Valor::Num(4.0))]), Valor::Bool(true));
        assert_eq!(evt("@n > 3", &[("n", Valor::Num(3.0))]), Valor::Bool(false));
    }

    #[test]
    fn lista_nao_precisa_de_json_encode() {
        let l = Valor::Lista(vec![Valor::Num(1.0), Valor::Num(2.0)]);
        assert_eq!(
            evt("@itens is not empty", &[("itens", l.clone())]),
            Valor::Bool(true)
        );
        assert_eq!(
            evt(
                "@k in @itens",
                &[("k", Valor::Num(2.0)), ("itens", l.clone())]
            ),
            Valor::Bool(true)
        );
        // `json(@itens)` leva a lista como lista, não como texto.
        assert_eq!(evt("json(@itens)", &[("itens", l)]).texto(), "[[1,2]]");
    }

    #[test]
    fn coalescencia_le_so_o_ausente() {
        assert_eq!(
            evt("@a ?? \"padrão\"", &[("a", Valor::Texto("x".into()))]).texto(),
            "x"
        );
        assert_eq!(evt("@a ?? \"padrão\"", &[]).texto(), "padrão");
        // Diferente do `|` antigo por texto: um valor existente vazioso é do app.
        assert_eq!(
            evt("@a ?? \"padrão\"", &[("a", Valor::Texto(String::new()))]).texto(),
            ""
        );
        assert_eq!(
            evt("@a ?? @b ?? \"fim\"", &[("b", Valor::Num(2.0))]).texto(),
            "2"
        );
    }

    #[test]
    fn a_verdade_vem_do_tipo() {
        let falsos = [
            Valor::Nulo,
            Valor::Bool(false),
            Valor::Num(0.0),
            Valor::Lista(vec![]),
            Valor::Objeto("{}".into()),
            Valor::Texto(String::new()),
        ];
        for v in &falsos {
            assert!(!v.verdadeiro(), "{v:?}");
        }
        let verdadeiros = [
            Valor::Bool(true),
            Valor::Num(-1.0),
            Valor::Lista(vec![Valor::Nulo]),
            Valor::Objeto(r#"{"a":1}"#.into()),
        ];
        for v in &verdadeiros {
            assert!(v.verdadeiro(), "{v:?}");
        }
        for t in [
            "0", "0.0", "false", "null", "[]", "{}", "não", "no", "off", " ",
        ] {
            assert!(texto_verdadeiro(t), "{t:?}");
            assert!(!Valor::Texto(t.into()).vazio(), "{t:?}");
        }
    }

    #[test]
    fn is_empty_segue_a_mesma_regra() {
        assert!(Valor::Nulo.vazio());
        assert!(Valor::Texto(String::new()).vazio());
        assert!(Valor::Lista(vec![]).vazio());
        assert!(Valor::Objeto("{}".into()).vazio());
        assert!(!Valor::Bool(false).vazio());
        assert!(!Valor::Num(0.0).vazio());
    }
}
