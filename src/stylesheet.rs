//! Glacier Stylesheet (`.gss`): a small, CSS-like format that lifts repeated
//! style attributes out of the XML markup and into reusable classes.
//!
//! ```gss
//! // styles/app.gss
//! /* Comentários de bloco também são suportados,
//!    inclusive em várias linhas. */
//! .card {
//!     background: #2E3440;
//!     border_radius: 12;
//!     padding: 16;
//! }
//! ```
//!
//! Used from the XML via `class="card centered"`. Class fields are applied
//! left-to-right; inline attributes on the node always win (same precedence
//! as CSS). See [`StyleSheet`] and [`resolve_classes`].

use std::collections::HashMap;

use crate::error::{Diagnostic, GlacierError, Result};

/// `direction: row|column` em um `row`/`column` (ver o plano responsivo).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Row,
    Column,
}

impl Direction {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "row" | "linha" => Some(Self::Row),
            "column" | "coluna" => Some(Self::Column),
            _ => None,
        }
    }

    /// O eixo oposto, que é a semântica de trocar um `row` por `column`.
    pub fn flip(self) -> Self {
        match self {
            Self::Row => Self::Column,
            Self::Column => Self::Row,
        }
    }
}

/// Uma faixa nomeada declarada em `@breakpoints { mobile: 0 600; }`.
/// As pontas são `[min, max)`: o primeiro breakpoint começa em 0 e encosta no
/// seguinte sem que os dois casem na fronteira.
#[derive(Debug, Clone, PartialEq)]
pub struct Breakpoint {
    pub name: String,
    pub min: f32,
    pub max: Option<f32>,
}

impl Breakpoint {
    pub fn matches(&self, width: f32) -> bool {
        width >= self.min && self.max.is_none_or(|max| width < max)
    }
}

/// Os breakpoints padrão quando o app não declara `@breakpoints`.
pub fn breakpoints_padrao() -> Vec<Breakpoint> {
    vec![
        Breakpoint {
            name: "mobile".into(),
            min: 0.0,
            max: Some(600.0),
        },
        Breakpoint {
            name: "tablet".into(),
            min: 600.0,
            max: Some(1024.0),
        },
        Breakpoint {
            name: "desktop".into(),
            min: 1024.0,
            max: None,
        },
    ]
}

/// Procura `name` em uma lista de breakpoints; nome desconhecido é falso.
pub fn breakpoint_casa(breakpoints: &[Breakpoint], name: &str, width: f32) -> bool {
    breakpoints
        .iter()
        .any(|b| b.name == name && b.matches(width))
}

/// The set of style fields a single `.class { ... }` rule may carry.
///
/// Mirrors the style-bearing fields of [`crate::parser::UiNode`] (plus the
/// `color`/`size`/`bold` of `Text`/`Button`). Every field is optional: a rule
/// only sets the properties it actually declares, leaving the rest to be filled
/// by other classes or by inline attributes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleRule {
    pub width: Option<String>,
    pub height: Option<String>,
    pub padding: Option<String>,
    pub spacing: Option<f32>,
    pub align_x: Option<String>,
    pub align_y: Option<String>,
    pub background: Option<String>,
    pub border_radius: Option<f32>,
    /// `border_radius: 0 6 6 0` — um raio por canto, na ordem do CSS
    /// (superior-esquerdo, superior-direito, inferior-direito,
    /// inferior-esquerdo); dois valores são `a b a b`. Quando existe, o
    /// [`Self::border_radius`] guarda o primeiro, para quem só sabe de um raio.
    /// Ver [`parse_raio_cantos`].
    pub border_radius_corners: Option<[f32; 4]>,
    pub border_width: Option<f32>,
    pub border_color: Option<String>,
    pub color: Option<String>,
    pub size: Option<f32>,
    pub bold: Option<bool>,
    pub font: Option<String>,
    pub gradient: Option<String>,
    pub text_align: Option<String>,
    pub cursor: Option<String>,
    /// Cor do rótulo de um `Button` (o `color` do botão pinta o *fundo*).
    pub text_color: Option<String>,
    /// Teto de largura/altura — o elemento é envolto num `container` que limita
    /// (Row/Column do iced não capam o próprio tamanho).
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
    /// `hidden: true` (ou `display: none`) — remove o elemento do layout, como
    /// `display:none` do CSS: não ocupa espaço nem gera `spacing` entre irmãos.
    /// Pensado sobretudo para `@media` esconder cromo de baixa prioridade
    /// (busca, status, cards) em janelas estreitas, evitando que Rows estourem
    /// e sobreponham botões/textos (o motor não reflui Row↔Column).
    pub hidden: Option<bool>,
    /// `visibility: hidden`: o nó guarda o lugar e o estado (a rolagem, o texto de um campo),
    /// sem ser pintado nem receber eventos. `visible` o traz de volta como estava.
    pub visibility_hidden: Option<bool>,
    /// `opacity: 0.5` (ou `50%`): multiplica o alfa das cores do **próprio** nó —
    /// fundo, borda e texto. Não afeta os filhos (o `iced` não compõe grupo com
    /// opacidade), e é por isso que num `button`, `text` ou `container` com
    /// fundo ela se comporta como se espera, e num contêiner sem cor própria não
    /// faz nada visível.
    pub opacity: Option<f32>,
    /// `transition: background 150ms` — ver [`crate::transition`]. Texto cru: quem
    /// o lê é o botão, na hora de montar o estilo.
    pub transition: Option<String>,
    /// `font_weight: 600` (100…900, `normal` = 400, `bold` = 700): o peso na
    /// família da regra. Vence o `bold` quando os dois aparecem.
    pub font_weight: Option<u16>,
    /// `font_style: italic` (ou `normal`).
    pub font_style: Option<String>,
    /// `line_height: 1.4` (múltiplo do tamanho) ou `line_height: 20px` (px).
    pub line_height: Option<String>,
    /// `box_shadow: 0 2 8 #00000066` — deslocamento x, y, desfoque e cor.
    pub box_shadow: Option<String>,
    /// `direction: row|column` — rearranjo do mesmo nó por viewport. Vale em
    /// `row`/`column` e é ignorado nos outros nós.
    pub direction: Option<Direction>,
    /// `columns: 3` de um `grid` — o markup vence quando declara a prop.
    pub columns: Option<f32>,
    /// `container: true` — o nó vira um **container**: as regras `@container` e o
    /// `@container.*` dos descendentes respondem ao tamanho dele, e não ao da janela.
    /// Ver [`crate::container`].
    pub container: Option<bool>,
    /// Valores numéricos que citam `var()` (`spacing: var(--gap)`), guardados como
    /// `(propriedade, valor)` até as variáveis existirem — ver
    /// [`StyleRule::resolve_var_refs`]. Os campos numéricos correspondentes ficam
    /// `None` enquanto isso.
    pub pendentes: Vec<(&'static str, String)>,
}

impl StyleRule {
    /// Overlays every `Some` field of `other` onto `self`, leaving `self`'s
    /// fields untouched where `other` is `None`. Used to merge classes in order.
    pub fn merge_from(&mut self, other: &StyleRule) {
        if other.width.is_some() {
            self.width = other.width.clone();
        }
        if other.height.is_some() {
            self.height = other.height.clone();
        }
        if other.padding.is_some() {
            self.padding = other.padding.clone();
        }
        if other.spacing.is_some() {
            self.spacing = other.spacing;
        }
        if other.align_x.is_some() {
            self.align_x = other.align_x.clone();
        }
        if other.align_y.is_some() {
            self.align_y = other.align_y.clone();
        }
        if other.background.is_some() {
            self.background = other.background.clone();
        }
        if other.border_radius.is_some() {
            self.border_radius = other.border_radius;
            // Um raio único depois de um por canto vence o por canto (e
            // vice-versa): os dois andam juntos.
            self.border_radius_corners = other.border_radius_corners;
        }
        if other.border_width.is_some() {
            self.border_width = other.border_width;
        }
        if other.border_color.is_some() {
            self.border_color = other.border_color.clone();
        }
        if other.color.is_some() {
            self.color = other.color.clone();
        }
        if other.size.is_some() {
            self.size = other.size;
        }
        if other.bold.is_some() {
            self.bold = other.bold;
        }
        if other.font.is_some() {
            self.font = other.font.clone();
        }
        if other.gradient.is_some() {
            self.gradient = other.gradient.clone();
        }
        if other.text_align.is_some() {
            self.text_align = other.text_align.clone();
        }
        if other.cursor.is_some() {
            self.cursor = other.cursor.clone();
        }
        if other.text_color.is_some() {
            self.text_color = other.text_color.clone();
        }
        if other.max_width.is_some() {
            self.max_width = other.max_width;
        }
        if other.max_height.is_some() {
            self.max_height = other.max_height;
        }
        if other.hidden.is_some() {
            self.hidden = other.hidden;
        }
        if other.visibility_hidden.is_some() {
            self.visibility_hidden = other.visibility_hidden;
        }
        if other.opacity.is_some() {
            self.opacity = other.opacity;
        }
        if other.transition.is_some() {
            self.transition = other.transition.clone();
        }
        if other.font_weight.is_some() {
            self.font_weight = other.font_weight;
        }
        if other.font_style.is_some() {
            self.font_style = other.font_style.clone();
        }
        if other.line_height.is_some() {
            self.line_height = other.line_height.clone();
        }
        if other.box_shadow.is_some() {
            self.box_shadow = other.box_shadow.clone();
        }
        if other.direction.is_some() {
            self.direction = other.direction;
        }
        if other.columns.is_some() {
            self.columns = other.columns;
        }
        if other.container.is_some() {
            self.container = other.container;
        }
        // Um valor numérico concreto de `other` apaga o `var()` pendente de `self`
        // para a mesma propriedade, e um pendente de `other` apaga o concreto: vale
        // sempre o mais recente, como nos demais campos.
        for (chave, _) in other.numericos_concretos() {
            self.pendentes.retain(|(k, _)| *k != chave);
        }
        for (chave, valor) in &other.pendentes {
            self.pendentes.retain(|(k, _)| k != chave);
            self.limpa_numerico(chave);
            self.pendentes.push((chave, valor.clone()));
        }
    }

    /// As propriedades numéricas que esta regra define de fato.
    fn numericos_concretos(&self) -> Vec<(&'static str, f32)> {
        let mut v = Vec::new();
        for (k, o) in [
            ("spacing", self.spacing),
            ("border-radius", self.border_radius),
            ("border-width", self.border_width),
            ("size", self.size),
            ("max-width", self.max_width),
            ("max-height", self.max_height),
            ("opacity", self.opacity),
            ("columns", self.columns),
        ] {
            if let Some(n) = o {
                v.push((k, n));
            }
        }
        v
    }

    fn limpa_numerico(&mut self, chave: &str) {
        match chave {
            "spacing" => self.spacing = None,
            "border-radius" => self.border_radius = None,
            "border-width" => self.border_width = None,
            "size" => self.size = None,
            "max-width" => self.max_width = None,
            "max-height" => self.max_height = None,
            "opacity" => self.opacity = None,
            "columns" => self.columns = None,
            _ => {}
        }
    }

    fn define_numerico(&mut self, chave: &str, n: f32) {
        match chave {
            "spacing" => self.spacing = Some(n),
            "border-radius" => self.border_radius = Some(n),
            "border-width" => self.border_width = Some(n),
            "size" => self.size = Some(n),
            "max-width" => self.max_width = Some(n),
            "max-height" => self.max_height = Some(n),
            "opacity" => self.opacity = Some(n.clamp(0.0, 1.0)),
            "columns" => self.columns = Some(n.max(1.0)),
            _ => {}
        }
    }

    /// Resolve `var(--x)` em todos os campos da regra contra `vars` — os de texto e,
    /// via [`StyleRule::pendentes`], os numéricos —, e então calcula os `calc()` que
    /// sobraram (`calc(var(--gap) * 2)`).
    fn resolve_var_refs(&mut self, vars: &HashMap<String, String>) {
        for (chave, valor) in std::mem::take(&mut self.pendentes) {
            let v = substitute_vars(&valor, vars);
            let v = if v.contains("calc(") {
                eval_calc_in(&v).unwrap_or(v)
            } else {
                v
            };
            let n = if let Some(p) = v.trim().strip_suffix('%') {
                p.trim().parse::<f32>().ok().map(|x| x / 100.0)
            } else {
                v.trim().parse::<f32>().ok()
            };
            match n {
                Some(n) => self.define_numerico(chave, n),
                None => eprintln!(
                    "[glacier] aviso: '{chave}: {valor}' não virou um número (resultado: '{}') — ignorado",
                    v.trim()
                ),
            }
        }
        let sub = |o: &mut Option<String>| {
            if let Some(v) = o {
                if v.contains("var(") {
                    *v = substitute_vars(v, vars);
                }
                if v.contains("calc(")
                    && let Some(c) = eval_calc_in(v)
                {
                    *v = c;
                }
            }
        };
        sub(&mut self.width);
        sub(&mut self.height);
        sub(&mut self.padding);
        sub(&mut self.align_x);
        sub(&mut self.align_y);
        sub(&mut self.background);
        sub(&mut self.border_color);
        sub(&mut self.color);
        sub(&mut self.font);
        sub(&mut self.gradient);
        sub(&mut self.text_align);
        sub(&mut self.cursor);
        sub(&mut self.text_color);
        sub(&mut self.line_height);
        sub(&mut self.box_shadow);
    }
}

/// Calcula cada `calc( … )` de um valor — `calc(100 - 2 * 8)` vira `84` — e devolve o
/// valor com os resultados no lugar. `None` se algum não for calculável (uma unidade
/// que não seja `px`, divisão por zero, parênteses desbalanceados): quem chama deixa o
/// valor como está, e o erro do número aparece no lugar certo.
///
/// Só aritmética de **números**: `+ - * /`, parênteses, `calc()` aninhado e o sufixo
/// `px`. Porcentagem de uma dimensão do pai e `em` não têm o que medir aqui — o motor
/// não mede o pai no `.gss` —, então ficam de fora.
fn eval_calc_in(value: &str) -> Option<String> {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(i) = rest.find("calc(") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 5..];
        let mut fundo = 1usize;
        let mut fim = None;
        for (j, c) in after.char_indices() {
            match c {
                '(' => fundo += 1,
                ')' => {
                    fundo -= 1;
                    if fundo == 0 {
                        fim = Some(j);
                        break;
                    }
                }
                _ => {}
            }
        }
        let fim = fim?;
        let n = calc_expr(&after[..fim])?;
        out.push_str(&formata_numero(n));
        rest = &after[fim + 1..];
    }
    out.push_str(rest);
    Some(out)
}

