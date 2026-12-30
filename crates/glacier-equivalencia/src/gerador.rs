//! Expressões ao acaso, as mesmas no `build.rs` (que as compila) e no teste.

/// Um gerador congruente: a mesma sequência em toda máquina.
pub struct Acaso(pub u64);

impl Acaso {
    pub fn ate(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }

    pub fn um<'a, T: ?Sized>(&mut self, xs: &[&'a T]) -> &'a T {
        xs[self.ate(xs.len())]
    }
}

/// As chaves que as expressões leem. `nada` nunca existe.
pub const CHAVES: &[&str] = &[
    "a", "b", "n", "s", "lista", "obj", "obj.x", "obj.f.y", "lista.0", "nada", "app.a",
];

const LITERAIS: &[&str] = &[
    "true",
    "false",
    "null",
    "0",
    "1",
    "3",
    "-2.5",
    "''",
    "'x'",
    "'true'",
    "'1'",
    "'0'",
    "'}'",
    "'a@s-@n'",
    "'@@x'",
    "[]",
    "['x', 'y', 1]",
    "'á \"b\"'",
];

fn expr(r: &mut Acaso, prof: usize) -> String {
    if prof == 0 || r.ate(5) == 0 {
        return if r.ate(3) == 0 {
            r.um(LITERAIS).to_string()
        } else {
            format!("@{}", r.um(CHAVES))
        };
    }
    let e = |r: &mut Acaso| format!("({})", expr(r, prof - 1));
    match r.ate(13) {
        0 => format!("!{}", e(r)),
        1 => format!("{} && {}", e(r), e(r)),
        2 => format!("{} || {}", e(r), e(r)),
        3 | 4 => {
            let op = r.um(&["==", "!=", "<", "<=", ">", ">="]);
            format!("{} {op} {}", e(r), e(r))
        }
        5 => format!("{} in {}", e(r), e(r)),
        6 => format!("{} is {}empty", e(r), r.um(&["", "not "])),
        7 => format!("{} ? {} : {}", e(r), e(r), e(r)),
        8 => format!("{} ? {}", e(r), e(r)),
        9 => format!("{} ?? {}", e(r), e(r)),
        10 => format!(
            "{}({})",
            r.um(&["len", "lower", "upper", "trim", "duration", "percent"]),
            e(r)
        ),
        11 => format!("json({}, {})", e(r), e(r)),
        _ => match r.ate(6) {
            0 => format!("num({}, 2)", e(r)),
            1 => format!("t('chave', n = {})", e(r)),
            2 => "media.between(400, 900)".to_string(),
            3 => "container.between(400, 900)".to_string(),
            4 => r
                .um(&["value_of('a')", "value_of(@s)", "value_of('obj', 'x')"])
                .into(),
            _ => format!("[{}, {}]", e(r), e(r)),
        },
    }
}

/// Os textos: um buraco só, e misturados com texto.
pub fn textos() -> Vec<String> {
    let mut r = Acaso(20261223);
    let mut out: Vec<String> = Vec::new();
    for i in 0..900 {
        let e = expr(&mut r, 1 + i % 3);
        out.push(match r.ate(6) {
            0 => format!("antes {{{e}}} depois {{@{}}}", r.um(CHAVES)),
            1 => format!("{{ {e} }}"),
            _ => format!("{{{e}}}"),
        });
    }
    for k in CHAVES {
        for f in [
            "{K}",
            "{@K}",
            "{ K }",
            "{K|padrão}",
            "{K|0}",
            "{K|false}",
            "x{K|}y",
            "{K}{K}",
            "{K} {",
        ] {
            out.push(f.replace('K', k));
        }
    }
    out.extend(["{}", " {} ", "a {} b"].map(String::from));
    out.sort();
    out.dedup();
    out
}

/// Os marcadores dos presets (`{{titulo}}`), que o `glacier new` substitui.
pub fn sem_marcadores(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut resto = src;
    while let Some(i) = resto.find("{{") {
        let nome = &resto[i + 2..];
        let fim = nome
            .find(|c: char| !(c.is_ascii_lowercase() || c == '_'))
            .unwrap_or(nome.len());
        out.push_str(&resto[..i]);
        if fim > 0 && nome[fim..].starts_with("}}") {
            out.push_str("app");
            resto = &nome[fim + 2..];
        } else {
            out.push_str("{{");
            resto = nome;
        }
    }
    out.push_str(resto);
    out
}