fn formata_numero(n: f64) -> String {
    if (n - n.round()).abs() < 1e-9 {
        format!("{}", n.round() as i64)
    } else {
        let s = format!("{n:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// `expr := termo (('+'|'-') termo)*`, `termo := fator (('*'|'/') fator)*`.
fn calc_expr(s: &str) -> Option<f64> {
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    let v = calc_soma(&cs, &mut i)?;
    skip_ws(&cs, &mut i);
    (i == cs.len()).then_some(v)
}

fn skip_ws(cs: &[char], i: &mut usize) {
    while *i < cs.len() && cs[*i].is_whitespace() {
        *i += 1;
    }
}

fn calc_soma(cs: &[char], i: &mut usize) -> Option<f64> {
    let mut v = calc_produto(cs, i)?;
    loop {
        skip_ws(cs, i);
        match cs.get(*i) {
            Some('+') => {
                *i += 1;
                v += calc_produto(cs, i)?;
            }
            Some('-') => {
                *i += 1;
                v -= calc_produto(cs, i)?;
            }
            _ => return Some(v),
        }
    }
}

fn calc_produto(cs: &[char], i: &mut usize) -> Option<f64> {
    let mut v = calc_fator(cs, i)?;
    loop {
        skip_ws(cs, i);
        match cs.get(*i) {
            Some('*') => {
                *i += 1;
                v *= calc_fator(cs, i)?;
            }
            Some('/') => {
                *i += 1;
                let d = calc_fator(cs, i)?;
                if d == 0.0 {
                    return None;
                }
                v /= d;
            }
            _ => return Some(v),
        }
    }
}

fn calc_fator(cs: &[char], i: &mut usize) -> Option<f64> {
    skip_ws(cs, i);
    match cs.get(*i)? {
        '-' => {
            *i += 1;
            Some(-calc_fator(cs, i)?)
        }
        '+' => {
            *i += 1;
            calc_fator(cs, i)
        }
        '(' => {
            *i += 1;
            let v = calc_soma(cs, i)?;
            skip_ws(cs, i);
            (cs.get(*i) == Some(&')')).then(|| {
                *i += 1;
                v
            })
        }
        'c' if cs[*i..].starts_with(&['c', 'a', 'l', 'c', '(']) => {
            *i += 4; // o `calc`; o `(` entra como parêntese comum
            calc_fator(cs, i)
        }
        c if c.is_ascii_digit() || *c == '.' => {
            let ini = *i;
            while *i < cs.len() && (cs[*i].is_ascii_digit() || cs[*i] == '.') {
                *i += 1;
            }
            let n: f64 = cs[ini..*i].iter().collect::<String>().parse().ok()?;
            // `px` é a única unidade; qualquer outra (`%`, `em`) não é calculável.
            if cs[*i..].starts_with(&['p', 'x']) {
                *i += 2;
            } else if cs.get(*i).is_some_and(|c| c.is_alphabetic() || *c == '%') {
                return None;
            }
            Some(n)
        }
        _ => None,
    }
}

/// Substitui `var(--nome)` / `var(--nome, fallback)` num valor pelo valor da
/// variável (ou pelo fallback, ou string vazia se nenhum existir). O valor de uma
/// variável não é relido; o fallback é, como no CSS: `var(--a, var(--b, #fff))`.
/// `var(` sem `)` é deixado como está.
pub(crate) fn substitute_vars(value: &str, vars: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find("var(") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        let mut abertos = 0;
        let fim = after.char_indices().find(|(_, c)| match c {
            '(' => {
                abertos += 1;
                false
            }
            ')' if abertos > 0 => {
                abertos -= 1;
                false
            }
            c => *c == ')',
        });
        let Some((end, _)) = fim else {
            out.push_str(&rest[start..]);
            return out;
        };
        let inner = after[..end].trim();
        let (name, fallback) = match inner.split_once(',') {
            Some((n, f)) => (n.trim(), Some(f.trim())),
            None => (inner, None),
        };
        match (vars.get(name), fallback) {
            (Some(v), _) => out.push_str(v),
            (None, Some(f)) => out.push_str(&substitute_vars(f, vars)),
            (None, None) => {}
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

/// Um pseudo-estado suportado em seletores `.classe:estado { }` — a única
/// outra quebra (com `:root`) da regra "seletor = classe". Mapeado, na camada
/// `widget.rs`, para o `Status` nativo de cada widget do iced (ex.:
/// `button::Status::Hovered`), então o motor não precisa rastrear hover/foco
/// manualmente — reaproveita a máquina de estado que o iced já tem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PseudoState {
    Hover,
    Focus,
    Active,
    Disabled,
    /// `.classe:invalid { }` — NOT an iced `Status`. The engine tracks it: a
    /// `form_control` inside a `Form` is invalid while its
    /// `{error_prefix}{name}` context key is non-empty (see
    /// `eval.rs`'s form post-pass and `UiNode::form_invalid`).
    Invalid,
}

impl PseudoState {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "hover" => Some(Self::Hover),
            "focus" => Some(Self::Focus),
            // `pressed` aceito como alias de `active` (nome que o iced usa
            // para o mesmo conceito em `button::Status::Pressed`).
            "active" | "pressed" => Some(Self::Active),
            "disabled" => Some(Self::Disabled),
            "invalid" => Some(Self::Invalid),
            _ => None,
        }
    }
}

/// Overlays de estilo por pseudo-estado para uma lista de classes, já
/// mesclados através de classes/sheets/`@media`/`var()` (mesma lógica de
/// [`resolve_classes`]) — mas sem interpolação de contexto (feita depois, no
/// `eval.rs`, como o resto dos campos). Cada campo fica em seu default
/// (`StyleRule::default()`, isto é "nada declarado") quando o `.gss` não tem
/// um bloco `:estado` para nenhuma das classes. Aplicado por `widget.rs`
/// dentro da closure de `Status` do widget correspondente.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateStyles {
    pub hover: StyleRule,
    pub focus: StyleRule,
    pub active: StyleRule,
    pub disabled: StyleRule,
    /// `:invalid` — engine-tracked, not an iced `Status`. Merged over the base
    /// style by `widget.rs` while `UiNode::form_invalid` is set.
    pub invalid: StyleRule,
}

impl StateStyles {
    /// Sobrepõe cada estado de `other` sobre o de `self` (campo a campo, via
    /// [`StyleRule::merge_from`]). Usado para dobrar o overlay de tag/underlay
    /// sob os de classe/id.
    pub fn merge_from(&mut self, other: &StateStyles) {
        self.hover.merge_from(&other.hover);
        self.focus.merge_from(&other.focus);
        self.active.merge_from(&other.active);
        self.disabled.merge_from(&other.disabled);
        self.invalid.merge_from(&other.invalid);
    }

    fn get_mut(&mut self, state: PseudoState) -> &mut StyleRule {
        match state {
            PseudoState::Hover => &mut self.hover,
            PseudoState::Focus => &mut self.focus,
            PseudoState::Active => &mut self.active,
            PseudoState::Disabled => &mut self.disabled,
            PseudoState::Invalid => &mut self.invalid,
        }
    }
}

/// Condição de um bloco `@media` — features `min/max-width` e `min/max-height`
/// (em px lógicos), combinadas por AND (como no CSS). `None` = sem restrição.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MediaCondition {
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_height: Option<f32>,
    /// `breakpoint: mobile` ou sintética de `@media.is("mobile")`.
    pub breakpoint: Option<String>,
    /// `portrait` — `altura > largura`.
    pub portrait: bool,
    /// `between(a, b)` usa ponta superior exclusiva; o CSS `max-width` não.
    pub max_exclusive: bool,
}

impl MediaCondition {
    /// `true` se o viewport `(w, h)` satisfaz todas as features declaradas.
    pub fn matches(&self, w: f32, h: f32) -> bool {
        self.min_width.is_none_or(|v| w >= v)
            && self
                .max_width
                .is_none_or(|v| if self.max_exclusive { w < v } else { w <= v })
            && self.min_height.is_none_or(|v| h >= v)
            && self.max_height.is_none_or(|v| h <= v)
            && (!self.portrait || h > w)
    }

    /// Igual a [`Self::matches`], mas uma faixa nomeada só casa se existir e
    /// o `breakpoint` dela casar. O default é falso (não a faixa inteira).
    pub fn matches_com_breakpoints(&self, w: f32, h: f32, breakpoints: &[Breakpoint]) -> bool {
        self.breakpoint.as_deref().is_none_or(|name| {
            if let Some(platform) = name.strip_prefix("__platform:") {
                return platform == crate::eval::current_platform();
            }
            breakpoint_casa(breakpoints, name, w)
        }) && self.matches(w, h)
    }
}

/// Um bloco `@media (cond) { .a {…} .b {…} }`: as regras valem só quando a
/// condição casa com o viewport atual, aplicadas POR CIMA das regras base.
#[derive(Debug, Clone)]
pub struct MediaQuery {
    pub condition: MediaCondition,
    /// `@container (…)`: a condição é medida no container mais próximo acima do nó, e
    /// não na janela.
    pub container: bool,
    pub rules: HashMap<String, StyleRule>,
    /// `.classe:estado { }` declarados dentro deste bloco `@media` (ver
    /// [`StyleSheet::states`] — mesma forma, com escopo de viewport).
    pub states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// `#id { }` declarados dentro deste `@media` (ver [`StyleSheet::ids`]).
    pub ids: HashMap<String, StyleRule>,
    /// `#id:estado { }` declarados dentro deste `@media` (ver
    /// [`StyleSheet::id_states`]).
    pub id_states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// `Tag { }` declarados dentro deste `@media` (ver [`StyleSheet::tags`]).
    pub tags: HashMap<String, StyleRule>,
    /// `Tag:estado { }` declarados dentro deste `@media` (ver
    /// [`StyleSheet::tag_states`]).
    pub tag_states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// Seletores compostos/combinados declarados dentro deste `@media` (ver
    /// [`StyleSheet::complex`]).
    pub complex: Vec<ComplexRule>,
}

/// O que decide se um bloco condicional vale para um nó: o tamanho da janela e o do
/// container mais próximo acima dele. Sem container, a janela faz as vezes de um.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Medidas {
    pub janela: Option<(f32, f32)>,
    pub container: Option<(f32, f32)>,
}

impl From<Option<(f32, f32)>> for Medidas {
    fn from(janela: Option<(f32, f32)>) -> Self {
        Self {
            janela,
            container: janela,
        }
    }
}

impl MediaQuery {
    /// Este bloco vale com estas medidas?
    fn vale(&self, medidas: Medidas, sheets: &[&StyleSheet]) -> bool {
        let lado = if self.container {
            medidas.container
        } else {
            medidas.janela
        };
        lado.is_some_and(|(w, h)| self.matches(w, h, &breakpoints_ativas(sheets)))
    }

    /// O `.gss` aceita tanto a sintaxe CSS inclusiva quanto breakpoints com
    /// nome, e a lista com nome vem do sheet onde o bloco vive.
    pub fn matches(&self, w: f32, h: f32, breakpoints: &[Breakpoint]) -> bool {
        self.condition.matches_com_breakpoints(w, h, breakpoints)
    }
}

/// O conjunto de breakpoints em vigor: a última folha que declarou o bloco
/// `@breakpoints` substitui o conjunto inteiro; sem declaração, os três padrões.
pub fn breakpoints_ativas(sheets: &[&StyleSheet]) -> Vec<Breakpoint> {
    sheets
        .iter()
        .rev()
        .find(|s| !s.breakpoints.is_empty())
        .map(|s| s.breakpoints.clone())
        .unwrap_or_else(breakpoints_padrao)
}

/// Um elemento da árvore avaliada, visto por um seletor: as tags que ele
/// responde, suas classes e seus ids.
///
/// São **listas** porque a raiz avaliada de um componente é dois elementos ao
/// mesmo tempo: o builtin do template (`column`) e o uso (`Card(class = x)`).
/// No markup são uma coisa só na tela, então um seletor tem de casar qualquer
/// um dos dois nomes — `Card > text` e `column > text` alcançam o mesmo filho.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    /// Em minúsculo, como os seletores de tag.
    pub tags: Vec<String>,
    pub classes: Vec<String>,
    pub ids: Vec<String>,
    /// `(posição de 1 a n, n)` entre os irmãos, para `:first-child`, `:last-child` e
    /// `:nth-child()`. `None` quando o nó não tem irmãos conhecidos (a raiz): nenhum
    /// seletor estrutural casa. Num `foreach`, é a posição do item **na lista**; fora
    /// dele, a do filho entre os escritos no markup do pai (um `foreach` conta um).
    pub posicao: Option<(usize, usize)>,
    /// O ponteiro está sobre este nó — só rastreado (e só verdadeiro) num nó que
    /// casa o composto de um `:hover` em ancestral (`.cartao:hover .titulo`).
    pub hover: bool,
    /// O botão do ponteiro está apertado sobre este nó — o par de [`Self::hover`]
    /// para `:active` em ancestral (`.cartao:active .titulo`).
    pub active: bool,
}

impl Element {
    pub fn com_posicao(mut self, p: Option<(usize, usize)>) -> Self {
        self.posicao = p;
        self
    }

    pub fn new(tag: Option<&str>, classes: &str, id: Option<&str>) -> Self {
        Element {
            tags: tag.map(|t| vec![t.to_lowercase()]).unwrap_or_default(),
            classes: classes.split_whitespace().map(str::to_string).collect(),
            ids: id
                .map(str::trim)
                .filter(|i| !i.is_empty())
                .map(|i| vec![i.to_string()])
                .unwrap_or_default(),
            posicao: None,
            hover: false,
            active: false,
        }
    }

    /// Junta a identidade de `other` a esta (raiz de componente + uso).
    pub fn absorb(&mut self, other: Element) {
        self.tags.extend(other.tags);
        self.classes.extend(other.classes);
        self.ids.extend(other.ids);
        if other.posicao.is_some() {
            self.posicao = other.posicao;
        }
        self.hover |= other.hover;
        self.active |= other.active;
    }
}

/// `:first-child`, `:last-child`, `:only-child` e `:nth-child(an+b)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estrutural {
    Primeiro,
    Ultimo,
    Unico,
    /// `an+b`: casa a posição `p` (de 1) se existe `n >= 0` com `a*n + b == p`.
    Nth {
        a: i32,
        b: i32,
    },
}

impl Estrutural {
    fn casa(self, (pos, total): (usize, usize)) -> bool {
        let p = pos as i32;
        match self {
            Self::Primeiro => pos == 1,
            Self::Ultimo => pos == total,
            Self::Unico => total == 1,
            Self::Nth { a, b } => {
                if a == 0 {
                    p == b
                } else {
                    let d = p - b;
                    d % a == 0 && d / a >= 0
                }
            }
        }
    }

    /// `odd`, `even`, `3`, `2n`, `2n+1`, `-n+3`, `n`.
    fn parse_nth(s: &str) -> Option<Self> {
        let t: String = s
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_lowercase();
        match t.as_str() {
            "odd" => return Some(Self::Nth { a: 2, b: 1 }),
            "even" => return Some(Self::Nth { a: 2, b: 0 }),
            _ => {}
        }
        if let Some(i) = t.find('n') {
            let a = match &t[..i] {
                "" | "+" => 1,
                "-" => -1,
                x => x.parse().ok()?,
            };
            let b = match &t[i + 1..] {
                "" => 0,
                x => x.parse().ok()?,
            };
            Some(Self::Nth { a, b })
        } else {
            Some(Self::Nth {
                a: 0,
                b: t.parse().ok()?,
            })
        }
    }
}

/// Um seletor composto — `row.p-2`, `button#ok`, `.a.b`, `*` —, sem
/// pseudo-estado (que só vale no sujeito, ver [`ComplexSelector::state`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compound {
    /// `None` = qualquer tag (`*` ou um composto que começa por `.`/`#`).
    pub tag: Option<String>,
    pub classes: Vec<String>,
    pub ids: Vec<String>,
    /// `:first-child` & cia. — pseudo-classes que olham a posição entre os irmãos.
    pub estrutural: Vec<Estrutural>,
    /// `:not(.a, .b)` — o nó NÃO pode casar nenhum destes compostos.
    pub nao: Vec<Compound>,
    /// `:hover` num composto que NÃO é o sujeito (`.cartao:hover .titulo`): o
    /// ancestral precisa estar sob o ponteiro. Frente 5 do `TODO.md`.
    pub hover: bool,
    /// `:active` num composto que NÃO é o sujeito (`.cartao:active .titulo`): o
    /// ancestral precisa estar com o botão apertado sobre ele.
    pub active: bool,
}

impl Compound {
    pub(crate) fn matches(&self, el: &Element) -> bool {
        (!self.hover || el.hover) && (!self.active || el.active) && self.casa_identidade(el)
    }

    /// [`Self::matches`] sem os estados de ancestral (`:hover`/`:active`): é a
    /// pergunta "este nó precisa ter o ponteiro rastreado?", feita antes de o
    /// estado existir.
    pub(crate) fn casa_identidade(&self, el: &Element) -> bool {
        self.tag.as_ref().is_none_or(|t| el.tags.contains(t))
            && self.classes.iter().all(|c| el.classes.contains(c))
            && self.ids.iter().all(|i| el.ids.contains(i))
            && self
                .estrutural
                .iter()
                .all(|e| el.posicao.is_some_and(|p| e.casa(p)))
            && !self.nao.iter().any(|n| n.matches(el))
    }
}

/// Divide uma lista de seletores pela vírgula de FORA dos parênteses — a de
/// `:is(:hover, :focus)` e `:not(.a, .b)` é do argumento, não da lista.
pub(crate) fn partes_do_seletor(sel: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut prof = 0i32;
    let mut atual = String::new();
    for c in sel.chars() {
        match c {
            '(' => prof += 1,
            ')' => prof -= 1,
            ',' if prof == 0 => {
                out.push(std::mem::take(&mut atual).trim().to_string());
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    out.push(atual.trim().to_string());
    out
}

/// `:is(a, b)` vira um seletor por argumento: `.btn:is(:hover, :focus)` →
/// `.btn:hover` e `.btn:focus`. Açúcar puro — cada variante segue pelo caminho
/// de sempre, então tudo o que o motor casa vale dentro do `:is`.
pub(crate) fn expandir_is(sel: &str) -> Vec<String> {
    let Some(ini) = sel.find(":is(") else {
        return vec![sel.to_string()];
    };
    let resto = &sel[ini + 4..];
    let mut prof = 1i32;
    let mut fim = None;
    for (i, c) in resto.char_indices() {
        match c {
            '(' => prof += 1,
            ')' => {
                prof -= 1;
                if prof == 0 {
                    fim = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(fim) = fim else {
        return vec![sel.to_string()];
    };
    let antes = &sel[..ini];
    let depois = &resto[fim + 1..];
    partes_do_seletor(&resto[..fim])
        .into_iter()
        .flat_map(|arg| expandir_is(&format!("{antes}{arg}{depois}")))
        .collect()
}

/// O que liga um composto ao de dentro dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Combinator {
    /// `a > b` — `a` é o pai imediato de `b`.
    Child,
    /// `a b` — `a` é um ancestral qualquer de `b`.
    Descendant,
}

/// Um seletor que não cabe nos mapas simples (`.a`, `#a`, `tag`): composto
/// (`row.p-2`), com combinador (`row > text`, `column text`), ou universal.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexSelector {
    /// O composto mais à direita — o nó que recebe o estilo.
    pub subject: Compound,
    pub state: Option<PseudoState>,
    /// Os compostos à esquerda, **do pai para fora**, cada um com o combinador
    /// que o liga ao composto logo à sua direita.
    pub ancestors: Vec<(Combinator, Compound)>,
    /// `(ids, classes + estados, tags)`, como no CSS.
    pub specificity: (u32, u32, u32),
}

impl ComplexSelector {
    /// `ancestors` vai da raiz até o pai de `subject`.
    pub fn matches(&self, subject: &Element, ancestors: &[Element]) -> bool {
        self.subject.matches(subject) && Self::matches_up(&self.ancestors, ancestors)
    }

    fn matches_up(parts: &[(Combinator, Compound)], ancestors: &[Element]) -> bool {
        let Some(((comb, comp), rest)) = parts.split_first() else {
            return true;
        };
        match comb {
            Combinator::Child => match ancestors.split_last() {
                Some((pai, acima)) => comp.matches(pai) && Self::matches_up(rest, acima),
                None => false,
            },
            // Com retrocesso: `a b c` precisa tentar cada `b` acima de `c`, não
            // só o primeiro — o `a` pode estar acima de um `b` mais alto.
            Combinator::Descendant => (0..ancestors.len())
                .rev()
                .any(|i| comp.matches(&ancestors[i]) && Self::matches_up(rest, &ancestors[..i])),
        }
    }

    /// Faixa de especificidade em que a regra entra na escada de
    /// [`resolve_classes`]: 0 = abaixo da tag, 1 = tag, 2 = classe, 3 = id.
    fn tier(&self) -> u8 {
        match self.specificity {
            (a, _, _) if a > 0 => 3,
            (_, b, _) if b > 0 => 2,
            (_, _, c) if c > 0 => 1,
            _ => 0,
        }
    }
}

/// Uma regra de [`ComplexSelector`], na ordem em que apareceu no arquivo.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexRule {
    pub selector: ComplexSelector,
    pub rule: StyleRule,
}

/// Um nó e seus ancestrais (da raiz até o pai), para casar seletores com
/// combinador. Ver [`resolve_classes_in`].
#[derive(Debug, Clone, Copy)]
pub struct Lineage<'a> {
    pub subject: &'a Element,
    pub ancestors: &'a [Element],
}

/// A parsed `.gss` document: a map from class name (without the leading `.`)
/// to its [`StyleRule`], plus the design tokens declared in a `:root { --x }`
/// block (referenced elsewhere as `var(--x)`), plus any `@media` blocks.
#[derive(Debug, Clone, Default)]
pub struct StyleSheet {
    pub rules: HashMap<String, StyleRule>,
    /// Variáveis/design tokens de `:root { --nome: valor; }`, sem o `--`… não:
    /// a chave guarda o `--nome` completo (como aparece em `var(--nome)`).
    pub variables: HashMap<String, String>,
    /// Blocos `@media` — regras condicionais ao viewport (ver [`MediaQuery`]).
    pub media: Vec<MediaQuery>,
    /// `.classe:estado { }` (`:hover`/`:focus`/`:active`/`:disabled`/`:invalid`),
    /// por classe e depois por estado. Resolvidos separadamente da base via
    /// [`resolve_state_classes`] — nunca entram em `rules`.
    pub states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// Regras de seletor de **id** (`#nome { }`), por id (sem o `#`). Mesma
    /// mecânica de `rules`, mas casadas pelo atributo `id` do nó em vez da
    /// `class`, e aplicadas com **especificidade maior** (por cima das classes,
    /// por baixo dos atributos inline) — ver [`resolve_classes`].
    pub ids: HashMap<String, StyleRule>,
    /// `#nome:estado { }` — pseudo-estados de seletor de id (espelho de
    /// [`StyleSheet::states`] para ids).
    pub id_states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// Regras de seletor de **tag** (`Button { }`, `Card { }`), por nome de tag
    /// **em minúsculo** (`Button {}` == `button {}`). Casadas por dois caminhos,
    /// ambos com a **menor especificidade** (abaixo de classe/id/inline): o tipo
    /// builtin do nó (`Column`, `Text`, …) e o **nome de um componente** no seu
    /// uso (`Card`) — neste caso aplicadas como underlay na raiz avaliada do
    /// template, já que o componente é inlinado. Ver [`resolve_classes`].
    pub tags: HashMap<String, StyleRule>,
    /// `Tag:estado { }` — pseudo-estados de seletor de tag (espelho de
    /// [`StyleSheet::states`] para tags).
    pub tag_states: HashMap<String, HashMap<PseudoState, StyleRule>>,
    /// Seletores **compostos e combinados** (`row.p-2 > text.r_text`,
    /// `column text`, `.a.b`, `*`), na ordem do arquivo. Não cabem nos mapas
    /// acima porque casar um deles pode exigir olhar os ancestrais do nó; entram
    /// na escada de especificidade pela faixa que a especificidade deles dá (ver
    /// [`resolve_classes_in`]).
    pub complex: Vec<ComplexRule>,
    /// `@theme { background: var(--bg); text: …; primary: …; success: …;
    /// danger: …; warning: … }` — a paleta do `iced` tirada dos tokens do
    /// próprio `.gss`, para ela não morar em dois lugares (`theme.json` e
    /// `:root`). Valores crus; o `var()` é resolvido por quem instala o tema.
    pub theme: Option<HashMap<String, String>>,
    /// `@breakpoints { mobile: 0 600; }` — uma fonte só para `is("mobile")`
    /// no template, no Luau e em `@media (breakpoint: mobile)` no `.gss`.
    pub breakpoints: Vec<Breakpoint>,
    /// As [`Self::variables`] são só o valor padrão: perdem para as de qualquer outra
    /// folha. É assim numa folha de biblioteca de UI, para o `:root` do app mandar.
    pub variables_padrao: bool,
}

impl StyleSheet {
    /// `true` se este sheet (ou algum de seus blocos `@media`) declara qualquer
    /// seletor que pode casar um nó **sem** `class`/`id` — de tag, ou composto/
    /// combinado (`row > text`). Usado por `eval.rs` para manter o *fast-path*
    /// dos nós sem `class`/`id`: só se houver regra assim em jogo é que vale a
    /// pena resolver estilo para um nó "pelado".
    pub fn has_tag_rules(&self) -> bool {
        !self.tags.is_empty()
            || !self.tag_states.is_empty()
            || self.has_complex_rules()
            || self
                .media
                .iter()
                .any(|m| !m.tags.is_empty() || !m.tag_states.is_empty())
    }

    /// `true` se este sheet (ou algum `@media` dele) declara seletor composto ou
    /// combinado. É o que liga, no `eval.rs`, o rastreio da cadeia de ancestrais
    /// — que nenhum outro seletor precisa.
    pub fn has_complex_rules(&self) -> bool {
        !self.complex.is_empty() || self.media.iter().any(|m| !m.complex.is_empty())
    }

    /// Os compostos de ancestral com `:hover` ou `:active` (`.cartao` de
    /// `.cartao:hover .titulo`): o nó que casa a identidade de um deles
    /// ([`Compound::casa_identidade`]) tem o ponteiro rastreado. As marcas
    /// `hover`/`active` do composto devolvido dizem **o que** rastrear — o
    /// `:active` custa um `on_press`, que um nó só de `:hover` não deve pagar.
    pub fn compostos_de_hover(&self) -> Vec<Compound> {
        let mut out: Vec<Compound> = Vec::new();
        for c in self
            .complex
            .iter()
            .chain(self.media.iter().flat_map(|m| m.complex.iter()))
        {
            for (_, comp) in &c.selector.ancestors {
                if (comp.hover || comp.active) && !out.contains(comp) {
                    out.push(comp.clone());
                }
            }
        }
        out
    }

    /// `true` se algum seletor (em qualquer composto) usa `:first-child`, `:last-child`,
    /// `:only-child` ou `:nth-child()`. É o que liga, no `eval.rs`, o cálculo da posição
    /// de cada nó entre os irmãos — que nenhum outro seletor precisa.
    pub fn has_structural(&self) -> bool {
        let tem = |c: &ComplexRule| {
            !c.selector.subject.estrutural.is_empty()
                || c.selector
                    .ancestors
                    .iter()
                    .any(|(_, comp)| !comp.estrutural.is_empty())
        };
        self.complex.iter().any(tem) || self.media.iter().any(|m| m.complex.iter().any(tem))
    }
}

impl StyleSheet {
    /// Parses an `.gss` source string into a [`StyleSheet`]. Erros saem
    /// posicionados (linha/coluna) mas sem citar arquivo — use
    /// [`StyleSheet::parse_in`] quando houver um para citar.
    pub fn parse(input: &str) -> Result<Self> {
        parse_gss(input)
    }

    /// Igual a [`StyleSheet::parse`], citando `file` nos erros e deslocando as
    /// linhas em `line_offset` (1 para um `.gss` de verdade; a linha do
    /// `style` para um bloco inline). Ver [`parse_gss_in`].
    pub fn parse_in(input: &str, file: Option<&str>, line_offset: u32) -> Result<Self> {
        parse_gss_in(input, file, line_offset)
    }
}

/// Merges the node's optional `tag`, its named classes (a whitespace-separated
/// `class="a b c"` string) and its optional `id` across the given stylesheets
/// into a single [`StyleRule`], by ascending specificity: **tag < class < id**
/// (with the caller's inline attributes winning over all three, applied in
/// `eval.rs`).
///
/// Classes are applied left-to-right (later classes override earlier ones).
/// For a given selector, later stylesheets in the slice take priority, so
/// callers can layer files by ascending priority (e.g. global sheets first,
/// then a component's own scoped sheets). The `tag` is the node's builtin kind
/// (`column`, `text`, …) — or, when resolving a component's underlay, the
/// component's own name; passing `""`/`None` for the other two yields just the
/// tag tier.
pub fn resolve_classes(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    sheets: &[&StyleSheet],
    medidas: impl Into<Medidas>,
) -> StyleRule {
    resolve_classes_in(tag, classes, id, None, sheets, medidas)
}

/// [`resolve_classes`] ciente da posição do nó na árvore: `lineage` é o nó (com
/// a identidade completa — numa raiz de componente, também a do uso) e seus
/// ancestrais, para casar os seletores compostos/combinados
/// ([`StyleSheet::complex`]). `None` casa só os que não olham para cima
/// (`row.p-2`, `.a.b`), contra o elemento formado por `tag`/`classes`/`id`.
///
/// Uma regra composta entra na escada pela faixa da sua especificidade — logo
/// depois do tier simples correspondente, porque ela é sempre mais específica
/// que ele (`row.x` vence `.x`; `row > text` vence `text`) — e, dentro da
/// faixa, por especificidade, depois `@media`, depois folha, depois a ordem do
/// arquivo.
pub fn resolve_classes_in(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    lineage: Option<Lineage>,
    sheets: &[&StyleSheet],
    medidas: impl Into<Medidas>,
) -> StyleRule {
    let medidas = medidas.into();
    let hits = complex_hits(tag, classes, id, lineage, sheets, medidas);
    let apply = |merged: &mut StyleRule, tier: usize| {
        for c in &hits[tier] {
            if c.selector.state.is_none() {
                merged.merge_from(&c.rule);
            }
        }
    };
    let mut merged = StyleRule::default();
    apply(&mut merged, 0);
    // Ordem por **especificidade** (baixa → alta), e dentro de cada tier a
    // regra base primeiro e o overlay de `@media` por cima: assim classe vence
    // tag, id vence classe, e o inline (aplicado no eval, por cima de tudo)
    // vence o id — como no CSS. Um `#id` fora de `@media` ainda vence uma
    // `.classe` dentro de `@media` (tier mais alto ganha).

    // Tier 0 — tag (base, depois `@media`). Menor especificidade.
    if let Some(tag) = tag {
        for sheet in sheets {
            if let Some(rule) = sheet.tags.get(tag) {
                merged.merge_from(rule);
            }
        }
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(rule) = mq.tags.get(tag)
                {
                    merged.merge_from(rule);
                }
            }
        }
    }

    apply(&mut merged, 1);

    // Tier 1 — classes (base, depois `@media`).
    for name in classes.split_whitespace() {
        for sheet in sheets {
            if let Some(rule) = sheet.rules.get(name) {
                merged.merge_from(rule);
            }
        }
    }
    for name in classes.split_whitespace() {
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(rule) = mq.rules.get(name)
                {
                    merged.merge_from(rule);
                }
            }
        }
    }

    apply(&mut merged, 2);

    // Tier 2 — id (base, depois `@media`), POR CIMA das classes.
    if let Some(id) = id {
        for sheet in sheets {
            if let Some(rule) = sheet.ids.get(id) {
                merged.merge_from(rule);
            }
        }
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(rule) = mq.ids.get(id)
                {
                    merged.merge_from(rule);
                }
            }
        }
    }
    apply(&mut merged, 3);
    // Design tokens (`:root { --x }`) de TODOS os sheets ativos, later-sheet
    // vence — assim uma paleta declarada uma vez (ex.: no `app.gss` global)
    // resolve `var(--x)` em qualquer regra, inclusive de sheets com escopo.
    // Substituição no fim (já com a regra mesclada), uma única vez.
    let vars = variables_ativas(sheets);
    // Sempre resolve (o método só toca campos que contêm `var(`): mesmo sem
    // nenhuma variável, um `var(--x, fallback)` deve cair no fallback.
    merged.resolve_var_refs(&vars);
    merged
}

/// Mesma lógica de [`resolve_classes`] (classes → id → sheets → `@media` →
/// `var()`), mas para os blocos `.classe:estado { }` e `#id:estado { }`:
/// devolve os 4 overlays possíveis, cada um vazio (`StyleRule::default()`)
/// quando nem classe nem id da lista declara aquele estado em nenhum sheet
/// ativo. O `#id:estado` sobrepõe o `.classe:estado`.
pub fn resolve_state_classes(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    sheets: &[&StyleSheet],
    medidas: impl Into<Medidas>,
) -> StateStyles {
    resolve_state_classes_in(tag, classes, id, None, sheets, medidas)
}

/// [`resolve_state_classes`] ciente da posição do nó — ver
/// [`resolve_classes_in`]. Aqui entram as regras compostas cujo sujeito tem
/// `:estado` (`row > button:hover`).
pub fn resolve_state_classes_in(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    lineage: Option<Lineage>,
    sheets: &[&StyleSheet],
    medidas: impl Into<Medidas>,
) -> StateStyles {
    let medidas = medidas.into();
    let hits = complex_hits(tag, classes, id, lineage, sheets, medidas);
    let apply = |out: &mut StateStyles, tier: usize| {
        for c in &hits[tier] {
            if let Some(state) = c.selector.state {
                out.get_mut(state).merge_from(&c.rule);
            }
        }
    };
    let mut out = StateStyles::default();
    apply(&mut out, 0);
    // Tier 0 — tag (base, depois `@media`). Menor especificidade.
    if let Some(tag) = tag {
        for sheet in sheets {
            if let Some(by_state) = sheet.tag_states.get(tag) {
                for (state, rule) in by_state {
                    out.get_mut(*state).merge_from(rule);
                }
            }
        }
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(by_state) = mq.tag_states.get(tag)
                {
                    for (state, rule) in by_state {
                        out.get_mut(*state).merge_from(rule);
                    }
                }
            }
        }
    }
    apply(&mut out, 1);
    // Tier 1 — classes (base, depois `@media`).
    for name in classes.split_whitespace() {
        for sheet in sheets {
            if let Some(by_state) = sheet.states.get(name) {
                for (state, rule) in by_state {
                    out.get_mut(*state).merge_from(rule);
                }
            }
        }
    }
    for name in classes.split_whitespace() {
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(by_state) = mq.states.get(name)
                {
                    for (state, rule) in by_state {
                        out.get_mut(*state).merge_from(rule);
                    }
                }
            }
        }
    }
    apply(&mut out, 2);
    // Tier 2 — id (base, depois `@media`), POR CIMA das classes.
    if let Some(id) = id {
        for sheet in sheets {
            if let Some(by_state) = sheet.id_states.get(id) {
                for (state, rule) in by_state {
                    out.get_mut(*state).merge_from(rule);
                }
            }
        }
        for sheet in sheets {
            for mq in &sheet.media {
                if mq.vale(medidas, sheets)
                    && let Some(by_state) = mq.id_states.get(id)
                {
                    for (state, rule) in by_state {
                        out.get_mut(*state).merge_from(rule);
                    }
                }
            }
        }
    }
    apply(&mut out, 3);
    let vars = variables_ativas(sheets);
    out.hover.resolve_var_refs(&vars);
    out.focus.resolve_var_refs(&vars);
    out.active.resolve_var_refs(&vars);
    out.disabled.resolve_var_refs(&vars);
    out.invalid.resolve_var_refs(&vars);
    out
}

/// Tokens de todas as folhas ativas mais os quatro insets do Android. Um app
/// pode usar `padding: var(--safe-top)` sem declarar a variável; `safearea`
/// continua a forma de markup.
fn variables_ativas(sheets: &[&StyleSheet]) -> HashMap<String, String> {
    let mut vars: HashMap<String, String> = HashMap::default();
    for padrao in [true, false] {
        for sheet in sheets.iter().filter(|s| s.variables_padrao == padrao) {
            for (k, v) in &sheet.variables {
                vars.insert(k.clone(), v.clone());
            }
        }
    }
    let insets = crate::safearea::current();
    for (k, v) in [
        ("--safe-top", insets.top),
        ("--safe-bottom", insets.bottom),
        ("--safe-left", insets.left),
        ("--safe-right", insets.right),
    ] {
        vars.entry(k.to_string()).or_insert_with(|| v.to_string());
    }
    vars
}

/// As regras compostas de `sheets` que casam o nó, repartidas pelas quatro
/// faixas de [`ComplexSelector::tier`] e já na ordem de aplicação. Base e
/// `:estado` saem juntos; quem chama filtra pelo que quer.
fn complex_hits<'s>(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    lineage: Option<Lineage>,
    sheets: &[&'s StyleSheet],
    medidas: Medidas,
) -> [Vec<&'s ComplexRule>; 4] {
    let mut out: [Vec<&ComplexRule>; 4] = Default::default();
    if !sheets.iter().any(|s| s.has_complex_rules()) {
        return out;
    }
    let proprio;
    let lineage = match lineage {
        Some(l) => l,
        None => {
            proprio = Element::new(tag, classes, id);
            Lineage {
                subject: &proprio,
                ancestors: &[],
            }
        }
    };
    // Chave de ordem: especificidade, depois `@media` por cima da base (como
    // nos tiers simples), depois a folha, depois a posição no arquivo.
    type Ordem = ((u32, u32, u32), bool, usize, usize);
    let mut achadas: Vec<(Ordem, &ComplexRule)> = Vec::new();
    let mut colhe = |rules: &'s [ComplexRule], media: bool, folha: usize| {
        for (ordem, c) in rules.iter().enumerate() {
            if c.selector.matches(lineage.subject, lineage.ancestors) {
                achadas.push(((c.selector.specificity, media, folha, ordem), c));
            }
        }
    };
    for (folha, sheet) in sheets.iter().enumerate() {
        colhe(&sheet.complex, false, folha);
        for mq in &sheet.media {
            if mq.vale(medidas, sheets) {
                colhe(&mq.complex, true, folha);
            }
        }
    }
    achadas.sort_by_key(|&(ordem, _)| ordem);
    for (_, c) in achadas {
        out[c.selector.tier() as usize].push(c);
    }
    out
}

/// O nó casa alguma regra de `@container`, valha ela agora ou não? É o que diz se o
/// estilo dele depende do tamanho do container — e só então a avaliação o lê.
pub fn depende_do_container(
    tag: Option<&str>,
    classes: &str,
    id: Option<&str>,
    lineage: Option<Lineage>,
    sheets: &[&StyleSheet],
) -> bool {
    let proprio;
    let lineage = match lineage {
        Some(l) => l,
        None => {
            proprio = Element::new(tag, classes, id);
            Lineage {
                subject: &proprio,
                ancestors: &[],
            }
        }
    };
    sheets
        .iter()
        .flat_map(|s| &s.media)
        .filter(|mq| mq.container)
        .any(|mq| {
            tag.is_some_and(|t| mq.tags.contains_key(t) || mq.tag_states.contains_key(t))
                || classes
                    .split_whitespace()
                    .any(|c| mq.rules.contains_key(c) || mq.states.contains_key(c))
                || id.is_some_and(|i| mq.ids.contains_key(i) || mq.id_states.contains_key(i))
                || mq
                    .complex
                    .iter()
                    .any(|c| c.selector.matches(lineage.subject, lineage.ancestors))
        })
}

/// Substitui `//` e `/* ... */` por espaços, **preservando a posição de tudo o
/// mais**: cada caractere de comentário vira um espaço e cada `\n` é mantido.
///
/// A preservação não é estética — é o que faz linha e coluna de um erro de GSS
/// baterem com o arquivo que o autor escreveu. A versão anterior colapsava um
/// bloco `/* ... */` inteiro (inclusive suas quebras de linha) num único espaço,
/// então qualquer comentário multi-linha deslocava para cima todas as linhas
/// seguintes — e o erro apontava para a linha errada, que é exatamente o
/// problema que este módulo existe para não ter.
///
/// A troca é 1-para-1 em **caracteres** (não em bytes): um comentário com
/// acentos vira o mesmo número de espaços, então a *coluna* (contada em chars,
/// como no [`Diagnostic`]) também sobrevive.
fn strip_comments(input: &str) -> std::result::Result<String, Box<Diagnostic>> {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Comentário de linha: vira espaços até (sem incluir) a quebra.
        if chars[i] == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        // Bloco: vira espaços até (e incluindo) o `*/`, com os `\n` intactos.
        if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
            let start = i;
            out.push(' ');
            out.push(' ');
            i += 2;
            loop {
                if i >= chars.len() {
                    let (line, col) = line_col_of(input, start);
                    return Err(Box::new(
                        Diagnostic::new(line, col, "comentário de bloco `/* ... */` nunca fechado")
                            .with_hint(
                                "falta um `*/` — o parser leu o resto do arquivo como comentário",
                            ),
                    ));
                }
                if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    out.push(' ');
                    out.push(' ');
                    i += 2;
                    break;
                }
                out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                i += 1;
            }
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    Ok(out)
}

/// Linha e coluna (1-based, coluna em **caracteres**) do `char` de índice
/// `char_idx` em `s`.
fn line_col_of(s: &str, char_idx: usize) -> (u32, u32) {
    let mut line = 1u32;
    let mut col = 1u32;
    for (i, c) in s.chars().enumerate() {
        if i == char_idx {
            break;
        }
        if c == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

/// Índice de linha/coluna por **byte offset**, pré-computado uma vez por sheet
/// para não varrer a fonte inteira a cada regra. `starts[i]` é o offset em bytes
/// onde começa a linha `i+1`.
struct LineMap {
    starts: Vec<usize>,
}

impl LineMap {
    fn new(s: &str) -> Self {
        let mut starts = vec![0];
        starts.extend(s.match_indices('\n').map(|(i, _)| i + 1));
        Self { starts }
    }

    /// Linha (1-based) e coluna (1-based, em caracteres) do byte `offset`.
    fn pos(&self, s: &str, offset: usize) -> (u32, u32) {
        let line = self.starts.partition_point(|&start| start <= offset).max(1);
        let line_start = self.starts[line - 1];
        let col = s[line_start..offset.min(s.len())].chars().count() as u32 + 1;
        (line as u32, col)
    }
}

/// O que o parser de GSS precisa saber, o tempo todo, para posicionar uma
/// mensagem: a fonte como o autor a escreveu (`input`, para recortar o trecho),
/// a fonte sem comentários que ele de fato varre (`cleaned`, onde os offsets
/// vivem), o arquivo a citar e o deslocamento de linha até ele.
struct SheetCtx<'a> {
    input: &'a str,
    cleaned: &'a str,
    file: Option<&'a str>,
    line_offset: u32,
    lines: &'a LineMap,
}

impl SheetCtx<'_> {
    /// Linha/coluna **locais** de um byte offset em `cleaned`.
    fn at(&self, offset: usize) -> (u32, u32) {
        self.lines.pos(self.cleaned, offset)
    }

    /// Traduz um diagnóstico local no erro final, já nas coordenadas do arquivo.
    fn err(&self, local: Diagnostic) -> GlacierError {
        gss_error(local, self.input, self.file, self.line_offset)
    }

    /// Como o autor identifica esta posição: `arquivo:linha` (ou só `linha`
    /// quando a fonte é inline). Usado nos **avisos** (que não são erros e
    /// portanto não constroem um `Diagnostic` inteiro).
    fn where_at(&self, local_line: u32) -> String {
        let line = self.line_offset + local_line.saturating_sub(1);
        match self.file {
            Some(f) => format!("{f}:{line}"),
            None => format!("<inline>:{line}"),
        }
    }
}

/// Monta o [`GlacierError::Gss`] a partir de um diagnóstico **local** (linha
/// relativa à fonte `source` recebida), traduzindo-o para as coordenadas do
/// arquivo: a linha vira `line_offset + local - 1` e o trecho ofensor é
/// recortado de `source` pela linha local. Ver [`parse_gss_in`].
fn gss_error(
    local: Diagnostic,
    source: &str,
    file: Option<&str>,
    line_offset: u32,
) -> GlacierError {
    let snippet = source
        .lines()
        .nth(local.line.saturating_sub(1) as usize)
        .unwrap_or("");
    let mut d = Diagnostic::new(
        line_offset + local.line.saturating_sub(1),
        local.col,
        local.message,
    )
    .with_snippet(snippet);
    if let Some(f) = file {
        d = d.from_file(f);
    }
    if let Some(h) = local.hint {
        d = d.with_hint(h);
    }
    GlacierError::Gss(Box::new(d))
}

/// Parses an `.gss` document.
///
/// Grammar (intentionally tiny):
/// - Comments: `//` to end of line, and `/* ... */` blocks (which may span
///   multiple lines). `#` is never a comment, so `#RRGGBB` color values are
///   kept verbatim.
/// - Rules: `.name { prop: value; prop: value; }`
/// - Properties: `key: value;` where the value may contain spaces (`padding: 8 16`).
pub fn parse_gss(input: &str) -> Result<StyleSheet> {
    parse_gss_in(input, None, 1)
}

/// Igual a [`parse_gss`], mas ciente de **onde** a fonte mora: `file` é citado
/// nos erros e `line_offset` é a linha do arquivo correspondente à linha 1 de
/// `input`.
///
/// `line_offset` existe porque nem todo `.gss` é um arquivo `.gss`: um bloco
/// `style` inline começa lá pela linha 200 de um `.xml`, e um erro na 3ª linha
/// *dele* precisa sair como "linha 202 do home.xml", não "linha 3" de coisa
/// nenhuma. Para um arquivo `.gss` de verdade, `line_offset` é 1 e as duas
/// numerações coincidem.
pub fn parse_gss_in(input: &str, file: Option<&str>, line_offset: u32) -> Result<StyleSheet> {
    crate::perf::fase(crate::perf::Fase::Estilo, || {
        monta_folha(input, file, line_offset)
    })
}

fn monta_folha(input: &str, file: Option<&str>, line_offset: u32) -> Result<StyleSheet> {
    // Comentários viram espaços — preservando linhas e colunas, para as posições
    // que reportamos serem as do arquivo original (ver `strip_comments`).
    let cleaned = strip_comments(input).map_err(|d| gss_error(*d, input, file, line_offset))?;
    let lines = LineMap::new(&cleaned);
    let ctx = SheetCtx {
        input,
        cleaned: &cleaned,
        file,
        line_offset,
        lines: &lines,
    };
    // Toda posição daqui para baixo nasce local (relativa a `input`) e só vira
    // absoluta em `gss_error`, então o mapeamento mora num lugar só.
    let err = |local: Diagnostic| ctx.err(local);
    let at = |offset: usize| ctx.at(offset);

    let mut sheet = StyleSheet::default();
    let mut rest = cleaned.as_str();

    while let Some(open) = rest.find('{') {
        // Offset absoluto (em `cleaned`) do `{` corrente — `rest` é sempre um
        // sufixo de `cleaned`, então a diferença de tamanhos dá o offset.
        let base = cleaned.len() - rest.len();
        let brace_at = base + open;
        let selector = rest[..open].trim();
        let (sel_line, sel_col) = at(base + rest[..open].len() - rest[..open].trim_start().len());
        let after_open = &rest[open + 1..];

        // `@media (cond) { .a {…} .b {…} }` — bloco com regras ANINHADAS, então
        // a chave de fechamento precisa ser casada por profundidade (não o
        // primeiro `}`, que fecharia a 1ª regra interna). O corpo é reparseado
        // como um mini-sheet (`rules` e `states` interessam; `variables`
        // aninhadas num `@media` não são suportadas — `:root` fica de fora).
        let container = selector
            .strip_prefix("@container")
            .is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'));
        if container || selector.starts_with("@media") {
            let (inner, remainder) = split_balanced_block(after_open)
                .map_err(|m| err(Diagnostic::new(sel_line, sel_col, m)))?;
            let condition = if container {
                parse_container_condition(selector)
            } else {
                parse_media_condition(selector)
            }
            .map_err(|m| err(Diagnostic::new(sel_line, sel_col, m)))?;
            // O interior começa logo após o `{`, ainda na linha do `@media` —
            // então a linha 1 dele é a linha do `@media` (as posições compõem
            // pela mesma conta em cada nível de aninhamento).
            let (inner_line, _) = at(brace_at);
            let inner_sheet = parse_gss_in(inner, file, line_offset + inner_line - 1)?;
            // Um bloco condicional dentro de outro não é aplicado: calar aqui faria a
            // regra de `@container` sumir sem explicação.
            if inner_sheet.media.iter().any(|m| m.container || container) {
                return Err(err(Diagnostic::new(
                    sel_line,
                    sel_col,
                    "`@media` e `@container` não se aninham".to_string(),
                )
                .with_hint("escreva os dois blocos lado a lado, na raiz do arquivo")));
            }
            sheet.media.push(MediaQuery {
                condition,
                container,
                rules: inner_sheet.rules,
                states: inner_sheet.states,
                ids: inner_sheet.ids,
                id_states: inner_sheet.id_states,
                tags: inner_sheet.tags,
                tag_states: inner_sheet.tag_states,
                complex: inner_sheet.complex,
            });
            rest = remainder;
            continue;
        }

        // O corpo vai até a `}` CASADA: com aninhamento (`&:hover { … }` dentro
        // da regra), a primeira `}` fecharia o bloco de dentro.
        let (body, remainder) = split_balanced_block(after_open).map_err(|_| {
            err(Diagnostic::new(
                sel_line,
                sel_col,
                format!("a regra '{selector}' nunca é fechada"),
            )
            .with_hint("falta a `}` que fecha este bloco"))
        })?;
        let body_at = brace_at + 1;
        rest = remainder;

        // `@theme { background: var(--bg); … }` — a paleta do tema.
        if selector == "@theme" {
            let mut pares = HashMap::new();
            for decl in body.split(';').map(str::trim).filter(|d| !d.is_empty()) {
                let Some((k, v)) = decl.split_once(':') else {
                    return Err(err(Diagnostic::new(
                        sel_line,
                        sel_col,
                        format!("declaração inválida '{decl}' no @theme"),
                    )));
                };
                let k = k.trim();
                if !matches!(
                    k,
                    "background" | "text" | "primary" | "success" | "danger" | "warning"
                ) {
                    return Err(err(Diagnostic::new(sel_line, sel_col, format!("'{k}' não é um campo do @theme"))
                        .with_hint("o @theme tem background, text, primary, success, danger e, opcional, warning")));
                }
                pares.insert(k.to_string(), v.trim().to_string());
            }
            sheet.theme = Some(pares);
            continue;
        }

        // `@breakpoints { mobile: 0 600; tablet: 600 1024; desktop: 1024; }`.
        if selector == "@breakpoints" {
            sheet.breakpoints = body
                .split(';')
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(|decl| {
                    let (name, range) = decl.split_once(':').ok_or_else(|| {
                        err(Diagnostic::new(
                            sel_line,
                            sel_col,
                            format!("declaração inválida '{decl}' no @breakpoints"),
                        ))
                    })?;
                    let mut nums = range.split_whitespace();
                    let min = nums
                        .next()
                        .ok_or_else(|| {
                            err(Diagnostic::new(
                                sel_line,
                                sel_col,
                                format!("faixa vazia para '{name}' no @breakpoints"),
                            ))
                        })?
                        .trim_end_matches("px")
                        .parse::<f32>()
                        .map_err(|_| {
                            err(Diagnostic::new(
                                sel_line,
                                sel_col,
                                format!("'{name}' no @breakpoints espera um número"),
                            ))
                        })?;
                    let max = nums
                        .next()
                        .map(|v| {
                            v.trim_end_matches("px").parse::<f32>().map_err(|_| {
                                err(Diagnostic::new(
                                    sel_line,
                                    sel_col,
                                    format!("'{name}' no @breakpoints espera um número"),
                                ))
                            })
                        })
                        .transpose()?;
                    if nums.next().is_some() {
                        return Err(err(Diagnostic::new(
                            sel_line,
                            sel_col,
                            format!("'{name}' no @breakpoints aceita `min max` ou só `min`"),
                        )));
                    }
                    Ok(Breakpoint {
                        name: name.trim().to_string(),
                        min,
                        max,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            continue;
        }

        // `:root { --nome: valor; }` — bloco especial de design tokens (a única
        // exceção à regra "só seletor de classe"). Referenciados com `var(--nome)`.
        if selector == ":root" {
            parse_root_vars(body, &mut sheet.variables)
                .map_err(|m| err(Diagnostic::new(sel_line, sel_col, m)))?;
            continue;
        }

        // Aninhamento (`.btn { &:hover { … } &--primary { … } }`): ver
        // [`aplicar_aninhado`].
        if body.contains('{') {
            let mut pais = Vec::new();
            for part in partes_do_seletor(selector) {
                if part.is_empty() {
                    return Err(err(Diagnostic::new(
                        sel_line,
                        sel_col,
                        format!("seletor vazio em '{selector}'"),
                    )));
                }
                pais.extend(expandir_is(&part));
            }
            aplicar_aninhado(&mut sheet, &pais, body, body_at, &ctx, &err)?;
            continue;
        }

        // Seletor por vírgula (`.a, .b { }`): cada parte recebe a MESMA regra,
        // como no CSS. Antes o seletor inteiro virava uma chave literal — uma
        // classe chamada `a, .b`, que nenhum nó jamais casa. Não dava erro nem
        // aviso: o estilo simplesmente não aparecia, e o autor ia procurar o bug
        // no XML. É a falha silenciosa mais cara que o motor tinha.
        for part in partes_do_seletor(selector) {
            let sel = part.as_str();
            if sel.is_empty() {
                return Err(err(Diagnostic::new(
                    sel_line,
                    sel_col,
                    format!("seletor vazio em '{selector}'"),
                )
                .with_hint(
                    "uma vírgula sobrando na lista de seletores (ex.: `.a, { }` ou `.a,, .b { }`)",
                )));
            }
            let rule = parse_rule_body(body, sel, body_at, &ctx)?;
            for variante in expandir_is(sel) {
                apply_selector(&mut sheet, &variante, rule.clone(), sel_line, sel_col, &err)?;
            }
        }
    }

    // Anything left after the last rule that isn't blank is a dangling selector.
    if !rest.trim().is_empty() {
        let base = cleaned.len() - rest.len();
        let lead = rest.len() - rest.trim_start().len();
        let (line, col) = at(base + lead);
        return Err(err(Diagnostic::new(
            line,
            col,
            format!("esperava '{{' depois do seletor '{}'", rest.trim()),
        )
        .with_hint(
            "um seletor solto no fim do arquivo — falta o bloco `{ ... }`",
        )));
    }

    // Contraste das regras que usam `var(--x)`: o `parse_rule_body` não as enxerga (o valor
    // ainda é `var(...)`), então aqui, com as variáveis do próprio sheet já lidas, resolve-se
    // uma cópia e mede-se. Variável que vem de OUTRO sheet fica sem aviso (não dá para saber).
    let com_var = |r: &StyleRule| {
        [&r.color, &r.background, &r.text_color]
            .iter()
            .any(|c| c.as_deref().is_some_and(|v| v.contains("var(")))
    };
    let onde = file.unwrap_or("<inline>");
    let mut medir: Vec<(String, StyleRule)> = Vec::new();
    for (k, r) in &sheet.rules {
        if com_var(r) {
            medir.push((format!(".{k}"), r.clone()));
        }
    }
    for (k, r) in &sheet.tags {
        if com_var(r) {
            medir.push((k.clone(), r.clone()));
        }
    }
    for (k, r) in &sheet.ids {
        if com_var(r) {
            medir.push((format!("#{k}"), r.clone()));
        }
    }
    medir.sort_by(|a, b| a.0.cmp(&b.0));
    for (sel, mut r) in medir {
        r.resolve_var_refs(&sheet.variables);
        if let (Some(bg), Some(fg)) = (
            r.background.as_deref(),
            r.text_color.as_deref().or(r.color.as_deref()),
        ) && let Some(aviso) =
            crate::a11y::aviso_de_contraste(&sel, fg, bg, r.size, r.bold.unwrap_or(false))
        {
            eprintln!("glacier-ui: {onde}: {aviso}");
        }
    }

    Ok(sheet)
}

/// Uma regra com blocos dentro — o aninhamento do CSS (e do SCSS, no `&--x`):
///
/// ```gss
/// .btn {
///   padding: 8 15;
///   &:hover     { background: var(--hover); }   /* .btn:hover */
///   &--primary  { background: var(--green); }   /* .btn--primary (BEM) */
///   .icone      { size: 12; }                   /* .btn .icone (descendente) */
/// }
/// ```
///
/// `&` é o seletor de fora (cada parte, se ele tem vírgula); sem `&`, o de dentro
/// é descendente. É só açúcar: tudo sai daqui como regras planas, pelo mesmo
/// [`apply_selector`] — o resto do motor nem sabe que houve aninhamento.
///
/// As posições continuam as do arquivo: os blocos de dentro viram espaços no
/// texto das declarações (mesmo número de bytes, mesmas quebras de linha).
fn aplicar_aninhado(
    sheet: &mut StyleSheet,
    pais: &[String],
    body: &str,
    body_at: usize,
    ctx: &SheetCtx,
    err: &impl Fn(Diagnostic) -> GlacierError,
) -> Result<()> {
    let mut decl: Vec<u8> = body.as_bytes().to_vec();
    // (seletor, offset do seletor, corpo de dentro, offset do corpo de dentro)
    let mut filhos: Vec<(String, usize, &str, usize)> = Vec::new();
    let mut seg = 0usize;
    let mut i = 0usize;
    let bytes = body.as_bytes();
    while i < bytes.len() {
        match bytes[i] {
            b';' => seg = i + 1,
            b'{' => {
                let (inner, _) = split_balanced_block(&body[i + 1..]).map_err(|_| {
                    let (l, c) = ctx.at(body_at + i);
                    err(
                        Diagnostic::new(l, c, "bloco aninhado nunca fechado".to_string())
                            .with_hint("falta a `}` que fecha este bloco"),
                    )
                })?;
                let fim = i + 1 + inner.len(); // a `}` de fechamento
                let bruto = &body[seg..i];
                let lead = bruto.len() - bruto.trim_start().len();
                filhos.push((
                    bruto.trim().to_string(),
                    body_at + seg + lead,
                    inner,
                    body_at + i + 1,
                ));
                for b in &mut decl[seg..=fim] {
                    if *b != b'\n' {
                        *b = b' ';
                    }
                }
                i = fim + 1;
                seg = i;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    let decl = String::from_utf8(decl).unwrap_or_default();

    if !decl.trim().is_empty() {
        for pai in pais {
            let rule = parse_rule_body(&decl, pai, body_at, ctx)?;
            let (l, c) = ctx.at(body_at);
            apply_selector(sheet, pai, rule, l, c, err)?;
        }
    }

    for (sel, sel_at, inner, inner_at) in filhos {
        let (l, c) = ctx.at(sel_at);
        if sel.starts_with('@') {
            return Err(err(Diagnostic::new(
                l,
                c,
                format!("`{sel}` dentro de uma regra não é suportado"),
            )
            .with_hint(
                "ponha a regra dentro do bloco, e não o contrário: `@media (…) { .a { … } }`",
            )));
        }
        let mut completos = Vec::new();
        for parte in partes_do_seletor(&sel) {
            let parte = parte.as_str();
            if parte.is_empty() {
                return Err(err(Diagnostic::new(
                    l,
                    c,
                    format!("seletor vazio em '{sel}'"),
                )));
            }
            for pai in pais {
                let completo = if parte.contains('&') {
                    parte.replace('&', pai)
                } else {
                    format!("{pai} {parte}")
                };
                completos.extend(expandir_is(&completo));
            }
        }
        if inner.contains('{') {
            aplicar_aninhado(sheet, &completos, inner, inner_at, ctx, err)?;
        } else {
            for completo in &completos {
                let rule = parse_rule_body(inner, completo, inner_at, ctx)?;
                apply_selector(sheet, completo, rule, l, c, err)?;
            }
        }
    }
    Ok(())
}

/// Encaixa `rule` no lugar certo do `sheet` conforme a *forma* do seletor.
/// `.classe`, `#id` e `Tag` (com ou sem `:estado`) vão para os mapas simples;
/// tudo o mais — composto (`row.p-2`), combinado (`row > text`, `column text`),
/// universal (`*`) — vira uma [`ComplexRule`]. Extraído do laço principal para
/// que o suporte a vírgula (`.a, .b { }`) reaproveite exatamente a mesma
/// resolução em cada parte, em vez de duplicá-la.
fn apply_selector(
    sheet: &mut StyleSheet,
    selector: &str,
    rule: StyleRule,
    line: u32,
    col: u32,
    err: &impl Fn(Diagnostic) -> GlacierError,
) -> Result<()> {
    let parsed = parse_selector(selector).map_err(|(msg, hint)| {
        let d = Diagnostic::new(line, col, msg);
        err(match hint {
            Some(h) => d.with_hint(h),
            None => d,
        })
    })?;

    let c = &parsed.subject;
    let simples = parsed.ancestors.is_empty()
        && c.estrutural.is_empty()
        && c.nao.is_empty()
        && c.tag.is_some() as usize + c.classes.len() + c.ids.len() == 1;
    if !simples {
        sheet.complex.push(ComplexRule {
            selector: parsed,
            rule,
        });
        return Ok(());
    }

    // Regra de mesmo seletor duplicada faz *merge* (não clobber): o CSS aplica
    // ambas. Campos `None` do 2º bloco preservam os do 1º; `Some` sobrescrevem.
    fn guarda(
        base: &mut HashMap<String, StyleRule>,
        estados: &mut HashMap<String, HashMap<PseudoState, StyleRule>>,
        nome: String,
        estado: Option<PseudoState>,
        rule: &StyleRule,
    ) {
        match estado {
            Some(s) => estados
                .entry(nome)
                .or_default()
                .entry(s)
                .or_default()
                .merge_from(rule),
            None => base.entry(nome).or_default().merge_from(rule),
        }
    }
    let ComplexSelector { subject, state, .. } = parsed;
    if let Some(id) = subject.ids.into_iter().next() {
        // `#nome { }` — casado depois pelo atributo `id` do nó.
        guarda(&mut sheet.ids, &mut sheet.id_states, id, state, &rule);
    } else if let Some(class) = subject.classes.into_iter().next() {
        guarda(&mut sheet.rules, &mut sheet.states, class, state, &rule);
    } else if let Some(tag) = subject.tag {
        // Seletor de **tag** — casa o tipo builtin do nó (`Column`, `Text`, …)
        // OU o nome de um componente (`Card`) no seu uso. Já vem minúsculo, então
        // `Button {}` == `button {}`.
        guarda(&mut sheet.tags, &mut sheet.tag_states, tag, state, &rule);
    }
    Ok(())
}

/// Mensagem e dica de um seletor malformado.
type SelectorError = (String, Option<&'static str>);

/// Lê um seletor (já sem vírgula) para um [`ComplexSelector`].
///
/// A gramática é o subconjunto do CSS que o motor sabe casar: compostos de
/// `tag`/`*`, `.classe` e `#id`, ligados por `>` (filho) ou espaço
/// (descendente), com um `:estado` opcional **só no último**. O que fica de
/// fora (`+`, `~`, `[attr]`, `::x`, `:not(…)`, estado num ancestral) é **erro**,
/// não aviso: um seletor que o motor não entende e aceita em silêncio é a
/// regra que "não pega" e ninguém sabe por quê.
fn parse_selector(selector: &str) -> std::result::Result<ComplexSelector, SelectorError> {
    let chars: Vec<char> = selector.chars().collect();
    let is_ident = |c: char| c.is_alphanumeric() || c == '-' || c == '_';
    let mut i = 0;
    // Compostos da esquerda para a direita, cada um com o combinador que o liga
    // ao ANTERIOR (o do primeiro é ignorado).
    let mut partes: Vec<(Combinator, Compound, Option<PseudoState>)> = Vec::new();
    let mut pendente: Option<Combinator> = None;

    let ident = |i: &mut usize| -> String {
        let start = *i;
        while *i < chars.len() && is_ident(chars[*i]) {
            *i += 1;
        }
        chars[start..*i].iter().collect()
    };

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            if !partes.is_empty() && pendente.is_none() {
                pendente = Some(Combinator::Descendant);
            }
            i += 1;
            continue;
        }
        if c == '>' {
            if partes.is_empty() || pendente == Some(Combinator::Child) {
                return Err((
                    format!("'>' sem composto à esquerda em '{selector}'"),
                    Some("o combinador de filho liga dois seletores: `row > text`"),
                ));
            }
            pendente = Some(Combinator::Child);
            i += 1;
            continue;
        }
        if c == '+' || c == '~' {
            return Err((
                format!("combinador de irmão '{c}' não suportado em '{selector}'"),
                Some(
                    "os combinadores suportados são `>` (filho) e o espaço (descendente); para estilizar pelo vizinho, marque o nó com uma classe condicional no `.gv` (`class:depois-de-x = …`)",
                ),
            ));
        }
        if c == '[' {
            return Err((
                format!("seletor de atributo não suportado em '{selector}'"),
                Some(
                    "o estilo não enxerga atributos do nó: use uma classe condicional no `.gv` (`class:ativo = @ativo`) e `.ativo` no `.gss`",
                ),
            ));
        }

        // Um composto.
        // `:hover`/`:active` num ancestral viram condição do composto (o motor
        // rastreia o ponteiro sobre esse nó); os outros estados seguem só no sujeito.
        if let Some((_, comp, st)) = partes.last_mut() {
            match *st {
                Some(PseudoState::Hover) => {
                    comp.hover = true;
                    *st = None;
                }
                Some(PseudoState::Active) => {
                    comp.active = true;
                    *st = None;
                }
                _ => {}
            }
        }
        if partes.last().is_some_and(|(_, _, st)| st.is_some()) {
            return Err((
                format!("pseudo-estado num ancestral em '{selector}'"),
                Some(
                    "num ancestral só valem `:hover` e `:active` (`.cartao:hover .titulo`): `:focus` e os outros vêm do próprio widget no desenho, e só o último seletor os tem (`row > button:focus`)",
                ),
            ));
        }
        if !partes.is_empty() && pendente.is_none() {
            // Dois compostos colados sem espaço nem `>` só acontece com um
            // caractere fora da gramática no meio (`row>text` passa pelo `>`).
            return Err((format!("caractere inesperado '{c}' em '{selector}'"), None));
        }
        let mut comp = Compound::default();
        let mut state = None;
        if c == '*' {
            i += 1;
        } else if is_ident(c) {
            comp.tag = Some(ident(&mut i).to_lowercase());
        }
        let mut vazio = comp.tag.is_none() && c != '*';
        while i < chars.len() {
            match chars[i] {
                '.' => {
                    i += 1;
                    let nome = ident(&mut i);
                    if nome.is_empty() {
                        return Err(("seletor de classe vazio ('.')".to_string(), None));
                    }
                    comp.classes.push(nome);
                }
                '#' => {
                    i += 1;
                    let nome = ident(&mut i);
                    if nome.is_empty() {
                        return Err(("seletor de id vazio ('#')".to_string(), None));
                    }
                    comp.ids.push(nome);
                }
                ':' => {
                    if vazio {
                        return Err((
                            format!("nome vazio antes do pseudo-estado em '{selector}'"),
                            None,
                        ));
                    }
                    i += 1;
                    if chars.get(i) == Some(&':') {
                        return Err((
                            format!("pseudo-elemento ('::') não suportado em '{selector}'"),
                            None,
                        ));
                    }
                    let nome = ident(&mut i);
                    // Pseudo-classes estruturais: filtram por posição, valem em qualquer
                    // composto (`li:first-child > a`) e NÃO são o estado do sujeito.
                    match nome.as_str() {
                        "first-child" => {
                            comp.estrutural.push(Estrutural::Primeiro);
                            continue;
                        }
                        "last-child" => {
                            comp.estrutural.push(Estrutural::Ultimo);
                            continue;
                        }
                        "only-child" => {
                            comp.estrutural.push(Estrutural::Unico);
                            continue;
                        }
                        "not" if chars.get(i) == Some(&'(') => {
                            let mut prof = 0i32;
                            let mut fim = None;
                            for (k, ch) in chars[i..].iter().enumerate() {
                                match ch {
                                    '(' => prof += 1,
                                    ')' => {
                                        prof -= 1;
                                        if prof == 0 {
                                            fim = Some(k);
                                            break;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            let fim = fim.ok_or_else(|| {
                                (format!("':not(' sem ')' em '{selector}'"), None)
                            })?;
                            let args: String = chars[i + 1..i + fim].iter().collect();
                            for arg in partes_do_seletor(&args) {
                                let interno = parse_selector(&arg)?;
                                if !interno.ancestors.is_empty() || interno.state.is_some() {
                                    return Err((
                                        format!(
                                            "':not({arg})' em '{selector}': só compostos simples dentro do :not"
                                        ),
                                        Some(
                                            "`:not(.classe)`, `:not(text)`, `:not(#id)` ou `:not(:first-child)`; sem combinador nem estado",
                                        ),
                                    ));
                                }
                                comp.nao.push(interno.subject);
                            }
                            i += fim + 1;
                            continue;
                        }
                        "nth-child" if chars.get(i) == Some(&'(') => {
                            let fim =
                                chars[i..].iter().position(|c| *c == ')').ok_or_else(|| {
                                    (format!("':nth-child(' sem ')' em '{selector}'"), None)
                                })?;
                            let formula: String = chars[i + 1..i + fim].iter().collect();
                            let e = Estrutural::parse_nth(&formula).ok_or_else(|| {
                                (
                                    format!("':nth-child({formula})' não é uma fórmula válida em '{selector}'"),
                                    Some("use `odd`, `even`, um número (`3`) ou `an+b` (`2n+1`, `-n+3`)"),
                                )
                            })?;
                            comp.estrutural.push(e);
                            i += fim + 1;
                            continue;
                        }
                        _ => {}
                    }
                    if chars.get(i) == Some(&'(') {
                        return Err((
                            format!("pseudo-classe ':{nome}(…)' não suportada em '{selector}'"),
                            Some(
                                "os suportados são :hover, :focus, :active, :disabled, :invalid, :first-child, :last-child, :only-child, :nth-child(an+b), :not(…) e :is(…)",
                            ),
                        ));
                    }
                    if state.is_some() {
                        return Err((format!("dois pseudo-estados em '{selector}'"), None));
                    }
                    state = Some(PseudoState::parse(&nome).ok_or_else(|| {
                        (
                            format!("pseudo-estado ':{nome}' não suportado em '{selector}'"),
                            Some("os suportados são :hover, :focus, :active, :disabled, :invalid, :first-child, :last-child, :only-child e :nth-child(an+b)"),
                        )
                    })?);
                }
                _ => break,
            }
            vazio = false;
        }
        if vazio {
            return Err((format!("caractere inesperado '{c}' em '{selector}'"), None));
        }
        partes.push((
            pendente.take().unwrap_or(Combinator::Descendant),
            comp,
            state,
        ));
    }

    if pendente == Some(Combinator::Child) {
        return Err((
            format!("'>' sem composto à direita em '{selector}'"),
            Some("o combinador de filho liga dois seletores: `row > text`"),
        ));
    }
    let Some((mut liga, subject, state)) = partes.pop() else {
        return Err(("seletor vazio antes de '{'".to_string(), None));
    };

    // Do pai para fora. Cada parte guarda o combinador que a liga à ANTERIOR;
    // o ancestral precisa do que o liga à de DENTRO — o da parte seguinte.
    let mut ancestors = Vec::with_capacity(partes.len());
    for (comb, comp, _) in partes.into_iter().rev() {
        ancestors.push((liga, comp));
        liga = comb;
    }

    let mut spec = (0u32, 0u32, 0u32);
    for comp in std::iter::once(&subject).chain(ancestors.iter().map(|(_, c)| c)) {
        spec.0 += comp.ids.len() as u32;
        spec.1 += comp.classes.len() as u32
            + comp.estrutural.len() as u32
            + comp.nao.len() as u32
            + comp.hover as u32
            + comp.active as u32;
        spec.2 += comp.tag.is_some() as u32;
    }
    spec.1 += state.is_some() as u32;

    Ok(ComplexSelector {
        subject,
        state,
        ancestors,
        specificity: spec,
    })
}

/// Dado o texto logo APÓS o `{` de um bloco, devolve `(interior, resto)` onde
/// `interior` vai até a `}` que casa (por profundidade de chaves) e `resto` é o
/// que vem depois dela. Erra se o bloco não fecha.
fn split_balanced_block(s: &str) -> std::result::Result<(&str, &str), String> {
    let mut depth = 1usize;
    for (i, c) in s.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok((&s[..i], &s[i + 1..]));
                }
            }
            _ => {}
        }
    }
    Err("Unclosed `@media { ... }` block".to_string())
}

/// Parseia a condição de um `@media` a partir do seletor bruto, ex.:
/// `@media (max-width: 800)` ou `@media (min-width: 600) and (max-width: 900)`.
/// Coleta todas as features `(chave: número)` com semântica AND; palavras como
/// `and`/`screen`/`all` fora dos parênteses são ignoradas.
fn parse_media_condition(selector: &str) -> std::result::Result<MediaCondition, String> {
    let mut cond = MediaCondition::default();
    let mut s = selector.strip_prefix("@media").unwrap_or(selector);
    while let Some(open) = s.find('(') {
        let close = s[open..]
            .find(')')
            .ok_or_else(|| format!("Missing ')' in @media condition '{}'", selector))?
            + open;
        let feature = &s[open + 1..close];
        let (key, value) = feature
            .split_once(':')
            .ok_or_else(|| format!("Invalid @media feature '{}'", feature))?;
        let key = key.trim();
        if key == "breakpoint" {
            cond.breakpoint = Some(value.trim().trim_matches(['"', '\'']).to_string());
            s = &s[close + 1..];
            continue;
        }
        if key == "portrait" {
            cond.portrait = value.trim().is_empty() || value.trim() == "true";
            s = &s[close + 1..];
            continue;
        }
        if key == "platform" {
            // `@media (platform: android)` é um gate de plataforma, não uma
            // media query de tamanho; o avaliador a filtra como `platform=`.
            cond.breakpoint = Some(format!("__platform:{}", value.trim()));
            s = &s[close + 1..];
            continue;
        }
        let val = value
            .trim()
            .trim_end_matches("px")
            .trim()
            .parse::<f32>()
            .map_err(|_| format!("@media feature '{}' expects a number", key))?;
        match key {
            "min-width" => cond.min_width = Some(val),
            "max-width" => cond.max_width = Some(val),
            "min-height" => cond.min_height = Some(val),
            "max-height" => cond.max_height = Some(val),
            other => return Err(format!("Unsupported @media feature '{}'", other)),
        }
        s = &s[close + 1..];
    }
    Ok(cond)
}

/// `@container (max-width: 480)`: as medidas do `@media`, mais `breakpoint` e `portrait`.
/// Um container não tem plataforma, e sem condição o bloco não quer dizer nada.
fn parse_container_condition(selector: &str) -> std::result::Result<MediaCondition, String> {
    let resto = selector.strip_prefix("@container").unwrap_or(selector);
    if !resto.trim_start().starts_with('(') {
        return Err(format!(
            "`{selector}` precisa de uma condição: `@container (max-width: 480)` (container com nome não é suportado)"
        ));
    }
    let cond = parse_media_condition(&format!("@media{resto}"))
        .map_err(|m| m.replace("@media", "@container"))?;
    if cond
        .breakpoint
        .as_deref()
        .is_some_and(|b| b.starts_with("__platform:"))
    {
        return Err(
            "`platform` não é uma medida de container; use `@media (platform: …)`".to_string(),
        );
    }
    Ok(cond)
}

/// Parses the `--nome: valor;` declarations of a `:root { ... }` block into the
/// sheet's design-token map. As chaves guardam o `--nome` completo.
fn parse_root_vars(
    body: &str,
    vars: &mut HashMap<String, String>,
) -> std::result::Result<(), String> {
    for decl in body.split(';') {
        let decl = decl.trim();
        if decl.is_empty() {
            continue;
        }
        let (key, value) = decl
            .split_once(':')
            .ok_or_else(|| format!("Invalid variable declaration '{}' in ':root'", decl))?;
        let key = key.trim();
        let value = value.trim();
        if !key.starts_with("--") {
            return Err(format!(
                "Variable '{}' in ':root' must start with '--'",
                key
            ));
        }
        if value.is_empty() {
            return Err(format!("Empty value for variable '{}' in ':root'", key));
        }
        vars.insert(key.to_string(), value.to_string());
    }
    Ok(())
}

/// Parses the `key: value;` declarations inside a single rule body.
///
/// `body_at` é o offset (em bytes, dentro de `ctx.cleaned`) onde o corpo começa
/// — é o que permite dizer em **que linha** está a declaração ofensora, em vez
/// de só nomear o seletor. Um `.gss` de 400 linhas com três `.card { }` faz
/// dessa diferença a diferença entre achar e não achar o erro.
fn parse_rule_body(
    body: &str,
    selector: &str,
    body_at: usize,
    ctx: &SheetCtx,
) -> Result<StyleRule> {
    let mut rule = StyleRule::default();

    // Percorre as declarações mantendo o offset de cada uma (o `split` sozinho
    // perde a posição, que é justamente o que queremos reportar).
    let mut offset = 0usize;
    for raw in body.split(';') {
        let decl_at = offset;
        offset += raw.len() + 1; // +1 pelo ';' consumido pelo split

        let decl = raw.trim();
        if decl.is_empty() {
            continue;
        }
        // Posição do 1º caractere não-branco da declaração.
        let lead = raw.len() - raw.trim_start().len();
        let (line, col) = ctx.at(body_at + decl_at + lead);

        let (key, value) = decl.split_once(':').ok_or_else(|| {
            ctx.err(
                Diagnostic::new(
                    line,
                    col,
                    format!("declaração inválida '{decl}' em '{selector}'"),
                )
                .with_hint(
                    "uma declaração é `propriedade: valor;` — faltou o `:` (ou um `;` antes)",
                ),
            )
        })?;
        let key = key.trim();
        let value = value.trim().to_string();
        if value.is_empty() {
            return Err(ctx.err(Diagnostic::new(
                line,
                col,
                format!("valor vazio para '{key}' em '{selector}'"),
            )));
        }

        // Número que cita `var()`: espera as variáveis (ver `StyleRule::pendentes`).
        let canon_numerica = match key {
            "spacing" => Some("spacing"),
            "border_radius" => Some("border-radius"),
            "border_width" | "stroke_width" => Some("border-width"),
            "size" => Some("size"),
            "max_width" => Some("max-width"),
            "max_height" => Some("max-height"),
            "opacity" => Some("opacity"),
            "columns" => Some("columns"),
            _ => None,
        };
        if let Some(canon) = canon_numerica
            && value.contains("var(")
        {
            rule.pendentes.push((canon, value));
            continue;
        }
        // `calc()` sem variável dentro: calculado já. Com `var()` num valor de texto,
        // fica para `resolve_var_refs`, depois da substituição.
        let value = if value.contains("calc(") && !value.contains("var(") {
            eval_calc_in(&value).unwrap_or(value)
        } else {
            value
        };

        let parse_f32 = |v: &str| -> Result<f32> {
            v.parse::<f32>().map_err(|_| {
                ctx.err(
                    Diagnostic::new(
                        line,
                        col,
                        format!("'{key}' em '{selector}' espera um número, veio '{v}'"),
                    )
                    .with_hint("valores numéricos do GSS são px sem unidade (ex.: `padding: 16`, não `16px`)"),
                )
            })
        };

        match key {
            "width" | "w" => rule.width = Some(value),
            "height" | "h" => rule.height = Some(value),
            "padding" => rule.padding = Some(value),
            "spacing" => rule.spacing = Some(parse_f32(&value)?),
            "align_x" => rule.align_x = Some(value),
            "align_y" => rule.align_y = Some(value),
            // `fill`/`stroke`/`stroke-width`: apelidos de forma do `canvas`
            // (Onda 13). O preenchimento é o `background`, o traço é a borda —
            // reusar os campos evita três novos e faz `.classe { fill: … }`
            // funcionar pelo caminho que já resolve estilo.
            "background" | "bg" | "fill" => rule.background = Some(value),
            "border_radius" => match parse_raio_cantos(&value) {
                Some((uniforme, cantos)) => {
                    rule.border_radius = Some(uniforme);
                    rule.border_radius_corners = cantos;
                }
                None => rule.border_radius = Some(parse_f32(&value)?),
            },
            "border_width" | "stroke_width" => rule.border_width = Some(parse_f32(&value)?),
            "border_color" | "stroke" => rule.border_color = Some(value),
            "color" => rule.color = Some(value),
            "size" => rule.size = Some(parse_f32(&value)?),
            "bold" => rule.bold = Some(value.eq_ignore_ascii_case("true") || value == "1"),
            "font" | "font_family" => rule.font = Some(value),
            "gradient" => rule.gradient = Some(value),
            "text_align" => rule.text_align = Some(value),
            "cursor" => rule.cursor = Some(value),
            "text_color" => rule.text_color = Some(value),
            "max_width" => rule.max_width = Some(parse_f32(&value)?),
            "max_height" => rule.max_height = Some(parse_f32(&value)?),
            "direction" => {
                let dir = Direction::parse(&value).ok_or_else(|| {
                    ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!("'direction' em '{selector}': '{value}' não é um eixo"),
                        )
                        .with_hint("`direction: row` ou `direction: column`"),
                    )
                })?;
                rule.direction = Some(dir);
            }
            "columns" => {
                let n = parse_f32(&value)?;
                if !(1.0..=255.0).contains(&n) || n.fract() != 0.0 {
                    return Err(ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!(
                                "'columns' em '{selector}': '{value}' não é um número de colunas"
                            ),
                        )
                        .with_hint("`columns: 3` — de 1 a 255"),
                    ));
                }
                rule.columns = Some(n);
            }
            "container" => {
                rule.container = Some(match value.as_str() {
                    "true" => true,
                    "false" => false,
                    _ => {
                        return Err(ctx.err(
                            Diagnostic::new(
                                line,
                                col,
                                format!("'container' em '{selector}': '{value}' não vale"),
                            )
                            .with_hint(
                                "`container: true` — o nó vira a medida dos `@container` de dentro",
                            ),
                        ));
                    }
                });
            }
            "visibility" => {
                rule.visibility_hidden = Some(match value.as_str() {
                    "hidden" => true,
                    "visible" => false,
                    _ => {
                        return Err(ctx.err(
                            Diagnostic::new(
                                line,
                                col,
                                format!("'visibility' em '{selector}': '{value}' não vale"),
                            )
                            .with_hint("`visibility: hidden` ou `visibility: visible`"),
                        ));
                    }
                });
            }
            // `hidden: true|false` ou `display: none|flex|block` (só `none`
            // esconde; qualquer outro valor de `display` = visível).
            "opacity" => {
                let n = match value.trim().strip_suffix('%') {
                    Some(p) => parse_f32(p.trim())? / 100.0,
                    None => parse_f32(&value)?,
                };
                rule.opacity = Some(n.clamp(0.0, 1.0));
            }
            "transition" => rule.transition = Some(value),
            "font_weight" => {
                rule.font_weight = Some(parse_peso(&value).ok_or_else(|| {
                    ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!("'font_weight' em '{selector}': '{value}' não é um peso"),
                        )
                        .with_hint("um peso é 100, 200, … 900, `normal` (400) ou `bold` (700)"),
                    )
                })?)
            }
            "font_style" => {
                let v = value.trim().to_ascii_lowercase();
                if !matches!(v.as_str(), "italic" | "normal" | "oblique") {
                    return Err(ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!("'font_style' em '{selector}': '{value}' não é um estilo"),
                        )
                        .with_hint("`font_style: italic` ou `font_style: normal`"),
                    ));
                }
                rule.font_style = Some(v);
            }
            "line_height" => {
                if !value.contains("var(") && parse_altura_linha(&value).is_none() {
                    return Err(ctx.err(
                        Diagnostic::new(line, col, format!("'line_height' em '{selector}': '{value}' não é uma altura de linha"))
                            .with_hint("`line_height: 1.4` (múltiplo do tamanho do texto) ou `line_height: 20px`"),
                    ));
                }
                rule.line_height = Some(value)
            }
            "box_shadow" => {
                if !value.contains("var(") && parse_sombra(&value).is_none() {
                    return Err(ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!("'box_shadow' em '{selector}': '{value}' não é uma sombra"),
                        )
                        .with_hint(
                            "`box_shadow: x y desfoque cor`, como `box_shadow: 0 2 8 #00000066`",
                        ),
                    ));
                }
                rule.box_shadow = Some(value)
            }
            // O iced 0.14 não desenha espaçamento entre letras: a propriedade
            // existe no CSS e alguém vai escrevê-la. Erro com o motivo, em vez do
            // "propriedade desconhecida" que só diz que ela sumiu.
            "letter_spacing" => {
                return Err(ctx.err(
                    Diagnostic::new(line, col, format!("'letter_spacing' em '{selector}' não é suportado"))
                        .with_hint("o iced 0.14 não desenha espaçamento entre letras; tire a declaração (reabrir quando o iced suportar)"),
                ));
            }
            "hidden" => {
                avisar_depreciado(
                    ctx.file.unwrap_or("<inline>"),
                    "hidden",
                    "`hidden: true` está depreciado — use `display: none` (a forma do CSS)",
                );
                rule.hidden = Some(value.eq_ignore_ascii_case("true") || value == "1")
            }
            "display" => rule.hidden = Some(value.eq_ignore_ascii_case("none")),
            // Propriedade desconhecida: pular com aviso, sem derrubar o arquivo
            // inteiro. Um typo (`colr:`) não deve apagar todas as regras do
            // sheet — o resto da regra e das outras regras continua válido.
            // Erros *estruturais* (sem `:`, valor vazio, número inválido)
            // seguem sendo erro fatal.
            //
            // O aviso diz ONDE (arquivo:linha) e, quando o nome é perto de uma
            // propriedade real, QUAL você quis dizer — um `colr:` ignorado em
            // silêncio, sem posição, é a segunda falha silenciosa mais cara do
            // motor (a primeira era o seletor por vírgula).
            other => {
                // O CSS escreve `border-radius`; o GSS, `border_radius` (a mesma
                // grafia dos atributos do `.gv`). O hífen é o engano mais comum de
                // quem vem do CSS, então ganha a mensagem exata em vez do palpite.
                let com_sublinhado = other.replace('-', "_");
                let suggestion =
                    if other.contains('-') && KNOWN_PROPERTIES.contains(&com_sublinhado.as_str()) {
                        format!(" — o GSS escreve com sublinhado: '{com_sublinhado}'")
                    } else {
                        closest_property(other)
                            .map(|p| format!(" — você quis dizer '{p}'?"))
                            .unwrap_or_default()
                    };
                if estrito() {
                    return Err(ctx.err(
                        Diagnostic::new(
                            line,
                            col,
                            format!("propriedade GSS desconhecida '{other}' em '{selector}'{suggestion}"),
                        )
                        .with_hint("modo estrito (`app(gss_strict = true)`): propriedade desconhecida é erro"),
                    ));
                }
                eprintln!(
                    "glacier-ui: {}: propriedade GSS desconhecida '{}' em '{}' (ignorada){}",
                    ctx.where_at(line),
                    other,
                    selector,
                    suggestion
                );
            }
        }
    }
    // Acessibilidade: o par texto/fundo da regra passa no WCAG AA? (só cores `#hex` opacas —
    // gradiente, transparência e `var()` não resolvida não dão para medir, e então calam.)
    // Num `button` o `color` pinta o FUNDO e o rótulo é o `text_color`, então ali o par
    // é `text_color`/`color`.
    if let Some(bg) = rule.background.as_deref()
        && let Some(fg) = rule.text_color.as_deref().or(rule.color.as_deref())
        && let Some(aviso) =
            crate::a11y::aviso_de_contraste(selector, fg, bg, rule.size, rule.bold.unwrap_or(false))
    {
        let (linha, _) = ctx.at(body_at);
        eprintln!("glacier-ui: {}: {aviso}", ctx.where_at(linha));
    }
    Ok(rule)
}

/// As tags dos widgets que pintam o próprio fundo — onde o `color` do sentido
/// antigo do `.gss` é o FUNDO (ver a Fase 7 do `PLANO_LINGUAGEM_GV_GSS.md`).
pub const TAGS_COM_FUNDO_PROPRIO: &[&str] = &["button", "select", "comboedit", "menu"];

/// Traduz uma regra BASE escrita no sentido antigo (`color` = fundo, `text_color`
/// = rótulo) para o sentido do CSS (`background` = fundo, `color` = rótulo).
pub fn regra_legada_para_css(r: &mut StyleRule) {
    if let Some(fundo) = r.color.take() {
        r.background = Some(fundo);
    }
    if let Some(rotulo) = r.text_color.take() {
        r.color = Some(rotulo);
    }
}

/// O mesmo para uma regra de ESTADO (`:hover` & cia.): lá o fundo já era
/// `background`; só o rótulo (`text_color`) vira `color`.
pub fn estado_legado_para_css(r: &mut StyleRule) {
    r.color = r.text_color.take().or(r.color.take());
}

/// Converte, num sheet inteiro, as regras de TAG dos widgets com fundo próprio
/// (`Button { color: … }`) do sentido antigo para o do CSS. Exato porque o
/// seletor de tag diz qual widget é; uma `.classe` não diz, e por isso ela é
/// convertida pelo `glacier fmt --migrate`, que cruza com os `.gv`.
pub fn cor_legada_para_css(sheet: &mut StyleSheet) {
    for tag in TAGS_COM_FUNDO_PROPRIO {
        if let Some(r) = sheet.tags.get_mut(*tag) {
            regra_legada_para_css(r);
        }
        if let Some(st) = sheet.tag_states.get_mut(*tag) {
            for r in st.values_mut() {
                estado_legado_para_css(r);
            }
        }
    }
}

static ESTRITO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `app(gss_strict = true)` / `glacier check --strict`: propriedade desconhecida
/// vira ERRO de parse. Fora do modo estrito continua aviso — um typo não deve
/// derrubar a tela inteira em produção.
pub fn set_estrito(sim: bool) {
    ESTRITO.store(sim, std::sync::atomic::Ordering::Relaxed);
}

fn estrito() -> bool {
    ESTRITO.load(std::sync::atomic::Ordering::Relaxed)
}

/// Um aviso de forma depreciada, uma vez por (arquivo, forma) — o mesmo `.gss`
/// recarregado ou com 18 usos não inunda o terminal.
fn avisar_depreciado(onde: &str, forma: &str, msg: &str) {
    static VISTOS: std::sync::Mutex<Option<std::collections::HashSet<String>>> =
        std::sync::Mutex::new(None);
    let mut g = VISTOS.lock().unwrap_or_else(|e| e.into_inner());
    if g.get_or_insert_with(Default::default)
        .insert(format!("{onde}\0{forma}"))
    {
        eprintln!("glacier-ui: {onde}: {msg} (`glacier fmt --migrate` reescreve)");
    }
}

/// Toda propriedade que o GSS entende, na grafia canônica — a lista contra a
/// qual um nome desconhecido é comparado para sugerir o certo.
const KNOWN_PROPERTIES: &[&str] = &[
    "width",
    "height",
    "padding",
    "spacing",
    "align_x",
    "align_y",
    "background",
    "border_radius",
    "border_width",
    "border_color",
    "fill",
    "stroke",
    "stroke_width",
    "color",
    "size",
    "bold",
    "font",
    "font_family",
    "gradient",
    "text_align",
    "cursor",
    "text_color",
    "max_width",
    "max_height",
    "hidden",
    "display",
    "visibility",
    "opacity",
    "transition",
    "font_weight",
    "font_style",
    "line_height",
    "box_shadow",
    "direction",
    "columns",
    "container",
];

/// `font_weight`: `100`…`900` (de cem em cem), `normal` (400) ou `bold` (700).
pub fn parse_peso(v: &str) -> Option<u16> {
    match v.trim().to_ascii_lowercase().as_str() {
        "normal" => Some(400),
        "bold" => Some(700),
        n => n
            .parse::<u16>()
            .ok()
            .filter(|p| (100..=900).contains(p) && p % 100 == 0),
    }
}

/// Uma altura de linha: múltiplo do tamanho do texto, ou pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlturaLinha {
    Fator(f32),
    Px(f32),
}

/// `line_height: 1.4` (fator) ou `line_height: 20px` (px). Sem unidade, um número
/// acima de 4 é lido como px (ninguém quer uma linha de 20 vezes o texto).
pub fn parse_altura_linha(v: &str) -> Option<AlturaLinha> {
    let t = v.trim();
    if let Some(px) = t.strip_suffix("px") {
        return px
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|n| *n > 0.0)
            .map(AlturaLinha::Px);
    }
    let n = t.parse::<f32>().ok().filter(|n| *n > 0.0)?;
    Some(if n > 4.0 {
        AlturaLinha::Px(n)
    } else {
        AlturaLinha::Fator(n)
    })
}

/// `box_shadow: x y desfoque cor` → `(x, y, desfoque, cor)`. A cor é o resto
/// (hex ou nome que o motor entenda), resolvida por quem desenha.
pub fn parse_sombra(v: &str) -> Option<(f32, f32, f32, String)> {
    let partes: Vec<&str> = v.split_whitespace().collect();
    if partes.len() < 4 {
        return None;
    }
    let num = |s: &str| s.trim_end_matches("px").parse::<f32>().ok();
    Some((
        num(partes[0])?,
        num(partes[1])?,
        num(partes[2])?.max(0.0),
        partes[3..].join(" "),
    ))
}

/// A propriedade conhecida mais próxima de `name`, se houver uma perto o
/// bastante para o palpite valer (distância de edição ≤ 2, ou ≤ 1 para nomes
/// curtos, onde tudo fica "perto de" tudo). `None` quando o nome não lembra
/// nada — melhor calar que sugerir besteira.
fn closest_property(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    let limit = if name.len() <= 4 { 1 } else { 2 };
    KNOWN_PROPERTIES
        .iter()
        .map(|p| (*p, edit_distance(&name, p)))
        .filter(|(_, d)| *d <= limit)
        .min_by_key(|(_, d)| *d)
        .map(|(p, _)| p)
}

/// Distância de Levenshtein entre duas palavras curtas (duas linhas de DP —
/// não vale trazer uma dependência para sugerir um typo).
fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    // A falha silenciosa que motivou o suporte a vírgula: `.a, .b { }` virava
    // UMA classe de nome literal "a, .b", que nó nenhum casa. Sem erro, sem
    // aviso — o estilo só não aparecia.
    #[test]
    fn seletor_por_virgula_aplica_a_regra_a_cada_parte() {
        let sheet = parse_gss(".a, .b { padding: 4; }").unwrap();
        assert_eq!(
            sheet.rules.get("a").and_then(|r| r.padding.as_deref()),
            Some("4")
        );
        assert_eq!(
            sheet.rules.get("b").and_then(|r| r.padding.as_deref()),
            Some("4")
        );
        assert!(
            !sheet.rules.contains_key("a, .b"),
            "a chave literal não pode mais existir"
        );
    }

    // Vírgula funciona com as outras formas de seletor e com pseudo-estados,
    // e mistura tiers (classe + id + tag) na mesma lista.
    #[test]
    fn virgula_vale_para_id_tag_e_estado() {
        let sheet =
            parse_gss("#salvar, Button, .cta { color: #fff; } .a:hover, .b:hover { bold: true; }")
                .unwrap();
        assert!(sheet.ids.contains_key("salvar"));
        assert!(sheet.tags.contains_key("button"));
        assert!(sheet.rules.contains_key("cta"));
        assert!(
            sheet
                .states
                .get("a")
                .is_some_and(|m| m.contains_key(&PseudoState::Hover))
        );
        assert!(
            sheet
                .states
                .get("b")
                .is_some_and(|m| m.contains_key(&PseudoState::Hover))
        );
    }

    // Uma vírgula sobrando não pode passar batida (era o comportamento antigo).
    #[test]
    fn virgula_sobrando_e_erro() {
        let err = parse_gss(".a, { padding: 4; }").unwrap_err();
        assert!(err.to_string().contains("vazio"), "{err}");
    }

    // Um comentário de bloco multi-linha NÃO pode deslocar as linhas seguintes:
    // era isso que fazia o erro apontar para o lugar errado.
    #[test]
    fn comentario_multilinha_nao_desloca_a_linha_do_erro() {
        let gss = "/* um\n   comentário\n   de três linhas */\n.card {\n  spacing: muito;\n}\n";
        let err = parse_gss_in(gss, Some("app.gss"), 1).unwrap_err();
        let d = err.diagnostic().expect("erro de GSS tem diagnóstico");
        assert_eq!(d.file.as_deref(), Some("app.gss"));
        assert_eq!(d.line, 5, "a linha do `spacing: muito`");
        assert!(
            d.snippet.as_deref().is_some_and(|s| s.contains("muito")),
            "{:?}",
            d.snippet
        );
    }

    // `line_offset`: um `.gss` inline num `style` lá pela linha 200 reporta a
    // linha do ARQUIVO, não a do corpo do bloco.
    #[test]
    fn line_offset_traduz_para_a_linha_do_arquivo() {
        let css = "\n.card {\n  size: nao-numero;\n}\n";
        // O `style` está na linha 200 do home.xml.
        let err = parse_gss_in(css, Some("home.xml"), 200).unwrap_err();
        let d = err.diagnostic().unwrap();
        assert_eq!(d.line, 202, "linha 3 do CSS = linha 202 do arquivo");
    }

    // Regras dentro de um `@media` também reportam a linha certa (o offset
    // compõe através do aninhamento).
    #[test]
    fn erro_dentro_de_media_reporta_linha_certa() {
        let gss = "\n\n@media (max-width: 800) {\n  .a { spacing: xis; }\n}\n";
        let err = parse_gss_in(gss, Some("app.gss"), 1).unwrap_err();
        assert_eq!(err.diagnostic().unwrap().line, 4);
    }

    // Um typo numa propriedade não derruba o arquivo, mas sugere o certo.
    /// A lista de sugestão e o `match` do `parse_rule_body` não podem divergir:
    /// toda propriedade sugerida tem que ser aceita. (A lista esteve em hífen —
    /// `border-radius` — enquanto o parser só aceita `border_radius`, então o
    /// "você quis dizer" sugeria uma grafia rejeitada.)
    #[test]
    fn toda_propriedade_sugerida_e_aceita_pelo_parser() {
        for prop in KNOWN_PROPERTIES {
            let valor = match *prop {
                "width" | "height" => "fill",
                "padding" | "spacing" | "border_radius" | "border_width" | "stroke_width"
                | "size" | "max_width" | "max_height" => "4",
                "opacity" => "0.5",
                "bold" | "hidden" | "container" => "true",
                "display" => "none",
                "visibility" => "hidden",
                "align_x" | "align_y" | "text_align" => "center",
                "cursor" => "pointer",
                "transition" => "all 150ms ease",
                "gradient" => "#000 #fff",
                "font" | "font_family" => "mono",
                "font_weight" => "600",
                "font_style" => "italic",
                "line_height" => "1.4",
                "box_shadow" => "0 2 8 #00000066",
                "direction" => "row",
                "columns" => "3",
                _ => "#123456",
            };
            let sheet = parse_gss(&format!(".x {{ {prop}: {valor}; }}")).unwrap();
            let regra = sheet.rules.get("x").cloned().unwrap_or_default();
            assert_ne!(
                regra,
                StyleRule::default(),
                "'{prop}' é sugerida mas o parser a ignora"
            );
        }
    }

    #[test]
    fn sugestao_nunca_vem_em_hifen() {
        assert_eq!(closest_property("border_radiu"), Some("border_radius"));
        assert!(KNOWN_PROPERTIES.iter().all(|p| !p.contains('-')));
    }

    #[test]
    fn typo_de_propriedade_sugere_a_correta() {
        assert_eq!(closest_property("colr"), Some("color"));
        assert_eq!(closest_property("paddign"), Some("padding"));
        assert_eq!(closest_property("bordr_radius"), Some("border_radius"));
        // Nada parecido → nenhum palpite (melhor calar que chutar besteira).
        assert_eq!(closest_property("banana-split"), None);
        // E segue sendo não-fatal: a outra propriedade da regra é preservada.
        let sheet = parse_gss(".a { colr: #fff; padding: 8; }").unwrap();
        assert_eq!(sheet.rules["a"].padding.as_deref(), Some("8"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_rule() {
        let gss = "
            // a comment
            .card {
                background: #2E3440;
                border_radius: 12;
                padding: 16;
            }
        ";
        let sheet = parse_gss(gss).unwrap();
        let card = sheet.rules.get("card").unwrap();
        assert_eq!(card.background.as_deref(), Some("#2E3440"));
        assert_eq!(card.border_radius, Some(12.0));
        assert_eq!(card.padding.as_deref(), Some("16"));
    }

    #[test]
    fn block_comments_are_stripped() {
        let css = "
            /* multi-line
               block comment */
            .card {
                padding: 16; /* trailing block */
                color: #2E3440; // line comment, not the #color
            }
            /* a /*-looking thing that is just text */
        ";
        let sheet = parse_gss(css).unwrap();
        let card = sheet.rules.get("card").unwrap();
        assert_eq!(card.padding.as_deref(), Some("16"));
        assert_eq!(card.color.as_deref(), Some("#2E3440"));
    }

    #[test]
    fn block_comment_does_not_glue_tokens() {
        // The comment between `.a` rules must not merge them into one selector.
        let sheet = parse_gss(".a { padding: 1; }/* x */.b { padding: 2; }").unwrap();
        assert_eq!(sheet.rules["a"].padding.as_deref(), Some("1"));
        assert_eq!(sheet.rules["b"].padding.as_deref(), Some("2"));
    }

    #[test]
    fn unterminated_block_comment_is_an_error() {
        assert!(parse_gss(".a { padding: 1; } /* oops").is_err());
    }

    #[test]
    fn multi_value_padding_is_preserved() {
        let sheet = parse_gss(".btn { padding: 8 16; }").unwrap();
        assert_eq!(sheet.rules["btn"].padding.as_deref(), Some("8 16"));
    }

    #[test]
    fn classes_merge_left_to_right_then_files() {
        let base = parse_gss(".a { padding: 4; color: #111; }").unwrap();
        let over = parse_gss(".b { color: #222; } .a { padding: 8; }").unwrap();
        let merged = resolve_classes(None, "a b", None, &[&base, &over], None);
        // `.a` padding is overridden by the later sheet; `.b` color wins over `.a`.
        assert_eq!(merged.padding.as_deref(), Some("8"));
        assert_eq!(merged.color.as_deref(), Some("#222"));
    }

    #[test]
    fn unknown_property_is_skipped_not_fatal() {
        // Um typo/propriedade desconhecida é ignorado (com aviso no stderr),
        // mas o resto da regra e do arquivo continua válido.
        let sheet = parse_gss(".x { wibble: 1; color: #123; }").unwrap();
        assert_eq!(sheet.rules["x"].color.as_deref(), Some("#123"));
    }

    #[test]
    fn duplicate_class_merges_not_clobbers() {
        // Dois blocos `.card`: o 2º mescla sobre o 1º (não apaga). Campos
        // ausentes no 2º preservam os do 1º; presentes sobrescrevem.
        let sheet = parse_gss(".card { padding: 4; color: #111; } .card { color: #222; }").unwrap();
        let card = &sheet.rules["card"];
        assert_eq!(card.padding.as_deref(), Some("4")); // preservado do 1º bloco
        assert_eq!(card.color.as_deref(), Some("#222")); // sobrescrito pelo 2º
    }

    #[test]
    fn bare_identifier_is_a_tag_selector() {
        // Antes um erro ("must start with '.'"); agora um seletor de tag, guardado
        // em `tags` (minúsculo), não em `rules`.
        let sheet = parse_gss("Card { padding: 1; }").unwrap();
        assert!(sheet.rules.is_empty());
        assert_eq!(
            sheet.tags.get("card").unwrap().padding.as_deref(),
            Some("1")
        );
    }

    #[test]
    fn parses_text_color_and_max_size() {
        let sheet =
            parse_gss(".btn { text_color: #0D1117; } .panel { max_width: 640; max_height: 480; }")
                .unwrap();
        assert_eq!(sheet.rules["btn"].text_color.as_deref(), Some("#0D1117"));
        assert_eq!(sheet.rules["panel"].max_width, Some(640.0));
        assert_eq!(sheet.rules["panel"].max_height, Some(480.0));
    }

    #[test]
    fn root_vars_resolve_via_var() {
        let sheet = parse_gss(
            ":root { --bg: #0D1117; --accent: #58A6FF; } \
             .card { background: var(--bg); color: var(--accent); }",
        )
        .unwrap();
        assert_eq!(sheet.variables["--bg"].as_str(), "#0D1117");
        // A substituição acontece na resolução (resolve_classes), não no parse.
        let r = resolve_classes(None, "card", None, &[&sheet], None);
        assert_eq!(r.background.as_deref(), Some("#0D1117"));
        assert_eq!(r.color.as_deref(), Some("#58A6FF"));
    }

    #[test]
    fn var_com_var_no_fallback() {
        let vars = HashMap::from([("--b".to_string(), "#00FF00".to_string())]);
        let v = |t: &str| substitute_vars(t, &vars);
        assert_eq!(v("var(--a, var(--b, #111))"), "#00FF00");
        assert_eq!(v("var(--a, var(--c, #111)) x"), "#111 x");
        assert_eq!(v("var(--a, rgb(1, 2, 3))"), "rgb(1, 2, 3)");
        assert_eq!(v("var(--a, var(--b)"), "var(--a, var(--b)");
    }

    #[test]
    fn var_fallback_and_undefined() {
        let sheet =
            parse_gss(".x { color: var(--missing, #FF0000); background: var(--nope); }").unwrap();
        let r = resolve_classes(None, "x", None, &[&sheet], None);
        assert_eq!(r.color.as_deref(), Some("#FF0000")); // usa o fallback
        assert_eq!(r.background.as_deref(), Some("")); // sem var nem fallback → vazio
    }

    #[test]
    fn vars_are_cross_sheet() {
        // Paleta declarada num sheet (global), usada por regra de outro (escopo).
        let global = parse_gss(":root { --ok: #3FB950; }").unwrap();
        let scoped = parse_gss(".state { color: var(--ok); }").unwrap();
        let r = resolve_classes(None, "state", None, &[&global, &scoped], None);
        assert_eq!(r.color.as_deref(), Some("#3FB950"));
    }

    #[test]
    fn var_embedded_in_gradient() {
        let sheet =
            parse_gss(":root { --a: #000000; --b: #FFFFFF; } .g { gradient: var(--a) var(--b); }")
                .unwrap();
        let r = resolve_classes(None, "g", None, &[&sheet], None);
        assert_eq!(r.gradient.as_deref(), Some("#000000 #FFFFFF"));
    }

    #[test]
    fn media_max_width_overrides_when_narrow() {
        let sheet =
            parse_gss(".panel { width: 640; } @media (max-width: 800) { .panel { width: fill; } }")
                .unwrap();
        assert_eq!(sheet.media.len(), 1);
        // Largo (1000 > 800): media inativa → base.
        let wide = resolve_classes(None, "panel", None, &[&sheet], Some((1000.0, 700.0)));
        assert_eq!(wide.width.as_deref(), Some("640"));
        // Estreito (700 <= 800): media ativa → sobrescreve.
        let narrow = resolve_classes(None, "panel", None, &[&sheet], Some((700.0, 700.0)));
        assert_eq!(narrow.width.as_deref(), Some("fill"));
        // Sem viewport: media nunca ativa.
        let none = resolve_classes(None, "panel", None, &[&sheet], None);
        assert_eq!(none.width.as_deref(), Some("640"));
    }

    #[test]
    fn hidden_property_and_display_none() {
        let sheet = parse_gss(
            ".a { hidden: true; } .b { display: none; } .c { display: flex; } .d { hidden: 0; }",
        )
        .unwrap();
        assert_eq!(sheet.rules.get("a").unwrap().hidden, Some(true));
        assert_eq!(sheet.rules.get("b").unwrap().hidden, Some(true));
        assert_eq!(sheet.rules.get("c").unwrap().hidden, Some(false));
        assert_eq!(sheet.rules.get("d").unwrap().hidden, Some(false));
    }

    #[test]
    fn media_can_hide_at_narrow_width() {
        // O caso de uso central: `@media` esconde um elemento em telas estreitas.
        let sheet = parse_gss("@media (max-width: 600) { .search { hidden: true; } }").unwrap();
        let wide = resolve_classes(None, "search", None, &[&sheet], Some((1000.0, 700.0)));
        assert_eq!(wide.hidden, None); // visível (nada aplicado)
        let narrow = resolve_classes(None, "search", None, &[&sheet], Some((500.0, 700.0)));
        assert_eq!(narrow.hidden, Some(true)); // escondido
    }

    #[test]
    fn media_condition_range_and_height() {
        let c = MediaCondition {
            min_width: Some(600.0),
            max_width: Some(900.0),
            max_height: Some(500.0),
            ..Default::default()
        };
        assert!(c.matches(800.0, 400.0)); // dentro de tudo
        assert!(!c.matches(500.0, 400.0)); // largura < min
        assert!(!c.matches(1000.0, 400.0)); // largura > max
        assert!(!c.matches(800.0, 600.0)); // altura > max
    }

    #[test]
    fn parses_pseudo_state_selectors() {
        let sheet = parse_gss(
            ".btn { background: #111111; } \
             .btn:hover { background: #222222; } \
             .btn:disabled { background: #333333; text_color: #999999; }",
        )
        .unwrap();
        assert_eq!(sheet.rules["btn"].background.as_deref(), Some("#111111"));
        let states = resolve_state_classes(None, "btn", None, &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#222222"));
        assert_eq!(states.disabled.background.as_deref(), Some("#333333"));
        assert_eq!(states.disabled.text_color.as_deref(), Some("#999999"));
        assert_eq!(states.focus.background, None); // não declarado
        assert_eq!(states.active.background, None);
    }

    #[test]
    fn unsupported_pseudo_state_is_an_error() {
        assert!(parse_gss(".btn:wobble { color: #111111; }").is_err());
    }

    #[test]
    fn duplicate_pseudo_state_merges_not_clobbers() {
        let sheet =
            parse_gss(".btn:hover { background: #222222; } .btn:hover { text_color: #ffffff; }")
                .unwrap();
        let states = resolve_state_classes(None, "btn", None, &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#222222"));
        assert_eq!(states.hover.text_color.as_deref(), Some("#ffffff"));
    }

    #[test]
    fn pseudo_state_vars_resolve() {
        let sheet =
            parse_gss(":root { --hoverbg: #abcdef; } .btn:hover { background: var(--hoverbg); }")
                .unwrap();
        let states = resolve_state_classes(None, "btn", None, &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#abcdef"));
    }

    #[test]
    fn pseudo_state_inside_media_applies_when_matched() {
        let sheet =
            parse_gss("@media (max-width: 500) { .btn:hover { background: #000000; } }").unwrap();
        let narrow = resolve_state_classes(None, "btn", None, &[&sheet], Some((400.0, 400.0)));
        assert_eq!(narrow.hover.background.as_deref(), Some("#000000"));
        let wide = resolve_state_classes(None, "btn", None, &[&sheet], Some((900.0, 400.0)));
        assert_eq!(wide.hover.background, None);
        let no_viewport = resolve_state_classes(None, "btn", None, &[&sheet], None);
        assert_eq!(no_viewport.hover.background, None);
    }

    #[test]
    fn media_nested_braces_parse_correctly() {
        // A `}` da 1ª regra interna não pode fechar o @media (casamento por
        // profundidade). Duas classes dentro, mais uma fora.
        let sheet = parse_gss(
            ".a { color: #111; } \
             @media (max-width: 500) { .a { color: #222; } .b { size: 9; } } \
             .c { color: #333; }",
        )
        .unwrap();
        assert_eq!(sheet.rules.len(), 2); // .a e .c fora do media
        assert_eq!(sheet.media[0].rules.len(), 2); // .a e .b dentro
        let narrow = resolve_classes(None, "a", None, &[&sheet], Some((400.0, 400.0)));
        assert_eq!(narrow.color.as_deref(), Some("#222"));
        let wide = resolve_classes(None, "a", None, &[&sheet], Some((900.0, 400.0)));
        assert_eq!(wide.color.as_deref(), Some("#111"));
    }

    #[test]
    fn parses_id_selector() {
        let sheet = parse_gss("#save { background: #2E3440; padding: 8; }").unwrap();
        assert!(sheet.rules.is_empty()); // id não entra em `rules`
        let save = sheet.ids.get("save").unwrap();
        assert_eq!(save.background.as_deref(), Some("#2E3440"));
        assert_eq!(save.padding.as_deref(), Some("8"));
    }

    #[test]
    fn empty_id_selector_is_an_error() {
        assert!(parse_gss("# { padding: 1; }").is_err());
    }

    #[test]
    fn id_resolves_when_matched_and_not_otherwise() {
        let sheet = parse_gss("#save { color: #111111; }").unwrap();
        let hit = resolve_classes(None, "", Some("save"), &[&sheet], None);
        assert_eq!(hit.color.as_deref(), Some("#111111"));
        // id diferente não casa; sem id também não.
        assert_eq!(
            resolve_classes(None, "", Some("other"), &[&sheet], None).color,
            None
        );
        assert_eq!(resolve_classes(None, "", None, &[&sheet], None).color, None);
    }

    #[test]
    fn id_wins_over_class_specificity() {
        // id é tier mais alto: sobrepõe a classe, inclusive uma classe dentro de
        // `@media` (id fora de media ainda vence).
        let sheet = parse_gss(
            ".panel { color: #aaaaaa; background: #000000; } \
             #hero { color: #ffffff; } \
             @media (max-width: 800) { .panel { color: #cccccc; } }",
        )
        .unwrap();
        let r = resolve_classes(None, "panel", Some("hero"), &[&sheet], Some((400.0, 400.0)));
        assert_eq!(r.color.as_deref(), Some("#ffffff")); // id vence a classe (e a classe em @media)
        assert_eq!(r.background.as_deref(), Some("#000000")); // campo só na classe, preservado
    }

    #[test]
    fn id_duplicate_merges_and_is_cross_sheet() {
        let global = parse_gss(":root { --ok: #3FB950; }").unwrap();
        let a = parse_gss("#x { padding: 4; color: var(--ok); }").unwrap();
        let b = parse_gss("#x { color: #222222; }").unwrap();
        let r = resolve_classes(None, "", Some("x"), &[&global, &a, &b], None);
        assert_eq!(r.padding.as_deref(), Some("4")); // preservado do 1º sheet
        assert_eq!(r.color.as_deref(), Some("#222222")); // sheet posterior vence
    }

    #[test]
    fn id_pseudo_states_resolve() {
        let sheet = parse_gss(
            "#save { background: #111111; } \
             #save:hover { background: #222222; } \
             #save:disabled { background: #333333; }",
        )
        .unwrap();
        assert_eq!(sheet.ids["save"].background.as_deref(), Some("#111111"));
        let states = resolve_state_classes(None, "", Some("save"), &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#222222"));
        assert_eq!(states.disabled.background.as_deref(), Some("#333333"));
        assert_eq!(states.focus.background, None);
    }

    #[test]
    fn id_state_overrides_class_state() {
        // `#id:hover` (tier alto) vence `.classe:hover` (tier baixo).
        let sheet =
            parse_gss(".btn:hover { background: #aaaaaa; } #go:hover { background: #ffffff; }")
                .unwrap();
        let states = resolve_state_classes(None, "btn", Some("go"), &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#ffffff"));
    }

    #[test]
    fn id_inside_media_overrides_when_matched() {
        let sheet =
            parse_gss("#panel { width: 640; } @media (max-width: 800) { #panel { width: fill; } }")
                .unwrap();
        assert_eq!(sheet.media[0].ids.len(), 1);
        let wide = resolve_classes(None, "", Some("panel"), &[&sheet], Some((1000.0, 700.0)));
        assert_eq!(wide.width.as_deref(), Some("640"));
        let narrow = resolve_classes(None, "", Some("panel"), &[&sheet], Some((700.0, 700.0)));
        assert_eq!(narrow.width.as_deref(), Some("fill"));
    }

    #[test]
    fn parses_tag_selector_normalized_lowercase() {
        let sheet = parse_gss("Button { padding: 8; } column { spacing: 12; }").unwrap();
        assert!(sheet.rules.is_empty() && sheet.ids.is_empty());
        assert_eq!(
            sheet.tags.get("button").unwrap().padding.as_deref(),
            Some("8")
        );
        assert_eq!(sheet.tags.get("column").unwrap().spacing, Some(12.0));
        assert!(sheet.has_tag_rules());
    }

    #[test]
    fn tag_is_lowest_specificity() {
        // tag < classe < id: cada tier sobrepõe o anterior.
        let sheet = parse_gss(
            "Button { color: #aaaaaa; padding: 4; } \
             .btn { color: #bbbbbb; } \
             #go { color: #cccccc; }",
        )
        .unwrap();
        // só tag: pega a cor da tag e o padding.
        let only_tag = resolve_classes(Some("button"), "", None, &[&sheet], None);
        assert_eq!(only_tag.color.as_deref(), Some("#aaaaaa"));
        assert_eq!(only_tag.padding.as_deref(), Some("4"));
        // tag + classe: classe vence a cor; padding da tag preservado.
        let tag_class = resolve_classes(Some("button"), "btn", None, &[&sheet], None);
        assert_eq!(tag_class.color.as_deref(), Some("#bbbbbb"));
        assert_eq!(tag_class.padding.as_deref(), Some("4"));
        // tag + classe + id: id vence tudo.
        let all = resolve_classes(Some("button"), "btn", Some("go"), &[&sheet], None);
        assert_eq!(all.color.as_deref(), Some("#cccccc"));
        assert_eq!(all.padding.as_deref(), Some("4"));
    }

    #[test]
    fn tag_pseudo_states_and_media() {
        let sheet = parse_gss(
            "Button:hover { background: #222222; } \
             @media (max-width: 500) { Button { background: #333333; } }",
        )
        .unwrap();
        let states = resolve_state_classes(Some("button"), "", None, &[&sheet], None);
        assert_eq!(states.hover.background.as_deref(), Some("#222222"));
        // Base da tag só dentro do @media, quando estreito.
        let narrow = resolve_classes(Some("button"), "", None, &[&sheet], Some((400.0, 400.0)));
        assert_eq!(narrow.background.as_deref(), Some("#333333"));
        let wide = resolve_classes(Some("button"), "", None, &[&sheet], Some((900.0, 400.0)));
        assert_eq!(wide.background, None);
    }

    #[test]
    fn tag_and_component_share_the_tags_map() {
        // Builtin (`Column`) e componente (`Card`) vivem no mesmo mapa `tags`,
        // ambos casados por nome minúsculo — o underlay de componente é só
        // `resolve_classes(Some("card"), "", None, ...)`.
        let sheet = parse_gss("Card { padding: 24; } Column { spacing: 8; }").unwrap();
        assert_eq!(
            resolve_classes(Some("card"), "", None, &[&sheet], None)
                .padding
                .as_deref(),
            Some("24")
        );
        assert_eq!(
            resolve_classes(Some("column"), "", None, &[&sheet], None).spacing,
            Some(8.0)
        );
    }

    #[test]
    fn seletor_composto_e_combinado_vai_para_complex() {
        let sheet = parse_gss("row.p-2 > text.r_text:hover { color: #fff; }").unwrap();
        assert!(sheet.rules.is_empty() && sheet.tags.is_empty() && sheet.states.is_empty());
        let sel = &sheet.complex[0].selector;
        assert_eq!(sel.subject.tag.as_deref(), Some("text"));
        assert_eq!(sel.subject.classes, vec!["r_text".to_string()]);
        assert_eq!(sel.state, Some(PseudoState::Hover));
        assert_eq!(sel.ancestors.len(), 1);
        assert_eq!(sel.ancestors[0].0, Combinator::Child);
        assert_eq!(sel.ancestors[0].1.tag.as_deref(), Some("row"));
        assert_eq!(sel.ancestors[0].1.classes, vec!["p-2".to_string()]);
        // 2 classes + 1 estado, 2 tags.
        assert_eq!(sel.specificity, (0, 3, 2));
        assert!(sheet.has_tag_rules() && sheet.has_complex_rules());
    }

    #[test]
    fn combinadores_sem_espaco_e_misturados() {
        let sheet = parse_gss("column .a>text { padding: 1; }").unwrap();
        let sel = &sheet.complex[0].selector;
        // do pai para fora: `.a` (filho), depois `column` (descendente)
        assert_eq!(sel.ancestors[0].0, Combinator::Child);
        assert_eq!(sel.ancestors[0].1.classes, vec!["a".to_string()]);
        assert_eq!(sel.ancestors[1].0, Combinator::Descendant);
        assert_eq!(sel.ancestors[1].1.tag.as_deref(), Some("column"));
    }

    #[test]
    fn seletor_simples_continua_nos_mapas() {
        // A forma antiga não muda de lugar — nem com espaço sobrando.
        let sheet =
            parse_gss(" .a { padding: 1; } #b:hover { padding: 2; } Button { padding: 3; }")
                .unwrap();
        assert!(sheet.complex.is_empty());
        assert!(sheet.rules.contains_key("a"));
        assert!(sheet.id_states.contains_key("b"));
        assert!(sheet.tags.contains_key("button"));
    }

    #[test]
    fn composto_sem_ancestral_resolve_sem_lineage() {
        // `row.x` não olha para cima: casa pelo próprio tag/classe, mesmo no
        // `resolve_classes` sem linhagem.
        let sheet =
            parse_gss(".x { padding: 1; } row.x { padding: 2; } .x.y { color: #111111; }").unwrap();
        let r = resolve_classes(Some("row"), "x", None, &[&sheet], None);
        assert_eq!(r.padding.as_deref(), Some("2"));
        let c = resolve_classes(Some("column"), "x", None, &[&sheet], None);
        assert_eq!(c.padding.as_deref(), Some("1"));
        assert_eq!(c.color, None);
        let xy = resolve_classes(Some("column"), "y x", None, &[&sheet], None);
        assert_eq!(xy.color.as_deref(), Some("#111111"));
    }

    #[test]
    fn universal_fica_abaixo_da_tag() {
        let sheet = parse_gss("text { padding: 1; } * { padding: 0; spacing: 4; }").unwrap();
        let r = resolve_classes(Some("text"), "", None, &[&sheet], None);
        assert_eq!(
            r.padding.as_deref(),
            Some("1"),
            "`*` tem especificidade zero"
        );
        assert_eq!(r.spacing, Some(4.0));
    }

    #[test]
    fn composto_dentro_de_media_e_estado() {
        let sheet = parse_gss(
            "@media (max-width: 500) { row > text { padding: 9; } } \
             row > button:hover { background: #222222; }",
        )
        .unwrap();
        let pai = Element::new(Some("row"), "", None);
        let filho = Element::new(Some("text"), "", None);
        let ancestors = [pai];
        let lin = Lineage {
            subject: &filho,
            ancestors: &ancestors,
        };
        let estreito = resolve_classes_in(
            Some("text"),
            "",
            None,
            Some(lin),
            &[&sheet],
            Some((400.0, 1.0)),
        );
        assert_eq!(estreito.padding.as_deref(), Some("9"));
        let largo = resolve_classes_in(
            Some("text"),
            "",
            None,
            Some(lin),
            &[&sheet],
            Some((900.0, 1.0)),
        );
        assert_eq!(largo.padding, None);

        let botao = Element::new(Some("button"), "", None);
        let st = resolve_state_classes_in(
            Some("button"),
            "",
            None,
            Some(Lineage {
                subject: &botao,
                ancestors: &ancestors,
            }),
            &[&sheet],
            None,
        );
        assert_eq!(st.hover.background.as_deref(), Some("#222222"));
    }

    #[test]
    fn seletores_fora_da_gramatica_sao_erro() {
        for (gss, trecho) in [
            ("row + text { padding: 1; }", "irmão"),
            ("row ~ text { padding: 1; }", "irmão"),
            ("row > { padding: 1; }", "'>'"),
            ("> text { padding: 1; }", "'>'"),
            ("row > > text { padding: 1; }", "'>'"),
            ("text[x] { padding: 1; }", "atributo"),
            ("text::after { padding: 1; }", "pseudo-elemento"),
            // `:not(.a)` é suportado desde a 0.169; uma pseudo-classe funcional
            // desconhecida continua erro.
            ("text:has(.a) { padding: 1; }", "não suportada"),
            ("row:focus > text { padding: 1; }", "ancestral"),
            ("row .  { padding: 1; }", "classe vazio"),
            ("row @x { padding: 1; }", "inesperado"),
        ] {
            let e = parse_gss(gss).expect_err(gss).to_string();
            assert!(e.contains(trecho), "{gss}: {e}");
        }
    }

    /// `:active` num ancestral é condição do composto, como o `:hover`; o
    /// composto devolvido para rastreio diz qual dos dois pedir ao desenho.
    #[test]
    fn active_em_ancestral_vira_condicao_do_composto() {
        let sheet = parse_gss(
            ".cartao:active .titulo { color: #ff0000; }\n.linha:hover > text { color: #00ff00; }",
        )
        .unwrap();
        let comps = sheet.compostos_de_hover();
        assert_eq!(comps.len(), 2, "{comps:?}");
        let cartao = comps
            .iter()
            .find(|c| c.classes == ["cartao"])
            .expect("o cartão é rastreado");
        assert!(cartao.active && !cartao.hover);
        let linha = comps.iter().find(|c| c.classes == ["linha"]).unwrap();
        assert!(linha.hover && !linha.active);

        let mut el = Element::new(Some("column"), "cartao", None);
        assert!(cartao.casa_identidade(&el));
        assert!(!cartao.matches(&el), "sem o botão apertado não casa");
        el.active = true;
        assert!(cartao.matches(&el));
    }

    #[test]
    fn has_tag_rules_false_without_tag_selectors() {
        let sheet = parse_gss(".a { color: #111; } #b { color: #222; }").unwrap();
        assert!(!sheet.has_tag_rules());
    }
}

/// `border_radius` com 1, 2 ou 4 números separados por espaço — a gramática do
/// CSS: `6` (os quatro), `6 0` (superior-esquerdo e inferior-direito = 6, os
/// outros dois = 0), `0 6 6 0` (superior-esquerdo, superior-direito,
/// inferior-direito, inferior-esquerdo). Devolve o raio "único" (o primeiro,
/// para quem só sabe de um) e os cantos quando não são todos iguais por
/// construção. `None` = não é essa forma (quem chama cai no parse de sempre).
pub fn parse_raio_cantos(valor: &str) -> Option<(f32, Option<[f32; 4]>)> {
    let nums: Vec<f32> = valor
        .split_whitespace()
        .map(|t| t.trim_end_matches("px").parse::<f32>().ok())
        .collect::<Option<_>>()?;
    match nums.as_slice() {
        [r] => Some((*r, None)),
        [a, b] => Some((*a, Some([*a, *b, *a, *b]))),
        [tl, tr, br, bl] => Some((*tl, Some([*tl, *tr, *br, *bl]))),
        _ => None,
    }
}
